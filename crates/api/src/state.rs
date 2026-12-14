use std::path::Path;
use std::sync::Arc;

use thiserror::Error;
use vitalgraph_aws_adapter::{
    fixture_repository, ArtifactLoader, CaseRepository, FileSystemObjectStore,
    ObjectStoreCaseRepository,
};
use vitalgraph_evidence::{Narrator, TemplateNarrator};
use vitalgraph_model::ModelArtifact;

#[cfg(feature = "aws")]
use vitalgraph_aws_adapter::{BedrockNarrator, S3ObjectStore};

use crate::security::SecurityConfig;

#[derive(Debug, Error)]
pub enum AppInitError {
    #[error("no se pudieron inicializar las fixtures locales")]
    Adapter(#[from] vitalgraph_aws_adapter::AdapterError),
    #[error("artefacto sintético inválido")]
    Model(#[from] vitalgraph_model::ModelError),
    #[error("serialización del artefacto sintético inválida")]
    Serialization(#[from] serde_json::Error),
    #[error("configuración de despliegue inválida")]
    Configuration(&'static str),
}

#[derive(Clone)]
pub struct AppState {
    pub(crate) repository: Arc<dyn CaseRepository>,
    pub(crate) artifact: ModelArtifact,
    pub(crate) narrator: Arc<dyn Narrator + Send + Sync>,
    pub(crate) security: SecurityConfig,
    pub(crate) chat: crate::chat::ChatSettings,
    pub(crate) upload: crate::upload::UploadSettings,
}

impl AppState {
    pub fn local() -> Result<Self, AppInitError> {
        let security = SecurityConfig::from_env();
        if let Some((cases_dir, model_path)) = local_paths() {
            return Self::from_local_paths(&cases_dir, &model_path, security);
        }
        Ok(Self {
            repository: Arc::new(fixture_repository()),
            artifact: synthetic_model_artifact()?,
            narrator: Arc::new(TemplateNarrator),
            security,
            chat: crate::chat::ChatSettings::from_env(),
            upload: crate::upload::UploadSettings::from_env(),
        })
    }

    fn from_local_paths(
        cases_dir: &str,
        model_path: &str,
        security: SecurityConfig,
    ) -> Result<Self, AppInitError> {
        let case_store = FileSystemObjectStore::new(cases_dir);
        let repository = ObjectStoreCaseRepository::new(case_store, "")?;
        let model_path = Path::new(model_path);
        let model_key = model_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(AppInitError::Configuration("VITALGRAPH_MODEL_PATH"))?;
        let model_root = model_path.parent().unwrap_or_else(|| Path::new("."));
        let model_store = FileSystemObjectStore::new(model_root);
        let verified = ArtifactLoader::new(Arc::new(model_store), model_key).load_verified()?;
        Ok(Self {
            repository: Arc::new(repository),
            artifact: verified.artifact().clone(),
            narrator: Arc::new(TemplateNarrator),
            security,
            chat: crate::chat::ChatSettings::from_env(),
            upload: crate::upload::UploadSettings::from_env(),
        })
    }

    #[cfg(feature = "aws")]
    pub fn from_env() -> Result<Self, AppInitError> {
        required_env("AWS_REGION")?;
        let bucket = required_env("VITALGRAPH_CASES_BUCKET")?;
        let artifact_key = required_env("VITALGRAPH_ARTIFACT_KEY")?;
        let max_object_bytes = vitalgraph_aws_adapter::DEFAULT_MAX_OBJECT_BYTES;
        let artifact_store = S3ObjectStore::from_env(bucket.clone(), "", max_object_bytes)?;
        let verified =
            ArtifactLoader::new(Arc::new(artifact_store), artifact_key).load_verified()?;
        let case_store = S3ObjectStore::from_env(bucket, "cases/", max_object_bytes)?;
        let repository = ObjectStoreCaseRepository::new(case_store, "")?;
        let model_id = std::env::var("BEDROCK_MODEL_ID")
            .unwrap_or_default()
            .trim()
            .to_owned();
        let narrator: Arc<dyn Narrator + Send + Sync> = if model_id.is_empty() {
            Arc::new(TemplateNarrator)
        } else {
            let max_tokens = std::env::var("BEDROCK_MAX_TOKENS")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|value| {
                    value
                        .parse::<u32>()
                        .map_err(|_| AppInitError::Configuration("BEDROCK_MAX_TOKENS"))
                })
                .transpose()?
                .unwrap_or(vitalgraph_aws_adapter::DEFAULT_MAX_TOKENS);
            Arc::new(BedrockNarrator::from_env(model_id, max_tokens)?)
        };
        Ok(Self {
            repository: Arc::new(repository),
            artifact: verified.artifact().clone(),
            narrator,
            security: SecurityConfig::from_env(),
            chat: crate::chat::ChatSettings::from_env(),
            upload: crate::upload::UploadSettings::from_env(),
        })
    }

    #[cfg(test)]
    pub(crate) fn with_security(security: SecurityConfig) -> Result<Self, AppInitError> {
        let mut state = Self::local()?;
        state.security = security;
        Ok(state)
    }

    #[cfg(test)]
    pub(crate) fn with_narrator(
        narrator: Arc<dyn Narrator + Send + Sync>,
    ) -> Result<Self, AppInitError> {
        let mut state = Self::local()?;
        state.narrator = narrator;
        Ok(state)
    }
}

fn local_paths() -> Option<(String, String)> {
    let cases_dir = std::env::var("VITALGRAPH_CASES_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())?;
    let model_path = std::env::var("VITALGRAPH_MODEL_PATH")
        .ok()
        .filter(|value| !value.trim().is_empty())?;
    Some((cases_dir, model_path))
}

#[cfg(feature = "aws")]
fn required_env(name: &'static str) -> Result<String, AppInitError> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or(AppInitError::Configuration(name))
}

fn synthetic_model_artifact() -> Result<ModelArtifact, AppInitError> {
    let artifact = ModelArtifact::new_with_threshold(
        "synthetic_fixture_v1",
        "synthetic-fixture-rhythm",
        "0.1.0",
        vec!["pnn50".into()],
        "synthetic_rhythm_review",
        vec!["negative_fixture".into(), "positive_fixture".into()],
        vec![0.0],
        vec![1.0],
        vec![8.0],
        0.0,
        0.9,
    )?;
    let serialized = serde_json::to_string(&artifact)?;
    Ok(ModelArtifact::from_json(&serialized)?)
}
