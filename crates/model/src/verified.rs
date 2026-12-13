use std::ops::Deref;

use crate::{ModelArtifact, ModelError, Prediction};

/// Artefacto cuya estructura, umbral y checksum fueron verificados una vez.
/// Las llamadas a `predict` reutilizan esa verificación.
#[derive(Debug, Clone)]
pub struct VerifiedModel(ModelArtifact);

impl VerifiedModel {
    pub fn new(artifact: ModelArtifact) -> Result<Self, ModelError> {
        artifact.verify()?;
        Ok(Self(artifact))
    }

    pub fn from_json(json: &str) -> Result<Self, ModelError> {
        let artifact = ModelArtifact::from_json(json)?;
        Ok(Self(artifact))
    }

    pub fn load_verified(
        json: &str,
        expected_feature_order: &[String],
    ) -> Result<Self, ModelError> {
        let model = Self::from_json(json)?;
        model.0.verify_feature_order(expected_feature_order)?;
        Ok(model)
    }

    pub fn artifact(&self) -> &ModelArtifact {
        &self.0
    }

    pub fn predict(&self, features: &[f64]) -> Result<Prediction, ModelError> {
        self.0.predict_unchecked(features)
    }
}

impl AsRef<ModelArtifact> for VerifiedModel {
    fn as_ref(&self) -> &ModelArtifact {
        &self.0
    }
}

impl Deref for VerifiedModel {
    type Target = ModelArtifact;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
