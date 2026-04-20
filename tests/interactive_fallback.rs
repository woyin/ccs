use std::{fs, path::Path};

use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn no_arg_uses_index_json_to_build_output() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();
    fs::write(config_dir.path().join("index.json"), sample_index_json()).unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env("CCS_TEST_ANSWERS", "opus");
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-work"));
    assert!(written.contains("https://example.com"));
    assert!(written.contains("claude-opus-4-7"));
}

#[test]
fn missing_index_falls_back_to_manual_input() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "token-manual|https://manual.example|haiku-manual|opus-manual|sonnet-manual|sonnet-manual",
    );
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-manual"));
    assert!(written.contains("https://manual.example"));
    assert!(written.contains("sonnet-manual"));
}

#[test]
fn partial_index_only_prompts_for_missing_fields() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();
    fs::write(config_dir.path().join("index.json"), partial_index_json()).unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env("CCS_TEST_ANSWERS", "https://manual.example|opus-manual");
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-work"));
    assert!(written.contains("https://manual.example"));
    assert!(written.contains("opus-manual"));
}

#[test]
fn raw_collects_all_fields_and_writes_output() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.arg("raw");
    cmd.env(
        "CCS_TEST_ANSWERS",
        "token-raw|https://raw.example|haiku-raw|opus-raw|sonnet-raw|opus-raw",
    );
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-raw"));
    assert!(written.contains("https://raw.example"));
    assert!(written.contains("opus-raw"));
    assert!(!config_dir.path().join("raw.json").exists());
}

#[test]
fn missing_index_can_read_manual_input_from_stdin() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.write_stdin(
        "token-stdin\nhttps://stdin.example\nhaiku-stdin\nopus-stdin\nsonnet-stdin\nopus-stdin\n",
    );
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-stdin"));
    assert!(written.contains("https://stdin.example"));
    assert!(written.contains("opus-stdin"));
}

#[test]
fn raw_can_read_manual_input_from_stdin() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.arg("raw");
    cmd.write_stdin(
        "token-stdin-raw\nhttps://stdin-raw.example\nhaiku-stdin-raw\nopus-stdin-raw\nsonnet-stdin-raw\nsonnet-stdin-raw\n",
    );
    cmd.assert().success();

    let written = fs::read_to_string(target_path(workspace.path())).unwrap();
    assert!(written.contains("token-stdin-raw"));
    assert!(written.contains("https://stdin-raw.example"));
    assert!(written.contains("sonnet-stdin-raw"));
}

fn target_path(workspace: &Path) -> std::path::PathBuf {
    workspace.join(".claude").join("settings.local.json")
}

fn sample_index_json() -> &'static str {
    r#"{
  "base_urls": [
    {
      "name": "work",
      "url": "https://example.com",
      "keys": [
        {
          "name": "primary",
          "token": "token-work",
          "models": {
            "haiku": "claude-haiku-4-5-20251001",
            "opus": "claude-opus-4-7",
            "sonnet": "claude-sonnet-4-6",
            "default": "sonnet"
          }
        }
      ]
    }
  ]
}"#
}

fn partial_index_json() -> &'static str {
    r#"{
  "base_urls": [
    {
      "name": "work",
      "keys": [
        {
          "name": "primary",
          "token": "token-work",
          "models": {
            "haiku": "claude-haiku-4-5-20251001",
            "opus": "",
            "sonnet": "claude-sonnet-4-6",
            "default": "opus"
          }
        }
      ]
    }
  ]
}"#
}
