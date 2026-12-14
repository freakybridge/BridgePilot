//! BP owns selection and the two personal skills. BF owns its separate profile and project plans.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, Run, apply, checked, checkout, codex_home, directory, git, output_line, public_block,
    read, report, safe, sha256, verify_bytes, verify_sources,
};
use clap::Parser;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
    process::Command,
};

const ASSETS: &str = include_str!("../forge/installer/assets.toml");
const TEMPLATE: &str = include_str!("../forge/templates/AGENTS.md");
const LIMIT: u64 = 1024 * 1024;
const MEMORY_ACCOUNT: &str = "freakybridge";
const UPDATE: &[u8] = include_bytes!("skills/bridgepilot-update/SKILL.md");
const RELEASE: &[u8] = include_bytes!("skills/bridgepilot-release/SKILL.md");
const SKILLS: [(&str, &[u8]); 2] = [
    ("bridgepilot-update", UPDATE),
    ("bridgepilot-release", RELEASE),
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
    Install(Run),
    Source(Run),
    /// Complete BP setup with immediate two-way sync and a 15-minute task for the BP account.
    Memory {
        #[arg(long, conflicts_with_all=["check","owner"])]
        dry_run: bool,
        #[arg(long, conflicts_with = "owner")]
        check: bool,
        #[arg(long, requires = "accept_share")]
        owner: Option<String>,
        #[arg(long, requires = "owner")]
        accept_share: bool,
        #[arg(long, requires = "owner")]
        device: Option<String>,
    },
}

fn main() -> Result<()> {
    let root = directory(&env::current_dir()?, false)?;
    match Action::parse() {
        Action::Targets(args) => report(targets(&root, args), false),
        Action::Source(run) => report(source(&root, run), false),
        Action::Install(run) => report(install(&root, &run), run.check),
        Action::Memory {
            dry_run,
            check,
            owner,
            device,
            ..
        } => memory(&root, dry_run, check, owner, device),
    }
}

