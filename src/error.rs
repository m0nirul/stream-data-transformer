use thiserror::Error;
use std::io;

/// Represents all possible errors that can occur within the stream-data-transformer application.
#[derive(Debug, Error)]
#[non_exhaustive] // Allow adding new variants without breaking downstream matches
pub enum TransformerError {
    /// An I/O error occurred.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// An error occurred during configuration parsing or validation.
    #[error("Configuration error: {0}")]
    Config(String),

    /// An error related to parsing input data (e.g., regex failure, delimiter mismatch).
    #[error("Input parsing error: {0}")]
    Parsing(String),

    /// An error related to applying transformation rules.
    #[error("Transformation rule error: {0}")]
    RuleApplication(String),

    /// An error from a third-party crate or an unexpected state.
    #[error("Internal error: {0}")]
    Internal(String),
}

// Future: Add `From` implementations for other crate errors if necessary.
