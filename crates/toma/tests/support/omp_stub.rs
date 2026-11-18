//! Shared helper for spawning the stub `omp` script in integration tests.

use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use tempfile::TempDir;
use toma_core::selection::Model;

use toma::backend::omp_json::OmpJson;
use toma::config::Config;

/// Write fixture JSON files and an executable wrapper pointing at `tests/stub/omp`.
///
/// # Panics
///
/// Panics if writing fixtures or the wrapper script fails.
pub fn build_stub_omp(
    dir: &TempDir,
    cycle_order: &str,
    enabled_models: &str,
    model_roles: &str,
    fallback_chains: &str,
    extra_models: Vec<Model>,
    extra_env: &[(&str, String)],
) -> OmpJson {
    let entries = [
        ("cycleOrder", "array", cycle_order),
        ("enabledModels", "array", enabled_models),
        ("modelRoles", "record", model_roles),
        ("retry.fallbackChains", "record", fallback_chains),
    ];
    for (key, kind, value) in entries {
        let body = format!(r#"{{"key":"{key}","value":{value},"type":"{kind}"}}"#);
        if let Err(err) = fs::write(dir.path().join(format!("{key}.json")), body) {
            panic!("write fixture {key}: {err}");
        }
    }

    let stub = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/stub/omp");
    let wrapper = dir.path().join("omp-wrapper");
    let mut script = format!(
        "#!/usr/bin/env bash\nexport TOMA_STUB_CONFIG_DIR='{}'\n",
        dir.path().display()
    );
    for (k, v) in extra_env {
        let _ = writeln!(script, "export {k}='{v}'");
    }
    let _ = writeln!(script, "exec '{}' \"$@\"", stub.display());

    if let Err(err) = fs::write(&wrapper, script) {
        panic!("write wrapper: {err}");
    }
    let mut perms = match fs::metadata(&wrapper) {
        Ok(m) => m.permissions(),
        Err(err) => panic!("metadata: {err}"),
    };
    perms.set_mode(0o755);
    if let Err(err) = fs::set_permissions(&wrapper, perms) {
        panic!("chmod wrapper: {err}");
    }
    OmpJson::new(wrapper, extra_models, Config::default().thinking)
}
