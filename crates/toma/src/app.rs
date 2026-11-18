//! End-to-end interactive ask loop merging terminal input, backend streams, spinner, and timeout.

use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use crossterm::event::{self, Event, EventStream, KeyCode, KeyEventKind, KeyModifiers};
use futures_util::StreamExt;
use ratatui::layout::{Position, Rect};
use ratatui::widgets::Paragraph;
use regex::Regex;
use tokio::time::{Instant, Sleep};
use toma_core::backend::{AskRequest, BackendSettings};
use toma_core::prompt::{system_prompt, user_prompt};
use toma_core::risky::is_risky;
use toma_core::selection::{Model, Role, Selection};
use toma_core::session::{BackendEvent, Effect, Input, Phase, Session};
use unicode_width::UnicodeWidthStr;

use crate::backend::Backend;
use crate::backend::process::AskStream;
use crate::config::{self, Config};
use crate::context;
use crate::handoff::{HandOff, Outcome};
use crate::keys::KeyMap;
use crate::trace;
use crate::ui::editor::Editor;
use crate::ui::render::{Spent, View, answer_rows, format_cancelled, format_sealed, render};
use crate::ui::terminal::{TerminalGuard, install_panic_restore};

const SPINNER_INTERVAL: Duration = Duration::from_millis(80);

/// Parameters passed from `toma ask`.
#[derive(Debug)]
pub struct AskParams {
    /// Initial shell buffer text.
    pub initial_line: String,
    /// Role remembered by the shell, if any.
    pub role: String,
    /// Model remembered by the shell, if any.
    pub model: String,
    /// File path for the hand-off payload.
    pub result_path: PathBuf,
}

struct ActiveAsk {
    generation: u64,
    stream: AskStream,
}

/// How an ask ends: the outcome, the buffer handed back to zsh, and the line left in scrollback.
type Exit = (Outcome, String, String);

/// Everything the ask loop owns between events.
struct AskLoop {
    config: Config,
    keymap: KeyMap,
    risky_extra: Vec<Regex>,
    backend: Option<Backend>,
    system: String,
    editor: Editor,
    session: Session,
    active_ask: Option<ActiveAsk>,
    timeout_sleep: Option<Pin<Box<Sleep>>>,
    panic_on_key: bool,
    /// Hint for the last key, cleared by the next one.
    notice: Option<&'static str>,
    /// When the running ask was sent, for the elapsed seconds on the spinner line.
    asked_at: Instant,
    /// Streamed chunks since the last traced backend event, so the trace logs one summary line.
    untraced_chunks: usize,
    /// What every ask in this session spent, for the line left in scrollback.
    spent: Spent,
    /// Role the running ask was sent with, recorded with its stats.
    asked_role: String,
    /// The shell line before ⌃X⌃X, handed back on cancel: the request itself stays in scrollback.
    original_line: String,
}

/// Run the interactive `toma ask` session and write its hand-off payload.
///
/// # Errors
///
/// Returns an I/O error if initializing the terminal or writing the hand-off file fails.
///
/// # Panics
///
/// Panics on the first key only when `TOMA_TEST_PANIC=1`, so tests can check the terminal is restored.
pub async fn run_ask(params: AskParams) -> io::Result<()> {
    trace::init();
    install_panic_restore();
    trace!(
        "start line={:?} role={:?} model={:?} size={:?} cwd={:?}",
        params.initial_line,
        params.role,
        params.model,
        crossterm::terminal::size().ok(),
        std::env::current_dir().ok()
    );

    if std::env::var("TOMA_BACKEND").as_deref() == Ok("none") {
        return run_skeleton(&params.initial_line, &params.role, &params.model, &params.result_path);
    }

    let mut ask = AskLoop::new(&params);
    let mut guard = TerminalGuard::enter(2)?;
    let mut events = EventStream::new();
    let mut spinner = tokio::time::interval(SPINNER_INTERVAL);
    let mut spinner_tick = 0usize;

    let (outcome, buffer, scrollback_line) = loop {
        ask.draw(&mut guard, spinner_tick)?;

        let is_asking = matches!(ask.session.phase(), Phase::Asking { .. });
        let has_ask = ask.active_ask.is_some();
        let has_timeout = ask.timeout_sleep.is_some();

        tokio::select! {
            maybe_term = events.next() => {
                if let Some(done) = ask.on_terminal(maybe_term) {
                    break done;
                }
            }
            maybe_ev = next_ask_event(&mut ask.active_ask), if has_ask => ask.on_ask_event(maybe_ev),
            _ = spinner.tick(), if is_asking => spinner_tick = spinner_tick.wrapping_add(1),
            () = wait_sleep(&mut ask.timeout_sleep), if has_timeout => ask.on_timeout(),
        }
    };

    // Kill any backend process group still running before leaving.
    ask.stop_ask();
    trace!(
        "exit outcome={:?} buffer={:?} line={:?}",
        outcome, buffer, scrollback_line
    );
    guard.finish_with_line(Some(&scrollback_line))?;

    let selection = ask.session.selection();
    let handoff = HandOff {
        outcome,
        buffer,
        role: selection.role.as_str().to_owned(),
        model: selection.model.as_str().to_owned(),
    };
    let written = handoff.write_to_with_scrollback(&params.result_path, true);
    trace!(
        "handoff role={:?} model={:?} written={:?}",
        handoff.role, handoff.model, written
    );
    written
}

