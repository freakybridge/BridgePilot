//! Retirement of the old generated runtime layout. Every deletion is a precise
//! file with receipt-bound bytes; callers incorporate these into their existing
//! snapshot, drift-check and rollback transaction.
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// A directory rename preserves all data, including empty directories. Do not
/// read credentials or enumerate a user's download tree to plan the rename.
pub fn runtime_moves(root: &Path) -> Result<Vec<(String, String)>, String> {
    use crate::artifact_paths::{CONFIG, DOWNLOAD};
    let mut moves = Vec::new();
    for (from, to) in [(".runtime/config", CONFIG), (".runtime/download", DOWNLOAD)] {
        let source = directory_state(root, from)?;
        let target = directory_state(root, to)?;
        if source.is_some() {
            if target.is_some() {
                return Err(format!("runtime migration conflict: both {from} and {to} exist; preserve both"));
            }
            moves.push((from.to_owned(), to.to_owned()));
        }
    }
    Ok(moves)
}

fn directory_state(root: &Path, relative: &str) -> Result<Option<fs::Metadata>, String> {
    let path = crate::managed_paths::safe_join(root, relative, "runtime migration")?;
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() => Ok(Some(metadata)),
        Ok(_) => Err(format!("runtime migration expects a directory: {relative}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot verify {relative}: {e}")),
    }
}

/// Stable across a rename and configuration writes during home installation.
pub fn runtime_directory_id(root: &Path, relative: &str) -> Result<(u64, u64), String> {
    let _metadata = directory_state(root, relative)?.ok_or("runtime directory disappeared")?;
    #[cfg(windows)]
    return crate::artifact_cleanup::windows_file_id(&root.join(relative));
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok((_metadata.dev(), _metadata.ino()))
    }
    #[cfg(not(any(windows, unix)))]
    Err("runtime directory identity unavailable".into())
}

