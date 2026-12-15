//! `POST /analyze`: análisis de un par `.hea+.mat`.
#[path = "upload_catalog.rs"]
mod upload_catalog;
#[path = "upload_request.rs"]
mod upload_request;
#[path = "upload_settings.rs"]
mod upload_settings;
#[path = "upload_validation.rs"]
mod upload_validation;

#[cfg(test)]
#[path = "upload_tests.rs"]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};

use crate::http::{generic_response, json_response, not_found};
use crate::state::AppState;

pub(crate) use upload_settings::UploadSettings;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) async fn handle(request: Request, state: Arc<AppState>) -> Response<Body> {
    if state.upload.is_off() {
        return not_found();
    }
    if !is_json_content_type(&request) {
        return generic_response(415, "unsupported_media_type");
    }
    let input = match upload_request::parse(request.body()) {
        Ok(input) => input,
        Err(upload_request::ParseError::TooLarge) => {
            return generic_response(413, "payload_too_large");
        }
        Err(upload_request::ParseError::Invalid) => {
            return generic_response(400, "invalid_request");
        }
    };
    let case = match upload_validation::build_case(&input, &state.upload) {
        Ok(case) => case,
        Err(upload_validation::UploadError::Invalid) => {
            return generic_response(422, "invalid_record");
        }
        Err(upload_validation::UploadError::NotInCatalog) => {
            return generic_response(422, "not_in_catalog");
        }
    };
    match crate::cases::analyze_record(&state, &case) {
        Some(mut response) => {
            if !state.upload.is_catalog() {
                response.analysis_token = None;
            }
            json_response(200, &response)
        }
        None => generic_response(500, "internal_error"),
    }
}

fn is_json_content_type(request: &Request) -> bool {
    request
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
}
