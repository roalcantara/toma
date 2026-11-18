//! Integration tests for `omp-json` ask streaming, flags, stdin closure, and process-group cancel.

#[path = "support/omp_stub.rs"]
mod omp_stub;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use nix::sys::signal::kill;
use nix::unistd::Pid;
use tempfile::TempDir;
use toma_core::backend::{AskRequest, BackendSettings};
use toma_core::selection::{Model, Role};
use toma_core::session::BackendEvent;

use toma::backend::omp_json::OmpJson;
use toma::config::Config;

fn sample_req(role: &str) -> AskRequest {
    AskRequest {
        role: Role::new(role),
        model: Model::new("github-copilot/mai-code-1.1-flash"),
        system: "Return up to 5 single-line commands.".to_owned(),
        user: "list files sorted by size".to_owned(),
    }
}

fn build_ask_stub(dir: &TempDir, extra_env: &[(&str, String)]) -> OmpJson {
    omp_stub::build_stub_omp(
        dir,
        r#"["smol","default","slow"]"#,
        "[]",
        r#"{"default":"github-copilot/mai-code-1.1-flash:high"}"#,
        "{}",
        vec![],
        extra_env,
    )
}

async fn run_fixture(fixture_name: &str, role: &str, extra_env: &[(&str, String)]) -> Vec<BackendEvent> {
    let dir = match TempDir::new() {
        Ok(d) => d,
        Err(err) => panic!("temp dir: {err}"),
    };
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/omp")
        .join(fixture_name);
    let mut env = vec![("TOMA_STUB_FIXTURE", fixture.to_string_lossy().into_owned())];
    env.extend_from_slice(extra_env);
    let omp = build_ask_stub(&dir, &env);
    omp.ask(sample_req(role)).collect().await
}

fn joined_deltas(events: &[BackendEvent]) -> String {
    events
        .iter()
        .filter_map(|e| match e {
            BackendEvent::Delta(d) => Some(d.as_str()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn success_streams_deltas_then_candidates_and_stats() {
    let events = run_fixture("success.jsonl", "smol", &[]).await;
    assert_eq!(joined_deltas(&events), "ls -lhS .");

    assert!(
        events
            .iter()
            .any(|e| matches!(e, BackendEvent::Candidates(c) if c == &vec!["ls -lhS .".to_owned()])),
        "expected Candidates(['ls -lhS .']), got {events:?}"
    );
    let stats = events
        .iter()
        .find_map(|e| match e {
            BackendEvent::Stats(s) => Some(s),
            _ => None,
        })
        .expect("expected Stats event");
    assert_eq!(stats.model, "github-copilot/mai-code-1.1-flash");
    assert_eq!(stats.tokens, Some(218));
    assert!((stats.cost.expect("cost") - 0.000_066_6).abs() < 1e-9);
    assert!((stats.seconds - 1.535_887_167).abs() < 0.01);
}

#[tokio::test]
async fn reasoning_deltas_are_streamed() {
    let events = run_fixture("reasoning.jsonl", "slow", &[]).await;
    let deltas = joined_deltas(&events);
    assert!(
        deltas.contains("Need files sorted by size"),
        "expected thinking_delta in streamed deltas, got {deltas:?}"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            BackendEvent::Candidates(c) if c == &vec!["find . -type f -exec wc -c {} + 2>/dev/null | sort -nr | head -n 5".to_owned()]
        )),
        "expected candidate from reasoning fixture, got {events:?}"
    );
}

#[tokio::test]
async fn fallback_reports_the_answering_model() {
    let events = run_fixture("fallback.jsonl", "smol", &[]).await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BackendEvent::Answering { model } if model == "deepseek/deepseek-v4-flash")),
        "expected fallback Answering model, got {events:?}"
    );
    let stats = events
        .iter()
        .find_map(|e| match e {
            BackendEvent::Stats(s) => Some(s),
            _ => None,
        })
        .expect("stats");
    assert_eq!(stats.model, "deepseek/deepseek-v4-flash");
}

