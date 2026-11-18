//! Clean model output into deduplicated single-line command alternatives.

/// Maximum number of alternatives kept per ask.
pub const MAX_CANDIDATES: usize = 5;

/// Strip code fences, list numbering, prompt signs, blanks, and duplicates; keep at most 5.
#[must_use]
pub fn clean_candidates(text: &str) -> Vec<String> {
    let mut results = Vec::new();

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with("```") {
            continue;
        }

        let cleaned = strip_decorators(trimmed);
        if cleaned.is_empty() {
            continue;
        }

        if !results.iter().any(|existing| existing == cleaned) {
            results.push(cleaned.to_owned());
            if results.len() == MAX_CANDIDATES {
                break;
            }
        }
    }

    results
}

fn strip_decorators(mut line: &str) -> &str {
    loop {
        let before = line;
        line = line.trim();
        line = strip_numbering(line);
        line = strip_prompt_sign(line);
        line = strip_wrapping_backticks(line);
        if line == before {
            return line.trim();
        }
    }
}

fn strip_numbering(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0
        && i < bytes.len()
        && matches!(bytes[i], b'.' | b')')
        && bytes.get(i + 1).is_some_and(u8::is_ascii_whitespace)
    {
        return line[i + 1..].trim_start();
    }
    line
}

fn strip_prompt_sign(line: &str) -> &str {
    for prefix in ["$ ", "❯ ", "> "] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return rest.trim_start();
        }
    }
    line
}

fn strip_wrapping_backticks(line: &str) -> &str {
    if let Some(inner) = line.strip_prefix('`').and_then(|s| s.strip_suffix('`'))
        && !inner.contains('`')
    {
        return inner.trim();
    }
    line
}

#[cfg(test)]
mod tests {
    use super::clean_candidates;

    #[test]
    fn clean_strips_fences_numbering_prompt_signs_blanks_duplicates() {
        let raw = "```zsh\n1. ls -la\n$ ls -la\n\n2) du -sh *\n```";
        assert_eq!(clean_candidates(raw), vec!["ls -la".to_owned(), "du -sh *".to_owned()]);
    }

    #[test]
    fn clean_keeps_at_most_five() {
        let raw = "cmd1\ncmd2\ncmd3\ncmd4\ncmd5\ncmd6\ncmd7";
        assert_eq!(
            clean_candidates(raw),
            vec!["cmd1", "cmd2", "cmd3", "cmd4", "cmd5"]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        );
    }
}
