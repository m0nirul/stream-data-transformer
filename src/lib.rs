//! Core library for stream-data-transformer.
//! Provides logic for defining transformation rules and processing data streams.

use serde::{Deserialize, Serialize};
use regex::Regex;
use std::collections::HashMap;

// -- Rule Definition Structures ---

/// Represents a single transformation rule.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TransformationRule {
    /// Unique name for the rule.
    pub name: String,
    /// Pattern to match lines (optional). If not present, applies to all lines.
    pub line_pattern: Option<String>,
    /// Field extraction method.
    pub extraction: ExtractionMethod,
    /// Optional filters to apply on extracted fields.
    pub filters: Option<Vec<FilterRule>>,
    /// Defines how output fields are constructed.
    pub output_mapping: HashMap<String, OutputFieldSource>,
}

/// Defines how fields are extracted from a line.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(untagged)]
pub enum ExtractionMethod {
    /// Extract fields using a regular expression.
    Regex { pattern: String, field_names: Vec<String> },
    /// Extract fields using a delimiter.
    Delimiter { delimiter: String, field_names: Vec<String> },
}

/// Defines a filtering condition based on a field's value.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FilterRule {
    pub field: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value, // Use serde_json::Value to handle different types
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum FilterOperator {
    #[serde(rename = "eq")]
    Equals,
    #[serde(rename = "ne")]
    NotEquals,
    #[serde(rename = "gt")]
    GreaterThan,
    #[serde(rename = "lt")]
    LessThan,
    #[serde(rename = "contains")]
    Contains,
    #[serde(rename = "matches")]
    MatchesRegex,
}

/// Defines the source for an output field.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(untagged)]
pub enum OutputFieldSource {
    /// Use a directly extracted field.
    Field(String),
    /// Use a static string value.
    Literal(String),
}

/// Full configuration for the transformer, containing multiple rules.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub rules: Vec<TransformationRule>,
    pub default_output_format: Option<OutputFormat>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Csv,
    Plaintext, // Custom format, for later implementation
}

// --- Core Transformation Logic ---

pub struct StreamTransformer {
    config: Config,
    compiled_regexes: HashMap<String, Regex>, // Cache compiled regexes
}

