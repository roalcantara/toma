//! Configuration loading, defaults, style parsing, and validation.

pub mod backends;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ratatui::style::{Color, Modifier, Style};
use regex::Regex;
use thiserror::Error;

pub use backends::{BackendEntry, Format};

/// Key binding configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
    /// Key that invokes ask mode in the shell hook (default `^X^X`).
    pub ask: String,
    /// Key that seals/asks (default `enter`).
    pub enter: String,
    /// Key that cycles the active role (default `^T`).
    pub role: String,
    /// Key that cycles the active model (default `^P`).
    pub model: String,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            ask: "^X^X".to_owned(),
            enter: "enter".to_owned(),
            role: "^T".to_owned(),
            model: "^P".to_owned(),
        }
    }
}

/// Visual styles for answer, warning, error, and status text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Styles {
    /// Style for normal ghost candidates.
    pub ghost: Style,
    /// Style for risky command warnings.
    pub warn: Style,
    /// Style for backend errors.
    pub error: Style,
    /// Style for the right-aligned status bar.
    pub status: Style,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            ghost: Style::default().fg(Color::DarkGray).add_modifier(Modifier::DIM),
            warn: Style::default().fg(Color::Yellow),
            error: Style::default().fg(Color::Red),
            status: Style::default().fg(Color::DarkGray),
        }
    }
}

/// Top-level runtime configuration for `toma`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Configurable key bindings.
    pub keys: Keys,
    /// Prompt symbol shown on line 1 (default `"⇒ "`).
    pub symbol: String,
    /// Initial role for a new shell session (default `"smol"`).
    pub start_role: String,
    /// Timeout before a silent backend becomes an error (default 30 s).
    pub timeout: Duration,
    /// Active backend entry name (default `"omp"`).
    pub backend: String,
    /// Named backend entries (includes built-in `omp` unless overridden).
    pub backends: BTreeMap<String, BackendEntry>,
    /// Default thinking level per role (`smol = "off"`, `default = "inherit"`, `slow = "high"`).
    pub thinking: BTreeMap<String, String>,
    /// Visual styles.
    pub style: Styles,
    /// Extra regex patterns that mark a candidate risky.
    pub risky_extra: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let mut backends = BTreeMap::new();
        backends.insert("omp".to_owned(), BackendEntry::builtin_omp());

        let mut thinking = BTreeMap::new();
        thinking.insert("smol".to_owned(), "off".to_owned());
        thinking.insert("default".to_owned(), "inherit".to_owned());
        thinking.insert("slow".to_owned(), "high".to_owned());

        Self {
            keys: Keys::default(),
            symbol: "⇒ ".to_owned(),
            start_role: "smol".to_owned(),
            timeout: Duration::from_secs(30),
            backend: "omp".to_owned(),
            backends,
            thinking,
            style: Styles::default(),
            risky_extra: Vec::new(),
        }
    }
}

impl Config {
    /// Compile [`Self::risky_extra`] regex patterns.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidRegex`] if any extra pattern fails to compile.
    pub fn compiled_risky_extra(&self) -> Result<Vec<Regex>, ConfigError> {
        self.risky_extra
            .iter()
            .map(|pat| {
                Regex::new(pat).map_err(|err| ConfigError::InvalidRegex {
                    pattern: pat.clone(),
                    source: err,
                })
            })
            .collect()
    }
}

/// Errors produced while loading or validating `config.toml`.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Reading the config file failed.
    #[error("failed to read config {}: {source}", path.display())]
    Io {
        /// Config file path.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// Parsing TOML failed (including unknown keys).
    #[error("invalid config TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// A backend entry is invalid (e.g. `lines` without `command`).
    #[error("invalid backend `{name}`: {message}")]
    InvalidBackend {
        /// Name of the backend entry.
        name: String,
        /// Validation failure reason.
        message: String,
    },
    /// A style colour string could not be parsed.
    #[error("invalid colour `{value}` for style.{field}")]
    InvalidColor {
        /// Style field name.
        field: &'static str,
        /// Raw colour string.
        value: String,
    },
    /// A `risky.extra` regex failed to compile.
    #[error("invalid risky.extra regex `{pattern}`: {source}")]
    InvalidRegex {
        /// Invalid pattern text.
        pattern: String,
        /// Regex compiler error.
        source: regex::Error,
    },
}

/// Load configuration from `$TOMA_CONFIG`, `$XDG_CONFIG_HOME/toma/config.toml`, or `~/.config/toma/config.toml`.
///
/// # Errors
///
/// Returns [`ConfigError`] if the file exists but cannot be read, parsed, or validated.
pub fn load() -> Result<Config, ConfigError> {
    load_with_env(|key| std::env::var(key).ok())
}

