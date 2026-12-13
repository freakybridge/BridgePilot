//! Windows cleanup by verified handles. Never follow a reparse point or change an ACL.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    check_path, checkout, directory, exit_on_identity, file_info, linked, open_entry, read, safe,
    sha256, win32,
};
use clap::Parser;
use serde::Serialize;
use serde_json::json;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    env,
    fs::{self, File},
    io,
    os::windows::{fs::MetadataExt, io::AsRawHandle},
    path::{Path, PathBuf},
};
use sysinfo::{ProcessRefreshKind, RefreshKind, System, UpdateKind};
use windows_sys::Win32::{
    Foundation::GENERIC_READ,
    Storage::FileSystem::*,
    System::{
        IO::{DeviceIoControl, OVERLAPPED},
        Ioctl::FSCTL_GET_REPARSE_POINT,
        SystemServices::IO_REPARSE_TAG_MOUNT_POINT,
    },
};

#[derive(Parser)]
#[command(version)]
struct Args {
    #[arg(long, default_value = ".")]
    root: PathBuf,
    #[arg(long)]
    products_reviewed: bool,
    #[arg(long, required = true)]
    evidence: Vec<PathBuf>,
    #[arg(long)]
    keep: Vec<PathBuf>,
    #[arg(long, conflicts_with = "apply")]
    dry_run: bool,
    #[arg(long)]
    apply: Option<String>,
}

type Id = (u32, u64);

#[derive(Debug, Serialize, PartialEq)]
struct Entry {
    path: PathBuf,
    id: Id,
    directory: bool,
    len: u64,
    modified: u64,
    created: u64,
    junction: Option<(String, String)>,
}

fn metadata_handle(path: &Path) -> io::Result<File> {
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    open_entry(path, FILE_READ_ATTRIBUTES, share)
}

fn identity(f: &File) -> io::Result<Id> {
    let info = file_info(f)?;
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok((info.dwVolumeSerialNumber, index))
}

fn junction(file: &File) -> Result<(String, String)> {
    let mut data = vec![0u8; 16 * 1024];
    let mut size = 0;
    win32(unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_GET_REPARSE_POINT,
            std::ptr::null(),
            0,
            data.as_mut_ptr().cast(),
            data.len() as u32,
            &mut size,
            std::ptr::null_mut(),
        )
    })?;
    data.truncate(size as usize);
    ensure!(data.len() >= 16, "truncated reparse data");
    let tag = u32::from_le_bytes(data[..4].try_into()?);
    ensure!(
        tag == IO_REPARSE_TAG_MOUNT_POINT,
        "unsupported reparse type"
    );
    let word = |n: usize| u16::from_le_bytes([data[n], data[n + 1]]) as usize;
    let start = 16 + word(8);
    let end = start + word(10);
    let aligned = start % 2 == 0 && end % 2 == 0;
    let bounds = word(4) + 8 == data.len() && end <= data.len();
    ensure!(aligned && bounds, "invalid junction");
    let units = data[start..end]
        .chunks_exact(2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .collect::<Vec<_>>();
    let target = String::from_utf16(&units)?;
    let local = target
        .strip_prefix(r"\??\")
        .context("non-local reparse point")?;
    let bytes = local.as_bytes();
    ensure!(
        bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1..3] == *b":\\",
        "volume mount or non-local target"
    );
    Ok((local.to_string(), sha256(&data)))
}

impl Entry {
    fn capture(path: &Path, file: &File) -> Result<Self> {
        let meta = file.metadata()?;
        let directory = meta.file_attributes() & FILE_ATTRIBUTE_DIRECTORY != 0;
        ensure!(directory || meta.is_file(), "unsupported object");
        let junction = if linked(&meta) {
            ensure!(directory, "file reparse point");
            Some(junction(file)?)
        } else {
            None
        };
        Ok(Self {
            path: path.into(),
            id: identity(file)?,
            directory,
            len: meta.len(),
            modified: meta.last_write_time(),
            created: meta.creation_time(),
            junction,
        })
    }

