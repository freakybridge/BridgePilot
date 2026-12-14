//! Install one project, the factory mirror, or a user profile. The default is a read-only plan.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, apply, build_id, checked, checkout, codex_home, fingerprint, linked, lock, read, safe,
    sha256, tool_identity, verify_bytes, verify_sources, write,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml_edit::{DocumentMut, Item};

const ASSETS: &str = include_str!("assets.toml");
const MANIFEST: &[u8] = include_bytes!("../Cargo.toml");
const INPUTS: [(&str, &[u8]); 3] = [
    ("source/forge/Cargo.toml", MANIFEST),
    (
        "source/forge/installer/install.rs",
        include_bytes!("install.rs"),
    ),
    ("source/forge/installer/assets.toml", ASSETS.as_bytes()),
];
const LIMIT: u64 = 16 << 20;
const TOOLS: &str = ".deps/bridgeforge/bin";
const FACTORY: &str = ".build/bridgeforge/bin";
const PREFIX: &str = "bridgeforge-codex.project-hook.v1:";

#[derive(Parser)]
#[command(version, group = clap::ArgGroup::new("target").required(true).args(["factory","project","user"]))]
struct Args {
    #[arg(long)]
    factory: bool,
    #[arg(long)]
    project: Option<PathBuf>,
    #[arg(long)]
    user: bool,
    /// Explicitly replace differing personal preferences. Never set during batch updates.
    #[arg(long, requires = "user")]
    replace_preferences: bool,
    /// External callers, running workers, tasks and local scripts were checked for this target.
    #[arg(long)]
    references_reviewed: bool,
    /// Exact review path from this preview. Repeat for each approved file.
    #[arg(long)]
    retire: Vec<String>,
    /// Include the two previously approved keep- directory renames in the same transaction.
    #[arg(long, conflicts_with = "user")]
    migrate_runtime: bool,
    /// Return failure if the target is not current.
    #[arg(long, conflicts_with = "apply")]
    check: bool,
    #[arg(long, conflicts_with = "apply")]
    dry_run: bool,
    /// Fingerprint from a fresh preview, including all retirement entries.
    #[arg(long)]
    apply: Option<String>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Managed,
    Retire,
    Public,
    Hooks,
    Defaults,
    Lines,
    Seed,
    User,
    Tool,
    UserTool,
    ProfileLegacy,
    ProjectLegacy,
    FactoryLegacy,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asset {
    target: String,
    mode: Mode,
    source: Option<String>,
    sha256: Option<String>,
    #[serde(default)]
    history: Vec<String>,
    pair: Option<String>,
    #[serde(default)]
    tree: bool,
}

#[derive(Default)]
struct References {
    active: bool,
    refs: String,
    disabled: BTreeSet<PathBuf>,
    records: Value,
}

struct Install {
    source: PathBuf,
    root: PathBuf,
    args: Args,
    assets: BTreeMap<String, Asset>,
}

impl Install {
    fn new() -> Result<Self> {
        let args = Args::parse();
        let (source, _) = checkout(&env::current_dir()?)?;
        let root = if let Some(p) = &args.project {
            let (dir, _) = checkout(p)?;
            let factory = dir == source || dir.join("source/forge/installer/assets.toml").exists();
            ensure!(!factory, "use --factory for the factory");
            dir
        } else if args.user {
            codex_home()?
        } else {
            source.clone()
        };
        Ok(Self {
            source,
            root,
            args,
            assets: toml_edit::de::from_str(ASSETS)?,
        })
    }

    fn tool(&self, name: &str) -> Result<Vec<u8>> {
        ensure!(
            matches!(name, "sync_memory" | "guard_writes" | "cleanup"),
            "unknown binary"
        );
        let exe = env::current_exe()?;
        let path = safe(exe.parent().unwrap(), format!("{name}.exe"))?;
        let src = safe(&self.source, format!("source/forge/tools/{name}.rs"))?;
        let code = read(&src, LIMIT)?.context("missing tool source")?;
        let expected = tool_identity(MANIFEST, &code);
        let data = read(&path, LIMIT * 8)?.context("missing build output")?;
        let identity = checked(Command::new(&path).arg("--identity"), &[], 10)?;
        let identity = std::str::from_utf8(&identity)?.trim();
        ensure!(identity == expected, "rebuild {name}");
        verify_bytes(&path, Some(&data)).with_context(|| format!("build changed: {name}"))?;
        Ok(data)
    }

