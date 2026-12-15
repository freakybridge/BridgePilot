//! Install one project, the factory mirror, or a user profile. The default is a read-only plan.
use anyhow::{Context, Result, ensure};
use bridge_utility::{
    Change, InstallPlan, build_id, check_path, checkout, codex_home, dir_id, linked, read, safe,
    sha256, verified_tool, verify_sources,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, Item};

const CODE: &[u8] = include_bytes!("install.rs");
const ASSETS: &str = include_str!("assets.toml");
const MANIFEST: &[u8] = include_bytes!("../Cargo.toml");
const INPUTS: [(&str, &[u8]); 3] = [
    ("source/forge/Cargo.toml", MANIFEST),
    ("source/forge/installer/install.rs", CODE),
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
    project: Vec<PathBuf>,
    #[arg(long)]
    user: bool,
    /// Replace the user's AGENTS.md with the bundled preferences when they differ.
    #[arg(long, requires = "user")]
    replace_preferences: bool,
    #[command(flatten)]
    #[serde(skip)]
    run: bridge_utility::Run,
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
    sha256: Option<String>,
    #[serde(default)]
    retired_hashes: Vec<String>,
    #[serde(default)]
    tree: bool,
    #[serde(default)]
    empty_only: bool,
}

// Shared names (e.g. settings.json) and mixed trees require positive ownership evidence.
fn retire(plan: &mut InstallPlan, path: PathBuf, asset: &Asset) -> Result<()> {
    ensure!(
        !asset.tree || !asset.retired_hashes.is_empty(),
        "unclaimed directory"
    );
    check_path(&path)?;
    if asset.empty_only {
        if fs::read_dir(&path)?.next().is_none() {
            plan.empty.insert(path.clone(), dir_id(&path)?);
        }
        return Ok(());
    }
    ensure!(asset.tree == path.is_dir(), "legacy path type changed");
    let files = bridge_utility::inventory(&path, false)?;
    let owned = if asset.tree {
        let mut tree = String::new();
        for (p, bytes) in &files {
            let key = bridge_utility::slash(p.strip_prefix(&path)?)?;
            tree.push_str(&format!("{key}\n{}\n", sha256(bytes)));
        }
        asset.retired_hashes.contains(&sha256(tree.as_bytes()))
    } else {
        let data = files.get(&path).context("missing retired file")?;
        let known = |b: &[u8]| asset.retired_hashes.contains(&sha256(b));
        let lf = std::str::from_utf8(data)
            .map(|s| s.trim_start_matches('\u{feff}').replace("\r\n", "\n"));
        asset.retired_hashes.is_empty() || known(data) || lf.is_ok_and(|s| known(s.as_bytes()))
    };
    if owned {
        plan.retire(&path, files)?;
    } else {
        plan.kept.insert(path, "unknown contents".into());
    }
    Ok(())
}

struct Install {
    source: PathBuf,
    args: Args,
    assets: BTreeMap<String, Asset>,
    tools: BTreeMap<String, Vec<u8>>,
}

