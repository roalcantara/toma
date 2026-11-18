//! Terminal raw-mode and inline-viewport guard plus panic restoration.

use std::io::{self, Write};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::cursor::Show;
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ratatui::backend::CrosstermBackend;
use ratatui::{Terminal, TerminalOptions, Viewport};

static RAW_MODE_ACTIVE: AtomicBool = AtomicBool::new(false);
static PANIC_HOOK_INSTALLED: Once = Once::new();

/// RAII guard owning raw mode and a ratatui inline viewport.
#[derive(Debug)]
pub struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    restored: bool,
}

impl TerminalGuard {
    /// Enter raw mode and initialize a ratatui `Viewport::Inline` of `height` rows.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if enabling raw mode or querying the terminal fails.
    pub fn enter(height: u16) -> io::Result<Self> {
        enable_raw_mode()?;
        RAW_MODE_ACTIVE.store(true, Ordering::SeqCst);

        let backend = CrosstermBackend::new(io::stdout());
        let options = TerminalOptions {
            viewport: Viewport::Inline(height),
        };
        match Terminal::with_options(backend, options) {
            Ok(terminal) => Ok(Self {
                terminal,
                restored: false,
            }),
            Err(err) => {
                let _ = disable_raw_mode();
                RAW_MODE_ACTIVE.store(false, Ordering::SeqCst);
                Err(err)
            }
        }
    }

    /// Borrow the underlying ratatui terminal for drawing.
    pub fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<io::Stdout>> {
        &mut self.terminal
    }

    /// Clear the inline viewport and position the cursor at the viewport's top-left corner.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if clearing or flushing fails.
    pub fn clear_viewport(&mut self) -> io::Result<()> {
        self.terminal.clear()?;
        let mut out = io::stdout();
        out.write_all(b"\r\x1b[0J")?;
        out.flush()
    }

    /// Clear the inline viewport, restore cooked mode, and optionally print one scrollback line.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if clearing, restoring, or writing fails.
    pub fn finish_with_line(&mut self, line: Option<&str>) -> io::Result<()> {
        self.clear_viewport()?;
        self.restore()?;
        if let Some(text) = line {
            let mut out = io::stdout();
            // End on a fresh row: the zsh widget's `zle -I` redraws the prompt at the cursor row.
            out.write_all(text.as_bytes())?;
            out.write_all(b"\r\n")?;
            out.flush()?;
        }
        Ok(())
    }

    /// Restore cursor visibility and cooked terminal mode. Idempotent.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if restoring terminal state fails.
    pub fn restore(&mut self) -> io::Result<()> {
        if self.restored {
            return Ok(());
        }
        self.restored = true;
        RAW_MODE_ACTIVE.store(false, Ordering::SeqCst);
        let show_res = execute!(io::stdout(), Show);
        let raw_res = disable_raw_mode();
        show_res.and(raw_res)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

/// Install a process-wide panic hook that restores the terminal out of raw mode.
///
/// Safe to call multiple times; installs once and chains the previous hook.
pub fn install_panic_restore() {
    PANIC_HOOK_INSTALLED.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if RAW_MODE_ACTIVE.swap(false, Ordering::SeqCst) {
                let _ = io::stdout().write_all(b"\r\x1b[0J");
                let _ = io::stdout().flush();
                let _ = execute!(io::stdout(), Show);
                let _ = disable_raw_mode();
            }
            prev(info);
        }));
    });
}
