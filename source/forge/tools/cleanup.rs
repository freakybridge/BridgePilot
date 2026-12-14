//! Windows cleanup by verified handles. Never follow a reparse point or change an ACL.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Entry, Sweep as Plan, attempt, check_path, checkout, counts, directory, exit_on_identity,
    identity, junction, linked, metadata_handle, read, safe, sha256,
};
use clap::Parser;
use serde_json::json;
use std::{
    cmp::Reverse,
    env, fs,
    path::{Path, PathBuf},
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

fn collect(args: &Args, root: &Path) -> Result<Plan> {
    let mut plan = Plan::default();
    for name in &args.evidence {
        let path = safe(root, name)?;
        let invalid = |p: &str| matches!(p, ".runtime" | ".build");
        let lower = bridge_utility::slash(name)?.to_ascii_lowercase();
        ensure!(!lower.split('/').any(invalid), "invalid evidence");
        let bytes = read(&path, 16 << 20)?.context("evidence missing")?;
        ensure!(!bytes.is_empty(), "empty evidence");
        plan.evidence.insert(path, sha256(&bytes));
    }
    let build = root.join(".build");
    let runtime = root.join(".runtime");
    for item in &args.keep {
        ensure!(item.starts_with(".build"), "keep requires .build");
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
        let product = canonical.starts_with(&build) && canonical != build;
        ensure!(product, "invalid product path");
        plan.keep.insert(canonical);
    }
    let image = env::current_exe()?.canonicalize()?;
    let local = image.starts_with(&build);
    let allowed = local || image.starts_with(root.join(".deps"));
    ensure!(allowed, "unexpected cleanup location");
    if local {
        let bin = image.parent().unwrap();
        for name in ["guard_writes.exe", "cleanup.exe", "tools.sha256"] {
            let path = safe(bin, name)?;
            plan.keep.extend(path.try_exists()?.then_some(path));
        }
        plan.keep.insert(image);
    }
    for old in ["config", "download"] {
        let legacy = safe(&runtime, old)?;
        ensure!(!legacy.try_exists()?, "migrate runtime {old} first");
    }
    for name in [".runtime", ".build", ".deps"] {
        let path = safe(root, name)?;
        if !path.try_exists()? {
            continue;
        }
        ensure!(path.is_dir(), "invalid artifact root");
        let id = identity(&metadata_handle(&path)?)?;
        plan.roots.insert(path.clone(), id);
        if name == ".deps" {
            plan.keep.insert(path);
            continue;
        }
        let mut dirs = vec![path];
        while let Some(dir) = dirs.pop() {
            check_path(&dir)?;
            let nested = dir != runtime && dir != build;
            let listing = fs::read_dir(&dir).map_err(Into::into);
            let children = attempt(&mut plan.skipped, &dir, listing, nested)?;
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
                let handle = metadata_handle(&child).map_err(Into::into);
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

fn main() -> Result<()> {
    let code = include_bytes!("cleanup.rs");
    exit_on_identity(include_bytes!("../Cargo.toml"), code);
    let args = Args::parse();
    let (root, _) = checkout(&args.root)?;
    let reviewed = root.parent().is_some() && args.products_reviewed;
    ensure!(reviewed, "review native outputs first");
    let plan = collect(&args, &root)?;
    let hash = plan.digest()?;
    let planned = counts(&plan.entries.iter().collect::<Vec<_>>());
    let mut removed = Vec::new();
    let mut skipped = plan.skipped.clone();
    let link = |e: &Entry| {
        let (target, _) = e.junction.as_ref()?;
        Some(json!({"path":e.path,"target":target,"action":"remove_link_only"}))
    };
    let junctions: Vec<_> = plan.entries.iter().filter_map(link).collect();
    let mut failure = None;
    let status = if let Some(expected) = &args.apply {
        ensure!(*expected == hash, "preview expired, no deletion");
        let result = plan.execute(true, || collect(&args, &root), &mut removed, &mut skipped);
        failure = result.err().map(|e| format!("{e:#}"));
        match failure {
            Some(_) if removed.is_empty() => "blocked",
            None if skipped.is_empty() => "completed",
            _ => "partial",
        }
    } else {
        "preview"
    };
    let out = json!({"status":status,"root":root,"fingerprint":hash,"kept":plan.keep,"planned":planned,
        "removed":counts(&removed),"junctions":junctions,"skipped":skipped,"failure":failure});
    println!("{out}");
    let success = matches!(status, "preview" | "completed");
    ensure!(success, "cleanup incomplete");
    Ok(())
}
