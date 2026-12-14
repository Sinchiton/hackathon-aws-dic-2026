use std::{collections::HashMap, fs, path::PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    error::{io_error, output_error, IngestError},
    parse_header, parse_mat_bytes, parse_reference_csv,
    wfdb::is_safe_record_id,
};

pub const CATALOG_ATTRIBUTION: &str =
    "PhysioNet/Computing in Cardiology Challenge 2017 v1.0.0, DOI 10.13026/d3hm-sf11, Open Data Commons Attribution License (ODC-By) v1.0.";

#[derive(Debug, Serialize)]
pub struct CatalogEntry {
    pub id: String,
    pub sha256: String,
    pub record_id: String,
    pub class: String,
    pub attribution: String,
    pub mat_bytes: usize,
    pub duration_seconds: f64,
}

#[derive(Debug)]
pub struct CatalogOptions {
    pub dir: PathBuf,
    pub out: PathBuf,
    pub record_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CatalogSummary {
    pub output: PathBuf,
    pub records: usize,
    pub total_mat_bytes: usize,
}

pub fn catalog(options: &CatalogOptions) -> Result<CatalogSummary, IngestError> {
    if options.record_ids.is_empty() {
        return Err(IngestError::Arguments(
            "catalog requiere al menos un identificador".into(),
        ));
    }
    let reference_path = options.dir.join("REFERENCE.csv");
    let reference_text =
        fs::read_to_string(&reference_path).map_err(|source| io_error(&reference_path, source))?;
    let reference = parse_reference_csv(&reference_text, &reference_path)?;
    let classes: HashMap<_, _> = reference
        .into_iter()
        .map(|record| (record.id, record.class.as_str()))
        .collect();
    let mut records = Vec::with_capacity(options.record_ids.len());
    for record_id in &options.record_ids {
        let class = classes.get(record_id).ok_or_else(|| {
            IngestError::Arguments(format!("no hay clase para el registro {record_id}"))
        })?;
        records.push(read_entry(&options.dir, record_id, class)?);
    }
    let total_mat_bytes = records.iter().map(|entry| entry.mat_bytes).sum();
    let document = serde_json::json!({
        "schema_version": "v1",
        "records": records,
    });
    let mut bytes = serde_json::to_vec_pretty(&document)?;
    bytes.push(b'\n');
    if let Some(parent) = options
        .out
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| output_error(parent, source))?;
    }
    fs::write(&options.out, bytes).map_err(|source| output_error(&options.out, source))?;
    Ok(CatalogSummary {
        output: options.out.clone(),
        records: options.record_ids.len(),
        total_mat_bytes,
    })
}

fn read_entry(
    dir: &std::path::Path,
    record_id: &str,
    class: &str,
) -> Result<CatalogEntry, IngestError> {
    if !is_safe_record_id(record_id) {
        return Err(IngestError::Arguments(format!(
            "identificador inseguro: {record_id}"
        )));
    }
    let hea_path = dir.join(format!("{record_id}.hea"));
    let hea_bytes = fs::read(&hea_path).map_err(|source| io_error(&hea_path, source))?;
    let hea = String::from_utf8(hea_bytes)
        .map_err(|_| IngestError::Arguments(format!("cabecera no UTF-8: {record_id}")))?;
    let header = parse_header(&hea, &hea_path)?;
    let mat_path = dir.join(format!("{record_id}.mat"));
    let mat = fs::read(&mat_path).map_err(|source| io_error(&mat_path, source))?;
    let samples = parse_mat_bytes(&mat, &mat_path)?;
    if header.samples != samples.len()
        || header.sampling_hz != 300.0
        || !(2_700..=20_000).contains(&samples.len())
    {
        return Err(IngestError::Arguments(format!(
            "registro fuera del dominio de catálogo: {record_id}"
        )));
    }
    let digest = sha256_pair(hea.as_bytes(), &mat);
    Ok(CatalogEntry {
        id: format!("pub-{}", record_id.to_ascii_lowercase()),
        sha256: hex_digest(&digest),
        record_id: record_id.to_owned(),
        class: class.to_owned(),
        attribution: CATALOG_ATTRIBUTION.to_owned(),
        mat_bytes: mat.len(),
        duration_seconds: samples.len() as f64 / header.sampling_hz as f64,
    })
}

fn sha256_pair(first: &[u8], second: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(first);
    hasher.update(second);
    hasher.finalize().into()
}

fn hex_digest(digest: &[u8; 32]) -> String {
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{hex_digest, sha256_pair};

    #[test]
    fn pair_hash_matches_known_vector() {
        assert_eq!(
            hex_digest(&sha256_pair(b"a", b"bc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
