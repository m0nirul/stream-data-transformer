use std::{io, path::PathBuf};
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Parsing error: {0}")]
    Parsing(String),
    #[error("Transformation error: {0}")]
    Transformation(String),
    #[error("Invalid input path: {0}")]
    InvalidInputPath(PathBuf),
    #[error("Invalid output format: {0}")]
    InvalidOutputFormat(String),
    #[error("Unknown error: {0}")]
    Unknown(String),
}
