//! End-to-end tests driving real `zsh -f` sessions with `toma init zsh`.

#[path = "support/procs.rs"]
mod procs;
#[path = "support/pty.rs"]
mod pty;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pty::ZshPty;
use tempfile::TempDir;

const WAIT: Duration = Duration::from_secs(5);
const START_STATUS: &str = "ask · fake/fast · [smol]";

struct FakeEnv {
    _dir: TempDir,
    config_path: String,
    script_path: String,
    log_path: PathBuf,
    pid_path: PathBuf,
    marker_path: PathBuf,
}

impl FakeEnv {
    fn new(mode: &str, timeout_secs: u64, command_override: Option<&str>) -> Self {
        let dir = match TempDir::new() {
            Ok(d) => d,
            Err(err) => panic!("temp dir: {err}"),
        };
        let script_path = dir.path().join("mode.txt");
        let log_path = dir.path().join("calls.log");
        let pid_path = dir.path().join("pids.txt");
        let marker_path = dir.path().join("retry.marker");
        if let Err(err) = fs::write(&script_path, mode) {
            panic!("write mode: {err}");
        }

        let cmd = command_override.map_or_else(
            || {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/stub/fake-model")
                    .to_string_lossy()
                    .into_owned()
            },
            str::to_owned,
        );

        let config = format!(
            "timeout = {timeout_secs}\n\
             backend = \"fake\"\n\
             start_role = \"smol\"\n\
             \n\
             [backends.fake]\n\
             format = \"lines\"\n\
             command = [\"{cmd}\", \"{{model}}\", \"{{role}}\", \"{{user}}\"]\n\
             models = [\"fake/fast\", \"fake/pro\"]\n\
             roles = [\"smol\", \"default\", \"slow\"]\n"
        );
        let config_path = dir.path().join("config.toml");
        if let Err(err) = fs::write(&config_path, config) {
            panic!("write config: {err}");
        }

        Self {
            _dir: dir,
            config_path: config_path.to_string_lossy().into_owned(),
            script_path: script_path.to_string_lossy().into_owned(),
            log_path,
            pid_path,
            marker_path,
        }
    }

    fn spawn(&self, extra: &[(&str, &str)]) -> ZshPty {
        let log = self.log_path.to_string_lossy().into_owned();
        let pid = self.pid_path.to_string_lossy().into_owned();
        let marker = self.marker_path.to_string_lossy().into_owned();
        let mut env: Vec<(&str, &str)> = vec![
            ("TOMA_CONFIG", &self.config_path),
            ("TOMA_FAKE_SCRIPT", &self.script_path),
            ("TOMA_FAKE_LOG", &log),
            ("TOMA_FAKE_PID_FILE", &pid),
            ("TOMA_FAKE_MARKER", &marker),
        ];
        env.extend_from_slice(extra);
        ZshPty::spawn(&env)
    }
}

#[test]
fn handoff_preserves_shell_metacharacters() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);
    let tricky = "-n\necho \"$HOME\" 'x' `id` -n";

    zsh.seed_buffer(tricky);
    zsh.send_bytes(b"\x18\x18");
    zsh.wait_for_screen("⇒", Duration::from_secs(5));
    zsh.send_bytes(b"\r");
    zsh.wait_until_absent("⇒", Duration::from_secs(5));

    assert_eq!(zsh.dump_buffer(), tricky);
}

#[test]
fn e2e_enter_seals_typed_line() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);

    zsh.send_str("ls");
    zsh.wait_for_screen("TOMA_PROMPT> ls", Duration::from_secs(5));

    zsh.send_bytes(b"\x18\x18");
    zsh.wait_for_screen("⇒ ls", Duration::from_secs(5));
    zsh.send_str(" -la");
    zsh.wait_for_screen("⇒ ls -la", Duration::from_secs(5));
    zsh.send_bytes(b"\r");

    zsh.wait_until_absent("⇒", Duration::from_secs(5));
    zsh.wait_for_screen("TOMA_PROMPT> ls -la", Duration::from_secs(5));
    assert_eq!(zsh.dump_buffer(), "ls -la");
}

#[test]
fn e2e_escape_restores_the_line_from_before() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);

    zsh.send_str("before");
    see(&zsh, "TOMA_PROMPT> before");
    zsh.send_bytes(b"\x18\x18");
    zsh.wait_for_screen("⇒", Duration::from_secs(5));
    zsh.send_str(" hello");
    zsh.wait_for_screen("⇒ before hello", Duration::from_secs(5));
    zsh.send_bytes(b"\x1b");

    zsh.wait_until_absent("⇒", Duration::from_secs(5));
    assert_eq!(zsh.dump_buffer(), "before");

    assert_cooked(&zsh);
}

