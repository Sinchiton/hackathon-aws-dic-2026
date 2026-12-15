//! Entrada HTTP, validación de sesión y ejecución del copiloto.
use std::sync::Arc;
use std::time::{Duration, Instant};

use lambda_http::{Body, Request, Response};

use crate::http::generic_response;
use crate::state::AppState;

use super::{answer, conversation, protocol, token, unix_now, v2};

const LEGACY_MAX_BODY_BYTES: usize = token::MAX_TOKEN_BYTES + 4 * 1024;
const MAX_BODY_BYTES: usize = 32 * 1024;
const MAX_QUESTION_CHARS: usize = 2_000;
const MODEL_CALL_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_FOCUS_EVIDENCE_ID_CHARS: usize = 64;

pub(crate) async fn handle(request: Request, state: Arc<AppState>) -> Response<Body> {
    let started = Instant::now();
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
        Err(_) if body.len() > LEGACY_MAX_BODY_BYTES => {
            return generic_response(413, "payload_too_large")
        }
        Err(_) => return generic_response(400, "invalid_request"),
    };
    let version_two = request.explain_level.is_some();
    if !version_two && body.len() > LEGACY_MAX_BODY_BYTES {
        return generic_response(413, "payload_too_large");
    }
    if request.focus_interval.is_some() || (!version_two && request.conversation_token.is_some()) {
        return generic_response(400, "invalid_request");
    }
    let question = request.question.trim();
    if question.is_empty() {
        return generic_response(400, "invalid_request");
    }
    let too_long = if version_two {
        request.question.chars().count() > MAX_QUESTION_CHARS
    } else {
        question.chars().count() > 300
    };
    if too_long {
        return generic_response(
            400,
            if version_two {
                "question_too_long"
            } else {
                "invalid_request"
            },
        );
    }
    let Some(key) = state.chat.signing_key.as_deref() else {
        return unavailable();
    };
    let now = unix_now();
    let verified = match token::verify(&request.analysis_token, key, now) {
        Ok(token) => token,
        Err(token::TokenError::Expired) if version_two => {
            return generic_response(401, "token_expired")
        }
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
    let conversation = if version_two {
        match conversation::Conversation::from_request(
            key,
            request.conversation_token.as_deref(),
            &verified.payload,
            now,
        ) {
            Ok(conversation) => Some(conversation),
            Err(token::TokenError::Expired) => {
                return generic_response(401, "conversation_expired")
            }
            Err(token::TokenError::Invalid) => {
                return generic_response(401, "invalid_conversation_token")
            }
        }
    } else {
        None
    };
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
    let refused = version_two && answer::refuses_request(question);
    let abstained = version_two && verified.payload.facts.abstention.is_some();
    if refused || abstained {
        let Some(conversation) = conversation else {
            return unavailable();
        };
        let response = v2::deterministic(&verified.payload, refused);
        return version_two_response(v2::make_response(
            key,
            conversation,
            question.into(),
            response,
            if refused { "refused" } else { "abstained" },
            None,
            elapsed_ms(started),
        ));
    }
    let prompt = protocol::prompt_for(
        &verified.payload,
        question,
        request.focus_evidence_id.as_deref(),
        state.chat.max_tokens,
        request.explain_level,
        conversation
            .as_ref()
            .map(|session| session.turns.clone())
            .unwrap_or_default(),
    );
    let result = tokio::time::timeout(
        MODEL_CALL_TIMEOUT,
        tokio::task::spawn_blocking(move || model.complete_with_usage(&prompt)),
    )
    .await;
    let raw = match result {
        Ok(Ok(Ok(raw))) => raw,
        _ => return unavailable(),
    };
    let response = answer::extract_json_object(&raw.text)
        .ok_or("missing_json")
        .and_then(|json| {
            serde_json::from_str::<protocol::ModelAnswer>(json).map_err(|_| "invalid_schema")
        })
        .and_then(|reply| answer::validate(reply, &verified.payload.facts, version_two));
    let response = match response {
        Ok(response) => response,
        Err(reason) => {
            eprintln!(
                "chat_response_rejected reason={reason} input_tokens={} output_tokens={}",
                raw.input_tokens, raw.output_tokens
            );
            return if version_two {
                generic_response(502, "response_rejected")
            } else {
                unavailable()
            };
        }
    };
    if let Some(conversation) = conversation {
        version_two_response(v2::make_response(
            key,
            conversation,
            question.into(),
            response,
            "ok",
            Some(&raw),
            elapsed_ms(started),
        ))
    } else {
        crate::http::json_response(200, &response)
    }
}

fn version_two_response(response: Option<v2::Response>) -> Response<Body> {
    response.map_or_else(unavailable, |response| {
        crate::http::json_response(200, &response)
    })
}

fn elapsed_ms(started: Instant) -> u64 {
    started.elapsed().as_millis().try_into().unwrap_or(u64::MAX)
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
