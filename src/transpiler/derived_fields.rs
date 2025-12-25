use serde_json::Value;
use crate::config::model::MappingConfig;
use crate::transpiler::nested_helpers::{get_nested_field, set_nested_field};
use serde_json::Map;

pub fn map_derived_fields(data: &Value, config: &MappingConfig) -> Value {
    match data {
        Value::Object(map) => {
            let mut new_map = map.clone();
            
            if let Some(derived_rules) = &config.derived {
                for (new_field, derived_config) in derived_rules {
                    let result = evaluate_condition(data, derived_config);
                    
                    if new_field.contains('.') {
                        // Use nested helper for output paths with dots
                        set_nested_field(&mut new_map, new_field, Value::Bool(result));
                    } else {
                        // Simple field assignment
                        new_map.insert(new_field.clone(), Value::Bool(result));
                    }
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

fn evaluate_condition(data: &Value, derived_config: &crate::config::model::DerivedRule) -> bool {
    // Use nested field helper to get the value (supports both flat and nested paths)
    let field_value = match get_nested_field(data, &derived_config.field) {
        Some(value) => value,
        None => return false, // Field doesn't exist, condition is false
    };
    
    // Evaluate based on the operation
    match derived_config.op.as_str() {
        "gt" => compare_gt(&field_value, &derived_config.value),
        "lt" => compare_lt(&field_value, &derived_config.value),
        "eq" => compare_eq(&field_value, &derived_config.value),
        "gte" => compare_gte(&field_value, &derived_config.value),
        "lte" => compare_lte(&field_value, &derived_config.value),
        _ => false, // Unknown operation
    }
}

fn compare_gt(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::String(a), Value::String(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a_num > b_num
        }
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) > b.as_f64().unwrap_or(0.0)
        }
        (Value::String(a), Value::Number(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            a_num > b.as_f64().unwrap_or(0.0)
        }
        (Value::Number(a), Value::String(b)) => {
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a.as_f64().unwrap_or(0.0) > b_num
        }
        _ => false,
    }
}

fn compare_lt(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::String(a), Value::String(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a_num < b_num
        }
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) < b.as_f64().unwrap_or(0.0)
        }
        (Value::String(a), Value::Number(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            a_num < b.as_f64().unwrap_or(0.0)
        }
        (Value::Number(a), Value::String(b)) => {
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a.as_f64().unwrap_or(0.0) < b_num
        }
        _ => false,
    }
}

fn compare_eq(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) == b.as_f64().unwrap_or(0.0)
        }
        (Value::String(a), Value::Number(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(f64::NAN);
            !a_num.is_nan() && a_num == b.as_f64().unwrap_or(0.0)
        }
        (Value::Number(a), Value::String(b)) => {
            let b_num = b.parse::<f64>().unwrap_or(f64::NAN);
            !b_num.is_nan() && a.as_f64().unwrap_or(0.0) == b_num
        }
        _ => field_value == target_value, // Fallback to direct comparison
    }
}

fn compare_gte(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::String(a), Value::String(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a_num >= b_num
        }
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) >= b.as_f64().unwrap_or(0.0)
        }
        (Value::String(a), Value::Number(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            a_num >= b.as_f64().unwrap_or(0.0)
        }
        (Value::Number(a), Value::String(b)) => {
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a.as_f64().unwrap_or(0.0) >= b_num
        }
        _ => false,
    }
}

fn compare_lte(field_value: &Value, target_value: &Value) -> bool {
    match (field_value, target_value) {
        (Value::String(a), Value::String(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a_num <= b_num
        }
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().unwrap_or(0.0) <= b.as_f64().unwrap_or(0.0)
        }
        (Value::String(a), Value::Number(b)) => {
            let a_num = a.parse::<f64>().unwrap_or(0.0);
            a_num <= b.as_f64().unwrap_or(0.0)
        }
        (Value::Number(a), Value::String(b)) => {
            let b_num = b.parse::<f64>().unwrap_or(0.0);
            a.as_f64().unwrap_or(0.0) <= b_num
        }
        _ => false,
    }
}