//! Generic `lines` backend for any command-line model tool.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use tokio::io::AsyncReadExt;
use tokio::sync::mpsc;
use toma_core::backend::{AskRequest, BackendError, BackendSettings};
use toma_core::cleanup::clean_candidates;
use toma_core::selection::{Model, Role};
use toma_core::session::{BackendEvent, Stats};

use crate::backend::process::{AskStream, read_last_stderr_line, spawn_in_process_group};

/// Backend running a configured argv vector with whole-argument placeholder substitution.
#[derive(Debug, Clone)]
pub struct Lines {
    /// Executable and argument template (`{model}`, `{role}`, `{system}`, `{user}`).
    pub command: Vec<String>,
    /// Configured models exposed to `⌃P`.
    pub models: Vec<Model>,
    /// Configured roles exposed to `⌃T` (defaults to `["default"]` when empty).
    pub roles: Vec<Role>,
}

impl Lines {
    /// Create a new `lines` backend handle.
    #[must_use]
    pub const fn new(command: Vec<String>, models: Vec<Model>, roles: Vec<Role>) -> Self {
        Self { command, models, roles }
    }

    /// Run one ask and stream stdout chunks, cleaned candidates, and elapsed-time stats.
    #[must_use]
    pub fn ask(&self, req: AskRequest) -> AskStream {
        let Some((program, template_args)) = self.command.split_first() else {
            return AskStream::immediate_error("lines backend command is empty");
        };

        let model_name = req.model.as_str().to_owned();
        let argv = expand_args(template_args, req);
        let spawned = match spawn_in_process_group(Path::new(program), &argv) {
            Ok(s) => s,
            Err(err) => {
                return AskStream::immediate_error(format!("failed to start `{program}`: {err}"));
            }
        };

        let (tx, rx) = mpsc::unbounded_channel();
        let group = spawned.group;
        let group_for_task = Arc::clone(&group);

        let task = tokio::spawn(async move {
            if tx
                .send(BackendEvent::Answering {
                    model: model_name.clone(),
                })
                .is_err()
            {
                return;
            }

            let mut child = spawned.child;
            let mut stdout = spawned.stdout;
            let stderr_task = tokio::spawn(read_last_stderr_line(spawned.stderr));
            let started = Instant::now();

            let mut collected = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                match stdout.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let slice = &buf[..n];
                        collected.extend_from_slice(slice);
                        let chunk = String::from_utf8_lossy(slice).into_owned();
                        if !chunk.is_empty() && tx.send(BackendEvent::Delta(chunk)).is_err() {
                            return;
                        }
                    }
                }
            }

            let status = child.wait().await;
            group_for_task.mark_exited();
            let last_stderr = stderr_task.await.ok().flatten();
            let seconds = started.elapsed().as_secs_f64();

            match status {
                Ok(st) if st.success() => {
                    let full_text = String::from_utf8_lossy(&collected);
                    let candidates = clean_candidates(&full_text);
                    if candidates.is_empty() {
                        let _ = tx.send(BackendEvent::Failed("no command returned".to_owned()));
                    } else {
                        if tx.send(BackendEvent::Candidates(candidates)).is_err() {
                            return;
                        }
                        let _ = tx.send(BackendEvent::Stats(Stats {
                            model: model_name,
                            tokens: None,
                            cost: None,
                            seconds,
                        }));
                    }
                }
                Ok(st) => {
                    let msg = last_stderr.unwrap_or_else(|| format!("exited with {st}"));
                    let _ = tx.send(BackendEvent::Failed(msg));
                }
                Err(err) => {
                    let _ = tx.send(BackendEvent::Failed(format!("wait failed: {err}")));
                }
            }
        });

        AskStream::from_task(rx, task, group)
    }

    fn ensure_available(&self) -> Result<(), BackendError> {
        let Some(program) = self.command.first().filter(|s| !s.is_empty()) else {
            return Err(BackendError::Unavailable("lines backend command is empty".to_owned()));
        };
        if resolve_executable(program).is_some() {
            Ok(())
        } else {
            Err(BackendError::Unavailable(format!("`{program}` not found")))
        }
    }
}

impl BackendSettings for Lines {
    fn roles(&self) -> Result<Vec<Role>, BackendError> {
        self.ensure_available()?;
        if self.roles.is_empty() {
            Ok(vec![Role::new("default")])
        } else {
            Ok(self.roles.clone())
        }
    }

    fn models(&self) -> Result<Vec<Model>, BackendError> {
        self.ensure_available()?;
        Ok(self.models.clone())
    }

    fn role_model(&self, _role: &Role) -> Result<Option<Model>, BackendError> {
        self.ensure_available()?;
        Ok(self.models.first().cloned())
    }
}

fn expand_args(template: &[String], req: AskRequest) -> Vec<String> {
    let has_system = template.iter().any(|arg| arg == "{system}");
    let user_value = if has_system || req.system.is_empty() {
        req.user
    } else {
        format!("{}\n\n{}", req.system, req.user)
    };

    template
        .iter()
        .map(|arg| match arg.as_str() {
            "{model}" => req.model.as_str().to_owned(),
            "{role}" => req.role.as_str().to_owned(),
            "{system}" => req.system.clone(),
            "{user}" => user_value.clone(),
            _ => arg.clone(),
        })
        .collect()
}

fn resolve_executable(program: &str) -> Option<PathBuf> {
    let path = Path::new(program);
    if path.components().count() > 1 {
        return is_executable_file(path).then(|| path.to_path_buf());
    }
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(program);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}
