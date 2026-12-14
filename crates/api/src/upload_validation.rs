use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use vitalgraph_aws_adapter::CaseRecord;
use vitalgraph_ingest::{parse_header, parse_mat_bytes};

use super::upload_catalog;
use super::upload_request::UploadRequest;
use super::UploadSettings;

const MIN_SAMPLES: usize = 2_700;
const MAX_SAMPLES: usize = 20_000;

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum UploadError {
    Invalid,
    NotInCatalog,
}

pub(crate) fn build_case(
    input: &UploadRequest,
    settings: &UploadSettings,
) -> Result<CaseRecord, UploadError> {
    let header =
        parse_header(&input.hea, Path::new("upload.hea")).map_err(|_| UploadError::Invalid)?;
    let mat = STANDARD
        .decode(&input.mat_b64)
        .map_err(|_| UploadError::Invalid)?;
    let samples =
        parse_mat_bytes(&mat, Path::new("upload.mat")).map_err(|_| UploadError::Invalid)?;
    if header.samples != samples.len()
        || header.sampling_hz != 300.0
        || !(MIN_SAMPLES..=MAX_SAMPLES).contains(&samples.len())
    {
        return Err(UploadError::Invalid);
    }

    let digest = hash_pair(input.hea.as_bytes(), &mat);
    let sha256 = hex_digest(&digest);
    let catalog_entry = upload_catalog::find_by_hash(&sha256);
    if settings.is_catalog() && catalog_entry.is_none() {
        return Err(UploadError::NotInCatalog);
    }
    let signal = samples
        .into_iter()
        .map(|sample| sample as f32 / header.gain_per_mv)
        .collect();
    Ok(CaseRecord {
        id: format!("upload-{}", &sha256[..8]),
        signal,
        fs_hz: header.sampling_hz,
        attribution: catalog_entry.map(|entry| entry.attribution),
        source_record: None,
        reference_class: None,
    })
}

pub(crate) fn hash_pair(hea_utf8: &[u8], mat_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(hea_utf8);
    hasher.update(mat_bytes);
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
