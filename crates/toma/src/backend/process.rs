//! Shared subprocess management with closed stdin, own process group, and kill-on-drop.

use std::io;
use std::path::Path;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::task::{Context, Poll};

use futures_core::Stream;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::JoinHandle;
use toma_core::session::BackendEvent;

/// Handle that kills a subprocess's entire process group on cancel.
#[derive(Debug)]
pub struct ProcessGroupHandle {
    pgid: AtomicI32,
}

impl ProcessGroupHandle {
    /// Create a handle for a process group leader with `pid`.
    #[must_use]
    pub const fn new(pid: i32) -> Self {
        Self {
            pgid: AtomicI32::new(pid),
        }
    }

    /// Mark the child as exited so dropping the stream no longer signals its pgid.
    pub fn mark_exited(&self) {
        self.pgid.store(0, Ordering::SeqCst);
    }

    /// Synchronously send `SIGKILL` to the entire process group if still active.
    pub fn kill_group(&self) {
        let pgid = self.pgid.swap(0, Ordering::SeqCst);
        if pgid > 0 {
            #[cfg(unix)]
            {
                use nix::sys::signal::{Signal, killpg};
                use nix::unistd::Pid;
                let _ = killpg(Pid::from_raw(pgid), Signal::SIGKILL);
            }
        }
    }
}

/// Newly spawned subprocess with piped stdout/stderr, closed stdin, and its own process group.
#[derive(Debug)]
pub struct SpawnedChild {
    /// Tokio child process handle.
    pub child: Child,
    /// Piped stdout.
    pub stdout: ChildStdout,
    /// Piped stderr.
    pub stderr: ChildStderr,
    /// Shared handle for killing the whole process group on cancel.
    pub group: Arc<ProcessGroupHandle>,
}

/// Spawn `program` with `args` (never through a shell), closed stdin, and its own process group.
///
/// # Errors
///
/// Returns an I/O error if spawning fails or pipes cannot be captured.
pub fn spawn_in_process_group(program: &Path, args: &[String]) -> io::Result<SpawnedChild> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    #[cfg(unix)]
    {
        cmd.process_group(0);
    }

    let mut child = cmd.spawn()?;
    let pid = child.id().and_then(|id| i32::try_from(id).ok()).unwrap_or(0);
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("child stdout not piped"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("child stderr not piped"))?;

    Ok(SpawnedChild {
        child,
        stdout,
        stderr,
        group: Arc::new(ProcessGroupHandle::new(pid)),
    })
}

/// Drain `stderr` and return its last non-empty trimmed line, if any.
pub async fn read_last_stderr_line(stderr: ChildStderr) -> Option<String> {
    let mut lines = BufReader::new(stderr).lines();
    let mut last = None;
    while let Ok(Some(line)) = lines.next_line().await {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            last = Some(trimmed.to_owned());
        }
    }
    last
}

/// Cancellable stream of [`BackendEvent`]s backed by a subprocess in its own process group.
///
/// Dropping the stream sends `SIGKILL` to the subprocess's entire process group immediately.
#[derive(Debug)]
pub struct AskStream {
    rx: UnboundedReceiver<BackendEvent>,
    task: Option<JoinHandle<()>>,
    group: Option<Arc<ProcessGroupHandle>>,
}

impl AskStream {
    /// Construct an [`AskStream`] driven by a background reader task and process-group handle.
    #[must_use]
    pub const fn from_task(
        rx: UnboundedReceiver<BackendEvent>,
        task: JoinHandle<()>,
        group: Arc<ProcessGroupHandle>,
    ) -> Self {
        Self {
            rx,
            task: Some(task),
            group: Some(group),
        }
    }

    /// Create a stream that immediately yields a single failure event.
    #[must_use]
    pub fn immediate_error(message: impl Into<String>) -> Self {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = tx.send(BackendEvent::Failed(message.into()));
        Self {
            rx,
            task: None,
            group: None,
        }
    }
}

impl Stream for AskStream {
    type Item = BackendEvent;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

impl Drop for AskStream {
    fn drop(&mut self) {
        if let Some(group) = &self.group {
            group.kill_group();
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}
