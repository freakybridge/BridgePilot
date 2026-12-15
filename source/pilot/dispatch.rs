//! BP owns selection and the two personal skills. BF owns its separate profile and project plans.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, InstallPlan, Run, checked, checkout, codex_home, directory, git, output_line,
    public_block, read, report, safe, sha256, verify_bytes, verify_sources,
};
use clap::Parser;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
    process::Command,
};

const LIMIT: u64 = 1024 * 1024;
const MEMORY_ACCOUNT: &str = "freakybridge";
const UPDATE: &[u8] = include_bytes!("skills/bridgepilot-update/SKILL.md");
const RELEASE: &[u8] = include_bytes!("skills/bridgepilot-release/SKILL.md");
const SKILLS: [(&str, &[u8]); 2] = [
    ("bridgepilot-update", UPDATE),
    ("bridgepilot-release", RELEASE),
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
    Memory(Memory),
}

#[derive(clap::Args, Default)]
struct Memory {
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
}

fn main() -> Result<()> {
    let root = directory(&env::current_dir()?, false)?;
    match Action::parse() {
        Action::Targets(args) => report(targets(&root, args), false),
        Action::Source(run) => report(source(&root, run), false),
        Action::Install(run) => {
            let exe = env::current_exe()?.with_file_name("install.exe");
            if run.update || run.apply.is_some() {
                dedicated(&root, &codex_home()?)?;
            }
            if run.update {
                official(&root)?;
                ensure!(exe.is_file(), "build BP and BF together");
            }
            report(install(&root, &run), run.check)?;
            if run.update {
                let args = ["--user", "--replace-preferences", "--update"];
                println!("{}", invoke(&exe, &args)?);
                memory(&root, Memory::default())?;
            }
            Ok(())
        }
        Action::Memory(options) => memory(&root, options),
    }
}

fn invoke(exe: &Path, args: &[&str]) -> Result<String> {
    let out = bridge_utility::run(Command::new(exe).args(args), &[], 600)?;
    let err = String::from_utf8_lossy(&out.stderr);
    ensure!(out.status.success(), "{} {}: {err}", exe.display(), args[0]);
    output_line(out.stdout)
}

fn memory(root: &Path, options: Memory) -> Result<()> {
    let home = codex_home()?;
    dedicated(root, &home)?;
    skill_changes(root, &home, true)?;
    let exe = safe(&home, "bridgeforge/bin/sync_memory.exe")?;
    let bytes = bridge_utility::verified_tool(root, "sync_memory")?;
    let receipt = safe(&home, "bridgeforge/bin/tools.sha256")?;
    let receipt: Value =
        serde_json::from_slice(&read(&receipt, LIMIT)?.context("install BF first")?)?;
    ensure!(
        receipt["tool.sync_memory"] == sha256(&bytes),
        "BF receipt mismatch"
    );
    let call = |args: &[&str]| -> Result<String> {
        verify_bytes(&exe, Some(&bytes))?;
        invoke(&exe, args)
    };
    let mut result = Value::Null;
    if !options.dry_run && !options.check {
        let mut args = vec!["ensure"];
        if let Some(ref name) = options.owner {
            args.extend(["--owner", name, "--accept-share"]);
        } else {
            args.extend(["--account", MEMORY_ACCOUNT]);
        }
        if let Some(ref name) = options.device {
            args.extend(["--device", name]);
        }
        result = serde_json::from_str(&call(&args)?)?;
    }
    let info: Value = serde_json::from_str(&call(&["status"])?)?;
    let ready = info["ready"] == true;
    let status = json!({"memory":info,"operation":result,"ready":ready});
    println!("{status}");
    ensure!(options.dry_run || ready, "Memory not ready");
    Ok(())
}

fn query(root: &Path, args: &[&str]) -> Result<String> {
    output_line(checked(git(root)?.args(args), &[], 30)?)
}