/// Bind the approved source directories to a project-sync plan. A rename
/// transfers their current contents intact, never an older copy of the files.
pub fn runtime_fingerprint(root: &Path, moves: &[(String, String)]) -> Result<String, String> {
    let mut hash = Sha256::new();
    for (from, to) in moves {
        let metadata = directory_state(root, from)?.ok_or("runtime migration source disappeared")?;
        hash.update(format!("{from}:{to}:{:?}:{:?}", metadata.created().ok(), metadata.modified().ok()));
        let (volume, index) = runtime_directory_id(root, from)?;
        hash.update(volume.to_le_bytes());
        hash.update(index.to_le_bytes());
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn move_runtime_dir(root: &Path, from: &str, to: &str) -> Result<(), String> {
    if directory_state(root, from)?.is_none() || directory_state(root, to)?.is_some() {
        return Err(format!("runtime directories changed: {from} -> {to}"));
    }
    rename_new(&root.join(from), &root.join(to))
        .map_err(|e| format!("cannot rename {from} to {to}: {e}"))
}

#[cfg(windows)]
fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (from, to) = (wide(from), wide(to));
    // MoveFileW fails if the destination appeared after the precheck.
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(from.as_ptr(), to.as_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    #[cfg(target_os = "linux")]
    let code = unsafe { libc::renameat2(libc::AT_FDCWD, from.as_ptr(), libc::AT_FDCWD, to.as_ptr(), libc::RENAME_NOREPLACE) };
    #[cfg(target_os = "macos")]
    let code = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    if code != 0 { return Err(std::io::Error::last_os_error()); }
    Ok(())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn rename_new(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("exclusive runtime rename unavailable on this platform"))
}

pub fn migrate_reviewed_runtime(
    root: &Path, moves: &[(String, String)], fingerprint: &str,
) -> Result<(), String> {
    if runtime_moves(root)? != moves || runtime_fingerprint(root, moves)? != fingerprint {
        return Err("runtime migration inputs changed; regenerate plan".into());
    }
    let ids = moves.iter().map(|(from, _)| runtime_directory_id(root, from))
        .collect::<Result<Vec<_>, _>>()?;
    let mut done = 0;
    let result = (|| {
        for (from, to) in moves {
            if runtime_directory_id(root, from)? != ids[done] {
                return Err(format!("runtime directory replaced: {from}"));
            }
            move_runtime_dir(root, from, to)?;
            done += 1;
        }
        if !runtime_moves(root)?.is_empty() {
            return Err("legacy runtime directory reappeared during migration".to_string());
        }
        for ((_, to), id) in moves.iter().zip(&ids) {
            if runtime_directory_id(root, to)? != *id {
                return Err(format!("runtime migration target replaced: {to}"));
            }
        }
        Ok(())
    })();
    if let Err(mut error) = result {
        for ((from, to), id) in moves[..done].iter().zip(&ids).rev() {
            if runtime_directory_id(root, to) != Ok(*id) {
                error.push_str(&format!("; rollback incomplete: preserve changed destination {to}"));
            } else if let Err(e) = move_runtime_dir(root, to, from) {
                error.push_str(&format!("; rollback incomplete: {e}"));
            }
        }
        return Err(error);
    }
    Ok(())
}

pub fn legacy_build_outputs(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut files = crate::artifact_cache::legacy_files(root)?;
    let directory = crate::managed_paths::safe_join(
        root,
        ".runtime/bridgeforge-codex/git-sync-images",
        "legacy images",
    )?;
    if directory.exists() {
        for item in fs::read_dir(&directory).map_err(|e| e.to_string())? {
            let item = item.map_err(|e| e.to_string())?;
            let name = item.file_name().to_string_lossy().into_owned();
            let parts = name
                .strip_suffix(".exe")
                .unwrap_or("")
                .split('-')
                .collect::<Vec<_>>();
            if parts.len() != 3
                || parts[0].len() != 64
                || !parts[0].bytes().all(|b| b.is_ascii_hexdigit())
                || !parts[1..]
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err("unknown legacy runtime image; preserve it".into());
            }
            let bytes = crate::managed_paths::read_metadata(&item.path(), 512 * 1024 * 1024)?
                .ok_or("legacy image disappeared")?;
            if format!("{:x}", Sha256::digest(&bytes)) != parts[0] {
                return Err("legacy runtime image bytes drifted".into());
            }
            files.insert(item.path(), bytes);
        }
    }
    Ok(files)
}

pub fn relocated_build_output(root: &Path, old: &Path) -> Result<PathBuf, String> {
    let relative = old
        .strip_prefix(root.join(".runtime/bridgeforge-codex"))
        .map_err(|e| e.to_string())?;
    crate::managed_paths::safe_join(
        root,
        &format!(
            ".build/bridgeforge/legacy/{}",
            relative.to_string_lossy().replace('\\', "/")
        ),
        "legacy build relocation",
    )
}

pub fn legacy_runtime(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    legacy_runtime_with_owned(root, &BTreeMap::new())
}

pub fn legacy_test_outputs(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let directory = crate::managed_paths::safe_join(
        root,
        crate::artifact_paths::LEGACY_TEST_RECEIPTS,
        "legacy test receipts",
    )?;
    let mut files = BTreeMap::new();
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() => (),
        Ok(_) => return Err("legacy test output root is not a directory; preserve it".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(files),
        Err(error) => return Err(error.to_string()),
    }
    let sample_name = regex::Regex::new(r"^payload_samples/\d{4}-\d{2}-\d{2}T\d{6}\.json$")
        .map_err(|e| e.to_string())?;
    let mut entries = walkdir::WalkDir::new(&directory)
        .follow_links(false)
        .into_iter();
    while let Some(item) = entries.next() {
        let item = item.map_err(|e| e.to_string())?;
        if crate::persistence::is_link_or_reparse(item.path()).map_err(|e| e.to_string())? {
            return Err("legacy test output contains a link".into());
        }
        let relative = item
            .path()
            .strip_prefix(&directory)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        if item.file_type().is_dir() {
            if relative == "receipts.jsonl" || sample_name.is_match(&relative) {
                return Err("legacy test receipt is not a regular file; preserve it".into());
            }
            if !matches!(relative.as_str(), "" | "payload_samples") {
                // Project report directories are opaque: do not inspect their
                // contents or infer ownership from names inside them.
                entries.skip_current_dir();
            }
            continue;
        }
        if !item.file_type().is_file() {
            return Err("legacy test output is not a regular file; preserve it".into());
        }
        if relative != "receipts.jsonl" && !sample_name.is_match(&relative) {
            // Only the legacy record and fixed event-sample names are managed.
            // Other reports stay in place without parsing or reading their bytes.
            continue;
        }
        let bytes = crate::managed_paths::read_metadata(item.path(), 64 * 1024 * 1024)?
            .ok_or("legacy test output disappeared")?;
        if relative == "receipts.jsonl" {
            for line in std::str::from_utf8(&bytes)
                .map_err(|e| e.to_string())?
                .lines()
                .filter(|s| !s.is_empty())
            {
                let value = crate::json::parse_unique_json(line.as_bytes(), "legacy test receipt")?;
                if !value["cmd"].is_string()
                    || !value["kind"].is_string()
                    || !value["ts"].is_string()
                    || !value["sha1"]
                        .as_str()
                        .is_some_and(|s| s.len() == 12 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                {
                    return Err("unknown legacy test receipt format; preserve it".into());
                }
            }
        } else if sample_name.is_match(&relative) {
            crate::json::parse_unique_json(&bytes, "legacy test payload sample")?;
        }
        files.insert(item.path().to_path_buf(), bytes);
    }
    Ok(files)
}

pub fn relocated_test_output(root: &Path, old: &Path) -> Result<PathBuf, String> {
    let relative = old
        .strip_prefix(root.join(crate::artifact_paths::LEGACY_TEST_RECEIPTS))
        .map_err(|e| e.to_string())?;
    crate::managed_paths::safe_join(
        root,
        &format!(
            ".runtime/tests/legacy-test-receipts/{}",
            relative.to_string_lossy().replace('\\', "/")
        ),
        "legacy test relocation",
    )
}

/// Additional project-owned files must be proven by their owning subsystem.
pub fn legacy_runtime_with_owned(
    root: &Path,
    additional: &BTreeMap<PathBuf, Vec<u8>>,
) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let directory = root.join(".codex/bin");
    for ancestor in directory.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(_)
                if crate::persistence::is_link_or_reparse(ancestor)
                    .map_err(|e| e.to_string())? =>
            {
                return Err("legacy runtime traverses a link; preserve it".into());
            }
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
    }
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() => (),
        Ok(_) => return Err("legacy runtime is not a directory; preserve it".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e.to_string()),
    }
    let _ = additional;
    Err("automatic legacy binary fingerprint migration is retired; preserve .codex/bin and review it explicitly".into())
}