impl AskLoop {
    fn new(params: &AskParams) -> Self {
        let (config, config_error) = match config::load() {
            Ok(c) => (c, None),
            Err(err) => (Config::default(), Some(err.to_string())),
        };
        let risky_extra = config.compiled_risky_extra().unwrap_or_default();
        let keymap = KeyMap::from_config(&config.keys);
        let (backend, selection, backend_error) = init_backend(&config, &params.role, &params.model);
        let initial_error = config_error.or(backend_error);
        trace!(
            "config backend={:?} timeout={:?} keys={:?} error={:?}",
            config.backend, config.timeout, config.keys, initial_error
        );
        trace!("selection {:?}", selection);

        let mut session = Session::new(&params.initial_line, selection);
        if let Some(err_msg) = initial_error {
            session.on_backend(0, BackendEvent::Failed(err_msg));
        }
        Self {
            system: system_prompt(&context::collect()),
            editor: Editor::new(&params.initial_line),
            session,
            config,
            keymap,
            risky_extra,
            backend,
            active_ask: None,
            timeout_sleep: None,
            panic_on_key: std::env::var("TOMA_TEST_PANIC").as_deref() == Ok("1"),
            notice: None,
            asked_at: Instant::now(),
            untraced_chunks: 0,
            spent: Spent::default(),
            asked_role: String::new(),
            original_line: params.initial_line.clone(),
        }
    }

    fn draw(&self, guard: &mut TerminalGuard, spinner_tick: usize) -> io::Result<()> {
        draw_frame(guard, self, spinner_tick)
    }

