//! Backend configuration entries and wire format definitions.

use serde::Deserialize;

/// Wire protocol spoken by a configured backend entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    /// Structured JSON event stream from `omp --mode json`.
    OmpJson,
    /// Line-oriented stdout stream from any command-line model tool.
    Lines,
}

/// One `[backends.<name>]` table in `config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendEntry {
    /// Protocol format spoken by this backend.
    pub format: Format,
    /// Command argv vector (optional for `omp-json`, required for `lines`).
    #[serde(default)]
    pub command: Option<Vec<String>>,
    /// Extra or explicit models exposed by this backend.
    #[serde(default)]
    pub models: Vec<String>,
    /// Explicit roles exposed by this backend (defaults to `["default"]` for `lines`).
    #[serde(default)]
    pub roles: Vec<String>,
}

impl BackendEntry {
    /// Built-in default `omp` backend entry (`format = "omp-json"`).
    #[must_use]
    pub const fn builtin_omp() -> Self {
        Self {
            format: Format::OmpJson,
            command: None,
            models: Vec::new(),
            roles: Vec::new(),
        }
    }
}