fn memory(
    root: &Path,
    dry: bool,
    check: bool,
    owner: Option<String>,
    device: Option<String>,
) -> Result<()> {
    let home = codex_home()?;
    skill_changes(root, &home, true)?;
    let exe = safe(&home, "bridgeforge/bin/sync_memory.exe")?;
    let build = safe(root, ".build/bridgeforge/cargo/release/sync_memory.exe")?;
    let bytes = read(&build, 128 * LIMIT)?.context("build BF first")?;
    let input = |file: &str| read(&safe(root, file)?, LIMIT)?.context("missing BF input");
    let receipt = safe(&home, "bridgeforge/bin/tools.sha256")?;
    let receipt: Value =
        serde_json::from_slice(&read(&receipt, LIMIT)?.context("install BF first")?)?;
    ensure!(
        receipt["tool.sync_memory"] == sha256(&bytes),
        "BF receipt mismatch"
    );
    let call = |args: &[&str]| -> Result<String> {
        verify_bytes(&exe, Some(&bytes))?;
        let timeout = if args[0] == "ensure" { 600 } else { 75 };
        let out = bridge_utility::run(Command::new(&exe).args(args), &[], timeout)?;
        ensure!(
            out.status.success(),
            "Memory {} failed: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        );
        output_line(out.stdout)
    };
    let expected = bridge_utility::tool_identity(
        &input("source/forge/Cargo.toml")?,
        &input("source/forge/tools/sync_memory.rs")?,
    );
    ensure!(call(&["--identity"])? == expected, "rebuild BF");
    let status = || -> Result<Value> { Ok(serde_json::from_str(&call(&["status"])?)?) };
    let mut info = status()?;
    let mut result = Value::Null;
    let auth = info["authorization"]
        .as_str()
        .context("missing Memory status")?;
    if !dry && !check && matches!(auth, "unconfigured" | "manual" | "automatic") {
        let mut args = vec!["ensure"];
        if let Some(ref name) = owner {
            args.extend(["--owner", name, "--accept-share"]);
        } else if auth == "unconfigured"
            || (auth == "manual" && info["schedule"]["status"] == "missing")
        {
            args.extend(["--account", MEMORY_ACCOUNT]);
        }
        if let Some(ref name) = device {
            args.extend(["--device", name]);
        }
        result = serde_json::from_str(&call(&args)?)?;
        info = status()?;
    }
    let ready = info["ready"] == true;
    println!(
        "{}",
        json!({"memory":info,"operation":result,"ready":ready})
    );
    ensure!(
        dry || ready,
        "Memory not ready; see authorization and schedule"
    );
    Ok(())
}

fn query(root: &Path, args: &[&str], input: &[u8]) -> Result<String> {
    output_line(checked(git(root)?.args(args), input, 30)?)
}

fn official(root: &Path) -> Result<String> {
    let url = "https://github.com/freakybridge/BridgePilot.git";
    let q = |args: &[&str]| query(root, args, &[]);
    let db = safe(root, ".git")?;
    ensure!(db.is_dir(), "standalone Git checkout required");
    let alternate = "objects/info/alternates";
    let share = [alternate, "commondir", "worktrees", "modules"];
    let private = share.iter().all(|k| bridge_utility::absent(&db.join(k)));
    ensure!(private, "shared Git data");
    checkout(root)?;
    let head = q(&["rev-parse", "HEAD"])?;
    let raw_url = ["config", "--local", "--get-all", "remote.origin.url"];
    let checks: &[(&[&str], &str)] = &[
        (&["remote"], "origin"),
        (&raw_url, url),
        (&["remote", "get-url", "--all", "origin"], url),
        (&["remote", "get-url", "--push", "--all", "origin"], url),
        (&["symbolic-ref", "HEAD"], "refs/heads/main"),
        (&["rev-parse", "refs/remotes/origin/main"], &head),
        (&["status", "--porcelain", "-uall"], ""),
    ];
    for (args, expected) in checks {
        ensure!(q(args)? == *expected, "unexpected source state: {args:?}");
    }
    let flags = q(&["ls-files", "-v", "-z"])?;
    let visible = flags.split_terminator('\0').all(|s| s.starts_with("H "));
    ensure!(visible, "hidden changes");
    Ok(head)
}

fn source(root: &Path, run: Run) -> Result<Value> {
    use bridge_utility::{Entry, Sweep, absent, dir_id, metadata_handle, slash};
    let no_files = run.retire.is_empty() && run.preserve.is_empty();
    ensure!(no_files, "source does not accept file choices");
    let home = codex_home()?;
    let source = safe(&home, "bridgeforge/source")?;
    let bin = root.join(".build/bridgepilot");
    let installed = env::current_exe()?.canonicalize()?.starts_with(bin);
    let local = directory(&source, false)? == root && installed;
    ensure!(local, "use installed source and maintenance tool");
    let verify = || skill_changes(root, &home, true).and_then(|_| official(root));
    let head = verify()?;
    let user = PathBuf::from(env::var_os("USERPROFILE").context("USERPROFILE")?);
    let old = user.join(".bridgepilot-source");
    if run.check || home != user.join(".codex") || absent(&old) {
        return Ok(json!({"status":"current","source":source,"commit":head}));
    }
    let old = directory(&old, false)?;
    let git = |args: &[&str]| query(&old, args, &[]);
    let names = ["config", "--local", "--no-includes", "--name-only", "-l"];
    let allowed = regex::Regex::new(
        r"^(core\.(repositoryformatversion|filemode|bare|logallrefupdates|symlinks|ignorecase|longpaths)|remote\.origin\.(url|fetch)|branch\.main\.(remote|merge))$",
    )?;
    let known = git(&names)?.lines().all(|s| allowed.is_match(s));
    ensure!(known, "local Git configuration");
    let prior = official(&old)?;
    query(root, &["merge-base", "--is-ancestor", &prior, &head], &[])?;
    let commits = git(&["rev-list", "--count", "--all", "--reflog", "--not", "HEAD"])?;
    ensure!(commits == "0", "local commits");
    let refs = ["for-each-ref", "--format=%(refname) %(objectname)"];
    let new = query(root, &refs, &[])?;
    let main = regex::Regex::new(r"^refs/(heads/main|remotes/origin/(HEAD|main)) ")?;
    for r in git(&refs)?.lines() {
        let shared = r.starts_with("refs/tags/") && new.lines().any(|s| s == r);
        ensure!(main.is_match(r) || shared, "private Git ref");
    }
    let tracked = git(&["ls-files", "-z"])?;
    let tracked: BTreeSet<_> = tracked.split_terminator('\0').collect();
    let owned = regex::RegexSet::new([
        r"^\.git/(HEAD|ORIG_HEAD|FETCH_HEAD|COMMIT_EDITMSG|description|index|config|packed-refs|bridgeforge-git-sync\.lock|info/exclude|hooks/[^/]+\.sample)$",
        r"^\.git/(objects/([0-9a-f]{2}/[0-9a-f]{38}|pack/pack-[0-9a-f]{40}\.(idx|pack|rev)|info/commit-graph)|logs/HEAD|(logs/)?refs/(heads/main|remotes/origin/(HEAD|main)|tags/.+))$",
        r"^\.build/(bridgepilot/(bundles|cargo)|bridgeforge/(artifact-cache|bin|cargo|transient)|native-release)/",
        r"^\.build/bridgeforge/public-ready\.json$",
        r"^\.runtime/(bridgeforge-codex/(native-release/|release-preparation/|project-sync\.lock$)|bridgepilot-source-update/receipt\.json$|tests/project-workflows/codex-[a-f0-9]{32}/)",
    ])?;
    let templates = regex::Regex::new(r"^\.git/(description|info/exclude|hooks/)")?;
    let scan = |initial: bool| -> Result<Sweep> {
        let mut plan = Sweep::default();
        ensure!(verify()? == head, "new source changed");
        let pin = json!([dir_id(root)?, head, prior]);
        plan.evidence.insert(root.into(), pin.to_string());
        let tree = walkdir::WalkDir::new(&old).follow_root_links(false);
        for entry in tree.contents_first(true).sort_by_file_name() {
            let path = entry?.into_path();
            let key = slash(path.strip_prefix(&old)?)?;
            let e = Entry::capture(&path, &metadata_handle(&path)?)?;
            let nested = key.to_ascii_lowercase().ends_with("/.git");
            ensure!(!nested && e.junction.is_none(), "link or nested repository");
            let known = e.directory || tracked.contains(key.as_str()) || owned.is_match(&key);
            ensure!(known, "local file preserved: {key}");
            if initial && templates.is_match(&key) {
                verify_bytes(&path, read(&root.join(&key), LIMIT)?.as_deref())?;
            }
            plan.entries.push(e);
        }
        Ok(plan)
    };
    let plan = scan(true)?;
    let hash = plan.digest()?;
    let mut status = "planned";
    let mut removed = Vec::new();
    if let Some(expected) = run.apply {
        ensure!(expected == hash, "stale source plan");
        let _lock = bridge_utility::profile_lock(&home)?;
        let locked = || scan(false);
        let result = plan.execute(false, locked, &mut removed, &mut BTreeMap::new());
        result.with_context(|| format!("old checkout: removed {} entries", removed.len()))?;
        ensure!(absent(&old), "incomplete retirement");
        status = "applied";
    }
    let result = json!({"status":status,"source":source,"commit":head,"retire":old,"prior":prior,
        "fingerprint":hash,"entries":plan.entries.len(),"removed":removed.len()});
    Ok(result)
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
                let group = inventory.get(p).map(|v| index[&v.0].clone());
                let group = group.unwrap_or_else(|| BTreeSet::from([p]));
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
        if group.len() > 1 {
            rows.push(json!({"status":"ambiguous","selector":key,"candidates":group}));
        } else if let Some(path) = group.first().filter(|p| inventory.contains_key(**p)) {
            selected.insert(*path);
        } else {
            rows.push(json!({"status":"missing","selector":key}));
        }
    }
    for path in &selected {
        let (id, status, push, _) = &inventory[path];
        let duplicate = selected.iter().any(|p| {
            let (other, _, dest, _) = &inventory[p];
            let endpoints = push.as_ref().zip(dest.as_ref());
            let shared = endpoints.is_some_and(|(a, b)| a.2 == b.2);
            p != path && (other == id || shared)
        });
        let state = if duplicate { "ambiguous" } else { status };
        rows.push(json!({"repository":id,"status":state,"root":path}));
    }
    let count = rejected.len();
    Ok(json!({"batch_hash":hash,"projects":rows,"rejected_candidates":count,"rejected":rejected}))
}

