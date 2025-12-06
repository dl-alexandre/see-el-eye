use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Invalid timeout value: {0}")]
    InvalidTimeout(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),

    #[error("Cache error: {0}")]
    CacheError(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),
}

impl CliError {
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::InvalidTimeout(_) | CliError::InvalidPath(_) => 2,
            CliError::CacheError(_) => 3,
            CliError::Io(_) => 1,
            CliError::Serialization(_) => 4,
        }
    }
}
