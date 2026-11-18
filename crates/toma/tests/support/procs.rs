//! Process helpers shared by integration tests that check cancelled backends exit.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal;
use nix::unistd::Pid;

/// Read the whitespace-separated pids a stand-in script wrote, expecting the stub and one grandchild.
pub fn read_stub_pids(path: &Path) -> Vec<i32> {
    let text = fs::read_to_string(path).unwrap_or_else(|err| panic!("read pid file: {err}"));
    let pids: Vec<i32> = text
        .split_whitespace()
        .map(|s| s.parse::<i32>().unwrap_or_else(|err| panic!("pid {s:?}: {err}")))
        .collect();
    assert_eq!(pids.len(), 2, "expected stub + grandchild pids: {pids:?}");
    pids
}

/// Panic unless every pid has exited within `within`.
///
/// Blocks the thread, so use it only from synchronous tests: an async test must keep its runtime free to reap the child.
pub fn assert_all_exit(pids: &[i32], within: Duration) {
    let deadline = Instant::now() + within;
    while !pids.iter().all(|&p| signal::kill(Pid::from_raw(p), None).is_err()) {
        assert!(Instant::now() < deadline, "process group still alive: {pids:?}");
        thread::sleep(Duration::from_millis(30));
    }
}