    fn plan(&self) -> Result<Plan> {
        verify_sources(&self.source, &INPUTS)?;
        let mut plan = Plan::default();
        let mut receipt = BTreeMap::new();
        let args = &self.args;
        let prefix = match (args.factory, args.user) {
            (true, _) => FACTORY,
            (_, true) => "bridgeforge/bin",
            _ => TOOLS,
        };
        let state = format!("{prefix}/tools.sha256");
        let path = safe(&self.root, &state)?;
        let previous = read(&path, LIMIT)?;
        let known: BTreeMap<String, String> =
            serde_json::from_slice(previous.as_deref().unwrap_or(b"{}"))?;
        for (id, asset) in &self.assets {
            use Mode::*;
            if matches!(asset.mode, ProfileLegacy | ProjectLegacy | FactoryLegacy) {
                continue;
            }
            if args.user != matches!(asset.mode, User | UserTool) {
                continue;
            }
            let binary = matches!(asset.mode, UserTool | Tool);
            let target = if args.factory && binary {
                asset.target.replacen(TOOLS, FACTORY, 1)
            } else {
                asset.target.clone()
            };
            let dest = safe(&self.root, &target)?;
            let before = read(&dest, if binary { LIMIT * 8 } else { LIMIT })?;
            let old = before.as_deref();
            let source = || asset.source.as_deref().context("missing asset source");
            let after = if binary {
                Some(self.tool(source()?)?)
            } else if asset.mode == Retire {
                None
            } else {
                let from = source()?;
                let src = safe(&self.source, from)?;
                let raw =
                    read(&src, LIMIT)?.with_context(|| format!("missing template: {from}"))?;
                let template = std::str::from_utf8(&raw)?.replace("\r\n", "\n");
                let digest = sha256(template.as_bytes());
                ensure!(
                    asset.sha256.as_ref() == Some(&digest),
                    "template digest differs: {from}"
                );
                let text = || std::str::from_utf8(old.unwrap_or_default());
                let history = &asset.history;
                let content = match asset.mode {
                    Managed | User => template,
                    Seed if old.is_some() => {
                        let keep = old.map(sha256);
                        plan.record(id, &target, &keep, &keep)?;
                        continue;
                    }
                    Seed if target.ends_with("/.gitkeep")
                        && dest.parent().is_some_and(Path::is_dir) =>
                    {
                        continue;
                    }
                    Seed => {
                        let name = self.root.file_name().context("missing project name")?;
                        let project = name.to_str().context("project name")?;
                        template.replace("{{PROJECT_NAME}}", project)
                    }
                    Public => merge_public(text()?, &template, history)?,
                    Defaults => merge_config(text()?, &template)?,
                    Lines => merge_lines(text()?, &template, target == ".gitignore"),
                    Hooks => merge_hooks(text()?, &template, args.factory, history)?,
                    _ => unreachable!(),
                };
                Some(content.into_bytes())
            };
            let next = match asset.mode {
                Managed | User => asset.sha256.clone(),
                _ => after.as_deref().map(sha256),
            };
            if binary {
                receipt.insert(id, next.clone().context("missing tool digest")?);
            }
            if before == after {
                plan.record(id, &target, &next, &next)?;
                continue;
            }
            let prior = old.map(sha256);
            if asset.mode == User && old.is_some() && !args.replace_preferences {
                plan.record(id, &target, &prior, &prior)?;
                plan.kept.insert(target, "custom preferences".into());
                continue;
            }
            plan.record(id, &target, &prior, &next)?;
            let owned = match (old, prior.as_ref(), &asset.mode) {
                (_, Some(hash), Tool | UserTool) => known.get(id) == Some(hash),
                (Some(bytes), Some(hash), Managed | Retire) => {
                    let known =
                        |h: &String| asset.history.contains(h) || asset.sha256.as_ref() == Some(h);
                    known(hash)
                        || std::str::from_utf8(bytes).is_ok_and(|text| {
                            text.contains("\r\n")
                                && known(&sha256(text.replace("\r\n", "\n").as_bytes()))
                        })
                }
                _ => true,
            };
            if !owned && asset.mode == Retire {
                if !self.decision(&mut plan, &target, "modified retired asset") {
                    continue;
                }
            } else if !owned {
                plan.gaps.push(target);
            }
            plan.changes.push(Change::new(dest, before, after));
        }
        ensure!(!receipt.is_empty(), "binary inventory missing");
        for (id, hash) in known {
            let valid = hash.len() == 64 && hash.bytes().all(|v| v.is_ascii_hexdigit());
            let known = valid && receipt.contains_key(&id);
            ensure!(known, "unrecognized tool receipt preserved");
        }
        let data = serde_json::to_vec_pretty(&receipt)?;
        let prior = previous.as_deref().map(sha256);
        plan.record("installed-tools", &state, &prior, &Some(sha256(&data)))?;
        if previous.as_ref() != Some(&data) {
            plan.changes.push(Change::new(path, previous, Some(data)));
        }
        self.legacy(&mut plan)?;
        if !args.user && !args.factory {
            self.check_project(&mut plan)?;
        }
        if !args.user && (!args.factory || args.migrate_runtime) {
            for name in ["config", "download"] {
                let from = safe(&self.root, format!(".runtime/{name}"))?;
                if !from.try_exists()? {
                    continue;
                }
                let to = safe(&self.root, format!(".runtime/keep-{name}"))?;
                if args.migrate_runtime && !to.try_exists()? {
                    let id = dir_id(&from)?;
                    plan.moves.push(Relocation { id, from, to });
                } else {
                    plan.gaps.push(format!("review migration: .runtime/{name}"));
                }
            }
        }
        let hooks = self.root.join(".codex/hooks.json");
        plan.changes
            .sort_by_key(|c| (c.after.is_none(), c.path == hooks));
        Ok(plan)
    }

