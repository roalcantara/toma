//! System and user prompt builders for `toma`.

/// Maximum number of top-level directory entries included in the prompt context.
pub const MAX_CONTEXT_ENTRIES: usize = 40;

/// Machine and working-directory context sent alongside a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskContext {
    /// Operating system name (e.g. `macos`, `linux`).
    pub os: String,
    /// Interactive shell name (e.g. `zsh`).
    pub shell: String,
    /// Current working directory path.
    pub cwd: String,
    /// Sorted top-level entry names of `cwd` (capped at [`MAX_CONTEXT_ENTRIES`]).
    pub entries: Vec<String>,
    /// Active git branch, if inside a git repository.
    pub branch: Option<String>,
}

/// Build the system prompt describing output format rules and `ctx`.
#[must_use]
pub fn system_prompt(ctx: &AskContext) -> String {
    use std::fmt::Write as _;

    let mut out = String::from(
        "You translate plain English into shell commands.\n\
         Rules:\n\
         - Return up to 5 alternative commands, best first, one per line.\n\
         - Every command must be a single-line command (pipes, &&, and ; are allowed; no heredocs or line continuations).\n\
         - Output commands only: no markdown fences, no numbering, no prompt symbols, no prose.\n\
         \n\
         Context:\n",
    );

    let _ = writeln!(out, "- OS: {}", ctx.os);
    let _ = writeln!(out, "- Shell: {}", ctx.shell);
    let _ = writeln!(out, "- Working directory: {}", ctx.cwd);
    if let Some(branch) = &ctx.branch {
        let _ = writeln!(out, "- Git branch: {branch}");
    }
    if !ctx.entries.is_empty() {
        let shown: Vec<&str> = ctx
            .entries
            .iter()
            .take(MAX_CONTEXT_ENTRIES)
            .map(String::as_str)
            .collect();
        let _ = writeln!(out, "- Directory entries: {}", shown.join(", "));
    }
    out
}

/// Build the user prompt for `request`, including `previous` when refining an alternative.
#[must_use]
pub fn user_prompt(request: &str, previous: Option<&str>) -> String {
    match previous {
        Some(prev) => format!("Previous command:\n{prev}\n\nRefine it for this request:\n{request}"),
        None => request.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{AskContext, system_prompt, user_prompt};

    #[test]
    fn system_prompt_states_rules_and_context() {
        let entries: Vec<String> = (1..=50).map(|i| format!("entry-{i:02}")).collect();
        let ctx = AskContext {
            os: "macos".to_owned(),
            shell: "zsh".to_owned(),
            cwd: "/Users/me/Work/toma".to_owned(),
            entries,
            branch: Some("main".to_owned()),
        };

        let prompt = system_prompt(&ctx);
        assert!(prompt.contains("up to 5"), "prompt missing 'up to 5': {prompt}");
        assert!(
            prompt.contains("one per line"),
            "prompt missing 'one per line': {prompt}"
        );
        assert!(prompt.contains("single-line"), "prompt missing 'single-line': {prompt}");
        assert!(prompt.contains("macos"));
        assert!(prompt.contains("zsh"));
        assert!(prompt.contains("/Users/me/Work/toma"));
        assert!(prompt.contains("main"));
        assert!(prompt.contains("entry-40"));
        assert!(!prompt.contains("entry-41"), "prompt should cap entries at 40");
    }

    #[test]
    fn user_prompt_includes_previous_when_refining() {
        let plain = user_prompt("biggest files", None);
        assert!(plain.contains("biggest files"));

        let refined = user_prompt("biggest files - using fd", Some("du -sh * | sort -hr"));
        assert!(refined.contains("du -sh * | sort -hr"));
        assert!(refined.to_lowercase().contains("refine"));
        assert!(refined.contains("biggest files - using fd"));
    }
}
