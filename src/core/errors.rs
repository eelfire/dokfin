use thiserror::Error;

#[derive(Error, Debug)]
pub enum DokfinError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Already exists: {0}")]
    AlreadyExists(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    #[error("Journal error: {0}")]
    JournalError(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("{0}")]
    Anyhow(#[from] anyhow::Error),
}

impl DokfinError {
    pub fn exit_code(&self) -> i32 {
        match self {
            DokfinError::InvalidInput(_) | DokfinError::Serde(_) => 1,
            DokfinError::AlreadyExists(_)
            | DokfinError::ConstraintViolation(_)
            | DokfinError::NotFound(_) => 2,
            DokfinError::Database(_)
            | DokfinError::Io(_)
            | DokfinError::JournalError(_)
            | DokfinError::Anyhow(_) => 3,
        }
    }
}
