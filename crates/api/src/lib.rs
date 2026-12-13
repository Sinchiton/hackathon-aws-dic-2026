//! API HTTP de solo lectura para casos ECG reservados.

mod handler;
mod narration;
#[cfg(test)]
mod narration_tests;
mod response;
mod security;
mod state;

pub use handler::handler;
pub use response::{CaseResponse, HealthResponse};
pub use security::SecurityConfig;
pub use state::{AppInitError, AppState};

pub const DISCLAIMER: &str = "Solo investigación; no es diagnóstico";
