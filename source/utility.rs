//! Shared filesystem and process operations. Callers own scope, policy and recovery copies.
use anyhow::{Context, Result, bail, ensure};
use atomicwrites::{AllowOverwrite, AtomicFile, DisallowOverwrite};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};
use windows_sys::Win32::Storage::FileSystem::*;

pub fn task_command() -> Result<Command> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").context("SystemRoot")?);
    Ok(Command::new(root.join("System32/schtasks.exe")))
}

pub fn task_fields(query: &[&str]) -> Result<Vec<(String, String)>> {
    use xml::reader::{EventReader, XmlEvent};
    let mut cmd = task_command()?;
    let bytes = checked(cmd.arg("/Query").args(query).arg("/XML"), &[], 20)?;
    let mut fields = Vec::new();
    let mut key = String::new();
    // /query /xml wraps separately declared task documents in <Tasks>.
    let xml = if query.is_empty() {
        let text = String::from_utf8_lossy(&bytes);
        ensure!(text.trim_start().starts_with("<Tasks>"), "invalid tasks");
        let declarations = regex::Regex::new(r"<\?xml\s[^>]*\?>")?;
        let document = declarations.replace_all(&text, "");
        document.into_owned().into_bytes()
    } else {
        bytes
    };
    for event in EventReader::new(xml.as_slice()) {
        match event? {
            XmlEvent::StartElement { name, .. } => key = name.local_name,
            XmlEvent::EndElement { .. } => key.clear(),
            XmlEvent::Characters(v) | XmlEvent::CData(v) => fields.push((key.clone(), v)),
            _ => (),
        }
    }
    ensure!(!fields.is_empty(), "empty task query");
    Ok(fields)
}

#[derive(clap::Args)]
pub struct Run {
    #[arg(long, conflicts_with_all=["dry_run","apply","retire","preserve"])]
    pub check: bool,
    #[arg(long, conflicts_with = "apply")]
    pub dry_run: bool,
    #[arg(long)]
    pub apply: Option<String>,
    #[arg(long)]
    pub retire: Vec<String>,
    #[arg(long)]
    pub preserve: Vec<String>,
}

pub fn report(result: Result<Value>, check: bool) -> Result<()> {
    let failed = json!({"status":"failed","install_status":"failed","cleanup_status":"failed"});
    let out = result.inspect_err(|_| println!("{failed}"))?;
    println!("{out}");
    ensure!(out["status"] != "blocked", "unrecognized files preserved");
    ensure!(!check || out["status"] == "current", "not current");
    Ok(())
}

#[derive(Default, serde::Serialize)]
pub struct Audit {
    pub kept: BTreeMap<String, String>,
    pub blocked: BTreeMap<String, String>,
    pub review: BTreeMap<String, String>,
}

impl Audit {
    pub fn decide(&mut self, run: &Run) -> Result<()> {
        for key in run.retire.iter().chain(&run.preserve) {
            self.review
                .remove(key)
                .with_context(|| format!("invalid or duplicate choice: {key}"))?;
        }
        for key in &run.preserve {
            self.kept.insert(key.clone(), "user".into());
        }
        Ok(())
    }
    pub fn result(&self, mut out: Value, run: &Run, changes: &[Change], empty: bool) -> Value {
        let status = &out["status"];
        let mut writes = changes.iter().filter(|c| c.after.is_some());
        let replace = writes.clone().any(|c| c.before.is_some());
        let retired = empty || changes.iter().any(|c| c.after.is_none());
        let install = match status.as_str() {
            Some("blocked") => "blocked",
            _ if writes.next().is_none() => "current",
            Some("planned") => "update_required",
            _ if replace => "updated",
            _ => "installed",
        };
        let pending = !self.review.is_empty() || !self.blocked.is_empty() || status == "blocked";
        let cleanup = if pending || (retired && status == "planned") {
            "pending"
        } else if retired || !run.preserve.is_empty() {
            "completed"
        } else {
            "clean"
        };
        out["install_status"] = json!(install);
        out["cleanup_status"] = json!(cleanup);
        out["approved"] = json!(run.retire);
        out["kept"] = json!(self.kept);
        out["review"] = json!(self.review);
        out["blocked"] = json!(self.blocked);
        out
    }
}

