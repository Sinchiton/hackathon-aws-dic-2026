use std::{collections::HashSet, fs, path::Path};

use crate::{
    error::{io_error, IngestError},
    wfdb::is_safe_record_id,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RecordClass {
    Normal,
    Atrial,
    Other,
    Noisy,
}

impl RecordClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "N",
            Self::Atrial => "A",
            Self::Other => "O",
            Self::Noisy => "~",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "N" => Some(Self::Normal),
            "A" => Some(Self::Atrial),
            "O" => Some(Self::Other),
            "~" => Some(Self::Noisy),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceRecord {
    pub id: String,
    pub class: RecordClass,
}

pub fn read_reference(path: &Path) -> Result<Vec<ReferenceRecord>, IngestError> {
    let text = fs::read_to_string(path).map_err(|source| io_error(path, source))?;
    parse_reference_csv(&text, path)
}

pub fn parse_reference_csv(text: &str, path: &Path) -> Result<Vec<ReferenceRecord>, IngestError> {
    let mut records = Vec::new();
    let mut ids = HashSet::new();
    for (line_number, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        if fields.len() != 2 {
            return Err(reference_error(
                path,
                line_number + 1,
                "se esperaban dos columnas",
            ));
        }
        let id = fields[0].trim_matches('\u{feff}');
        if records.is_empty() && is_header(id, fields[1]) {
            continue;
        }
        if !is_safe_record_id(id) {
            return Err(reference_error(
                path,
                line_number + 1,
                "identificador vacío o inseguro",
            ));
        }
        let class = RecordClass::parse(fields[1]).ok_or_else(|| {
            reference_error(
                path,
                line_number + 1,
                &format!("clase desconocida: {}", fields[1]),
            )
        })?;
        if !ids.insert(id.to_owned()) {
            return Err(reference_error(path, line_number + 1, "registro duplicado"));
        }
        records.push(ReferenceRecord {
            id: id.to_owned(),
            class,
        });
    }
    if records.is_empty() {
        return Err(reference_error(path, 1, "no hay registros"));
    }
    Ok(records)
}

fn is_header(id: &str, class: &str) -> bool {
    matches!(id.to_ascii_lowercase().as_str(), "record" | "registro")
        && matches!(class.to_ascii_lowercase().as_str(), "class" | "clase")
}

fn reference_error(path: &Path, line: usize, message: &str) -> IngestError {
    IngestError::Reference {
        path: path.to_owned(),
        line,
        message: message.to_owned(),
    }
}
