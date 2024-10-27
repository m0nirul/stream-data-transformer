# stream-data-transformer

A Rust library and CLI tool for declarative transformation of streaming, line-oriented text data.
Define rules to extract, filter, and transform fields from various text data streams (e.g., logs, structured text files) into structured output like JSON or CSV.

## Features

*   **Declarative Rules:** Define transformation logic using easy-to-read YAML configuration files.
*   **Flexible Input:** Process data from `stdin` or specified input files.
*   **Multiple Outputs:** Generate transformed data in JSON, CSV, or custom plaintext formats.
*   **Field Extraction:** Extract fields using regular expressions or delimiter-based parsing.
*   **Conditional Logic:** Filter records and manipulate fields based on defined conditions.

## Installation

### From Crates.io (Coming Soon)

```bash
cargo install stream-data-transformer
```

### Build from Source

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/stream-data-transformer.git
    cd stream-data-transformer
    ```
2.  **Build the project:**
    ```bash
    cargo build --release
    ```
3.  The executable will be located at `./target/release/stream-data-transformer`.
    You can also run it directly: `cargo run -- [OPTIONS]`

## Usage

### Example Configuration (`rules.yaml`)

```yaml
rules:
  - name: "nginx_access_log"
    line_pattern: '^(\S+) \S+ \S+ \[([^\]]+)\] "([^"]+)" (\d+) (\d+|-)$'
    extraction:
      regex:
        pattern: '^(\S+) \S+ \S+ \[([^\]]+)\] "([^"]+)" (\d+) (\d+|-)$'
        field_names: ["ip", "timestamp", "request", "status", "size"]
    filters:
      - field: "status"
        operator: "ne"
        value: "404"
      - field: "request"
        operator: "contains"
        value: "/api/"
    output_mapping:
      client_ip: { field: "ip" }
      req_time: { field: "timestamp" }
      req_path: { field: "request" }
      http_status: { field: "status" }
      data_size: { field: "size" }
      log_type: { literal: "access" }

  - name: "generic_error_line"
    line_pattern: '^\[ERROR\] (.+)$'
    extraction:
      regex:
        pattern: '^\[ERROR\] (.+)$'
        field_names: ["message"]
    output_mapping:
      level: { literal: "ERROR" }
      error_message: { field: "message" }

default_output_format: json
```

### Running the CLI

1.  **Create some sample input data** (`input.log`):
    ```log
    192.168.1.1 - - [10/Nov/2023:10:00:00 +0000] "GET /api/users HTTP/1.1" 200 123
    192.168.1.2 - - [10/Nov/2023:10:00:05 +0000] "GET /dashboard HTTP/1.1" 200 456
    [INFO] Application started.
    [ERROR] Failed to connect to database.
    192.168.1.3 - - [10/Nov/2023:10:00:10 +0000] "GET /api/status HTTP/1.1" 404 0
    ```

2.  **Process a file and output to stdout (JSON by default):**
    ```bash
    cargo run --release -- -c rules.yaml -i input.log
    ```
    *Expected output (formatted for readability, actual output is single-line JSON entries in an array):*
    ```json
    [
      {
        "client_ip": "192.168.1.1",
        "data_size": "123",
        "http_status": "200",
        "log_type": "access",
        "req_path": "GET /api/users HTTP/1.1",
        "req_time": "10/Nov/2023:10:00:00 +0000"
      },
      {
        "error_message": "Failed to connect to database.",
        "level": "ERROR"
      }
    ]
    ```
    *(Note: The second nginx log entry and the INFO log entry are filtered out by the rules).* 

3.  **Process from `stdin` and output to a CSV file:**
    ```bash
    cat input.log | cargo run --release -- -c rules.yaml -f Csv -o output.csv
    ```
    This will create `output.csv` with the transformed data.

4.  **Process from `stdin` and output to `stdout` as plaintext:**
    ```bash
    echo "[ERROR] Disk full." | cargo run --release -- -c rules.yaml -f Plaintext
    ```
    *Expected output:*
    ```
    level="ERROR" error_message="Disk full."
    ```
