//! Integration tests for the `lines` backend.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::{fs, time};

use futures_util::StreamExt;
use nix::sys::signal;
use nix::unistd::Pid;
use tempfile::TempDir;
use toma::backend::lines::Lines;
use toma_core::backend::{AskRequest, BackendError, BackendSettings};
use toma_core::selection::{Model, Role};
use toma_core::session::BackendEvent;

fn stub_script(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/stub/lines")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn lines_backend(script: &str, args: &[&str]) -> Lines {
    let mut cmd = vec![stub_script(script)];
    cmd.extend(args.iter().map(|s| (*s).to_owned()));
    Lines::new(cmd, vec![Model::new("gpt-6-luna")], vec![])
}

fn req_with(system: &str, user: &str) -> AskRequest {
    AskRequest {
        role: Role::new("default"),
        model: Model::new("gpt-6-luna"),
        system: system.to_owned(),
        user: user.to_owned(),
    }
}

fn collect_deltas(events: &[BackendEvent]) -> String {
    let mut out = String::new();
    for ev in events {
        if let BackendEvent::Delta(chunk) = ev {
            out.push_str(chunk);
        }
    }
    out
}

#[tokio::test]
async fn lines_placeholders_are_whole_arguments() {
    let backend = lines_backend(
        "echo-args",
        &["-m", "{model}", "-r", "{role}", "-s", "{system}", "{user}"],
    );
    let tricky = r#"a "b" $c `d`"#;
    let events: Vec<BackendEvent> = backend.ask(req_with("SYS", tricky)).collect().await;
    let raw = collect_deltas(&events);
    let lines: Vec<&str> = raw.lines().collect();
    assert_eq!(
        lines,
        vec![
            "ARG:-m",
            "ARG:gpt-6-luna",
            "ARG:-r",
            "ARG:default",
            "ARG:-s",
            "ARG:SYS",
            &format!("ARG:{tricky}"),
        ]
    );
}

#[tokio::test]
async fn lines_without_system_placeholder_prepends_system() {
    let backend = lines_backend("echo-args", &["{user}"]);
    let events: Vec<BackendEvent> = backend.ask(req_with("SYS RULES", "list files")).collect().await;
    assert_eq!(collect_deltas(&events), "ARG:SYS RULES\n\nlist files\n");
}

#[tokio::test]
async fn lines_streams_then_candidates_and_time_stats() {
    let backend = lines_backend("slow", &["{user}"]);
    let events: Vec<BackendEvent> = backend.ask(req_with("SYS", "list")).collect().await;
    assert!(matches!(
        events.first(),
        Some(BackendEvent::Answering { model }) if model == "gpt-6-luna"
    ));

    let delta_count = events.iter().filter(|e| matches!(e, BackendEvent::Delta(_))).count();
    assert!(delta_count >= 1, "expected streamed Delta events, got {events:?}");

    assert!(
        events.iter().any(|e| matches!(
            e,
            BackendEvent::Candidates(c) if c == &vec!["du -sh *".to_owned(), "find . -maxdepth 1".to_owned()]
        )),
        "expected cleaned candidates, got {events:?}"
    );

    let stats = events
        .iter()
        .find_map(|e| match e {
            BackendEvent::Stats(s) => Some(s),
            _ => None,
        })
        .expect("expected Stats");
    assert_eq!(stats.model, "gpt-6-luna");
    assert_eq!(stats.tokens, None);
    assert_eq!(stats.cost, None);
    assert!(
        stats.seconds >= 0.15,
        "expected elapsed time >= 0.15s, got {}",
        stats.seconds
    );
}

#[tokio::test]
async fn lines_nonzero_exit_fails_with_stderr() {
    let backend = lines_backend("fail", &["{user}"]);
    let events: Vec<BackendEvent> = backend.ask(req_with("SYS", "list")).collect().await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BackendEvent::Failed(msg) if msg == "boom")),
        "expected Failed('boom'), got {events:?}"
    );
}

#[tokio::test]
async fn lines_cancel_kills_process_group() {
    let dir = TempDir::new().expect("temp dir");
    let pid_file = dir.path().join("pids.txt");
    let wrapper = dir.path().join("hang-wrapper");
    let script = format!(
        "#!/usr/bin/env bash\nexport TOMA_STUB_PID_FILE='{}'\nexec '{}' \"$@\"\n",
        pid_file.display(),
        stub_script("hang")
    );
    fs::write(&wrapper, script).expect("write wrapper");
    let mut perms = fs::metadata(&wrapper).expect("metadata").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&wrapper, perms).expect("chmod");

    let backend = Lines::new(
        vec![wrapper.to_string_lossy().into_owned()],
        vec![Model::new("gpt-6-luna")],
        vec![],
    );

    let mut stream = backend.ask(req_with("SYS", "hang"));
    let mut saw_delta = false;
    let start_deadline = time::Instant::now() + time::Duration::from_secs(3);
    while time::Instant::now() < start_deadline {
        if let Ok(Some(ev)) = tokio::time::timeout(time::Duration::from_secs(2), stream.next()).await
            && matches!(ev, BackendEvent::Delta(_))
        {
            saw_delta = true;
            break;
        }
    }
    assert!(saw_delta, "hang stub should emit initial output");

    let pids: Vec<i32> = fs::read_to_string(&pid_file)
        .expect("read pid file")
        .split_whitespace()
        .map(|s| s.parse::<i32>().expect("pid"))
        .collect();
    assert_eq!(pids.len(), 2, "expected stub + grandchild pids: {pids:?}");

    drop(stream);

    let deadline = time::Instant::now() + time::Duration::from_secs(2);
    loop {
        if pids.iter().all(|&p| signal::kill(Pid::from_raw(p), None).is_err()) {
            break;
        }
        assert!(time::Instant::now() < deadline, "process group still alive: {pids:?}");
        tokio::time::sleep(time::Duration::from_millis(30)).await;
    }
}

#[test]
fn lines_missing_command_is_unavailable() {
    let backend = Lines::new(
        vec!["/nonexistent/path/to/lines-model-cli".to_owned(), "{user}".to_owned()],
        vec![Model::new("gpt-6-luna")],
        vec![],
    );
    let err = backend.roles().expect_err("missing command must be unavailable");
    assert!(
        matches!(err, BackendError::Unavailable(_)),
        "expected Unavailable, got {err:?}"
    );
}

#[test]
fn lines_roles_default_to_default() {
    let backend = Lines::new(
        vec![stub_script("echo-args"), "{user}".to_owned()],
        vec![Model::new("gpt-6-luna"), Model::new("claude-haiku-4-5")],
        vec![],
    );
    assert_eq!(backend.roles().expect("roles"), vec![Role::new("default")]);
    assert_eq!(
        backend.role_model(&Role::new("default")).expect("role_model"),
        Some(Model::new("gpt-6-luna"))
    );
}
