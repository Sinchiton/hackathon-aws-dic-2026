//! `POST /chat`: copiloto sobre un análisis firmado.
use std::sync::Arc;
use std::time::Duration;

use vitalgraph_aws_adapter::ChatModel;

use crate::response::CaseResponse;

#[path = "chat_answer.rs"]
mod answer;
#[path = "chat_context.rs"]
mod context;
#[path = "chat_conversation.rs"]
mod conversation;
#[path = "chat_endpoint.rs"]
mod endpoint;
#[path = "chat_limits.rs"]
mod limits;
#[path = "chat_protocol.rs"]
mod protocol;
#[path = "token.rs"]
mod token;
#[path = "chat_v2.rs"]
mod v2;

pub(crate) use endpoint::handle;

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(12);
const SIGNING_KEY_ENV: &str = "VITALGRAPH_SIGNING_KEY";
const MODEL_ID_ENV: &str = "BEDROCK_MODEL_ID";
const MAX_SIGNING_KEY_BYTES: usize = 32;
const DEFAULT_MAX_TOKENS: u32 = 400;

#[derive(Clone)]
pub(crate) struct ChatSettings {
    signing_key: Option<Vec<u8>>,
    model_id: Option<String>,
    max_tokens: u32,
    model: Option<Arc<dyn ChatModel>>,
    limiter: Arc<limits::RateLimiter>,
}

impl Default for ChatSettings {
    fn default() -> Self {
        Self::from_env()
    }
}

impl ChatSettings {
    pub(crate) fn from_env() -> Self {
        let signing_key = std::env::var(SIGNING_KEY_ENV)
            .ok()
            .filter(|key| key.len() >= MAX_SIGNING_KEY_BYTES)
            .map(|key| key.into_bytes());
        let model_id = std::env::var(MODEL_ID_ENV)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let max_tokens = std::env::var("BEDROCK_CHAT_MAX_TOKENS")
            .ok()
            .and_then(|value| value.trim().parse::<u32>().ok())
            .unwrap_or(DEFAULT_MAX_TOKENS)
            .clamp(1, DEFAULT_MAX_TOKENS);
        let model = build_model(signing_key.is_some(), model_id.as_deref(), max_tokens);
        Self {
            signing_key,
            model_id,
            max_tokens,
            model,
            limiter: Arc::new(limits::RateLimiter::new()),
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.signing_key.is_some() && self.model_id.is_some() && self.model.is_some()
    }

    #[cfg(test)]
    pub(super) fn for_test(key: &[u8], model: Arc<dyn ChatModel>) -> Self {
        Self {
            signing_key: Some(key.to_vec()),
            model_id: Some("fake-model".into()),
            max_tokens: DEFAULT_MAX_TOKENS,
            model: Some(model),
            limiter: Arc::new(limits::RateLimiter::new()),
        }
    }

    #[cfg(test)]
    pub(super) fn disabled_for_test() -> Self {
        Self {
            signing_key: None,
            model_id: None,
            max_tokens: DEFAULT_MAX_TOKENS,
            model: None,
            limiter: Arc::new(limits::RateLimiter::new()),
        }
    }
}

fn build_model(
    has_key: bool,
    model_id: Option<&str>,
    max_tokens: u32,
) -> Option<Arc<dyn ChatModel>> {
    if !has_key || model_id.is_none() {
        return None;
    }
    #[cfg(feature = "aws")]
    {
        vitalgraph_aws_adapter::BedrockChatModel::from_env(model_id.unwrap_or_default(), max_tokens)
            .ok()
            .map(|model| Arc::new(model) as Arc<dyn ChatModel>)
    }
    #[cfg(not(feature = "aws"))]
    {
        let _ = max_tokens;
        None
    }
}

/// Token firmado del análisis; solo se emite cuando el cliente real está listo.
pub(crate) fn issue_token(settings: &ChatSettings, response: &CaseResponse) -> Option<String> {
    if !settings.enabled() {
        return None;
    }
    token::issue(settings.signing_key.as_deref()?, response)
}

fn unix_now() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "chat_token_tests.rs"]
mod token_tests;

#[cfg(test)]
#[path = "chat_v2_tests.rs"]
mod v2_tests;
