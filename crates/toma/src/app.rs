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
use crate::ui::editor::Editor;
use crate::ui::render::{View, format_cancelled, format_sealed, render};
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
    install_panic_restore();

    if std::env::var("TOMA_BACKEND").as_deref() == Ok("none") {
        return run_skeleton(&params.initial_line, &params.role, &params.model, &params.result_path);
    }

    let (config, config_error) = match config::load() {
        Ok(c) => (c, None),
        Err(err) => (Config::default(), Some(err.to_string())),
    };
    let risky_extra: Vec<Regex> = config.compiled_risky_extra().unwrap_or_default();
    let keymap = KeyMap::from_config(&config.keys);

    let (backend, selection, backend_error) = init_backend(&config, &params.role, &params.model);
    let initial_error = config_error.or(backend_error);

    let ctx = context::collect();
    let system = system_prompt(&ctx);

    let mut editor = Editor::new(&params.initial_line);
    let mut session = Session::new(&params.initial_line, selection);
    if let Some(err_msg) = initial_error {
        session.on_backend(0, BackendEvent::Failed(err_msg));
    }

    let mut guard = TerminalGuard::enter(2)?;
    let mut events = EventStream::new();
    let mut spinner = tokio::time::interval(SPINNER_INTERVAL);
    let mut spinner_tick = 0usize;
    let mut active_ask: Option<ActiveAsk> = None;
    let mut timeout_sleep: Option<Pin<Box<Sleep>>> = None;

    let panic_on_key = std::env::var("TOMA_TEST_PANIC").as_deref() == Ok("1");

    let exit_result: (Outcome, String, String) = loop {
        draw_frame(&mut guard, &session, &editor, &config, spinner_tick, &risky_extra)?;

        let is_asking = matches!(session.phase(), Phase::Asking { .. });
        let has_ask = active_ask.is_some();
        let has_timeout = timeout_sleep.is_some();

        tokio::select! {
            maybe_term = events.next() => {
                match maybe_term {
                    Some(Ok(Event::Key(key))) => {
                        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                            continue;
                        }
                        assert!(!panic_on_key, "injected test panic via TOMA_TEST_PANIC");
                        let effect = if let Some(input) = keymap.map_key(key) {
                            session.on_input(input)
                        } else if editor.handle_key(key) {
                            session.on_input(Input::Edited(editor.text().to_owned()))
                        } else {
                            Effect::None
                        };
                        if let Some(done) = handle_effect(
                            effect,
                            &mut session,
                            backend.as_ref(),
                            &system,
                            config.timeout,
                            &mut active_ask,
                            &mut timeout_sleep,
                            &config.symbol,
                        ) {
                            break done;
                        }
                    }
                    Some(Ok(Event::Paste(text))) => {
                        editor.insert_str(&text);
                        let _ = session.on_input(Input::Edited(editor.text().to_owned()));
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => {
                        let req = session.request().to_owned();
                        let line = format_cancelled(&config.symbol, &req);
                        break (Outcome::Cancelled, req, line);
                    }
                }
            }
            maybe_ev = next_ask_event(&mut active_ask), if has_ask => {
                on_ask_event(maybe_ev, &mut session, &mut active_ask, &mut timeout_sleep);
            }
            _ = spinner.tick(), if is_asking => {
                spinner_tick = spinner_tick.wrapping_add(1);
            }
            () = wait_sleep(&mut timeout_sleep), if has_timeout => {
                active_ask = None;
                timeout_sleep = None;
                session.on_backend(session.generation(), BackendEvent::Failed("timed out".to_owned()));
            }
        }
    };

    // Ensure any active backend process group is killed before exiting.
    drop(active_ask);

    let (outcome, buffer, scrollback_line) = exit_result;
    guard.finish_with_line(Some(&scrollback_line))?;

    let handoff = HandOff {
        outcome,
        buffer,
        role: session.selection().role.as_str().to_owned(),
        model: session.selection().model.as_str().to_owned(),
    };
    handoff.write_to_with_scrollback(&params.result_path, true)
}

#[expect(
    clippy::too_many_arguments,
    reason = "loop state transition helper keeps run_ask select! block concise"
)]
fn handle_effect(
    effect: Effect,
    session: &mut Session,
    backend: Option<&Backend>,
    system: &str,
    timeout: Duration,
    active_ask: &mut Option<ActiveAsk>,
    timeout_sleep: &mut Option<Pin<Box<Sleep>>>,
    symbol: &str,
) -> Option<(Outcome, String, String)> {
    match effect {
        Effect::None => None,
        Effect::CancelAsk => {
            *active_ask = None;
            *timeout_sleep = None;
            None
        }
        Effect::Ask {
            generation,
            request,
            previous,
        } => {
            *active_ask = None;
            *timeout_sleep = None;
            let Some(backend) = backend else {
                session.on_backend(generation, BackendEvent::Failed("backend unavailable".to_owned()));
                return None;
            };
            let ask_req = AskRequest {
                role: session.selection().role.clone(),
                model: session.selection().model.clone(),
                system: system.to_owned(),
                user: user_prompt(&request, previous.as_deref()),
            };
            let stream = backend.ask(ask_req);
            *active_ask = Some(ActiveAsk { generation, stream });
            *timeout_sleep = Some(Box::pin(tokio::time::sleep_until(Instant::now() + timeout)));
            None
        }
        Effect::Seal { command } => {
            *active_ask = None;
            *timeout_sleep = None;
            let summary = format_sealed(
                symbol,
                session.request(),
                session.stats(),
                session.selection().model.as_str(),
            );
            Some((Outcome::Sealed, command, summary))
        }
        Effect::Cancel { request } => {
            *active_ask = None;
            *timeout_sleep = None;
            let summary = format_cancelled(symbol, &request);
            Some((Outcome::Cancelled, request, summary))
        }
    }
}

/// Apply one backend event, or the stream's end, and drop the ask once it is no longer pending.
fn on_ask_event(
    maybe_ev: Option<(u64, BackendEvent)>,
    session: &mut Session,
    active_ask: &mut Option<ActiveAsk>,
    timeout_sleep: &mut Option<Pin<Box<Sleep>>>,
) {
    if let Some((gen_id, ev)) = maybe_ev {
        session.on_backend(gen_id, ev);
        if !matches!(session.phase(), Phase::Asking { .. }) {
            *active_ask = None;
            *timeout_sleep = None;
        }
    } else {
        let gen_id = active_ask.as_ref().map_or(session.generation(), |a| a.generation);
        *active_ask = None;
        *timeout_sleep = None;
        if matches!(session.phase(), Phase::Asking { .. }) {
            session.on_backend(
                gen_id,
                BackendEvent::Failed("backend ended without response".to_owned()),
            );
        }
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

fn draw_frame(
    guard: &mut TerminalGuard,
    session: &Session,
    editor: &Editor,
    config: &Config,
    spinner_tick: usize,
    risky_extra: &[Regex],
) -> io::Result<()> {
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
    };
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

    let handoff = HandOff {
        outcome,
        buffer: editor.text().to_owned(),
        role: role.to_owned(),
        model: model.to_owned(),
    };
    handoff.write_to(result_path)
}
