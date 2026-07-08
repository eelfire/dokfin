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
}

impl DokfinError {
    pub fn exit_code(&self) -> i32 {
        match self {
            DokfinError::InvalidInput(_) => 1,
            DokfinError::AlreadyExists(_)
            | DokfinError::ConstraintViolation(_)
            | DokfinError::NotFound(_) => 2,
            DokfinError::JournalError(_) => 3,
        }
    }
}
