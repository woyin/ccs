use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileConfig {
    pub env: ProfileEnv,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileEnv {
    #[serde(rename = "ANTHROPIC_AUTH_TOKEN")]
    pub anthropic_auth_token: String,
    #[serde(rename = "ANTHROPIC_BASE_URL")]
    pub anthropic_base_url: String,
    #[serde(rename = "ANTHROPIC_DEFAULT_HAIKU_MODEL")]
    pub anthropic_default_haiku_model: String,
    #[serde(rename = "ANTHROPIC_DEFAULT_OPUS_MODEL")]
    pub anthropic_default_opus_model: String,
    #[serde(rename = "ANTHROPIC_DEFAULT_SONNET_MODEL")]
    pub anthropic_default_sonnet_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexConfig {
    #[serde(default)]
    pub base_urls: Vec<BaseUrlEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BaseUrlEntry {
    pub name: String,
    pub url: Option<String>,
    #[serde(default)]
    pub keys: Vec<KeyEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeyEntry {
    pub name: String,
    pub token: Option<String>,
    pub models: ModelMap,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelMap {
    #[serde(default)]
    pub haiku: String,
    #[serde(default)]
    pub opus: String,
    #[serde(default)]
    pub sonnet: String,
    #[serde(default)]
    pub default: String,
}