#[test]
fn e2e_two_line_prompt_keeps_upper_line() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);

    zsh.send_str("PS1=$'UPPER_P10K\\n❯ '\n");
    zsh.wait_for_screen("UPPER_P10K\n❯", Duration::from_secs(5));

    zsh.send_bytes(b"\x18\x18");
    zsh.wait_for_screen("UPPER_P10K\n⇒", Duration::from_secs(5));
    zsh.send_str("pwd");
    zsh.wait_for_screen("UPPER_P10K\n⇒ pwd", Duration::from_secs(5));
    zsh.send_bytes(b"\r");

    zsh.wait_until_absent("⇒", Duration::from_secs(5));
    zsh.wait_for_screen("UPPER_P10K\n❯ pwd", Duration::from_secs(5));
    assert_eq!(zsh.dump_buffer(), "pwd");
}

/// Wait up to 5 s for `needle` on screen.
fn see(zsh: &ZshPty, needle: &str) {
    zsh.wait_for_screen(needle, WAIT);
}

/// Open ask mode with ^X^X and wait for the status of the starting selection.
fn open_ask(zsh: &ZshPty, status: &str) {
    zsh.send_bytes(b"\x18\x18");
    see(zsh, status);
}

/// A fake-backend shell already in ask mode on `smol` with `fake/fast`, the request typed and `key` sent.
fn ask_with(mode: &str, request: &str, key: &[u8]) -> (FakeEnv, ZshPty) {
    let env = FakeEnv::new(mode, 30, None);
    let zsh = env.spawn(&[]);
    open_ask(&zsh, START_STATUS);
    zsh.send_str(request);
    zsh.send_bytes(key);
    (env, zsh)
}

/// The terminal is back in cooked mode with echo, as zsh's `stty -a` reports it.
fn assert_cooked(zsh: &ZshPty) {
    let stty = zsh.capture_stty();
    let flags: Vec<&str> = stty.split_whitespace().collect();
    assert!(
        flags.contains(&"icanon"),
        "terminal should be in canonical mode: {stty}"
    );
    assert!(flags.contains(&"echo"), "terminal echo should be enabled: {stty}");
}

#[test]
fn states_1_to_3_ask_and_show_answer() {
    let env = FakeEnv::new("normal", 30, None);
    let zsh = env.spawn(&[]);
    open_ask(&zsh, START_STATUS);

    zsh.send_str("biggest files");
    see(&zsh, "⇒ biggest files");
    zsh.send_bytes(b"\r");
    see(&zsh, "❯ [1/3] du -sh config/* | sort -hr | head -n 5");

    zsh.send_bytes(b"\x1b");
    see(&zsh, "TOMA_PROMPT>");
}

#[test]
fn state_4_tab_cycles() {
    let (_env, zsh) = ask_with("normal", "biggest files", b"\t");
    see(&zsh, "[1/3]");

    zsh.send_bytes(b"\t");
    see(&zsh, "[2/3] find config -type f -exec du -h {} +");

    // Shift-Tab (CSI Z) goes back to [1/3].
    zsh.send_bytes(b"\x1b[Z");
    see(&zsh, "[1/3] du -sh config/* | sort -hr | head -n 5");
    zsh.send_bytes(b"\x1b");
}

#[test]
fn state_5_edit_and_tab_refines() {
    let (env, zsh) = ask_with("refine", "biggest files", b"\t");
    see(&zsh, "❯ [1/2] du -sh config/*");

    zsh.send_str(" - using fd");
    see(&zsh, "⇒ biggest files - using fd");
    zsh.send_bytes(b"\t");
    see(&zsh, "❯ [1/1] fd . config -t f -x du -h");

    let log = fs::read_to_string(&env.log_path).expect("read fake log");
    assert!(
        log.contains("Previous command:\ndu -sh config/*"),
        "expected previous command in refine prompt log: {log}"
    );
    zsh.send_bytes(b"\x1b");
}

#[test]
fn state_6_enter_seals_and_prints_line() {
    let (_env, zsh) = ask_with("normal", "unique request text xyz", b"\t");
    see(&zsh, "[1/3]");
    zsh.send_bytes(b"\r");

    // The sealed line stays above zsh's fresh prompt, which holds the command.
    see(&zsh, "TOMA_PROMPT> du -sh config/*");
    let screen = zsh.screen_contents();
    assert!(
        screen.contains("⇒ unique request text xyz ✓ fake/fast:smol · – tok · $– ·"),
        "sealed line should stay in scrollback above the prompt: {screen}"
    );
    assert_eq!(zsh.dump_buffer(), "du -sh config/* | sort -hr | head -n 5");

    let hist = zsh.capture_history();
    assert!(
        !hist.contains("unique request text xyz"),
        "request must never be added to zsh history: {hist:?}"
    );
}

