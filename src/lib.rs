//! `stream-data-transformer` is a library for declaratively transforming streaming, line-oriented data.
//! It supports various input sources, transformation rules, and output formats.

pub mod config;
pub mod error;

use std::io::{self, BufRead, BufReader, Write};
use std::fs::File;
use crate::config::{Config, InputSource, OutputFormat, Rule};
use crate::error::AppError;

/// Processes input data line by line, applying transformations and writing to output.
///
/// # Arguments
/// * `config` - The application configuration containing rules, input, and output settings.
pub fn run(config: Config) -> Result<(), AppError> {
    let reader: Box<dyn BufRead> = match &config.input {
        InputSource::Stdin => Box::new(BufReader::new(io::stdin())),
        InputSource::File(path) => {
            let file = File::open(path).map_err(AppError::Io)?;
            Box::new(BufReader::new(file))
        }
    };

    let mut writer: Box<dyn Write> = Box::new(io::stdout()); // Currently always stdout

    for line_result in reader.lines() {
        let line = line_result.map_err(AppError::Io)?;
        
        // TODO: Implement actual transformation logic here
        // For now, just print the line.
        writeln!(writer, "{}", line).map_err(AppError::Io)?;
    }

    Ok(())
}

// Placeholder for rule application
fn apply_rules(line: &str, rules: &[Rule]) -> Result<String, AppError> {
    // This function would iterate through rules, apply regex/delimiter parsing,
    // filtering, and field manipulation.
    // For now, it just returns the original line.
    // In a real scenario, it would return a transformed line or skip if filtered.

    // Example of using a Regex error with `?` due to `thiserror` From impl
    // let re = regex::Regex::new(".*")?;
    
    Ok(line.to_string())
}
