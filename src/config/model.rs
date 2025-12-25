use serde::Deserialize;
use std::collections::HashMap;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub input: InputConfig,
    pub output: OutputConfig,
    pub mapping: MappingConfig,
}

#[derive(Debug, Deserialize)]
pub struct InputConfig {
    #[serde(rename = "type")]
    pub input_type: InputType,
    pub path: String,
    pub has_headers: Option<bool>,
    pub delimiter: Option<char>,
}

#[derive(Debug, Deserialize)]
pub struct OutputConfig {
    #[serde(rename = "type")]
    pub output_type: OutputType,
    pub path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputType {
    Csv,
    Jsonl,
    Json,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputType {
    Jsonl,
    Csv,
    Json,
}

#[derive(Debug, Deserialize)]
pub struct MappingConfig {
    pub fields: HashMap<String, String>,
    pub derived: Option<HashMap<String, DerivedRule>>,
}

#[derive(Debug, Deserialize)]
pub struct DerivedRule {
    pub op: String,
    pub field: String,
    pub value: Value,
}
