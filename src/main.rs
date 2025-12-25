mod config;
mod io;
mod pipeline;
mod transpiler;

use config::loader::load_config;
use pipeline::run_pipeline;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Transform CLI");

    // let config = load_config("./transform_configs/csv_config.json")?;
    // let config = load_config("./transform_configs/jsonl_config.json")?;
    let config = load_config("./transform_configs/json_config.json")?;
    run_pipeline(config)?;
    Ok(())
}
