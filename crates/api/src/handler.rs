use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};
use thiserror::Error;
use tokio::time::timeout;
use vitalgraph_aws_adapter::{
    fixture_repository, is_allowed_case_id, AdapterError, CaseRepository,
};
use vitalgraph_evidence::{EvidenceEngine, Narrator, TemplateNarrator};
use vitalgraph_model::ModelArtifact;

use crate::response::{CaseResponse, HealthResponse};
use crate::security::{valid_case_id, SecurityConfig};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Error)]
pub enum AppInitError {
    #[error("no se pudieron inicializar las fixtures locales")]
    Adapter(#[from] AdapterError),
    #[error("artefacto sintético inválido")]
    Model(#[from] vitalgraph_model::ModelError),
    #[error("serialización del artefacto sintético inválida")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Clone)]
pub struct AppState {
    repository: Arc<dyn CaseRepository>,
    artifact: ModelArtifact,
    narrator: TemplateNarrator,
    security: SecurityConfig,
}

impl AppState {
    pub fn local() -> Result<Self, AppInitError> {
        Ok(Self {
            repository: Arc::new(fixture_repository()),
            artifact: synthetic_model_artifact()?,
            narrator: TemplateNarrator,
            security: SecurityConfig::from_env(),
        })
    }

    #[cfg(test)]
    fn with_security(security: SecurityConfig) -> Result<Self, AppInitError> {
        let mut state = Self::local()?;
        state.security = security;
        Ok(state)
    }
}

fn synthetic_model_artifact() -> Result<ModelArtifact, AppInitError> {
    let artifact = ModelArtifact::new_with_threshold(
        "synthetic_fixture_v1",
        "synthetic-fixture-rhythm",
        "0.1.0",
        vec!["pnn50".into()],
        "synthetic_rhythm_review",
        vec!["negative_fixture".into(), "positive_fixture".into()],
        vec![0.0],
        vec![1.0],
        vec![8.0],
        0.0,
        0.9, // umbral de ingeniería de la fixture, no clínico
    )?;
    let serialized = serde_json::to_string(&artifact)?;
    Ok(ModelArtifact::from_json(&serialized)?)
}

pub async fn handler(
    request: Request,
    state: Arc<AppState>,
) -> Result<Response<Body>, lambda_http::Error> {
    let origin = request.headers().get("origin").cloned();
    let security = state.security.clone();
    let (mut response, security) = match timeout(REQUEST_TIMEOUT, dispatch(request, state)).await {
        Ok(response) => response,
        Err(_) => (generic_response(500, "internal_error"), security),
    };
    security.apply_headers(&mut response, origin.as_ref());
    Ok(response)
}

async fn dispatch(request: Request, state: Arc<AppState>) -> (Response<Body>, SecurityConfig) {
    let security = state.security.clone();
    if request.method() != lambda_http::http::Method::GET {
        return (method_not_allowed(), security);
    }
    if !matches!(request.body(), Body::Empty) {
        return (generic_response(400, "invalid_request"), security);
    }

    let path = request.uri().path();
    if path == "/health" {
        return (
            json_response(
                200,
                &HealthResponse {
                    status: "ok",
                    disclaimer: crate::DISCLAIMER,
                },
            ),
            security,
        );
    }
    let Some(id) = case_id_from_path(path) else {
        return (not_found(), security);
    };
    if !valid_case_id(id) || !is_allowed_case_id(id) {
        return (not_found(), security);
    }

    match state.repository.get_case(id) {
        Ok(Some(case)) => {
            let engine = EvidenceEngine::default();
            match engine.analyze(&case.signal, case.fs_hz, &state.artifact, case.id.clone()) {
                Ok(report) => {
                    let narrative = state.narrator.narrate(&report);
                    let response =
                        CaseResponse::from_report(report, case.signal.clone(), narrative);
                    (json_response(200, &response), security)
                }
                Err(_) => (generic_response(500, "internal_error"), security),
            }
        }
        Ok(None) => (not_found(), security),
        Err(_) => (generic_response(500, "internal_error"), security),
    }
}

fn case_id_from_path(path: &str) -> Option<&str> {
    path.strip_prefix("/cases/")
        .filter(|id| !id.is_empty() && !id.contains('/'))
}

fn json_response<T: serde::Serialize>(status: u16, value: &T) -> Response<Body> {
    let body =
        serde_json::to_string(value).unwrap_or_else(|_| "{\"error\":\"internal_error\"}".into());
    Response::builder()
        .status(status)
        .body(Body::Text(body))
        .expect("respuesta HTTP válida")
}

fn generic_response(status: u16, code: &'static str) -> Response<Body> {
    json_response(status, &serde_json::json!({ "error": code }))
}

fn not_found() -> Response<Body> {
    generic_response(404, "not_found")
}

fn method_not_allowed() -> Response<Body> {
    let mut response = generic_response(405, "method_not_allowed");
    response
        .headers_mut()
        .insert("allow", lambda_http::http::HeaderValue::from_static("GET"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambda_http::http::Method;

    fn request(method: Method, path: &str) -> Request {
        let mut request = Request::new(Body::Empty);
        *request.method_mut() = method;
        *request.uri_mut() = path.parse().expect("URI válida");
        request
    }

    async fn body_text(response: Response<Body>) -> String {
        match response.into_body() {
            Body::Text(text) => text,
            Body::Binary(bytes) => String::from_utf8(bytes).expect("JSON UTF-8"),
            Body::Empty => String::new(),
            _ => String::new(),
        }
    }

    #[tokio::test]
    async fn valid_case_returns_contract_and_case_signal() {
        let state = Arc::new(AppState::local().expect("local state"));
        let response = handler(request(Method::GET, "/cases/case-irregular"), state)
            .await
            .expect("response");
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        let body = body_text(response).await;
        let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
        assert_eq!(value["exam"]["provenance"], "synthetic_fixture");
        assert!(value["observations"].is_array());
        assert!(value["evidence"].is_array());
        assert!(value["sources"].is_array());
        assert!(value["recommendation"].is_object());
        assert!(value["narrative"].as_str().is_some());
        assert_eq!(value["disclaimer"], crate::DISCLAIMER);
        let signal = value["signal"].as_array().expect("signal array");
        assert!(!signal.is_empty());
        assert_eq!(
            value["exam"]["modality"]["sampling_hz"].as_f64(),
            Some(100.0)
        );
    }

    #[tokio::test]
    async fn unknown_and_invalid_ids_are_the_same_generic_not_found() {
        let state = Arc::new(AppState::local().expect("local state"));
        let unknown = handler(
            request(Method::GET, "/cases/case-unknown"),
            Arc::clone(&state),
        )
        .await
        .expect("response");
        let invalid = handler(request(Method::GET, "/cases/../secret"), state)
            .await
            .expect("response");
        assert_eq!(unknown.status(), 404);
        assert_eq!(invalid.status(), 404);
        assert_eq!(body_text(unknown).await, body_text(invalid).await);
    }

    #[tokio::test]
    async fn non_get_is_rejected_without_dispatching() {
        let state = Arc::new(AppState::local().expect("local state"));
        let response = handler(request(Method::POST, "/cases/case-regular"), state)
            .await
            .expect("response");
        assert_eq!(response.status(), 405);
        assert_eq!(response.headers()["allow"], "GET");
    }

    #[tokio::test]
    async fn noisy_case_abstains_and_requests_reacquisition() {
        let state = Arc::new(AppState::local().expect("local state"));
        let response = handler(request(Method::GET, "/cases/case-noisy"), state)
            .await
            .expect("response");
        let body = body_text(response).await;
        let value: serde_json::Value = serde_json::from_str(&body).expect("JSON");
        assert_eq!(value["abstain_reason"], "noise");
        assert_eq!(value["prediction"], serde_json::Value::Null);
        assert_eq!(value["recommendation"]["action"], "REACQUIRE_FOR_REVIEW");
    }

    #[tokio::test]
    async fn configured_cors_only_echoes_matching_origin() {
        let config = SecurityConfig::with_allowed_origin(Some("https://demo.invalid".into()));
        let state = Arc::new(AppState::with_security(config).expect("local state"));
        let mut request = request(Method::GET, "/health");
        request.headers_mut().insert(
            "origin",
            lambda_http::http::HeaderValue::from_static("https://demo.invalid"),
        );
        let response = handler(request, state).await.expect("response");
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            "https://demo.invalid"
        );
    }
}