    fn decision(&self, plan: &mut Plan, name: &str, reason: &str) -> bool {
        if self.args.references_reviewed && self.args.retire.iter().any(|s| s == name) {
            plan.approved.insert(name.into());
            return true;
        }
        plan.review.insert(name.into(), reason.into());
        false
    }

    fn inventory(&self, path: &Path, tree: bool) -> Result<BTreeMap<String, (Vec<u8>, String)>> {
        ensure!(tree == path.is_dir(), "unexpected type");
        let mut files = BTreeMap::new();
        let mut total = 0;
        for item in walkdir::WalkDir::new(path).follow_root_links(false) {
            let entry = item?;
            let p = entry.path();
            ensure!(!linked(&fs::symlink_metadata(p)?), "linked child");
            if entry.file_type().is_dir() {
                continue;
            }
            let name = p
                .strip_prefix(&self.root)?
                .to_str()
                .context("invalid name")?
                .replace('\\', "/");
            let file = bridge_utility::single_file(p)?;
            let bytes = bridge_utility::read_file(p, file, LIMIT)?;
            total += bytes.len();
            ensure!(total <= 128 << 20, "oversize historical tree");
            let hash = sha256(&bytes);
            files.insert(name, (bytes, hash));
        }
        Ok(files)
    }

    fn references(&self, plan: &mut Plan) -> Result<References> {
        let user = self.args.user;
        let root = &self.root;
        let mut usage = References::default();
        let configs = if user {
            [
                "hooks.json",
                "settings.json",
                "config.toml",
                "bridgeforge-codex-managed.json",
            ]
        } else {
            [
                ".codex/hooks.json",
                ".codex/config.toml",
                ".git/hooks/pre-commit",
                ".git/hooks/post-commit",
            ]
        };
        for name in configs {
            // A worktree's .git file is not a directory. External Git hooks are part of caller review.
            if name.starts_with(".git/") && !root.join(".git").is_dir() {
                continue;
            }
            let path = root.join(name);
            let data = match read(&path, LIMIT) {
                Ok(Some(data)) => data,
                Ok(None) => continue,
                Err(e) => {
                    usage.active = true;
                    plan.review.insert(name.into(), format!("blocked: {e}"));
                    continue;
                }
            };
            if name.ends_with("managed.json") {
                usage.records = serde_json::from_slice(&data).unwrap_or(Value::Null);
                continue;
            }
            let effective = plan
                .changes
                .iter()
                .find(|c| c.path == path)
                .and_then(|c| c.after.as_deref())
                .unwrap_or(&data);
            let Ok(text) = std::str::from_utf8(effective) else {
                usage.active = true;
                plan.report(name, "blocked: binary reference source");
                continue;
            };
            usage.refs.push_str(
                &text
                    .to_ascii_lowercase()
                    .replace("\\\\", "/")
                    .replace('\\', "/"),
            );
            if name == "config.toml" {
                let Ok(doc) = text.parse::<DocumentMut>() else {
                    usage.active = true;
                    plan.report(name, "blocked: invalid user config");
                    continue;
                };
                if let Some(entries) = doc
                    .get("skills")
                    .and_then(|x| x.get("config"))
                    .and_then(Item::as_array_of_tables)
                {
                    for entry in entries {
                        if entry.get("enabled").and_then(Item::as_bool) == Some(false)
                            && let Some(file) = entry.get("path").and_then(Item::as_str)
                        {
                            usage.disabled.insert(PathBuf::from(file));
                        }
                    }
                }
                if text.to_lowercase().contains("bridgeforgecodex") {
                    plan.report(
                        "config.toml#BridgeForgeCodex",
                        "protected: inspect historical trust entries",
                    );
                }
            }
        }
        usage.active |= [
            "bridgeforge.exe",
            "bridgeforge-factory.exe",
            "bridgeforge-codex/scripts/",
            "bridgeforge-hook",
            "bridgeforge-memory-hook",
            "memory-sync hook",
            ".runtime/bridgeforge-codex",
        ]
        .iter()
        .any(|s| usage.refs.contains(s));
        if usage.active {
            plan.report("references", "blocked: old entry point still configured");
        }
        if user {
            for dir in ["", "backups", "automations"] {
                let base = root.join(dir);
                bridge_utility::check_path(&base)?;
                if !base.is_dir() {
                    continue;
                }
                for e in fs::read_dir(base)? {
                    let e = e?;
                    let path = e.path();
                    let name = path.file_name().unwrap().to_string_lossy();
                    if (dir.is_empty() && name.starts_with(".AGENTS.bridgeforge-backup-"))
                        || (dir == "backups"
                            && name.starts_with("bridgeforge-codex-skills-junction-"))
                    {
                        plan.review.insert(
                            path.strip_prefix(root)?.display().to_string(),
                            "protected: inspect backup or junction separately".into(),
                        );
                    } else if dir == "automations" && e.file_type()?.is_dir() {
                        let file = path.join("automation.toml");
                        let bytes = match read(&file, LIMIT) {
                            Ok(Some(data)) => data,
                            Ok(None) => continue,
                            Err(_) => {
                                usage.active = true;
                                plan.report("automations", "blocked: unreadable automation");
                                continue;
                            }
                        };
                        let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
                        if text.contains("bridgeforge-codex") || text.contains("bridgeforge.exe") {
                            usage.active |= !text
                                .lines()
                                .any(|line| line.trim() == "status = \"paused\"");
                            let key = file.strip_prefix(root)?.display().to_string();
                            plan.report(&key, "protected: legacy automation reference");
                        }
                    }
                }
            }
        }
        Ok(usage)
    }

