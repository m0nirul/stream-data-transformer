use clap::Parser;
use std::io::{self, BufReader, BufRead, Write};
use std::fs::File;
use stream_data_transformer::{Config, StreamTransformer, OutputFormat};
use anyhow::Context;

/// A Rust library and CLI tool for declarative transformation of streaming, line-oriented data.
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// Path to the YAML configuration file defining transformation rules.
    #[clap(short, long, value_parser)]
    config: String,

    /// Input file to process. If not specified, reads from stdin.
    #[clap(short, long, value_parser)]
    input: Option<String>,

    /// Output file to write results. If not specified, writes to stdout.
    #[clap(short, long, value_parser)]
    output: Option<String>,

    /// Output format for the transformed data (overrides config if specified).
    #[clap(short, long, value_parser, value_enum)]
    format: Option<OutputFormat>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // 1. Load Configuration
    let config_content = std::fs::read_to_string(&args.config)
        .with_context(|| format!("Could not read config file: {}", args.config))?;
    let mut config: Config = serde_yaml::from_str(&config_content)
        .with_context(|| format!("Could not parse config file: {}", args.config))?;

    // Override output format if specified via CLI
    if let Some(format_enum) = args.format {
        config.default_output_format = Some(format_enum);
    }

    let output_format = config.default_output_format.unwrap_or(OutputFormat::Json); // Default to JSON

    // 2. Initialize Transformer
    let transformer = StreamTransformer::new(config)
        .context("Failed to initialize StreamTransformer with provided config")?;

    // 3. Setup Input
    let reader: Box<dyn BufRead> = if let Some(input_path) = &args.input {
        let file = File::open(input_path)
            .with_context(|| format!("Could not open input file: {}", input_path))?;
        Box::new(BufReader::new(file))
    } else {
        Box::new(BufReader::new(io::stdin()))
    };

    // 4. Setup Output
    let mut writer: Box<dyn Write> = if let Some(output_path) = &args.output {
        let file = File::create(output_path)
            .with_context(|| format!("Could not create output file: {}", output_path))?;
        Box::new(file)
    } else {
        Box::new(io::stdout())
    };

    // 5. Process Stream
    let mut first_record = true;
    let mut csv_headers_written = false;
    let mut csv_header_fields: Vec<String> = Vec::new();

    for line_result in reader.lines() {
        let line = line_result.context("Failed to read line from input")?;

        if let Some(transformed_record) = transformer.process_line(&line)? {
            match output_format {
                OutputFormat::Json => {
                    if !first_record {
                        writeln!(writer, ",")?; // For JSON array
                    } else {
                        writeln!(writer, "[")?; // Start JSON array
                    }
                    serde_json::to_writer(&mut *writer, &transformed_record)
                        .context("Failed to write JSON record")?;
                    first_record = false;
                },
                OutputFormat::Csv => {
                    if !csv_headers_written {
                        // Collect all unique keys from the first record to form CSV header
                        // This is a basic approach; a more robust solution might require all rules
                        // to define their output fields upfront.
                        csv_header_fields = transformed_record.keys().cloned().collect();
                        csv_header_fields.sort(); // Ensure consistent order
                        writeln!(writer, "{}", csv_header_fields.join(","))?;
                        csv_headers_written = true;
                    }
                    let mut values = Vec::new();
                    for header in &csv_header_fields {
                        // CSV escaping is simplified here; a proper CSV library should be used.
                        let value = transformed_record.get(header).map_or("", |s| s.as_str());
                        values.push(format!("\"{}\"", value.replace('"', "\"\""))); // Basic CSV escaping
                    }
                    writeln!(writer, "{}", values.join(","))?;
                },
                OutputFormat::Plaintext => {
                    // Placeholder for custom plaintext output (e.g., templated string)
                    // For now, just print key=value pairs
                    let formatted_output: Vec<String> = transformed_record.iter()
                        .map(|(k, v)| format!("{}=\"{}\"", k, v))
                        .collect();
                    writeln!(writer, "{}", formatted_output.join(" "))?;
                }
            }
        }
    }

    if output_format == OutputFormat::Json && !first_record {
        writeln!(writer, "\n]")?; // Close JSON array
    }

    Ok(())
}
