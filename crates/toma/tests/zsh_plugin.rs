//! Tests sourcing `toma.plugin.zsh` in real `zsh -f` shells, with a stand-in `toma` that counts its runs.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use tempfile::TempDir;

/// What `bindkey` prints in each keymap once the hook is loaded.
const BOUND: &str = "\"^X^X\" _toma_ask\n\"^X^X\" _toma_ask\n";
const PROBE_KEYS: &str = "bindkey -M emacs '^X^X'; bindkey -M viins '^X^X'";
const WARNING: &str = "toma: `toma init zsh` failed; run it to see why\n";

/// What one shell printed, and whether it ended well.
struct Shell {
    stdout: String,
    stderr: String,
    success: bool,
}

/// A folder holding a stand-in `toma`, its run count and the plugin's cache.
struct Sandbox {
    dir: TempDir,
    cache_home: PathBuf,
}

impl Sandbox {
    /// A sandbox with no `toma` installed yet.
    fn new() -> Self {
        let dir = TempDir::new().unwrap_or_else(|err| panic!("temp dir: {err}"));
        fs::create_dir(dir.path().join("bin")).unwrap_or_else(|err| panic!("create bin: {err}"));
        let cache_home = dir.path().join("cache");
        Self { dir, cache_home }
    }

    /// A sandbox whose `toma init zsh` prints the real hook.
    fn with_hook() -> Self {
        let sandbox = Self::new();
        let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shell/zsh.zsh");
        sandbox.install(&format!("cat '{}'", hook.display()));
        sandbox
    }

    /// Install a `toma` that counts its run, then does `body`.
    fn install(&self, body: &str) {
        let bin = self.dir.path().join("bin/toma");
        let script = format!("#!/bin/sh\necho run >> '{}'\n{body}\n", self.runs_file().display());
        fs::write(&bin, script).unwrap_or_else(|err| panic!("write toma: {err}"));
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap_or_else(|err| panic!("chmod toma: {err}"));
    }

    fn runs_file(&self) -> PathBuf {
        self.dir.path().join("runs")
    }

    /// How many times `toma` ran, over every shell.
    fn runs(&self) -> usize {
        fs::read_to_string(self.runs_file()).map_or(0, |text| text.lines().count())
    }

    /// The cached hook, if the plugin wrote one.
    fn cache(&self) -> Option<String> {
        fs::read_to_string(self.cache_home.join("toma/init.zsh")).ok()
    }

    /// Start a shell that runs `before`, sources the plugin, then runs `after`.
    fn start(&self, before: &str, after: &str) -> Shell {
        let plugin = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../toma.plugin.zsh");
        let script = format!(
            "path=('{}' /usr/bin /bin)\n{before}\nsource '{}'\n{after}\n",
            self.dir.path().join("bin").display(),
            plugin.display()
        );
        let out = Command::new("zsh")
            .args(["-f", "-c", &script])
            .env("XDG_CACHE_HOME", &self.cache_home)
            .output()
            .unwrap_or_else(|err| panic!("run zsh: {err}"));
        Shell {
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            success: out.status.success(),
        }
    }
}

#[test]
fn first_start_runs_toma_once_and_binds() {
    let sandbox = Sandbox::with_hook();
    let shell = sandbox.start("", PROBE_KEYS);
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), (BOUND, ""));
    assert_eq!(sandbox.runs(), 1);
    let cache = sandbox.cache().unwrap_or_default();
    assert!(cache.starts_with("# toma-init "), "cache: {cache:?}");
}

/// Start two shells: only the first runs `toma`, and the second still has the hook.
fn assert_second_start_reuses_the_cache(sandbox: &Sandbox) {
    sandbox.start("", "");
    let shell = sandbox.start("", PROBE_KEYS);
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), (BOUND, ""));
    assert_eq!(sandbox.runs(), 1);
}

#[test]
fn second_start_runs_nothing_and_binds() {
    assert_second_start_reuses_the_cache(&Sandbox::with_hook());
}

