//! Single-line UTF-8 request editor.
//!
//! `tui-textarea` 0.7 has no release compatible with `ratatui` 0.30 / `crossterm` 0.29, so `toma`
//! owns this focused single-line editor for request input.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use unicode_width::UnicodeWidthChar;

/// Minimal single-line UTF-8 text editor with word navigation and kill shortcuts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Editor {
    text: String,
    cursor: usize,
}

impl Editor {
    /// Create an editor initialized with `initial` and the cursor at the end.
    #[must_use]
    pub fn new(initial: impl Into<String>) -> Self {
        let text = initial.into();
        let cursor = text.len();
        Self { text, cursor }
    }

    /// Return the exact underlying text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Return a single-line display projection (replacing control newlines with spaces)
    /// without altering the underlying text.
    #[must_use]
    pub fn display_text(&self) -> String {
        self.text
            .chars()
            .map(|c| match c {
                '\n' | '\r' | '\t' => ' ',
                other => other,
            })
            .collect()
    }

    /// Return the display column width from the start of the text to the cursor.
    #[must_use]
    pub fn cursor_display_col(&self) -> usize {
        self.text[..self.cursor]
            .chars()
            .map(|c| match c {
                '\n' | '\r' | '\t' => 1,
                other => other.width().unwrap_or(0),
            })
            .sum()
    }

    /// Insert a character at the cursor position.
    pub fn insert_char(&mut self, c: char) {
        self.text.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    /// Insert a pasted string at the cursor position.
    pub fn insert_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    /// Delete the character immediately before the cursor.
    pub fn backspace(&mut self) {
        if let Some(prev) = self.prev_char_boundary() {
            self.text.drain(prev..self.cursor);
            self.cursor = prev;
        }
    }

    /// Delete the character at the cursor.
    pub fn delete(&mut self) {
        if let Some(next) = self.next_char_boundary() {
            self.text.drain(self.cursor..next);
        }
    }

    /// Move the cursor one character left.
    pub fn move_left(&mut self) {
        if let Some(prev) = self.prev_char_boundary() {
            self.cursor = prev;
        }
    }

    /// Move the cursor one character right.
    pub fn move_right(&mut self) {
        if let Some(next) = self.next_char_boundary() {
            self.cursor = next;
        }
    }

    /// Move the cursor to the start of the line.
    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    /// Move the cursor to the end of the line.
    pub fn move_end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Move the cursor left to the start of the previous word.
    pub fn move_word_left(&mut self) {
        let before = &self.text[..self.cursor];
        let trimmed_end = before.trim_end_matches(|c: char| !is_word_char(c)).len();
        let word_start = before[..trimmed_end].trim_end_matches(is_word_char).len();
        self.cursor = word_start;
    }

    /// Move the cursor right to the end of the next word.
    pub fn move_word_right(&mut self) {
        let after = &self.text[self.cursor..];
        let non_word_len = after.len() - after.trim_start_matches(|c: char| !is_word_char(c)).len();
        let rest = &after[non_word_len..];
        let word_len = rest.len() - rest.trim_start_matches(is_word_char).len();
        self.cursor += non_word_len + word_len;
    }

    /// Delete from the previous word start to the cursor.
    pub fn delete_word_back(&mut self) {
        let end = self.cursor;
        self.move_word_left();
        self.text.drain(self.cursor..end);
    }

    /// Delete from the start of the line to the cursor.
    pub fn kill_to_start(&mut self) {
        self.text.drain(..self.cursor);
        self.cursor = 0;
    }

    /// Delete from the cursor to the end of the line.
    pub fn kill_to_end(&mut self) {
        self.text.truncate(self.cursor);
    }

    /// Apply an editing key event. Returns `true` if the key was handled by the editor.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);

        match key.code {
            KeyCode::Left if alt || ctrl => self.move_word_left(),
            KeyCode::Right if alt || ctrl => self.move_word_right(),
            KeyCode::Left => self.move_left(),
            KeyCode::Right => self.move_right(),
            KeyCode::Home => self.move_home(),
            KeyCode::End => self.move_end(),
            KeyCode::Backspace if alt => self.delete_word_back(),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Char('a') if ctrl => self.move_home(),
            KeyCode::Char('e') if ctrl => self.move_end(),
            KeyCode::Char('b') if alt => self.move_word_left(),
            KeyCode::Char('f') if alt => self.move_word_right(),
            KeyCode::Char('w') if ctrl => self.delete_word_back(),
            KeyCode::Char('u') if ctrl => self.kill_to_start(),
            KeyCode::Char('k') if ctrl => self.kill_to_end(),
            KeyCode::Char(c) if !ctrl && !alt => self.insert_char(c),
            _ => return false,
        }
        true
    }

    fn prev_char_boundary(&self) -> Option<usize> {
        self.text[..self.cursor].char_indices().next_back().map(|(idx, _)| idx)
    }

    fn next_char_boundary(&self) -> Option<usize> {
        self.text[self.cursor..]
            .chars()
            .next()
            .map(|c| self.cursor + c.len_utf8())
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::Editor;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn insert_delete_and_cursor_movement() {
        let mut ed = Editor::new("ls");
        ed.insert_char(' ');
        ed.insert_char('-');
        ed.insert_char('l');
        ed.insert_char('a');
        assert_eq!(ed.text(), "ls -la");
        assert_eq!(ed.cursor_display_col(), 6);

        ed.move_left();
        ed.backspace();
        assert_eq!(ed.text(), "ls -a");
        ed.delete();
        assert_eq!(ed.text(), "ls -");

        ed.move_home();
        assert_eq!(ed.cursor_display_col(), 0);
        ed.insert_char('x');
        assert_eq!(ed.text(), "xls -");

        ed.move_end();
        assert_eq!(ed.cursor_display_col(), 5);
    }

    #[test]
    fn word_navigation_with_alt_arrows_and_meta_bf() {
        let mut ed = Editor::new("find config -type f");
        assert!(ed.handle_key(key(KeyCode::Left, KeyModifiers::ALT)));
        assert_eq!(ed.cursor_display_col(), 18);
        assert!(ed.handle_key(key(KeyCode::Char('b'), KeyModifiers::ALT)));
        assert_eq!(ed.cursor_display_col(), 13);
        assert!(ed.handle_key(key(KeyCode::Right, KeyModifiers::ALT)));
        assert_eq!(ed.cursor_display_col(), 17);
        assert!(ed.handle_key(key(KeyCode::Char('f'), KeyModifiers::ALT)));
        assert_eq!(ed.cursor_display_col(), 19);
    }

    #[test]
    fn preserves_utf8_and_embedded_newlines() {
        let mut ed = Editor::new("olá\nmundo");
        assert_eq!(ed.text(), "olá\nmundo");
        assert_eq!(ed.display_text(), "olá mundo");
        ed.move_home();
        ed.move_right();
        ed.move_right();
        ed.move_right();
        assert_eq!(ed.cursor_display_col(), 3);
    }

    #[test]
    fn paste_inserts_at_cursor() {
        let mut ed = Editor::new("find  -type f");
        ed.move_home();
        for _ in 0..5 {
            ed.move_right();
        }
        ed.insert_str("config");
        assert_eq!(ed.text(), "find config -type f");
        assert_eq!(ed.cursor_display_col(), 11);
    }
}
