//! Project write boundaries for Codex and a single sensitive-data check shared with git-sync.
use anyhow::{Context, Result, bail, ensure};
use bridge_utility::{
    checked, directory, exit_on_identity, git, git_top, read, read_limited, safe,
};
use clap::Parser;
use regex::Regex;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    env, io,
    path::{Component, Path, PathBuf},
    process::ExitCode,
    sync::LazyLock,
};
use tree_sitter::Node;

#[derive(Parser)]
#[command(version)]
enum Action {
    Pre,
    Post,
    Staged,
    Outgoing {
        #[arg(long)]
        base: String,
        #[arg(long)]
        head: String,
    },
}

fn main() -> ExitCode {
    let code = include_bytes!("guard_writes.rs");
    exit_on_identity(include_bytes!("../Cargo.toml"), code);
    if let Err(e) = inspect(Action::parse()) {
        eprintln!("BridgeForge: {e:#}");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}

fn inspect(action: Action) -> Result<()> {
    let exe = env::current_exe()?;
    let project = exe
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .context("install guard in the project")?;
    let root = directory(project, false)?;
    if matches!(action, Action::Staged | Action::Outgoing { .. }) {
        ensure!(
            directory(&env::current_dir()?, false)? == root,
            "run this project's guard at its Git root"
        );
        return review_git(&root, action);
    }
    let bytes = read_limited(io::stdin(), 8 << 20)?;
    let payload: Value = serde_json::from_slice(&bytes)?;
    let name = payload["tool_name"].as_str().or(payload["name"].as_str());
    let name = name.context("tool_name")?;
    let input = payload.get("tool_input").or(payload.get("input"));
    let input = input.context("tool_input")?;
    let cwd = input
        .get("workdir")
        .or(input.get("cwd"))
        .or(payload.get("cwd"));
    let base = root.join(cwd.and_then(Value::as_str).unwrap_or("."));
    let mut scope = Scope {
        root: &root,
        cwd: directory(&base, false)?,
        post: matches!(action, Action::Post),
        shifted: false,
        paths: BTreeSet::new(),
    };
    let command = input["command"].as_str().or(input["patch"].as_str());
    let text = command.or(input.as_str()).filter(|s| !s.trim().is_empty());
    let cmd = || text.context("empty command");
    match name {
        "Bash" | "PowerShell" | "shell_command" => {
            // Codex may label Windows shell invocations as Bash.
            let text = cmd()?;
            let powershell = Regex::new(
                r"(?im)(?:^\s*(?:\$\w+\s*=\s*)?&\s*\.\\|\b\w+-(?:content|item|location|file|webrequest|restmethod|object|expression|output|process)\b|\$env:|\]::|-(?:literalpath|path|itemtype|value|outfile)\b)",
            )?;
            let bash = match input["shell"].as_str() {
                Some(s) => matches!(program(s).as_str(), "bash" | "sh" | "zsh"),
                None => name == "Bash" && !powershell.is_match(text),
            };
            scope.shell(text, bash, 0)?;
        }
        "apply_patch" => {
            let header =
                Regex::new(r"(?m)^\*\*\* (?:Add File|Update File|Delete File|Move to): (.*)$")?;
            for m in header.captures_iter(cmd()?) {
                scope.target(m[1].trim(), false)?;
            }
            ensure!(!scope.paths.is_empty(), "unrecognized patch");
        }
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
            let keys = ["file_path", "path", "notebook_path"];
            let mut paths = keys.iter().filter_map(|key| input.get(key));
            let target = paths.next().context("missing edit path")?;
            ensure!(paths.all(|p| p == target), "conflicting edit paths");
            scope.target(target.as_str().context("invalid edit path")?, false)?;
        }
        _ => bail!("unsupported tool"),
    }
    Ok(())
}

const ARTIFACTS: [&str; 3] = [".runtime", ".deps", ".build"];

fn sensitive(name: &str) -> Result<()> {
    static SECRET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:\.env(?:\..*)?|.*\.(?:key|pem|pfx|p12)|id_(?:rsa|ed25519|dsa|ecdsa)(?:\..*)?|\.git-credentials|\.npmrc|\.pypirc|credentials\.json|auth\.json)$").unwrap()
    });
    ensure!(
        !name.split(['\\', '/']).any(|s| SECRET.is_match(s)),
        "sensitive path: {name}"
    );
    Ok(())
}

