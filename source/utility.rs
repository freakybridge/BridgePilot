//! Shared filesystem and process operations. Installers share one transaction and in-memory recovery.
use anyhow::{Context, Result, bail, ensure};
use atomicwrites::{AllowOverwrite, AtomicFile, DisallowOverwrite};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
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
use windows_sys::Win32::{Foundation::GENERIC_READ, Storage::FileSystem::*};

pub type Id = (u32, u64);

#[derive(Debug, Serialize, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    id: Id,
    pub directory: bool,
    len: u64,
    times: (u64, u64),
    pub junction: Option<(String, String)>,
}

impl Entry {
    pub fn capture(path: &Path, file: &File) -> Result<Self> {
        let meta = file.metadata()?;
        let directory = meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY != 0;
        let regular = meta.is_file() && !linked(&meta);
        ensure!(directory || regular, "unsupported entry");
        Ok(Self {
            path: path.into(),
            id: identity(file)?,
            directory,
            len: meta.len(),
            times: (meta.creation_time(), meta.last_write_time()),
            junction: linked(&meta).then(|| junction(file)).transpose()?,
        })
    }

    fn guard(&self, shared: bool) -> Result<File> {
        let mode = DELETE | FILE_READ_ATTRIBUTES | if self.directory { 0 } else { GENERIC_READ };
        let reader = self.directory || shared;
        let share = if reader { FILE_SHARE_READ } else { 0 };
        let file = open_entry(&self.path, mode, share)?;
        ensure!(Self::capture(&self.path, &file)? == *self, "entry changed");
        if !self.directory {
            fs4::FileExt::try_lock(&file).context("active lock")?;
        }
        Ok(file)
    }

    fn remove(&self, file: File) -> Result<()> {
        check_path(self.path.parent().unwrap())?;
        let current = Self::capture(&self.path, &metadata_handle(&self.path)?)?;
        if self.directory && self.junction.is_none() {
            let unchanged = current.id == self.id && current.junction.is_none();
            let empty = unchanged && fs::read_dir(&self.path)?.next().is_none();
            ensure!(empty, "changed or nonempty directory");
        } else {
            ensure!(current == *self, "file or junction changed");
        }
        // Delete this name only. Surviving hard links keep their original attributes.
        let flags =
            FILE_DISPOSITION_FLAG_POSIX_SEMANTICS | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE;
        dispose(&file, flags)?;
        drop(file);
        ensure!(absent(&self.path), "removal unconfirmed");
        Ok(())
    }
}

pub fn counts(entries: &[&Entry]) -> Value {
    let dirs = entries.iter().filter(|e| e.directory).count();
    let links = entries.iter().filter(|e| e.junction.is_some()).count();
    let bytes: u64 = entries.iter().filter(|e| !e.directory).map(|e| e.len).sum();
    json!({"files":entries.len()-dirs,"directories":dirs-links,"junctions":links,"bytes":bytes})
}

#[derive(Default, Serialize)]
pub struct Sweep {
    pub roots: BTreeMap<PathBuf, Id>,
    pub evidence: BTreeMap<PathBuf, String>,
    pub keep: BTreeSet<PathBuf>,
    pub entries: Vec<Entry>,
    pub skipped: Skips,
}

pub type Skips = BTreeMap<PathBuf, String>;

// Only OS access denial can be partial. Busy objects and changed identities abort cleanup.
pub fn attempt<T>(log: &mut Skips, path: &Path, op: Result<T>, allow: bool) -> Result<Option<T>> {
    match op {
        Ok(value) => Ok(Some(value)),
        Err(e) => {
            let cause = e.downcast_ref::<io::Error>();
            if !allow || cause.and_then(io::Error::raw_os_error) != Some(5) {
                return Err(e).with_context(|| path.display().to_string());
            }
            log.insert(path.into(), e.to_string());
            Ok(None)
        }
    }
}

impl Sweep {
    pub fn digest(&self) -> Result<String> {
        Ok(sha256(&serde_json::to_vec(self)?))
    }

