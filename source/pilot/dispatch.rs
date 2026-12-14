//! BP owns selection and the two personal skills. BF owns its separate profile and project plans.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, apply, checked, checkout, codex_home, directory, git, git_label, lock, output_line,
    read, safe, sha256, verify_bytes, verify_sources,
};
use clap::Parser;
use indexmap::IndexSet;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
};

const LIST: &str = ".runtime/keep-config/repositories.txt";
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
const SOURCES: [(&str, &[u8]); 2] = [
    ("source/pilot/Cargo.toml", include_bytes!("Cargo.toml")),
    ("source/pilot/dispatch.rs", include_bytes!("dispatch.rs")),
];

#[derive(clap::Args)]
struct Targets {
    #[arg(long)]
    candidate: Vec<PathBuf>,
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
    let data = read(&safe(root, LIST)?, LIMIT)?.context("repositories.txt missing")?;
    let list = select(std::str::from_utf8(&data)?, &args.project)?;
    let mut paths = BTreeMap::<String, BTreeSet<PathBuf>>::new();
    let mut rejected = 0;
    for path in &args.candidate {
        match candidate(path) {
            Ok((id, top)) => {
                paths.entry(id).or_default().insert(top);
            }
            Err(_) => rejected += 1,
        }
    }
    let batch = (sha256(&data), &list, args.project, args.candidate, &paths);
    let hash = sha256(&serde_json::to_vec(&batch)?);
    ensure!(
        args.expect.is_none_or(|v| v == hash),
        "repository list, selection or candidates changed"
    );
    let mut rows = Vec::new();
    for id in list {
        let group = paths.remove(&id).unwrap_or_default();
        let row = match group.first() {
            None => json!({"repository":id,"status":"missing"}),
            Some(_) if group.len() > 1 => {
                json!({"repository":id,"status":"ambiguous","candidates":group})
            }
            Some(path) if verify_push(path, &id).is_ok() => {
                json!({"repository":id,"status":"matched","root":path})
            }
            Some(_) => {
                json!({"repository":id,"status":"blocked","reason":"cannot verify unique push target"})
            }
        };
        rows.push(row);
    }
    Ok(json!({"batch_hash":hash,"projects":rows,"rejected_candidates":rejected}))
}

fn select(text: &str, projects: &[String]) -> Result<Vec<String>> {
    let mut list = IndexSet::new();
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let id = repository(line).with_context(|| format!("{LIST} line {}", i + 1))?;
        let pilot = id == "https://github.com/freakybridge/bridgepilot";
        ensure!(!pilot, "BP cannot be a downstream project");
        list.insert(id);
    }
    ensure!(!list.is_empty(), "empty repository list");
    if projects.is_empty() {
        return Ok(list.into_iter().collect());
    }
    let mut names = BTreeMap::<_, Vec<_>>::new();
    for id in &list {
        let name = id.rsplit('/').next().unwrap().to_ascii_lowercase();
        names.entry(name).or_default().push(id);
    }
    let mut selected = IndexSet::new();
    for key in projects {
        let matches = names.get(&key.to_ascii_lowercase()).map(Vec::as_slice);
        let repo = match matches {
            Some([id]) => Some(*id),
            Some(_) => anyhow::bail!("ambiguous name, select a complete URL"),
            None if key.contains(':') => list.get(&repository(key)?),
            None => None,
        };
        selected.insert(repo.context("unknown project")?.clone());
    }
    Ok(selected.into_iter().collect())
}

fn candidate(path: &Path) -> Result<(String, PathBuf)> {
    ensure!(path.is_absolute(), "expected absolute path");
    let (root, top) = checkout(path)?;
    let fetch = query(&root, &["remote", "get-url", "--all", "origin"], &[])?;
    Ok((repository(&fetch)?, top))
}

fn verify_push(root: &Path, id: &str) -> Result<()> {
    let inspect = |args: &[&str]| query(root, args, &[]);
    let branch = inspect(&["symbolic-ref", "--quiet", "HEAD"])?;
    let format = "--format=%(push:remotename)";
    let remote = inspect(&["for-each-ref", format, &branch])?;
    ensure!(
        remote.lines().count() == 1 && !remote.starts_with('-'),
        "no unique push remote"
    );
    let args = ["remote", "get-url", "--push", "--all", &remote];
    let url = inspect(&args)?;
    ensure!(repository(&url)? == id, "unexpected push URL");
    Ok(())
}

fn repository(url: &str) -> Result<String> {
    const INVALID: &str = "expected a repository URL without credentials, query or fragment";
    let (scheme, (host, path)) = if let Some(ssh) = url.strip_prefix("git@") {
        ("https", ssh.split_once(':').context(INVALID)?)
    } else if let Some(ssh) = url.strip_prefix("ssh://git@") {
        ensure!(!ssh.contains(':'), INVALID);
        ("https", ssh.split_once('/').context(INVALID)?)
    } else {
        let (scheme, address) = url.split_once("://").context(INVALID)?;
        ensure!(matches!(scheme, "http" | "https"), INVALID);
        (scheme, address.split_once('/').context(INVALID)?)
    };
    let host = host.to_ascii_lowercase();
    let (domain, port) = host
        .split_once(':')
        .map_or((host.as_str(), None), |(h, p)| (h, Some(p)));
    let github = domain == "github.com";
    ensure!(domain.len() <= 253, INVALID);
    for label in domain.split('.') {
        ensure!(git_label(label, 63), INVALID);
    }
    if let Some(port) = port {
        let digits = port.bytes().all(|b| b.is_ascii_digit());
        ensure!(digits && port.parse::<u16>().is_ok_and(|n| n > 0), INVALID);
    }
    let path = path.strip_suffix('/').unwrap_or(path);
    let path = path.strip_suffix(".git").unwrap_or(path);
    let count = path.split('/').count();
    ensure!((2..=32).contains(&count), INVALID);
    let public = scheme == "https" && port.is_none() && count == 2;
    ensure!(!github || public, INVALID);
    for part in path.split('/') {
        let valid = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
        ensure!(
            !matches!(part, "" | "." | "..") && !part.starts_with('-'),
            INVALID
        );
        ensure!(part.bytes().all(valid), INVALID);
    }
    let mut id = format!("{scheme}://{host}/{path}");
    if github {
        id.make_ascii_lowercase();
    }
    Ok(id)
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