impl StreamTransformer {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let mut compiled_regexes = HashMap::new();
        for rule in &config.rules {
            if let Some(pattern_str) = &rule.line_pattern {
                compiled_regexes.insert(pattern_str.clone(), Regex::new(pattern_str)?);
            }
            if let ExtractionMethod::Regex { pattern, .. } = &rule.extraction {
                compiled_regexes.insert(pattern.clone(), Regex::new(pattern)?);
            }
            if let Some(filters) = &rule.filters {
                for filter in filters {
                    if let FilterOperator::MatchesRegex = filter.operator {
                        if let Some(pattern_str) = filter.value.as_str() {
                            compiled_regexes.insert(pattern_str.to_string(), Regex::new(pattern_str)?);
                        }
                    }
                }
            }
        }
        Ok(Self { config, compiled_regexes })
    }

    /// Processes a single line of input based on the configured rules.
    /// Returns an optional HashMap representing the transformed record, or None if filtered out.
    pub fn process_line(&self, line: &str) -> anyhow::Result<Option<HashMap<String, String>>> {
        for rule in &self.config.rules {
            // 1. Line pattern matching
            if let Some(pattern_str) = &rule.line_pattern {
                if !self.compiled_regexes.get(pattern_str).unwrap().is_match(line) {
                    continue; // Line doesn't match this rule's pattern
                }
            }

            // 2. Field Extraction
            let mut extracted_fields = match &rule.extraction {
                ExtractionMethod::Regex { pattern, field_names } => {
                    let re = self.compiled_regexes.get(pattern).unwrap();
                    let caps = re.captures(line);
                    match caps {
                        Some(caps) => {
                            let mut fields = HashMap::new();
                            for (i, name) in field_names.iter().enumerate() {
                                if let Some(matched_value) = caps.get(i + 1) { // Group 0 is the full match
                                    fields.insert(name.clone(), matched_value.as_str().to_string());
                                } else {
                                    fields.insert(name.clone(), String::new()); // Insert empty string for unmatched optional groups
                                }
                            }
                            fields
                        }
                        None => continue, // No match, try next rule
                    }
                },
                ExtractionMethod::Delimiter { delimiter, field_names } => {
                    let parts: Vec<&str> = line.split(delimiter).collect();
                    let mut fields = HashMap::new();
                    for (i, name) in field_names.iter().enumerate() {
                        if let Some(value) = parts.get(i) {
                            fields.insert(name.clone(), value.to_string());
                        } else {
                            fields.insert(name.clone(), String::new()); // Missing field
                        }
                    }
                    fields
                },
            };

            // 3. Conditional Record Filtering
            let mut record_is_filtered = false;
            if let Some(filters) = &rule.filters {
                for filter in filters {
                    let field_value = extracted_fields.get(&filter.field).map_or("", |s| s.as_str());
                    let filter_match = match filter.operator {
                        FilterOperator::Equals => field_value == filter.value.as_str().unwrap_or(""),
                        FilterOperator::NotEquals => field_value != filter.value.as_str().unwrap_or(""),
                        FilterOperator::GreaterThan => {
                            // Basic numeric comparison, convert to f64 for simplicity
                            if let (Ok(fv), Some(filter_v)) = (field_value.parse::<f64>(), filter.value.as_f64()) {
                                fv > filter_v
                            } else { false }
                        },
                        FilterOperator::LessThan => {
                            if let (Ok(fv), Some(filter_v)) = (field_value.parse::<f64>(), filter.value.as_f64()) {
                                fv < filter_v
                            } else { false }
                        },
                        FilterOperator::Contains => field_value.contains(filter.value.as_str().unwrap_or("")),
                        FilterOperator::MatchesRegex => {
                            if let Some(pattern_str) = filter.value.as_str() {
                                self.compiled_regexes.get(pattern_str).unwrap().is_match(field_value)
                            } else { false }
                        }
                    };
                    if !filter_match {
                        record_is_filtered = true;
                        break;
                    }
                }
            }

            if record_is_filtered {
                continue; // This line was filtered out by this rule, try next rule
            }

            // 4. Field Manipulation and Output Mapping
            let mut output_record = HashMap::new();
            for (output_field_name, source) in &rule.output_mapping {
                match source {
                    OutputFieldSource::Field(source_field_name) => {
                        if let Some(value) = extracted_fields.get(source_field_name) {
                            output_record.insert(output_field_name.clone(), value.clone());
                        } else {
                            output_record.insert(output_field_name.clone(), String::new()); // Missing source field
                        }
                    },
                    OutputFieldSource::Literal(value) => {
                        output_record.insert(output_field_name.clone(), value.clone());
                    },
                }
            }
            return Ok(Some(output_record)); // Return the first successful transformation
        }

        Ok(None) // No rule matched or all matches were filtered out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_yaml;

    fn create_test_config() -> Config {
        Config {
            rules: vec![
                TransformationRule {
                    name: "nginx_access_log".to_string(),
                    line_pattern: Some(r"^(\S+) \S+ \S+ \[([^\]]+)\] \"([^"]+)\" (\d+) (\d+|-)$".to_string()),
                    extraction: ExtractionMethod::Regex {
                        pattern: r"^(\S+) \S+ \S+ \[([^\]]+)\] \"([^"]+)\" (\d+) (\d+|-)$".to_string(),
                        field_names: vec![
                            "ip".to_string(),
                            "timestamp".to_string(),
                            "request".to_string(),
                            "status".to_string(),
                            "size".to_string(),
                        ],
                    },
                    filters: Some(vec![
                        FilterRule {
                            field: "status".to_string(),
                            operator: FilterOperator::NotEquals,
                            value: serde_json::Value::String("404".to_string()),
                        },
                        FilterRule {
                            field: "request".to_string(),
                            operator: FilterOperator::Contains,
                            value: serde_json::Value::String("/api/".to_string()),
                        },
                    ]),
                    output_mapping: {
                        let mut map = HashMap::new();
                        map.insert("client_ip".to_string(), OutputFieldSource::Field("ip".to_string()));
                        map.insert("req_time".to_string(), OutputFieldSource::Field("timestamp".to_string()));
                        map.insert("req_path".to_string(), OutputFieldSource::Field("request".to_string()));
                        map.insert("http_status".to_string(), OutputFieldSource::Field("status".to_string()));
                        map.insert("data_size".to_string(), OutputFieldSource::Field("size".to_string()));
                        map.insert("log_type".to_string(), OutputFieldSource::Literal("access".to_string()));
                        map
                    },
                },
                TransformationRule {
                    name: "generic_log_error".to_string(),
                    line_pattern: Some(r"^\\[ERROR\\] (.+)$".to_string()),
                    extraction: ExtractionMethod::Regex {
                        pattern: r"^\\[ERROR\\] (.+)$".to_string(),
                        field_names: vec!["message".to_string()],
                    },
                    filters: None,
                    output_mapping: {
                        let mut map = HashMap::new();
                        map.insert("level".to_string(), OutputFieldSource::Literal("ERROR".to_string()));
                        map.insert("error_message".to_string(), OutputFieldSource::Field("message".to_string()));
                        map
                    },
                }
            ],
            default_output_format: Some(OutputFormat::Json),
        }
    }

    #[test]
    fn test_transformer_nginx_match_and_filter() -> anyhow::Result<()> {
        let config = create_test_config();
        let transformer = StreamTransformer::new(config)?;

        let line = r#"127.0.0.1 - - [10/Oct/2023:14:00:00 +0000] "GET /api/status HTTP/1.1" 200 1234"#;
        let result = transformer.process_line(line)?;
        assert!(result.is_some());
        let record = result.unwrap();
        assert_eq!(record["client_ip"], "127.0.0.1");
        assert_eq!(record["http_status"], "200");
        assert_eq!(record["req_path"], "GET /api/status HTTP/1.1");
        assert_eq!(record["log_type"], "access");

        // Should be filtered out by status 404
        let filtered_line_status = r#"127.0.0.1 - - [10/Oct/2023:14:00:00 +0000] "GET /nonexistent HTTP/1.1" 404 1234"#;
        let result_status = transformer.process_line(filtered_line_status)?;
        assert!(result_status.is_none());

        // Should be filtered out by not containing /api/
        let filtered_line_request = r#"127.0.0.1 - - [10/Oct/2023:14:00:00 +0000] "GET /dashboard HTTP/1.1" 200 1234"#;
        let result_request = transformer.process_line(filtered_line_request)?;
        assert!(result_request.is_none());

        Ok(())
    }

    #[test]
    fn test_transformer_error_log_match() -> anyhow::Result<()> {
        let config = create_test_config();
        let transformer = StreamTransformer::new(config)?;

        let line = r#"[ERROR] Something went wrong in processing."#;
        let result = transformer.process_line(line)?;
        assert!(result.is_some());
        let record = result.unwrap();
        assert_eq!(record["level"], "ERROR");
        assert_eq!(record["error_message"], "Something went wrong in processing.");

        Ok(())
    }

    #[test]
    fn test_no_match() -> anyhow::Result<()> {
        let config = create_test_config();
        let transformer = StreamTransformer::new(config)?;

        let line = "Just a random line that doesn't match any rule.";
        let result = transformer.process_line(line)?;
        assert!(result.is_none());

        Ok(())
    }
}