    fn guard(&self) -> Result<File> {
        let mode = DELETE | FILE_READ_ATTRIBUTES | if self.directory { 0 } else { GENERIC_READ };
        let file = open_entry(&self.path, mode, FILE_SHARE_READ)?;
        ensure!(Self::capture(&self.path, &file)? == *self, "entry changed");
        if !self.directory {
            let flags = LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY;
            let mut overlap = OVERLAPPED::default();
            let handle = file.as_raw_handle();
            win32(unsafe { LockFileEx(handle, flags, 0, 1, 0, &mut overlap) })
                .context("active lock")?;
        }
        Ok(file)
    }

    fn remove(&self, file: File) -> Result<()> {
        check_path(self.path.parent().unwrap())?;
        let current = Self::capture(&self.path, &metadata_handle(&self.path)?)?;
        if self.directory && self.junction.is_none() {
            let same = current.id == self.id && current.junction.is_none();
            ensure!(same, "directory changed");
            let empty = fs::read_dir(&self.path)?.next().is_none();
            ensure!(empty, "directory nonempty");
        } else {
            ensure!(current == *self, "file or junction changed");
        }
        // Delete this name only. Surviving hard links keep their original attributes.
        let info = FILE_DISPOSITION_INFO_EX {
            Flags: FILE_DISPOSITION_FLAG_DELETE
                | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS
                | FILE_DISPOSITION_FLAG_FORCE_IMAGE_SECTION_CHECK
                | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
        };
        win32(unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfoEx,
                (&info as *const FILE_DISPOSITION_INFO_EX).cast(),
                size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
            )
        })?;
        drop(file);
        let remaining = fs::symlink_metadata(&self.path);
        let gone = remaining.is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
        ensure!(gone, "removal unconfirmed");
        Ok(())
    }
}

#[derive(Default, Serialize, PartialEq)]
struct Counts {
    files: usize,
    directories: usize,
    junctions: usize,
    bytes: u64,
}

impl Counts {
    fn count(&mut self, e: &Entry) {
        if e.junction.is_some() {
            self.junctions += 1
        } else if e.directory {
            self.directories += 1
        } else {
            self.files += 1;
            self.bytes += e.len
        }
    }
}

#[derive(Default, Serialize)]
struct Plan {
    roots: BTreeMap<PathBuf, Id>,
    evidence: BTreeMap<PathBuf, String>,
    keep: BTreeSet<PathBuf>,
    entries: Vec<Entry>,
    skipped: Skips,
}

type Skips = BTreeMap<PathBuf, String>;

// Only OS access denial can be partial. Busy objects and changed identities abort cleanup.
fn attempt<T>(
    skips: &mut Skips,
    path: &Path,
    result: Result<T, impl Into<anyhow::Error>>,
    allow: bool,
) -> Result<Option<T>> {
    match result.map_err(Into::into) {
        Ok(value) => Ok(Some(value)),
        Err(e) => {
            let cause = e.downcast_ref::<io::Error>();
            if !allow || cause.and_then(io::Error::raw_os_error) != Some(5) {
                return Err(e).with_context(|| path.display().to_string());
            }
            skips.insert(path.into(), e.to_string());
            Ok(None)
        }
    }
}