    /// Handle one terminal event; `Some` ends the ask.
    fn on_terminal(&mut self, maybe_term: Option<io::Result<Event>>) -> Option<Exit> {
        match maybe_term {
            Some(Ok(Event::Key(key))) if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) => {
                assert!(!self.panic_on_key, "injected test panic via TOMA_TEST_PANIC");
                let mapped = self.keymap.map_key(key);
                self.notice = single_choice_notice(mapped.as_ref(), self.session.selection());
                let effect = if let Some(input) = mapped.clone() {
                    self.session.on_input(input)
                } else if self.editor.handle_key(key) {
                    self.session.on_input(Input::Edited(self.editor.text().to_owned()))
                } else {
                    Effect::None
                };
                trace!(
                    "key {:?} {:?} -> input={:?} effect={} phase={} selection={}·[{}]",
                    key.code,
                    key.modifiers,
                    mapped,
                    effect_label(&effect),
                    phase_label(self.session.phase()),
                    self.session.selection().model,
                    self.session.selection().role
                );
                self.apply(effect)
            }
            Some(Ok(Event::Paste(text))) => {
                trace!("paste {:?}", text);
                self.editor.insert_str(&text);
                let _ = self.session.on_input(Input::Edited(self.editor.text().to_owned()));
                None
            }
            Some(Ok(other)) => {
                trace!("event {:?}", other);
                None
            }
            Some(Err(_)) | None => {
                trace!("terminal input ended");
                let request = self.session.request().to_owned();
                Some(self.cancelled(&request))
            }
        }
    }

    fn stop_ask(&mut self) {
        self.active_ask = None;
        self.timeout_sleep = None;
    }

    /// Carry out a session effect; `Some` ends the ask.
    fn apply(&mut self, effect: Effect) -> Option<Exit> {
        match effect {
            Effect::None => None,
            Effect::CancelAsk => {
                self.stop_ask();
                None
            }
            Effect::Ask {
                generation,
                request,
                previous,
            } => {
                self.stop_ask();
                let Some(backend) = self.backend.as_ref() else {
                    self.session
                        .on_backend(generation, BackendEvent::Failed("backend unavailable".to_owned()));
                    return None;
                };
                let ask_req = AskRequest {
                    role: self.session.selection().role.clone(),
                    model: self.session.selection().model.clone(),
                    system: self.system.clone(),
                    user: user_prompt(&request, previous.as_deref()),
                };
                trace!(
                    "ask gen={generation} role={} model={} user={:?}",
                    ask_req.role, ask_req.model, ask_req.user
                );
                ask_req.role.as_str().clone_into(&mut self.asked_role);
                let stream = backend.ask(ask_req);
                self.asked_at = Instant::now();
                self.active_ask = Some(ActiveAsk { generation, stream });
                self.timeout_sleep = Some(Box::pin(tokio::time::sleep_until(Instant::now() + self.config.timeout)));
                None
            }
            Effect::Seal { command } => {
                self.stop_ask();
                let session = &self.session;
                let summary = format_sealed(&self.config.symbol, session.request(), &self.spent, session.selection());
                Some((Outcome::Sealed, command, summary))
            }
            Effect::Cancel { request } => Some(self.cancelled(&request)),
        }
    }

    /// End the session cancelled: scrollback keeps the request and what it spent, the shell line goes
    /// back to what it was before ⌃X⌃X.
    fn cancelled(&mut self, request: &str) -> Exit {
        self.stop_ask();
        let line = format_cancelled(&self.config.symbol, request, &self.spent, self.session.selection());
        (Outcome::Cancelled, self.original_line.clone(), line)
    }

    /// Apply one backend event, or the stream's end. The stream stays open after the answer, because
    /// backends send their stats last; only the timeout stops once nothing is pending.
    fn on_ask_event(&mut self, maybe_ev: Option<(u64, BackendEvent)>) {
        if let Some((gen_id, ev)) = maybe_ev {
            if let BackendEvent::Stats(stats) = &ev {
                self.spent.add(stats, &self.asked_role);
            }
            if matches!(ev, BackendEvent::Delta(_)) {
                self.untraced_chunks += 1;
            } else {
                self.trace_chunks(gen_id);
                trace!("backend gen={gen_id} {ev:?}");
            }
            self.session.on_backend(gen_id, ev);
            match self.session.phase() {
                Phase::Asking { .. } => {}
                Phase::Failed { .. } => self.stop_ask(),
                _ => self.timeout_sleep = None,
            }
        } else {
            let gen_id = self
                .active_ask
                .as_ref()
                .map_or(self.session.generation(), |a| a.generation);
            self.trace_chunks(gen_id);
            trace!("backend stream ended phase={}", phase_label(self.session.phase()));
            self.stop_ask();
            if matches!(self.session.phase(), Phase::Asking { .. }) {
                self.session.on_backend(
                    gen_id,
                    BackendEvent::Failed("backend ended without response".to_owned()),
                );
            }
        }
    }

    fn trace_chunks(&mut self, gen_id: u64) {
        if self.untraced_chunks > 0 {
            trace!(
                "backend gen={gen_id} streamed {} chunks, {} chars so far",
                self.untraced_chunks,
                self.session.streamed().chars().count()
            );
            self.untraced_chunks = 0;
        }
    }

    fn on_timeout(&mut self) {
        trace!("timeout after {:?}", self.config.timeout);
        self.stop_ask();
        self.session
            .on_backend(self.session.generation(), BackendEvent::Failed("timed out".to_owned()));
    }
}

async fn next_ask_event(active: &mut Option<ActiveAsk>) -> Option<(u64, BackendEvent)> {
    let ask = active.as_mut()?;
    let gen_id = ask.generation;
    let ev = ask.stream.next().await?;
    Some((gen_id, ev))
}

