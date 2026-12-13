use serde::{Deserialize, Serialize};

pub const SYNTHETIC_SOURCE_ID: &str = "synthetic-lab-fixture";
pub(crate) const MAX_ROWS: usize = 1024;
pub(crate) const MAX_ABSOLUTE_VALUE: f64 = 1_000_000_000.0;

/// Una fila de analito ficticia. `reference_range` usa el formato inclusivo `bajo-alto`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabRow {
    pub id: String,
    pub code: String,
    pub value: f64,
    pub unit: String,
    pub reference_range: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabTable {
    pub id: String,
    pub rows: Vec<LabRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedLabRow {
    pub id: String,
    pub code: String,
    pub value: f64,
    pub unit: String,
    pub reference_range: Option<String>,
    pub row: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabFeature {
    pub code: String,
    pub value: f64,
    pub unit: String,
}
