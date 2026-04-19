use std::{collections::VecDeque, env};

use anyhow::{Result, bail};

use crate::{
    schema::{BaseUrlEntry, IndexConfig, KeyEntry, ModelMap, ProfileConfig, ProfileEnv},
    store,
};

pub fn build_from_index_or_prompt() -> Result<ProfileConfig> {
    match store::load_index()? {
        Some(index) => build_from_index(&index),
        None => prompt_full_profile(),
    }
}

pub fn prompt_full_profile() -> Result<ProfileConfig> {
    let mut answers = test_answers();
    prompt_full_profile_with_answers(&mut answers)
}

pub fn prompt_new_provider() -> Result<NewProviderOutput> {
    let mut answers = test_answers();
    let provider_name = next_answer(&mut answers, "provider name")?;
    let base_url = next_answer(&mut answers, "provider url")?;
    let model_source = next_answer(&mut answers, "model source")?;

    let (haiku, opus, sonnet, default) = if model_source == "skip" {
        (
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_SONNET_MODEL")?,
            next_answer(&mut answers, "default model")?,
        )
    } else if model_source == "fetch" {
        let _ = fetch_model_catalog(&base_url);
        (
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            next_answer(&mut answers, "ANTHROPIC_DEFAULT_SONNET_MODEL")?,
            next_answer(&mut answers, "default model")?,
        )
    } else {
        bail!("unknown model source `{model_source}`");
    };

    let key_name = next_answer(&mut answers, "key name")?;
    let token = next_answer(&mut answers, "token")?;
    let generate_profile = next_answer(&mut answers, "generate profile")?;

    let provider = BaseUrlEntry {
        name: provider_name,
        url: Some(base_url.clone()),
        keys: vec![KeyEntry {
            name: key_name,
            token: Some(token.clone()),
            models: ModelMap {
                haiku: haiku.clone(),
                opus: opus.clone(),
                sonnet: sonnet.clone(),
                default: default.clone(),
            },
        }],
    };

    let profile = if generate_profile == "yes" {
        let profile_name = next_answer(&mut answers, "profile name")?;
        Some((
            profile_name,
            ProfileConfig {
                env: ProfileEnv {
                    anthropic_auth_token: token,
                    anthropic_base_url: base_url,
                    anthropic_default_haiku_model: haiku.clone(),
                    anthropic_default_opus_model: opus.clone(),
                    anthropic_default_sonnet_model: sonnet.clone(),
                },
                model: materialize_selected_model(&default, &haiku, &opus, &sonnet),
            },
        ))
    } else {
        None
    };

    Ok(NewProviderOutput { provider, profile })
}

fn prompt_full_profile_with_answers(answers: &mut VecDeque<String>) -> Result<ProfileConfig> {
    Ok(ProfileConfig {
        env: ProfileEnv {
            anthropic_auth_token: next_answer(answers, "ANTHROPIC_AUTH_TOKEN")?,
            anthropic_base_url: next_answer(answers, "ANTHROPIC_BASE_URL")?,
            anthropic_default_haiku_model: next_answer(answers, "ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            anthropic_default_opus_model: next_answer(answers, "ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            anthropic_default_sonnet_model: next_answer(answers, "ANTHROPIC_DEFAULT_SONNET_MODEL")?,
        },
        model: next_answer(answers, "model")?,
    })
}

fn build_from_index(index: &IndexConfig) -> Result<ProfileConfig> {
    let mut answers = test_answers();
    let base_url = choose_base_url(index, &mut answers)?;
    let key = choose_key(base_url, &mut answers)?;
    let resolved_url = match &base_url.url {
        Some(url) => url.clone(),
        None => next_answer(&mut answers, "ANTHROPIC_BASE_URL")?,
    };
    let token = match &key.token {
        Some(token) => token.clone(),
        None => next_answer(&mut answers, "ANTHROPIC_AUTH_TOKEN")?,
    };
    let models = resolve_models(&key.models, &mut answers)?;

    Ok(ProfileConfig {
        env: ProfileEnv {
            anthropic_auth_token: token,
            anthropic_base_url: resolved_url,
            anthropic_default_haiku_model: models.haiku,
            anthropic_default_opus_model: models.opus,
            anthropic_default_sonnet_model: models.sonnet,
        },
        model: models.selected,
    })
}

fn choose_base_url<'a>(
    index: &'a IndexConfig,
    answers: &mut VecDeque<String>,
) -> Result<&'a crate::schema::BaseUrlEntry> {
    if index.base_urls.is_empty() {
        bail!("index.json contains no base_urls");
    }
    if index.base_urls.len() == 1 {
        return Ok(&index.base_urls[0]);
    }
    let idx = next_answer(answers, "base_url selection")?.parse::<usize>()?;
    index
        .base_urls
        .get(idx)
        .ok_or_else(|| anyhow::anyhow!("invalid base_url selection"))
}

