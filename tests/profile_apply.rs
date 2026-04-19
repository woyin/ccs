use std::{fs, path::Path};

use assert_cmd::Command;
use tempfile::tempdir;

const PROFILE_JSON: &str = r#"{
  "env": {
    "ANTHROPIC_AUTH_TOKEN": "token-demo",
    "ANTHROPIC_BASE_URL": "https://example.com",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL": "haiku-demo",
    "ANTHROPIC_DEFAULT_OPUS_MODEL": "opus-demo",
    "ANTHROPIC_DEFAULT_SONNET_MODEL": "sonnet-demo"
  },
  "model": "sonnet-demo"
}"#;

#[test]
fn profile_apply_rejects_unknown_profile() {
    let temp = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(temp.path());
    cmd.arg("missing-profile");
    cmd.assert().failure();
}

#[test]
fn applies_named_profile() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();
    fs::write(config_dir.path().join("demo.json"), PROFILE_JSON).unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.arg("demo");
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert_eq!(normalize_json(&written), normalize_json(PROFILE_JSON));
}

fn target_path(workspace: &Path) -> std::path::PathBuf {
    workspace.join(".claude").join("settings.local.json")
}

fn normalize_json(value: &str) -> String {
    let json: serde_json::Value = serde_json::from_str(value).unwrap();
    serde_json::to_string_pretty(&json).unwrap()
}