/// Load configuration using an injectable environment lookup function.
///
/// # Errors
///
/// Returns [`ConfigError`] if reading, parsing, or validation fails.
pub fn load_with_env<F>(get_env: F) -> Result<Config, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let path = resolve_config_path(get_env);
    match path {
        Some(p) => load_from_path(&p),
        None => Ok(Config::default()),
    }
}

/// Load configuration from a specific path; returns defaults if `path` does not exist.
///
/// # Errors
///
/// Returns [`ConfigError`] if reading, parsing, or validation fails.
pub fn load_from_path(path: &Path) -> Result<Config, ConfigError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => parse_toml(&raw),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(source) => Err(ConfigError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Parse and validate a `config.toml` document.
///
/// # Errors
///
/// Returns [`ConfigError`] if TOML parsing or semantic validation fails.
pub fn parse_toml(raw: &str) -> Result<Config, ConfigError> {
    let raw_cfg: RawConfig = toml::from_str(raw)?;
    let defaults = Config::default();

    let keys = match raw_cfg.keys {
        Some(k) => Keys {
            ask: k.ask.unwrap_or(defaults.keys.ask),
            enter: k.enter.unwrap_or(defaults.keys.enter),
            role: k.role.unwrap_or(defaults.keys.role),
            model: k.model.unwrap_or(defaults.keys.model),
        },
        None => defaults.keys,
    };

    let mut backends = defaults.backends;
    for (name, entry) in raw_cfg.backends {
        if entry.format == Format::Lines && entry.command.as_ref().is_none_or(Vec::is_empty) {
            return Err(ConfigError::InvalidBackend {
                name,
                message: "lines backend requires a non-empty `command` array".to_owned(),
            });
        }
        backends.insert(name, entry);
    }

    let mut thinking = defaults.thinking;
    for (role, level) in raw_cfg.thinking {
        thinking.insert(role, level);
    }

    let style = match raw_cfg.style {
        Some(s) => Styles {
            ghost: parse_style_opt(s.ghost, "ghost", defaults.style.ghost, true)?,
            warn: parse_style_opt(s.warn, "warn", defaults.style.warn, false)?,
            error: parse_style_opt(s.error, "error", defaults.style.error, false)?,
            status: parse_style_opt(s.status, "status", defaults.style.status, false)?,
        },
        None => defaults.style,
    };

    let risky_extra = raw_cfg.risky.map_or_else(Vec::new, |r| r.extra);
    let cfg = Config {
        keys,
        symbol: raw_cfg.symbol.unwrap_or(defaults.symbol),
        start_role: raw_cfg.start_role.unwrap_or(defaults.start_role),
        timeout: raw_cfg.timeout.map_or(defaults.timeout, Duration::from_secs),
        backend: raw_cfg.backend.unwrap_or(defaults.backend),
        backends,
        thinking,
        style,
        risky_extra,
    };
    let _ = cfg.compiled_risky_extra()?;
    Ok(cfg)
}

fn resolve_config_path<F>(get_env: F) -> Option<PathBuf>
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(p) = get_env("TOMA_CONFIG").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(p));
    }
    if let Some(xdg) = get_env("XDG_CONFIG_HOME").filter(|s| !s.is_empty()) {
        return Some(PathBuf::from(xdg).join("toma").join("config.toml"));
    }
    dirs::home_dir().map(|home| home.join(".config").join("toma").join("config.toml"))
}

fn parse_style_opt(raw: Option<String>, field: &'static str, default: Style, dim: bool) -> Result<Style, ConfigError> {
    let Some(value) = raw else {
        return Ok(default);
    };
    let color = parse_color(&value).ok_or(ConfigError::InvalidColor { field, value })?;
    let mut style = Style::default().fg(color);
    if dim {
        style = style.add_modifier(Modifier::DIM);
    }
    Ok(style)
}

