use std::{env, fs, path::PathBuf};

use anyhow::{Context, Result, bail};

use crate::schema::{BaseUrlEntry, IndexConfig, ProfileConfig};

const DEFAULT_PROFILE_JSON: &str = r#"{
  \"env\": {
    \"ANTHROPIC_AUTH_TOKEN\": \"replace-me\",
    \"ANTHROPIC_BASE_URL\": \"https://api.anthropic.com\",
    \"ANTHROPIC_DEFAULT_HAIKU_MODEL\": \"claude-haiku-4-5-20251001\",
    \"ANTHROPIC_DEFAULT_OPUS_MODEL\": \"claude-opus-4-7\",
    \"ANTHROPIC_DEFAULT_SONNET_MODEL\": \"claude-sonnet-4-6\"
  },
  \"model\": \"claude-sonnet-4-6\"
}\n"#;

const DEFAULT_INDEX_JSON: &str = r#"{
  \"base_urls\": [
    {
      \"name\": \"official\",
      \"url\": \"https://api.anthropic.com\",
      \"keys\": [
        {
          \"name\": \"default\",
          \"token\": \"replace-me\",
          \"models\": {
            \"haiku\": \"claude-haiku-4-5-20251001\",
            \"opus\": \"claude-opus-4-7\",
            \"sonnet\": \"claude-sonnet-4-6\",
            \"default\": \"sonnet\"
          }
        }
      ]
    }
  ]
}\n"#;

pub fn config_dir() -> Result<PathBuf> {
    if let Some(value) = env::var_os("CCS_CONFIG_DIR") {
        return Ok(PathBuf::from(value));
    }

    let home = dirs::home_dir().context("failed to resolve home directory")?;
    Ok(home.join(".config").join("ccs"))
}

pub fn load_profile(name: &str) -> Result<ProfileConfig> {
    let path = config_dir()?.join(format!("{name}.json"));
    if !path.exists() {
        bail!("profile `{name}` not found");
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read profile {}", path.display()))?;
    let profile = serde_json::from_str(&content)
        .with_context(|| format!("failed to parse profile {}", path.display()))?;
    Ok(profile)
}

pub fn load_index() -> Result<Option<IndexConfig>> {
    let path = config_dir()?.join("index.json");
    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read index {}", path.display()))?;
    let index = serde_json::from_str(&content)
        .with_context(|| format!("failed to parse index {}", path.display()))?;
    Ok(Some(index))
}

pub fn save_index(index: &IndexConfig) -> Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join("index.json");
    let body = serde_json::to_string_pretty(index).context("failed to serialize index")?;
    fs::write(&path, format!("{body}\n"))
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub fn save_profile(name: &str, profile: &ProfileConfig, force: bool) -> Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join(format!("{name}.json"));
    if path.exists() && !force {
        bail!("profile `{name}` already exists");
    }
    let body = serde_json::to_string_pretty(profile).context("failed to serialize profile")?;
    fs::write(&path, format!("{body}\n"))
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub fn insert_provider(index: &mut IndexConfig, provider: BaseUrlEntry) -> Result<()> {
    if index
        .base_urls
        .iter()
        .any(|entry| entry.name == provider.name)
    {
        bail!("provider `{}` already exists", provider.name);
    }
    index.base_urls.push(provider);
    Ok(())
}

pub fn list_profiles() -> Result<Vec<String>> {
    let mut profiles = Vec::new();
    for entry in fs::read_dir(config_dir()?)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        if path.file_name().and_then(|value| value.to_str()) == Some("index.json") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
            profiles.push(stem.to_string());
        }
    }
    profiles.sort();
    Ok(profiles)
}

pub fn init_examples(force: bool) -> Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;

    write_example(dir.join("index.json"), DEFAULT_INDEX_JSON, force)?;
    write_example(dir.join("default.json"), DEFAULT_PROFILE_JSON, force)?;
    Ok(())
}

fn write_example(path: PathBuf, content: &str, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Ok(());
    }
    fs::write(&path, content).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}
