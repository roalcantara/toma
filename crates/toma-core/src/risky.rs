//! Quote-aware risky-command detection.

use regex::Regex;

/// Return `true` when `command` matches the built-in risky set or any `extra` regex.
#[must_use]
pub fn is_risky(command: &str, extra: &[Regex]) -> bool {
    if extra.iter().any(|re| re.is_match(command)) {
        return true;
    }
    split_segments(command)
        .into_iter()
        .any(|segment| segment_is_risky(&segment))
}

fn segment_is_risky(tokens: &[String]) -> bool {
    if tokens.is_empty() {
        return false;
    }

    // Check embedded `-exec` / `-execdir` sub-commands (e.g. `find . -exec rm -rf {} +`).
    let mut i = 0;
    while i < tokens.len() {
        if matches!(tokens[i].as_str(), "-exec" | "-execdir") {
            let start = i + 1;
            let mut end = start;
            while end < tokens.len() && !matches!(tokens[end].as_str(), ";" | "+") {
                end += 1;
            }
            if segment_is_risky(&tokens[start..end]) {
                return true;
            }
            i = end;
        }
        i += 1;
    }

    let (was_sudo, cmd, args) = unwrap_command(tokens);
    let Some(cmd) = cmd else {
        return false;
    };
    let bin = cmd.rsplit('/').next().unwrap_or(cmd);

    match bin {
        "rm" => was_sudo || is_rm_recursive_force(args),
        "git" => is_risky_git(args),
        "chmod" => is_risky_chmod(args),
        "dd" => args.iter().any(|arg| arg.starts_with("of=/dev/")),
        other => other == "mkfs" || other.starts_with("mkfs."),
    }
}

fn unwrap_command(tokens: &[String]) -> (bool, Option<&str>, &[String]) {
    let mut idx = 0;
    let mut was_sudo = false;

    while idx < tokens.len() {
        let tok = tokens[idx].as_str();
        if is_env_assignment(tok) {
            idx += 1;
            continue;
        }
        match tok {
            "sudo" => {
                was_sudo = true;
                idx += 1;
                while idx < tokens.len() && tokens[idx].starts_with('-') {
                    let flag = tokens[idx].as_str();
                    idx += 1;
                    // Flags that consume a following argument.
                    if matches!(flag, "-u" | "-g" | "-C" | "-h" | "-p" | "-r" | "-t" | "-T") && idx < tokens.len() {
                        idx += 1;
                    }
                }
            }
            "command" | "env" | "nohup" | "time" => {
                idx += 1;
            }
            _ => return (was_sudo, Some(tok), &tokens[idx + 1..]),
        }
    }

    (was_sudo, None, &[])
}

fn is_env_assignment(tok: &str) -> bool {
    let Some((name, _)) = tok.split_once('=') else {
        return false;
    };
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn is_rm_recursive_force(args: &[String]) -> bool {
    let mut recursive = false;
    let mut force = false;
    for arg in args {
        if arg == "--" {
            break;
        }
        if arg == "--recursive" {
            recursive = true;
        } else if arg == "--force" {
            force = true;
        } else if let Some(short) = arg.strip_prefix('-')
            && !short.starts_with('-')
        {
            if short.contains('r') || short.contains('R') {
                recursive = true;
            }
            if short.contains('f') {
                force = true;
            }
        }
    }
    recursive && force
}

fn is_risky_git(args: &[String]) -> bool {
    let mut idx = 0;
    while idx < args.len() {
        let arg = args[idx].as_str();
        if matches!(arg, "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace") {
            idx += 2;
            continue;
        }
        if arg.starts_with('-') {
            idx += 1;
            continue;
        }
        let sub_args = &args[idx + 1..];
        return match arg {
            "push" => sub_args.iter().any(|a| {
                a == "-f"
                    || a == "--force"
                    || a == "--force-with-lease"
                    || a.starts_with("--force-with-lease=")
                    || is_short_flag_with(a, 'f')
            }),
            "reset" => sub_args.iter().any(|a| a == "--hard"),
            "clean" => sub_args.iter().any(|a| a == "--force" || is_short_flag_with(a, 'f')),
            _ => false,
        };
    }
    false
}

fn is_risky_chmod(args: &[String]) -> bool {
    let mut recursive = false;
    let mut world_writable = false;
    for arg in args {
        if arg == "--recursive" || is_short_flag_with(arg, 'R') {
            recursive = true;
        } else if arg == "777" || arg == "0777" {
            world_writable = true;
        }
    }
    recursive && world_writable
}

fn is_short_flag_with(arg: &str, ch: char) -> bool {
    arg.strip_prefix('-')
        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('-') && rest.contains(ch))
}