#[test]
fn state_7_escape_cancels_stream() {
    let (env, zsh) = ask_with("slow_cancel", "cancel me now", b"\r");
    see(&zsh, "streaming-partial-output");
    let pids = procs::read_stub_pids(&env.pid_path);

    zsh.send_bytes(b"\x1b");
    // The request stays in scrollback; the shell line goes back to what it was (empty).
    see(&zsh, "⇒ cancel me now ✗ cancelled\nTOMA_PROMPT>");
    assert_eq!(zsh.dump_buffer(), "");
    procs::assert_all_exit(&pids, Duration::from_secs(2));
}

#[test]
fn state_8_error_then_tab_retries() {
    let (_env, zsh) = ask_with("fail_then_succeed", "list all", b"\r");
    see(&zsh, "❯ fake/fast: rate limited 429 · Tab to retry");

    zsh.send_bytes(b"\t");
    see(&zsh, "❯ [1/1] ls -la");
    zsh.send_bytes(b"\x1b");
}

#[test]
fn state_9_role_key_and_state_10_model_key() {
    let env = FakeEnv::new("normal", 30, None);
    let zsh = env.spawn(&[]);
    open_ask(&zsh, START_STATUS);

    // Ctrl-T cycles the role and keeps the model; Ctrl-P cycles the model and keeps the role.
    zsh.send_bytes(b"\x14");
    see(&zsh, "ask · fake/fast · [default]");
    zsh.send_bytes(b"\x10");
    see(&zsh, "ask · fake/pro · [default]");

    zsh.send_bytes(b"\x1b");
    // Wait for zsh's prompt, not only toma's line: keys sent before toma exits are read by toma.
    see(&zsh, "✗ cancelled\nTOMA_PROMPT>");

    let (role, model) = zsh.dump_meta();
    assert_eq!(role, "default");
    assert_eq!(model, "fake/pro");

    // Re-open toma in the same shell: TOMA_ROLE and TOMA_MODEL carry over.
    open_ask(&zsh, "ask · fake/pro · [default]");
    zsh.send_bytes(b"\x1b");
}

#[test]
fn timeout_shows_error() {
    let env = FakeEnv::new("timeout", 1, None);
    let zsh = env.spawn(&[]);
    open_ask(&zsh, START_STATUS);
    zsh.send_str("slow query");
    zsh.send_bytes(b"\r");
    see(&zsh, "timed out · Tab to retry");
    zsh.send_bytes(b"\x1b");
}

#[test]
fn backend_unavailable_shows_error() {
    let env = FakeEnv::new("normal", 30, Some("/nonexistent/toma-missing-backend-bin"));
    let zsh = env.spawn(&[]);

    // The error is truncated to the terminal width, so match its start, not "Tab to retry".
    open_ask(&zsh, "❯ fake/fast: backend unavailable");
    zsh.send_bytes(b"\x1b");
}

#[test]
fn panic_restores_terminal_and_returns_request() {
    let env = FakeEnv::new("normal", 30, None);
    let zsh = env.spawn(&[("TOMA_TEST_PANIC", "1")]);

    zsh.send_str("keep this line");
    see(&zsh, "TOMA_PROMPT> keep this line");
    open_ask(&zsh, "⇒ keep this line");
    // Trigger the injected panic on the first keystroke.
    zsh.send_str("x");

    see(&zsh, "TOMA_PROMPT> keep this line");
    assert_eq!(zsh.dump_buffer(), "keep this line");
    assert_cooked(&zsh);
}

#[test]
fn sealed_line_survives_a_multi_line_prompt() {
    let env = FakeEnv::new("normal", 30, None);
    let zsh = env.spawn(&[]);
    // Like p10k with a blank line before a two-line prompt.
    zsh.send_str("PS1=$'\\nUPPER_P10K\\n❯ '\n");
    see(&zsh, "UPPER_P10K\n❯");

    open_ask(&zsh, START_STATUS);
    zsh.send_str("tall prompt request");
    zsh.send_bytes(b"\t");
    see(&zsh, "[1/3]");
    zsh.send_bytes(b"\r");

    see(&zsh, "UPPER_P10K\n❯ du -sh config/*");
    std::thread::sleep(Duration::from_millis(200));
    let screen = zsh.screen_contents();
    assert!(
        screen.contains("⇒ tall prompt request ✓ fake/fast"),
        "sealed line must stay above the redrawn prompt:\n{screen}"
    );
    assert_eq!(zsh.dump_buffer(), "du -sh config/* | sort -hr | head -n 5");
}

