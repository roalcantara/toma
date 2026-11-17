//! CLI entry point for `toma`.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Position, Rect};
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use toma::cli::{Cli, Command, ShellKind};
use toma::handoff::{HandOff, Outcome};
use toma::shell;
use toma::ui::editor::Editor;
use toma::ui::terminal::{TerminalGuard, install_panic_restore};

const SYMBOL: &str = "⇒ ";

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(io::stderr(), "toma: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> io::Result<()> {
    match cli.command {
        None => Ok(()),
        Some(Command::Init { shell: ShellKind::Zsh }) => {
            let mut out = io::stdout().lock();
            out.write_all(shell::zsh_hook().as_bytes())?;
            out.flush()
        }
        Some(Command::Ask {
            shell: ShellKind::Zsh,
            line,
            role,
            model,
            result,
        }) => run_ask(&line, &role, &model, &result),
    }
}

fn run_ask(initial_line: &str, role: &str, model: &str, result_path: &Path) -> io::Result<()> {
    install_panic_restore();
    let mut guard = TerminalGuard::enter(2)?;
    let mut editor = Editor::new(initial_line);

    let outcome = loop {
        draw_skeleton(&mut guard, &editor)?;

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

    guard.clear_viewport()?;
    guard.restore()?;

    let handoff = HandOff {
        outcome,
        buffer: editor.text().to_owned(),
        role: role.to_owned(),
        model: model.to_owned(),
    };
    handoff.write_to(result_path)
}

fn draw_skeleton(guard: &mut TerminalGuard, editor: &Editor) -> io::Result<()> {
    let display = editor.display_text();
    let symbol_width = SYMBOL.width();
    let cursor_col = editor.cursor_display_col();

    guard.terminal_mut().draw(|frame| {
        let area = frame.area();
        if area.height == 0 || area.width == 0 {
            return;
        }
        let line1 = Rect::new(area.x, area.y, area.width, 1);
        let text = format!("{SYMBOL}{display}");
        frame.render_widget(Paragraph::new(text), line1);

        let max_offset = usize::from(area.width.saturating_sub(1));
        let offset = (symbol_width + cursor_col).min(max_offset);
        let cursor_x = area.x.saturating_add(u16::try_from(offset).unwrap_or(u16::MAX));
        frame.set_cursor_position(Position::new(cursor_x, area.y));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use toma::cli::Cli;

    #[test]
    fn cli_command_is_valid() {
        Cli::command().debug_assert();
    }
}