fn collect(args: &Args, root: &Path) -> Result<Plan> {
    let mut plan = Plan::default();
    for name in &args.evidence {
        let path = safe(root, name)?;
        let artifact = |p: &std::ffi::OsStr| {
            p.eq_ignore_ascii_case(".build") || p.eq_ignore_ascii_case(".runtime")
        };
        ensure!(!name.iter().any(artifact), "invalid evidence");
        let bytes = read(&path, 16 << 20)?.context("evidence missing")?;
        ensure!(!bytes.is_empty(), "empty evidence");
        plan.evidence.insert(path, sha256(&bytes));
    }
    let build = root.join(".build");
    let runtime = root.join(".runtime");
    for item in &args.keep {
        ensure!(
            item.starts_with(".build"),
            "only exact .build paths may be kept"
        );
        let parent = safe(root, item.parent().context("missing product parent")?)?;
        let leaf = item.file_name().context("missing product name")?;
        let path = directory(&parent, false)?.join(leaf);
        let meta = fs::symlink_metadata(&path)?;
        let canonical = if linked(&meta) {
            let file = metadata_handle(&path)?;
            junction(&file)?;
            let id = identity(&file)?;
            // Look up the actual leaf without following its target or relying on input case.
            let mut found = None;
            for item in fs::read_dir(path.parent().unwrap())? {
                let item = item?;
                if linked(&item.metadata()?) && identity(&metadata_handle(&item.path())?)? == id {
                    found = Some(item.path());
                    break;
                }
            }
            found.context("missing product junction")?
        } else {
            path.canonicalize()?
        };
        ensure!(
            canonical.starts_with(&build) && canonical != build,
            "invalid product path"
        );
        plan.keep.insert(canonical);
    }
    let image = env::current_exe()?.canonicalize()?;
    if image.starts_with(&build) {
        let bin = image.parent().unwrap();
        for name in ["guard_writes.exe", "cleanup.exe", "tools.sha256"] {
            let file = safe(bin, name)?;
            if file.try_exists()? {
                plan.keep.insert(file);
            }
        }
        plan.keep.insert(image);
    } else {
        ensure!(
            image.starts_with(root.join(".deps")),
            "unexpected cleanup location"
        );
    }
    for old in ["config", "download"] {
        ensure!(
            !safe(&runtime, old)?.try_exists()?,
            "migrate legacy runtime {old} before cleanup"
        );
    }
    for name in [".runtime", ".build", ".deps"] {
        let path = safe(root, name)?;
        if !path.try_exists()? {
            continue;
        }
        ensure!(path.is_dir(), "invalid artifact root");
        plan.roots
            .insert(path.clone(), identity(&metadata_handle(&path)?)?);
        if name == ".deps" {
            plan.keep.insert(path);
            continue;
        }
        let mut dirs = vec![path];
        while let Some(dir) = dirs.pop() {
            check_path(&dir)?;
            let nested = dir != runtime && dir != build;
            let children = attempt(&mut plan.skipped, &dir, fs::read_dir(&dir), nested)?;
            let Some(children) = children else { continue };
            for item in children {
                let child = item?.path();
                let leaf = child.file_name().unwrap();
                let name = leaf.to_str().context("invalid filename")?;
                if dir == runtime && name.to_ascii_lowercase().starts_with("keep-") {
                    plan.keep.insert(child);
                    continue;
                }
                let next = plan.keep.range(child.clone()..).next();
                if next == Some(&child) {
                    continue;
                }
                let protects_child = next.is_some_and(|k| k.starts_with(&child));
                let handle = metadata_handle(&child);
                let file = attempt(&mut plan.skipped, &child, handle, !protects_child)?;
                let Some(file) = file else { continue };
                let entry =
                    Entry::capture(&child, &file).with_context(|| child.display().to_string())?;
                if entry.directory && entry.junction.is_none() {
                    dirs.push(child)
                }
                if !protects_child {
                    plan.entries.push(entry)
                }
            }
        }
    }
    plan.entries.sort_by_cached_key(|e| {
        let depth = Reverse(e.path.components().count());
        (e.directory, depth, e.path.clone())
    });
    Ok(plan)
}

impl Plan {
    fn digest(&self) -> Result<String> {
        Ok(sha256(&serde_json::to_vec(self)?))
    }

