use std::{fs, path::Path};

use crate::{csv::parse_csv, TrainError};

#[derive(Debug, Clone, PartialEq)]
pub struct ClassRecord {
    pub group_id: String,
    pub class: String,
    pub quality_score: Option<f64>,
    pub fit_for_analysis: bool,
    pub abstain_reason: Option<String>,
    pub noise_ratio: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassDataset {
    pub records: Vec<ClassRecord>,
}

impl ClassDataset {
    pub fn from_csv(text: &str) -> Result<Self, TrainError> {
        let rows = parse_csv(text)?;
        let (header, records) = rows
            .split_first()
            .ok_or_else(|| TrainError::Csv("classes.csv está vacío".into()))?;
        let expected = [
            "group_id",
            "class",
            "quality_score",
            "fit_for_analysis",
            "abstain_reason",
        ];
        let has_noise_ratio = match header.len() {
            5 if header.iter().map(String::as_str).eq(expected) => false,
            6 if header[..5].iter().map(String::as_str).eq(expected)
                && header[5] == "noise_ratio" =>
            {
                true
            }
            _ => {
                return Err(TrainError::Csv(
                    "classes.csv requiere las columnas base y noise_ratio opcional al final".into(),
                ))
            }
        };
        let expected_columns = if has_noise_ratio { 6 } else { 5 };
        if header.len() != expected_columns {
            return Err(TrainError::Csv(
                "classes.csv tiene una cantidad de columnas no soportada".into(),
            ));
        }
        let mut parsed = Vec::with_capacity(records.len());
        for (row_index, row) in records.iter().enumerate() {
            if row.len() != expected_columns {
                return Err(TrainError::Csv(format!(
                    "classes.csv fila {} tiene {} columnas; se esperaban {}",
                    row_index + 2,
                    row.len(),
                    expected_columns
                )));
            }
            let group_id = non_empty(&row[0], "group_id", row_index)?;
            let class = row[1].clone();
            if !matches!(class.as_str(), "N" | "A" | "O" | "~") {
                return Err(TrainError::InvalidDataset(format!(
                    "class inválida en classes.csv fila {}",
                    row_index + 2
                )));
            }
            let quality_score = if row[2].is_empty() {
                None
            } else {
                let value = row[2].parse::<f64>().map_err(|_| {
                    TrainError::InvalidDataset(format!(
                        "quality_score inválido en classes.csv fila {}",
                        row_index + 2
                    ))
                })?;
                if !value.is_finite() {
                    return Err(TrainError::InvalidDataset(
                        "quality_score debe ser finito".into(),
                    ));
                }
                Some(value)
            };
            let fit_for_analysis = parse_bool(&row[3]).ok_or_else(|| {
                TrainError::InvalidDataset(format!(
                    "fit_for_analysis inválido en classes.csv fila {}",
                    row_index + 2
                ))
            })?;
            let noise_ratio = if has_noise_ratio && row[5].is_empty() {
                None
            } else if has_noise_ratio {
                let value = row[5].parse::<f64>().map_err(|_| {
                    TrainError::InvalidDataset(format!(
                        "noise_ratio inválido en classes.csv fila {}",
                        row_index + 2
                    ))
                })?;
                if !value.is_finite() || value < 0.0 {
                    return Err(TrainError::InvalidDataset(
                        "noise_ratio debe ser finito y no negativo".into(),
                    ));
                }
                Some(value)
            } else {
                None
            };
            parsed.push(ClassRecord {
                group_id,
                class,
                quality_score,
                fit_for_analysis,
                abstain_reason: (!row[4].is_empty()).then(|| row[4].clone()),
                noise_ratio,
            });
        }
        Ok(Self { records: parsed })
    }

    pub fn from_path(path: &Path) -> Result<Self, TrainError> {
        Self::from_csv(&fs::read_to_string(path)?)
    }
}

fn non_empty(value: &str, field: &str, row_index: usize) -> Result<String, TrainError> {
    (!value.is_empty())
        .then(|| value.to_owned())
        .ok_or_else(|| {
            TrainError::InvalidDataset(format!("{field} vacío en fila {}", row_index + 2))
        })
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "si" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}
