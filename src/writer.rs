use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};

use crate::schema::ProfileConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwriteMode {
    Deny,
    Force,
}

pub fn local_settings_path(workspace: &Path) -> PathBuf {
    workspace.join(".claude").join("settings.local.json")
}

pub fn read_local_settings(workspace: &Path) -> Result<String> {
    let path = local_settings_path(workspace);
    if !path.exists() {
        bail!("current project has no .claude/settings.local.json");
    }
    fs::read_to_string(&path).with_context(|| format!("failed to read {}", path.display()))
}

pub fn write_local_settings(
    workspace: &Path,
    profile: &ProfileConfig,
    overwrite_mode: OverwriteMode,
) -> Result<PathBuf> {
    let path = local_settings_path(workspace);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }

    if path.exists() && matches!(overwrite_mode, OverwriteMode::Deny) {
        return Ok(path);
    }

    let body = serde_json::to_string_pretty(profile).context("failed to serialize profile")?;
    fs::write(&path, format!("{body}\n"))
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(path)
}
