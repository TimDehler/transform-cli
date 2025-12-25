use crate::config::model::MappingConfig;
use serde_json::{Map, Value};

pub fn map_fields(input: &Value, config: &MappingConfig) -> Value {
    match input {
        Value::Array(arr) => {
            // Process array of objects
            let mut output_array = Vec::new();

            for item in arr {
                if let Value::Object(obj) = item {
                    let mapped_object = map_single_object(obj, &config.fields);
                    output_array.push(Value::Object(mapped_object));
                } else {
                    // If array item is not an object, keep it as is
                    output_array.push(item.clone());
                }
            }

            Value::Array(output_array)
        }

        Value::Object(obj) => {
            // Process single object
            let mapped_object = map_single_object(obj, &config.fields);
            Value::Object(mapped_object)
        }

        _ => input.clone(),
    }
}

fn map_single_object(
    input_obj: &Map<String, Value>,
    field_mapping: &std::collections::HashMap<String, String>,
) -> Map<String, Value> {
    let mut output_obj = Map::new();

    // Apply field mappings
    for (old_field, new_field) in field_mapping {
        if let Some(value) = input_obj.get(old_field) {
            output_obj.insert(new_field.clone(), value.clone());
        } else {
            // If old_field doesn't exist, insert null
            output_obj.insert(new_field.clone(), Value::Null);
        }
    }

    // Optional: Preserve unmapped fields
    // Uncomment this if you want to keep fields that aren't in the mapping

    for (key, value) in input_obj {
        if !field_mapping.contains_key(key) {
            output_obj.insert(key.clone(), value.clone());
        }
    }

    output_obj
}