pub fn processes() -> sysinfo::System {
    use sysinfo::{ProcessRefreshKind, RefreshKind, System, UpdateKind};
    let always = UpdateKind::Always;
    let info = ProcessRefreshKind::nothing()
        .with_exe(always)
        .with_cmd(always);
    System::new_with_specifics(RefreshKind::nothing().with_processes(info))
}

pub fn dispose(file: &File, extra: u32) -> Result<()> {
    let info = FILE_DISPOSITION_INFO_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE
            | FILE_DISPOSITION_FLAG_FORCE_IMAGE_SECTION_CHECK
            | extra,
    };
    let data = std::ptr::from_ref(&info).cast();
    let size = size_of_val(&info) as u32;
    let handle = file.as_raw_handle();
    win32(unsafe { SetFileInformationByHandle(handle, FileDispositionInfoEx, data, size) })?;
    Ok(())
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub const MARKERS: [&str; 4] = [
    "<!-- BRIDGEFORGE:PUBLIC:BEGIN -->",
    "<!-- BRIDGEFORGE:PUBLIC:END -->",
    "<!-- BRIDGEFORGE:PROJECT:BEGIN -->",
    "<!-- BRIDGEFORGE:PROJECT:END -->",
];

pub fn public_block(text: &str) -> Result<&str> {
    let markers = regex::Regex::new(&MARKERS.join("|"))?;
    let tags: Vec<_> = markers.find_iter(text).take(5).collect();
    let valid = tags.iter().map(|m| m.as_str()).eq(MARKERS);
    ensure!(valid, "missing, duplicate or misplaced AGENTS marker");
    Ok(&text[tags[0].start()..tags[1].end()])
}

pub fn linked(m: &fs::Metadata) -> bool {
    m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

pub fn check_path(path: &Path) -> Result<()> {
    let traversal = path.components().any(|c| c == Component::ParentDir);
    ensure!(!traversal, "parent traversal: {}", path.display());
    for p in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        match fs::symlink_metadata(p) {
            Ok(m) => ensure!(!linked(&m), "linked path: {}", p.display()),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

pub fn safe(root: &Path, child: impl AsRef<Path>) -> Result<PathBuf> {
    let child = child.as_ref();
    ensure!(!child.as_os_str().is_empty(), "empty relative path");
    for part in child.components() {
        let Component::Normal(name) = part else {
            bail!("expected relative path: {}", child.display())
        };
        let name = name.to_str().context("non-unicode path")?;
        ensure!(valid_filename(name), "invalid name: {name}");
    }
    let path = root.join(child);
    check_path(&path)?;
    Ok(path)
}

pub fn valid_filename(name: &str) -> bool {
    let illegal = [':', '*', '?', '"', '<', '>', '|', '\\'];
    !name.is_empty() && !name.contains(illegal) && !name.ends_with([' ', '.'])
}

pub fn directory(path: &Path, create: bool) -> Result<PathBuf> {
    check_path(path)?;
    if create {
        fs::create_dir_all(path)?;
        check_path(path)?;
    }
    ensure!(path.is_dir(), "not a directory: {}", path.display());
    Ok(path.canonicalize()?)
}

pub fn git_top(dir: &Path) -> Result<PathBuf> {
    let data = checked(git(dir)?.args(["rev-parse", "--show-toplevel"]), &[], 15)?;
    let text = std::str::from_utf8(&data)?.trim_end();
    let top = PathBuf::from(text.replace('/', std::path::MAIN_SEPARATOR_STR));
    ensure!(top.is_absolute(), "invalid Git root");
    Ok(top)
}

// Keep both names: Win32 paths for filesystem operations, Git's spelling for BP output.
pub fn checkout(dir: &Path) -> Result<(PathBuf, PathBuf)> {
    let root = directory(dir, false)?;
    let top = git_top(&root)?;
    ensure!(directory(&top, false)? == root, "expected Git root");
    Ok((root, top))
}

pub fn win32(ok: i32) -> io::Result<()> {
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn open_entry(path: &Path, access: u32, sharing: u32) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(access)
        .share_mode(sharing)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
}

pub fn metadata_handle(path: &Path) -> io::Result<File> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    open_entry(path, FILE_READ_ATTRIBUTES, share)
}

pub fn file_info(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    win32(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) })?;
    Ok(info)
}

