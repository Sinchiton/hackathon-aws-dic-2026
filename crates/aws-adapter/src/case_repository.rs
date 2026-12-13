use crate::{
    is_allowed_case_id, safe_object_key, AdapterError, CaseRecord, CaseRepository, ObjectStore,
};

/// Límite defensivo de muestras por caso; es un valor de ingeniería, no clínico.
pub const MAX_CASE_SAMPLES: usize = 100_000;

/// Repositorio de solo lectura que obtiene casos JSON desde cualquier object store.
#[derive(Clone, Debug)]
pub struct ObjectStoreCaseRepository<S> {
    store: S,
    prefix: String,
}

impl<S: ObjectStore> ObjectStoreCaseRepository<S> {
    pub fn new(store: S, prefix: impl Into<String>) -> Result<Self, AdapterError> {
        let prefix = prefix.into().trim_matches('/').to_owned();
        if !prefix.is_empty() && !safe_object_key(&prefix) {
            return Err(AdapterError::InvalidConfiguration);
        }
        Ok(Self { store, prefix })
    }

    fn object_key(&self, id: &str) -> Result<String, AdapterError> {
        if !is_allowed_case_id(id) {
            return Err(AdapterError::InvalidKey);
        }
        let key = if self.prefix.is_empty() {
            format!("{id}.json")
        } else {
            format!("{}/{}.json", self.prefix, id)
        };
        safe_object_key(&key)
            .then_some(key)
            .ok_or(AdapterError::InvalidKey)
    }
}

impl<S: ObjectStore> CaseRepository for ObjectStoreCaseRepository<S> {
    fn get_case(&self, id: &str) -> Result<Option<CaseRecord>, AdapterError> {
        let key = self.object_key(id)?;
        let Some(bytes) = self.store.get_bytes(&key)? else {
            return Ok(None);
        };
        let record: CaseRecord =
            serde_json::from_slice(&bytes).map_err(|_| AdapterError::InvalidCase)?;
        validate_case(&record, id)?;
        Ok(Some(record))
    }
}

fn validate_case(record: &CaseRecord, requested_id: &str) -> Result<(), AdapterError> {
    if record.id != requested_id
        || record.signal.len() > MAX_CASE_SAMPLES
        || !record.fs_hz.is_finite()
        || record.fs_hz <= 0.0
        || record.signal.iter().any(|sample| !sample.is_finite())
    {
        return Err(AdapterError::InvalidCase);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::{InMemoryObjectStore, CASE_REGULAR};

    fn valid_json(id: &str) -> Vec<u8> {
        serde_json::json!({
            "id": id,
            "source_record": "A08387",
            "reference_class": "N",
            "sampling_hz": 300.0,
            "gain_per_mv": 1000.0,
            "attribution": "public test data",
            "signal_mv": [0.1, 0.2, 0.1]
        })
        .to_string()
        .into_bytes()
    }

    fn repository(bytes: Vec<u8>) -> ObjectStoreCaseRepository<InMemoryObjectStore> {
        let store = InMemoryObjectStore::new([("cases/case-regular.json".into(), bytes)]);
        ObjectStoreCaseRepository::new(store, "cases/").expect("repository")
    }

    #[test]
    fn reads_and_validates_reserved_case_metadata() {
        let case = repository(valid_json(CASE_REGULAR))
            .get_case(CASE_REGULAR)
            .expect("lookup")
            .expect("case");
        assert_eq!(case.id, CASE_REGULAR);
        assert_eq!(case.fs_hz, 300.0);
        assert_eq!(case.attribution.as_deref(), Some("public test data"));
        assert_eq!(case.source_record.as_deref(), Some("A08387"));
        assert_eq!(case.reference_class.as_deref(), Some("N"));
    }

    #[test]
    fn rejects_id_mismatch_and_corrupt_json() {
        let mismatch = repository(valid_json("case-irregular"));
        assert!(matches!(
            mismatch.get_case(CASE_REGULAR),
            Err(AdapterError::InvalidCase)
        ));
        let corrupt = repository(b"not json".to_vec());
        assert!(matches!(
            corrupt.get_case(CASE_REGULAR),
            Err(AdapterError::InvalidCase)
        ));
    }

    #[test]
    fn rejects_unknown_and_traversal_ids_before_store_access() {
        let calls = Arc::new(Mutex::new(0));
        let store = CountingStore {
            calls: Arc::clone(&calls),
        };
        let repository = ObjectStoreCaseRepository::new(store, "cases").expect("repository");
        assert!(matches!(
            repository.get_case("case-unknown"),
            Err(AdapterError::InvalidKey)
        ));
        assert!(matches!(
            repository.get_case("../case-regular"),
            Err(AdapterError::InvalidKey)
        ));
        assert_eq!(*calls.lock().expect("counter"), 0);
    }

    #[test]
    fn rejects_non_finite_and_too_long_cases() {
        let mut non_finite =
            serde_json::from_slice::<CaseRecord>(&valid_json(CASE_REGULAR)).expect("valid record");
        non_finite.signal[0] = f32::NAN;
        assert!(matches!(
            validate_case(&non_finite, CASE_REGULAR),
            Err(AdapterError::InvalidCase)
        ));
        let mut invalid_sampling = non_finite.clone();
        invalid_sampling.signal[0] = 0.0;
        invalid_sampling.fs_hz = 0.0;
        assert!(matches!(
            validate_case(&invalid_sampling, CASE_REGULAR),
            Err(AdapterError::InvalidCase)
        ));
        let mut too_long = non_finite;
        too_long.signal = vec![0.0; MAX_CASE_SAMPLES + 1];
        assert!(matches!(
            validate_case(&too_long, CASE_REGULAR),
            Err(AdapterError::InvalidCase)
        ));
    }

    struct CountingStore {
        calls: Arc<Mutex<usize>>,
    }

    impl ObjectStore for CountingStore {
        fn get_bytes(&self, _key: &str) -> Result<Option<Vec<u8>>, AdapterError> {
            *self.calls.lock().expect("counter") += 1;
            Ok(None)
        }
    }
}
