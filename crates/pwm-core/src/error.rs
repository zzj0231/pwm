use std::io;

#[derive(Debug, thiserror::Error)]
pub enum PwmError {
    #[error("vault already exists: {0}")]
    VaultAlreadyExists(String),

    #[error("vault not found: {0}")]
    VaultNotFound(String),

    #[error("entry not found: {0}")]
    EntryNotFound(String),

    #[error("invalid vault format: {0}")]
    InvalidVaultFormat(String),

    #[error("invalid master password or corrupted vault")]
    DecryptionFailed,

    #[error("io error")]
    Io(#[from] io::Error),

    #[error("json error")]
    Json(#[from] serde_json::Error),

    #[error("base64 error")]
    Base64(#[from] base64::DecodeError),

    #[error("argon2 error: {0}")]
    Argon2(argon2::Error),
}

impl From<argon2::Error> for PwmError {
    fn from(error: argon2::Error) -> Self {
        Self::Argon2(error)
    }
}

pub type PwmResult<T> = Result<T, PwmError>;
