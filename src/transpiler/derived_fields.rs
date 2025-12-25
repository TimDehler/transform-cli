use serde_json::Value;
use crate::config::model::MappingConfig;

pub fn map_derived_fields(data: &Value, config: &MappingConfig) -> Value {
    match data {
        Value::Object(map) => {
            let mut new_map = map.clone();
            
            if let Some(derived_rules) = &config.derived {
                for (new_field, derived_config) in derived_rules {
                    let result = evaluate_condition(map, derived_config);
                    new_map.insert(new_field.clone(), Value::Bool(result));
                }
            }
            
            Value::Object(new_map)
        }
        Value::Array(arr) => {
            let new_arr: Vec<Value> = arr.iter()
                .map(|item| map_derived_fields(item, config))
                .collect();
            Value::Array(new_arr)
        }
        _ => data.clone(),
    }
}

fn evaluate_condition(map: &serde_json::Map<String, Value>, derived_config: &crate::config::model::DerivedRule) -> bool {
    // Get the value of the field we're evaluating
    let field_value = match map.get(&derived_config.field) {
        Some(value) => value,
        None => return false, // Field doesn't exist, condition is false
    };
    
    // Evaluate based on the operation
    match derived_config.op.as_str() {
        "gt" => compare_gt(field_value, &derived_config.value),
        "lt" => compare_lt(field_value, &derived_config.value),
        "eq" => compare_eq(field_value, &derived_config.value),
        "gte" => compare_gte(field_value, &derived_config.value),
        "lte" => compare_lte(field_value, &derived_config.value),
        _ => false, // Unknown operation
    }
}

fn compare_gt(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) > b.as_f64().unwrap_or(0.0)
        }
        _ => false,
    }
}

fn compare_lt(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) < b.as_f64().unwrap_or(0.0)
        }
        _ => false,
    }
}

fn compare_eq(field_value: &Value, target_value: &Value) -> bool {
    field_value == target_value
}

fn compare_gte(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) >= b.as_f64().unwrap_or(0.0)
        }
        _ => false,
    }
}

fn compare_lte(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) <= b.as_f64().unwrap_or(0.0)
        }
        _ => false,
    }
}