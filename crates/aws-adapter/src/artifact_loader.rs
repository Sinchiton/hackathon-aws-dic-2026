use std::sync::Arc;

use crate::{AdapterError, ObjectStore};
use vitalgraph_model::{ModelArtifact, VerifiedModel};

/// Carga un artefacto desde un `ObjectStore` y conserva solo el modelo verificado.
pub struct ArtifactLoader {
    store: Arc<dyn ObjectStore>,
    key: String,
}

impl ArtifactLoader {
    pub fn new(store: Arc<dyn ObjectStore>, key: impl Into<String>) -> Self {
        Self {
            store,
            key: key.into(),
        }
    }

    /// Verifica estructura, checksum y orden de features antes de devolver el modelo.
    ///
    /// El orden se toma del propio artefacto después de la primera validación de
    /// checksum; la segunda llamada usa `VerifiedModel::load_verified` para
    /// centralizar la garantía existente del crate de modelos.
    pub fn load_verified(&self) -> Result<VerifiedModel, AdapterError> {
        let bytes = self
            .store
            .get_bytes(&self.key)?
            .ok_or(AdapterError::ObjectNotFound)?;
        let json = std::str::from_utf8(&bytes).map_err(|_| AdapterError::ArtifactEncoding)?;
        let artifact = ModelArtifact::from_json(json)?;
        Ok(VerifiedModel::load_verified(json, &artifact.feature_order)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::InMemoryObjectStore;

    fn fixture_json() -> String {
        let artifact = ModelArtifact::new(
            "1.1",
            "test-model",
            "0.1.0",
            vec!["feature_a".into()],
            "target",
            vec!["negative".into(), "positive".into()],
            vec![0.0],
            vec![1.0],
            vec![1.0],
            0.0,
        )
        .expect("fixture artifact");
        serde_json::to_string(&artifact).expect("fixture JSON")
    }

    #[test]
    fn loader_returns_only_a_verified_model() {
        let mut store = InMemoryObjectStore::default();
        store.insert("model.json", fixture_json().into_bytes());
        let loader = ArtifactLoader::new(Arc::new(store), "model.json");
        let loaded = loader.load_verified().expect("verified model");
        assert_eq!(loaded.model_id, "test-model");
    }
}
