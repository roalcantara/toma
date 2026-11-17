//! Pure domain logic for `toma`.

/// Tagline returned by the core domain placeholder until the session state machine lands.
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
