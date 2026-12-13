use std::{io, path::PathBuf};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum IngestError {
    #[error("no se pudo leer {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("MAT inválido en {path}: {message}")]
    Mat { path: PathBuf, message: String },
    #[error("cabecera WFDB inválida en {path}: {message}")]
    Header { path: PathBuf, message: String },
    #[error("REFERENCE.csv inválido en {path}, línea {line}: {message}")]
    Reference {
        path: PathBuf,
        line: usize,
        message: String,
    },
    #[error("salida inválida en {path}: {source}")]
    Output {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("argumentos inválidos: {0}")]
    Arguments(String),
    #[error("no se pudo serializar summary.json: {0}")]
    Json(#[from] serde_json::Error),
}

pub(crate) fn io_error(path: &std::path::Path, source: io::Error) -> IngestError {
    IngestError::Io {
        path: path.to_owned(),
        source,
    }
}

pub(crate) fn output_error(path: &std::path::Path, source: io::Error) -> IngestError {
    IngestError::Output {
        path: path.to_owned(),
        source,
    }
}
