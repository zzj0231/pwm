use std::io;

#[derive(Debug, thiserror::Error)]
pub enum PwmError {
    #[error("vault already exists: {0}")]
    VaultAlreadyExists(String),

    #[error("vault not found: {0}")]
    VaultNotFound(String),

    #[error("entry not found: {0}")]
    EntryNotFound(String),

    #[error("io error")]
    Io(#[from] io::Error),

    #[error("json error")]
    Json(#[from] serde_json::Error),
}

pub type PwmResult<T> = Result<T, PwmError>;
