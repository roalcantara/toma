//! Terminal raw-mode and inline-viewport guard plus panic restoration.

use std::io::{self, Write};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::cursor::{MoveTo, Show};
use crossterm::terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size};
use crossterm::{execute, queue};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

static RAW_MODE_ACTIVE: AtomicBool = AtomicBool::new(false);
static PANIC_HOOK_INSTALLED: Once = Once::new();

/// RAII guard owning raw mode and a ratatui inline viewport.
#[derive(Debug)]
pub struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    /// Screen row of the viewport's first line, known from start-up so later resizes never query the cursor.
    top: u16,
    height: u16,
    width: u16,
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
            Ok(mut terminal) => {
                let area = terminal.get_frame().area();
                Ok(Self {
                    terminal,
                    top: area.y,
                    height,
                    width: area.width,
                    restored: false,
                })
            }
            Err(err) => {
                let _ = disable_raw_mode();
                RAW_MODE_ACTIVE.store(false, Ordering::SeqCst);
                Err(err)
            }
        }
    }

    /// Fit the viewport to `height` rows (capped at the screen) and the current width, keeping its top row,
    /// or scrolling the screen up when it would run past the bottom.
    ///
    /// ratatui cannot resize an inline viewport, and opening a new one asks the terminal for the cursor
    /// position, which times out while the key reader runs. So this clears the old rows itself and opens a
    /// fixed viewport at the known top row.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if querying the size or writing to the terminal fails.
    pub fn fit(&mut self, height: u16) -> io::Result<()> {
        let (width, rows) = size()?;
        let height = height.clamp(1, rows.max(1));
        if height == self.height && width == self.width {
            return Ok(());
        }
        let mut out = io::stdout();
        queue!(out, MoveTo(0, self.top), Clear(ClearType::FromCursorDown))?;
        let bottom = self.top.saturating_add(height);
        if bottom > rows {
            // In raw mode a line feed moves down without a carriage return, scrolling at the last row.
            let scroll = bottom - rows;
            queue!(out, MoveTo(0, rows.saturating_sub(1)))?;
            out.write_all(&vec![b'\n'; usize::from(scroll)])?;
            self.top -= scroll;
        }
        out.flush()?;
        let options = TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(0, self.top, width, height)),
        };
        self.terminal = Terminal::with_options(CrosstermBackend::new(io::stdout()), options)?;
        self.height = height;
        self.width = width;
        Ok(())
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
        // Clear from the known top row: asking ratatui to clear would query the cursor position.
        let mut out = io::stdout();
        queue!(out, MoveTo(0, self.top), Clear(ClearType::FromCursorDown))?;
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
            // Stay on this row: the zsh widget's `zle -I` moves below it and redraws the whole prompt.
            out.write_all(text.as_bytes())?;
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