fn split_segments(input: &str) -> Vec<Vec<String>> {
    let mut segments: Vec<Vec<String>> = Vec::new();
    let mut current_seg: Vec<String> = Vec::new();
    let mut current_word = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = input.chars().peekable();

    let flush_word = |word: &mut String, seg: &mut Vec<String>| {
        if !word.is_empty() {
            seg.push(std::mem::take(word));
        }
    };
    let flush_seg = |word: &mut String, seg: &mut Vec<String>, segs: &mut Vec<Vec<String>>| {
        flush_word(word, seg);
        if !seg.is_empty() {
            segs.push(std::mem::take(seg));
        }
    };

    while let Some(c) = chars.next() {
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                current_word.push(c);
            }
            continue;
        }
        if in_double {
            if c == '"' {
                in_double = false;
            } else if c == '\\' {
                if let Some(next) = chars.next() {
                    current_word.push(next);
                }
            } else {
                current_word.push(c);
            }
            continue;
        }

        match c {
            '\'' => in_single = true,
            '"' => in_double = true,
            '\\' => {
                if let Some(next) = chars.next() {
                    current_word.push(next);
                }
            }
            ';' => flush_seg(&mut current_word, &mut current_seg, &mut segments),
            '&' if chars.peek() == Some(&'&') => {
                chars.next();
                flush_seg(&mut current_word, &mut current_seg, &mut segments);
            }
            '|' => {
                if chars.peek() == Some(&'|') {
                    chars.next();
                }
                flush_seg(&mut current_word, &mut current_seg, &mut segments);
            }
            ch if ch.is_whitespace() => flush_word(&mut current_word, &mut current_seg),
            other => current_word.push(other),
        }
    }

    flush_seg(&mut current_word, &mut current_seg, &mut segments);
    segments
}

#[cfg(test)]
mod tests {
    use regex::Regex;

    use super::is_risky;

    #[test]
    fn risky_matches_dots_set() {
        let cases = [
            "rm -rf x",
            "rm -fr x",
            "rm -r -f x",
            "rm --recursive --force x",
            "sudo rm -rf /",
            "git push --force",
            "git push -f",
            "git push --force-with-lease",
            "git reset --hard",
            "git clean -fdx",
            "chmod -R 777 .",
            "dd if=a of=/dev/disk2",
            "mkfs.ext4 /dev/sdb1",
            "find . -exec rm -rf {} +",
            "ls && rm -rf build",
        ];
        for cmd in cases {
            assert!(is_risky(cmd, &[]), "expected risky: {cmd}");
        }
    }

    #[test]
    fn risky_ignores_lookalikes() {
        let cases = [
            "rm x",
            "cat rm-rf-notes.txt",
            "git push",
            "echo \"rm -rf\"",
            "chmod 755 x",
        ];
        for cmd in cases {
            assert!(!is_risky(cmd, &[]), "expected safe: {cmd}");
        }
    }

    #[test]
    fn risky_extra_patterns_apply() {
        let extra = vec![Regex::new(r"\bDROP\s+TABLE\b").expect("valid regex")];
        assert!(is_risky("psql -c 'DROP TABLE users'", &extra));
        assert!(!is_risky("psql -c 'SELECT 1'", &extra));
    }
}
