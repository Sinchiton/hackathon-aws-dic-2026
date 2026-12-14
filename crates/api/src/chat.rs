//! `POST /chat`: copiloto sobre un análisis firmado. Contrato en docs/design/API_FASE2.md.
use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};

use crate::http::not_found;
use crate::response::CaseResponse;
use crate::state::AppState;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(12);

/// Configuración del copiloto (clave de firma, cliente Bedrock, límites).
#[derive(Clone, Default)]
pub(crate) struct ChatSettings {}

impl ChatSettings {
    pub(crate) fn from_env() -> Self {
        Self {}
    }

    pub(crate) fn enabled(&self) -> bool {
        false
    }
}

/// Token firmado del análisis; `None` mientras el copiloto no esté habilitado.
pub(crate) fn issue_token(_settings: &ChatSettings, _response: &CaseResponse) -> Option<String> {
    None
}

pub(crate) async fn handle(_request: Request, _state: Arc<AppState>) -> Response<Body> {
    not_found()
}
