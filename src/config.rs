//! Defines the data structures for declarative transformation rules.
//! These structures are designed to be deserialized from configuration files
//! (e.g., YAML or TOML) using `serde`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The top-level configuration for the stream data transformer.
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    /// A list of transformation rules to be applied.
    pub rules: Vec<TransformationRule>,
}

/// Represents a single transformation rule definition.
#[derive(Debug, Deserialize, Serialize)]
pub struct TransformationRule {
    /// A unique name for this rule.
    pub name: String,
    /// An optional description of the rule's purpose.
    #[serde(default)]
    pub description: Option<String>,
    /// Configuration specifying how input lines should be parsed.
    pub input: InputConfig,
    /// An optional map of field names to their definitions for extraction or creation.
    #[serde(default)]
    pub fields: Option<HashMap<String, FieldDefinition>>,
    // TODO: Add `filters: Option<Vec<Filter>>` for conditional processing.
    // TODO: Add `transformations: Option<Vec<Transformation>>` for field manipulation.
    // TODO: Add `output: Option<OutputConfig>` for specifying output format.
}

/// Specifies how input data lines should be parsed into structured records.
#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)] // Allows for flexible YAML structures without a tag field
pub enum InputConfig {
    /// Parses input lines as Comma Separated Values (or other delimiters).
    Csv {
        /// The character used as a delimiter between fields.
        delimiter: char,
        /// Whether the input data includes a header row.
        #[serde(default)]
        has_headers: bool,
    },
    /// Parses input lines using a regular expression.
    Regex {
        /// The regex pattern to match against each line.
        pattern: String,
        /// Optional list of names for regex capture groups to be extracted as fields.
        #[serde(default)]
        capture_groups: Option<Vec<String>>,
    },
    /// Treats each line as a single, untransformed string.
    PlainText,
}

/// Defines how a specific field is sourced or generated within a record.
#[derive(Debug, Deserialize, Serialize)]
pub struct FieldDefinition {
    /// The method used to source the field's value.
    pub source: FieldSource,
    /// An optional default value to use if the field cannot be extracted or is empty.
    #[serde(default)]
    pub default: Option<String>,
    // TODO: Add `type: Option<FieldType>` for type conversion (e.g., `String`, `Int`, `Float`, `Bool`).
    // TODO: Add `format: Option<String>` for output formatting (e.g., date formats).
}

/// Specifies the origin or generation method for a field's value.
#[derive(Debug, Deserialize, Serialize)]
pub enum FieldSource {
    /// Extracts the field from a specific numerical index (e.g., CSV column index).
    Index(usize),
    /// Extracts the field from a named regular expression capture group.
    RegexCapture(String),
    /// Assigns a constant string value to the field.
    Constant(String),
    /// The field's value is derived from an expression involving other fields.
    #[serde(rename = "derived_from")]
    Derived {
        /// A placeholder for an expression that defines how the field is calculated.
        /// This could be a simple reference or a complex formula.
        expression: String,
    },
    // TODO: Add `JsonPath(String)` for JSON input sources.
}
