use std::fs;

use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn np_is_parsed_as_real_subcommand() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-a|https://provider.example|skip|haiku-a|opus-a|sonnet-a|sonnet|key-a|token-a|no",
    );
    cmd.args(["np"]);
    cmd.assert().success();

    let index = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert!(index.contains("provider-a"));
    assert!(!index.contains("profile `np` not found"));
}

#[test]
fn creates_index_json_from_scratch() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-b|https://provider-b.example|skip|haiku-b|opus-b|sonnet-b|opus|key-b|token-b|no",
    );
    cmd.args(["np"]);
    cmd.assert().success();

    let index = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert!(index.contains("provider-b"));
    assert!(index.contains("https://provider-b.example"));
    assert!(index.contains("token-b"));
}

#[test]
fn np_can_read_provider_input_from_stdin() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.args(["np"]);
    cmd.write_stdin(
        "provider-stdin\nhttps://provider-stdin.example\nskip\nhaiku-stdin\nopus-stdin\nsonnet-stdin\nsonnet\nkey-stdin\ntoken-stdin\nno\n",
    );
    cmd.assert().success();

    let index = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert!(index.contains("provider-stdin"));
    assert!(index.contains("https://provider-stdin.example"));
    assert!(index.contains("token-stdin"));
}

#[test]
fn declines_profile_generation_when_answer_is_no() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-no-profile|https://provider.example|skip|haiku-a|opus-a|sonnet-a|sonnet|key-a|token-a|no",
    );
    cmd.args(["np"]);
    cmd.assert().success();

    assert!(!config_dir.path().join("provider-no-profile.json").exists());
}

#[test]
fn generates_profile_when_requested() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-profile|https://provider.example|skip|haiku-p|opus-p|sonnet-p|opus|key-p|token-p|yes|profile-p",
    );
    cmd.args(["np"]);
    cmd.assert().success();

    let profile = fs::read_to_string(config_dir.path().join("profile-p.json")).unwrap();
    assert!(profile.contains("token-p"));
    assert!(profile.contains("https://provider.example"));
    assert!(profile.contains("opus-p"));
}

#[test]
fn fails_when_provider_name_already_exists() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();
    fs::write(
        config_dir.path().join("index.json"),
        r#"{
  "base_urls": [
    {
      "name": "provider-c",
      "url": "https://old.example",
      "keys": [
        {
          "name": "old-key",
          "token": "old-token",
          "models": {
            "haiku": "old-haiku",
            "opus": "old-opus",
            "sonnet": "old-sonnet",
            "default": "sonnet"
          }
        }
      ]
    }
  ]
}"#,
    )
    .unwrap();

    let original = fs::read_to_string(config_dir.path().join("index.json")).unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-c|https://new.example|skip|haiku-new|opus-new|sonnet-new|sonnet|key-new|token-new|no",
    );
    cmd.args(["np"]);
    cmd.assert().failure();

    let current = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert_eq!(current, original);
}

#[test]
fn fetch_failure_falls_back_to_manual_models() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-fetch-fallback|https://provider.example/|fetch|haiku-f|opus-f|sonnet-f|haiku|key-f|token-f|no",
    );
    cmd.args(["np"]);
    cmd.assert().success();

    let index = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert!(index.contains("provider-fetch-fallback"));
    assert!(index.contains("haiku-f"));
    assert!(index.contains("https://provider.example/"));
}

#[test]
fn fetch_success_uses_supplied_model_catalog() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-fetch-ok|https://provider.example|fetch|haiku-r|opus-r|sonnet-r|opus|key-r|token-r|no",
    );
    cmd.env(
        "CCS_TEST_MODELS_JSON",
        r#"{\"data\":[{\"id\":\"haiku-r\"},{\"id\":\"opus-r\"},{\"id\":\"sonnet-r\"}]}"#,
    );
    cmd.args(["np"]);
    cmd.assert().success();

    let index = fs::read_to_string(config_dir.path().join("index.json")).unwrap();
    assert!(index.contains("provider-fetch-ok"));
    assert!(index.contains("haiku-r"));
    assert!(index.contains("opus-r"));
    assert!(index.contains("sonnet-r"));
}

#[test]
fn fails_to_overwrite_existing_profile_without_force() {
    let workspace = tempdir().unwrap();
    let config_dir = tempdir().unwrap();
    fs::write(config_dir.path().join("profile-q.json"), "original").unwrap();

    let mut cmd = Command::cargo_bin("ccs").unwrap();
    cmd.current_dir(workspace.path());
    cmd.env("CCS_CONFIG_DIR", config_dir.path());
    cmd.env(
        "CCS_TEST_ANSWERS",
        "provider-q|https://provider.example|skip|haiku-q|opus-q|sonnet-q|sonnet|key-q|token-q|yes|profile-q",
    );
    cmd.args(["np"]);
    cmd.assert().failure();

    let profile = fs::read_to_string(config_dir.path().join("profile-q.json")).unwrap();
    assert_eq!(profile, "original");
}
