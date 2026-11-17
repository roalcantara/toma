//! Shell integration hooks.

/// Return the zsh hook printed by `toma init zsh`.
#[must_use]
pub const fn zsh_hook() -> &'static str {
    include_str!("shell/zsh.zsh")
}
