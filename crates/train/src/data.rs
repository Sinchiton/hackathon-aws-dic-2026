use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::TrainError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub group_id: String,
    pub label: u8,
    pub features: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CsvDataset {
    pub feature_order: Vec<String>,
    pub samples: Vec<Sample>,
    pub data_provenance: String,
}

impl CsvDataset {
    pub fn from_csv(text: &str) -> Result<Self, TrainError> {
        Self::from_csv_with_features(text, None)
    }

    pub fn from_csv_with_features(
        text: &str,
        requested_features: Option<&[String]>,
    ) -> Result<Self, TrainError> {
        let rows = parse_csv(text)?;
        let (header, records) = rows
            .split_first()
            .ok_or_else(|| TrainError::Csv("el CSV está vacío".into()))?;
        if header.len() < 3 || header[0] != "group_id" || header[1] != "label" {
            return Err(TrainError::Csv(
                "la cabecera debe comenzar con group_id,label".into(),
            ));
        }
        let inferred: Vec<String> = header[2..].to_vec();
        let feature_order = requested_features.map_or_else(
            || Ok(inferred.clone()),
            |names| {
                if names == inferred.as_slice() {
                    Ok(names.to_vec())
                } else {
                    Err(TrainError::InvalidDataset(
                        "feature_order no coincide con las columnas del CSV".into(),
                    ))
                }
            },
        )?;
        if feature_order.is_empty() || feature_order.iter().any(|name| name.is_empty()) {
            return Err(TrainError::InvalidDataset("feature_order vacío".into()));
        }
        let mut samples = Vec::with_capacity(records.len());
        for (row_index, row) in records.iter().enumerate() {
            if row.len() != header.len() {
                return Err(TrainError::Csv(format!(
                    "fila {} tiene {} columnas; se esperaban {}",
                    row_index + 2,
                    row.len(),
                    header.len()
                )));
            }
            let group_id = row[0].clone();
            if group_id.is_empty() {
                return Err(TrainError::InvalidDataset(format!(
                    "group_id vacío en fila {}",
                    row_index + 2
                )));
            }
            let label = row[1].parse::<u8>().map_err(|_| {
                TrainError::InvalidDataset(format!("label inválido en fila {}", row_index + 2))
            })?;
            if label > 1 {
                return Err(TrainError::InvalidDataset(format!(
                    "label fuera de 0/1 en fila {}",
                    row_index + 2
                )));
            }
            let features = row[2..]
                .iter()
                .enumerate()
                .map(|(feature_index, value)| {
                    let parsed = value.parse::<f64>().map_err(|_| {
                        TrainError::InvalidDataset(format!(
                            "feature {} inválida en fila {}",
                            feature_order[feature_index],
                            row_index + 2
                        ))
                    })?;
                    if parsed.is_finite() {
                        Ok(parsed)
                    } else {
                        Err(TrainError::InvalidDataset(format!(
                            "feature {} no finita en fila {}",
                            feature_order[feature_index],
                            row_index + 2
                        )))
                    }
                })
                .collect::<Result<Vec<_>, TrainError>>()?;
            samples.push(Sample {
                group_id,
                label,
                features,
            });
        }
        if samples.is_empty() {
            return Err(TrainError::InvalidDataset(
                "el CSV no contiene muestras".into(),
            ));
        }
        Ok(Self {
            feature_order,
            samples,
            data_provenance: "csv_user_supplied_or_public".into(),
        })
    }

    pub fn from_path(path: &Path) -> Result<Self, TrainError> {
        Self::from_csv(&fs::read_to_string(path)?)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Normalization {
    pub means: Vec<f64>,
    pub std_devs: Vec<f64>,
}

impl Normalization {
    pub fn fit(samples: &[Sample], feature_count: usize) -> Result<Self, TrainError> {
        if samples.is_empty() {
            return Err(TrainError::InvalidDataset(
                "no se puede normalizar un train vacío".into(),
            ));
        }
        let mut means = vec![0.0; feature_count];
        for sample in samples {
            if sample.features.len() != feature_count {
                return Err(TrainError::InvalidDataset(
                    "longitud de features inconsistente".into(),
                ));
            }
            for (mean, value) in means.iter_mut().zip(&sample.features) {
                *mean += value;
            }
        }
        for mean in &mut means {
            *mean /= samples.len() as f64;
        }
        let mut std_devs = vec![0.0; feature_count];
        for sample in samples {
            for ((std_dev, value), mean) in std_devs.iter_mut().zip(&sample.features).zip(&means) {
                *std_dev += (value - mean).powi(2);
            }
        }
        for std_dev in &mut std_devs {
            *std_dev = (*std_dev / samples.len() as f64).sqrt();
            if *std_dev < f64::EPSILON {
                *std_dev = 1.0;
            }
        }
        Ok(Self { means, std_devs })
    }

    pub fn transform(&self, features: &[f64]) -> Result<Vec<f64>, TrainError> {
        if features.len() != self.means.len() {
            return Err(TrainError::InvalidDataset(
                "longitud de features inconsistente".into(),
            ));
        }
        Ok(features
            .iter()
            .enumerate()
            .map(|(index, value)| (value - self.means[index]) / self.std_devs[index])
            .collect())
    }
}

fn parse_csv(text: &str) -> Result<Vec<Vec<String>>, TrainError> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match (ch, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => {
                row.push(field.trim().to_owned());
                field.clear();
            }
            ('\n', false) => {
                row.push(field.trim().to_owned());
                field.clear();
                if !row.iter().all(String::is_empty) {
                    rows.push(std::mem::take(&mut row));
                }
            }
            ('\r', false) => {}
            _ => field.push(ch),
        }
    }
    if quoted {
        return Err(TrainError::Csv("comillas sin cerrar".into()));
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_owned());
        rows.push(row);
    }
    Ok(rows)
}