fn path_key(path: &Path) -> String {
    let key = path.to_string_lossy().replace('/', "\\");
    let plain = key.trim_start_matches(r"\\?\");
    plain.trim_end_matches('\\').to_lowercase()
}

fn enrollment(path: &Path, trusted: &[String]) -> Result<&'static str> {
    let data = read(&path.join("AGENTS.md"), 16 << 20)?.unwrap_or_default();
    let text = std::str::from_utf8(&data)?;
    if text.contains("BRIDGEFORGE:") {
        let public = public_block(text)?.replace("\r\n", "\n");
        let digest = sha256(public.as_bytes());
        ensure!(trusted.contains(&digest), "unknown public block");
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
    let unique = remote.lines().count() == 1 && !remote.starts_with('-');
    ensure!(unique, "no unique push remote");
    let url = inspect(&["remote", "get-url", "--push", "--all", &remote])?;
    ensure!(repository(&url)? == id, "unexpected push URL");
    let common = inspect(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    Ok((branch, url, common.to_lowercase()))
}

fn repository(url: &str) -> Result<String> {
    const INVALID: &str = "invalid or credentialed repository URL";
    let pattern = r"^(https?://|ssh://git@)([A-Za-z0-9.-]+)(:[0-9]+)?/([A-Za-z0-9._/-]+?)/?$";
    let address = regex::Regex::new(pattern)?;
    let ssh = url.strip_prefix("git@").and_then(|s| s.split_once(':'));
    let valid = ssh.filter(|(h, _)| !h.contains('/'));
    let ssh = valid.map(|(h, p)| format!("ssh://git@{h}/{p}"));
    let source = ssh.as_deref().unwrap_or(url);
    let f = address.captures(source).context(INVALID)?;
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
        let expected = safe(root, &source)?;
        verify_bytes(&expected, Some(data)).with_context(|| format!("rebuild {name}"))?;
        let path = safe(home, file)?;
        let before = read(&path, LIMIT)?;
        if before.as_deref() == Some(data) {
            continue;
        }
        ensure!(!check, "missing or changed: {name}");
        if let Some(old) = &before {
            let oid = query(root, &["hash-object", "--no-filters", "--stdin"], old)?;
            let history = query(root, &["rev-list", "--objects", "HEAD", "--", &source], &[])?;
            let entry = format!("{oid} {source}");
            let known = history.lines().any(|l| l == entry);
            ensure!(known, "unrecognized or edited skill preserved: {name}");
        }
        changes.push(Change::new(path, before, Some(data.to_vec())));
    }
    Ok(changes)
}

fn install(root: &Path, run: &Run) -> Result<Value> {
    let home = codex_home()?;
    let mut changes = skill_changes(root, &home, run.check)?;
    let mut audit = bridge_utility::Audit::default();
    let old = ".runtime/keep-config/repositories.txt";
    for (base, key) in [(root, old), (&home, "skills/.bridgepilot.lock")] {
        let path = base.join(key);
        if bridge_utility::absent(&path) {
            continue;
        }
        let file = bridge_utility::retirement_file(&path);
        let Some(f) = audit.checked(key, file) else {
            continue;
        };
        if key == old || run.check || f.metadata()?.len() != 0 {
            audit.review.insert(key.into(), "obsolete file".into());
            if !run.retire.iter().any(|k| k == key) {
                continue;
            }
        }
        let bytes = bridge_utility::read_file(&path, f, LIMIT)?;
        changes.push(Change::new(path, Some(bytes), None));
    }
    let paths = SKILLS.map(|(n, _)| format!("skills/{n}/skill.md"));
    let known = |k: &str, _: &str| {
        k == old || k == "skills/.bridgepilot.lock" || paths.iter().any(|p| p == k)
    };
    changes.extend(audit.history(&home, "bridgepilot", &known)?);
    audit.decide(run)?;
    let files: Vec<_> = changes.iter().map(|c| json!({
        "path":c.path,"before":c.before.as_deref().map(sha256),"after":c.after.as_deref().map(sha256)
    })).collect();
    let scope = (&home, &files, &audit, SKILLS.map(|(_, s)| sha256(s)));
    let fingerprint = sha256(&serde_json::to_vec(&scope)?);
    let bound = run.apply.as_deref().is_none_or(|s| s == fingerprint);
    ensure!(bound, "BP plan changed");
    let status = if changes.is_empty() && audit.empty.is_empty() {
        "current"
    } else if run.check || run.dry_run {
        "planned"
    } else {
        let cleanup = changes.iter().any(|c| c.after.is_none()) || !audit.empty.is_empty();
        ensure!(!cleanup || run.apply.is_some(), "preview retirements first");
        let _lock = bridge_utility::profile_lock(&home)?;
        for c in &changes {
            c.verify(&c.before)?;
            if c.before.is_some() {
                bridge_utility::single_file(&c.path)?;
            }
        }
        apply(&changes, || {
            for c in &changes {
                c.verify(&c.after)?;
            }
            skill_changes(root, &home, true)?;
            for (path, id) in audit.empty.iter().rev() {
                ensure!(bridge_utility::dir_id(path)? == *id, "directory changed");
                std::fs::remove_dir(path)?;
            }
            Ok(())
        })?;
        "applied"
    };
    let result = json!({"status":status,"skills":SKILLS.map(|(n,_)|n),"changed":changes.len(),"skills_root":home.join("skills"),
        "changes":files,"fingerprint":fingerprint,"backup":null,"scope":"skills","memory_check_required":true});
    let mut out = audit.result(result, run, &changes);
    out["review"] = json!(audit.review.keys().collect::<Vec<_>>());
    Ok(out)
}
