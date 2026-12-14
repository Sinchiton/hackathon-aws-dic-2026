use std::sync::OnceLock;

use serde::Deserialize;

const CATALOG_JSON: &str = include_str!("../../../data/catalog/public_records.json");

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CatalogEntry {
    pub(crate) sha256: String,
    pub(crate) attribution: String,
}

#[derive(Debug, Deserialize)]
struct CatalogFile {
    records: Vec<CatalogEntry>,
}

static CATALOG: OnceLock<Option<CatalogFile>> = OnceLock::new();

pub(crate) fn find_by_hash(sha256: &str) -> Option<CatalogEntry> {
    CATALOG
        .get_or_init(|| serde_json::from_str(CATALOG_JSON).ok())
        .as_ref()?
        .records
        .iter()
        .find(|entry| entry.sha256 == sha256)
        .cloned()
}
