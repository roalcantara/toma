//! End-to-end tests driving real `zsh -f` sessions with `toma init zsh`.

#[path = "support/pty.rs"]
mod pty;

use std::time::Duration;

use pty::ZshPty;

#[test]
fn handoff_preserves_shell_metacharacters() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);
    let tricky = "-n\necho \"$HOME\" 'x' `id` -n";

    zsh.seed_buffer(tricky);
    // Open toma with ^X^X, wait for the ⇒ line, then press Enter to seal.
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

    // Press ^X^X to enter toma, append " -la", then press Enter.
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
fn e2e_escape_returns_request() {
    let zsh = ZshPty::spawn(&[("TOMA_BACKEND", "none")]);

    // Press ^X^X, type "hello", then press Esc.
    zsh.send_bytes(b"\x18\x18");
    zsh.wait_for_screen("⇒", Duration::from_secs(5));
    zsh.send_str("hello");
    zsh.wait_for_screen("⇒ hello", Duration::from_secs(5));
    zsh.send_bytes(b"\x1b");

    zsh.wait_until_absent("⇒", Duration::from_secs(5));
    assert_eq!(zsh.dump_buffer(), "hello");

    let stty = zsh.capture_stty();
    let flags: Vec<&str> = stty.split_whitespace().collect();
    assert!(
        flags.contains(&"icanon"),
        "terminal should be in canonical mode: {stty}"
    );
    assert!(flags.contains(&"echo"), "terminal echo should be enabled: {stty}");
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
