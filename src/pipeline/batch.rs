// use rayon::prelude::*;
// use std::io::Write;

// use crate::transform::{
//     record_to_json::record_to_json,
//     mapping::apply_mapping,
//     types::MappingConfig,
// };

// use csv::StringRecord;

// pub fn process_batch(
//     batch: &[StringRecord],
//     headers: &StringRecord,
//     mapping: &MappingConfig,
//     writer: &mut impl Write,
// ) -> Result<(), Box<dyn std::error::Error>> {

//     let lines: Vec<String> = batch
//         .par_iter()
//         .map(|record| {
//             let input = record_to_json(record, headers);
//             let mapped = apply_mapping(&input, mapping)?;
//             serde_json::to_string(&mapped).map_err(|e| e.to_string())
//         })
//         .collect::<Result<Vec<_>, _>>()?;

//     for line in lines {
//         writeln!(writer, "{}", line)?;
//     }

//     Ok(())
// }
