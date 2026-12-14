//! Install one project, the factory mirror, or a user profile. The default is a read-only plan.
use anyhow::{Context, Result, ensure};
use bridge_utility::{Audit, check_path, identity, read_file, retirement_file};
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

#[derive(Parser, Serialize)]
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
    #[command(flatten)]
    #[serde(skip)]
    run: bridge_utility::Run,
    /// Accepted for compatibility with older clients. No effect on the plan.
    #[arg(long, hide = true)]
    #[serde(skip)]
    references_reviewed: bool,
    /// Include the two previously approved keep- directory renames in the same transaction.
    #[arg(long, conflicts_with = "user")]
    migrate_runtime: bool,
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
    sha256: Digest,
    #[serde(default)]
    history: Vec<String>,
    pair: Option<String>,
    #[serde(default)]
    tree: bool,
    #[serde(default)]
    empty_only: bool,
}

impl Asset {
    fn known(&self, digest: &str, bytes: &[u8]) -> bool {
        let matches =
            |s: &str| self.sha256.as_deref() == Some(s) || self.history.iter().any(|h| h == s);
        matches(digest)
            || std::str::from_utf8(utf8(bytes))
                .is_ok_and(|s| matches(&sha256(s.replace("\r\n", "\n").as_bytes())))
    }
}

type Digest = Option<String>;
type Files = BTreeMap<String, (Vec<u8>, String)>;

fn utf8(data: &[u8]) -> &[u8] {
    data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data)
}

fn relative(root: &Path, file: &Path) -> Result<String> {
    let name = file.strip_prefix(root)?.to_str().context("invalid path")?;
    Ok(name.replace('\\', "/"))
}
fn ancestors(dirs: &mut BTreeSet<PathBuf>, file: &Path, base: &Path) {
    for p in file.ancestors().skip(1).take_while(|p| p.starts_with(base)) {
        dirs.insert(p.to_owned());
    }
}

impl Asset {
    fn inventory(&self, root: &Path, files: &mut Files) -> Result<bool> {
        let key = &self.target;
        let base = safe(root, key)?;
        if !base.try_exists()? {
            return Ok(false);
        }
        ensure!(
            (self.tree || self.empty_only) == base.is_dir(),
            "unexpected type"
        );
        if self.empty_only {
            return Ok(false);
        }
        let mut total = 0;
        for entry in walkdir::WalkDir::new(&base).follow_root_links(false) {
            let file = entry?.into_path();
            ensure!(!linked(&fs::symlink_metadata(&file)?), "linked child");
            if file.is_dir() {
                continue;
            }
            let name = relative(root, &file)?;
            let bytes = read_file(&file, retirement_file(&file)?, LIMIT)?;
            total += bytes.len();
            ensure!(total <= 128 << 20, "oversize historical tree");
            let hash = sha256(&bytes);
            files.insert(name, (bytes, hash));
        }
        if !self.tree {
            let (bytes, hash) = files.get(key).context("missing asset")?;
            return Ok(match self.mode {
                Mode::Retire => self.known(hash, bytes),
                Mode::ProfileLegacy if key.ends_with(".py") || key == "settings.json" => {
                    self.known(hash, bytes)
                }
                _ => self.history.contains(hash),
            });
        }
        let mut tree = String::new();
        for (name, (_, hash)) in files.iter() {
            tree.push_str(&format!("{}\n{hash}\n", &name[key.len() + 1..]));
        }
        if self.history.contains(&sha256(tree.as_bytes())) {
            return Ok(true);
        }
        if key.ends_with("/native-release") {
            return finished(key, files);
        }
        Ok(false)
    }
}

// Extra fields may be user additions. Only the verified completion marker can stand alone.
fn only_fields(value: &Value, allowed: &[&str]) -> bool {
    value
        .as_object()
        .is_some_and(|m| m.keys().all(|k| allowed.contains(&k.as_str())))
}