    fn legacy(&self, plan: &mut Plan) -> Result<()> {
        let root = &self.root;
        let mode = if self.args.user {
            Mode::ProfileLegacy
        } else if self.args.factory {
            Mode::FactoryLegacy
        } else {
            Mode::ProjectLegacy
        };
        let usage = self.references(plan)?;
        let mut candidates = BTreeSet::new();
        for (id, asset) in self.assets.iter().filter(|(_, a)| a.mode == mode) {
            let target = &asset.target;
            let skill = target.strip_prefix("skills/");
            let is_disabled = usage.disabled.contains(&root.join(target).join("SKILL.md"));
            if is_disabled {
                plan.review.insert(
                    format!("config.toml#{target}"),
                    "protected: obsolete disabled skill entry".into(),
                );
            }
            let path = root.join(target);
            let result = bridge_utility::check_path(&path).and_then(|_| Ok(path.try_exists()?));
            if matches!(result, Ok(false)) {
                continue;
            }
            let files = match result.and_then(|_| self.inventory(&path, asset.tree)) {
                Ok(files) => files,
                Err(err) => {
                    plan.review
                        .insert(target.clone(), format!("blocked: {err}"));
                    continue;
                }
            };
            for (name, (_, hash)) in &files {
                plan.record(id, name, &Some(hash.clone()), &None)?;
            }
            let digest = if asset.tree {
                let mut tree = String::new();
                for (name, (_, hash)) in &files {
                    tree.push_str(&format!("{}\n{hash}\n", &name[target.len() + 1..]));
                }
                sha256(tree.as_bytes())
            } else {
                files.get(target).context("missing legacy file")?.1.clone()
            };
            let mut trusted = asset.history.contains(&digest);
            if let Some(pair) = &asset.pair {
                let peer = self.assets.get(pair).context("missing paired asset")?;
                let mate = root.join(&peer.target);
                let data = match read(&mate, LIMIT) {
                    Ok(None) => None,
                    Ok(Some(bytes)) if bridge_utility::single_file(&mate).is_ok() => Some(bytes),
                    _ => {
                        plan.report(target, "blocked: unsafe paired file");
                        continue;
                    }
                };
                trusted &= data
                    .as_ref()
                    .is_some_and(|d| peer.history.contains(&sha256(d)));
                if !trusted && data.is_some() {
                    ensure!(
                        self.args.retire.contains(&peer.target)
                            == self.args.retire.contains(target),
                        "select both {} and {}",
                        target,
                        peer.target
                    );
                }
            }
            if let Some(skill) = skill {
                let source = &usage.records["records"][skill];
                trusted &= source["content_hash"] == format!("sha256:{digest}") && is_disabled;
            }
            if usage.active
                || (target.ends_with(".py")
                    && usage.refs.contains(target.rsplit('/').next().unwrap()))
            {
                plan.report(target, "blocked: check live references or links");
                continue;
            }
            for (name, (bytes, _)) in files {
                let reason = if trusted {
                    "verify external references"
                } else {
                    "verify origin and local edits"
                };
                if (!self.args.references_reviewed || !trusted)
                    && !self.decision(plan, &name, reason)
                {
                    continue;
                }
                let file = safe(root, name)?;
                candidates.extend(
                    file.ancestors()
                        .skip(1)
                        .take_while(|p| p.starts_with(&path))
                        .map(Path::to_owned),
                );
                plan.changes.push(Change::new(file, Some(bytes), None));
            }
        }
        if self.args.references_reviewed && !usage.active {
            let parents: &[&str] = match mode {
                Mode::ProfileLegacy => &[
                    ".bridgeforge-codex/native-memory-sync",
                    ".bridgeforge-codex",
                    ".cache/bridgeforge",
                    "skills/bridgeforge-update",
                ],
                Mode::ProjectLegacy => &[
                    ".runtime/bridgeforge-codex/high-cost-reminder",
                    ".runtime/bridgeforge-codex",
                ],
                _ => &[],
            };
            for name in parents {
                let path = root.join(name);
                if let Err(error) = bridge_utility::check_path(&path) {
                    plan.review
                        .insert((*name).to_owned(), format!("blocked: {error}"));
                    continue;
                }
                if path.is_dir() {
                    candidates.insert(path);
                }
            }
            for p in candidates.into_iter().rev() {
                let mut empty = true;
                for child in fs::read_dir(&p)? {
                    let path = child?.path();
                    if !plan.empty.contains_key(&path)
                        && !plan
                            .changes
                            .iter()
                            .any(|c| c.path == path && c.after.is_none())
                    {
                        empty = false;
                        let key = path
                            .strip_prefix(root)?
                            .to_string_lossy()
                            .replace('\\', "/");
                        if !plan.review.contains_key(&key)
                            && !plan.inputs.contains_key(&key.to_lowercase())
                        {
                            plan.kept.insert(key, "unclaimed entry".into());
                        }
                    }
                }
                if empty {
                    plan.empty.insert(p.clone(), dir_id(&p)?);
                }
            }
        }
        Ok(())
    }

