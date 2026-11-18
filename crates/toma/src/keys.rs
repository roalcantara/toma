//! Mapping crossterm key events to [`toma_core::session::Input`] from [`crate::config::Keys`].

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use toma_core::session::Input;

use crate::config::Keys;

/// Parsed key binding matching one [`KeyEvent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KeySpec {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl KeySpec {
    fn matches(self, event: KeyEvent) -> bool {
        let code_matches = match (self.code, event.code) {
            (KeyCode::Char(a), KeyCode::Char(b)) => a.eq_ignore_ascii_case(&b),
            (a, b) => a == b,
        };
        code_matches && event.modifiers == self.modifiers
    }
}

/// Runtime key map derived from [`Keys`].
#[derive(Debug, Clone)]
pub struct KeyMap {
    enter: KeySpec,
    role: KeySpec,
    model: KeySpec,
}

impl KeyMap {
    /// Build a [`KeyMap`] from configuration, falling back to spec defaults for unparsable specs.
    #[must_use]
    pub fn from_config(keys: &Keys) -> Self {
        Self {
            enter: parse_key_spec(&keys.enter).unwrap_or(KeySpec {
                code: KeyCode::Enter,
                modifiers: KeyModifiers::NONE,
            }),
            role: parse_key_spec(&keys.role).unwrap_or(KeySpec {
                code: KeyCode::Char('t'),
                modifiers: KeyModifiers::CONTROL,
            }),
            model: parse_key_spec(&keys.model).unwrap_or(KeySpec {
                code: KeyCode::Char('p'),
                modifiers: KeyModifiers::CONTROL,
            }),
        }
    }

    /// Translate a terminal key event into a session [`Input`], or `None` for editor keys.
    #[must_use]
    pub fn map_key(&self, key: KeyEvent) -> Option<Input> {
        if key.code == KeyCode::Esc {
            return Some(Input::Cancel);
        }
        if key.modifiers == KeyModifiers::CONTROL
            && matches!(key.code, KeyCode::Char(c) if c.eq_ignore_ascii_case(&'c'))
        {
            return Some(Input::Cancel);
        }
        if key.code == KeyCode::BackTab {
            return Some(Input::BackTab);
        }
        if key.code == KeyCode::Tab && key.modifiers == KeyModifiers::NONE {
            return Some(Input::Tab);
        }
        if self.enter.matches(key) {
            return Some(Input::Enter);
        }
        if self.role.matches(key) {
            return Some(Input::RoleKey);
        }
        if self.model.matches(key) {
            return Some(Input::ModelKey);
        }
        None
    }
}

fn parse_key_spec(raw: &str) -> Option<KeySpec> {
    let trimmed = raw.trim();
    if let Some(ch) = trimmed.strip_prefix('^') {
        let mut chars = ch.chars();
        let c = chars.next()?;
        if chars.next().is_none() && c.is_ascii_alphabetic() {
            return Some(KeySpec {
                code: KeyCode::Char(c.to_ascii_lowercase()),
                modifiers: KeyModifiers::CONTROL,
            });
        }
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower == "enter" || lower == "return" {
        return Some(KeySpec {
            code: KeyCode::Enter,
            modifiers: KeyModifiers::NONE,
        });
    }
    if lower == "tab" {
        return Some(KeySpec {
            code: KeyCode::Tab,
            modifiers: KeyModifiers::NONE,
        });
    }

    let modifier_prefixes = [
        (["ctrl-", "ctrl+", "c-"], KeyModifiers::CONTROL),
        (["alt-", "alt+", "m-"], KeyModifiers::ALT),
    ];
    for (prefixes, modifiers) in modifier_prefixes {
        for prefix in prefixes {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let mut chars = rest.chars();
                let c = chars.next()?;
                if chars.next().is_none() {
                    return Some(KeySpec {
                        code: KeyCode::Char(c),
                        modifiers,
                    });
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use toma_core::session::Input;

    use crate::config::Keys;

    use super::KeyMap;

    #[test]
    fn default_keymap_matches_spec() {
        let map = KeyMap::from_config(&Keys::default());
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Some(Input::Enter)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
            Some(Input::Tab)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)),
            Some(Input::BackTab)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Some(Input::Cancel)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(Input::Cancel)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL)),
            Some(Input::RoleKey)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
            Some(Input::ModelKey)
        );
        assert_eq!(map.map_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE)), None);
    }

    #[test]
    fn custom_ctrl_keys_work() {
        let keys = Keys {
            role: "ctrl-r".to_owned(),
            model: "alt-m".to_owned(),
            ..Keys::default()
        };
        let map = KeyMap::from_config(&keys);
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
            Some(Input::RoleKey)
        );
        assert_eq!(
            map.map_key(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::ALT)),
            Some(Input::ModelKey)
        );
    }
}
