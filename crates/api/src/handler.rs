use std::sync::Arc;
use std::time::Duration;

use lambda_http::http::Method;
use lambda_http::{Body, Request, Response};
use tokio::time::timeout;

use crate::http::{generic_response, json_response, method_not_allowed, not_found};
use crate::response::{Capabilities, HealthResponse};
use crate::security::SecurityConfig;
use crate::state::AppState;
use crate::{cases, chat, upload};

const READ_TIMEOUT: Duration = Duration::from_secs(5);

enum Route<'a> {
    Health,
    Case(&'a str),
    Analyze,
    Chat,
}

pub async fn handler(
    request: Request,
    state: Arc<AppState>,
) -> Result<Response<Body>, lambda_http::Error> {
    let origin = request.headers().get("origin").cloned();
    let security = state.security.clone();
    let limit = route_timeout(strip_api_prefix(request.uri().path()));
    let (mut response, security) = match timeout(limit, dispatch(request, state)).await {
        Ok(response) => response,
        Err(_) => (generic_response(500, "internal_error"), security),
    };
    security.apply_headers(&mut response, origin.as_ref());
    Ok(response)
}

fn route_timeout(path: &str) -> Duration {
    match route_for(path) {
        Some(Route::Chat) => chat::TIMEOUT,
        Some(Route::Analyze) => upload::TIMEOUT,
        _ => READ_TIMEOUT,
    }
}

fn route_for(path: &str) -> Option<Route<'_>> {
    match path {
        "/health" => Some(Route::Health),
        "/analyze" => Some(Route::Analyze),
        "/chat" => Some(Route::Chat),
        _ => path
            .strip_prefix("/cases/")
            .filter(|id| !id.is_empty() && !id.contains('/'))
            .map(Route::Case),
    }
}

async fn dispatch(request: Request, state: Arc<AppState>) -> (Response<Body>, SecurityConfig) {
    let security = state.security.clone();
    let path = strip_api_prefix(request.uri().path()).to_owned();
    let Some(route) = route_for(&path) else {
        return (not_found(), security);
    };
    let method = request.method().clone();
    let response = match route {
        Route::Analyze | Route::Chat if method != Method::POST => method_not_allowed("POST"),
        Route::Health | Route::Case(_) if method != Method::GET => method_not_allowed("GET"),
        Route::Analyze => upload::handle(request, state).await,
        Route::Chat => chat::handle(request, state).await,
        Route::Health | Route::Case(_) if !matches!(request.body(), Body::Empty) => {
            generic_response(400, "invalid_request")
        }
        Route::Health => json_response(
            200,
            &HealthResponse {
                status: "ok",
                disclaimer: crate::DISCLAIMER,
                capabilities: Capabilities {
                    chat: state.chat.enabled(),
                    upload: state.upload.mode(),
                },
                model_provenance: state.model_provenance.clone(),
            },
        ),
        Route::Case(id) => cases::get_case(&state, id),
    };
    (response, security)
}

/// CloudFront reenvía `/api/*` sin reescribir la ruta (mismo origen que la web); se acepta el prefijo `/api`.
fn strip_api_prefix(path: &str) -> &str {
    match path.strip_prefix("/api") {
        Some("") => "/",
        Some(rest) if rest.starts_with('/') => rest,
        _ => path,
    }
}

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;
