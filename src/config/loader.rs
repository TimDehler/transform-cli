use std::{fs::File, io::BufReader};
use crate::config::model::AppConfig;

pub fn load_config(path: &str) -> Result<AppConfig, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(serde_json::from_reader(reader)?)
}
