//! Backend dispatch over configured wire formats.

pub mod omp_json;
pub mod process;

use std::collections::BTreeMap;
use std::path::PathBuf;

use toma_core::backend::{AskRequest, BackendError, BackendSettings};
use toma_core::selection::{Model, Role};

use crate::config::{BackendEntry, Format};
use omp_json::OmpJson;
use process::AskStream;

/// Concrete backend selected from `config.toml`.
#[derive(Debug)]
pub enum Backend {
    /// `omp-json` structured streaming backend.
    OmpJson(OmpJson),
}

impl Backend {
    /// Build a [`Backend`] from a configured [`BackendEntry`] and `[thinking]` map.
    ///
    /// # Errors
    ///
    /// Returns [`BackendError::Unavailable`] if the backend format is not yet supported or invalid.
    pub fn from_entry(entry: &BackendEntry, thinking: BTreeMap<String, String>) -> Result<Self, BackendError> {
        match entry.format {
            Format::OmpJson => {
                let program = entry
                    .command
                    .as_ref()
                    .and_then(|c| c.first())
                    .map_or_else(|| PathBuf::from("omp"), PathBuf::from);
                let extra_models = entry.models.iter().cloned().map(Model::new).collect();
                Ok(Self::OmpJson(OmpJson::new(program, extra_models, thinking)))
            }
            Format::Lines => Err(BackendError::Unavailable("lines backend not yet wired".to_owned())),
        }
    }

    /// Launch an asynchronous ask against the selected backend.
    #[must_use]
    pub fn ask(&self, req: AskRequest) -> AskStream {
        match self {
            Self::OmpJson(b) => b.ask(req),
        }
    }
}

impl BackendSettings for Backend {
    fn roles(&self) -> Result<Vec<Role>, BackendError> {
        match self {
            Self::OmpJson(b) => b.roles(),
        }
    }

    fn models(&self) -> Result<Vec<Model>, BackendError> {
        match self {
            Self::OmpJson(b) => b.models(),
        }
    }

    fn role_model(&self, role: &Role) -> Result<Option<Model>, BackendError> {
        match self {
            Self::OmpJson(b) => b.role_model(role),
        }
    }
}
