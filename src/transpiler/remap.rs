use crate::config::model::MappingConfig;
use crate::transpiler::derived_fields::map_derived_fields;
use crate::transpiler::field_mapper::map_fields;
use serde_json::Value;

pub fn remap(data: &Value, config: &MappingConfig) -> Value {
    // Step 1: Add derived fields first (using original field names)
    let derived_data = map_derived_fields(data, config);
    
    // Step 2: Apply field mapping (rename fields)
    let final_data = map_fields(&derived_data, config);
    
    final_data
}