fn review_paths(bytes: &[u8]) -> Result<()> {
    for name in std::str::from_utf8(bytes)?.split_terminator('\0') {
        sensitive(name)?;
        let key = name.to_ascii_lowercase();
        let artifact = key.split('/').any(|s| ARTIFACTS.contains(&s));
        ensure!(!artifact, "local artifact in Git: {name}");
    }
    Ok(())
}

fn review_git(root: &Path, action: Action) -> Result<()> {
    let run = |args: &[&str]| {
        let mut cmd = git(root)?;
        checked(cmd.env("GIT_NO_REPLACE_OBJECTS", "1").args(args), &[], 90)
    };
    let mut args = vec!["diff", "--cached"];
    let range;
    if let Action::Outgoing { base, head } = &action {
        let oid = |v: &str| matches!(v.len(), 40 | 64) && v.bytes().all(|b| b.is_ascii_hexdigit());
        let current = run(&["rev-parse", "HEAD"])?;
        let tip = std::str::from_utf8(&current)?.trim();
        ensure!(oid(head) && tip == head, "expected full HEAD id");
        range = if base == "empty" {
            head.clone()
        } else {
            ensure!(oid(base), "expected full base id");
            run(&["merge-base", "--is-ancestor", base, head])?;
            format!("{base}..{head}")
        };
        args = vec!["log", "--format=", "--root", "-m", &range];
    }
    args.extend(["--no-color", "--text", "--no-renames"]);
    args.extend(["--no-textconv", "--no-ext-diff", "--diff-filter=ACMRT"]);
    let diff = |opts: &[&str]| run(&[args.as_slice(), opts].concat());
    review_paths(&diff(&["--name-only", "-z", "--"])?)?;
    let patch = diff(&["-p", "-U0", "--"])?;
    let token = regex::bytes::Regex::new(
        r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----|(?:gh[pousr]_|github_pat_|glpat-|sk-proj-)[a-zA-Z0-9_-]{20,}",
    )?;
    let addition = |line: &[u8]| line.starts_with(b"+") && token.is_match(line);
    let found = patch.split(|b| *b == b'\n').any(addition);
    ensure!(!found, "possible credential in Git additions");
    Ok(())
}

static CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.(?:rs|pyi?|[ch](?:pp|xx|\+\+|c|h)?|[jt]sx?|cs|go|java|kt|swift|vue|cu|cuh)$")
        .unwrap()
});

fn encoding(path: &Path) -> Result<()> {
    static TEXT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(?:\.(?:inl|ipp|sql|html|css|md|json|toml|sh|ps1|bat|cmd|ya?ml|txt|ini|cmake|lock)|^VERSION|^pre-commit|^\.gitignore|^\.gitattributes)$").unwrap()
    });
    let file = path
        .file_name()
        .context("missing filename")?
        .to_string_lossy();
    if (CODE.is_match(&file) || TEXT.is_match(&file))
        && !path.is_dir()
        && let Some(bytes) = read(path, 32 << 20)?
    {
        let name = path.display();
        let text = std::str::from_utf8(&bytes).with_context(|| format!("invalid UTF-8: {name}"))?;
        let bom = text.starts_with('\u{feff}');
        ensure!(!bom, "unexpected UTF-8 BOM: {name}");
        let garbled = "?".repeat(3);
        for (i, line) in text.lines().enumerate() {
            let bad = line.contains(['\u{fffd}', '\0']) || line.contains(&garbled);
            ensure!(!bad, "check encoding: {name}:{}", i + 1);
        }
    }
    Ok(())
}

enum Operation {
    Copy,
    Move,
    Rename,
    Directory,
    Value,
    Write,
    Paths,
}

struct Scope<'a> {
    root: &'a Path,
    cwd: PathBuf,
    post: bool,
    shifted: bool,
    paths: BTreeSet<(PathBuf, bool)>,
}

