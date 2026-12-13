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

#[cfg(feature = "aws")]
use vitalgraph_aws_adapter::{ArtifactLoader, BedrockNarrator, S3ObjectStore};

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
    #[cfg(feature = "aws")]
    #[error("configuración de despliegue inválida")]
    Configuration(&'static str),
}

#[derive(Clone)]
pub struct AppState {
    repository: Arc<dyn CaseRepository>,
    artifact: ModelArtifact,
    narrator: Arc<dyn Narrator + Send + Sync>,
    security: SecurityConfig,
}

impl AppState {
    pub fn local() -> Result<Self, AppInitError> {
        Ok(Self {
            repository: Arc::new(fixture_repository()),
            artifact: synthetic_model_artifact()?,
            narrator: Arc::new(TemplateNarrator),
            security: SecurityConfig::from_env(),
        })
    }

    #[cfg(feature = "aws")]
    pub fn from_env() -> Result<Self, AppInitError> {
        required_env("AWS_REGION")?;
        let bucket = required_env("VITALGRAPH_CASES_BUCKET")?;
        let artifact_key = required_env("VITALGRAPH_ARTIFACT_KEY")?;
        let store =
            S3ObjectStore::from_env(bucket, "", vitalgraph_aws_adapter::DEFAULT_MAX_OBJECT_BYTES)?;
        let verified = ArtifactLoader::new(Arc::new(store), artifact_key).load_verified()?;
        let model_id = std::env::var("BEDROCK_MODEL_ID")
            .unwrap_or_default()
            .trim()
            .to_owned();
        let narrator: Arc<dyn Narrator + Send + Sync> = if model_id.is_empty() {
            Arc::new(TemplateNarrator)
        } else {
            let max_tokens = std::env::var("BEDROCK_MAX_TOKENS")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|value| {
                    value
                        .parse::<u32>()
                        .map_err(|_| AppInitError::Configuration("BEDROCK_MAX_TOKENS"))
                })
                .transpose()?
                .unwrap_or(vitalgraph_aws_adapter::DEFAULT_MAX_TOKENS);
            Arc::new(BedrockNarrator::from_env(model_id, max_tokens)?)
        };
        Ok(Self {
            repository: Arc::new(fixture_repository()),
            artifact: verified.artifact().clone(),
            narrator,
            security: SecurityConfig::from_env(),
        })
    }

    #[cfg(test)]
    fn with_security(security: SecurityConfig) -> Result<Self, AppInitError> {
        let mut state = Self::local()?;
        state.security = security;
        Ok(state)
    }

    #[cfg(test)]
    pub(crate) fn with_narrator(
        narrator: Arc<dyn Narrator + Send + Sync>,
    ) -> Result<Self, AppInitError> {
        let mut state = Self::local()?;
        state.narrator = narrator;
        Ok(state)
    }
}

#[cfg(feature = "aws")]
fn required_env(name: &'static str) -> Result<String, AppInitError> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(AppInitError::Configuration(name))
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
                    let narrative =
                        crate::narration::safe_narrate(state.narrator.as_ref(), &report);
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
#[path = "handler_tests.rs"]
mod tests;