pub fn identity(f: &File) -> io::Result<(u32, u64)> {
    let info = file_info(f)?;
    let index = u64::from(info.nFileIndexHigh) << 32 | u64::from(info.nFileIndexLow);
    Ok((info.dwVolumeSerialNumber, index))
}

pub fn retirement_file(path: &Path) -> Result<File> {
    check_path(path)?;
    let mode = windows_sys::Win32::Foundation::GENERIC_READ | DELETE;
    let handle = open_entry(path, mode, 0)
        .with_context(|| format!("busy or changed: {}", path.display()))?;
    let meta = handle.metadata()?;
    ensure!(!linked(&meta) && meta.is_file(), "not a regular file");
    let links = file_info(&handle)?.nNumberOfLinks;
    ensure!(links == 1, "multiple hard links");
    Ok(handle)
}

pub fn single_file(path: &Path) -> Result<File> {
    check_path(path)?;
    let file = File::open(path)?;
    ensure!(file_info(&file)?.nNumberOfLinks == 1, "multiple hard links");
    Ok(file)
}

pub fn read(path: &Path, limit: u64) -> Result<Option<Vec<u8>>> {
    check_path(path)?;
    match File::open(path) {
        Ok(file) => read_file(path, file, limit).map(Some),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn read_file(path: &Path, file: File, limit: u64) -> Result<Vec<u8>> {
    let meta = file.metadata()?;
    let valid = meta.is_file() && meta.len() <= limit;
    ensure!(valid, "invalid file: {}", path.display());
    let bytes = read_limited(file, limit)?;
    check_path(path)?;
    Ok(bytes)
}

fn write_path(path: &Path) -> Result<PathBuf> {
    check_path(path)?;
    Ok(directory(path.parent().context("missing parent")?, true)?
        .join(path.file_name().context("missing name")?))
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    AtomicFile::new(write_path(path)?, AllowOverwrite).write(|f| f.write_all(bytes))?;
    Ok(())
}

// Recovery copies are immutable, including when another writer races this process.
pub fn backup(path: &Path, bytes: &[u8]) -> Result<()> {
    if !path.try_exists()? {
        AtomicFile::new(write_path(path)?, DisallowOverwrite).write(|f| f.write_all(bytes))?;
    }
    verify_bytes(path, Some(bytes)).context("backup mismatch")
}

pub fn verify_bytes(path: &Path, expected: Option<&[u8]>) -> Result<()> {
    let limit = expected.map_or(0, |v| v.len() as u64);
    let actual = read(path, limit)?;
    ensure!(actual.as_deref() == expected, "changed: {}", path.display());
    Ok(())
}

// Lock files stay at a stable location even after the last handle closes.
pub fn lock(path: &Path) -> Result<File> {
    let path = write_path(path)?;
    let mut opts = OpenOptions::new();
    opts.read(true).write(true).create(true).truncate(false);
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let f = opts.share_mode(share).open(&path)?;
    ensure!(f.metadata()?.is_file(), "invalid lock");
    fs4::FileExt::try_lock(&f).with_context(|| format!("busy: {}", path.display()))?;
    Ok(f)
}

#[derive(Debug)]
pub struct Change {
    pub path: PathBuf,
    pub before: Option<Vec<u8>>,
    pub after: Option<Vec<u8>>,
}

impl Change {
    pub fn new(path: PathBuf, before: Option<Vec<u8>>, after: Option<Vec<u8>>) -> Self {
        Self {
            path,
            before,
            after,
        }
    }

    pub fn verify(&self, expected: &Option<Vec<u8>>) -> Result<()> {
        verify_bytes(&self.path, expected.as_deref())
    }

    fn set(&self, from: &Option<Vec<u8>>, to: &Option<Vec<u8>>) -> Result<()> {
        if let Some(data) = to {
            let mode = if from.is_none() {
                DisallowOverwrite
            } else {
                AllowOverwrite
            };
            AtomicFile::new(write_path(&self.path)?, mode)
                .write(|file| -> Result<()> {
                    file.write_all(data)?;
                    file.sync_all()?;
                    self.verify(from)
                })
                .map_err(|e| anyhow::anyhow!("{}: {e}", self.path.display()))?;
        } else {
            // Verify and retire the same file. An open consumer must not lose its current lock.
            let mut handle = retirement_file(&self.path)?;
            let data = from.as_deref().context("missing prior content")?;
            let current = read_limited(&mut handle, data.len() as u64)?;
            ensure!(current == data, "changed {}", self.path.display());
            dispose(&handle, 0)?;
        }
        Ok(())
    }
}

// Never roll back over a concurrent writer. Report every failed restore.
pub fn apply(changes: &[Change], check: impl FnOnce() -> Result<()>) -> Result<()> {
    let mut created = Vec::new();
    let mut written = 0;
    let result = (|| {
        for c in changes {
            if c.before.is_none() {
                let mut parents = Vec::new();
                for p in c.path.ancestors().skip(1) {
                    if p.try_exists()? {
                        break;
                    }
                    parents.push(p);
                }
                for parent in parents.into_iter().rev() {
                    fs::create_dir(parent)?;
                    created.push(parent);
                }
            }
            c.set(&c.before, &c.after)?;
            written += 1;
            c.verify(&c.after)?;
        }
        check()
    })();
    if let Err(e) = result {
        let mut failures = Vec::new();
        for c in changes[..written].iter().rev() {
            if let Err(err) = c.set(&c.after, &c.before).and_then(|_| c.verify(&c.before)) {
                failures.push(format!("{}: {err}", c.path.display()));
            }
        }
        for path in created.into_iter().rev() {
            if let Err(err) = fs::remove_dir(path)
                && err.kind() != ErrorKind::NotFound
            {
                failures.push(format!("{}: {err}", path.display()));
            }
        }
        bail!("{e:#}; rollback errors: {failures:?}");
    }
    Ok(())
}

// A deadline covers stdin, both output pipes and every descendant, including after the leader exits.
pub fn run(command: &mut Command, input: &[u8], seconds: u64) -> Result<Output> {
    use process_wrap::std::{CommandWrap, CreationFlags, JobObject, JobObjectChild, KillOnDrop};
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut wrap = CommandWrap::from(std::mem::replace(command, Command::new("")));
    wrap.wrap(CreationFlags(CREATE_NO_WINDOW))
        .wrap(KillOnDrop)
        .wrap(JobObject);
    let mut child = wrap.spawn()?;
    let job = (child.as_ref() as &dyn std::any::Any)
        .downcast_ref::<JobObjectChild>()
        .context("expected Windows job")?
        .job_handle()
        .clone();
    let mut stdin = child.stdin().take().context("stdin")?;
    let stdout = child.stdout().take().context("stdout")?;
    let stderr = child.stderr().take().context("stderr")?;
    let input = input.to_vec();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let io = || -> Result<Output> {
            let writer = thread::spawn(move || stdin.write_all(&input));
            const MAX: u64 = 128 << 20;
            let errors = thread::spawn(move || read_limited(stderr, MAX));
            let stdout = read_limited(stdout, MAX)?;
            let stderr = errors.join().ok().context("stderr reader")??;
            let status = child.wait()?;
            if status.success() {
                writer.join().ok().context("input writer")??;
            }
            Ok(Output {
                status,
                stdout,
                stderr,
            })
        };
        let _ = tx.send(io());
    });
    let result = rx.recv_timeout(Duration::from_secs(seconds));
    if !matches!(result, Ok(Ok(_))) {
        job.terminate(1)?;
    }
    result.unwrap_or_else(|e| {
        let _ = rx.recv_timeout(Duration::from_secs(2));
        bail!("process timeout or interruption ({seconds}s): {e}")
    })
}

