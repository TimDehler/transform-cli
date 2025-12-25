use serde_json::Value;
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path;

pub fn csv_writer(data: &Value, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let headers = match data {
        Value::Array(arr) if !arr.is_empty() => {
            if let Value::Object(map) = &arr[0] {
                map.keys().cloned().collect::<Vec<String>>()
            } else {
                return Ok(()); // Empty or invalid data
            }
        }
        _ => return Ok(()), // Not an array or empty
    };

    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    
    // Write headers with proper CSV escaping
    let header_line = headers.iter()
        .map(|h| escape_csv_field(h))
        .collect::<Vec<String>>()
        .join(",");
    writer.write_all(header_line.as_bytes())?;
    writer.write_all(b"\n")?; // Add missing newline
    
    // Write records
    if let Value::Array(arr) = data {
        for item in arr {
            if let Value::Object(map) = item {
                let mut row = Vec::new();
                for header in &headers {
                    let value = map.get(header).unwrap_or(&Value::Null);
                    let cell = match value {
                        Value::String(s) => escape_csv_field(s),
                        Value::Number(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Null => String::new(),
                        _ => escape_csv_field(&serde_json::to_string(value).unwrap_or_default()),
                    };
                    row.push(cell);
                }
                writer.write_all(row.join(",").as_bytes())?;
                writer.write_all(b"\n")?;
            }
        }
    }
    
    writer.flush()?; // Ensure data is written
    Ok(())
}

// Helper function for proper CSV field escaping
fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace("\"", "\"\""))
    } else {
        field.to_string()
    }
}
