//! `POST /chat`: copiloto sobre un análisis firmado.
use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};
use vitalgraph_aws_adapter::ChatModel;

use crate::http::generic_response;
use crate::response::CaseResponse;
use crate::state::AppState;

#[path = "chat_answer.rs"]
mod answer;
#[path = "chat_limits.rs"]
mod limits;
#[path = "chat_protocol.rs"]
mod protocol;
#[path = "token.rs"]
mod token;

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(12);
const MAX_BODY_BYTES: usize = token::MAX_TOKEN_BYTES + 4 * 1024;
const MODEL_CALL_TIMEOUT: Duration = Duration::from_secs(10);
const SIGNING_KEY_ENV: &str = "VITALGRAPH_SIGNING_KEY";
const MODEL_ID_ENV: &str = "BEDROCK_MODEL_ID";
const MAX_SIGNING_KEY_BYTES: usize = 32;
const DEFAULT_MAX_TOKENS: u32 = 400;
const MAX_FOCUS_EVIDENCE_ID_CHARS: usize = 64;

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

pub(crate) async fn handle(request: Request, state: Arc<AppState>) -> Response<Body> {
    if !is_json_content_type(request.headers().get("content-type")) {
        return generic_response(415, "unsupported_media_type");
    }
    let body = match body_bytes(request.body()) {
        Some(body) if body.len() <= MAX_BODY_BYTES => body,
        Some(_) => return generic_response(413, "payload_too_large"),
        None => return generic_response(400, "invalid_request"),
    };
    let request: protocol::ChatRequestBody = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(_) => return generic_response(400, "invalid_request"),
    };
    let question = request.question.trim();
    if question.is_empty() || question.chars().count() > 300 {
        return generic_response(400, "invalid_request");
    }
    let Some(key) = state.chat.signing_key.as_deref() else {
        return unavailable();
    };
    let verified = match token::verify(&request.analysis_token, key, unix_now()) {
        Ok(token) => token,
        Err(_) => return generic_response(401, "invalid_token"),
    };
    if request.focus_evidence_id.as_deref().is_some_and(|id| {
        id.chars().count() > MAX_FOCUS_EVIDENCE_ID_CHARS
            || !verified
                .payload
                .facts
                .evidence
                .iter()
                .any(|fact| fact.id == id)
    }) {
        return generic_response(400, "invalid_request");
    }
    if !state.chat.enabled() || !state.chat.limiter.try_acquire() {
        return if state.chat.enabled() {
            generic_response(429, "throttled")
        } else {
            unavailable()
        };
    }
    let Some(model) = state.chat.model.clone() else {
        return unavailable();
    };
    let prompt = protocol::prompt_for(
        &verified.payload.facts,
        question,
        request.focus_evidence_id.as_deref(),
        state.chat.max_tokens,
    );
    let result = tokio::time::timeout(
        MODEL_CALL_TIMEOUT,
        tokio::task::spawn_blocking(move || model.complete(&prompt)),
    )
    .await;
    let raw = match result {
        Ok(Ok(Ok(raw))) => raw,
        _ => return unavailable(),
    };
    let parsed = answer::extract_json_object(&raw)
        .and_then(|json| serde_json::from_str::<protocol::ModelAnswer>(json).ok());
    let Some(answer) = parsed else {
        return unavailable();
    };
    match answer::validate(answer, &verified.payload.facts) {
        Some(response) => crate::http::json_response(200, &response),
        None => unavailable(),
    }
}

fn is_json_content_type(value: Option<&lambda_http::http::HeaderValue>) -> bool {
    value
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim)
        == Some("application/json")
}

fn body_bytes(body: &Body) -> Option<Vec<u8>> {
    match body {
        Body::Empty => Some(Vec::new()),
        Body::Text(text) => Some(text.as_bytes().to_vec()),
        Body::Binary(bytes) => Some(bytes.clone()),
        _ => None,
    }
}

fn unavailable() -> Response<Body> {
    generic_response(503, "chat_unavailable")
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