async fn wait_sleep(sleep: &mut Option<Pin<Box<Sleep>>>) {
    if let Some(s) = sleep.as_mut() {
        s.as_mut().await;
    }
}

fn init_backend(config: &Config, cli_role: &str, cli_model: &str) -> (Option<Backend>, Selection, Option<String>) {
    let fallback_role = if cli_role.is_empty() {
        Role::new(&config.start_role)
    } else {
        Role::new(cli_role)
    };
    let fallback_model = if cli_model.is_empty() {
        Model::new(&config.backend)
    } else {
        Model::new(cli_model)
    };
    let fallback_selection = Selection {
        roles: vec![fallback_role.clone()],
        models: vec![fallback_model.clone()],
        role: fallback_role,
        model: fallback_model,
    };

    let Some(entry) = config.backends.get(&config.backend) else {
        return (
            None,
            fallback_selection,
            Some(format!("unknown backend `{}`", config.backend)),
        );
    };
    // When the backend fails to start, still show a configured model rather than the backend name.
    let mut fallback_selection = fallback_selection;
    if cli_model.is_empty()
        && let Some(first) = entry.models.first()
    {
        fallback_selection.model = Model::new(first);
        fallback_selection.models = vec![fallback_selection.model.clone()];
    }

    let backend = match Backend::from_entry(entry, config.thinking.clone()) {
        Ok(b) => b,
        Err(err) => return (None, fallback_selection, Some(err.to_string())),
    };

    let roles = match backend.roles() {
        Ok(r) if !r.is_empty() => r,
        Ok(_) => vec![Role::new(&config.start_role)],
        Err(err) => return (Some(backend), fallback_selection, Some(err.to_string())),
    };

    let mut models = match backend.models() {
        Ok(m) => m,
        Err(err) => return (Some(backend), fallback_selection, Some(err.to_string())),
    };

    let role = if cli_role.is_empty() {
        Role::new(&config.start_role)
    } else {
        Role::new(cli_role)
    };

    let model = if !cli_model.is_empty() {
        Model::new(cli_model)
    } else if let Ok(Some(m)) = backend.role_model(&role) {
        m
    } else if let Some(first) = models.first() {
        first.clone()
    } else {
        Model::new(&config.backend)
    };

    let mut roles_list = roles;
    if !roles_list.contains(&role) {
        roles_list.insert(0, role.clone());
    }
    if !models.contains(&model) {
        models.insert(0, model.clone());
    }

    let selection = Selection {
        roles: roles_list,
        models,
        role,
        model,
    };
    (Some(backend), selection, None)
}

/// A one-word phase for the trace, with the shown alternative when answered.
fn phase_label(phase: &Phase) -> String {
    match phase {
        Phase::Editing => "Editing".to_owned(),
        Phase::Asking { .. } => "Asking".to_owned(),
        Phase::Answered {
            candidates,
            index,
            stats,
            ..
        } => format!(
            "Answered[{}/{}]{}",
            index + 1,
            candidates.len(),
            if stats.is_some() { "+stats" } else { "" }
        ),
        Phase::Failed { message, .. } => format!("Failed({message:?})"),
    }
}

/// The effect for the trace, leaving out the request text the trace already holds.
fn effect_label(effect: &Effect) -> String {
    match effect {
        Effect::Ask {
            generation, previous, ..
        } => {
            format!("Ask(gen={generation}, refine={})", previous.is_some())
        }
        Effect::Seal { command } => format!("Seal({command:?})"),
        Effect::Cancel { .. } => "Cancel".to_owned(),
        other => format!("{other:?}"),
    }
}

/// Why a role or model key changed nothing: the backend offers only one choice.
fn single_choice_notice(input: Option<&Input>, selection: &Selection) -> Option<&'static str> {
    match input {
        Some(Input::ModelKey) if selection.models.len() < 2 => {
            Some("only one model to switch to · add some to omp's enabledModels or the backend's models")
        }
        Some(Input::RoleKey) if selection.roles.len() < 2 => {
            Some("only one role to switch to · add some to the backend's roles")
        }
        _ => None,
    }
}

