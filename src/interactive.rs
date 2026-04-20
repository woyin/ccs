use std::{
    collections::VecDeque,
    env,
    io::{self, Write},
};

use anyhow::{Result, bail};

use crate::{
    schema::{BaseUrlEntry, IndexConfig, KeyEntry, ModelMap, ProfileConfig, ProfileEnv},
    store,
};

pub fn build_from_index_or_prompt() -> Result<ProfileConfig> {
    let mut input = Input::new();
    match store::load_index()? {
        Some(index) => build_from_index(&index, &mut input),
        None => prompt_full_profile_with_input(&mut input),
    }
}

pub fn prompt_full_profile() -> Result<ProfileConfig> {
    let mut input = Input::new();
    prompt_full_profile_with_input(&mut input)
}

pub fn prompt_new_provider() -> Result<NewProviderOutput> {
    let mut input = Input::new();
    let provider_name = input.next_required("provider name")?;
    let base_url = input.next_required("provider url")?;
    let model_source = input.next_required("model source")?;

    let (haiku, opus, sonnet, default) = if model_source == "skip" {
        (
            input.next_required("ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            input.next_required("ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            input.next_required("ANTHROPIC_DEFAULT_SONNET_MODEL")?,
            input.next_required("default model")?,
        )
    } else if model_source == "fetch" {
        let _ = fetch_model_catalog(&base_url);
        (
            input.next_required("ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            input.next_required("ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            input.next_required("ANTHROPIC_DEFAULT_SONNET_MODEL")?,
            input.next_required("default model")?,
        )
    } else {
        bail!("unknown model source `{model_source}`");
    };

    let key_name = input.next_required("key name")?;
    let token = input.next_required("token")?;
    let generate_profile = input.next_required("generate profile")?;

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
        let profile_name = input.next_required("profile name")?;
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

fn prompt_full_profile_with_input(input: &mut Input) -> Result<ProfileConfig> {
    Ok(ProfileConfig {
        env: ProfileEnv {
            anthropic_auth_token: input.next_required("ANTHROPIC_AUTH_TOKEN")?,
            anthropic_base_url: input.next_required("ANTHROPIC_BASE_URL")?,
            anthropic_default_haiku_model: input.next_required("ANTHROPIC_DEFAULT_HAIKU_MODEL")?,
            anthropic_default_opus_model: input.next_required("ANTHROPIC_DEFAULT_OPUS_MODEL")?,
            anthropic_default_sonnet_model: input
                .next_required("ANTHROPIC_DEFAULT_SONNET_MODEL")?,
        },
        model: input.next_required("model")?,
    })
}

fn build_from_index(index: &IndexConfig, input: &mut Input) -> Result<ProfileConfig> {
    let base_url = choose_base_url(index, input)?;
    let key = choose_key(base_url, input)?;
    let resolved_url = match &base_url.url {
        Some(url) => url.clone(),
        None => input.next_required("ANTHROPIC_BASE_URL")?,
    };
    let token = match &key.token {
        Some(token) => token.clone(),
        None => input.next_required("ANTHROPIC_AUTH_TOKEN")?,
    };
    let models = resolve_models(&key.models, input)?;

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
    input: &mut Input,
) -> Result<&'a crate::schema::BaseUrlEntry> {
    if index.base_urls.is_empty() {
        bail!("index.json contains no base_urls");
    }
    if index.base_urls.len() == 1 {
        return Ok(&index.base_urls[0]);
    }
    let idx = input
        .next_required("base_url selection")?
        .parse::<usize>()?;
    index
        .base_urls
        .get(idx)
        .ok_or_else(|| anyhow::anyhow!("invalid base_url selection"))
}

fn choose_key<'a>(
    base_url: &'a crate::schema::BaseUrlEntry,
    input: &mut Input,
) -> Result<&'a crate::schema::KeyEntry> {
    if base_url.keys.is_empty() {
        bail!("selected base_url contains no keys");
    }
    if base_url.keys.len() == 1 {
        return Ok(&base_url.keys[0]);
    }
    let idx = input.next_required("key selection")?.parse::<usize>()?;
    base_url
        .keys
        .get(idx)
        .ok_or_else(|| anyhow::anyhow!("invalid key selection"))
}

fn resolve_models(models: &ModelMap, input: &mut Input) -> Result<ResolvedModels> {
    let haiku = if models.haiku.is_empty() {
        input.next_required("ANTHROPIC_DEFAULT_HAIKU_MODEL")?
    } else {
        models.haiku.clone()
    };
    let opus = if models.opus.is_empty() {
        input.next_required("ANTHROPIC_DEFAULT_OPUS_MODEL")?
    } else {
        models.opus.clone()
    };
    let sonnet = if models.sonnet.is_empty() {
        input.next_required("ANTHROPIC_DEFAULT_SONNET_MODEL")?
    } else {
        models.sonnet.clone()
    };

    let default_choice = if models.default.is_empty() {
        "sonnet".to_string()
    } else {
        models.default.clone()
    };

    let selected = match input.next_optional("model")? {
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

struct Input {
    answers: VecDeque<String>,
    mode: InputMode,
}

enum InputMode {
    Test,
    Stdin,
}

impl Input {
    fn new() -> Self {
        match env::var("CCS_TEST_ANSWERS") {
            Ok(value) => Self {
                answers: value
                    .split('|')
                    .filter(|item| !item.is_empty())
                    .map(ToOwned::to_owned)
                    .collect(),
                mode: InputMode::Test,
            },
            Err(_) => Self {
                answers: VecDeque::new(),
                mode: InputMode::Stdin,
            },
        }
    }

    fn next_required(&mut self, field: &str) -> Result<String> {
        if let Some(value) = self.answers.pop_front() {
            return Ok(value);
        }
        match self.mode {
            InputMode::Test => bail!("missing test answer for {field}"),
            InputMode::Stdin => read_prompt(field, false)?
                .ok_or_else(|| anyhow::anyhow!("missing input for {field}")),
        }
    }

    fn next_optional(&mut self, field: &str) -> Result<Option<String>> {
        if let Some(value) = self.answers.pop_front() {
            return Ok(Some(value));
        }
        match self.mode {
            InputMode::Test => Ok(None),
            InputMode::Stdin => read_prompt(field, true),
        }
    }
}

fn read_prompt(field: &str, optional: bool) -> Result<Option<String>> {
    let suffix = if optional { " (optional)" } else { "" };
    print!("{field}{suffix}: ");
    io::stdout().flush()?;

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line)?;
    if bytes == 0 {
        return Ok(None);
    }

    Ok(Some(line.trim().to_string()))
}