    pub fn execute<'a>(
        &'a self,
        partial: bool,
        collect: impl Fn() -> Result<Self>,
        removed: &mut Vec<&'a Entry>,
        skipped: &mut Skips,
    ) -> Result<()> {
        let mut anchors = Vec::new();
        for (path, id) in &self.roots {
            let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
            let f = open_entry(path, FILE_READ_ATTRIBUTES, share)?;
            let same = !linked(&f.metadata()?) && identity(&f)? == *id;
            ensure!(same, "artifact root changed");
            anchors.push(f);
        }
        let mut ids = BTreeMap::<Id, usize>::new();
        for e in self.entries.iter().filter(|e| !e.directory) {
            *ids.entry(e.id).or_default() += 1;
        }
        use sysinfo::{ProcessRefreshKind, RefreshKind, System, UpdateKind};
        let info = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always);
        let system = System::new_with_specifics(RefreshKind::nothing().with_processes(info));
        for (pid, process) in system.processes() {
            let image = process.exe().and_then(|p| metadata_handle(p).ok());
            if let Some(id) = image.as_ref().and_then(|f| identity(f).ok()) {
                ensure!(!ids.contains_key(&id), "active process {pid}");
            }
        }
        // Successful locks and access denials both mark that identity as inspected.
        let mut guards = BTreeMap::new();
        for e in &self.entries {
            if skipped.contains_key(&e.path) || guards.contains_key(&e.id) {
                continue;
            }
            let guard = attempt(skipped, &e.path, e.guard(partial), partial)?;
            if guard.is_some() && ids.get(&e.id).is_some_and(|n| *n > 1) {
                let share = FILE_SHARE_READ | FILE_SHARE_DELETE;
                let attr = FILE_READ_ATTRIBUTES;
                let access = if partial { GENERIC_READ } else { attr };
                let anchor = open_entry(&e.path, access, share)?;
                ensure!(identity(&anchor)? == e.id, "hard link changed");
                anchors.push(anchor);
            }
            guards.insert(e.id, guard);
        }
        let locked = collect()?.digest()?;
        ensure!(locked == self.digest()?, "cleanup inputs changed");
        let adjacent = |a: &Path, b: &Path| a.starts_with(b) || b.starts_with(a);
        let blocked = |p: &Path, s: &Skips| s.keys().any(|k| adjacent(k, p));
        for e in &self.entries {
            if blocked(&e.path, skipped) {
                continue;
            }
            let held = guards.remove(&e.id).flatten();
            let file = held.map_or_else(|| e.guard(partial), Ok);
            let result = file.and_then(|f| e.remove(f));
            if attempt(skipped, &e.path, result, partial)?.is_some() {
                removed.push(e);
            }
        }
        drop((guards, anchors));
        if partial {
            let known = collect()?.entries.iter().all(|e| blocked(&e.path, skipped));
            ensure!(known, "new content preserved");
        }
        Ok(())
    }
}

pub fn absent(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|e| e.kind() == ErrorKind::NotFound)
}

pub fn slash(path: &Path) -> Result<String> {
    Ok(path.to_str().context("invalid path")?.replace('\\', "/"))
}

pub fn inventory(base: &Path, backup: bool) -> Result<BTreeMap<PathBuf, Vec<u8>>> {
    check_path(base)?;
    if base.is_dir() {
        ensure!(absent(&base.join(".git")), "repository preserved");
    }
    let limit = if backup { 128 << 20 } else { 16 << 20 };
    let mut files = BTreeMap::new();
    let mut total = 0;
    for entry in walkdir::WalkDir::new(base).follow_root_links(false) {
        let entry = entry?;
        let git = entry.file_name().eq_ignore_ascii_case(".git");
        ensure!(!git, "repository preserved");
        let path = entry.into_path();
        let meta = fs::symlink_metadata(&path)?;
        ensure!(!linked(&meta), "link in inventory");
        if meta.is_dir() {
            let empty = backup && fs::read_dir(&path)?.next().is_none();
            ensure!(!empty, "unexpected empty backup directory");
            continue;
        }
        let bytes = read_file(&path, retirement_file(&path)?, limit)?;
        total += bytes.len();
        ensure!(total <= 128 << 20, "oversize history");
        files.insert(path, bytes);
    }
    Ok(files)
}

