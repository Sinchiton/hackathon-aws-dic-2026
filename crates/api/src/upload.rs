//! `POST /analyze`: análisis de un par .hea+.mat. Contrato en docs/design/API_FASE2.md.
use std::sync::Arc;
use std::time::Duration;

use lambda_http::{Body, Request, Response};

use crate::http::not_found;
use crate::state::AppState;

pub(crate) const TIMEOUT: Duration = Duration::from_secs(5);

/// Configuración de la carga (modo catálogo/abierto/apagado y catálogo de hashes).
#[derive(Clone, Default)]
pub(crate) struct UploadSettings {}

impl UploadSettings {
    pub(crate) fn from_env() -> Self {
        Self {}
    }

    /// Valor de `capabilities.upload`: `catalog`, `open` u `off`.
    pub(crate) fn mode(&self) -> &'static str {
        "off"
    }
}

pub(crate) async fn handle(_request: Request, _state: Arc<AppState>) -> Response<Body> {
    not_found()
}
