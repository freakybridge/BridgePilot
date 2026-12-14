//! BP owns selection and the two personal skills. BF owns its separate profile and project plans.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, apply, checked, checkout, codex_home, directory, git, lock, output_line, public_block,
    read, safe, sha256, verify_bytes, verify_sources,
};
use clap::Parser;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
};

const ASSETS: &str = include_str!("../forge/installer/assets.toml");
const TEMPLATE: &str = include_str!("../forge/templates/AGENTS.md");
const LIMIT: u64 = 1024 * 1024;
const SKILLS: [(&str, &[u8]); 2] = [
    (
        "bridgepilot-update",
        include_bytes!("skills/bridgepilot-update/SKILL.md"),
    ),
    (
        "bridgepilot-release",
        include_bytes!("skills/bridgepilot-release/SKILL.md"),
    ),
];
const SOURCES: [(&str, &[u8]); 4] = [
    ("source/forge/templates/AGENTS.md", TEMPLATE.as_bytes()),
    ("source/forge/installer/assets.toml", ASSETS.as_bytes()),
    ("source/pilot/Cargo.toml", include_bytes!("Cargo.toml")),
    ("source/pilot/dispatch.rs", include_bytes!("dispatch.rs")),
];

#[derive(clap::Args)]
struct Targets {
    #[arg(long)]
    candidate: Vec<PathBuf>,
    #[arg(long)]
    label: Vec<String>,
    #[arg(long)]
    project: Vec<String>,
    #[arg(long)]
    expect: Option<String>,
}

#[derive(Parser)]
#[command(version)]
enum Action {
    Targets(Targets),
    Install {
        #[arg(long, conflicts_with_all = ["dry_run", "apply"])]
        check: bool,
        #[arg(long, conflicts_with = "apply")]
        dry_run: bool,
        #[arg(long)]
        apply: Option<String>,
    },
}

fn main() -> Result<()> {
    let root = directory(&env::current_dir()?, false)?;
    let result = match Action::parse() {
        Action::Targets(args) => targets(&root, args)?,
        Action::Install {
            check,
            dry_run,
            apply,
        } => install(&root, check, dry_run, apply)?,
    };
    println!("{result}");
    Ok(())
}

fn query(root: &Path, args: &[&str], input: &[u8]) -> Result<String> {
    output_line(checked(git(root)?.args(args), input, 30)?)
}

