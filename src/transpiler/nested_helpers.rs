use serde_json::{Map, Value};

pub fn get_nested_field(obj: &Value, path: &str) -> Option<Value> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = obj;
    
    for part in parts {
        current = match current {
            Value::Object(map) => {
                // Check if this is array access syntax
                if let Some((field, index)) = parse_array_access(part) {
                    let array_field = map.get(field)?;
                    if let Value::Array(arr) = array_field {
                        arr.get(index)?
                    } else {
                        return None;
                    }
                } else {
                    map.get(part)?
                }
            }
            Value::Array(arr) => {
                // Direct array index access
                let index = part.parse::<usize>().ok()?;
                arr.get(index)?
            }
            _ => return None,
        };
    }
    
    Some(current.clone())
}

pub fn set_nested_field(obj: &mut Map<String, Value>, path: &str, value: Value) {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = obj;
    
    for (i, part) in parts.iter().enumerate() {
        if i == parts.len() - 1 {
            // Last part - insert the value
            current.insert(part.to_string(), value);
            return;
        }
        
        // Handle navigation in a single step to avoid borrowing conflicts
        let key = part.to_string();
        if !current.contains_key(&key) {
            current.insert(key.clone(), Value::Object(Map::new()));
        }
        
        // Get the next level - this must succeed since we just ensured it exists
        match current.get_mut(&key).unwrap() {
            Value::Object(map) => current = map,
            other => {
                // Replace non-object with object
                *other = Value::Object(Map::new());
                current = other.as_object_mut().unwrap();
            }
        }
    }
}

fn parse_array_access(part: &str) -> Option<(&str, usize)> {
    // Parse "items[0]" -> ("items", 0)
    if let Some(start) = part.find('[') {
        if let Some(end) = part.find(']') {
            let field = &part[..start];
            let index_str = &part[start + 1..end];
            if let Ok(index) = index_str.parse::<usize>() {
                return Some((field, index));
            }
        }
    }
    None
}