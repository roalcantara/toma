//! Temporary YAML overlay and thinking-level resolution for `omp --config`.

use toma_core::selection::{Model, Role};

use super::settings::strip_thinking_suffix;

/// Resolve the thinking level for an ask:
/// chosen model suffix > role suffix in `modelRoles` > toma `[thinking]` default.
/// Returns `None` when the winning value is `"inherit"` or unset.
#[must_use]
pub fn thinking_level(chosen: &str, role_value: Option<&str>, toma: Option<&str>) -> Option<String> {
    let chosen_suffix = strip_thinking_suffix(chosen).1;
    let role_suffix = role_value.and_then(|v| strip_thinking_suffix(v).1);
    let level = chosen_suffix.or(role_suffix).or(toma)?;
    if level == "inherit" || level.is_empty() {
        None
    } else {
        Some(level.to_owned())
    }
}

/// Render a minimal YAML overlay binding `modelRoles.<role>` to `<model>[:<level>]`.
#[must_use]
pub fn overlay_yaml(role: &Role, model: &Model, level: Option<&str>) -> String {
    let (base_model, _) = strip_thinking_suffix(model.as_str());
    let combined = match level {
        Some(lvl) if !lvl.is_empty() && lvl != "inherit" => format!("{base_model}:{lvl}"),
        _ => base_model.to_owned(),
    };
    let escaped = escape_yaml_double_quoted(&combined);
    let role_key = role.as_str();
    format!("modelRoles:\n  {role_key}: \"{escaped}\"\n")
}

fn escape_yaml_double_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}