impl Install {
    fn execute(&self, root: &Path) -> Result<Value> {
        let args = &self.args;
        let mut plan = InstallPlan::default();
        let mut moves = Vec::new();
        let mut receipt = BTreeMap::new();
        let (prefix, legacy) = if args.user {
            ("bridgeforge/bin", Mode::ProfileLegacy)
        } else if args.factory {
            (FACTORY, Mode::FactoryLegacy)
        } else {
            (TOOLS, Mode::ProjectLegacy)
        };
        let state = format!("{prefix}/tools.sha256");
        let mut owned = BTreeSet::from([state.clone()]);
        let mut link = None;
        for (id, a) in &self.assets {
            use Mode::*;
            let target = a.target.replacen(TOOLS, prefix, 1);
            if a.mode == legacy || a.mode == Retire && !args.user {
                owned.insert(target.to_lowercase());
                let path = root.join(&target);
                if bridge_utility::absent(&path) {
                    continue;
                }
                let op = if id == "legacy.profile.skills-link" {
                    link_handle(&path).map(|(_, token)| link = Some((path.clone(), token)))
                } else {
                    retire(&mut plan, path.clone(), a)
                };
                if let Err(e) = op {
                    plan.kept.insert(path, e.to_string());
                }
                continue;
            }
            if matches!(
                a.mode,
                Retire | ProfileLegacy | ProjectLegacy | FactoryLegacy
            ) || args.user != matches!(a.mode, User | UserTool)
            {
                continue;
            }
            owned.insert(target.to_lowercase());
            let dest = safe(root, &target)?;
            let binary = matches!(a.mode, Tool | UserTool);
            let before = read(&dest, if binary { LIMIT * 8 } else { LIMIT })?;
            let from = a.source.as_deref().context("missing source")?;
            let after = if binary {
                let data = &self.tools[from];
                receipt.insert(id, sha256(data));
                data.clone()
            } else {
                let raw = read(&safe(&self.source, from)?, LIMIT)?.context("missing template")?;
                let template = std::str::from_utf8(&raw)?.replace("\r\n", "\n");
                ensure!(
                    a.sha256 == Some(sha256(template.as_bytes())),
                    "template changed: {from}"
                );
                let seeded = dest.ends_with(".gitkeep") && dest.parent().is_some_and(Path::is_dir);
                let text = || std::str::from_utf8(before.as_deref().unwrap_or_default());
                match a.mode {
                    User if before.is_some() && !args.replace_preferences => {
                        if before.as_deref() != Some(template.as_bytes()) {
                            plan.kept.insert(dest, "custom preferences".into());
                        }
                        continue;
                    }
                    Managed | User => template,
                    Seed if before.is_some() || seeded => continue,
                    Seed => {
                        let name = root
                            .file_name()
                            .and_then(|s| s.to_str())
                            .context("project name")?;
                        template.replace("{{PROJECT_NAME}}", name)
                    }
                    Public => merge_public(text()?, &template)?,
                    Defaults if text()?.is_empty() => template,
                    Defaults => merge_config(text()?, &template)?,
                    Lines => merge_lines(text()?, &template, target == ".gitignore"),
                    Hooks => merge_hooks(text()?, &template, args.factory)?,
                    _ => unreachable!(),
                }
                .into_bytes()
            };
            plan.files.push(Change::new(dest, before, Some(after)));
        }
        let path = safe(root, state)?;
        let old = read(&path, LIMIT)?;
        let data = serde_json::to_vec_pretty(&receipt)?;
        plan.files.push(Change::new(path, old, Some(data)));
        let key = if args.user {
            "bridgeforge/install"
        } else {
            ".runtime/bridgeforge/install"
        };
        plan.copies(root, key, |k| owned.contains(k))?;
        if !args.project.is_empty() {
            let codex = safe(root, ".codex")?;
            if codex.try_exists()? {
                for entry in walkdir::WalkDir::new(codex) {
                    let p = entry?.into_path();
                    ensure!(!linked(&fs::symlink_metadata(&p)?), "link in .codex");
                    if p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                        && p != root.join(".codex/hooks.json")
                        && !plan.files.iter().any(|c| c.path == p && c.after.is_none())
                    {
                        plan.gaps.push(bridge_utility::slash(&p)?);
                    }
                }
            }
        }
        if !args.user && (!args.factory || args.migrate_runtime) {
            for name in ["config", "download"] {
                let from = safe(root, format!(".runtime/{name}"))?;
                if from.try_exists()? {
                    let to = safe(root, format!(".runtime/keep-{name}"))?;
                    if args.migrate_runtime && !to.try_exists()? {
                        moves.push((dir_id(&from)?, from, to));
                    } else {
                        plan.gaps.push(format!("review migration: .runtime/{name}"));
                    }
                }
            }
        }
        let hooks = root.join(".codex/hooks.json");
        plan.files
            .sort_by_key(|c| (c.after.is_none(), c.path == hooks));
        let scope = json!([build_id(&INPUTS.map(|(_, data)| data)), self.source, args]);
        let mut steps: Vec<_> = moves
            .iter()
            .map(|(id, from, to)| json!({"from":from,"to":to,"id":id}))
            .collect();
        if let Some((p, id)) = &link {
            steps.push(json!({"from":p,"id":id,"link":true}));
        }
        plan.execute(root, args.user, &args.run, scope, json!(steps), || {
            for (done, (id, from, to)) in moves.iter().enumerate() {
                let rename = || {
                    check_path(to)?;
                    ensure!(dir_id(from)? == *id, "migration source changed");
                    atomicwrites::move_atomic(from, to)?;
                    Ok(())
                };
                if let Err(e) = rename() {
                    for (id, src, dst) in moves[..done].iter().rev() {
                        check_path(src)?;
                        ensure!(dir_id(dst)? == *id, "migration rollback conflict");
                        atomicwrites::move_atomic(dst, src)?;
                    }
                    return Err(e);
                }
            }
            if let Some((p, id)) = link {
                let (handle, current) = link_handle(&p)?;
                ensure!(id == current, "junction changed");
                bridge_utility::dispose(&handle, 0)?;
            }
            Ok(())
        })
    }
}

