use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{ensure_finite, sigmoid, Contribution, ModelError, Prediction, VerifiedModel};

const LEGACY_SCHEMA_VERSION: &str = "1.0";

fn default_decision_threshold() -> f64 {
    // Default de ingeniería para artefactos 1.0; no es un umbral clínico.
    0.5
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
    /// Umbral de ingeniería elegido en validación; no es un criterio clínico.
    #[serde(default = "default_decision_threshold")]
    pub decision_threshold: f64,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    decision_threshold: Option<f64>,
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
        Self::new_with_threshold(
            schema_version,
            model_id,
            model_version,
            feature_order,
            target,
            classes,
            means,
            std_devs,
            coefficients,
            intercept,
            default_decision_threshold(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_threshold(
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
        decision_threshold: f64,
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
            decision_threshold,
            checksum_sha256: String::new(),
        };
        artifact.validate_structure()?;
        artifact.checksum_sha256 = artifact.computed_checksum()?;
        Ok(artifact)
    }

    pub fn with_decision_threshold(&self, decision_threshold: f64) -> Result<Self, ModelError> {
        let mut artifact = self.clone();
        artifact.decision_threshold = decision_threshold;
        artifact.validate_structure()?;
        artifact.checksum_sha256 = artifact.computed_checksum()?;
        Ok(artifact)
    }

    pub fn from_json(json: &str) -> Result<Self, ModelError> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        let has_threshold = value.get("decision_threshold").is_some();
        let artifact: Self = serde_json::from_value(value)?;
        artifact.verify_with_legacy(!has_threshold)?;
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

    pub fn verified(&self) -> Result<VerifiedModel, ModelError> {
        VerifiedModel::new(self.clone())
    }

    pub fn into_verified(self) -> Result<VerifiedModel, ModelError> {
        VerifiedModel::new(self)
    }

    pub fn verify(&self) -> Result<(), ModelError> {
        self.verify_with_legacy(true)
    }

    fn verify_with_legacy(&self, allow_legacy: bool) -> Result<(), ModelError> {
        self.validate_structure()?;
        let actual = self.computed_checksum()?;
        if self.checksum_sha256 == actual {
            return Ok(());
        }
        if allow_legacy
            && self.schema_version == LEGACY_SCHEMA_VERSION
            && self.checksum_sha256 == self.computed_legacy_checksum()?
        {
            return Ok(());
        }
        Err(ModelError::ChecksumMismatch {
            expected: self.checksum_sha256.clone(),
            actual,
        })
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

    /// API compatible con la inferencia anterior. La integridad debe validarse
    /// al construir/cargar el artefacto; no se recalcula el checksum por llamada.
    pub fn predict(&self, features: &[f64]) -> Result<Prediction, ModelError> {
        self.predict_unchecked(features)
    }

    pub(crate) fn predict_unchecked(&self, features: &[f64]) -> Result<Prediction, ModelError> {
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
        let logit = crate::reconstruct_logit(self.intercept, &contributions);
        ensure_finite("logit", 0, logit)?;
        Ok(Prediction {
            target: self.target.clone(),
            score: sigmoid(logit),
            score_kind: crate::SCORE_KIND.to_owned(),
            logit,
            intercept: self.intercept,
            contributions,
        })
    }

    fn validate_structure(&self) -> Result<(), ModelError> {
        if !(self.decision_threshold.is_finite() && (0.0..=1.0).contains(&self.decision_threshold))
        {
            return Err(ModelError::InvalidDecisionThreshold(
                self.decision_threshold,
            ));
        }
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
        self.checksum(Some(self.decision_threshold))
    }

    fn computed_legacy_checksum(&self) -> Result<String, ModelError> {
        self.checksum(None)
    }

    fn checksum(&self, decision_threshold: Option<f64>) -> Result<String, ModelError> {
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
            decision_threshold,
        };
        let bytes = serde_json::to_vec(&payload)?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }
}
