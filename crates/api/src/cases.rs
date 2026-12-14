use std::sync::Arc;

use lambda_http::{Body, Response};
use vitalgraph_evidence::EvidenceEngine;

use crate::http::{generic_response, json_response, not_found};
use crate::response::CaseResponse;
use crate::security::valid_case_id;
use crate::state::AppState;
use vitalgraph_aws_adapter::{is_allowed_case_id, CaseRecord};

/// Análisis completo de un registro: único punto que arma la respuesta de caso,
/// compartido por `GET /cases/{id}` y `POST /analyze`.
pub(crate) fn analyze_record(state: &AppState, case: &CaseRecord) -> Option<CaseResponse> {
    let engine = EvidenceEngine::default();
    let report = engine
        .analyze(&case.signal, case.fs_hz, &state.artifact, case.id.clone())
        .ok()?;
    let narrative = crate::narration::safe_narrate(state.narrator.as_ref(), &report);
    let mut response = CaseResponse::from_report(
        report,
        case.signal.clone(),
        case.attribution.clone(),
        case.source_record.clone(),
        case.reference_class.clone(),
        narrative,
    );
    response.model_provenance = state.model_provenance.clone();
    response.analysis_token = crate::chat::issue_token(&state.chat, &response);
    Some(response)
}

pub(crate) fn get_case(state: &Arc<AppState>, id: &str) -> Response<Body> {
    if !valid_case_id(id) || !is_allowed_case_id(id) {
        return not_found();
    }
    match state.repository.get_case(id) {
        Ok(Some(case)) => match analyze_record(state, &case) {
            Some(response) => json_response(200, &response),
            None => generic_response(500, "internal_error"),
        },
        Ok(None) => not_found(),
        Err(_) => generic_response(500, "internal_error"),
    }
}
