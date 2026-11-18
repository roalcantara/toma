//! Reading `omp` configuration keys via `omp config get <key> --json`.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::de::DeserializeOwned;
use toma_core::backend::BackendError;

/// Subset of `omp` configuration read once per `toma` run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OmpConfig {
    /// Ordered roles from `cycleOrder`.
    pub cycle_order: Vec<String>,
    /// Explicitly enabled models from `enabledModels`.
    pub enabled_models: Vec<String>,
    /// Mapping of role name to `<provider/model>[:<thinking>]` from `modelRoles`.
    pub model_roles: BTreeMap<String, String>,
    /// Fallback model lists keyed by role or selector from `retry.fallbackChains`.
    pub fallback_chains: BTreeMap<String, Vec<String>>,
}

#[derive(serde::Deserialize)]
struct OmpGetResponse<T> {
    value: T,
}

/// Load `OmpConfig` by running `<program> config get <key> --json` for each required key.
///
/// # Errors
///
/// Returns [`BackendError::Unavailable`] if the executable cannot be spawned, or
/// [`BackendError::Failed`] if `omp` exits non-zero or emits invalid JSON.
pub fn load_omp_config(program: &Path) -> Result<OmpConfig, BackendError> {
    let cycle_order: Vec<String> = get_key(program, "cycleOrder")?;
    let enabled_models: Vec<String> = get_key(program, "enabledModels")?;
    let model_roles: BTreeMap<String, String> = get_key(program, "modelRoles")?;
    let fallback_chains: BTreeMap<String, Vec<String>> = get_key(program, "retry.fallbackChains")?;

    Ok(OmpConfig {
        cycle_order,
        enabled_models,
        model_roles,
        fallback_chains,
    })
}

fn get_key<T: DeserializeOwned>(program: &Path, key: &str) -> Result<T, BackendError> {
    let output = Command::new(program)
        .args(["config", "get", key, "--json"])
        .stdin(Stdio::null())
        .output()
        .map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                BackendError::Unavailable(format!("`{}` not found on PATH", program.display()))
            } else {
                BackendError::Unavailable(format!("failed to run `{}`: {err}", program.display()))
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        let detail = if stderr.is_empty() {
            format!("exit status {}", output.status)
        } else {
            stderr
        };
        return Err(BackendError::Failed(format!("omp config get {key}: {detail}")));
    }

    let parsed: OmpGetResponse<T> = serde_json::from_slice(&output.stdout)
        .map_err(|err| BackendError::Failed(format!("invalid omp JSON for `{key}`: {err}")))?;
    Ok(parsed.value)
}

/// Strip a known thinking suffix (e.g. `:off`, `:minimal`, `:low`, `:medium`, `:high`, `:xhigh`,
/// `:max`, `:inherit`) from a model spec.
#[must_use]
pub fn strip_thinking_suffix(spec: &str) -> (&str, Option<&str>) {
    if let Some((base, suffix)) = spec.rsplit_once(':')
        && is_thinking_suffix(suffix)
    {
        return (base, Some(suffix));
    }
    (spec, None)
}

fn is_thinking_suffix(s: &str) -> bool {
    matches!(
        s,
        "off" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max" | "inherit"
    )
}
