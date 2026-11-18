//! Integration tests for `omp-json` settings reading and role overlay generation.

#[path = "support/omp_stub.rs"]
mod omp_stub;

use std::path::PathBuf;

use tempfile::TempDir;
use toma_core::backend::{BackendError, BackendSettings};
use toma_core::selection::{Model, Role};

use toma::backend::omp_json::OmpJson;
use toma::backend::omp_json::overlay::{overlay_yaml, thinking_level};
use toma::config::Config;

const ROLES_JSON: &str = r#"["smol","default","slow"]"#;
const DEFAULT_ROLE_MODEL_JSON: &str = r#"{"default":"github-copilot/mai-code-1.1-flash:high"}"#;

#[test]
fn roles_follow_cycle_order() {
    let dir = TempDir::new().expect("temp dir");
    let omp = omp_stub::build_stub_omp(&dir, ROLES_JSON, "[]", "{}", "{}", vec![], &[]);
    assert_eq!(
        omp.roles().expect("roles"),
        vec![Role::new("smol"), Role::new("default"), Role::new("slow")]
    );
}

#[test]
fn models_prefer_enabled_models() {
    let dir = TempDir::new().expect("temp dir");
    let extra = vec![Model::new("openai/gpt-5"), Model::new("anthropic/claude-haiku")];
    let omp = omp_stub::build_stub_omp(
        &dir,
        ROLES_JSON,
        r#"["deepseek/v4-flash:off","openai/gpt-5"]"#,
        r#"{"default":"ignored/model:high"}"#,
        "{}",
        extra,
        &[],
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
    let chains = r#"{"default":["github-copilot/mai-code-1.1-flash:low","openai/gpt-5:medium","google/*"]}"#;
    let omp = omp_stub::build_stub_omp(&dir, ROLES_JSON, "[]", DEFAULT_ROLE_MODEL_JSON, chains, vec![], &[]);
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
    let omp = omp_stub::build_stub_omp(&dir, ROLES_JSON, "[]", DEFAULT_ROLE_MODEL_JSON, "{}", vec![], &[]);
    assert_eq!(
        omp.role_model(&Role::new("smol")).expect("role_model"),
        Some(Model::new("github-copilot/mai-code-1.1-flash"))
    );
}

#[test]
fn thinking_level_precedence() {
    let defaults = Config::default().thinking;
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
        Config::default().thinking,
    );
    let err = omp.roles().expect_err("missing omp must error");
    assert!(
        matches!(err, BackendError::Unavailable(_)),
        "expected BackendError::Unavailable, got {err:?}"
    );
}
