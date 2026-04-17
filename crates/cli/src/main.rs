use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use rasterfox_core::{ConversionOptions, MetadataMode, OutputFormat, convert_to_directory, expand_inputs};

#[derive(Parser, Debug)]
#[command(name = "rasterfox", about = "Convert Sony ARW and other supported RAW files to JPG or PNG")]
struct Cli {
  #[arg(required = true, value_name = "INPUT")]
  inputs: Vec<PathBuf>,

  #[arg(short, long, value_name = "DIR")]
  output_dir: Option<PathBuf>,

  #[arg(short, long, value_enum, default_value_t = CliFormat::Jpg)]
  format: CliFormat,

  #[arg(short = 'q', long, default_value_t = 92)]
  quality: u8,

  #[arg(long, value_enum, default_value_t = CliMetadataMode::SidecarXmp)]
  metadata: CliMetadataMode,

  #[arg(long)]
  overwrite: bool,

  #[arg(short, long)]
  recursive: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CliFormat {
  Jpg,
  Png,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum CliMetadataMode {
  None,
  SidecarXmp,
}

impl From<CliFormat> for OutputFormat {
  fn from(value: CliFormat) -> Self {
    match value {
      CliFormat::Jpg => Self::Jpg,
      CliFormat::Png => Self::Png,
    }
  }
}

impl From<CliMetadataMode> for MetadataMode {
  fn from(value: CliMetadataMode) -> Self {
    match value {
      CliMetadataMode::None => Self::None,
      CliMetadataMode::SidecarXmp => Self::SidecarXmp,
    }
  }
}

fn main() {
  let cli = Cli::parse();
  let options = ConversionOptions {
    format: cli.format.into(),
    jpeg_quality: cli.quality,
    metadata_mode: cli.metadata.into(),
    overwrite: cli.overwrite,
  };

  let inputs = match expand_inputs(&cli.inputs, cli.recursive) {
    Ok(inputs) => inputs,
    Err(error) => {
      eprintln!("error: {error}");
      std::process::exit(1);
    }
  };

  let mut failures = Vec::new();

  for input in inputs {
    match convert_to_directory(&input, cli.output_dir.as_deref(), &options) {
      Ok(summary) => {
        println!(
          "converted {} -> {} ({}x{}, {} {})",
          summary.input_path.display(),
          summary.output_path.display(),
          summary.width,
          summary.height,
          summary.camera_make,
          summary.camera_model,
        );
        if let Some(sidecar) = summary.sidecar_path {
          println!("metadata  {}", sidecar.display());
        }
      }
      Err(error) => {
        failures.push((input, error.to_string()));
      }
    }
  }

  if !failures.is_empty() {
    for (path, error) in &failures {
      eprintln!("failed {}: {}", path.display(), error);
    }
    std::process::exit(1);
  }
}