impl Scope<'_> {
    fn local(&self, cwd: &Path, input: impl AsRef<Path>) -> Result<PathBuf> {
        let path = input.as_ref();
        let name = path.to_str().context("invalid target name")?;
        let normalized = name.replace('\\', "/").to_ascii_lowercase();
        static USER_CONFIG: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
            r"^(?:(?:~|\$home|\$\{home\}|\$env:(?:userprofile|home)|%(?:userprofile|home)%)/\.codex|\$(?:env:)?codex_home|\$\{codex_home\}|%codex_home%)/config\.toml$"
        ).unwrap()
        });
        let personal = bridge_utility::profile_path().is_some_and(|p| {
            let file = p.join("config.toml");
            file.to_string_lossy().replace('\\', "/").to_lowercase() == normalized
        });
        let protected = personal || USER_CONFIG.is_match(&normalized);
        ensure!(!protected, "user Codex configuration is protected");
        let invalid = self.shifted || name.is_empty() || name.starts_with('~');
        let parent = path.components().any(|c| c == Component::ParentDir);
        ensure!(!invalid && !parent, "unresolved write location");
        ensure!(!path.has_root() || path.is_absolute(), "ambiguous drive");
        let full = std::path::absolute(cwd.join(path))?;
        let mut cursor = full.as_path();
        while !cursor.try_exists()? {
            cursor = cursor.parent().context("unresolved path")?;
        }
        bridge_utility::check_path(cursor)?;
        let mut resolved = cursor.canonicalize()?;
        resolved.extend(full.strip_prefix(cursor)?);
        let relative = resolved
            .strip_prefix(self.root)
            .context("cross-project write")?;
        let full = safe(self.root, relative)?;
        for p in relative.ancestors().filter(|p| !p.as_os_str().is_empty()) {
            let git = p.file_name().unwrap().eq_ignore_ascii_case(".git");
            let at = self.root.join(p);
            let nested = at.is_dir() && at.join(".git").try_exists()?;
            ensure!(!git && !nested, "Git metadata or nested project");
        }
        Ok(full)
    }

    fn target(&mut self, name: impl AsRef<Path>, folder: bool) -> Result<()> {
        self.check_target(self.local(&self.cwd, name)?, folder)
    }

    fn check_target(&mut self, path: PathBuf, folder: bool) -> Result<()> {
        if !self.post && folder {
            self.paths.insert(folder_key(&path));
        } else if !self.paths.insert((path.clone(), false)) {
            return Ok(());
        }
        if self.post {
            return encoding(&path);
        }
        let relative = path.strip_prefix(self.root)?;
        let rel = relative.to_str().context("path")?.replace('\\', "/");
        sensitive(&rel)?;
        if path.is_file() {
            bridge_utility::single_file(&path)?;
        }
        let key = rel.to_lowercase();
        let top = key.split('/').next().unwrap();
        if ARTIFACTS.contains(&top) {
            return Ok(());
        }
        let reserved = ["target", "dist", "node_modules", ".venv", "__pycache__"];
        for part in key.split('/') {
            let illegal = reserved.contains(&part) || ARTIFACTS.contains(&part);
            ensure!(!illegal, "use project artifact roots");
        }
        let outputs = [".obj", ".pdb", ".rlib", ".pyc", ".exe", ".dll", ".log"];
        let binary = outputs.iter().any(|ext| key.ends_with(ext));
        ensure!(!binary, "misplaced artifact");
        if path.try_exists()? || matches!(top, "scripts" | ".codex") {
            return Ok(());
        }
        let parent = path.parent().unwrap();
        let sources = [
            "source", "src", "include", "crates", "lib", "app", "packages",
        ];
        let new_dir = sources.contains(&top) && (folder || !parent.is_dir());
        if !new_dir && !CODE.is_match(&rel) {
            return Ok(());
        }
        if !new_dir && parent != self.root && parent.is_dir() {
            for entry in std::fs::read_dir(parent)? {
                let entry = entry?;
                let name = entry.file_name();
                if entry.file_type()?.is_file() && CODE.is_match(&name.to_string_lossy()) {
                    return Ok(());
                }
            }
        }
        let module = if folder {
            &rel
        } else {
            rel.rsplit_once('/').map_or(".", |(d, _)| d)
        };
        let agents = read(&self.root.join("AGENTS.md"), 2 << 20)?.unwrap_or_default();
        let marker = format!("<!-- BF:module {module} -->");
        let mut lines = std::str::from_utf8(&agents)?.lines();
        let approved = lines.any(|s| s.trim() == marker);
        ensure!(approved, "new module requires approval: {module}");
        Ok(())
    }

    fn shell(&mut self, text: &str, bash: bool, depth: u8) -> Result<()> {
        ensure!(depth < 4, "excessive shell nesting");
        let mut parser = tree_sitter::Parser::new();
        let language = if bash {
            tree_sitter_bash::LANGUAGE.into()
        } else {
            tree_sitter_powershell::LANGUAGE.into()
        };
        parser.set_language(&language)?;
        let tree = parser.parse(text, None).context("cannot parse shell")?;
        static WRITE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(?i)(?:>|-content\b|out-file|tee-object|\w+-item\b|\b(?:git|mv|cp|rm|tee|del|move|copy|echo|cat|mkdir|rmdir|touch)\b)").unwrap()
        });
        let unsafe_parse = tree.root_node().has_error() && WRITE.is_match(text);
        ensure!(!unsafe_parse, "ambiguous shell write; split the command");
        let mut cursor = tree.walk();
        let mut pending = vec![tree.root_node()];
        while let Some(node) = pending.pop() {
            let raw = &text[node.byte_range()];
            match node.kind() {
                "command" => self.command(node, text, bash, depth)?,
                "redirection" | "file_redirect" if raw.contains('>') && !raw.contains(">&") => {
                    let target = raw.rsplit_once('>').unwrap().1.trim();
                    if !matches!(target, "$null" | "/dev/null" | "NUL") {
                        ensure!(text.is_ascii(), "use the editor for non-ASCII redirection");
                        self.target(literal(target)?, false)?;
                    }
                }
                "invokation_expression" => {
                    static METHODS: LazyLock<Regex> = LazyLock::new(|| {
                        Regex::new(r"(?i)write|append|delete|create|move|copy|replace|save|open")
                            .unwrap()
                    });
                    ensure!(!METHODS.is_match(raw), "use an explicit write path");
                }
                _ => (),
            }
            // Keep lexical order, including nested commands and redirects.
            let start = pending.len();
            pending.extend(node.children(&mut cursor));
            pending[start..].reverse();
        }
        Ok(())
    }

    fn command(&mut self, node: Node, text: &str, bash: bool, depth: u8) -> Result<()> {
        let field = if bash { "name" } else { "command_name" };
        let child = node.child_by_field_name(field);
        let cmd = child.context("unresolved command name")?;
        let program_name = program(literal(&text[cmd.byte_range()])?);
        let name = program_name.as_str();
        let elements = node.child_by_field_name("command_elements").unwrap_or(node);
        let mut cursor = elements.walk();
        let mut words = Vec::new();
        for arg in elements.named_children(&mut cursor) {
            match arg.kind() {
                "command_argument_sep" | "redirection" | "file_redirect" | "comment" => (),
                _ if arg.start_byte() >= cmd.end_byte() => words.push(&text[arg.byte_range()]),
                _ => (),
            }
        }
        let option = |opts: &[&str]| {
            words
                .iter()
                .position(|w| opts.iter().any(|o| w.eq_ignore_ascii_case(o)))
        };
        match name {
            "cd" | "chdir" | "pushd" | "popd" | "set-location" | "push-location"
            | "pop-location" => self.shifted = true,
            "iex" | "invoke-expression" | "eval" | "cmd" | "invoke-command" | "start-process"
            | "saps" => bail!("use an explicit direct command"),
            "pwsh" | "powershell" | "bash" | "sh" | "zsh" => {
                if let Some(i) = option(&["-command", "-c", "-lc"]) {
                    ensure!(i + 2 == words.len(), "dynamic shell command");
                    let script = unquote(words[i + 1])?;
                    ensure!(!script.contains(['$', char::from(96)]), "dynamic subshell");
                    self.shell(script, matches!(name, "bash" | "sh" | "zsh"), depth + 1)?;
                } else {
                    let encoded = option(&["-enc", "-encodedcommand", "-e", "-"]);
                    ensure!(encoded.is_none(), "opaque shell program");
                }
            }
            "python" | "python3" | "py" | "node" | "deno" | "ruby" | "perl"
                if option(&["-c", "-e", "-"]).is_some() =>
            {
                static API: LazyLock<Regex> = LazyLock::new(|| {
                    Regex::new(r#"(?i)write|append|unlink|remove|rmtree|rename|mkdir|exec\(|open\s*\([^)]*['"][wax+]"#).unwrap()
                });
                ensure!(
                    text.is_ascii() && !API.is_match(text),
                    "dynamic script write; use the editor"
                );
            }
            "git" if !self.post => self.git_command(&words)?,
            "invoke-webrequest" | "invoke-restmethod" | "iwr" | "irm" | "curl" | "wget" => {
                let output = ["-outfile", "--output", "-o", "--output-document"];
                for (i, option) in words.iter().enumerate() {
                    let flag = option.to_ascii_lowercase();
                    if output.contains(&flag.as_str()) && *option != "-O" {
                        let dest = words.get(i + 1).context("missing download path")?;
                        self.target(literal(dest)?, false)?;
                    } else if flag.starts_with("-o")
                        || flag.starts_with("--out")
                        || flag.starts_with("--remote-name")
                    {
                        bail!("use an explicit download destination");
                    }
                }
            }
            _ => self.operands(name, &words, bash, text)?,
        }
        Ok(())
    }

    fn git_command(&mut self, words: &[&str]) -> Result<()> {
        let mut base = self.cwd.clone();
        let mut args = words.iter().copied();
        let mut unknown = false;
        let sub = loop {
            match args.next() {
                None => return Ok(()),
                Some("-C") => base = base.join(literal(args.next().context("-C")?)?),
                Some("-c") => unknown |= args.next() != Some("push.followTags=false"),
                Some("--no-optional-locks" | "--no-pager" | "--literal-pathspecs") => (),
                Some("--git-dir" | "--work-tree" | "--config-env") => {
                    args.next();
                    unknown = true
                }
                Some(opt) if opt.starts_with('-') => unknown = true,
                Some(sub) => break literal(sub)?,
            }
        };
        let args = args.map(unquote).collect::<Result<Vec<_>>>()?;
        let query = match sub {
            "status" | "log" | "diff" | "show" | "ls-files" | "rev-parse" | "rev-list"
            | "ls-remote" | "grep" | "for-each-ref" | "cat-file" | "merge-base" | "ls-tree"
            | "describe" | "blame" => true,
            "worktree" => args.first() == Some(&"list"),
            "remote" => matches!(args.first(), None | Some(&"get-url" | &"-v")),
            "config" => args
                .iter()
                .any(|s| s.starts_with("--get") || *s == "--list"),
            "symbolic-ref" => {
                let flags = ["-q", "--quiet", "--short"];
                let mut refs = args.iter().filter(|s| !flags.contains(s));
                refs.next().is_some_and(|s| !s.starts_with('-')) && refs.next().is_none()
            }
            _ => false,
        };
        if query {
            let redirected = args
                .iter()
                .any(|s| s.trim_start_matches(['\'', '"']).starts_with("--output"));
            ensure!(!redirected, "use explicit redirection");
            return Ok(());
        }
        let base = directory(&base, false)?;
        ensure!(
            !self.shifted && !unknown && base.starts_with(self.root),
            "unresolved or external Git write"
        );
        ensure!(
            directory(&git_top(&base)?, false)? == self.root,
            "wrong Git root"
        );
        match sub {
            "clone" | "init" => {
                let mut paths = Vec::new();
                for arg in args {
                    match arg {
                        "--bare" | "--quiet" | "--no-checkout" | "--no-hardlinks" | "--local"
                        | "-q" => (),
                        flag if flag.starts_with('-') => {
                            bail!("unsupported Git destination options")
                        }
                        path => paths.push(literal(path)?),
                    }
                }
                let dest = match (sub, paths.as_slice()) {
                    ("clone", [_, dest]) | ("init", [dest]) => dest,
                    _ => bail!("give an explicit Git destination"),
                };
                self.check_target(self.local(&base, dest)?, true)?;
            }
            "worktree" => bail!("use the native project-scoped entry"),
            "config" => {
                let external = ["--global", "--system", "--file", "-f"];
                for arg in args {
                    let flag = arg.split('=').next().unwrap();
                    ensure!(!external.contains(&flag), "project config only");
                }
            }
            "add" => {
                let mut cmd = git(&base)?;
                cmd.args(["ls-files", "-z", "--full-name", "--modified"]);
                cmd.args(["--others", "--exclude-standard", "--"]);
                for arg in args {
                    let implicit =
                        matches!(arg, "-f" | "--force") || arg.starts_with("--pathspec-from-file");
                    ensure!(!implicit, "explicit Git paths required");
                    if !arg.starts_with('-') {
                        let path = literal(arg)?;
                        sensitive(path)?;
                        cmd.arg(path);
                    }
                }
                review_paths(&checked(&mut cmd, &[], 20)?)?;
            }
            "commit" => review_git(self.root, Action::Staged)?,
            _ => (),
        }
        Ok(())
    }

    fn operands(&mut self, name: &str, words: &[&str], bash: bool, text: &str) -> Result<()> {
        use Operation::*;
        let op = match name {
            "copy-item" | "copy" | "cp" | "cpi" => Copy,
            "move-item" | "move" | "mv" | "mi" => Move,
            "rename-item" | "ren" | "rni" => Rename,
            "mkdir" | "md" => Directory,
            "clear-content" | "remove-item" | "rm" | "del" | "erase" | "ri" | "rmdir" | "rd"
            | "touch" => Paths,
            "set-content" | "sc" | "add-content" | "ac" | "out-file" | "tee-object" => Value,
            "tee" | "new-item" | "ni" | "export-csv" | "export-clixml" => Write,
            _ => return Ok(()),
        };
        if matches!(op, Value | Write) {
            ensure!(text.is_ascii(), "use the editor for non-ASCII shell writes");
        }
        let mut pos = Vec::new();
        let (mut path, mut to, mut item, mut kind) = (None, None, None, None);
        let mut args = words.iter().copied();
        while let Some(word) = args.next() {
            let field = match word.to_ascii_lowercase().as_str() {
                "-path" | "-literalpath" | "-filepath" | "-pspath" => &mut path,
                "-destination" | "-newname" => &mut to,
                "-name" => &mut item,
                "-itemtype" | "-type" => &mut kind,
                "-encoding" | "-value" | "-erroraction" | "-ea" | "-inputobject"
                | "-whatif:$false" => {
                    args.next().context("missing switch value")?;
                    continue;
                }
                "-force" | "-recurse" | "-nonewline" | "-append" | "-passthru" | "-verbose"
                | "-confirm:$false" | "-whatif" | "-notypeinformation" | "--" | "-r" | "-f"
                | "-rf" | "-fr" | "-p" | "-a" => continue,
                _ if word.starts_with('-') => bail!("unsupported write switch"),
                _ => {
                    pos.push(word);
                    continue;
                }
            };
            ensure!(!bash && field.is_none(), "ambiguous path options");
            *field = Some(literal(args.next().context("missing path argument")?)?);
        }
        let directory = kind.is_some_and(|k| k.eq_ignore_ascii_case("directory"));
        let file = kind.is_none_or(|k| k.eq_ignore_ascii_case("file"));
        ensure!(directory || file, "no link creation");
        let folder = directory || matches!(op, Directory);
        let mut rest = pos.into_iter();
        let mut next = |named: Option<_>| match named {
            Some(name) => Ok(Path::new(name)),
            None => literal(rest.next().context("missing write path")?).map(Path::new),
        };
        let source = next(path)?;
        if matches!(op, Copy | Move | Rename) {
            let dest = next(to)?;
            ensure!(rest.next().is_none() && item.is_none(), "multiple operands");
            if !matches!(op, Copy) {
                self.target(source, false)?;
            }
            let target = match op {
                Rename => source.with_file_name(dest),
                _ if self.cwd.join(dest).is_dir() => {
                    dest.join(source.file_name().context("invalid source")?)
                }
                _ => dest.to_owned(),
            };
            // The source may be a directory created earlier in the same command.
            let src = self.cwd.join(source);
            let folder = !self.post && (src.is_dir() || self.paths.contains(&folder_key(&src)));
            self.target(target, folder)?;
        } else {
            ensure!(to.is_none(), "unexpected destination");
            let mut target = source.to_owned();
            target.extend(item);
            self.target(target, folder)?;
            if !matches!(op, Value) {
                for raw in rest {
                    self.target(literal(raw)?, folder)?;
                }
            }
        }
        Ok(())
    }
}

// Compare predicted directories across ordinary and extended Win32 spellings.
fn folder_key(path: &Path) -> (PathBuf, bool) {
    let raw = path.to_string_lossy();
    (raw.trim_start_matches(r"\\?\").to_lowercase().into(), true)
}

fn program(s: &str) -> String {
    let file = s.rsplit(['\\', '/']).next().unwrap();
    let name = file.to_ascii_lowercase();
    name.trim_end_matches(".exe").to_owned()
}

fn unquote(value: &str) -> Result<&str> {
    if let Some(q @ ('\'' | '"')) = value.chars().next() {
        return value[1..].strip_suffix(q).context("unterminated literal");
    }
    Ok(value)
}

fn literal(value: &str) -> Result<&str> {
    let word = unquote(value)?;
    let meta = "$\x60*?%\n\r\"'|<>,[](){}";
    let dynamic = word.starts_with(['~', '@']) || word.chars().any(|c| meta.contains(c));
    ensure!(!word.is_empty() && !dynamic, "unresolved operand");
    Ok(word)
}