pub fn read_limited(stream: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    let bound = limit.saturating_add(1);
    stream.take(bound).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= limit, "input exceeds limit");
    Ok(data)
}

pub fn output_line(bytes: Vec<u8>) -> Result<String> {
    let mut text = String::from_utf8(bytes)?;
    text.truncate(text.trim_end_matches(['\r', '\n']).len());
    Ok(text)
}

pub fn git_label(name: &str, max: usize) -> bool {
    let valid = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
    (1..=max).contains(&name.len())
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.bytes().all(valid)
}

pub fn git(root: &Path) -> Result<Command> {
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ] {
        ensure!(std::env::var_os(key).is_none(), "Git override: {key}");
    }
    let mut cmd = Command::new("git");
    cmd.current_dir(root)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0");
    Ok(cmd)
}

pub fn checked(cmd: &mut Command, input: &[u8], seconds: u64) -> Result<Vec<u8>> {
    let out = run(cmd, input, seconds)?;
    ensure!(out.status.success(), "command failed: {}", out.status);
    Ok(out.stdout)
}

// Bind a local executable to the workspace, dependency lock and the calling package's inputs.
const COMMON: [(&str, &[u8]); 4] = [
    ("VERSION", include_bytes!("../VERSION")),
    ("Cargo.toml", include_bytes!("../Cargo.toml")),
    ("Cargo.lock", include_bytes!("../Cargo.lock")),
    ("source/utility.rs", include_bytes!("utility.rs")),
];

