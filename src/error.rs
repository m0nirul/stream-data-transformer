use std::io;

/// Custom error type for the stream data transformer.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Error related to I/O operations (e.g., reading files, stdin).
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// Error related to parsing configuration files (e.g., YAML).
    #[error("Configuration error: {0}")]
    Config(#[from] crate::config::ConfigError),

    /// Error during regex compilation or matching.
    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    /// Error for invalid data format or parsing issues.
    #[error("Data parsing error: {0}")]
    DataParsing(String),

    /// Error for unsupported or invalid transformation rules.
    #[error("Invalid rule: {0}")]
    InvalidRule(String),

    /// Catch-all for other unexpected errors.
    #[error("An unexpected error occurred: {0}")]
    Other(String),
}

impl From<&str> for AppError {
    fn from(s: &str) -> Self {
        AppError::Other(s.to_string())
    }
}
