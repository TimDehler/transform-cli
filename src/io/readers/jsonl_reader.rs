use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn jsonl_reader(path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut results = Vec::new();
    
    for line in reader.lines() {
        let line = line?;
        if !line.trim().is_empty() {
            let json: Value = serde_json::from_str(&line)?;
            results.push(json);
        }
    }
    
    Ok(Value::Array(results))
}