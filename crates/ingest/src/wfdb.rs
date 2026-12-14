use std::{fs, path::Path};

use crate::{
    error::{io_error, IngestError},
    mat::read_mat,
};

#[derive(Clone, Debug, PartialEq)]
pub struct WfdbHeader {
    pub sampling_hz: f32,
    pub samples: usize,
    pub gain_per_mv: f32,
}

#[derive(Debug, PartialEq)]
pub struct Record {
    pub sampling_hz: f32,
    pub gain_per_mv: f32,
    pub signal_mv: Vec<f32>,
}

pub fn read_record(dir: &Path, record_id: &str) -> Result<Record, IngestError> {
    if !is_safe_record_id(record_id) {
        return Err(IngestError::Arguments(format!(
            "identificador de registro inseguro: {record_id}"
        )));
    }
    let hea_path = dir.join(format!("{record_id}.hea"));
    let hea_text = fs::read_to_string(&hea_path).map_err(|source| io_error(&hea_path, source))?;
    let header = parse_header(&hea_text, &hea_path)?;
    let mat_path = dir.join(format!("{record_id}.mat"));
    let raw = read_mat(&mat_path)?;
    if raw.len() != header.samples {
        return Err(header_error(
            &hea_path,
            &format!(
                "la cabecera declara {} muestras y MAT contiene {}",
                header.samples,
                raw.len()
            ),
        ));
    }
    let signal_mv = raw
        .into_iter()
        .map(|sample| sample as f32 / header.gain_per_mv)
        .collect();
    Ok(Record {
        sampling_hz: header.sampling_hz,
        gain_per_mv: header.gain_per_mv,
        signal_mv,
    })
}

pub fn parse_header(text: &str, source: &Path) -> Result<WfdbHeader, IngestError> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let first = lines
        .next()
        .ok_or_else(|| header_error(source, "falta la línea principal"))?;
    let main: Vec<&str> = first.split_whitespace().collect();
    if main.len() < 4 {
        return Err(header_error(
            source,
            "la línea principal requiere registro, canales, Hz y muestras",
        ));
    }
    let channels = parse_usize(main[1], source, "cantidad de canales")?;
    if channels != 1 {
        return Err(header_error(source, "solo se admite un canal"));
    }
    let sampling_hz = parse_positive_f32(main[2], source, "frecuencia")?;
    let samples = parse_usize(main[3], source, "cantidad de muestras")?;
    if samples == 0 {
        return Err(header_error(
            source,
            "la cantidad de muestras debe ser positiva",
        ));
    }
    let signal_line = lines
        .next()
        .ok_or_else(|| header_error(source, "falta la línea del canal"))?;
    let signal: Vec<&str> = signal_line.split_whitespace().collect();
    if signal.len() < 3 {
        return Err(header_error(
            source,
            "la línea del canal requiere archivo, formato y ganancia",
        ));
    }
    let gain_per_mv = parse_gain(signal[2], source)?;
    Ok(WfdbHeader {
        sampling_hz,
        samples,
        gain_per_mv,
    })
}

pub fn is_safe_record_id(record_id: &str) -> bool {
    !record_id.is_empty()
        && record_id.len() <= 64
        && record_id.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn parse_gain(token: &str, source: &Path) -> Result<f32, IngestError> {
    let (value, unit) = token
        .split_once('/')
        .ok_or_else(|| header_error(source, "la ganancia debe tener formato valor/mV"))?;
    if unit != "mV" {
        return Err(header_error(source, "la unidad de ganancia debe ser mV"));
    }
    let value = value.split_once('(').map_or(value, |parts| parts.0);
    parse_positive_f32(value, source, "ganancia")
}

fn parse_usize(token: &str, source: &Path, field: &str) -> Result<usize, IngestError> {
    token
        .parse::<usize>()
        .map_err(|_| header_error(source, &format!("{field} inválida: {token}")))
}

fn parse_positive_f32(token: &str, source: &Path, field: &str) -> Result<f32, IngestError> {
    let value = token
        .parse::<f32>()
        .map_err(|_| header_error(source, &format!("{field} inválida: {token}")))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(header_error(
            source,
            &format!("{field} debe ser finita y positiva"),
        ));
    }
    Ok(value)
}

fn header_error(path: &Path, message: &str) -> IngestError {
    IngestError::Header {
        path: path.to_owned(),
        message: message.to_owned(),
    }
}
