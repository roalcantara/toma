//! Backend request payload, error type, and synchronous settings trait.

use thiserror::Error;

use crate::selection::{Model, Role};

/// Parameters sent to a backend for one ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskRequest {
    /// Selected role (determines thinking level and routing in `omp-json`).
    pub role: Role,
    /// Selected model (without thinking suffix).
    pub model: Model,
    /// System prompt carrying rules and working-directory context.
    pub system: String,
    /// User prompt carrying the request and optional previous command.
    pub user: String,
}

/// Errors returned while inspecting backend settings or launching an ask.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BackendError {
    /// The configured backend executable or configuration cannot be reached.
    #[error("backend unavailable: {0}")]
    Unavailable(String),
    /// The backend returned an error response or exited unsuccessfully.
    #[error("backend failed: {0}")]
    Failed(String),
}

/// Synchronous settings surface implemented by every backend format.
pub trait BackendSettings {
    /// Ordered roles available to cycle through.
    ///
    /// # Errors
    ///
    /// Returns [`BackendError`] if reading backend settings fails.
    fn roles(&self) -> Result<Vec<Role>, BackendError>;

    /// Ordered deduplicated models available to cycle through (without thinking suffixes).
    ///
    /// # Errors
    ///
    /// Returns [`BackendError`] if reading backend settings fails.
    fn models(&self) -> Result<Vec<Model>, BackendError>;

    /// Default model assigned to `role`, if any.
    ///
    /// # Errors
    ///
    /// Returns [`BackendError`] if reading backend settings fails.
    fn role_model(&self, role: &Role) -> Result<Option<Model>, BackendError>;
}
