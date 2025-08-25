use serde::{Deserialize, Serialize};

/// The main application configuration, typically loaded from a TOML or YAML file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)] // Prevent loading configurations with unknown fields
pub struct AppConfig {
    /// Input source configuration (e.g., stdin, file path).
    pub input: InputConfig,
    /// Output destination and format configuration.
    pub output: OutputConfig,
    /// A list of transformation rules to apply.
    #[serde(default)] // Allow rules to be optional and default to an empty vec
    pub rules: Vec<TransformationRule>,
}

/// Defines the input source for the data stream.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)] // Allows for flexible deserialization based on fields
pub enum InputConfig {
    /// Input from a file path.
    File { path: String },
    /// Input from standard input.
    Stdin,
}

/// Defines the output destination and format.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutputConfig {
    /// The format for the output data (e.g., "json", "csv", "plaintext").
    pub format: String, // Consider making this an enum later
    /// Optional output file path. If None, output to stdout.
    pub path: Option<String>,
}

/// Represents a single transformation rule.
/// This will be fleshed out as rules are defined.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransformationRule {
    pub name: String,
    pub r#type: String, // Renamed to avoid keyword collision if `type` is common
    // More fields will be added here for specific rule types
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            input: InputConfig::Stdin,
            output: OutputConfig {
                format: "json".to_string(),
                path: None,
            },
            rules: Vec::new(),
        }
    }
}
