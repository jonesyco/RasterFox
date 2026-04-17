use std::path::PathBuf;

use rasterfox_core::{ConversionOptions, ConversionSummary, MetadataMode, OutputFormat, convert_to_directory, expand_inputs};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertRequest {
  inputs: Vec<String>,
  output_dir: Option<String>,
  format: OutputFormat,
  jpeg_quality: u8,
  metadata_mode: MetadataMode,
  overwrite: bool,
  recursive: bool,
}

#[tauri::command]
fn perform_conversion(request: ConvertRequest) -> Result<Vec<ConversionSummary>, String> {
  let inputs: Vec<PathBuf> = request.inputs.iter().map(PathBuf::from).collect();
  let expanded = expand_inputs(&inputs, request.recursive).map_err(|error| error.to_string())?;
  let output_dir = request.output_dir.as_deref().map(PathBuf::from);
  let options = ConversionOptions {
    format: request.format,
    jpeg_quality: request.jpeg_quality,
    metadata_mode: request.metadata_mode,
    overwrite: request.overwrite,
  };

  let mut results = Vec::with_capacity(expanded.len());
  for input in expanded {
    let summary = convert_to_directory(&input, output_dir.as_deref(), &options).map_err(|error| error.to_string())?;
    results.push(summary);
  }

  Ok(results)
}

pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .invoke_handler(tauri::generate_handler![perform_conversion])
    .run(tauri::generate_context!())
    .expect("error while running RasterFox desktop app");
}
