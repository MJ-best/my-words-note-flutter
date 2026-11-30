use thiserror::Error;

pub type Result<T> = std::result::Result<T, LexoraError>;

#[derive(Debug, Error)]
pub enum LexoraError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("ontology validation error: {0}")]
    Ontology(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("document ingestion error: {0}")]
    Ingestion(String),

    #[error("backup integrity error: {0}")]
    BackupIntegrity(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),
}
