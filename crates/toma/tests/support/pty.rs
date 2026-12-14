//! PTY test harness driving a real `zsh -f` session through `portable-pty` and `vt100`.

use std::fmt::Display;
use std::fs;
use std::io::{Read, Write};
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use tempfile::TempDir;

/// Interactive `zsh -f` session backed by a real pseudo-terminal and `vt100` screen parser.
pub struct ZshPty {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    parser: Arc<Mutex<vt100::Parser>>,
    raw_log: Arc<Mutex<Vec<u8>>>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    _temp_dir: TempDir,
    dump_file: PathBuf,
    meta_file: PathBuf,
    seed_file: PathBuf,
    stty_file: PathBuf,
    hist_file: PathBuf,
    _reader_handle: thread::JoinHandle<()>,
}

impl ZshPty {
    /// Spawn `zsh -f` with `toma init zsh` loaded and test helper widgets bound.
    ///
    /// # Panics
    ///
    /// Panics if the PTY, `zsh`, or test setup fails.
    pub fn spawn(extra_env: &[(&str, &str)]) -> Self {
        let temp_dir = must(TempDir::new(), "create temp dir");
        let dump_file = temp_dir.path().join("buffer.dump");
        let meta_file = temp_dir.path().join("meta.dump");
        let seed_file = temp_dir.path().join("buffer.seed");
        let stty_file = temp_dir.path().join("stty.dump");
        let hist_file = temp_dir.path().join("hist.dump");

        let bin_path = PathBuf::from(env!("CARGO_BIN_EXE_toma"));
        let Some(bin_dir) = bin_path.parent() else {
            panic!("toma binary has no parent dir: {}", bin_path.display());
        };
        let existing_path = std::env::var("PATH").unwrap_or_default();
        let new_path = format!("{}:{existing_path}", bin_dir.display());

        let pty_system = native_pty_system();
        let pair = must(
            pty_system.openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            }),
            "open pty",
        );

        let mut cmd = CommandBuilder::new("zsh");
        cmd.arg("-f");
        cmd.env("TERM", "xterm-256color");
        cmd.env("PATH", new_path);
        cmd.env("ZDOTDIR", temp_dir.path());
        cmd.env("HISTFILE", temp_dir.path().join("histfile"));
        cmd.env("TOMA_TEST_DUMP", &dump_file);
        cmd.env("TOMA_TEST_META", &meta_file);
        cmd.env("TOMA_TEST_SEED", &seed_file);
        cmd.env("TOMA_TEST_STTY", &stty_file);
        cmd.env("TOMA_TEST_HIST", &hist_file);
        for (k, v) in extra_env {
            cmd.env(k, v);
        }

        let child = must(pair.slave.spawn_command(cmd), "spawn zsh -f");
        drop(pair.slave);

        let reader = must(pair.master.try_clone_reader(), "clone pty reader");
        let writer: Arc<Mutex<Box<dyn Write + Send>>> =
            Arc::new(Mutex::new(must(pair.master.take_writer(), "take pty writer")));
        let rows = NonZero::new(24u16).unwrap_or(NonZero::<u16>::MIN);
        let cols = NonZero::new(80u16).unwrap_or(NonZero::<u16>::MIN);
        let parser = Arc::new(Mutex::new(vt100::Parser::new(rows, cols, 200)));
        let raw_log = Arc::new(Mutex::new(Vec::<u8>::new()));

        let reader_handle = spawn_reader_thread(reader, &parser, &writer, &raw_log);
        let init_file = write_init_script(temp_dir.path());

        let pty = Self {
            writer,
            parser,
            raw_log,
            child,
            _temp_dir: temp_dir,
            dump_file,
            meta_file,
            seed_file,
            stty_file,
            hist_file,
            _reader_handle: reader_handle,
        };

        pty.send_str(&format!("source '{}'\n", init_file.display()));
        pty.wait_for_screen("READY_MARKER\nTOMA_PROMPT>", Duration::from_secs(5));
        pty
    }

    /// Send raw bytes to the PTY.
    pub fn send_bytes(&self, bytes: &[u8]) {
        let mut w = must(self.writer.lock(), "lock writer");
        must(w.write_all(bytes), "write pty");
        must(w.flush(), "flush pty");
    }

    /// Send a UTF-8 string to the PTY.
    pub fn send_str(&self, s: &str) {
        self.send_bytes(s.as_bytes());
    }

    /// Return the current visible terminal contents.
    #[must_use]
    pub fn screen_contents(&self) -> String {
        must(self.parser.lock(), "lock parser").screen().contents()
    }

    /// Dump `TOMA_ROLE|TOMA_MODEL` from the live zsh shell.
    #[must_use]
    pub fn dump_meta(&self) -> (String, String) {
        let _ = fs::remove_file(&self.meta_file);
        self.send_bytes(b"\x18\x02");
        let content = wait_for_file(&self.meta_file, Duration::from_secs(5));
        let (role, model) = content.split_once('|').unwrap_or((&content, ""));
        (role.to_owned(), model.to_owned())
    }

    /// Capture zsh's in-memory history (`fc -l 1`).
    #[must_use]
    pub fn capture_history(&self) -> String {
        let _ = fs::remove_file(&self.hist_file);
        self.send_bytes(b"\x15");
        self.send_str(
            "fc -l 1 > \"$TOMA_TEST_HIST.tmp\" 2>/dev/null; mv \"$TOMA_TEST_HIST.tmp\" \"$TOMA_TEST_HIST\"\n",
        );
        wait_for_file(&self.hist_file, Duration::from_secs(5))
    }

    /// Wait until `needle` appears on screen or panic after `timeout`.
    pub fn wait_for_screen(&self, needle: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if self.screen_contents().contains(needle) {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let escaped: String = must(self.raw_log.lock(), "lock log")
            .iter()
            .flat_map(|&b| std::ascii::escape_default(b))
            .map(char::from)
            .collect();
        panic!(
            "timed out waiting for {needle:?} on screen.\n--- screen ---\n{}\n--- raw ---\n{escaped}",
            self.screen_contents(),
        );
    }

    /// Wait until `needle` is absent from the visible screen or panic after `timeout`.
    pub fn wait_until_absent(&self, needle: &str, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if !self.screen_contents().contains(needle) {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!(
            "timed out waiting for {needle:?} to disappear from screen.\n--- screen ---\n{}",
            self.screen_contents(),
        );
    }

    /// Seed zsh's `BUFFER` byte-for-byte using the test widget.
    pub fn seed_buffer(&self, value: &str) {
        must(fs::write(&self.seed_file, value.as_bytes()), "write seed file");
        // Send Ctrl-X Ctrl-Y to load BUFFER from the seed file.
        self.send_bytes(b"\x18\x19");
        thread::sleep(Duration::from_millis(120));
    }

    /// Dump zsh's current `BUFFER` byte-for-byte via the test widget.
    #[must_use]
    pub fn dump_buffer(&self) -> String {
        let _ = fs::remove_file(&self.dump_file);
        // Ctrl-X Ctrl-B: never end on ^D, which zsh reads as EOF on an empty line.
        self.send_bytes(b"\x18\x02");
        wait_for_file(&self.dump_file, Duration::from_secs(5))
    }

    /// Capture `stty -a` output by clearing the line and running `stty -a` in zsh.
    #[must_use]
    pub fn capture_stty(&self) -> String {
        let _ = fs::remove_file(&self.stty_file);
        // Ctrl-U clears the current line, then run stty -a redirected to the dump file.
        self.send_bytes(b"\x15");
        self.send_str("stty -a > \"$TOMA_TEST_STTY.tmp\"; mv \"$TOMA_TEST_STTY.tmp\" \"$TOMA_TEST_STTY\"\n");
        wait_for_file(&self.stty_file, Duration::from_secs(5))
    }
}

impl Drop for ZshPty {
    /// Let a `toma` that is leaving finish before the shell is killed: the hang-up would stop it while it
    /// writes its coverage profile, and `cargo llvm-cov` fails on a half-written one.
    fn drop(&mut self) {
        if let Some(pid) = self.child.process_id() {
            let deadline = Instant::now() + Duration::from_secs(2);
            while has_children(pid) && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(20));
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Whether any process has `pid` as its parent.
fn has_children(pid: u32) -> bool {
    Command::new("pgrep")
        .args(["-P", &pid.to_string()])
        .output()
        .is_ok_and(|out| out.status.success())
}

fn spawn_reader_thread(
    mut reader: Box<dyn Read + Send>,
    parser: &Arc<Mutex<vt100::Parser>>,
    writer: &Arc<Mutex<Box<dyn Write + Send>>>,
    raw_log: &Arc<Mutex<Vec<u8>>>,
) -> thread::JoinHandle<()> {
    let reader_parser = Arc::clone(parser);
    let reader_writer = Arc::clone(writer);
    let reader_log = Arc::clone(raw_log);

    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut pending_dsr: Vec<u8> = Vec::new();
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            if let Ok(mut log) = reader_log.lock() {
                log.extend_from_slice(chunk);
            }
            let mut dsr_count = 0usize;
            pending_dsr.extend_from_slice(chunk);
            while let Some(pos) = find_subslice(&pending_dsr, b"\x1b[6n") {
                dsr_count += 1;
                pending_dsr.drain(..pos + 4);
            }
            if pending_dsr.len() > 8 {
                let keep = pending_dsr.len() - 4;
                pending_dsr.drain(..keep);
            }

            let cursor_pos = if let Ok(mut p) = reader_parser.lock() {
                p.process(chunk);
                p.screen().cursor_position()
            } else {
                (0, 0)
            };

            if dsr_count > 0
                && let Ok(mut w) = reader_writer.lock()
            {
                let reply = format!("\x1b[{};{}R", cursor_pos.0 + 1, cursor_pos.1 + 1);
                for _ in 0..dsr_count {
                    let _ = w.write_all(reply.as_bytes());
                }
                let _ = w.flush();
            }
        }
    })
}