fn merge_public(current: &str, template: &str) -> Result<String> {
    let new = bridge_utility::public_block(template)?;
    if current.is_empty() {
        return Ok(template.to_owned());
    }
    if !current.contains("BRIDGEFORGE:") {
        let [_, _, own, done] = bridge_utility::MARKERS;
        return Ok(format!("{new}\n\n{own}\n{current}\n{done}\n"));
    }
    let old = bridge_utility::public_block(current)?;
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
    let mut doc = current.parse::<DocumentMut>()?;
    let defaults = template.parse::<DocumentMut>()?;
    let empty = Item::Table(toml_edit::Table::new());
    let agents = doc.entry("agents").or_insert(empty);
    let table = agents.as_table_like_mut().context("invalid agents")?;
    let agents = &defaults["agents"];
    let source = agents.as_table().context("missing agent defaults")?;
    let original = table.len();
    for (key, value) in source {
        table.entry(key).or_insert(value.clone());
    }
    if table.len() == original {
        return Ok(current.into());
    }
    Ok(doc.to_string())
}

fn merge_hooks(current: &str, template: &str, factory: bool) -> Result<String> {
    let mut data = template.to_owned();
    if factory {
        for sep in ["/", r"\\"] {
            data = data.replace(&format!(".deps{sep}"), &format!(".build{sep}"));
        }
    }
    let desired: Value = serde_json::from_str(&data)?;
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
    let target = desired["hooks"].as_object().context("invalid template")?;
    for groups in events.values_mut() {
        let groups = groups.as_array_mut().context("invalid hook groups")?;
        for group in groups.iter_mut() {
            let list = group.get_mut("hooks").context("missing handlers")?;
            let handlers = list.as_array_mut().context("invalid hook")?;
            ensure!(!handlers.is_empty(), "empty hook group");
            for h in std::mem::take(handlers) {
                let id = h["bridgeforgeCodexId"].as_str().unwrap_or_default();
                if !id.starts_with(PREFIX) {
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
        let groups = list.as_array_mut().context("invalid group")?;
        groups.splice(0..0, new.iter().cloned());
    }
    if hooks.as_object() == Some(&events) {
        return Ok(current.into());
    }
    *hooks = Value::Object(events);
    Ok(serde_json::to_string_pretty(&doc)? + "\n")
}

fn link_handle(path: &Path) -> Result<(fs::File, Value)> {
    use windows_sys::Win32::Storage::FileSystem::{DELETE, FILE_READ_ATTRIBUTES};
    check_path(path.parent().context("missing link parent")?)?;
    let file = bridge_utility::open_entry(path, DELETE | FILE_READ_ATTRIBUTES, 0)?;
    let (target, hash) = bridge_utility::junction(&file)?;
    let dest = Path::new(&target);
    let stale = dest.ends_with("BridgeForge") && bridge_utility::absent(dest);
    ensure!(stale, "not a stale Forge junction");
    let token = json!([bridge_utility::identity(&file)?, hash]);
    Ok((file, token))
}

fn main() -> Result<()> {
    let args = Args::parse();
    let (source, _) = checkout(&env::current_dir()?)?;
    verify_sources(&source, &INPUTS)?;
    let assets: BTreeMap<String, Asset> = toml_edit::de::from_str(ASSETS)?;
    let kind = if args.user {
        Mode::UserTool
    } else {
        Mode::Tool
    };
    let mut tools = BTreeMap::new();
    for asset in assets.values().filter(|a| a.mode == kind) {
        let name = asset.source.as_deref().context("missing tool name")?;
        tools.insert(name.into(), verified_tool(&source, name)?);
    }
    let setup = Install {
        source,
        args,
        assets,
        tools,
    };
    let args = &setup.args;
    let check = args.run.check;
    if args.project.is_empty() {
        let root = if args.user {
            codex_home()?
        } else {
            setup.source.clone()
        };
        return bridge_utility::report(setup.execute(&root), check);
    }
    ensure!(
        args.project.len() == 1 || args.run.apply.is_none(),
        "apply one fingerprint at a time"
    );
    let mut failed = false;
    for path in &args.project {
        let perform = || {
            let (root, _) = checkout(path)?;
            let factory =
                root == setup.source || root.join("source/forge/installer/assets.toml").exists();
            ensure!(!factory, "use --factory");
            setup.execute(&root)
        };
        if let Err(e) = bridge_utility::report(perform(), check) {
            eprintln!("{}: {e:#}", path.display());
            failed = true;
        }
    }
    ensure!(!failed, "project installation failed");
    Ok(())
}
