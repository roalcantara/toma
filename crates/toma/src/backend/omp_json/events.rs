//! Parser mapping `omp --mode json` JSONL lines to [`toma_core::session::BackendEvent`]s.

use serde_json::Value;
use toma_core::cleanup::clean_candidates;
use toma_core::session::{BackendEvent, Stats};

/// Stateful parser for one `omp --mode json` response stream.
#[derive(Debug, Default)]
pub struct OmpEventParser {
    reported_model: Option<String>,
    last_assistant: Option<AssistantSummary>,
}

#[derive(Debug)]
struct AssistantSummary {
    model: Option<String>,
    text: String,
    tokens: Option<u64>,
    cost: Option<f64>,
    seconds: f64,
    error_message: Option<String>,
}

impl OmpEventParser {
    /// Feed one JSONL line from `omp` stdout and return any immediate events.
    pub fn push_line(&mut self, line: &str) -> Vec<BackendEvent> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
            return Vec::new();
        };

        let mut events = Vec::new();
        match value.get("type").and_then(Value::as_str) {
            Some("message_start") => {
                if let Some(msg) = value.get("message")
                    && msg.get("role").and_then(Value::as_str) == Some("assistant")
                    && let Some(model) = extract_model(msg)
                {
                    self.emit_answering(&model, &mut events);
                }
            }
            Some("message_update") => {
                if let Some(ev) = value.get("assistantMessageEvent")
                    && matches!(
                        ev.get("type").and_then(Value::as_str),
                        Some("text_delta" | "thinking_delta" | "reasoning_delta")
                    )
                    && let Some(delta) = ev.get("delta").and_then(Value::as_str)
                    && !delta.is_empty()
                {
                    events.push(BackendEvent::Delta(delta.to_owned()));
                }
            }
            Some("message_end") => {
                if let Some(msg) = value.get("message")
                    && msg.get("role").and_then(Value::as_str) == Some("assistant")
                {
                    let summary = parse_assistant_message(msg);
                    if let Some(model) = &summary.model {
                        self.emit_answering(model, &mut events);
                    }
                    self.last_assistant = Some(summary);
                }
            }
            _ => {}
        }

        events
    }

    /// Finalize the stream at EOF and return terminal candidates/stats or failure events.
    #[must_use]
    pub fn finish(self, exit_ok: bool, last_stderr: Option<String>, fallback_model: &str) -> Vec<BackendEvent> {
        let Some(summary) = self.last_assistant else {
            let reason = last_stderr.unwrap_or_else(|| {
                if exit_ok {
                    "no response from omp".to_owned()
                } else {
                    "omp exited with an error".to_owned()
                }
            });
            return vec![BackendEvent::Failed(reason)];
        };

        if let Some(err_msg) = summary.error_message {
            return vec![BackendEvent::Failed(err_msg)];
        }

        let candidates = clean_candidates(&summary.text);
        if candidates.is_empty() {
            return vec![BackendEvent::Failed("no command returned".to_owned())];
        }

        let model = summary
            .model
            .or(self.reported_model)
            .unwrap_or_else(|| fallback_model.to_owned());
        let stats = Stats {
            model,
            tokens: summary.tokens,
            cost: summary.cost,
            seconds: summary.seconds,
        };
        vec![BackendEvent::Candidates(candidates), BackendEvent::Stats(stats)]
    }

    fn emit_answering(&mut self, model: &str, events: &mut Vec<BackendEvent>) {
        if self.reported_model.as_deref() != Some(model) {
            self.reported_model = Some(model.to_owned());
            events.push(BackendEvent::Answering {
                model: model.to_owned(),
            });
        }
    }
}

fn extract_model(msg: &Value) -> Option<String> {
    let model = msg.get("model").and_then(Value::as_str).filter(|s| !s.is_empty())?;
    let provider = msg.get("provider").and_then(Value::as_str).filter(|s| !s.is_empty());
    match provider {
        Some(p) if !model.contains('/') => Some(format!("{p}/{model}")),
        _ => Some(model.to_owned()),
    }
}

fn parse_assistant_message(msg: &Value) -> AssistantSummary {
    let model = extract_model(msg);
    let mut text = String::new();
    if let Some(items) = msg.get("content").and_then(Value::as_array) {
        for item in items {
            if item.get("type").and_then(Value::as_str) == Some("text")
                && let Some(chunk) = item.get("text").and_then(Value::as_str)
            {
                text.push_str(chunk);
            }
        }
    }

    let usage = msg.get("usage");
    let tokens = usage.and_then(|u| u.get("totalTokens")).and_then(Value::as_u64);
    let cost = usage
        .and_then(|u| u.get("cost"))
        .and_then(|c| c.get("total"))
        .and_then(Value::as_f64);
    let seconds = msg
        .get("duration")
        .and_then(Value::as_f64)
        .map_or(0.0, |ms| ms / 1000.0);
    let error_message = msg
        .get("errorMessage")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    AssistantSummary {
        model,
        text,
        tokens,
        cost,
        seconds,
        error_message,
    }
}
