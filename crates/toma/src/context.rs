//! Gather working-directory and shell context for [`toma_core::prompt::AskContext`].

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use toma_core::prompt::{AskContext, MAX_CONTEXT_ENTRIES};

/// Collect OS, shell name, working directory, up to 40 sorted entries, and git branch for `dir`.
#[must_use]
pub fn collect_for_dir(dir: &Path) -> AskContext {
    let os = std::env::consts::OS.to_owned();
    let shell = std::env::var("SHELL")
        .ok()
        .and_then(|s| Path::new(&s).file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "zsh".to_owned());
    let cwd = dir.display().to_string();

    let mut entries = Vec::new();
    if let Ok(read_dir) = fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            entries.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    entries.sort();
    entries.truncate(MAX_CONTEXT_ENTRIES);

    let branch = git_branch(dir);

    AskContext {
        os,
        shell,
        cwd,
        entries,
        branch,
    }
}

fn git_branch(dir: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if name.is_empty() { None } else { Some(name) }
}

/// Collect context for the current process working directory.
#[must_use]
pub fn collect() -> AskContext {
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    collect_for_dir(&cwd)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::collect_for_dir;

    #[test]
    fn context_lists_at_most_40_entries() {
        let dir = TempDir::new().expect("temp dir");
        for i in 1..=55 {
            fs::write(dir.path().join(format!("file-{i:02}.txt")), b"").expect("create file");
        }

        let ctx = collect_for_dir(dir.path());
        assert_eq!(ctx.entries.len(), 40);
        assert_eq!(ctx.entries.first().map(String::as_str), Some("file-01.txt"));
        assert_eq!(ctx.entries.last().map(String::as_str), Some("file-40.txt"));
    }
}