fn parse_color(raw: &str) -> Option<Color> {
    let trimmed = raw.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some(Color::Rgb(r, g, b));
    }
    let norm = trimmed.to_ascii_lowercase().replace(['_', ' '], "-");
    match norm.as_str() {
        "reset" | "default" => Some(Color::Reset),
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "magenta" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "gray" | "grey" => Some(Color::Gray),
        "dark-gray" | "dark-grey" | "bright-black" => Some(Color::DarkGray),
        "light-red" | "bright-red" => Some(Color::LightRed),
        "light-green" | "bright-green" => Some(Color::LightGreen),
        "light-yellow" | "bright-yellow" => Some(Color::LightYellow),
        "light-blue" | "bright-blue" => Some(Color::LightBlue),
        "light-magenta" | "bright-magenta" => Some(Color::LightMagenta),
        "light-cyan" | "bright-cyan" => Some(Color::LightCyan),
        "white" | "bright-white" => Some(Color::White),
        _ => norm.parse::<u8>().ok().map(Color::Indexed),
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    keys: Option<RawKeys>,
    symbol: Option<String>,
    start_role: Option<String>,
    timeout: Option<u64>,
    backend: Option<String>,
    #[serde(default)]
    backends: BTreeMap<String, BackendEntry>,
    #[serde(default)]
    thinking: BTreeMap<String, String>,
    style: Option<RawStyles>,
    risky: Option<RawRisky>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKeys {
    ask: Option<String>,
    enter: Option<String>,
    role: Option<String>,
    model: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStyles {
    ghost: Option<String>,
    warn: Option<String>,
    error: Option<String>,
    status: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRisky {
    #[serde(default)]
    extra: Vec<String>,
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use ratatui::style::Color;
    use tempfile::TempDir;

    use super::{Config, Format, load_from_path, load_with_env, parse_toml};

    #[test]
    fn config_defaults_match_spec() {
        let cfg = Config::default();
        assert_eq!(cfg.keys.ask, "^X^X");
        assert_eq!(cfg.keys.role, "^T");
        assert_eq!(cfg.keys.model, "^P");
        assert_eq!(cfg.symbol, "⇒ ");
        assert_eq!(cfg.start_role, "smol");
        assert_eq!(cfg.timeout, Duration::from_secs(30));
        assert_eq!(cfg.backend, "omp");
        assert_eq!(cfg.thinking.get("smol").map(String::as_str), Some("off"));
        assert_eq!(cfg.thinking.get("default").map(String::as_str), Some("inherit"));
        assert_eq!(cfg.thinking.get("slow").map(String::as_str), Some("high"));

        let missing = TempDir::new().expect("temp dir").path().join("nope.toml");
        let loaded = load_from_path(&missing).expect("missing file yields defaults");
        assert_eq!(loaded, cfg);
    }

    #[test]
    fn config_reads_overrides() {
        let raw = r##"
symbol = "-> "
start_role = "slow"
timeout = 45
backend = "llm"

[keys]
role = "^R"
model = "^M"

[backends.llm]
format = "lines"
command = ["llm", "-m", "{model}", "{user}"]
models = ["gpt-6-luna"]
roles = ["default"]

[thinking]
slow = "medium"

[style]
ghost = "#888888"
warn = "yellow"
error = "#ff5555"
status = "cyan"

[risky]
extra = ["DROP TABLE"]
"##;
        let cfg = parse_toml(raw).expect("parse overrides");
        assert_eq!(cfg.symbol, "-> ");
        assert_eq!(cfg.start_role, "slow");
        assert_eq!(cfg.timeout, Duration::from_secs(45));
        assert_eq!(cfg.backend, "llm");
        assert_eq!(cfg.keys.role, "^R");
        assert_eq!(cfg.keys.model, "^M");
        assert_eq!(cfg.thinking.get("slow").map(String::as_str), Some("medium"));
        assert_eq!(cfg.thinking.get("smol").map(String::as_str), Some("off"));
        assert_eq!(cfg.style.ghost.fg, Some(Color::Rgb(0x88, 0x88, 0x88)));
        assert_eq!(cfg.style.error.fg, Some(Color::Rgb(0xff, 0x55, 0x55)));
        assert_eq!(cfg.style.status.fg, Some(Color::Cyan));
        assert_eq!(cfg.risky_extra, vec!["DROP TABLE".to_owned()]);
        assert_eq!(cfg.backends["llm"].format, Format::Lines);
    }

    #[test]
    fn config_rejects_unknown_keys() {
        let err = parse_toml("bogus_key = 123\n").expect_err("unknown key must fail");
        let msg = err.to_string();
        assert!(msg.contains("bogus_key"), "error should name unknown key: {msg}");
    }

    #[test]
    fn config_follows_toma_config_env() {
        let dir = TempDir::new().expect("temp dir");
        let file = dir.path().join("custom.toml");
        fs::write(&file, "start_role = \"slow\"\n").expect("write custom config");
        let path_str = file.to_string_lossy().into_owned();

        let cfg = load_with_env(|k| {
            if k == "TOMA_CONFIG" {
                Some(path_str.clone())
            } else {
                None
            }
        })
        .expect("load via TOMA_CONFIG");
        assert_eq!(cfg.start_role, "slow");
    }

    #[test]
    fn builtin_omp_entry_exists() {
        let cfg = parse_toml("").expect("empty config");
        let omp = cfg.backends.get("omp").expect("built-in omp entry");
        assert_eq!(omp.format, Format::OmpJson);
        assert_eq!(omp.command, None);
    }

    #[test]
    fn lines_entry_requires_command() {
        let raw = r#"
[backends.broken]
format = "lines"
"#;
        let err = parse_toml(raw).expect_err("lines without command must fail");
        assert!(err.to_string().contains("broken"), "error should name backend: {err}");
    }
}
