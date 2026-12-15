//! Adaptadores locales y AWS para el contrato de casos de VitalGraph.

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

mod artifact_loader;
#[cfg(feature = "aws")]
mod bedrock;
mod case_repository;
mod chat_model;
#[cfg(feature = "aws")]
mod s3;

pub use artifact_loader::ArtifactLoader;
#[cfg(feature = "aws")]
pub use bedrock::{BedrockNarrator, DEFAULT_MAX_TOKENS};
pub use case_repository::{ObjectStoreCaseRepository, MAX_CASE_SAMPLES};
#[cfg(feature = "aws")]
pub use chat_model::BedrockChatModel;
pub use chat_model::{ChatModel, ChatModelError, ChatOutput, ChatPrompt, ChatTurn, FakeChatModel};
#[cfg(feature = "aws")]
pub use s3::{S3ObjectStore, DEFAULT_MAX_OBJECT_BYTES};

pub const CASE_REGULAR: &str = "case-regular";
pub const CASE_IRREGULAR: &str = "case-irregular";
pub const CASE_NOISY: &str = "case-noisy";
/// Casos deterministas sintéticos usados por el repositorio de fixtures.
pub const FIXTURE_CASE_IDS: [&str; 3] = [CASE_REGULAR, CASE_IRREGULAR, CASE_NOISY];
/// Siete registros públicos del split reservado (`docs/audit/DEMO_CASES.md`).
pub const DEMO_CASE_IDS: [&str; 7] = [
    "case-af-clean-1",
    "case-af-clean-2",
    "case-normal-1",
    "case-normal-2",
    "case-other-1",
    "case-af-false-negative",
    "case-noisy-demo",
];
pub const ALLOWED_CASE_IDS: [&str; 10] = [
    CASE_REGULAR,
    CASE_IRREGULAR,
    CASE_NOISY,
    DEMO_CASE_IDS[0],
    DEMO_CASE_IDS[1],
    DEMO_CASE_IDS[2],
    DEMO_CASE_IDS[3],
    DEMO_CASE_IDS[4],
    DEMO_CASE_IDS[5],
    DEMO_CASE_IDS[6],
];

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CaseRecord {
    pub id: String,
    #[serde(rename = "signal_mv", alias = "signal")]
    pub signal: Vec<f32>,
    #[serde(rename = "sampling_hz", alias = "fs_hz")]
    pub fs_hz: f32,
    #[serde(default)]
    pub attribution: Option<String>,
    #[serde(default)]
    pub source_record: Option<String>,
    #[serde(default)]
    pub reference_class: Option<String>,
}

