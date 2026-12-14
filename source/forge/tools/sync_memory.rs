//! Share opaque Codex memory files through one verified private GitHub repository.
#![windows_subsystem = "windows"]
use anyhow::{Context, Result, bail, ensure};
use bridge_utility::{
    Change, apply, backup, checked, codex_home, directory, exit_on_identity, git_label, git_with,
    linked, lock, output_line, read, safe, sha256, valid_filename, write,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_slice, json, to_vec};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufRead, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, UNIX_EPOCH},
};

const REMOTE: &str = "bridgeforge-codex-memories";
const BRANCH: &str = "refs/heads/main";
const MANIFEST: &str = "snapshot-manifest.json";
const LIMIT: u64 = 32 << 20;
const STORES: [&str; 2] = ["memories", "memories_v2"];
type Files = BTreeMap<String, Vec<u8>>;
type Hashes = BTreeMap<String, String>;
type Devices = BTreeMap<String, u64>;

#[derive(Parser)]
#[command(version)]
enum Action {
    /// Verify a sync, then ensure a 15-minute task.
    Ensure {
        /// Enroll only when gh is signed in as this private repository's owner.
        #[arg(long, conflicts_with = "owner")]
        account: Option<String>,
        #[arg(long, requires = "accept_share")]
        owner: Option<String>,
        #[arg(long, requires = "owner")]
        device: Option<String>,
        #[arg(long, requires = "owner")]
        accept_share: bool,
    },
    /// Approve both native stores for this profile, device and verified repository.
    Enable {
        #[arg(long)]
        owner: String,
        #[arg(long)]
        device: String,
        #[arg(long)]
        accept_share: bool,
    },
    Schedule,
    #[command(hide = true)]
    Scheduled,
    Run,
    Resolve {
        #[arg(long)]
        conflict_id: String,
        #[arg(long, required = true)]
        choose: Vec<String>,
    },
    Status,
    Disable,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Grant {
    version: u8,
    owner: String,
    binding: String,
    device: String,
    repo_id: u64,
    enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    automatic: Option<Runtime>,
}

// A scheduled task does not inherit the Codex session's PATH.
#[derive(Serialize, Deserialize)]
struct Runtime {
    git: PathBuf,
    gh: PathBuf,
}

impl Runtime {
    fn discover(account: Option<&str>) -> Result<Self> {
        let path = env::var_os("PATH").context("missing PATH")?;
        let find = |name: &str| {
            env::split_paths(&path)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(name))
                .find(|p| p.is_file())
                .with_context(|| format!("missing {name} in PATH"))
        };
        let tools = Self {
            git: find("git.exe")?,
            gh: find("gh.exe")?,
        };
        tools.validate()?;
        for exe in [&tools.git, &tools.gh] {
            checked(Command::new(exe).arg("--version"), &[], 10)
                .with_context(|| format!("cannot run {}", exe.display()))?;
        }
        if let Some(expected) = account {
            let user = github("user", Some(&tools)).context("verify GitHub login for Memory")?;
            let login = user["login"].as_str().context("missing GitHub login")?;
            ensure!(
                login.eq_ignore_ascii_case(expected),
                "unexpected GitHub account for Memory"
            );
        }
        Ok(tools)
    }