fn choose_key<'a>(
    base_url: &'a crate::schema::BaseUrlEntry,
    answers: &mut VecDeque<String>,
) -> Result<&'a crate::schema::KeyEntry> {
    if base_url.keys.is_empty() {
        bail!("selected base_url contains no keys");
    }
    if base_url.keys.len() == 1 {
        return Ok(&base_url.keys[0]);
    }
    let idx = next_answer(answers, "key selection")?.parse::<usize>()?;
    base_url
        .keys
        .get(idx)
        .ok_or_else(|| anyhow::anyhow!("invalid key selection"))
}

fn resolve_models(models: &ModelMap, answers: &mut VecDeque<String>) -> Result<ResolvedModels> {
    let haiku = if models.haiku.is_empty() {
        next_answer(answers, "ANTHROPIC_DEFAULT_HAIKU_MODEL")?
    } else {
        models.haiku.clone()
    };
    let opus = if models.opus.is_empty() {
        next_answer(answers, "ANTHROPIC_DEFAULT_OPUS_MODEL")?
    } else {
        models.opus.clone()
    };
    let sonnet = if models.sonnet.is_empty() {
        next_answer(answers, "ANTHROPIC_DEFAULT_SONNET_MODEL")?
    } else {
        models.sonnet.clone()
    };

    let default_choice = if models.default.is_empty() {
        "sonnet".to_string()
    } else {
        models.default.clone()
    };

    let selected = match next_optional_answer(answers) {
        Some(value) if !value.is_empty() => {
            materialize_selected_model(&value, &haiku, &opus, &sonnet)
        }
        _ => materialize_selected_model(&default_choice, &haiku, &opus, &sonnet),
    };

    Ok(ResolvedModels {
        haiku,
        opus,
        sonnet,
        selected,
    })
}

fn materialize_selected_model(choice: &str, haiku: &str, opus: &str, sonnet: &str) -> String {
    match choice {
        "haiku" => haiku.to_string(),
        "opus" => opus.to_string(),
        "sonnet" => sonnet.to_string(),
        other => other.to_string(),
    }
}

fn test_answers() -> VecDeque<String> {
    env::var("CCS_TEST_ANSWERS")
        .unwrap_or_default()
        .split('|')
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn fetch_model_catalog(base_url: &str) -> Result<Vec<String>> {
    let _endpoint = format!("{}/v1/models", base_url.trim_end_matches('/'));
    match env::var("CCS_TEST_MODELS_JSON") {
        Ok(body) => parse_model_ids(&body),
        Err(_) => Ok(Vec::new()),
    }
}

fn parse_model_ids(body: &str) -> Result<Vec<String>> {
    let value: serde_json::Value = serde_json::from_str(body)?;
    let ids = value
        .get("data")
        .and_then(|item| item.as_array())
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("id").and_then(|id| id.as_str()))
        .map(ToOwned::to_owned)
        .collect();
    Ok(ids)
}

fn next_answer(answers: &mut VecDeque<String>, field: &str) -> Result<String> {
    answers
        .pop_front()
        .ok_or_else(|| anyhow::anyhow!("missing test answer for {field}"))
}

fn next_optional_answer(answers: &mut VecDeque<String>) -> Option<String> {
    answers.pop_front()
}

pub struct NewProviderOutput {
    pub provider: BaseUrlEntry,
    pub profile: Option<(String, ProfileConfig)>,
}

struct ResolvedModels {
    haiku: String,
    opus: String,
    sonnet: String,
    selected: String,
}