    fn check_project(&self, plan: &mut Plan) -> Result<()> {
        let codex = safe(&self.root, ".codex")?;
        let stamp = ".bridgeforge_codex_version";
        if safe(&self.root, stamp)?.try_exists()? && !plan.approved.contains(stamp) {
            plan.gaps.push(stamp.into());
        }
        if !codex.try_exists()? {
            return Ok(());
        }
        for entry in walkdir::WalkDir::new(&codex) {
            let path = entry?.into_path();
            let link = linked(&fs::symlink_metadata(&path)?);
            ensure!(!link, "link in .codex: {}", path.display());
            let json = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"));
            if json
                && path != codex.join("hooks.json")
                && !plan
                    .changes
                    .iter()
                    .any(|c| c.path == path && c.after.is_none())
            {
                plan.gaps
                    .push(path.strip_prefix(&self.root)?.display().to_string());
            }
        }
        Ok(())
    }
}

fn merge_public(current: &str, template: &str, history: &[String]) -> Result<String> {
    const BEGIN: &str = "<!-- BRIDGEFORGE:PUBLIC:BEGIN -->";
    const END: &str = "<!-- BRIDGEFORGE:PUBLIC:END -->";
    const OWN: &str = "<!-- BRIDGEFORGE:PROJECT:BEGIN -->";
    const DONE: &str = "<!-- BRIDGEFORGE:PROJECT:END -->";
    if current.is_empty() {
        return Ok(template.to_owned());
    }
    let expected = [BEGIN, END, OWN, DONE];
    let markers = regex::Regex::new(&expected.join("|"))?;
    let public = |text: &str| -> Result<std::ops::Range<usize>> {
        let tags: Vec<_> = markers.find_iter(text).take(expected.len() + 1).collect();
        ensure!(
            tags.iter().map(|m| m.as_str()).eq(expected),
            "missing, duplicate or misplaced AGENTS marker"
        );
        Ok(tags[0].start()..tags[1].end())
    };
    let new = &template[public(template)?];
    if !current.contains("BRIDGEFORGE:") {
        return Ok(format!("{new}\n\n{OWN}\n{current}\n{DONE}\n"));
    }
    let old = &current[public(current)?];
    ensure!(
        old == new || history.contains(&sha256(old.replace("\r\n", "\n").as_bytes())),
        "unknown AGENTS public content, preserved"
    );
    Ok(current.replacen(old, new, 1))
}

fn merge_lines(current: &str, template: &str, ignore: bool) -> String {
    let mut present = current;
    if ignore && let Some((_, tail)) = current.rsplit_once("\n!") {
        present = tail.split_once('\n').map_or("", |(_, rest)| rest);
    }
    let present: BTreeSet<_> = present.lines().collect();
    let missing: Vec<_> = template.lines().filter(|s| !present.contains(s)).collect();
    if missing.is_empty() {
        return current.into();
    }
    let extra = missing.join("\n");
    match (ignore, current.ends_with('\n') || current.is_empty()) {
        (false, _) => format!("{extra}\n{current}"),
        (true, true) => format!("{current}{extra}\n"),
        (true, false) => format!("{current}\n{extra}\n"),
    }
}

fn merge_config(current: &str, template: &str) -> Result<String> {
    if current.is_empty() {
        return Ok(template.into());
    }
    let mut doc = current.parse::<DocumentMut>()?;
    let defaults = template.parse::<DocumentMut>()?;
    let agents = doc
        .entry("agents")
        .or_insert(Item::Table(toml_edit::Table::new()));
    let table = agents
        .as_table_like_mut()
        .context("invalid agents settings")?;
    let defaults = &defaults["agents"];
    let source = defaults.as_table().context("missing agent defaults")?;
    let original = table.len();
    for (key, value) in source {
        table.entry(key).or_insert(value.clone());
    }
    if table.len() == original {
        return Ok(current.into());
    }
    Ok(doc.to_string())
}

fn merge_hooks(current: &str, template: &str, factory: bool, history: &[String]) -> Result<String> {
    let desired: Value = serde_json::from_str(&if factory {
        template
            .replace(".deps/", ".build/")
            .replace(r".deps\\", r".build\\")
    } else {
        template.into()
    })?;
    if current.is_empty() {
        return Ok(serde_json::to_string_pretty(&desired)? + "\n");
    }
    let mut doc: Value = serde_json::from_str(current)?;
    // A dropped duplicate field would reduce the number of colons outside strings.
    let tokens = regex::Regex::new(r#""(?:[^"\\]|\\.)*"|:"#)?;
    let count = |s: &str| tokens.find_iter(s).filter(|v| v.as_str() == ":").count();
    ensure!(
        count(current) == count(&doc.to_string()),
        "duplicate JSON field in hooks"
    );
    let hooks = doc.get_mut("hooks").context("missing hooks object")?;
    let mut events = hooks.as_object().context("invalid hooks")?.clone();
    let target = desired["hooks"]
        .as_object()
        .context("invalid hook template")?;
    let mut seen = BTreeSet::new();
    for (event, groups) in events.iter_mut() {
        let groups = groups.as_array_mut().context("invalid hook groups")?;
        let managed = target.get(event).and_then(Value::as_array);
        for group in groups.iter_mut() {
            let mut single = group.clone();
            let list = group.get_mut("hooks").context("missing handlers")?;
            let handlers = list.as_array_mut().context("invalid hook")?;
            ensure!(!handlers.is_empty(), "empty hook group");
            for h in std::mem::take(handlers) {
                let id = h["bridgeforgeCodexId"].as_str().unwrap_or_default();
                if let Some(key) = id.strip_prefix(PREFIX) {
                    single["hooks"] = json!([h]);
                    ensure!(seen.insert(key.to_owned()), "modified managed Hook {key}");
                    if managed.is_some_and(|v| v.contains(&single)) {
                        continue;
                    }
                    let mut signature = json!([factory, event, single]);
                    signature.sort_all_objects();
                    let hash = sha256(&serde_json::to_vec(&signature)?);
                    ensure!(history.contains(&hash), "modified managed Hook {key}");
                } else {
                    for key in ["command", "commandWindows"] {
                        let cmd = h[key].as_str().unwrap_or_default();
                        let bf = cmd.contains("bridgeforge-hook") || cmd.contains("guard_writes");
                        ensure!(!bf, "unidentified Forge handler");
                    }
                    handlers.push(h);
                }
            }
        }
        groups.retain(|g| !g["hooks"].as_array().unwrap().is_empty());
    }
    events.retain(|_, v| !v.as_array().unwrap().is_empty());
    for (event, groups) in target {
        let new = groups.as_array().context("invalid hook list")?;
        let list = events.entry(event).or_insert_with(|| json!([]));
        list.as_array_mut()
            .unwrap()
            .splice(0..0, new.iter().cloned());
    }
    if hooks.as_object() == Some(&events) {
        return Ok(current.into());
    }
    *hooks = Value::Object(events);
    Ok(serde_json::to_string_pretty(&doc)? + "\n")
}

fn dir_id(path: &Path) -> Result<(u32, u32, u32, u64)> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Foundation::GENERIC_READ;
    use windows_sys::Win32::Storage::FileSystem::*;
    bridge_utility::check_path(path)?;
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    let dir = bridge_utility::open_entry(path, GENERIC_READ, share)?;
    let meta = dir.metadata()?;
    ensure!(meta.is_dir() && !linked(&meta), "invalid runtime directory");
    let info = bridge_utility::file_info(&dir)?;
    Ok((
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        meta.creation_time(),
    ))
}

#[derive(Serialize)]
struct Relocation {
    from: PathBuf,
    to: PathBuf,
    id: (u32, u32, u32, u64),
}

impl Relocation {
    fn rename(&self, reverse: bool) -> Result<()> {
        let (from, to) = if reverse {
            (&self.to, &self.from)
        } else {
            (&self.from, &self.to)
        };
        bridge_utility::check_path(to)?;
        ensure!(
            dir_id(from)? == self.id && !to.try_exists()?,
            "directory changed: {}",
            from.display()
        );
        atomicwrites::move_atomic(from, to)?;
        Ok(())
    }
}

#[derive(Default, Serialize)]
struct Plan {
    moves: Vec<Relocation>,
    // inputs already bind each target to its before/after digests.
    #[serde(skip)]
    changes: Vec<Change>,
    gaps: Vec<String>,
    inputs: BTreeMap<String, Value>,
    kept: BTreeMap<String, String>,
    review: BTreeMap<String, String>,
    approved: BTreeSet<String>,
    empty: BTreeMap<PathBuf, (u32, u32, u32, u64)>,
}

impl Plan {
    fn report(&mut self, key: &str, reason: &str) {
        self.review.insert(key.into(), reason.into());
    }