    fn validate(&self) -> Result<()> {
        for (file, name) in [(&self.git, "git.exe"), (&self.gh, "gh.exe")] {
            ensure!(
                file.is_absolute()
                    && file
                        .file_name()
                        .is_some_and(|v| v.eq_ignore_ascii_case(name))
                    && file.is_file(),
                "invalid {name} path; refresh BP"
            );
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Default)]
struct State {
    repo_id: u64,
    head: Option<String>,
    verified: u64,
    devices: Devices,
    pending: Option<Pending>,
    #[serde(default)]
    last_scheduled: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct Pending {
    commit: String,
    before: Hashes,
}

#[derive(Serialize, Deserialize)]
struct Item {
    path: String,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    schema_version: u8,
    content_sha256: String,
    files: Vec<Item>,
    #[serde(default)]
    devices: Devices,
}

#[derive(Default)]
struct Snapshot {
    files: Files,
    hashes: Hashes,
    objects: Hashes,
    devices: Devices,
    migrate: bool,
}

fn now() -> u64 {
    UNIX_EPOCH.elapsed().unwrap_or_default().as_secs()
}

fn save(path: &Path, value: &impl Serialize) -> Result<()> {
    write(path, &serde_json::to_vec_pretty(value)?)
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    read(path, LIMIT)?.map(|v| Ok(from_slice(&v)?)).transpose()
}

// Codex owns the three root indexes. Never interpret or rebuild them here.
fn shared(name: &str) -> Result<bool> {
    let (store, path) = name.split_once('/').context("missing memory namespace")?;
    ensure!(STORES.contains(&store), "invalid memory store");
    let path = path.to_lowercase();
    let controls = path.chars().any(char::is_control);
    ensure!(!controls && !path.contains('\\'), "invalid memory path");
    let excluded = [".git", "__pycache__", ".bridgeforge", ".bridgeforge-codex"];
    // Device stems and DOS aliases are unsafe even if a file has an extension.
    static RESERVED: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(aux|nul|prn|con|(com|lpt)[[:ascii:]]|.*~[0-9]+)$").unwrap()
    });
    for part in path.split('/') {
        let stem = part.split('.').next().unwrap();
        let safe = valid_filename(part) && !RESERVED.is_match(stem);
        ensure!(safe, "unsafe memory path");
        if excluded.contains(&part) {
            return Ok(false);
        }
    }
    let leaf = path.rsplit('/').next().unwrap();
    let indexes = ["memory.md", "memory_summary.md", "raw_memories.md"];
    let local = indexes.contains(&path.as_str())
        || matches!(leaf, ".ds_store" | "thumbs.db" | "desktop.ini" | MANIFEST);
    let suffixes = [
        ".tmp", ".temp", ".lock", ".lck", ".swp", ".part", ".sqlite", ".sqlite3", ".db", "-wal",
        "-shm", "-journal",
    ];
    Ok(!local && !leaf.starts_with(".~") && !suffixes.iter().any(|ext| leaf.ends_with(ext)))
}

// Every file has already passed shared() and the per-file limit at its input boundary.
fn validate(files: &Files) -> Result<()> {
    let total: usize = files.values().map(Vec::len).sum();
    ensure!(total <= 96 << 20, "memory snapshot size limit");
    let names: BTreeSet<_> = files.keys().map(|p| p.to_lowercase()).collect();
    ensure!(names.len() == files.len(), "unsafe or colliding path");
    for name in &names {
        for (i, _) in name.match_indices('/') {
            ensure!(!names.contains(&name[..i]), "file/directory conflict");
        }
    }
    Ok(())
}

fn capture(home: &Path) -> Result<Files> {
    let mut result = Files::new();
    let mut total = 0;
    for entry in fs::read_dir(home)? {
        let leaf = entry?.file_name().to_string_lossy().to_lowercase();
        let version = leaf.strip_prefix("memories_v");
        if version.is_some_and(|v| v.parse::<u32>().is_ok()) {
            ensure!(STORES.contains(&leaf.as_str()), "unrecognized memory store");
        }
    }
    for store in STORES {
        let dir = safe(home, store)?;
        if !dir.try_exists()? {
            continue;
        }
        ensure!(dir.is_dir(), "invalid memory store");
        for entry in walkdir::WalkDir::new(&dir) {
            let entry = entry?;
            let path = entry.path();
            ensure!(!linked(&fs::symlink_metadata(path)?), "link in memory");
            if entry.file_type().is_dir() {
                continue;
            }
            let rel = path.strip_prefix(home)?;
            let file = rel.to_str().context("invalid file name")?;
            let name = file.replace('\\', "/");
            if shared(&name)? {
                let file = bridge_utility::single_file(path)?;
                let bytes = bridge_utility::read_file(path, file, LIMIT)?;
                total += bytes.len();
                ensure!(total <= 96 << 20, "memory snapshot size limit");
                result.insert(name, bytes);
            }
        }
    }
    validate(&result)?;
    Ok(result)
}

fn url(owner: &str) -> String {
    format!("https://github.com/{owner}/{REMOTE}.git")
}

fn github(endpoint: &str, tools: Option<&Runtime>) -> Result<Value> {
    let mut cmd = Command::new(tools.map_or(Path::new("gh"), |t| &t.gh));
    cmd.env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .args(["api", "--hostname", "github.com", endpoint]);
    Ok(from_slice(&checked(&mut cmd, &[], 30)?)?)
}