    fn execute(
        &self,
        args: &Args,
        root: &Path,
        removed: &mut Counts,
        skipped: &mut Skips,
    ) -> Result<()> {
        let mut anchors = Vec::new();
        for (path, id) in &self.roots {
            let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
            let f = open_entry(path, FILE_READ_ATTRIBUTES, share)?;
            ensure!(
                !linked(&f.metadata()?) && identity(&f)? == *id,
                "artifact root changed"
            );
            anchors.push(f);
        }
        let mut ids = BTreeMap::<Id, usize>::new();
        for e in self.entries.iter().filter(|e| !e.directory) {
            *ids.entry(e.id).or_default() += 1;
        }
        let system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_processes(ProcessRefreshKind::nothing().with_exe(UpdateKind::Always)),
        );
        for (pid, process) in system.processes() {
            if let Some(image) = process.exe()
                && let Ok(f) = metadata_handle(image)
                && let Ok(id) = identity(&f)
            {
                ensure!(
                    !ids.contains_key(&id),
                    "active process {pid} uses a cleanup target"
                );
            }
        }
        // Successful locks and access denials both mark that identity as inspected.
        let mut guards = BTreeMap::new();
        for e in &self.entries {
            if skipped.contains_key(&e.path) || guards.contains_key(&e.id) {
                continue;
            }
            let guard = attempt(skipped, &e.path, e.guard(), true).context("busy or changed")?;
            if guard.is_some() && ids.get(&e.id).is_some_and(|n| *n > 1) {
                let share = FILE_SHARE_READ | FILE_SHARE_DELETE;
                let anchor = open_entry(&e.path, GENERIC_READ, share)?;
                ensure!(identity(&anchor)? == e.id, "hard link changed");
                anchors.push(anchor);
            }
            guards.insert(e.id, guard);
        }
        ensure!(
            Some(collect(args, root)?.digest()?) == args.apply,
            "cleanup inputs changed"
        );
        let blocked = |path: &Path, skipped: &Skips| {
            skipped
                .keys()
                .any(|s| s.starts_with(path) || path.starts_with(s))
        };
        for e in &self.entries {
            if blocked(&e.path, skipped) {
                continue;
            }
            let file = guards.remove(&e.id).flatten().map_or_else(|| e.guard(), Ok);
            let result = file.and_then(|f| e.remove(f));
            if attempt(skipped, &e.path, result, true)?.is_some() {
                removed.count(e);
            }
        }
        drop((guards, anchors));
        let remaining = collect(args, root)?;
        let known = remaining.entries.iter().all(|e| blocked(&e.path, skipped));
        ensure!(known, "new content preserved");
        Ok(())
    }
}

fn main() -> Result<()> {
    let code = include_bytes!("cleanup.rs");
    exit_on_identity(include_bytes!("../Cargo.toml"), code);
    let args = Args::parse();
    let (root, _) = checkout(&args.root)?;
    ensure!(
        root.parent().is_some() && args.products_reviewed,
        "review native outputs first"
    );
    let plan = collect(&args, &root)?;
    let hash = plan.digest()?;
    let mut planned = Counts::default();
    let mut removed = Counts::default();
    let mut junctions = Vec::new();
    let mut skipped = plan.skipped.clone();
    for entry in &plan.entries {
        planned.count(entry);
        if let Some((target, _)) = &entry.junction {
            junctions.push(json!({"path":entry.path,"target":target,"action":"remove_link_only"}));
        }
    }
    let mut failure = None;
    let status = if let Some(expected) = &args.apply {
        ensure!(*expected == hash, "preview expired, no deletion");
        let result = plan.execute(&args, &root, &mut removed, &mut skipped);
        failure = result.err().map(|e| format!("{e:#}"));
        match failure {
            Some(_) if removed == Counts::default() => "blocked",
            None if skipped.is_empty() => "completed",
            _ => "partial",
        }
    } else {
        "preview"
    };
    println!(
        "{}",
        json!({"status":status,"root":root,"fingerprint":hash,"kept":plan.keep,"planned":planned,
        "removed":removed,"junctions":junctions,"skipped":skipped,"failure":failure})
    );
    ensure!(
        matches!(status, "preview" | "completed"),
        "cleanup incomplete"
    );
    Ok(())
}
