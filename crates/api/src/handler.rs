use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};
use tokio::time::timeout;
use vitalgraph_aws_adapter::is_allowed_case_id;
use vitalgraph_evidence::EvidenceEngine;

use crate::response::{CaseResponse, HealthResponse};
use crate::security::{valid_case_id, SecurityConfig};
use crate::state::AppState;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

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

    let path = strip_api_prefix(request.uri().path());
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
                    let response = CaseResponse::from_report(
                        report,
                        case.signal.clone(),
                        case.attribution.clone(),
                        case.source_record.clone(),
                        case.reference_class.clone(),
                        narrative,
                    );
                    (json_response(200, &response), security)
                }
                Err(_) => (generic_response(500, "internal_error"), security),
            }
        }
        Ok(None) => (not_found(), security),
        Err(_) => (generic_response(500, "internal_error"), security),
    }
}

/// CloudFront reenvía `/api/*` sin reescribir la ruta (mismo origen que la web); se acepta el prefijo `/api`.
fn strip_api_prefix(path: &str) -> &str {
    match path.strip_prefix("/api") {
        Some("") => "/",
        Some(rest) if rest.starts_with('/') => rest,
        _ => path,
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