pub fn verify_sources(root: &Path, extra: &[(&str, &[u8])]) -> Result<()> {
    for &(name, bytes) in COMMON.iter().chain(extra) {
        verify_bytes(&safe(root, name)?, Some(bytes))
            .with_context(|| format!("rebuild: {name}"))?;
    }
    Ok(())
}

pub fn build_id(inputs: &[&[u8]]) -> String {
    let common = COMMON.map(|(_, data)| data);
    fingerprint(common.into_iter().chain(inputs.iter().copied()))
}

pub fn tool_identity(manifest: &[u8], code: &[u8]) -> String {
    let workspace = include_str!("../VERSION").trim();
    format!("{} {workspace}", build_id(&[manifest, code]))
}

// Only at CLI startup, before opening a project, lock or transaction.
pub fn exit_on_identity(manifest: &[u8], code: &[u8]) {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--identity")) {
        println!("{}", tool_identity(manifest, code));
        std::process::exit(0);
    }
}

pub fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    format!("{:x}", hash.finalize())
}

pub fn profile_path() -> Option<PathBuf> {
    use std::env::var_os;
    var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".codex")))
}

pub fn codex_home() -> Result<PathBuf> {
    let home = profile_path().context("missing Codex home")?;
    let parent = home.parent().context("invalid Codex home")?;
    ensure!(home.is_absolute(), "invalid Codex home");
    check_path(&home)?;
    let project = home.join(".git").exists() || parent.join(".git").exists();
    ensure!(!project, "refused project as user home");
    Ok(home)
}
