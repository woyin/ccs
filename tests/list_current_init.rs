use std::fs;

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
fn list_prints_profile_names_without_extension() {
    let config_dir = tempdir().unwrap();
    fs::write(config_dir.path().join("alpha.json"), PROFILE_JSON).unwrap();
    fs::write(config_dir.path().join("beta.json"), PROFILE_JSON).unwrap();
    fs::write(config_dir.path().join("index.json"), "{}").unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.arg("list");
    cmd.assert().success().stdout("alpha\nbeta\n");
}

#[test]
fn current_prints_current_project_config() {
    let workspace = tempdir().unwrap();
    let target = workspace.path().join(".claude").join("settings.local.json");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, format!("{PROFILE_JSON}\n")).unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.arg("current");
    cmd.assert().success().stdout(format!("{PROFILE_JSON}\n"));
}

#[test]
fn init_creates_example_index_and_profile() {
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.arg("init");
    cmd.assert().success();

    let index_path = config_dir.path().join("index.json");
    let profile_path = config_dir.path().join("default.json");
    assert!(index_path.exists());
    assert!(profile_path.exists());

    let index: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(index_path).unwrap()).unwrap();
    let profile: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(profile_path).unwrap()).unwrap();

    assert_eq!(index["base_urls"][0]["name"], "official");
    assert_eq!(
        profile["env"]["ANTHROPIC_BASE_URL"],
        "https://api.anthropic.com"
    );
    assert_eq!(profile["model"], "claude-sonnet-4-6");
}