    fn current(&self) -> bool {
        self.changes.is_empty() && self.moves.is_empty() && self.empty.is_empty()
    }

    fn record(
        &mut self,
        id: &str,
        target: &str,
        before: &Option<String>,
        after: &Option<String>,
    ) -> Result<()> {
        let key = target.replace('\\', "/").to_lowercase();
        let input = json!({"id": id, "before": before, "after": after});
        ensure!(
            self.inputs.insert(key, input).is_none(),
            "duplicate target {target}"
        );
        Ok(())
    }

    fn digest(&self, setup: &Install) -> Result<String> {
        let identity = build_id(&INPUTS.map(|(_, data)| data));
        let scope = (
            &setup.source,
            &setup.root,
            setup.args.factory,
            setup.args.user,
            setup.args.references_reviewed,
            setup.args.replace_preferences,
        );
        let details = serde_json::to_vec(&(scope, self))?;
        Ok(fingerprint([identity.as_bytes(), &details]))
    }

    fn backup(&self, root: &Path, location: &Path, record: &Value) -> Result<PathBuf> {
        let temp = tempfile::Builder::new()
            .prefix("backup-")
            .tempdir_in(location)?;
        let path = temp.keep();
        for c in &self.changes {
            if let Some(bytes) = &c.before {
                let dest = safe(&path, c.path.strip_prefix(root)?)?;
                bridge_utility::backup(&dest, bytes)?;
            }
        }
        let data = serde_json::to_vec_pretty(record)?;
        write(&path.join("restore.json"), &data)?;
        Ok(path)
    }

