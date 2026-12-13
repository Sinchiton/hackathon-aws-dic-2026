//! API HTTP de solo lectura para casos ECG reservados.

mod handler;
mod narration;
#[cfg(test)]
mod narration_tests;
mod response;
mod security;

pub use handler::{handler, AppInitError, AppState};
pub use response::{CaseResponse, HealthResponse};
pub use security::SecurityConfig;

pub const DISCLAIMER: &str = "Solo investigación; no es diagnóstico";