fn targets(root: &Path, args: Targets) -> Result<Value> {
    verify_sources(root, &SOURCES)?;
    let catalog: Value = toml_edit::de::from_str(ASSETS)?;
    let public = &catalog["root.agents"];
    let digest = sha256(TEMPLATE.as_bytes());
    ensure!(public["sha256"] == digest, "AGENTS source mismatch");
    let mut trusted: Vec<String> = serde_json::from_value(public["history"].clone())?;
    trusted.push(sha256(public_block(TEMPLATE)?.as_bytes()));
    let paired = args.label.is_empty() || args.label.len() == args.candidate.len();
    ensure!(paired, "one label per candidate");
    let mut roots = BTreeMap::<_, BTreeSet<_>>::new();
    let mut rejected = BTreeMap::new();
    for (i, path) in args.candidate.iter().enumerate() {
        ensure!(path.is_absolute(), "expected absolute candidate");
        let top = checkout(path).map(|(_, top)| top).unwrap_or_else(|_| {
            rejected.insert(path.clone(), "not_git_root");
            path.clone()
        });
        let labels = roots.entry(top).or_default();
        if let Some(label) = args.label.get(i).filter(|s| !s.contains([':', '/', '\\'])) {
            labels.insert(label.to_lowercase());
        }
    }
    let mut inventory = BTreeMap::new();
    let mut index = BTreeMap::<String, BTreeSet<_>>::new();
    let mut filters = BTreeSet::new();
    let all = args.project.is_empty();
    for path in roots.keys() {
        if rejected.contains_key(path) {
            continue;
        }
        let origin = query(path, &["remote", "get-url", "--all", "origin"], &[]);
        let Ok((id, fetch)) = origin.and_then(|s| Ok((repository(&s)?, s))) else {
            rejected.insert(path.clone(), "invalid_origin");
            continue;
        };
        if id == "https://github.com/freakybridge/bridgepilot"
            || path.join("source/forge/installer/assets.toml").exists()
        {
            rejected.insert(path.clone(), "factory");
            continue;
        }
        let push = verify_push(path, &id).ok();
        let status = match push {
            None => "blocked",
            Some(_) => enrollment(path, &trusted).unwrap_or("conflict"),
        };
        let name = id.rsplit('/').next().unwrap().to_lowercase();
        if all {
            filters.insert(name.clone());
        }
        for key in [name, id.clone(), path_key(path)] {
            index.entry(key).or_default().insert(path);
        }
        inventory.insert(path, (id, status, push, fetch));
    }
    let mut selected = BTreeSet::new();
    let mut rows = Vec::new();
    for s in &args.project {
        ensure!(!s.trim().is_empty(), "empty selector");
        let key = if Path::new(s).is_absolute() {
            path_key(Path::new(s))
        } else if s.contains(':') {
            repository(s)?
        } else {
            let name = s.to_lowercase();
            // Rejected roots also participate in label ambiguities.
            for (p, _) in roots.iter().filter(|(_, labels)| labels.contains(&name)) {
                let group = inventory
                    .get(p)
                    .map_or_else(|| BTreeSet::from([p]), |v| index[&v.0].clone());
                index.entry(name.clone()).or_default().extend(group);
            }
            name
        };
        filters.insert(key);
    }
    let batch = (&roots, &inventory, &filters, &rejected, all);
    let hash = sha256(&serde_json::to_vec(&batch)?);
    ensure!(args.expect.is_none_or(|v| v == hash), "batch changed");
    for key in filters {
        let group = index.remove(&key).unwrap_or_default();
        match group.first() {
            _ if group.len() > 1 => {
                rows.push(json!({"status":"ambiguous","selector":key,"candidates":group}))
            }
            Some(path) if inventory.contains_key(path) => {
                selected.insert(*path);
            }
            _ => rows.push(json!({"status":"missing","selector":key})),
        }
    }
    for path in &selected {
        let (id, status, push, _) = &inventory[path];
        let duplicate = selected.iter().any(|p| {
            let other = &inventory[p];
            let shared = push
                .as_ref()
                .zip(other.2.as_ref())
                .is_some_and(|(a, b)| a.2 == b.2);
            p != path && (other.0 == *id || shared)
        });
        let state = if duplicate { "ambiguous" } else { status };
        rows.push(json!({"repository":id,"status":state,"root":path}));
    }
    Ok(
        json!({"batch_hash":hash,"projects":rows,"rejected_candidates":rejected.len(),"rejected":rejected}),
    )
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_start_matches(r"\\?\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn enrollment(path: &Path, trusted: &[String]) -> Result<&'static str> {
    let data = read(&path.join("AGENTS.md"), 16 << 20)?.unwrap_or_default();
    let text = std::str::from_utf8(&data)?;
    if text.contains("BRIDGEFORGE:") {
        let public = public_block(text)?.replace("\r\n", "\n");
        ensure!(
            trusted.contains(&sha256(public.as_bytes())),
            "unknown public block"
        );
        return Ok("matched");
    }
    let hook = read(&path.join(".codex/hooks.json"), LIMIT)?.unwrap_or_default();
    let hint = String::from_utf8_lossy(&hook).contains("bridgeforge")
        || path.join(".codex/maintenance/bridgeforge-codex").exists()
        || path.join(".deps/bridgeforge/bin").exists();
    Ok(if hint { "review" } else { "unmanaged" })
}

fn verify_push(root: &Path, id: &str) -> Result<(String, String, String)> {
    let inspect = |args: &[&str]| query(root, args, &[]);
    let branch = inspect(&["symbolic-ref", "--quiet", "HEAD"])?;
    let remote = inspect(&["for-each-ref", "--format=%(push:remotename)", &branch])?;
    ensure!(
        remote.lines().count() == 1 && !remote.starts_with('-'),
        "no unique push remote"
    );
    let url = inspect(&["remote", "get-url", "--push", "--all", &remote])?;
    ensure!(repository(&url)? == id, "unexpected push URL");
    let common = inspect(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    Ok((branch, url, common.to_lowercase()))
}

fn repository(url: &str) -> Result<String> {
    const INVALID: &str = "invalid or credentialed repository URL";
    let address = regex::Regex::new(
        r"^(https?://|ssh://git@)([A-Za-z0-9.-]+)(:[0-9]+)?/([A-Za-z0-9._/-]+?)/?$",
    )?;
    let normalized = url
        .strip_prefix("git@")
        .and_then(|s| s.split_once(':'))
        .filter(|(host, _)| !host.contains('/'))
        .map(|(h, p)| format!("ssh://git@{h}/{p}"));
    let f = address
        .captures(normalized.as_deref().unwrap_or(url))
        .context(INVALID)?;
    let host = f[2].to_ascii_lowercase();
    let port = f.get(3).map_or("", |p| p.as_str());
    let path = f[4].strip_suffix(".git").unwrap_or(&f[4]);
    if let Some(n) = port.strip_prefix(':') {
        let valid = f[1].starts_with("http") && n.parse::<u16>().is_ok_and(|v| v > 0);
        ensure!(valid, INVALID);
    }
    let labels = host.split('.').all(|s| bridge_utility::git_label(s, 63));
    ensure!(host.len() <= 253 && labels, INVALID);
    let mut parts = path.split('/');
    let count = parts.clone().count();
    let valid = parts.all(|s| !matches!(s, "" | "." | "..") && !s.starts_with('-'));
    ensure!((2..=32).contains(&count) && valid, INVALID);
    let protocol = f[1].replace("ssh://git@", "https://");
    if host == "github.com" {
        let public = protocol == "https://" && port.is_empty() && count == 2;
        ensure!(public, INVALID);
        return Ok(format!("https://github.com/{path}").to_ascii_lowercase());
    }
    Ok(format!("{protocol}{host}{port}/{path}"))
}

fn skill_changes(root: &Path, home: &Path, check: bool) -> Result<Vec<Change>> {
    verify_sources(root, &SOURCES)?;
    let mut changes = Vec::new();
    for (name, data) in SKILLS {
        let file = format!("skills/{name}/SKILL.md");
        let source = format!("source/pilot/{file}");
        ensure!(data.len() as u64 <= LIMIT, "oversize skill: {name}");
        verify_bytes(&safe(root, &source)?, Some(data))
            .with_context(|| format!("rebuild to use current {name}"))?;
        let path = safe(home, file)?;
        let before = read(&path, LIMIT)?;
        if before.as_deref() == Some(data) {
            continue;
        }
        ensure!(!check, "missing or changed: {name}");
        if let Some(old) = &before {
            let oid = query(root, &["hash-object", "--no-filters", "--stdin"], old)?;
            let history = query(root, &["rev-list", "--objects", "HEAD", "--", &source], &[])?;
            let known = history
                .lines()
                .any(|l| l.split_once(' ') == Some((&oid, &source)));
            ensure!(known, "unrecognized or edited skill preserved: {name}");
        }
        changes.push(Change::new(path, before, Some(data.to_vec())));
    }
    Ok(changes)
}

fn install(root: &Path, check: bool, preview: bool, expected: Option<String>) -> Result<Value> {
    let home = codex_home()?;
    let mut changes = skill_changes(root, &home, check)?;
    let legacy = safe(&home, "skills/.bridgepilot.lock")?;
    let mut review = Vec::new();
    let old = ".runtime/keep-config/repositories.txt";
    if !std::fs::symlink_metadata(root.join(old))
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        review.push(old);
    }
    if let Some(data) = read(&legacy, LIMIT)? {
        if data.is_empty() && !check {
            changes.push(Change::new(legacy, Some(data), None));
        } else {
            review.push(if data.is_empty() {
                "pending: skills/.bridgepilot.lock"
            } else {
                "protected: modified skills/.bridgepilot.lock"
            });
        }
    }
    let files: Vec<_> = changes.iter().map(|c| json!({
        "path":c.path,"before":c.before.as_deref().map(sha256),"after":c.after.as_deref().map(sha256)
    })).collect();
    let fingerprint = sha256(&serde_json::to_vec(&(
        &home,
        &files,
        &review,
        SKILLS.map(|(_, s)| sha256(s)),
    ))?);
    ensure!(expected.is_none_or(|s| s == fingerprint), "BP plan changed");
    let mut status = "current";
    let mut backup = None;
    if !changes.is_empty() && !check && !preview {
        let _lock = lock(&safe(&home, "bridgepilot/install.lock")?)?;
        let dir = safe(&home, format!("bridgepilot/backup-{fingerprint}"))?;
        for c in &changes {
            c.verify(&c.before)?;
            if let Some(data) = &c.before {
                bridge_utility::single_file(&c.path)?;
                bridge_utility::backup(&safe(&dir, c.path.strip_prefix(&home)?)?, data)?;
                backup = Some(dir.clone());
            }
        }
        if backup.is_some() {
            bridge_utility::backup(&dir.join("restore.json"), &serde_json::to_vec(&files)?)?;
        }
        apply(&changes, || {
            for c in &changes {
                c.verify(&c.after)?;
            }
            skill_changes(root, &home, true).map(drop)
        })
        .with_context(|| format!("BP recovery path: {}", dir.display()))?;
        status = "applied";
    } else if !changes.is_empty() {
        status = "planned";
    }
    Ok(
        json!({"status":status,"skills":SKILLS.map(|(n,_)|n),"changed":changes.len(),"skills_root":home.join("skills"),
            "changes":files,"fingerprint":fingerprint,"review":review,"backup":backup}),
    )
}
