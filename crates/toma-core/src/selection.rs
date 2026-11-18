//! Independent role and model selection with wrap-around cycling.

use std::fmt;

/// Named thinking/routing profile (e.g. `smol`, `default`, `slow`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Role(pub String);

impl Role {
    /// Create a new role identifier.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Borrow the role name as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Provider/model identifier without any thinking suffix.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Model(pub String);

impl Model {
    /// Create a new model identifier.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Borrow the model name as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Active role and model plus the candidate lists they cycle through independently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// Ordered roles available to cycle through (`⌃T`).
    pub roles: Vec<Role>,
    /// Ordered models available to cycle through (`⌃P`).
    pub models: Vec<Model>,
    /// Currently selected role.
    pub role: Role,
    /// Currently selected model.
    pub model: Model,
}

impl Selection {
    /// Cycle to the next role in `roles` (wrapping around), leaving `model` unchanged.
    pub fn next_role(&mut self) {
        if let Some(next) = cycle_next(&self.roles, &self.role) {
            self.role = next;
        }
    }

    /// Cycle to the next model in `models` (wrapping around), leaving `role` unchanged.
    pub fn next_model(&mut self) {
        if let Some(next) = cycle_next(&self.models, &self.model) {
            self.model = next;
        }
    }
}

fn cycle_next<T: PartialEq + Clone>(items: &[T], current: &T) -> Option<T> {
    if items.is_empty() {
        return None;
    }
    let idx = items
        .iter()
        .position(|item| item == current)
        .map_or(0, |i| (i + 1) % items.len());
    items.get(idx).cloned()
}

#[cfg(test)]
mod tests {
    use super::{Model, Role, Selection};

    fn sample() -> Selection {
        Selection {
            roles: vec![Role::new("smol"), Role::new("default"), Role::new("slow")],
            models: vec![Model::new("m1"), Model::new("m2")],
            role: Role::new("smol"),
            model: Model::new("m1"),
        }
    }

    #[test]
    fn cycles_wrap_around() {
        let mut sel = sample();
        sel.next_role();
        assert_eq!(sel.role, Role::new("default"));
        sel.next_role();
        assert_eq!(sel.role, Role::new("slow"));
        sel.next_role();
        assert_eq!(sel.role, Role::new("smol"));

        sel.next_model();
        assert_eq!(sel.model, Model::new("m2"));
        sel.next_model();
        assert_eq!(sel.model, Model::new("m1"));
    }
}
