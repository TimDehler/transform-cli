use csv::ReaderBuilder;
use serde_json::{Map, Value};
use std::fs::File;

pub fn csv_reader(path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let mut reader = ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path)?;

    let headers = reader.headers()?.clone();
    let mut records = Vec::new();
    
     for record in reader.records() {
        let record = record?;
        let mut map = Map::new();
        
        // Convert each CSV row to a JSON object
        for (i, field) in record.iter().enumerate() {
            if let Some(header) = headers.get(i) {
                map.insert(header.to_string(), Value::String(field.to_string()));
            }
        }
        records.push(Value::Object(map));
    }
    
    Ok(Value::Array(records))
}