fn draw_frame(guard: &mut TerminalGuard, ask: &AskLoop, spinner_tick: usize) -> io::Result<()> {
    let AskLoop {
        session,
        editor,
        config,
        risky_extra,
        notice,
        ..
    } = ask;
    let display = editor.display_text();
    let risky = session
        .current_candidate()
        .is_some_and(|cmd| is_risky(cmd, risky_extra));

    let view = View {
        session,
        request_display: &display,
        cursor_col: editor.cursor_display_col(),
        symbol: &config.symbol,
        spinner_tick,
        styles: &config.style,
        risky,
        notice: *notice,
        elapsed_secs: ask.asked_at.elapsed().as_secs(),
    };
    // Grow or shrink the ask area so the whole suggestion shows, within the screen.
    let (width, _) = crossterm::terminal::size()?;
    guard.fit(answer_rows(&view, width).saturating_add(1))?;
    guard.terminal_mut().draw(|frame| render(frame, &view))?;
    Ok(())
}

/// Lightweight no-backend mode (`TOMA_BACKEND=none`) for hand-off and prompt-redraw tests.
fn run_skeleton(initial_line: &str, role: &str, model: &str, result_path: &Path) -> io::Result<()> {
    const SYMBOL: &str = "⇒ ";
    let mut guard = TerminalGuard::enter(2)?;
    let mut editor = Editor::new(initial_line);

    let outcome = loop {
        let display = editor.display_text();
        let symbol_width = SYMBOL.width();
        let cursor_col = editor.cursor_display_col();
        guard.terminal_mut().draw(|frame| {
            let area = frame.area();
            if area.height == 0 || area.width == 0 {
                return;
            }
            let line1 = Rect::new(area.x, area.y, area.width, 1);
            frame.render_widget(Paragraph::new(format!("{SYMBOL}{display}")), line1);
            let max_offset = usize::from(area.width.saturating_sub(1));
            let offset = (symbol_width + cursor_col).min(max_offset);
            let cursor_x = area.x.saturating_add(u16::try_from(offset).unwrap_or(u16::MAX));
            frame.set_cursor_position(Position::new(cursor_x, area.y));
        })?;

        match event::read()? {
            Event::Key(key) => {
                if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                    continue;
                }
                match key.code {
                    KeyCode::Enter if key.modifiers.is_empty() => break Outcome::Sealed,
                    KeyCode::Esc => break Outcome::Cancelled,
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        break Outcome::Cancelled;
                    }
                    _ => {
                        editor.handle_key(key);
                    }
                }
            }
            Event::Paste(text) => editor.insert_str(&text),
            _ => {}
        }
    };

    guard.finish_with_line(None)?;

    let buffer = match outcome {
        Outcome::Sealed => editor.text().to_owned(),
        Outcome::Cancelled => initial_line.to_owned(),
    };
    let handoff = HandOff {
        outcome,
        buffer,
        role: role.to_owned(),
        model: model.to_owned(),
    };
    handoff.write_to(result_path)
}

#[cfg(test)]
mod tests {
    use toma_core::selection::{Model, Role, Selection};
    use toma_core::session::Input;

    use super::single_choice_notice;

    fn selection(models: &[&str], roles: &[&str]) -> Selection {
        Selection {
            roles: roles.iter().map(|r| Role::new(*r)).collect(),
            models: models.iter().map(|m| Model::new(*m)).collect(),
            role: Role::new(roles[0]),
            model: Model::new(models[0]),
        }
    }

    #[test]
    fn model_key_with_one_model_explains_why_nothing_changed() {
        let one = selection(&["a/x"], &["smol", "default"]);
        let notice = single_choice_notice(Some(&Input::ModelKey), &one);
        assert!(notice.is_some_and(|n| n.contains("enabledModels")), "{notice:?}");
        assert_eq!(single_choice_notice(Some(&Input::RoleKey), &one), None);
    }

    #[test]
    fn keys_with_choices_or_other_keys_show_no_notice() {
        let many = selection(&["a/x", "b/y"], &["smol"]);
        assert_eq!(single_choice_notice(Some(&Input::ModelKey), &many), None);
        assert!(single_choice_notice(Some(&Input::RoleKey), &many).is_some());
        assert_eq!(single_choice_notice(Some(&Input::Tab), &many), None);
        assert_eq!(single_choice_notice(None, &many), None);
    }
}
