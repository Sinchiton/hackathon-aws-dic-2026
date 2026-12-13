//! Inferencia de regresión logística para VitalGraph, sin dependencias de AWS.
//!
//! El score expuesto por este crate es `score_no_calibrado`: no es una
//! probabilidad clínica ni una recomendación. Las fixtures de los tests son
//! sintéticas y no representan datos ECG reales.

use serde::{Deserialize, Serialize};

mod artifact;
mod verified;

pub use artifact::ModelArtifact;
pub use verified::VerifiedModel;

pub const MODEL_SCHEMA_VERSION: &str = "1.1";
pub const SCORE_KIND: &str = "score_no_calibrado";

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("artefacto inválido: {0}")]
    InvalidArtifact(String),
    #[error("decision_threshold inválido: {0}; debe ser finito y estar en [0, 1]")]
    InvalidDecisionThreshold(f64),
    #[error("checksum SHA-256 incorrecto: esperado {expected}, calculado {actual}")]
    ChecksumMismatch { expected: String, actual: String },
    #[error("feature_order distinto: esperado {expected:?}, recibido {actual:?}")]
    FeatureOrderMismatch {
        expected: Vec<String>,
        actual: Vec<String>,
    },
    #[error("longitud inconsistente en {field}: esperado {expected}, recibido {actual}")]
    LengthMismatch {
        field: &'static str,
        expected: usize,
        actual: usize,
    },
    #[error("valor no finito en {field}[{index}]")]
    NonFinite { field: &'static str, index: usize },
    #[error("desvío estándar inválido para {feature}: {value}")]
    InvalidStandardDeviation { feature: String, value: f64 },
    #[error("entrada de features con longitud {actual}; se esperaban {expected}")]
    FeatureInputLength { expected: usize, actual: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contribution {
    pub feature: String,
    pub weight: f64,
    pub standardized_value: f64,
    pub logit_contribution: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Prediction {
    pub target: String,
    pub score: f64,
    pub score_kind: String,
    pub logit: f64,
    pub intercept: f64,
    pub contributions: Vec<Contribution>,
}

impl Prediction {
    pub fn reconstructed_logit(&self) -> f64 {
        reconstruct_logit(self.intercept, &self.contributions)
    }
}

pub fn reconstruct_logit(intercept: f64, contributions: &[Contribution]) -> f64 {
    intercept
        + contributions
            .iter()
            .map(|item| item.logit_contribution)
            .sum::<f64>()
}

pub(crate) fn ensure_finite(
    field: &'static str,
    index: usize,
    value: f64,
) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::NonFinite { field, index })
    }
}

pub(crate) fn sigmoid(logit: f64) -> f64 {
    if logit >= 0.0 {
        1.0 / (1.0 + (-logit).exp())
    } else {
        let exp = logit.exp();
        exp / (1.0 + exp)
    }
}

#[cfg(test)]
mod tests;