fn official(root: &Path) -> Result<String> {
    let url = "https://github.com/freakybridge/BridgePilot.git";
    let q = |args: &[&str]| query(root, args);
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

fn dedicated(root: &Path, home: &Path) -> Result<PathBuf> {
    let path = safe(home, "bridgeforge/source")?;
    let bin = safe(
        root,
        ".build/bridgepilot/cargo/release/bridgepilot-maintenance.exe",
    )?;
    ensure!(directory(&path, false)? == root, "wrong BP root");
    ensure!(env::current_exe()?.canonicalize()? == bin, "wrong BP build");
    Ok(path)
}

fn source(root: &Path, run: Run) -> Result<Value> {
    use bridge_utility::{Entry, Sweep, absent, dir_id, metadata_handle, slash};
    let home = codex_home()?;
    let source = dedicated(root, &home)?;
    let verify = || skill_changes(root, &home, true).and_then(|_| official(root));
    let head = verify()?;
    let user = PathBuf::from(env::var_os("USERPROFILE").context("USERPROFILE")?);
    let old = user.join(".bridgepilot-source");
    if run.check || home != user.join(".codex") || absent(&old) {
        return Ok(json!({"status":"current","source":source,"commit":head}));
    }
    let old = directory(&old, false)?;
    let git = |args: &[&str]| query(&old, args);
    let names = ["config", "--local", "--no-includes", "--name-only", "-l"];
    let allowed = regex::Regex::new(
        r"^(core\.(repositoryformatversion|filemode|bare|logallrefupdates|symlinks|ignorecase|longpaths)|remote\.origin\.(url|fetch)|branch\.main\.(remote|merge))$",
    )?;
    let known = git(&names)?.lines().all(|s| allowed.is_match(s));
    ensure!(known, "local Git configuration");
    let prior = official(&old)?;
    query(root, &["merge-base", "--is-ancestor", &prior, &head])?;
    let commits = git(&["rev-list", "--count", "--all", "--reflog", "--not", "HEAD"])?;
    ensure!(commits == "0", "local commits");
    let refs = ["for-each-ref", "--format=%(refname) %(objectname)"];
    let new = query(root, &refs)?;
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
    if run.update || run.apply.is_some() {
        ensure!(
            run.apply.is_none_or(|expected| expected == hash),
            "stale source plan"
        );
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
        let origin = query(path, &["remote", "get-url", "--all", "origin"]);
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
            Some(_) => enrollment(path).unwrap_or("conflict"),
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
        rows.push(json!({"repository":id,"status":state,"root":path,"branch":push.as_ref().map(|p| &p.0)}));
    }
    let count = rejected.len();
    Ok(json!({"batch_hash":hash,"projects":rows,"rejected_candidates":count,"rejected":rejected}))
}

fn path_key(path: &Path) -> String {
    let key = path.to_string_lossy().replace('/', "\\");
    let plain = key.trim_start_matches(r"\\?\");
    plain.trim_end_matches('\\').to_lowercase()
}

fn enrollment(path: &Path) -> Result<&'static str> {
    let data = read(&path.join("AGENTS.md"), 16 << 20)?.unwrap_or_default();
    let text = std::str::from_utf8(&data)?;
    let markers = text.contains("BRIDGEFORGE:");
    if markers {
        public_block(text)?;
    }
    let hook = read(&path.join(".codex/hooks.json"), LIMIT)?.unwrap_or_default();
    let managed = String::from_utf8_lossy(&hook).contains("bridgeforge-codex.project-hook.v1:")
        || path
            .join(".codex/maintenance/bridgeforge-codex/MAINTENANCE.md")
            .is_file();
    if markers && managed {
        return Ok("matched");
    }
    let hint = markers || managed || path.join(".deps/bridgeforge/bin").exists();
    Ok(if hint { "review" } else { "unmanaged" })
}

fn verify_push(root: &Path, id: &str) -> Result<(String, String, String)> {
    let inspect = |args: &[&str]| query(root, args);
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
        verify_bytes(&safe(root, format!("source/pilot/{file}"))?, Some(data))?;
        let path = safe(home, file)?;
        let old = read(&path, LIMIT)?;
        ensure!(
            !check || old.as_deref() == Some(data),
            "missing or changed: {name}"
        );
        changes.push(Change::new(path, old, Some(data.to_vec())));
    }
    Ok(changes)
}

fn install(root: &Path, run: &Run) -> Result<Value> {
    let home = codex_home()?;
    let mut plan = InstallPlan::default();
    plan.files = skill_changes(root, &home, false)?;
    let lock = "skills/.bridgepilot.lock";
    let path = safe(&home, lock)?;
    if read(&path, LIMIT)?.is_some_and(|bytes| bytes.is_empty()) {
        plan.files.push(Change::new(path, Some(vec![]), None));
    }
    let paths = SKILLS.map(|(name, _)| format!("skills/{name}/skill.md"));
    let owns = |k: &str| k == lock || paths.iter().any(|path| path == k);
    plan.copies(&home, "bridgepilot", owns)?;
    let scope = json!([root, bridge_utility::build_id(&[UPDATE, RELEASE])]);
    plan.execute(&home, true, run, scope, json!([]), || Ok(()))
}