fn finished(base: &str, files: &Files) -> Result<bool> {
    let mut original = true;
    for (name, (bytes, _)) in files {
        let leaf = &name[base.len() + 1..];
        if leaf == "operation.lock" && bytes.is_empty() {
            continue;
        }
        ensure!(leaf == "current.json", "unverified release archive");
        let row: Value = serde_json::from_slice(utf8(bytes))?;
        let (p, r) = (&row["plan"], &row["result"]);
        let released =
            row["schema"] == 1 && row["status"] == "released" && r["status"] == "released";
        let done = r["operation"] == "native-release" && r["publication_verified"] == true;
        let schema = p["schema"] == 1 && r["schema"] == 1;
        ensure!(schema && released && done, "unfinished or unknown release");
        for k in ["repository", "tag", "version", "product"] {
            let value = p[k].as_str().unwrap_or_default().trim();
            ensure!(!value.is_empty() && p[k] == r[k], "unverified {k}");
        }
        let commit = r["commit"].as_str().context("missing commit")?;
        let oid = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
        let valid = oid && row["commit"] == commit && row["previous_attempt"].is_null();
        ensure!(valid, "missing commit or history");
        let identity = ["schema", "repository", "tag", "version", "product"];
        let result = ["status", "operation", "publication_verified", "commit"];
        let state = [
            "schema",
            "status",
            "commit",
            "plan",
            "result",
            "previous_attempt",
        ];
        original = only_fields(&row, &state)
            && only_fields(p, &identity)
            && only_fields(r, &[identity.as_slice(), &result].concat());
    }
    Ok(original)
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
        let supported = matches!(name, "sync_memory" | "guard_writes" | "cleanup");
        ensure!(supported, "unknown binary");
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

    fn plan(&self, prior_audit: Option<&Audit>) -> Result<Plan> {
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
            let user = matches!(asset.mode, User | UserTool);
            let legacy = matches!(
                asset.mode,
                Retire | ProfileLegacy | ProjectLegacy | FactoryLegacy
            );
            if args.user != user || legacy {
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
            let from = asset.source.as_deref().context("missing asset source")?;
            let after = if binary {
                self.tool(from)?
            } else {
                let src = safe(&self.source, from)?;
                let raw =
                    read(&src, LIMIT)?.with_context(|| format!("missing template: {from}"))?;
                let template = std::str::from_utf8(&raw)?.replace("\r\n", "\n");
                let digest = sha256(template.as_bytes());
                let valid = asset.sha256.as_ref() == Some(&digest);
                ensure!(valid, "template digest differs: {from}");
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
                content.into_bytes()
            };
            let next = sha256(&after);
            if binary {
                receipt.insert(id, next.clone());
            }
            let prior = old.map(sha256);
            if prior.as_ref() == Some(&next) {
                plan.record(id, &target, &prior, &prior)?;
                continue;
            }
            if let (Some(data), Some(hash)) = (old, prior.as_ref()) {
                if asset.mode == User && !args.replace_preferences {
                    plan.record(id, &target, &prior, &prior)?;
                    plan.audit.kept.insert(target, "custom preferences".into());
                    continue;
                }
                if (binary && known.get(id) != Some(hash))
                    || (asset.mode == Managed && !asset.known(hash, data))
                {
                    plan.gaps.push(target.clone());
                }
            }
            plan.record(id, &target, &prior, &Some(next))?;
            plan.changes.push(Change::new(dest, before, Some(after)));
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
        self.legacy(&mut plan, prior_audit)?;
        if args.project.is_some() {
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

    fn legacy(&self, plan: &mut Plan, prior: Option<&Audit>) -> Result<()> {
        let root = &self.root;
        let mode = match (self.args.user, self.args.factory) {
            (true, _) => Mode::ProfileLegacy,
            (_, true) => Mode::FactoryLegacy,
            _ => Mode::ProjectLegacy,
        };
        let in_scope = |a: &Asset| a.mode == mode || (!self.args.user && a.mode == Mode::Retire);
        let mut dirs = BTreeSet::new();
        for (id, a) in &self.assets {
            if !in_scope(a) || a.pair.as_ref().is_some_and(|p| p < id) {
                continue;
            }
            let target = &a.target;
            let mut files = Files::new();
            let mut group = std::iter::once(a).chain(a.pair.iter().map(|p| &self.assets[p]));
            let check = group.try_fold(true, |ok, m| -> Result<bool> {
                let trusted = m.inventory(root, &mut files)?;
                Ok(ok && trusted)
            });
            let trusted = match check {
                Ok(v) => v,
                Err(e) => {
                    plan.audit.blocked.insert(target.clone(), e.to_string());
                    continue;
                }
            };
            if files.is_empty() {
                let p = root.join(target);
                if (a.empty_only || a.tree && target.starts_with(".runtime/")) && p.is_dir() {
                    dirs.insert(p);
                }
                continue;
            }
            let chosen = |p: &String| self.args.run.retire.contains(p);
            if !trusted && a.pair.is_some() && files.keys().any(chosen) {
                ensure!(files.keys().all(chosen), "incomplete pair: {target}");
            }
            for (name, (bytes, hash)) in files {
                plan.record(id, &name, &Some(hash), &None)?;
                // Partial retirement can reveal the original tree. Do not expand this transaction.
                let deferred = prior.is_some_and(|old| {
                    old.review.contains_key(&name) || self.args.run.preserve.contains(&name)
                });
                if !trusted || deferred {
                    let reason = if a.pair.is_some() {
                        "unverified, modified or incomplete pair"
                    } else {
                        "unverified or edited"
                    };
                    plan.audit.review.insert(name.clone(), reason.into());
                    if !chosen(&name) {
                        continue;
                    }
                }
                let file = safe(root, name)?;
                ancestors(&mut dirs, &file, &root.join(target));
                plan.changes.push(Change::new(file, Some(bytes), None));
            }
        }
        let codex = root.join(".codex");
        for c in plan.changes.iter().filter(|c| c.after.is_none()) {
            ancestors(&mut dirs, &c.path, &codex);
        }
        dirs.remove(&codex);
        for p in dirs.into_iter().rev() {
            let mut written = plan.changes.iter().filter(|c| c.after.is_some());
            let mut empty = !written.any(|c| c.path.starts_with(&p));
            for child in fs::read_dir(&p)? {
                let file = child?.path();
                if !plan.empty.contains_key(&file) && !plan.retiring(&file) {
                    empty = false;
                    let key = relative(root, &file)?;
                    if !plan.inputs.contains_key(&key.to_lowercase()) {
                        plan.audit.kept.insert(key, "unclaimed entry".into());
                    }
                }
            }
            if empty {
                plan.empty.insert(p.clone(), dir_id(&p)?);
            }
        }
        Ok(())
    }

    fn check_project(&self, plan: &mut Plan) -> Result<()> {
        let codex = safe(&self.root, ".codex")?;
        let stamp = ".bridgeforge_codex_version";
        if safe(&self.root, stamp)?.try_exists()? && !plan.retiring(&self.root.join(stamp)) {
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
            if json && path != codex.join("hooks.json") && !plan.retiring(&path) {
                plan.gaps.push(relative(&self.root, &path)?);
            }
        }
        Ok(())
    }
}

fn merge_public(current: &str, template: &str, history: &[String]) -> Result<String> {
    let new = bridge_utility::public_block(template)?;
    if current.is_empty() {
        return Ok(template.to_owned());
    }
    if !current.contains("BRIDGEFORGE:") {
        let [_, _, own, done] = bridge_utility::MARKERS;
        return Ok(format!("{new}\n\n{own}\n{current}\n{done}\n"));
    }
    let old = bridge_utility::public_block(current)?;
    let normalized = old.replace("\r\n", "\n");
    let known = normalized == new || history.contains(&sha256(normalized.as_bytes()));
    ensure!(known, "unknown AGENTS public content, preserved");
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
    let empty = Item::Table(toml_edit::Table::new());
    let agents = doc.entry("agents").or_insert(empty);
    let table = agents.as_table_like_mut().context("invalid agents")?;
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
    let unique = count(current) == count(&doc.to_string());
    ensure!(unique, "duplicate JSON field in hooks");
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

fn dir_id(path: &Path) -> Result<((u32, u64), u64)> {
    use std::os::windows::fs::MetadataExt;
    check_path(path)?;
    let dir = bridge_utility::metadata_handle(path)?;
    let meta = dir.metadata()?;
    ensure!(meta.is_dir() && !linked(&meta), "invalid runtime directory");
    Ok((identity(&dir)?, meta.creation_time()))
}

#[derive(Serialize)]
struct Relocation {
    from: PathBuf,
    to: PathBuf,
    id: ((u32, u64), u64),
}

impl Relocation {
    fn rename(&self, reverse: bool) -> Result<()> {
        let (mut from, mut to) = (&self.from, &self.to);
        if reverse {
            std::mem::swap(&mut from, &mut to);
        }
        check_path(to)?;
        let ready = dir_id(from)? == self.id && !to.try_exists()?;
        ensure!(ready, "directory changed: {}", from.display());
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
    audit: Audit,
    empty: BTreeMap<PathBuf, ((u32, u64), u64)>,
}

impl Plan {
    fn retiring(&self, path: &Path) -> bool {
        self.changes
            .iter()
            .any(|c| c.path == path && c.after.is_none())
    }

    fn current(&self) -> bool {
        self.changes.is_empty() && self.moves.is_empty() && self.empty.is_empty()
    }

    fn record(&mut self, id: &str, target: &str, before: &Digest, after: &Digest) -> Result<()> {
        let key = target.replace('\\', "/").to_lowercase();
        let input = json!({"id": id, "before": before, "after": after});
        let prior = self.inputs.insert(key, input);
        ensure!(prior.is_none(), "duplicate target {target}");
        Ok(())
    }

    fn digest(&self, setup: &Install) -> Result<String> {
        let identity = build_id(&INPUTS.map(|(_, data)| data));
        let scope = (&setup.source, &setup.root, &setup.args);
        let run = &setup.args.run;
        let details = serde_json::to_vec(&(scope, self, &run.retire, &run.preserve))?;
        Ok(fingerprint([identity.as_bytes(), &details]))
    }

    fn install(&mut self, setup: &Install, hash: &str, items: &[Value]) -> Result<PathBuf> {
        let root = &setup.root;
        let prefix = if setup.args.user { "" } else { ".runtime/" };
        let location = safe(root, format!("{prefix}bridgeforge/install"))?;
        let _lock = lock(&location.join("install.lock"))?;
        let unchanged = || -> Result<bool> { Ok(setup.plan(None)?.digest(setup)? == hash) };
        ensure!(unchanged()?, "plan changed before backup");
        let mut tmp = tempfile::Builder::new();
        let backup = tmp.prefix("backup-").tempdir_in(&location)?.keep();
        let mut files = BTreeMap::new();
        for c in &self.changes {
            let rel = c.path.strip_prefix(root)?;
            let key = relative(root, &c.path)?.to_lowercase();
            let entry = self.inputs.get(&key).context("missing change record")?;
            files.insert(key, entry);
            if let Some(data) = &c.before {
                bridge_utility::backup(&safe(&backup, rel)?, data)?;
            }
        }
        let record = json!({"fingerprint":hash,"changes":items,"files":files,"moves":self.moves,"empty":self.empty});
        let restore = serde_json::to_vec_pretty(&record)?;
        write(&backup.join("restore.json"), &restore)?;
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
                ensure!(dir_id(path)? == *id, "changed: {}", path.display());
                fs::remove_dir(path).with_context(|| path.display().to_string())?;
                pruned.push(path);
            }
            let check = setup.plan(Some(&self.audit))?;
            let audit = &mut self.audit;
            for key in check.audit.blocked.keys() {
                ensure!(audit.blocked.contains_key(key), "new block: {key}");
            }
            for change in &self.changes {
                change.verify(&change.after)?;
            }
            let current = check.gaps.is_empty() && check.current();
            ensure!(current, "installed files do not match the source");
            audit.review = check.audit.review;
            let kept = &audit.kept;
            audit.review.retain(|k, _| !kept.contains_key(k));
            audit.blocked = check.audit.blocked;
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
        Ok(backup)
    }
}

fn execute(setup: &Install) -> Result<Value> {
    let mut plan = setup.plan(None)?;
    let hash = plan.digest(setup)?;
    let run = &setup.args.run;
    plan.audit.decide(run)?;
    let root = &setup.root;
    let mut items = Vec::new();
    for c in &plan.changes {
        let path = relative(root, &c.path)?;
        let action = match (&c.before, &c.after) {
            (_, None) => "retire",
            (None, _) => "create",
            _ => "replace",
        };
        let mut item = json!({"path":path,"action":action});
        if c.after.is_none() {
            item["reason"] = if run.retire.contains(&path) {
                json!("approved")
            } else {
                json!("obsolete")
            };
        }
        items.push(item);
    }
    let (status, backup) = match &run.apply {
        _ if !plan.gaps.is_empty() => ("blocked", None),
        Some(expected) if *expected != hash => anyhow::bail!("plan changed; no files written"),
        _ if plan.current() => ("current", None),
        Some(_) => ("applied", Some(plan.install(setup, &hash, &items)?)),
        None => ("planned", None),
    };
    let output = json!({"root":root,"status":status,"fingerprint":hash,"changes":items,
        "evidence":sha256(&serde_json::to_vec(&plan.inputs)?),"empty":plan.empty.keys().collect::<Vec<_>>(),
        "moves":plan.moves,"gaps":plan.gaps,"backup":backup});
    let empty_dirs = !plan.empty.is_empty();
    Ok(plan.audit.result(output, run, &plan.changes, empty_dirs))
}

fn main() -> Result<()> {
    let setup = Install::new()?;
    bridge_utility::report(execute(&setup), setup.args.run.check)
}
