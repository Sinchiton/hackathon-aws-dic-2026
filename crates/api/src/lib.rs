//! API HTTP: casos ECG reservados, análisis de pares .hea+.mat y copiloto.

mod cases;
mod chat;
mod handler;
mod http;
mod narration;
#[cfg(test)]
mod narration_tests;
mod response;
mod security;
mod state;
mod upload;

pub use handler::handler;
pub use response::{Capabilities, CaseResponse, HealthResponse};
pub use security::SecurityConfig;
pub use state::{AppInitError, AppState};

pub const DISCLAIMER: &str = "Solo investigación; no es diagnóstico";
