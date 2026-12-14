//! Tests for `.github/ready.sh`, its workflow wiring, and `.github/dependabot.yml`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent) else {
        panic!("workspace root is two levels above crates/toma");
    };
    root.to_path_buf()
}

fn run_ready(needs: Option<&str>, build_optional: Option<&str>) -> Output {
    let root = repo_root();
    let mut cmd = Command::new("bash");
    cmd.arg(root.join(".github/ready.sh"));
    cmd.env_remove("NEEDS");
    cmd.env_remove("BUILD_OPTIONAL");
    if let Some(value) = needs {
        cmd.env("NEEDS", value);
    }
    if let Some(value) = build_optional {
        cmd.env("BUILD_OPTIONAL", value);
    }
    match cmd.output() {
        Ok(output) => output,
        Err(err) => panic!("execute .github/ready.sh: {err}"),
    }
}

#[test]
fn passes_when_all_required_jobs_succeed() {
    let needs = r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"success"}}"#;
    let out = run_ready(Some(needs), Some("false"));
    assert!(
        out.status.success(),
        "expected success, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn allows_skipped_build_on_main() {
    let needs = r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"skipped"}}"#;
    let out = run_ready(Some(needs), Some("true"));
    assert!(
        out.status.success(),
        "expected success when build is optional, stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn blocks_skipped_build_on_pull_request() {
    let needs = r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"skipped"}}"#;
    let out = run_ready(Some(needs), Some("false"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("build: skipped"));
}

#[test]
fn blocks_on_failed_cancelled_or_skipped_required_jobs() {
    let cases = [
        (
            r#"{"linux":{"result":"failure"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"success"}}"#,
            "false",
            "linux: failure",
        ),
        (
            r#"{"linux":{"result":"success"},"macos":{"result":"cancelled"},"install":{"result":"success"},"build":{"result":"success"}}"#,
            "false",
            "macos: cancelled",
        ),
        (
            r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"skipped"},"build":{"result":"skipped"}}"#,
            "true",
            "install: skipped",
        ),
        (
            r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"failure"}}"#,
            "true",
            "build: failure",
        ),
        (
            r#"{"linux":{"result":"success"},"macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"success"},"extra":{"result":"failure"}}"#,
            "false",
            "extra: failure",
        ),
    ];

    for (needs, optional, expected_msg) in cases {
        let out = run_ready(Some(needs), Some(optional));
        assert!(!out.status.success(), "expected failure for {expected_msg}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(expected_msg), "expected {expected_msg:?} in {stderr:?}");
    }
}

#[test]
fn blocks_on_missing_or_unreadable_job_results() {
    let missing = r#"{"linux":{"result":"success"},"macos":{"result":"success"},"build":{"result":"success"}}"#;
    let out = run_ready(Some(missing), Some("false"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("install: missing"));

    let invalid_entry = r#"{"linux":"success","macos":{"result":"success"},"install":{"result":"success"},"build":{"result":"success"}}"#;
    let out = run_ready(Some(invalid_entry), Some("false"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("linux: invalid"));

    for bad_needs in [None, Some(""), Some("not-json"), Some("[]"), Some("null")] {
        let out = run_ready(bad_needs, Some("false"));
        assert!(!out.status.success(), "expected failure for NEEDS={bad_needs:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("NEEDS must be a JSON object"));
    }
}

#[test]
fn ready_script_matches_workflow_needs() {
    let root = repo_root();
    let script = fs::read_to_string(root.join(".github/ready.sh")).expect("read .github/ready.sh");
    let workflow = fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("read .github/workflows/ci.yml");

    let script_jobs: Vec<&str> = script
        .lines()
        .find_map(|line| line.strip_prefix("required=(")?.strip_suffix(')'))
        .expect("required=(...) line in .github/ready.sh")
        .split_whitespace()
        .collect();

    let ready_section = workflow
        .split("\n  ready:\n")
        .nth(1)
        .expect("ready job in .github/workflows/ci.yml");
    let workflow_jobs: Vec<&str> = ready_section
        .lines()
        .find_map(|line| line.trim().strip_prefix("needs: [")?.strip_suffix(']'))
        .expect("ready.needs line in .github/workflows/ci.yml")
        .split(',')
        .map(str::trim)
        .collect();

    assert_eq!(script_jobs, workflow_jobs);
}

#[test]
fn dependabot_config_covers_ecosystems_with_cooldown() {
    let config = fs::read_to_string(repo_root().join(".github/dependabot.yml")).expect("read .github/dependabot.yml");
    for needle in [
        "version: 2",
        "package-ecosystem: cargo",
        "package-ecosystem: github-actions",
        "package-ecosystem: npm",
        "directory: /.github/release",
        "cooldown:",
    ] {
        assert!(config.contains(needle), "expected {needle:?} in .github/dependabot.yml");
    }
}
