use crate::config::model::{AppConfig, InputType, OutputType};
use crate::io::readers::{
    csv_reader::csv_reader, json_reader::json_reader, jsonl_reader::jsonl_reader,
};
use crate::io::writers::{
    csv_writer::csv_writer, json_writer::json_writer, jsonl_writer::jsonl_writer,
};
use crate::transpiler::remap::remap;

fn write_output(
    data: &serde_json::Value,
    output_type: &OutputType,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match output_type {
        OutputType::Json => {
            println!("Writing JSON output");
            json_writer(data, path)?;
        }
        OutputType::Jsonl => {
            println!("Writing JSONL output");
            jsonl_writer(data, path)?;
        }
        OutputType::Csv => {
            println!("Writing CSV output");
            csv_writer(data, path)?;
        }
    }
    Ok(())
}

pub fn run_pipeline(config: AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let data = match config.input.input_type {
        InputType::Csv => {
            println!("Running CSV pipeline");
            csv_reader(&config.input.path)?
        }
        InputType::Jsonl => {
            println!("Running JSONL pipeline");
            jsonl_reader(&config.input.path)?
        }
        InputType::Json => {
            println!("Running JSON pipeline");
            json_reader(&config.input.path)?
        }
    };

    let remapped_fields = remap(&data, &config.mapping);
    write_output(
        &remapped_fields,
        &config.output.output_type,
        &config.output.path,
    )?;

    Ok(())
}