// Only remove complete recovery sets. Never interpret a receipt as a destination.
fn old_copy(
    home: &Path,
    dir: &Path,
    pilot: bool,
    owned: &impl Fn(&str) -> bool,
) -> Result<BTreeMap<PathBuf, Vec<u8>>> {
    let hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let suffix = dir.file_name().unwrap().to_string_lossy();
    let id = &suffix[7..];
    let short = id.len() == 6 && id.bytes().all(|b| b.is_ascii_alphanumeric());
    ensure!(if pilot { hex(id) } else { short }, "unknown backup name");
    let files = inventory(dir, true)?;
    let receipt = dir.join("restore.json");
    let bytes = files.get(&receipt).context("missing restore.json")?;
    let doc: Value = serde_json::from_slice(bytes)?;
    let mut expected = BTreeMap::new();
    let mut add = |key: String, row: &Value| -> Result<()> {
        ensure!(owned(&key), "unrecognized backup path");
        let before = row.get("before").context("invalid backup entry")?;
        if before.is_null() {
            ensure!(row["after"].as_str().is_some_and(hex), "invalid creation");
        } else {
            expected.insert(key, before.clone());
        }
        Ok(())
    };
    if pilot {
        let base = std::env::current_dir()?.canonicalize()?;
        let rows = doc.as_array().context("invalid BP receipt")?;
        ensure!(!rows.is_empty(), "empty receipt");
        for row in rows {
            let path = Path::new(row["path"].as_str().context("missing path")?);
            let rel = path
                .strip_prefix(home)
                .or_else(|_| path.strip_prefix(&base))?;
            add(slash(rel)?.to_lowercase(), row)?;
        }
    } else {
        let entries = doc["files"].as_object().context("invalid BF receipt")?;
        let valid = doc["fingerprint"].as_str().is_some_and(hex);
        ensure!(valid && !entries.is_empty(), "invalid backup");
        for (key, row) in entries {
            add(key.to_lowercase(), row)?;
        }
    }
    ensure!(expected.len() + 1 == files.len(), "backup content mismatch");
    for (path, data) in &files {
        if path != &receipt {
            let key = slash(path.strip_prefix(dir)?)?.to_lowercase();
            let hash = json!(sha256(data));
            ensure!(expected.remove(&key) == Some(hash), "edited backup");
        }
    }
    Ok(files)
}

pub fn task_command() -> Result<Command> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").context("SystemRoot")?);
    Ok(Command::new(root.join("System32/schtasks.exe")))
}

// Redirected schtasks output may retain the UTF-16 declaration in an OEM byte stream.
fn task_xml(bytes: Vec<u8>) -> Result<Vec<u8>> {
    use windows_sys::Win32::Globalization::{CP_OEMCP, MB_ERR_INVALID_CHARS, MultiByteToWideChar};
    let declaration = br#"<?xml version="1.0" encoding="UTF-16"?>"#;
    let Some(data) = bytes.strip_prefix(declaration) else {
        return Ok(bytes);
    };
    if std::str::from_utf8(data).is_ok() {
        return Ok(data.to_vec());
    }
    let mut buf = vec![0; data.len()];
    let n = data.len().try_into()?;
    let count = unsafe {
        MultiByteToWideChar(
            CP_OEMCP,
            MB_ERR_INVALID_CHARS,
            data.as_ptr(),
            n,
            buf.as_mut_ptr(),
            n,
        )
    };
    ensure!(count > 0, "invalid task encoding");
    Ok(String::from_utf16(&buf[..count as usize])?.into_bytes())
}

