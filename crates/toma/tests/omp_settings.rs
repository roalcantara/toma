//! Integration tests for `omp-json` settings reading and role overlay generation.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use tempfile::TempDir;
use toma_core::backend::{BackendError, BackendSettings};
use toma_core::selection::{Model, Role};

use toma::backend::omp_json::OmpJson;
use toma::backend::omp_json::overlay::{overlay_yaml, thinking_level};
use toma::config::Config;

fn stub_omp(
    dir: &TempDir,
    cycle_order: &str,
    enabled_models: &str,
    model_roles: &str,
    fallback_chains: &str,
    extra_models: Vec<Model>,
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
    let script = format!(
        "#!/usr/bin/env bash\nexport TOMA_STUB_CONFIG_DIR='{}'\nexec '{}' \"$@\"\n",
        dir.path().display(),
        stub.display()
    );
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
    OmpJson::new(wrapper, extra_models, default_thinking())
}

fn default_thinking() -> BTreeMap<String, String> {
    Config::default().thinking
}

#[test]
fn roles_follow_cycle_order() {
    let dir = TempDir::new().expect("temp dir");
    let omp = stub_omp(&dir, r#"["smol","default","slow"]"#, "[]", "{}", "{}", vec![]);
    assert_eq!(
        omp.roles().expect("roles"),
        vec![Role::new("smol"), Role::new("default"), Role::new("slow")]
    );
}

#[test]
fn models_prefer_enabled_models() {
    let dir = TempDir::new().expect("temp dir");
    let extra = vec![Model::new("openai/gpt-5"), Model::new("anthropic/claude-haiku")];
    let omp = stub_omp(
        &dir,
        r#"["smol","default","slow"]"#,
        r#"["deepseek/v4-flash:off","openai/gpt-5"]"#,
        r#"{"default":"ignored/model:high"}"#,
        "{}",
        extra,
    );
    assert_eq!(
        omp.models().expect("models"),
        vec![
            Model::new("deepseek/v4-flash"),
            Model::new("openai/gpt-5"),
            Model::new("anthropic/claude-haiku"),
        ]
    );
}

#[test]
fn models_fall_back_to_roles_and_chains_without_suffixes() {
    let dir = TempDir::new().expect("temp dir");
    let omp = stub_omp(
        &dir,
        r#"["smol","default","slow"]"#,
        "[]",
        r#"{"default":"github-copilot/mai-code-1.1-flash:high"}"#,
        r#"{"default":["github-copilot/mai-code-1.1-flash:low","openai/gpt-5:medium","google/*"]}"#,
        vec![],
    );
    assert_eq!(
        omp.models().expect("models"),
        vec![
            Model::new("github-copilot/mai-code-1.1-flash"),
            Model::new("openai/gpt-5"),
        ]
    );
}

#[test]
fn unset_role_uses_default_model() {
    let dir = TempDir::new().expect("temp dir");
    let omp = stub_omp(
        &dir,
        r#"["smol","default","slow"]"#,
        "[]",
        r#"{"default":"github-copilot/mai-code-1.1-flash:high"}"#,
        "{}",
        vec![],
    );
    assert_eq!(
        omp.role_model(&Role::new("smol")).expect("role_model"),
        Some(Model::new("github-copilot/mai-code-1.1-flash"))
    );
}

#[test]
fn thinking_level_precedence() {
    let defaults = default_thinking();
    let smol_default = defaults.get("smol").map(String::as_str);
    let default_default = defaults.get("default").map(String::as_str);
    let slow_default = defaults.get("slow").map(String::as_str);

    assert_eq!(
        thinking_level("openai/gpt-5:low", Some("openai/gpt-5:high"), smol_default),
        Some("low".to_owned())
    );
    assert_eq!(
        thinking_level("openai/gpt-5", Some("openai/gpt-5:medium"), smol_default),
        Some("medium".to_owned())
    );
    assert_eq!(
        thinking_level("openai/gpt-5", None, smol_default),
        Some("off".to_owned())
    );
    assert_eq!(
        thinking_level("openai/gpt-5", None, slow_default),
        Some("high".to_owned())
    );
    assert_eq!(thinking_level("openai/gpt-5", None, default_default), None);
    assert_eq!(
        thinking_level("openai/gpt-5:inherit", Some("openai/gpt-5:high"), slow_default),
        None
    );
}

#[test]
fn overlay_sets_role_model_and_level() {
    let yaml = overlay_yaml(&Role::new("smol"), &Model::new("deepseek/v4-flash"), Some("off"));
    assert!(yaml.contains("modelRoles:"), "missing modelRoles: {yaml}");
    assert!(
        yaml.contains("smol: \"deepseek/v4-flash:off\""),
        "unexpected overlay YAML: {yaml}"
    );

    let inherited = overlay_yaml(&Role::new("default"), &Model::new("openai/gpt-5"), None);
    assert!(
        inherited.contains("default: \"openai/gpt-5\""),
        "unexpected inherited overlay YAML: {inherited}"
    );
}

#[test]
fn missing_omp_is_a_backend_error() {
    let omp = OmpJson::new(
        PathBuf::from("/nonexistent/path/to/omp-binary"),
        vec![],
        default_thinking(),
    );
    let err = omp.roles().expect_err("missing omp must error");
    assert!(
        matches!(err, BackendError::Unavailable(_)),
        "expected BackendError::Unavailable, got {err:?}"
    );
}
