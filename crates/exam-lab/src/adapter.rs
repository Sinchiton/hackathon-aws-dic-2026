use std::collections::HashSet;

use vitalgraph_core::{
    Direction, EvidenceItem, Exam, Locator, ModalityMetadata, Observation, ObservationValue,
    Quality,
};

use crate::error::LabError;
use crate::types::{
    LabFeature, LabRow, LabTable, NormalizedLabRow, MAX_ABSOLUTE_VALUE, MAX_ROWS,
    SYNTHETIC_SOURCE_ID,
};

const RANGE_LIMITATIONS: &str = "rango ficticio, sin significado clínico";

pub struct LabAdapter;

impl LabAdapter {
    pub fn validate(table: &LabTable) -> Result<(), LabError> {
        validate(table)
    }
    pub fn normalize(table: &LabTable) -> Result<Vec<NormalizedLabRow>, LabError> {
        normalize(table)
    }
    pub fn features(rows: &[NormalizedLabRow]) -> Vec<LabFeature> {
        features(rows)
    }
    pub fn locate(table: &LabTable, row: usize, field: &str) -> Result<Locator, LabError> {
        locate(table, row, field)
    }

    pub fn exam(table: &LabTable) -> Result<Exam, LabError> {
        validate(table)?;
        Ok(Exam {
            id: table.id.trim().to_owned(),
            kind: "lab".into(),
            provenance: "synthetic".into(),
            schema_version: "v1".into(),
            payload_ref: format!("fixture://lab/{}", table.id.trim()),
            modality: ModalityMetadata {
                name: "synthetic_lab_table".into(),
                leads: vec![],
                sampling_hz: 0.0,
            },
        })
    }

    pub fn observation(row: &NormalizedLabRow) -> Observation {
        Observation {
            id: row.id.clone(),
            code: row.code.clone(),
            value: ObservationValue::Number(row.value),
            unit: row.unit.clone(),
            reference_range: row.reference_range.clone(),
            quality: Quality::Good,
            locator: Locator::Table {
                row: row.row,
                field: "value".into(),
            },
        }
    }

    pub fn evidence(row: &NormalizedLabRow) -> EvidenceItem {
        let direction = match parse_range(row.reference_range.as_deref()) {
            Some((low, high)) if (low..=high).contains(&row.value) => Direction::Support,
            Some(_) => Direction::Against,
            None => Direction::Uncertain,
        };
        EvidenceItem {
            id: format!("evidence-{}", row.id),
            scope: Some(vitalgraph_core::EvidenceScope::Local),
            observation_id: Some(row.id.clone()),
            locator: Some(Locator::Table {
                row: row.row,
                field: "value".into(),
            }),
            claim: format!("rango ficticio evaluado para el analito `{}`", row.code),
            direction,
            contribution: None,
            method: "range_check".into(),
            source_ids: vec![SYNTHETIC_SOURCE_ID.into()],
            limitations: vec![RANGE_LIMITATIONS.into()],
        }
    }
}

pub fn validate(table: &LabTable) -> Result<(), LabError> {
    if table.id.trim().is_empty() {
        return Err(LabError::MissingField {
            row: 0,
            field: "table.id",
        });
    }
    if table.id.chars().any(char::is_control) {
        return Err(LabError::ControlCharacter {
            row: 0,
            field: "table.id",
        });
    }
    if table.rows.is_empty() {
        return Err(LabError::EmptyTable);
    }
    if table.rows.len() > MAX_ROWS {
        return Err(LabError::TooManyRows(MAX_ROWS));
    }
    let mut ids = HashSet::new();
    for (row_index, row) in table.rows.iter().enumerate() {
        validate_row(row_index, row, &mut ids)?;
    }
    Ok(())
}

pub fn normalize(table: &LabTable) -> Result<Vec<NormalizedLabRow>, LabError> {
    validate(table)?;
    table
        .rows
        .iter()
        .enumerate()
        .map(|(row, item)| {
            Ok(NormalizedLabRow {
                id: item.id.trim().to_owned(),
                code: item.code.trim().to_owned(),
                value: item.value,
                unit: canonical_unit(item.unit.trim()),
                reference_range: item
                    .reference_range
                    .as_deref()
                    .map(str::trim)
                    .map(str::to_owned),
                row,
            })
        })
        .collect()
}

pub fn features(rows: &[NormalizedLabRow]) -> Vec<LabFeature> {
    rows.iter()
        .map(|row| LabFeature {
            code: row.code.clone(),
            value: row.value,
            unit: row.unit.clone(),
        })
        .collect()
}

pub fn locate(table: &LabTable, row: usize, field: &str) -> Result<Locator, LabError> {
    if row >= table.rows.len() {
        return Err(LabError::RowOutOfBounds { row });
    }
    if field.trim().is_empty() {
        return Err(LabError::MissingField {
            row,
            field: "locator.field",
        });
    }
    Ok(Locator::Table {
        row,
        field: field.trim().to_owned(),
    })
}

fn validate_row(row_index: usize, row: &LabRow, ids: &mut HashSet<String>) -> Result<(), LabError> {
    for (value, field) in [(&row.id, "id"), (&row.code, "code"), (&row.unit, "unit")] {
        if value.trim().is_empty() {
            return Err(LabError::MissingField {
                row: row_index,
                field,
            });
        }
        if value.chars().any(char::is_control) {
            return Err(LabError::ControlCharacter {
                row: row_index,
                field,
            });
        }
    }
    let id = row.id.trim().to_owned();
    if !ids.insert(id.clone()) {
        return Err(LabError::DuplicateId { row: row_index, id });
    }
    if !row.value.is_finite() {
        return Err(LabError::NonFiniteValue { row: row_index });
    }
    if row.value.abs() > MAX_ABSOLUTE_VALUE {
        return Err(LabError::ValueOutOfBounds { row: row_index });
    }
    if canonical_unit_option(row.unit.trim()).is_none() {
        return Err(LabError::UnknownUnit {
            row: row_index,
            unit: row.unit.clone(),
        });
    }
    if let Some(range) = row.reference_range.as_deref() {
        let parsed = parse_range(Some(range)).ok_or_else(|| LabError::InvalidReferenceRange {
            row: row_index,
            range: range.to_owned(),
        })?;
        if !parsed.0.is_finite() || !parsed.1.is_finite() {
            return Err(LabError::NonFiniteReferenceRange { row: row_index });
        }
        if parsed.0 > parsed.1 {
            return Err(LabError::ReversedReferenceRange { row: row_index });
        }
    }
    Ok(())
}

fn canonical_unit(unit: &str) -> String {
    canonical_unit_option(unit).expect("unit was validated")
}

fn canonical_unit_option(unit: &str) -> Option<String> {
    match unit {
        "mg/dL" | "mmol/L" | "g/dL" | "U/L" | "%" | "mEq/L" => Some(unit.into()),
        _ => None,
    }
}

fn parse_range(range: Option<&str>) -> Option<(f64, f64)> {
    let mut parts = range?.split('-').map(str::trim);
    let low = parts.next()?.parse().ok()?;
    let high = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        None
    } else {
        Some((low, high))
    }
}