pub fn task_fields(name: &str) -> Result<Option<Vec<(String, String)>>> {
    use xml::reader::{EventReader, XmlEvent};
    let mut cmd = task_command()?;
    let out = run(cmd.args(["/Query", "/TN", name, "/XML"]), &[], 20)?;
    if !out.status.success() {
        return Ok(None);
    }
    let mut fields = Vec::new();
    let mut key = String::new();
    let mut repetition = false;
    for event in EventReader::new(task_xml(out.stdout)?.as_slice()) {
        match event? {
            XmlEvent::StartElement { name, .. } => {
                key = name.local_name;
                if key == "Repetition" {
                    repetition = true;
                }
                if key == "Duration" && repetition {
                    key = "RepeatDuration".into();
                }
                match key.as_str() {
                    name if name.ends_with("Trigger") => {
                        fields.push(("trigger".into(), key.clone()))
                    }
                    "Exec" | "ComHandler" | "SendEmail" | "ShowMessage" => {
                        fields.push(("action".into(), key.clone()))
                    }
                    _ => (),
                }
            }
            XmlEvent::EndElement { name } => {
                if name.local_name == "Repetition" {
                    repetition = false;
                }
                key.clear();
            }
            XmlEvent::Characters(v) | XmlEvent::CData(v) => fields.push((key.clone(), v)),
            _ => (),
        }
    }
    ensure!(!fields.is_empty(), "empty task query");
    Ok(Some(fields))
}

#[derive(clap::Args)]
pub struct Run {
    #[arg(long, conflicts_with_all=["dry_run","apply","update"])]
    pub check: bool,
    #[arg(long, conflicts_with_all=["apply","update"])]
    pub dry_run: bool,
    #[arg(long, conflicts_with = "update")]
    pub apply: Option<String>,
    #[arg(long)]
    pub update: bool,
}

pub fn report(result: Result<Value>, check: bool) -> Result<()> {
    let failed = json!({"status":"failed"});
    let out = result.inspect_err(|_| println!("{failed}"))?;
    println!("{out}");
    ensure!(out["status"] != "blocked", "unrecognized files preserved");
    ensure!(!check || out["status"] == "current", "not current");
    Ok(())
}

#[derive(Default)]
pub struct InstallPlan {
    pub files: Vec<Change>,
    pub kept: BTreeMap<PathBuf, String>,
    pub gaps: Vec<String>,
    pub empty: BTreeMap<PathBuf, (Id, u64)>,
}

impl InstallPlan {
    pub fn copies(&mut self, home: &Path, key: &str, owned: impl Fn(&str) -> bool) -> Result<()> {
        let base = safe(home, key)?;
        if !base.try_exists()? {
            return Ok(());
        }
        for entry in fs::read_dir(&base)? {
            let entry = entry?;
            if !entry.file_name().to_string_lossy().starts_with("backup-") {
                continue;
            }
            let path = entry.path();
            match old_copy(home, &path, key == "bridgepilot", &owned) {
                Ok(files) => self.retire(&path, files)?,
                Err(e) => {
                    self.kept.insert(path, e.to_string());
                }
            }
        }
        Ok(())
    }

    pub fn retire(&mut self, base: &Path, files: BTreeMap<PathBuf, Vec<u8>>) -> Result<()> {
        for (p, data) in files {
            for dir in p.ancestors().skip(1).take_while(|d| d.starts_with(base)) {
                self.empty.insert(dir.to_owned(), dir_id(dir)?);
            }
            self.files.push(Change::new(p, Some(data), None));
        }
        Ok(())
    }

    pub fn execute(
        self,
        root: &Path,
        profile: bool,
        run: &Run,
        scope: Value,
        moves: Value,
        finish: impl FnOnce() -> Result<()>,
    ) -> Result<Value> {
        let mut input = BTreeMap::new();
        let mut items = Vec::new();
        for c in &self.files {
            let digest = |data: &Option<Vec<u8>>| data.as_deref().map(sha256);
            let old = input.insert(&c.path, (digest(&c.before), digest(&c.after)));
            ensure!(old.is_none(), "duplicate target");
            if c.before != c.after {
                let action = match (c.before.is_some(), c.after.is_some()) {
                    (_, false) => "retire",
                    (false, _) => "create",
                    _ => "replace",
                };
                items.push(json!({"path":slash(c.path.strip_prefix(root).unwrap_or(&c.path))?,"action":action}));
            }
        }
        let states = (root, scope, input, &self.empty, &moves, &self.gaps);
        let fingerprint = sha256(&serde_json::to_vec(&states)?);
        if let Some(pin) = &run.apply {
            ensure!(pin == &fingerprint, "stale plan");
        }
        let status = if !self.gaps.is_empty() {
            "blocked"
        } else if items.is_empty() && self.empty.is_empty() && moves == json!([]) {
            "current"
        } else if !run.update && run.apply.is_none() {
            "planned"
        } else {
            let _lock = if profile {
                profile_lock(root)?
            } else {
                lock(&safe(root, ".runtime/bridgeforge/install/install.lock")?)?
            };
            for c in &self.files {
                c.verify(&c.before)?;
                if c.before.is_some() && c.before != c.after {
                    single_file(&c.path)?;
                }
            }
            let mut removed = Vec::new();
            let result = apply(&self.files, || {
                for (dir, id) in self.empty.iter().rev() {
                    ensure!(dir_id(dir)? == *id, "changed directory");
                    fs::remove_dir(dir)?;
                    removed.push(dir);
                }
                finish()
            });
            if result.is_err() {
                for path in removed.into_iter().rev() {
                    directory(path, true)?;
                }
            }
            result?;
            "applied"
        };
        Ok(
            json!({"root":root,"status":status,"fingerprint":fingerprint,"changes":items,
            "moves":moves,"gaps":self.gaps,"kept":self.kept,"empty":self.empty.keys().collect::<Vec<_>>()}),
        )
    }
}