#[tokio::test]
async fn error_message_becomes_failed() {
    let events = run_fixture("error.jsonl", "smol", &[]).await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, BackendEvent::Failed(msg) if msg.contains("429 usage limit"))),
        "expected Failed with 429 message, got {events:?}"
    );
}

#[tokio::test]
async fn empty_answer_becomes_failed() {
    let events = run_fixture("empty.jsonl", "smol", &[]).await;
    assert!(
        events.iter().any(|e| matches!(e, BackendEvent::Failed(_))),
        "expected Failed on empty answer, got {events:?}"
    );
}

#[tokio::test]
async fn command_line_closes_stdin_and_sets_flags() {
    let dir = TempDir::new().expect("temp dir");
    let argv_file = dir.path().join("argv.txt");
    let stdin_file = dir.path().join("stdin.txt");
    let _events = run_fixture(
        "success.jsonl",
        "smol",
        &[
            ("TOMA_STUB_ARGV_FILE", argv_file.to_string_lossy().into_owned()),
            ("TOMA_STUB_STDIN_FILE", stdin_file.to_string_lossy().into_owned()),
        ],
    )
    .await;

    let stdin_state = fs::read_to_string(&stdin_file).expect("read stdin file");
    assert_eq!(stdin_state.trim(), "devnull", "stdin must be /dev/null");

    let argv: Vec<String> = fs::read_to_string(&argv_file)
        .expect("read argv file")
        .lines()
        .map(str::to_owned)
        .collect();
    for expected in [
        "-p",
        "--mode",
        "json",
        "--config",
        "--model",
        "@smol",
        "--no-session",
        "--no-title",
        "--offline",
        "--no-tools",
        "--no-skills",
        "--no-rules",
        "--no-context-files",
        "--no-extensions",
        "--no-lsp",
        "--allow-home",
        "--system-prompt",
    ] {
        assert!(
            argv.iter().any(|a| a == expected),
            "missing flag {expected:?} in {argv:?}"
        );
    }
}

#[tokio::test]
async fn cancel_kills_process_group() {
    let dir = TempDir::new().expect("temp dir");
    let pid_file = dir.path().join("pids.txt");
    let omp = build_ask_stub(
        &dir,
        &[
            ("TOMA_STUB_FIXTURE", "hang".to_owned()),
            ("TOMA_STUB_PID_FILE", pid_file.to_string_lossy().into_owned()),
        ],
    );

    let mut stream = omp.ask(sample_req("smol"));
    let first = tokio::time::timeout(Duration::from_secs(3), stream.next())
        .await
        .expect("stub should start");
    assert!(first.is_some(), "expected initial event from hang stub");

    let pid_text = fs::read_to_string(&pid_file).expect("read pid file");
    let pids: Vec<i32> = pid_text
        .split_whitespace()
        .map(|s| s.parse::<i32>().expect("pid"))
        .collect();
    assert_eq!(pids.len(), 2, "expected stub + grandchild pid: {pid_text:?}");

    drop(stream);

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let any_alive = pids.iter().any(|&p| kill(Pid::from_raw(p), None).is_ok());
        if !any_alive {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "process group still alive after cancel: {pids:?}"
        );
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

#[tokio::test]
#[ignore = "live test against real omp; run with TOMA_LIVE=1"]
async fn live_omp_ask() {
    if std::env::var("TOMA_LIVE").as_deref() != Ok("1") {
        return;
    }
    let omp = OmpJson::new(PathBuf::from("omp"), vec![], Config::default().thinking);
    let model = omp
        .role_model(&Role::new("smol"))
        .expect("read role_model")
        .unwrap_or_else(|| Model::new("github-copilot/mai-code-1.1-flash"));
    let req = AskRequest {
        role: Role::new("smol"),
        model,
        system: "Return up to 3 single-line zsh commands, one per line, no prose.".to_owned(),
        user: "list files in the current directory".to_owned(),
    };
    let events: Vec<BackendEvent> = omp.ask(req).collect().await;
    let has_candidates = events
        .iter()
        .any(|e| matches!(e, BackendEvent::Candidates(c) if !c.is_empty()));
    assert!(
        has_candidates,
        "expected at least one candidate from real omp, got {events:?}"
    );
}