#[test]
fn changed_binary_refreshes_the_hook() {
    let sandbox = Sandbox::with_hook();
    sandbox.start("", "");
    sandbox.install("echo HOOK=new");
    let shell = sandbox.start("", "print -r -- $HOOK");
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), ("new\n", ""));
    assert_eq!(sandbox.runs(), 2);
}

#[test]
fn rebuilt_binary_of_the_same_size_refreshes_the_hook() {
    let sandbox = Sandbox::with_hook();
    sandbox.start("", "");
    fs::File::options()
        .append(true)
        .open(sandbox.dir.path().join("bin/toma"))
        .and_then(|bin| bin.set_modified(SystemTime::UNIX_EPOCH))
        .unwrap_or_else(|err| panic!("set mtime: {err}"));
    sandbox.start("", "");
    assert_eq!(sandbox.runs(), 2);
}

#[test]
fn missing_toma_is_silent() {
    let sandbox = Sandbox::new();
    let shell = sandbox.start("setopt errexit", "print done");
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), ("done\n", ""));
    assert!(shell.success);
    assert_eq!(sandbox.cache(), None);
}

#[test]
fn failing_toma_warns_once_and_keeps_cache() {
    let sandbox = Sandbox::with_hook();
    sandbox.start("", "");
    let before = sandbox.cache();
    assert!(before.is_some(), "the first start wrote no cache");
    sandbox.install("exit 3");
    let shell = sandbox.start("setopt errexit", "print -r -- ${+functions[_toma_ask]}");
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), ("0\n", WARNING));
    assert!(shell.success);
    assert_eq!(sandbox.cache(), before);
}

#[test]
fn empty_hook_warns_once() {
    let sandbox = Sandbox::new();
    sandbox.install("exit 0");
    let shell = sandbox.start("setopt errexit", "print done");
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), ("done\n", WARNING));
    assert!(shell.success);
    assert_eq!(sandbox.cache(), None);
}

#[test]
fn unwritable_cache_still_binds() {
    let mut sandbox = Sandbox::with_hook();
    let file = sandbox.dir.path().join("file");
    fs::write(&file, "").unwrap_or_else(|err| panic!("write file: {err}"));
    sandbox.cache_home = file.join("cache");
    let shell = sandbox.start("", PROBE_KEYS);
    assert_eq!((shell.stdout.as_str(), shell.stderr.as_str()), (BOUND, ""));
}

#[test]
fn cache_path_with_a_space_is_reused() {
    let mut sandbox = Sandbox::with_hook();
    sandbox.cache_home = sandbox.dir.path().join("a b");
    assert_second_start_reuses_the_cache(&sandbox);
}

#[test]
fn user_options_survive() {
    let sandbox = Sandbox::with_hook();
    let before = "setopt noclobber ksharrays shwordsplit nounset\noptions_before=\"$(setopt)\"";
    let after = format!("{PROBE_KEYS}; [[ \"$(setopt)\" == \"$options_before\" ]] && print same");
    let shell = sandbox.start(before, &after);
    assert_eq!((shell.stdout, shell.stderr.as_str()), (format!("{BOUND}same\n"), ""));
}

#[test]
fn nothing_leaks() {
    let sandbox = Sandbox::with_hook();
    // An interactive shell has loaded the line editor, with its own parameters, long before any plugin.
    let before = "zmodload zsh/zle; typeset -a had_functions had_parameters\n\
                  had_functions=(${(k)functions}) had_parameters=(${(k)parameters})";
    let after = "now=(${(ok)functions}); print -r -- functions: ${now:|had_functions}\n\
                 now=(${(ok)parameters}); print -r -- parameters: ${${now:|had_parameters}:#now}";
    let shell = sandbox.start(before, after);
    assert_eq!(
        (shell.stdout.as_str(), shell.stderr.as_str()),
        ("functions: _toma_ask _toma_log\nparameters:\n", "")
    );
}
