use std::{collections::HashMap, fs, path::PathBuf};

use serde::Serialize;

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
    let mut bytes = Vec::with_capacity(first.len() + second.len());
    bytes.extend_from_slice(first);
    bytes.extend_from_slice(second);
    sha256(&bytes)
}

fn sha256(input: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut message = input.to_vec();
    let bit_len = (message.len() as u64) * 8;
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    let mut state = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    for chunk in message.chunks_exact(64) {
        let mut words = [0u32; 64];
        for (index, bytes) in chunk.chunks_exact(4).enumerate().take(16) {
            words[index] = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            state[0], state[1], state[2], state[3], state[4], state[5], state[6], state[7],
        );
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(K[index])
                .wrapping_add(words[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(majority);
            (h, g, f, e, d, c, b, a) = (
                g,
                f,
                e,
                d.wrapping_add(temp1),
                c,
                b,
                a,
                temp1.wrapping_add(temp2),
            );
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut digest = [0u8; 32];
    for (index, word) in state.into_iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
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
    use super::{hex_digest, sha256};

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            hex_digest(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