impl CaseRecord {
    pub fn modality(&self) -> vitalgraph_core::ModalityMetadata {
        vitalgraph_core::ModalityMetadata {
            name: "ECG".into(),
            leads: vec!["lead_i".into()],
            sampling_hz: self.fs_hz as f64,
        }
    }
}

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("error de almacenamiento local")]
    Io(#[from] std::io::Error),
    #[error("serialización de fixture local inválida")]
    Serialization(#[from] serde_json::Error),
    #[error("clave de objeto local inválida")]
    InvalidKey,
    #[error("configuración del adaptador inválida")]
    InvalidConfiguration,
    #[error("objeto no encontrado")]
    ObjectNotFound,
    #[error("caso reservado inválido")]
    InvalidCase,
    #[error("artefacto no es UTF-8 válido")]
    ArtifactEncoding,
    #[error("artefacto de modelo inválido")]
    Model(#[from] vitalgraph_model::ModelError),
    #[cfg(feature = "aws")]
    #[error("error de servicio AWS")]
    Aws,
    #[cfg(feature = "aws")]
    #[error("objeto demasiado grande")]
    ObjectTooLarge,
}

pub trait CaseRepository: Send + Sync {
    fn get_case(&self, id: &str) -> Result<Option<CaseRecord>, AdapterError>;
}

pub trait ObjectStore: Send + Sync {
    fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, AdapterError>;
}

#[derive(Clone, Debug, Default)]
pub struct InMemoryCaseRepository {
    cases: HashMap<String, CaseRecord>,
}

impl InMemoryCaseRepository {
    pub fn new(cases: impl IntoIterator<Item = CaseRecord>) -> Self {
        Self {
            cases: cases
                .into_iter()
                .map(|case| (case.id.clone(), case))
                .collect(),
        }
    }
}

impl CaseRepository for InMemoryCaseRepository {
    fn get_case(&self, id: &str) -> Result<Option<CaseRecord>, AdapterError> {
        Ok(self.cases.get(id).cloned())
    }
}

#[derive(Clone, Debug, Default)]
pub struct InMemoryObjectStore {
    objects: HashMap<String, Vec<u8>>,
}

impl InMemoryObjectStore {
    pub fn new(objects: impl IntoIterator<Item = (String, Vec<u8>)>) -> Self {
        Self {
            objects: objects.into_iter().collect(),
        }
    }

    pub fn insert(&mut self, key: impl Into<String>, bytes: Vec<u8>) {
        self.objects.insert(key.into(), bytes);
    }
}

impl ObjectStore for InMemoryObjectStore {
    fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, AdapterError> {
        if !safe_object_key(key) {
            return Err(AdapterError::InvalidKey);
        }
        Ok(self.objects.get(key).cloned())
    }
}

#[derive(Clone, Debug)]
pub struct FileSystemObjectStore {
    root: PathBuf,
}

impl FileSystemObjectStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl ObjectStore for FileSystemObjectStore {
    fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, AdapterError> {
        if !safe_object_key(key) {
            return Err(AdapterError::InvalidKey);
        }
        let path = self.root.join(key);
        match fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(AdapterError::Io(error)),
        }
    }
}

pub fn is_allowed_case_id(id: &str) -> bool {
    ALLOWED_CASE_IDS.contains(&id)
}

pub fn fixture_repository() -> InMemoryCaseRepository {
    InMemoryCaseRepository::new([
        pulse_case(CASE_REGULAR, &[100, 100, 100, 100], 520),
        pulse_case(CASE_IRREGULAR, &[90, 110, 80, 120], 500),
        CaseRecord {
            id: CASE_NOISY.into(),
            signal: (0..500)
                .map(|index| if index % 2 == 0 { 1.0 } else { -1.0 })
                .collect(),
            fs_hz: 100.0,
            attribution: None,
            source_record: None,
            reference_class: None,
        },
    ])
}

fn pulse_case(id: &str, intervals: &[usize], length: usize) -> CaseRecord {
    CaseRecord {
        id: id.into(),
        signal: pulse_train(intervals, length),
        fs_hz: 100.0,
        attribution: None,
        source_record: None,
        reference_class: None,
    }
}

fn pulse_train(intervals: &[usize], length: usize) -> Vec<f32> {
    let mut signal = vec![0.0; length];
    let mut center = 80;
    for interval in intervals {
        for offset in -8..=8 {
            let index = (center as isize + offset) as usize;
            if index < signal.len() {
                signal[index] += 1.0 - offset.unsigned_abs() as f32 / 9.0;
            }
        }
        center += interval;
    }
    signal
}

pub(crate) fn safe_object_key(key: &str) -> bool {
    !key.is_empty()
        && Path::new(key)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_repository_contains_only_reserved_deterministic_cases() {
        let repository = fixture_repository();
        for id in FIXTURE_CASE_IDS {
            let case = repository.get_case(id).expect("fixture lookup");
            assert!(case.is_some());
            assert_eq!(case.as_ref().expect("case").id, id);
        }
        assert!(repository
            .get_case("case-unknown")
            .expect("lookup")
            .is_none());
        assert_eq!(
            repository.get_case(CASE_REGULAR).expect("lookup"),
            repository.get_case(CASE_REGULAR).expect("lookup")
        );
    }

    #[test]
    fn every_allowed_case_has_a_valid_public_record_file() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/cases");
        for id in ALLOWED_CASE_IDS {
            let bytes = std::fs::read(dir.join(format!("{id}.json"))).expect("archivo del caso");
            let record: CaseRecord = serde_json::from_slice(&bytes).expect("caso válido");
            assert_eq!(record.id, id);
            assert!(record.attribution.is_some(), "{id} sin atribución");
        }
        assert!(is_allowed_case_id("case-af-clean-1"));
        assert!(!is_allowed_case_id("case-unknown"));
    }

    #[test]
    fn object_stores_reject_traversal_keys() {
        let mut memory = InMemoryObjectStore::default();
        memory.insert("fixture.json", b"ok".to_vec());
        assert_eq!(
            memory.get_bytes("fixture.json").expect("read"),
            Some(b"ok".to_vec())
        );
        assert!(matches!(
            memory.get_bytes("../secret"),
            Err(AdapterError::InvalidKey)
        ));
        assert!(matches!(
            memory.get_bytes("/secret"),
            Err(AdapterError::InvalidKey)
        ));
    }
}