/// Wait until the trace file contains `needle`, or panic with what it holds.
fn wait_for_trace(log: &Path, needle: &str) {
    let deadline = Instant::now() + WAIT;
    let mut trace = String::new();
    while Instant::now() < deadline {
        trace = fs::read_to_string(log).unwrap_or_default();
        if trace.contains(needle) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("timed out waiting for {needle:?} in the trace:\n{trace}");
}

#[test]
fn trace_logs_both_sides_when_toma_log_is_set() {
    let env = FakeEnv::new("normal", 30, None);
    let log = env.log_path.with_file_name("trace.log");
    let log_str = log.to_string_lossy().into_owned();
    let zsh = env.spawn(&[("TOMA_LOG", &log_str)]);

    open_ask(&zsh, START_STATUS);
    zsh.send_str("traced request");
    zsh.send_bytes(b"\r");
    see(&zsh, "[1/3]");
    // Stats come after the answer: cancel once they are in, however slow the machine is.
    wait_for_trace(&log, "backend gen=1 Stats(");
    zsh.send_bytes(b"\x1b");
    // That ask was answered, so the cancelled line goes on with what it spent.
    see(&zsh, "✗ cancelled · fake/fast");
    see(&zsh, "s\nTOMA_PROMPT>");

    let trace = fs::read_to_string(&log).expect("read trace");
    for needle in [
        "zsh[",
        "widget start buffer=''",
        "toma[",
        "start line=\"\"",
        "ask gen=1 role=smol model=fake/fast",
        "backend gen=1",
        "key Esc",
        "exit outcome=Cancelled buffer=\"\"",
        "toma exited rc=0",
        "widget end buffer=''",
    ] {
        assert!(trace.contains(needle), "trace lacks {needle:?}:\n{trace}");
    }
}

#[test]
fn sealed_line_carries_the_backend_stats() {
    let (_env, zsh) = ask_with("timed", "timed request", b"\t");
    see(&zsh, "[1/1]");
    // Stats come after the answer; give them a moment, as a person would.
    std::thread::sleep(Duration::from_millis(200));
    zsh.send_bytes(b"\r");

    see(&zsh, "TOMA_PROMPT> du -sh config/*");
    let screen = zsh.screen_contents();
    let sealed = screen
        .lines()
        .find(|l| l.contains("⇒ timed request ✓"))
        .unwrap_or_else(|| panic!("no sealed line:\n{screen}"));
    assert!(
        !sealed.ends_with("· 0.0s"),
        "seconds must come from the backend's stats: {sealed}"
    );
}

#[test]
fn cancel_after_an_answer_shows_what_was_spent() {
    let (_env, zsh) = ask_with("timed", "timed request", b"\t");
    see(&zsh, "[1/1]");
    std::thread::sleep(Duration::from_millis(200));
    zsh.send_bytes(b"\x1b");

    see(&zsh, "⇒ timed request ✗ cancelled · fake/fast:smol · – tok · $– · ");
    see(&zsh, "s\nTOMA_PROMPT>");
    assert_eq!(zsh.dump_buffer(), "");
}

#[test]
fn long_suggestion_wraps_whole_and_the_area_shrinks_back() {
    let (_env, zsh) = ask_with("long", "a very long pipeline", b"\t");
    // The terminal is 80 columns: the 150-column command wraps, and its end is visible before Enter.
    see(&zsh, "❯ [1/2] find . -type f");
    // Rows break at spaces, and continuation rows start under the command.
    see(&zsh, "| xargs rm -i\n  END_OF_LONG");

    // A short alternative takes one row again: the wrapped rows are cleared.
    zsh.send_bytes(b"\t");
    see(&zsh, "❯ [2/2] ls -la");
    std::thread::sleep(Duration::from_millis(200));
    let screen = zsh.screen_contents();
    assert!(
        !screen.contains("END_OF_LONG"),
        "rows of the long suggestion must be cleared:\n{screen}"
    );
    zsh.send_bytes(b"\x1b");
    see(&zsh, "✗ cancelled");
}

#[test]
fn long_suggestion_at_the_bottom_scrolls_the_screen_up() {
    let env = FakeEnv::new("long", 30, None);
    let zsh = env.spawn(&[]);
    // Fill the screen so the prompt sits on its last row.
    zsh.send_str("print -l {1..40}\n");
    see(&zsh, "40\nTOMA_PROMPT>");

    open_ask(&zsh, START_STATUS);
    zsh.send_str("a very long pipeline");
    zsh.send_bytes(b"\t");
    see(&zsh, "⇒ a very long pipeline");
    see(&zsh, "| xargs rm -i\n  END_OF_LONG");

    zsh.send_bytes(b"\r");
    see(&zsh, "TOMA_PROMPT> find . -type f");
    let screen = zsh.screen_contents();
    assert!(
        screen.contains("⇒ a very long pipeline ✓"),
        "sealed line kept after scrolling:\n{screen}"
    );
    assert!(
        !screen.contains("END_OF_LONG\n  "),
        "no stale suggestion rows:\n{screen}"
    );
}
