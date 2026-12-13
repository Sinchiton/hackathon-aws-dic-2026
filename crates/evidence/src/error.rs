use thiserror::Error;
use vitalgraph_core::ReferenceValidationError;
use vitalgraph_exam_ecg::SignalError;
use vitalgraph_model::ModelError;

#[derive(Debug, Error)]
pub enum EvidenceError {
    #[error("configuración de evidencia inválida: {0}")]
    InvalidConfiguration(&'static str),
    #[error("análisis ECG falló: {0}")]
    Signal(#[from] SignalError),
    #[error("artefacto o inferencia del modelo falló: {0}")]
    Model(#[from] ModelError),
    #[error("referencias de evidencia inválidas: {0}")]
    References(#[from] ReferenceValidationError),
}