fn verify_repo(owner: &str, tools: Option<&Runtime>) -> Result<u64> {
    ensure!(git_label(owner, 39), "invalid GitHub owner");
    let repo = format!("{owner}/{REMOTE}");
    let info = github(&format!("repos/{repo}"), tools)?;
    let same = |key: &str, expected: &str| {
        let value = info[key].as_str().unwrap_or_default();
        value.eq_ignore_ascii_case(expected)
    };
    let matches = same("full_name", &repo) && same("clone_url", &url(owner));
    let private = info["private"] == true && info["visibility"] == "private";
    let valid = private && matches && info["archived"] == false;
    ensure!(valid, "unverified private repository");
    ensure!(
        tools.is_none() || info["permissions"]["push"] == true,
        "private repository is not writable"
    );
    let id = info["id"].as_u64().context("missing repository id")?;
    ensure!(id > 0, "invalid GitHub repository id");
    Ok(id)
}

struct Remote<'a> {
    grant: &'a Grant,
    cache: PathBuf,
    start: Instant,
}

impl Remote<'_> {
    fn command(&self, args: &[&str], data: &[u8]) -> Result<Vec<u8>> {
        let tools = self.grant.automatic.as_ref();
        let mut cmd = git_with(&self.cache, tools.map_or(Path::new("git"), |t| &t.git))?;
        if let Some(t) = tools {
            let path = env::var_os("PATH").unwrap_or_default();
            let first = [&t.gh, &t.git].map(|p| p.parent().unwrap().to_owned());
            cmd.env(
                "PATH",
                env::join_paths(first.into_iter().chain(env::split_paths(&path)))?,
            );
        }
        for key in [
            "GIT_CONFIG_COUNT",
            "GIT_CONFIG_PARAMETERS",
            "GIT_CONFIG",
            "GIT_SSL_NO_VERIFY",
            "GIT_EXEC_PATH",
            "GIT_NAMESPACE",
            "GIT_REPLACE_REF_BASE",
        ] {
            cmd.env_remove(key);
        }
        cmd.env("GIT_CONFIG_GLOBAL", "NUL")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GH_PROMPT_DISABLED", "1");
        for setting in [
            "http.followRedirects=false",
            "http.sslVerify=true",
            "fetch.fsckObjects=true",
            "core.hooksPath=NUL",
            "credential.helper=!gh auth git-credential",
            "user.name=BridgeForge",
            "user.email=bridgeforge@users.noreply.github.com",
        ] {
            cmd.args(["-c", setting]);
        }
        let elapsed = self.start.elapsed().as_secs();
        let left = 280u64.checked_sub(elapsed).context("sync deadline")?;
        checked(cmd.args(args), data, left.min(90))
            .with_context(|| format!("memory git {}", args[0]))
    }

    fn line(&self, args: &[&str], data: &[u8]) -> Result<String> {
        output_line(self.command(args, data)?)
    }

    fn head(&self) -> Result<Option<String>> {
        let repo = verify_repo(&self.grant.owner, self.grant.automatic.as_ref())?;
        ensure!(repo == self.grant.repo_id, "repository identity changed");
        let fetch = self.line(&["remote", "get-url", "--all", "origin"], &[])?;
        let push = self.line(&["remote", "get-url", "--push", "--all", "origin"], &[])?;
        let valid = fetch == url(&self.grant.owner) && push == fetch;
        ensure!(valid, "redirected Git endpoint");
        let refs = self.line(&["ls-remote", "--refs", "origin"], &[])?;
        if refs.is_empty() {
            return Ok(None);
        }
        let suffix = format!("\t{BRANCH}");
        let mut heads = refs.lines().filter_map(|s| s.strip_suffix(&suffix));
        let oid = heads.next().context("missing main branch")?;
        ensure!(valid_id(oid) && heads.next().is_none(), "ambiguous main");
        Ok(Some(oid.to_owned()))
    }

    fn fetch(&self) -> Result<Option<String>> {
        if !safe(&self.cache, "HEAD")?.try_exists()? {
            let init = ["init", "--bare", "--template=", "--initial-branch=main"];
            self.command(&init, &[])?;
            self.command(&["remote", "add", "origin", &url(&self.grant.owner)], &[])?;
        }
        for item in walkdir::WalkDir::new(&self.cache) {
            let meta = fs::symlink_metadata(item?.path())?;
            ensure!(!linked(&meta), "link in cache");
        }
        let query = ["config", "--local", "--no-includes", "--name-only", "-l"];
        let allowed = regex::RegexSet::new([
            r"^core\.(repositoryformatversion|filemode|bare|ignorecase|symlinks|logallrefupdates)$",
            r"^remote\.origin\.(url|fetch)$",
        ])?;
        let keys = self.line(&query, &[])?;
        let valid = keys.lines().all(|k| allowed.is_match(k));
        ensure!(valid, "unexpected memory cache configuration");
        let Some(head) = self.head()? else {
            return Ok(None);
        };
        let fetch = [
            "fetch",
            "--no-tags",
            "--no-recurse-submodules",
            "origin",
            BRANCH,
        ];
        self.command(&fetch, &[])?;
        let fetched = self.line(&["rev-parse", "FETCH_HEAD"], &[])?;
        ensure!(fetched == head, "remote moved during fetch");
        Ok(Some(head))
    }

    fn snapshot(&self, head: Option<&str>) -> Result<Snapshot> {
        let Some(head) = head else {
            return Ok(Snapshot::default());
        };
        ensure!(valid_id(head), "invalid commit");
        let tree = self.command(&["ls-tree", "--full-tree", "-rz", head], &[])?;
        let mut entries = Vec::new();
        let mut batch = Vec::new();
        for row in std::str::from_utf8(&tree)?.split_terminator('\0') {
            let (meta, path) = row.split_once('\t').context("invalid tree")?;
            let blob = meta.strip_prefix("100644 blob ");
            let oid = blob.context("not a regular file")?;
            ensure!(valid_id(oid), "invalid object");
            entries.push((path, oid));
            writeln!(batch, "{oid}")?;
        }
        let payload = self.command(&["cat-file", "--batch"], &batch)?;
        let mut stream = payload.as_slice();
        let mut blobs = BTreeMap::new();
        for (path, oid) in entries {
            let mut header = String::new();
            stream.read_line(&mut header)?;
            let prefix = format!("{oid} blob ");
            let size = header.trim_end().strip_prefix(&prefix);
            let n: usize = size.context("invalid blob")?.parse()?;
            let valid = n as u64 <= LIMIT && stream.get(n) == Some(&b'\n');
            ensure!(valid, "truncated or oversize blob");
            let previous = blobs.insert(path, (&stream[..n], oid));
            ensure!(previous.is_none(), "duplicate object");
            stream = &stream[n + 1..];
        }
        ensure!(stream.is_empty(), "unexpected Git data");
        let (bytes, _) = blobs.remove(MANIFEST).context("no memory manifest")?;
        let manifest: Manifest = from_slice(bytes)?;
        let sum = sha256(&to_vec(&manifest.files)?);
        ensure!(matches!(manifest.schema_version, 1 | 2), "unknown manifest");
        ensure!(sum == manifest.content_sha256, "invalid manifest");
        let migrate = manifest.schema_version == 1;
        let mut snapshot = Snapshot {
            devices: manifest.devices,
            migrate,
            ..Snapshot::default()
        };
        let prefix = if migrate { "memories/" } else { "" };
        for item in manifest.files {
            let name = format!("{prefix}{}", item.path);
            let found = blobs.remove(name.as_str());
            let (data, oid) = found.context("missing or duplicate memory blob")?;
            ensure!(sha256(data) == item.sha256, "memory digest mismatch");
            if shared(&name)? {
                snapshot.objects.insert(item.sha256.clone(), oid.to_owned());
                snapshot.hashes.insert(name.clone(), item.sha256);
                snapshot.files.insert(name, data.to_owned());
            } else {
                ensure!(migrate, "machine-local content in remote");
            }
        }
        ensure!(blobs.is_empty(), "unlisted memory files");
        validate(&snapshot.files)?;
        Ok(snapshot)
    }

    fn commit(&self, parent: Option<&str>, snapshot: &Snapshot, files: &Files) -> Result<String> {
        let mut index = Vec::new();
        let mut stage = |name: &str, bytes: &[u8]| -> Result<String> {
            let hash = sha256(bytes);
            let oid = match snapshot.objects.get(&hash) {
                Some(oid) => oid.clone(),
                None => self.line(&["hash-object", "--no-filters", "-w", "--stdin"], bytes)?,
            };
            ensure!(valid_id(&oid), "invalid created object");
            write!(index, "100644 {oid}\t{name}\0")?;
            Ok(hash)
        };
        let mut items = Vec::new();
        for (name, data) in files {
            let path = name.clone();
            let sha256 = stage(name, data)?;
            items.push(Item { path, sha256 });
        }
        let mut devices = snapshot.devices.clone();
        devices.insert(self.grant.device.clone(), now());
        let manifest = Manifest {
            schema_version: 2,
            content_sha256: sha256(&to_vec(&items)?),
            files: items,
            devices,
        };
        stage(MANIFEST, &serde_json::to_vec_pretty(&manifest)?)?;
        self.command(&["read-tree", "--empty"], &[])?;
        self.command(&["update-index", "-z", "--index-info"], &index)?;
        let tree = self.line(&["write-tree"], &[])?;
        let mut args = vec!["commit-tree", &tree];
        if let Some(id) = parent {
            args.extend(["-p", id]);
        }
        let commit = self.line(&args, b"Sync native memory\n")?;
        let check = self.snapshot(Some(&commit))?;
        ensure!(check.files == *files, "candidate failed verification");
        Ok(commit)
    }
}