    fn install(&self, setup: &Install, hash: &str, items: &[Value]) -> Result<PathBuf> {
        let root = &setup.root;
        let prefix = if setup.args.user { "" } else { ".runtime/" };
        let location = safe(root, format!("{prefix}bridgeforge/install"))?;
        let _lock = lock(&location.join("install.lock"))?;
        let unchanged = || -> Result<bool> { Ok(setup.plan()?.digest(setup)? == hash) };
        ensure!(unchanged()?, "plan changed before backup");
        let mut files = BTreeMap::new();
        for c in &self.changes {
            let rel = c.path.strip_prefix(root)?.to_string_lossy();
            let key = rel.replace('\\', "/").to_lowercase();
            files.insert(
                key.clone(),
                self.inputs.get(&key).context("missing change record")?,
            );
        }
        let record = json!({"fingerprint":hash,"changes":items,"files":files,"moves":self.moves,"empty":self.empty});
        let backup = self.backup(root, &location, &record)?;
        ensure!(unchanged()?, "plan changed during backup");
        let mut moved = Vec::new();
        let mut pruned = Vec::new();
        let applied = apply(&self.changes, || {
            for entry in &self.moves {
                entry.rename(false)?;
                moved.push(entry);
                ensure!(dir_id(&entry.to)? == entry.id, "moved directory changed");
            }
            for (path, id) in self.empty.iter().rev() {
                ensure!(
                    dir_id(path)? == *id,
                    "directory changed: {}",
                    path.display()
                );
                fs::remove_dir(path).with_context(|| path.display().to_string())?;
                pruned.push(path);
            }
            let check = setup.plan()?;
            for change in &self.changes {
                change.verify(&change.after)?;
            }
            ensure!(
                check.gaps.is_empty() && check.current(),
                "installed files do not match the source"
            );
            Ok(())
        });
        if let Err(err) = applied {
            for path in pruned.into_iter().rev() {
                if let Err(error) = bridge_utility::directory(path, true) {
                    eprintln!("Unrestored {}: {error}", path.display());
                }
            }
            for entry in moved.into_iter().rev() {
                if let Err(error) = entry.rename(true) {
                    eprintln!("Unrestored {}: {error}", entry.to.display());
                }
            }
            return Err(err).with_context(|| format!("backup: {}", backup.display()));
        }
        let codex = root.join(".codex");
        for c in self.changes.iter().filter(|c| c.after.is_none()) {
            for p in c.path.ancestors().skip(1) {
                if p == codex || !p.starts_with(&codex) || !p.exists() {
                    break;
                }
                let remove = bridge_utility::check_path(p).and_then(|_| Ok(fs::remove_dir(p)?));
                if let Err(err) = remove {
                    let kind = err.downcast_ref::<std::io::Error>().map(|e| e.kind());
                    if kind != Some(std::io::ErrorKind::DirectoryNotEmpty) {
                        eprintln!("Preserved {}: {err}", p.display());
                    }
                    break;
                }
            }
        }
        Ok(backup)
    }
}

fn main() -> Result<()> {
    let setup = Install::new()?;
    let plan = setup.plan()?;
    let hash = plan.digest(&setup)?;
    let root = &setup.root;
    let args = &setup.args;
    ensure!(
        args.retire.iter().all(|p| plan.approved.contains(p)),
        "unknown, unsafe or obsolete retirement choice"
    );
    let mut items = Vec::new();
    for change in &plan.changes {
        let path = change.path.strip_prefix(root)?;
        let action = match (&change.before, &change.after) {
            (_, None) => "retire",
            (None, _) => "create",
            _ => "replace",
        };
        items.push(json!({"path":path,"action":action}));
    }
    let (status, backup) = match &args.apply {
        _ if !plan.gaps.is_empty() => ("blocked", None),
        Some(expected) if *expected != hash => anyhow::bail!("plan changed; no files written"),
        _ if plan.current() => ("current", None),
        Some(_) => ("applied", Some(plan.install(&setup, &hash, &items)?)),
        None => ("planned", None),
    };
    let output = json!({"root":root,"status":status,"fingerprint":hash,"changes":items,
        "evidence":sha256(&serde_json::to_vec(&plan.inputs)?),
        "review":plan.review,"approved":plan.approved,"kept":plan.kept,"empty":plan.empty.keys().collect::<Vec<_>>(),
        "moves":plan.moves,"gaps":plan.gaps,"backup":backup});
    println!("{output}");
    ensure!(plan.gaps.is_empty(), "unrecognized files preserved");
    ensure!(!args.check || status == "current", "not current");
    Ok(())
}
