use std::{fs, path::Path};

use ccs::schema::ProfileConfig;
use ccs::writer::{OverwriteMode, write_local_settings};
use tempfile::tempdir;

fn sample_profile(model: &str) -> ProfileConfig {
    serde_json::from_str(&format!(
        r#"{{
  "env": {{
    "ANTHROPIC_AUTH_TOKEN": "token-{model}",
    "ANTHROPIC_BASE_URL": "https://example.com/{model}",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL": "haiku-{model}",
    "ANTHROPIC_DEFAULT_OPUS_MODEL": "opus-{model}",
    "ANTHROPIC_DEFAULT_SONNET_MODEL": "sonnet-{model}"
  }},
  "model": "{model}"
}}"#
    ))
    .unwrap()
}

#[test]
fn creates_target_file_when_directory_is_absent() {
    let workspace = tempdir().unwrap();
    let path = workspace.path().join(".claude").join("settings.local.json");

    write_local_settings(
        workspace.path(),
        &sample_profile("demo"),
        OverwriteMode::Force,
    )
    .unwrap();

    assert!(path.exists());
}

#[test]
fn keeps_existing_file_when_overwrite_is_denied() {
    let workspace = tempdir().unwrap();
    let path = prepare_existing_file(workspace.path(), "original");

    write_local_settings(
        workspace.path(),
        &sample_profile("new"),
        OverwriteMode::Deny,
    )
    .unwrap();

    let current = fs::read_to_string(path).unwrap();
    assert!(current.contains("original"));
}

#[test]
fn overwrites_existing_file_when_forced() {
    let workspace = tempdir().unwrap();
    let path = prepare_existing_file(workspace.path(), "original");

    write_local_settings(
        workspace.path(),
        &sample_profile("new"),
        OverwriteMode::Force,
    )
    .unwrap();

    let current = fs::read_to_string(path).unwrap();
    assert!(current.contains("new"));
    assert!(!current.contains("original"));
}

fn prepare_existing_file(workspace: &Path, model: &str) -> std::path::PathBuf {
    let path = workspace.join(".claude").join("settings.local.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let body = serde_json::to_string_pretty(&sample_profile(model)).unwrap();
    fs::write(&path, format!("{body}\n")).unwrap();
    path
}
