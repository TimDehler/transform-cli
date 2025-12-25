use serde_json::Value;

pub fn jsonl_writer(data: &Value, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    if let Value::Array(arr) = data {
        let mut content = String::new();
        for item in arr {
            content.push_str(&serde_json::to_string(item)?);
            content.push('\n');
        }
        std::fs::write(path, content)?;
    }
    Ok(())
}