fn valid_id(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn preserve(base: &Path, files: &Files) -> Result<()> {
    for (path, bytes) in files {
        backup(&safe(base, path)?, bytes)?;
    }
    Ok(())
}

fn merge(
    state: &Path,
    action: &Action,
    head: Option<&str>,
    base: Option<Hashes>,
    local: &Files,
    origin: &Snapshot,
) -> Result<(Hashes, Files, Vec<Change>)> {
    let remote = &origin.files;
    let ours: Hashes = local.iter().map(|(k, v)| (k.clone(), sha256(v))).collect();
    let theirs = &origin.hashes;
    let id = sha256(&to_vec(&(head, &base, &ours, &theirs))?);
    let mut choices = BTreeMap::new();
    if let Action::Resolve {
        conflict_id,
        choose,
    } = action
    {
        ensure!(conflict_id == &id, "conflict inputs changed; refresh");
        for entry in choose {
            let pair = entry.rsplit_once('=');
            let (name, side) = pair.context("expected file=local|remote")?;
            ensure!(matches!(side, "local" | "remote"), "invalid choice");
            ensure!(choices.insert(name, side).is_none(), "duplicate choice");
        }
    }
    let mut merged = local.clone();
    let mut conflicts = Vec::new();
    let mut changed = Vec::new();
    let known = base.is_some();
    let prior = base.unwrap_or_default();
    let stores: BTreeSet<_> = ours.keys().map(|p| p.split('/').next().unwrap()).collect();
    let names: BTreeSet<_> = ours.keys().chain(theirs.keys()).collect();
    for name in names {
        let l = ours.get(name);
        let r = theirs.get(name);
        let before = prior.get(name);
        let store = name.split_once('/').context("unknown memory namespace")?.0;
        if l == r {
            continue;
        }
        let pull = if !stores.contains(store) || (known && l == before && !remote.is_empty()) {
            true
        } else if (remote.is_empty() && prior.is_empty()) || (known && r == before) {
            false
        } else if let Some(choice) = choices.remove(name.as_str()) {
            choice == "remote"
        } else {
            conflicts.push(name);
            continue;
        };
        if pull {
            let new = remote.get(name).cloned();
            let old = match &new {
                Some(bytes) => merged.insert(name.clone(), bytes.clone()),
                None => merged.remove(name),
            };
            changed.push(Change::new(name.into(), old, new));
        }
    }
    ensure!(choices.is_empty(), "unrelated conflict choice");
    if !conflicts.is_empty() {
        let dir = safe(state, format!("conflicts/{id}"))?;
        preserve(&dir.join("local"), local)?;
        preserve(&dir.join("remote"), remote)?;
        save(&dir.join("paths.json"), &conflicts)?;
        bail!("conflict {id}: see conflicts/{id}/paths.json");
    }
    validate(&merged)?;
    Ok((ours, merged, changed))
}

fn sync(home: &Path, dir: &Path, grant: &Grant, action: &Action, first: bool) -> Result<Value> {
    let remote = Remote {
        grant,
        cache: directory(&safe(dir, "cache.git")?, true)?,
        start: Instant::now(),
    };
    let file = safe(dir, "state.json")?;
    let mut state: State = load(&file)?.unwrap_or_else(|| State {
        repo_id: grant.repo_id,
        ..State::default()
    });
    ensure!(state.repo_id == grant.repo_id, "repository changed");
    let head = remote.fetch()?;
    let origin = remote.snapshot(head.as_deref())?;
    if first {
        ensure!(
            !origin
                .devices
                .keys()
                .any(|id| id.eq_ignore_ascii_case(&grant.device)),
            "device already in use; choose a unique --device"
        );
        save(&dir.join("authorization.json"), grant)?;
    }
    let local = capture(home)?;
    let mut base = None;
    if let Some(previous) = state.head.as_deref() {
        ensure!(valid_id(previous), "bad baseline");
        let tip = head.as_deref().context("remote branch disappeared")?;
        base = Some(if previous == tip {
            origin.hashes.clone()
        } else {
            remote.command(&["merge-base", "--is-ancestor", previous, tip], &[])?;
            remote.snapshot(Some(previous))?.hashes
        });
    }
    // Replay after an interrupted push only if the remote accepted that exact commit.
    if let (Some(pending), Some(tip)) = (state.pending.take(), &head) {
        ensure!(valid_id(&pending.commit), "invalid pending commit");
        let query = ["rev-list", "-1", &pending.commit, "--not", tip];
        if tip == &pending.commit || remote.line(&query, &[])?.is_empty() {
            base = Some(pending.before);
        }
    }
    let (before, merged, mut changes) = merge(dir, action, head.as_deref(), base, &local, &origin)?;
    let upload = merged != origin.files || origin.migrate;
    let restore = !changes.is_empty();
    // Report all conflicts before resolving local paths that might be obstructed.
    for change in &mut changes {
        change.path = safe(home, &change.path)?;
    }
    let commit = if upload {
        Some(remote.commit(head.as_deref(), &origin, &merged)?)
    } else {
        head.clone()
    };
    if restore {
        let id = sha256(&to_vec(&before)?);
        preserve(&safe(dir, format!("backups/{id}"))?, &local)?;
    }
    if upload || restore {
        let id = commit.as_ref().context("missing sync commit")?;
        ensure!(capture(home)? == local, "local memory changed");
        let commit = id.clone();
        state.pending = Some(Pending { commit, before });
        save(&file, &state)?;
        if upload {
            ensure!(remote.head()? == head, "remote advanced");
            remote.command(&["push", "origin", &format!("{id}:{BRANCH}")], &[])?;
        }
    }
    ensure!(remote.head()? == commit, "remote result unknown; retry");
    let verified = remote.snapshot(commit.as_deref())?;
    ensure!(verified.files == merged, "remote snapshot differs");
    // With no local writes the final byte check is also the pre-save check.
    if restore {
        ensure!(capture(home)? == local, "local memory changed");
    }
    state.head = commit;
    state.verified = now();
    if matches!(action, Action::Scheduled) {
        state.last_scheduled = Some(state.verified);
    }
    state.devices = verified.devices;
    state.pending = None;
    apply(&changes, || {
        ensure!(capture(home)? == merged, "restored bytes differ");
        save(&file, &state)
    })?;
    let operation = match (upload, restore) {
        (true, true) => "merge",
        (true, false) => "push",
        (false, true) => "restore",
        (false, false) => "noop",
    };
    Ok(
        json!({"status":operation,"verified":state.verified,"head":state.head,"devices":state.devices,"files":merged.len()}),
    )
}

fn check_task(name: &str, exe: &str) -> Result<bool> {
    let fields = match bridge_utility::task_fields(name)? {
        Some(fields) => fields,
        None => {
            // A failed XML query alone does not prove absence.
            let list = checked(
                bridge_utility::task_command()?.args(["/Query", "/FO", "CSV", "/NH"]),
                &[],
                30,
            )?;
            let prefix = format!("\"\\{name}\",").to_ascii_lowercase();
            if String::from_utf8_lossy(&list)
                .lines()
                .any(|line| line.to_ascii_lowercase().starts_with(&prefix))
            {
                bail!("cannot inspect existing Memory task");
            }
            return Ok(false);
        }
    };
    let who = env::var_os("SystemRoot").context("SystemRoot")?;
    let id = checked(
        Command::new(PathBuf::from(who).join("System32/whoami.exe"))
            .args(["/user", "/fo", "csv", "/nh"]),
        &[],
        10,
    )?;
    let text = String::from_utf8_lossy(&id);
    let sid = text
        .trim()
        .rsplit(',')
        .next()
        .unwrap_or("")
        .trim_matches('"');
    ensure!(sid.starts_with("S-1-"), "cannot verify current user SID");
    validate_task(fields, exe, sid)?;
    Ok(true)
}

fn validate_task(fields: Vec<(String, String)>, exe: &str, sid: &str) -> Result<()> {
    let mut values = BTreeMap::new();
    let required = [
        "trigger",
        "action",
        "Command",
        "Arguments",
        "Interval",
        "LogonType",
        "RunLevel",
        "UserId",
    ];
    for (key, value) in fields {
        ensure!(key != "Enabled" || value == "true", "task disabled");
        ensure!(
            !matches!(
                key.as_str(),
                "RepeatDuration" | "EndBoundary" | "WorkingDirectory"
            ),
            "unexpected task setting"
        );
        if required.contains(&key.as_str()) {
            let prior = values.insert(key, value);
            ensure!(prior.is_none(), "duplicate task field");
        }
    }
    let get = |k: &str| values.get(k).map_or("", String::as_str);
    ensure!(
        get("trigger") == "TimeTrigger" && get("action") == "Exec",
        "unexpected task trigger or action"
    );
    let task = get("Command").trim_matches('"').eq_ignore_ascii_case(exe)
        && get("Arguments") == "scheduled";
    let logon = get("LogonType") == "InteractiveToken";
    let limited = matches!(get("RunLevel"), "" | "LeastPrivilege");
    let valid = task && logon && limited && get("Interval") == "PT15M" && get("UserId") == sid;
    ensure!(valid, "scheduled task differs");
    Ok(())
}

fn task(device: &str, create_missing: bool) -> Result<Value> {
    ensure!(git_label(device, 39), "invalid device");
    let exe = env::current_exe()?;
    let name = format!("BridgeForge-Memory-{device}");
    let path = exe.to_str().context("executable path")?;
    let path = path.trim_start_matches(r"\\?\");
    if check_task(&name, path)? {
        return Ok(json!({"status":"current","task":name}));
    }
    if !create_missing {
        return Ok(json!({"status":"missing","task":name}));
    }
    let command = format!("\"{path}\" scheduled");
    ensure!(!command.contains(['%', '\n', '\r']), "invalid task path");
    let mut create = bridge_utility::task_command()?;
    create.args([
        "/Create", "/SC", "MINUTE", "/MO", "15", "/IT", "/RL", "LIMITED",
    ]);
    checked(create.args(["/TN", &name, "/TR", &command]), &[], 30)?;
    ensure!(
        check_task(&name, path)?,
        "task not found after registration"
    );
    Ok(json!({"status":"registered","task":name}))
}

fn status(dir: &Path, binding: &str, grant: Option<Grant>) -> Result<Value> {
    let state: Option<State> = load(&dir.join("state.json"))?;
    let health: Option<Value> = load(&dir.join("status.json"))?;
    let mut schedule = Value::Null;
    let mut ready = false;
    let auth = match &grant {
        None => "unconfigured",
        Some(g) if g.version != 2 || g.binding != binding => "invalid_binding",
        Some(g) if !g.enabled => "disabled",
        Some(g) => {
            schedule = task(&g.device, false)
                .unwrap_or_else(|e| json!({"status":"blocked","error":format!("{e:#}")}));
            if let Some(tools) = &g.automatic {
                let verified = state.as_ref().is_some_and(|s| {
                    s.repo_id == g.repo_id && s.verified > 0 && s.pending.is_none()
                });
                ready = verified
                    && schedule["status"] == "current"
                    && tools.validate().is_ok()
                    && health.as_ref().is_some_and(|h| {
                        matches!(
                            h["status"].as_str(),
                            Some(
                                "ready"
                                    | "noop"
                                    | "push"
                                    | "restore"
                                    | "merge"
                                    | "current"
                                    | "registered"
                            )
                        )
                    });
                "automatic"
            } else {
                "manual"
            }
        }
    };
    let state = state.map(|s| {
        json!({"head":s.head,"repo_id":s.repo_id,"devices":s.devices,
        "verified":s.verified,"pending":s.pending.is_some(),"last_scheduled":s.last_scheduled})
    });
    Ok(
        json!({"state":state,"last_attempt":health,"enabled":matches!(auth,"manual"|"automatic"),
        "authorization":auth,"owner":grant.as_ref().map(|g|&g.owner),"device":grant.as_ref().map(|g|&g.device),
        "schedule":schedule,"ready":ready}),
    )
}

fn execute(action: Action) -> Result<Value> {
    let exe = env::current_exe()?;
    let home = if matches!(action, Action::Scheduled) {
        directory(exe.ancestors().nth(3).context("profile")?, false)?
    } else {
        directory(&codex_home()?, false)?
    };
    let computer = env::var("COMPUTERNAME")?;
    let binding = sha256(&to_vec(&(&home, &computer))?);
    let installed = safe(&home, "bridgeforge/bin/sync_memory.exe")?;
    let actual = exe.canonicalize()?;
    let authorized = installed.canonicalize()? == actual;
    ensure!(authorized, "use the installed profile binary");
    let dir = safe(&home, "bridgeforge/memory")?;
    let config = safe(&dir, "authorization.json")?;
    let health = safe(&dir, "status.json")?;
    if matches!(action, Action::Status) {
        return status(&dir, &binding, load(&config)?);
    }
    let account = match &action {
        Action::Ensure { account, .. } => account.as_deref(),
        _ => None,
    };
    let explicit = matches!(
        action,
        Action::Enable { .. }
            | Action::Ensure {
                accept_share: true,
                ..
            }
    );
    if !explicit && account.is_none() {
        ensure!(config.is_file(), "Memory sharing is not authorized");
    }
    let _guard = lock(&dir.join("sync.lock"))?;
    let authorization = load::<Grant>(&config)?;
    if let Action::Enable {
        owner,
        device,
        accept_share,
    } = action
    {
        let approved = accept_share && git_label(&device, 39);
        ensure!(approved, "explicit consent and a device name required");
        let repo_id = verify_repo(&owner, None)?;
        if let Some(prior) = authorization {
            let same = prior.repo_id == repo_id && prior.device == device;
            ensure!(same, "profile already bound");
        }
        let grant = Grant {
            version: 2,
            binding,
            owner,
            device,
            repo_id,
            enabled: true,
            automatic: None,
        };
        save(&config, &grant)?;
        return Ok(json!({"status":"authorized","repository_id":repo_id}));
    }
    let first = authorization.is_none();
    let mut grant = match (authorization, &action) {
        (Some(g), _) => g,
        (None, Action::Ensure { owner, device, .. }) => {
            let owner = account
                .or(owner.as_deref())
                .context("missing Memory owner")?;
            let device = device.clone().unwrap_or_else(|| {
                if git_label(&computer, 39) {
                    computer
                } else {
                    format!("PC-{}", &binding[..12])
                }
            });
            ensure!(git_label(&device, 39), "invalid device");
            let tools = Runtime::discover(account)?;
            Grant {
                version: 2,
                owner: owner.into(),
                device,
                repo_id: verify_repo(owner, Some(&tools))?,
                enabled: true,
                binding: binding.clone(),
                automatic: Some(tools),
            }
        }
        _ => bail!("missing authorization"),
    };
    if matches!(action, Action::Disable) {
        grant.enabled = false;
        save(&config, &grant)?;
        return Ok(json!({"status":"disabled"}));
    }
    let valid = grant.version == 2 && grant.enabled && grant.binding == binding;
    let device_ok = git_label(&grant.device, 39);
    ensure!(valid && device_ok, "Memory sharing disabled or invalid");
    let result = (|| {
        let hooks = read(&safe(&home, "hooks.json")?, LIMIT)?.unwrap_or_default();
        let hooks = String::from_utf8(hooks)?.to_lowercase();
        for trigger in ["bridgeforge-memory-hook", "memory-sync hook"] {
            ensure!(!hooks.contains(trigger), "retire old Memory trigger");
        }
        if let Action::Ensure { owner, device, .. } = &action {
            ensure!(
                account
                    .or(owner.as_deref())
                    .is_none_or(|o| o.eq_ignore_ascii_case(&grant.owner))
                    && device.as_ref().is_none_or(|d| d == &grant.device),
                "profile already bound"
            );
            let existing = task(&grant.device, false)?;
            if !first {
                ensure!(
                    account.is_some()
                        || explicit
                        || grant.automatic.is_some()
                        || existing["status"] == "current",
                    "automatic sync needs consent"
                );
                if account.is_some()
                    || !grant
                        .automatic
                        .as_ref()
                        .is_some_and(|t| t.validate().is_ok())
                {
                    let tools = Runtime::discover(account)?;
                    ensure!(
                        verify_repo(&grant.owner, Some(&tools))? == grant.repo_id,
                        "repository identity changed"
                    );
                    grant.automatic = Some(tools);
                    save(&config, &grant)?;
                }
            }
            let sync = sync(&home, &dir, &grant, &action, first)?;
            let schedule = task(&grant.device, true)?;
            return Ok(json!({"status":"ready","sync":sync,"schedule":schedule}));
        }
        if let Some(tools) = &grant.automatic {
            tools.validate()?;
        }
        if !matches!(action, Action::Schedule) {
            return sync(&home, &dir, &grant, &action, false);
        }
        let state: State = load(&dir.join("state.json"))?.context("run and verify a sync first")?;
        let ready =
            state.verified != 0 && state.pending.is_none() && state.repo_id == grant.repo_id;
        ensure!(ready, "sync not verified");
        task(&grant.device, true)
    })();
    let receipt = match &result {
        Ok(value) => value.clone(),
        Err(e) => json!({"status":"pending","time":now(),"error":format!("{e:#}")}),
    };
    save(&health, &receipt)?;
    result
}

fn main() -> Result<()> {
    let code = include_bytes!("sync_memory.rs");
    exit_on_identity(include_bytes!("../Cargo.toml"), code);
    let value = execute(Action::parse()).context("BridgeForge")?;
    println!("{value}");
    Ok(())
}
