//! Pure domain logic for `toma`.

pub mod backend;
pub mod cleanup;
pub mod prompt;
pub mod risky;
pub mod selection;
pub mod session;

/// Tagline shown in CLI help and metadata.
#[must_use]
pub const fn tagline() -> &'static str {
    "toma aí — your command"
}

#[cfg(test)]
mod tests {
    use super::tagline;

    #[test]
    fn tagline_is_non_empty() {
        assert_ne!(tagline(), "");
    }
}
