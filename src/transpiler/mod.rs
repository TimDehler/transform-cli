pub mod field_mapper;
pub mod remap;
pub mod derived_fields;
pub mod nested_helpers;

// Re-export for easier access
pub use field_mapper::map_fields;
pub use remap::remap;
pub use derived_fields::map_derived_fields;
pub use nested_helpers::{get_nested_field, set_nested_field};

use crate::config::model;