fn write_init_script(dir: &Path) -> PathBuf {
    let init_file = dir.join("init.zsh");
    let init_script = concat!(
        "unsetopt BEEP\n",
        "setopt NO_PROMPT_SP\n",
        "PS1='TOMA_PROMPT> '\n",
        "RPROMPT=''\n",
        "eval \"$(toma init zsh)\"\n",
        "_toma_test_dump() { ",
        "print -rn -- \"$BUFFER\" > \"$TOMA_TEST_DUMP.tmp\"; ",
        "mv \"$TOMA_TEST_DUMP.tmp\" \"$TOMA_TEST_DUMP\"; ",
        "print -rn -- \"${TOMA_ROLE:-}|${TOMA_MODEL:-}\" > \"$TOMA_TEST_META.tmp\"; ",
        "mv \"$TOMA_TEST_META.tmp\" \"$TOMA_TEST_META\"; ",
        "}\n",
        "zle -N _toma_test_dump\n",
        "bindkey '^X^B' _toma_test_dump\n",
        "_toma_test_seed() { ",
        "IFS= read -r -d '' BUFFER < \"$TOMA_TEST_SEED\" || true; ",
        "CURSOR=$#BUFFER; ",
        "zle reset-prompt; ",
        "}\n",
        "zle -N _toma_test_seed\n",
        "bindkey '^X^Y' _toma_test_seed\n",
        "print -r -- 'READY_MARKER'\n",
    );
    must(fs::write(&init_file, init_script), "write init.zsh");
    init_file
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Wait for `path` and read it. The shell must write a `.tmp` file and rename it to `path`: a plain `> path`
/// creates the file before its content, and this would read it empty.
fn wait_for_file(path: &Path, timeout: Duration) -> String {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Ok(bytes) = fs::read(path) {
            return must(String::from_utf8(bytes), "utf8 dump file");
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("timed out waiting for file {}", path.display());
}

fn must<T, E: Display>(res: Result<T, E>, ctx: &str) -> T {
    match res {
        Ok(value) => value,
        Err(err) => panic!("{ctx}: {err}"),
    }
}
