//! Spawning `omp -p --mode json` with a temporary role overlay and streaming its events.

use std::io::Write;
use std::time::Instant;

use tempfile::Builder;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::mpsc;
use toma_core::backend::AskRequest;

use crate::backend::omp_json::OmpJson;
use crate::backend::omp_json::events::OmpEventParser;
use crate::backend::omp_json::overlay::{overlay_yaml, thinking_level};
use crate::backend::process::{AskStream, read_last_stderr_line, spawn_in_process_group};

impl OmpJson {
    /// Run one ask against `omp --mode json` and stream [`toma_core::session::BackendEvent`]s.
    #[must_use]
    pub fn ask(&self, req: AskRequest) -> AskStream {
        let role_raw = self.role_raw_value(&req.role).ok().flatten();
        let toma_default = self.thinking.get(req.role.as_str()).map(String::as_str);
        let level = thinking_level(req.model.as_str(), role_raw.as_deref(), toma_default);
        let yaml = overlay_yaml(&req.role, &req.model, level.as_deref());

        let mut overlay_file = match Builder::new().prefix("toma-overlay-").suffix(".yml").tempfile() {
            Ok(f) => f,
            Err(err) => return AskStream::immediate_error(format!("failed to create overlay: {err}")),
        };
        if let Err(err) = overlay_file
            .write_all(yaml.as_bytes())
            .and_then(|()| overlay_file.flush())
        {
            return AskStream::immediate_error(format!("failed to write overlay: {err}"));
        }

        let overlay_path = overlay_file.path().to_string_lossy().into_owned();
        let fallback_model = req.model.as_str().to_owned();
        let args = build_omp_args(&overlay_path, req);

        let spawned = match spawn_in_process_group(&self.program, &args) {
            Ok(s) => s,
            Err(err) => {
                return AskStream::immediate_error(format!("failed to start `{}`: {err}", self.program.display()));
            }
        };

        let (tx, rx) = mpsc::unbounded_channel();
        let group = spawned.group;
        let group_for_task = std::sync::Arc::clone(&group);

        let task = tokio::spawn(async move {
            // Keep overlay file alive for the lifetime of the child process.
            let _overlay_guard = overlay_file;
            let mut child = spawned.child;
            let mut lines = BufReader::new(spawned.stdout).lines();
            let stderr_task = tokio::spawn(read_last_stderr_line(spawned.stderr));
            let started = Instant::now();

            let mut parser = OmpEventParser::default();
            while let Ok(Some(line)) = lines.next_line().await {
                for ev in parser.push_line(&line) {
                    if tx.send(ev).is_err() {
                        return;
                    }
                }
            }

            let exit_ok = child.wait().await.is_ok_and(|s| s.success());
            group_for_task.mark_exited();
            let last_stderr = stderr_task.await.ok().flatten();

            let elapsed = started.elapsed().as_secs_f64();
            for mut ev in parser.finish(exit_ok, last_stderr, &fallback_model) {
                if let toma_core::session::BackendEvent::Stats(ref mut stats) = ev
                    && stats.seconds <= 0.0
                {
                    stats.seconds = elapsed;
                }
                if tx.send(ev).is_err() {
                    return;
                }
            }
        });

        AskStream::from_task(rx, task, group)
    }
}

fn build_omp_args(overlay_path: &str, req: AskRequest) -> Vec<String> {
    vec![
        "-p".to_owned(),
        "--mode".to_owned(),
        "json".to_owned(),
        "--config".to_owned(),
        overlay_path.to_owned(),
        "--model".to_owned(),
        format!("@{}", req.role),
        "--no-session".to_owned(),
        "--no-title".to_owned(),
        "--offline".to_owned(),
        "--no-tools".to_owned(),
        "--no-skills".to_owned(),
        "--no-rules".to_owned(),
        "--no-context-files".to_owned(),
        "--no-extensions".to_owned(),
        "--no-lsp".to_owned(),
        "--allow-home".to_owned(),
        "--system-prompt".to_owned(),
        req.system,
        req.user,
    ]
}
