pub mod field_mapper;
pub mod remap;
pub mod derived_fields;

// Re-export for easier access
pub use field_mapper::map_fields;
pub use remap::remap;
pub use derived_fields::map_derived_fields;

use crate::config::model;
