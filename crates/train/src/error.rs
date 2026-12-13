use std::io;

#[derive(Debug, thiserror::Error)]
pub enum TrainError {
    #[error("error de I/O: {0}")]
    Io(#[from] io::Error),
    #[error("CSV inválido: {0}")]
    Csv(String),
    #[error("configuración inválida: {0}")]
    InvalidConfig(String),
    #[error("dataset inválido: {0}")]
    InvalidDataset(String),
    #[error("no hay archivo CSV en {0}")]
    MissingInput(String),
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("artefacto de modelo inválido: {0}")]
    Model(#[from] vitalgraph_model::ModelError),
}
