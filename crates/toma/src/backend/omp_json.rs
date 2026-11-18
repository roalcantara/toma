//! `omp-json` backend: reads omp's configuration and builds temporary role overlays.

pub mod ask;
pub mod events;
pub mod overlay;
pub mod settings;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use toma_core::backend::{BackendError, BackendSettings};
use toma_core::selection::{Model, Role};

use settings::{OmpConfig, strip_thinking_suffix};

/// Backend talking to `omp` (`format = "omp-json"`).
#[derive(Debug)]
pub struct OmpJson {
    /// Path or executable name of `omp`.
    pub program: PathBuf,
    /// Additional models declared on the `[backends.<name>]` entry.
    pub extra_models: Vec<Model>,
    /// Default thinking level per role from toma's `[thinking]` table.
    pub thinking: BTreeMap<String, String>,
    cached: OnceLock<Result<OmpConfig, BackendError>>,
}

impl OmpJson {
    /// Create a new `omp-json` backend handle.
    #[must_use]
    pub fn new(program: PathBuf, extra_models: Vec<Model>, thinking: BTreeMap<String, String>) -> Self {
        Self {
            program,
            extra_models,
            thinking,
            cached: OnceLock::new(),
        }
    }

    /// Return the cached omp configuration, reading it once via `omp config get`.
    ///
    /// # Errors
    ///
    /// Returns [`BackendError`] if `omp` is unavailable or returns invalid JSON.
    pub fn config(&self) -> Result<&OmpConfig, BackendError> {
        self.cached
            .get_or_init(|| settings::load_omp_config(&self.program))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Return the raw `modelRoles` value (including any thinking suffix) for `role`, if set.
    ///
    /// # Errors
    ///
    /// Returns [`BackendError`] if loading omp's configuration fails.
    pub fn role_raw_value(&self, role: &Role) -> Result<Option<String>, BackendError> {
        let cfg = self.config()?;
        Ok(cfg.model_roles.get(role.as_str()).cloned())
    }
}

impl BackendSettings for OmpJson {
    fn roles(&self) -> Result<Vec<Role>, BackendError> {
        let cfg = self.config()?;
        if cfg.cycle_order.is_empty() {
            Ok(vec![Role::new("smol"), Role::new("default"), Role::new("slow")])
        } else {
            Ok(cfg.cycle_order.iter().cloned().map(Role::new).collect())
        }
    }

    fn models(&self) -> Result<Vec<Model>, BackendError> {
        let cfg = self.config()?;
        let mut out: Vec<Model> = Vec::new();
        let mut push_unique = |spec: &str| {
            let (base, _) = strip_thinking_suffix(spec);
            if base.is_empty() || base.contains('*') {
                return;
            }
            let model = Model::new(base);
            if !out.contains(&model) {
                out.push(model);
            }
        };

        if cfg.enabled_models.is_empty() {
            for role in &cfg.cycle_order {
                if let Some(spec) = cfg.model_roles.get(role) {
                    push_unique(spec);
                }
            }
            for spec in cfg.model_roles.values() {
                push_unique(spec);
            }
            for role in &cfg.cycle_order {
                if let Some(chain) = cfg.fallback_chains.get(role) {
                    for spec in chain {
                        push_unique(spec);
                    }
                }
            }
            for chain in cfg.fallback_chains.values() {
                for spec in chain {
                    push_unique(spec);
                }
            }
        } else {
            for spec in &cfg.enabled_models {
                push_unique(spec);
            }
        }

        for extra in &self.extra_models {
            push_unique(extra.as_str());
        }

        Ok(out)
    }

    fn role_model(&self, role: &Role) -> Result<Option<Model>, BackendError> {
        let cfg = self.config()?;
        let raw = cfg
            .model_roles
            .get(role.as_str())
            .or_else(|| cfg.model_roles.get("default"));
        Ok(raw.map(|spec| Model::new(strip_thinking_suffix(spec).0)))
    }
}