pub fn dispose(file: &File, extra: u32) -> Result<()> {
    let flags = FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_FORCE_IMAGE_SECTION_CHECK;
    let info = FILE_DISPOSITION_INFO_EX {
        Flags: flags | extra,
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
    let top = PathBuf::from(output_line(data)?.replace('/', std::path::MAIN_SEPARATOR_STR));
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

pub fn dir_id(path: &Path) -> Result<((u32, u64), u64)> {
    check_path(path)?;
    let dir = metadata_handle(path)?;
    let meta = dir.metadata()?;
    ensure!(meta.is_dir() && !linked(&meta), "invalid runtime directory");
    Ok((identity(&dir)?, meta.creation_time()))
}

pub fn junction(file: &File) -> Result<(String, String)> {
    use windows_sys::Win32::System::{
        IO::DeviceIoControl, Ioctl::FSCTL_GET_REPARSE_POINT,
        SystemServices::IO_REPARSE_TAG_MOUNT_POINT,
    };
    let mut data = vec![0u8; 16 * 1024];
    let mut size = 0;
    let handle = file.as_raw_handle();
    let op = FSCTL_GET_REPARSE_POINT;
    let buf = data.as_mut_ptr().cast();
    let len = data.len() as u32;
    use std::ptr::{null, null_mut};
    win32(unsafe { DeviceIoControl(handle, op, null(), 0, buf, len, &mut size, null_mut()) })?;
    data.truncate(size as usize);
    ensure!(data.len() >= 16, "truncated reparse data");
    let tag = u32::from_le_bytes(data[..4].try_into()?);
    ensure!(tag == IO_REPARSE_TAG_MOUNT_POINT, "not a junction");
    let word = |n: usize| u16::from_le_bytes([data[n], data[n + 1]]) as usize;
    let start = 16 + word(8);
    let end = start + word(10);
    let aligned = start % 2 == 0 && end % 2 == 0;
    let bounds = word(4) + 8 == data.len() && end <= data.len();
    ensure!(aligned && bounds, "invalid junction");
    let words = data[start..end].chunks_exact(2);
    let words = words.map(|s| u16::from_le_bytes([s[0], s[1]]));
    let target = String::from_utf16(&words.collect::<Vec<_>>())?;
    let local = target.strip_prefix(r"\??\").context("non-local junction")?;
    let bytes = local.as_bytes();
    let drive = bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1..3] == *b":\\";
    ensure!(drive, "volume mount or non-local target");
    Ok((local.to_string(), sha256(&data)))
}

pub fn identity(f: &File) -> io::Result<(u32, u64)> {
    let info = file_info(f)?;
    let index = u64::from(info.nFileIndexHigh) << 32 | u64::from(info.nFileIndexLow);
    Ok((info.dwVolumeSerialNumber, index))
}

pub fn retirement_file(path: &Path) -> Result<File> {
    check_path(path)?;
    let mode = GENERIC_READ | DELETE;
    let why = || format!("busy or changed: {}", path.display());
    let handle = open_entry(path, mode, 0).with_context(why)?;
    let meta = handle.metadata()?;
    ensure!(!linked(&meta) && meta.is_file(), "not a regular file");
    let info = file_info(&handle)?;
    ensure!(info.nNumberOfLinks == 1, "multiple hard links");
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

// Never truncate or unlink an existing entry. Windows removes our new lock on close.
pub fn profile_lock(home: &Path) -> Result<File> {
    let path = safe(home, "bridgeforge/.install.lock")?;
    let flags = FILE_FLAG_DELETE_ON_CLOSE | FILE_FLAG_OPEN_REPARSE_POINT;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).share_mode(0);
    Ok(options.custom_flags(flags).open(write_path(&path)?)?)
}

// Project and Memory locks have stable paths.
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
            let mode = from.as_ref().map_or(DisallowOverwrite, |_| AllowOverwrite);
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
    let mut written = Vec::new();
    let result = (|| {
        for c in changes.iter().filter(|c| c.before != c.after) {
            let mut parents = Vec::new();
            for p in c.path.ancestors().skip(1) {
                if c.before.is_some() || p.try_exists()? {
                    break;
                }
                parents.push(p);
            }
            for parent in parents.into_iter().rev() {
                fs::create_dir(parent)?;
                created.push(parent);
            }
            c.set(&c.before, &c.after)?;
            written.push(c);
        }
        for c in changes {
            c.verify(&c.after)?;
        }
        check()
    })();
    if let Err(e) = result {
        let mut failures = Vec::new();
        for c in written.into_iter().rev() {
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
    let pipe = Stdio::piped;
    command.stdin(pipe()).stdout(pipe()).stderr(pipe());
    let mut wrap = CommandWrap::from(std::mem::replace(command, Command::new("")));
    let flags = CreationFlags(CREATE_NO_WINDOW);
    wrap.wrap(flags).wrap(KillOnDrop).wrap(JobObject);
    let mut child = wrap.spawn()?;
    let any = child.as_ref() as &dyn std::any::Any;
    let job_child = any.downcast_ref::<JobObjectChild>();
    let group = job_child.context("missing job")?;
    let job = group.job_handle().clone();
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
    let end = limit.saturating_add(1);
    stream.take(end).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= limit, "input exceeds limit");
    Ok(data)
}

pub fn output_line(bytes: Vec<u8>) -> Result<String> {
    let text = String::from_utf8(bytes)?;
    Ok(text.trim_end_matches(['\r', '\n']).into())
}

pub fn git_label(name: &str, max: usize) -> bool {
    let valid = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
    let hyphen = name.starts_with('-') || name.ends_with('-');
    !hyphen && (1..=max).contains(&name.len()) && name.bytes().all(valid)
}

pub fn git(root: &Path) -> Result<Command> {
    git_with(root, Path::new("git"))
}

pub fn git_with(root: &Path, program: &Path) -> Result<Command> {
    let roots = ["DIR", "WORK_TREE", "COMMON_DIR", "INDEX_FILE"];
    let stores = ["OBJECT_DIRECTORY", "ALTERNATE_OBJECT_DIRECTORIES"];
    for name in roots.into_iter().chain(stores) {
        let key = format!("GIT_{name}");
        ensure!(std::env::var_os(&key).is_none(), "Git override: {key}");
    }
    let mut cmd = Command::new(program);
    let settings = [("GIT_OPTIONAL_LOCKS", "0"), ("GIT_TERMINAL_PROMPT", "0")];
    cmd.current_dir(root).envs(settings);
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

pub fn verified_tool(source: &Path, name: &str) -> Result<Vec<u8>> {
    let exe = std::env::current_exe()?.with_file_name(format!("{name}.exe"));
    let input = |key: &str| read(&safe(source, key)?, 1 << 20)?.context("missing BF source");
    let manifest = input("source/forge/Cargo.toml")?;
    let code = input(&format!("source/forge/tools/{name}.rs"))?;
    let bytes = read(&exe, 128 << 20)?.context("missing BF tool")?;
    let identity = checked(Command::new(&exe).arg("--identity"), &[], 10)?;
    ensure!(
        output_line(identity)? == tool_identity(&manifest, &code),
        "rebuild {name}"
    );
    verify_bytes(&exe, Some(&bytes))?;
    Ok(bytes)
}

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
