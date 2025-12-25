use crate::config::model::MappingConfig;
use crate::transpiler::nested_helpers::{get_nested_field, set_nested_field};
use serde_json::{Map, Value};

pub fn map_fields(input: &Value, config: &MappingConfig) -> Value {
    match input {
        Value::Array(arr) => {
            let mut output_array = Vec::new();
            for item in arr {
                let mapped_item = map_single_value(item, config);
                output_array.push(mapped_item);
            }
            Value::Array(output_array)
        }
        _ => map_single_value(input, config),
    }
}

fn map_single_value(input: &Value, config: &MappingConfig) -> Value {
    let mut output_obj = Map::new();

    // Handle nested field mappings using the helpers
    for (input_path, output_path) in &config.fields {
        if let Some(value) = get_nested_field(input, input_path) {
            if output_path.contains('.') {
                // Use nested helper for output paths with dots
                set_nested_field(&mut output_obj, output_path, value);
            } else {
                // Simple field assignment
                output_obj.insert(output_path.clone(), value);
            }
        } else {
            // Field not found - set as null
            if output_path.contains('.') {
                set_nested_field(&mut output_obj, output_path, Value::Null);
            } else {
                output_obj.insert(output_path.clone(), Value::Null);
            }
        }
    }

    if let Value::Object(input_map) = input {
        preserve_unmapped_fields(input_map, &mut output_obj, config);
    }

    Value::Object(output_obj)
}

fn preserve_unmapped_fields(
    input_map: &Map<String, Value>, 
    output_obj: &mut Map<String, Value>,
    config: &MappingConfig
) {
    for (key, value) in input_map {
        // Only preserve fields that are NOT source fields in the mapping
        let is_source_field = config.fields.contains_key(key);
        
        if !is_source_field {
            match value {
                Value::Object(nested_map) => {
                    // For nested objects, we need to merge properly
                    if let Some(existing) = output_obj.get_mut(key) {
                        if let Value::Object(existing_map) = existing {
                            // Merge into existing nested object
                            for (nested_key, nested_value) in nested_map {
                                existing_map.insert(nested_key.clone(), nested_value.clone());
                            }
                        }
                    } else {
                        // Create new nested object
                        output_obj.insert(key.clone(), value.clone());
                    }
                }
                _ => {
                    output_obj.insert(key.clone(), value.clone());
                }
            }
        }
    }
}