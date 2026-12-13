//! Inferencia de regresión logística para VitalGraph, sin dependencias de AWS.
//!
//! El score expuesto por este crate es `score_no_calibrado`: no es una
//! probabilidad clínica ni una recomendación. Las fixtures de los tests son
//! sintéticas y no representan datos ECG reales.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCORE_KIND: &str = "score_no_calibrado";

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("artefacto inválido: {0}")]
    InvalidArtifact(String),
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
pub struct ModelArtifact {
    pub schema_version: String,
    pub model_id: String,
    pub model_version: String,
    pub feature_order: Vec<String>,
    pub target: String,
    pub classes: Vec<String>,
    pub means: Vec<f64>,
    pub std_devs: Vec<f64>,
    pub coefficients: Vec<f64>,
    pub intercept: f64,
    pub checksum_sha256: String,
}

#[derive(Debug, Serialize)]
struct UnsignedArtifact<'a> {
    schema_version: &'a str,
    model_id: &'a str,
    model_version: &'a str,
    feature_order: &'a [String],
    target: &'a str,
    classes: &'a [String],
    means: &'a [f64],
    std_devs: &'a [f64],
    coefficients: &'a [f64],
    intercept: f64,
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

impl ModelArtifact {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        schema_version: impl Into<String>,
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        feature_order: Vec<String>,
        target: impl Into<String>,
        classes: Vec<String>,
        means: Vec<f64>,
        std_devs: Vec<f64>,
        coefficients: Vec<f64>,
        intercept: f64,
    ) -> Result<Self, ModelError> {
        let mut artifact = Self {
            schema_version: schema_version.into(),
            model_id: model_id.into(),
            model_version: model_version.into(),
            feature_order,
            target: target.into(),
            classes,
            means,
            std_devs,
            coefficients,
            intercept,
            checksum_sha256: String::new(),
        };
        artifact.validate_structure()?;
        artifact.checksum_sha256 = artifact.computed_checksum()?;
        Ok(artifact)
    }

    pub fn from_json(json: &str) -> Result<Self, ModelError> {
        let artifact: Self = serde_json::from_str(json)?;
        artifact.verify()?;
        Ok(artifact)
    }

    pub fn load_verified(
        json: &str,
        expected_feature_order: &[String],
    ) -> Result<Self, ModelError> {
        let artifact = Self::from_json(json)?;
        artifact.verify_feature_order(expected_feature_order)?;
        Ok(artifact)
    }

    pub fn verify(&self) -> Result<(), ModelError> {
        self.validate_structure()?;
        let actual = self.computed_checksum()?;
        if self.checksum_sha256 != actual {
            return Err(ModelError::ChecksumMismatch {
                expected: self.checksum_sha256.clone(),
                actual,
            });
        }
        Ok(())
    }

    pub fn verify_feature_order(&self, expected: &[String]) -> Result<(), ModelError> {
        if self.feature_order != expected {
            return Err(ModelError::FeatureOrderMismatch {
                expected: expected.to_vec(),
                actual: self.feature_order.clone(),
            });
        }
        Ok(())
    }

    pub fn predict(&self, features: &[f64]) -> Result<Prediction, ModelError> {
        self.verify()?;
        if features.len() != self.feature_order.len() {
            return Err(ModelError::FeatureInputLength {
                expected: self.feature_order.len(),
                actual: features.len(),
            });
        }
        let mut contributions = Vec::with_capacity(features.len());
        for (index, raw) in features.iter().copied().enumerate() {
            ensure_finite("features", index, raw)?;
            let standardized = (raw - self.means[index]) / self.std_devs[index];
            let contribution = self.coefficients[index] * standardized;
            ensure_finite("standardized_features", index, standardized)?;
            ensure_finite("contributions", index, contribution)?;
            contributions.push(Contribution {
                feature: self.feature_order[index].clone(),
                weight: self.coefficients[index],
                standardized_value: standardized,
                logit_contribution: contribution,
            });
        }
        let logit = reconstruct_logit(self.intercept, &contributions);
        ensure_finite("logit", 0, logit)?;
        Ok(Prediction {
            target: self.target.clone(),
            score: sigmoid(logit),
            score_kind: SCORE_KIND.to_owned(),
            logit,
            intercept: self.intercept,
            contributions,
        })
    }

    fn validate_structure(&self) -> Result<(), ModelError> {
        if self.classes.len() != 2 {
            return Err(ModelError::InvalidArtifact(
                "solo se admite clasificación binaria (exactamente dos clases)".into(),
            ));
        }
        let expected = self.feature_order.len();
        for (field, values) in [
            ("means", self.means.as_slice()),
            ("std_devs", self.std_devs.as_slice()),
            ("coefficients", self.coefficients.as_slice()),
        ] {
            if values.len() != expected {
                return Err(ModelError::LengthMismatch {
                    field,
                    expected,
                    actual: values.len(),
                });
            }
            for (index, value) in values.iter().copied().enumerate() {
                ensure_finite(field, index, value)?;
            }
        }
        ensure_finite("intercept", 0, self.intercept)?;
        for (index, std_dev) in self.std_devs.iter().copied().enumerate() {
            if std_dev <= 0.0 {
                return Err(ModelError::InvalidStandardDeviation {
                    feature: self.feature_order[index].clone(),
                    value: std_dev,
                });
            }
        }
        Ok(())
    }

    fn computed_checksum(&self) -> Result<String, ModelError> {
        let payload = UnsignedArtifact {
            schema_version: &self.schema_version,
            model_id: &self.model_id,
            model_version: &self.model_version,
            feature_order: &self.feature_order,
            target: &self.target,
            classes: &self.classes,
            means: &self.means,
            std_devs: &self.std_devs,
            coefficients: &self.coefficients,
            intercept: self.intercept,
        };
        let bytes = serde_json::to_vec(&payload)?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }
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

fn ensure_finite(field: &'static str, index: usize, value: f64) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::NonFinite { field, index })
    }
}

fn sigmoid(logit: f64) -> f64 {
    if logit >= 0.0 {
        1.0 / (1.0 + (-logit).exp())
    } else {
        let exp = logit.exp();
        exp / (1.0 + exp)
    }
}

#[cfg(test)]
mod tests;
