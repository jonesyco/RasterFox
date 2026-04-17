use std::ffi::OsStr;
use std::fs;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, DynamicImage, ImageFormat};
use rawler::imgop::develop::RawDevelop;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
  Jpg,
  Png,
}

impl OutputFormat {
  pub fn extension(self) -> &'static str {
    match self {
      Self::Jpg => "jpg",
      Self::Png => "png",
    }
  }
}

impl std::fmt::Display for OutputFormat {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(self.extension())
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MetadataMode {
  None,
  SidecarXmp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionOptions {
  pub format: OutputFormat,
  pub jpeg_quality: u8,
  pub metadata_mode: MetadataMode,
  pub overwrite: bool,
}

impl Default for ConversionOptions {
  fn default() -> Self {
    Self {
      format: OutputFormat::Jpg,
      jpeg_quality: 92,
      metadata_mode: MetadataMode::SidecarXmp,
      overwrite: false,
    }
  }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversionSummary {
  pub input_path: PathBuf,
  pub output_path: PathBuf,
  pub sidecar_path: Option<PathBuf>,
  pub format: OutputFormat,
  pub width: u32,
  pub height: u32,
  pub camera_make: String,
  pub camera_model: String,
}

#[derive(Debug, Error)]
pub enum RasterFoxError {
  #[error("Input path does not exist: {0}")]
  MissingInput(PathBuf),
  #[error("Unsupported RAW file extension for: {0}")]
  UnsupportedInput(PathBuf),
  #[error("No supported RAW files were found in the provided inputs")]
  NoSupportedInputs,
  #[error("Output file already exists: {0}")]
  OutputExists(PathBuf),
  #[error("JPEG quality must be between 1 and 100, got {0}")]
  InvalidJpegQuality(u8),
  #[error("Failed to decode RAW image {path}: {message}")]
  DecodeFailed { path: PathBuf, message: String },
  #[error("Failed to develop RAW image {path}: {message}")]
  DevelopFailed { path: PathBuf, message: String },
  #[error("Failed to render a dynamic image for {0}")]
  ImageRenderFailed(PathBuf),
  #[error("I/O error at {path}: {message}")]
  Io { path: PathBuf, message: String },
  #[error("Image encoding failed for {path}: {message}")]
  Encode { path: PathBuf, message: String },
}

pub type Result<T> = std::result::Result<T, RasterFoxError>;

pub fn supported_extensions() -> &'static [&'static str] {
  rawler::decoders::supported_extensions()
}

pub fn expand_inputs(inputs: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>> {
  let mut files = Vec::new();

  for input in inputs {
    if !input.exists() {
      return Err(RasterFoxError::MissingInput(input.clone()));
    }

    if input.is_file() {
      if is_supported_raw_file(input) {
        files.push(input.clone());
      } else {
        return Err(RasterFoxError::UnsupportedInput(input.clone()));
      }
      continue;
    }

    let walker = if recursive {
      WalkDir::new(input)
    } else {
      WalkDir::new(input).max_depth(1)
    };

    for entry in walker.into_iter().filter_map(std::result::Result::ok) {
      if entry.file_type().is_file() {
        let path = entry.into_path();
        if is_supported_raw_file(&path) {
          files.push(path);
        }
      }
    }
  }

  files.sort();
  files.dedup();

  if files.is_empty() {
    return Err(RasterFoxError::NoSupportedInputs);
  }

  Ok(files)
}

pub fn convert_to_directory(input: &Path, output_dir: Option<&Path>, options: &ConversionOptions) -> Result<ConversionSummary> {
  if !(1..=100).contains(&options.jpeg_quality) {
    return Err(RasterFoxError::InvalidJpegQuality(options.jpeg_quality));
  }

  if !input.exists() {
    return Err(RasterFoxError::MissingInput(input.to_path_buf()));
  }

  if !is_supported_raw_file(input) {
    return Err(RasterFoxError::UnsupportedInput(input.to_path_buf()));
  }

  let output_path = build_output_path(input, output_dir, options.format);
  if let Some(parent) = output_path.parent() {
    fs::create_dir_all(parent).map_err(|error| RasterFoxError::Io {
      path: parent.to_path_buf(),
      message: error.to_string(),
    })?;
  }

  if output_path.exists() && !options.overwrite {
    return Err(RasterFoxError::OutputExists(output_path));
  }

  let raw_image = rawler::decode_file(input).map_err(|error| RasterFoxError::DecodeFailed {
    path: input.to_path_buf(),
    message: error.to_string(),
  })?;

  let developed = RawDevelop::default()
    .develop_intermediate(&raw_image)
    .map_err(|error| RasterFoxError::DevelopFailed {
      path: input.to_path_buf(),
      message: error.to_string(),
    })?
    .to_dynamic_image()
    .ok_or_else(|| RasterFoxError::ImageRenderFailed(input.to_path_buf()))?;

  write_image(&developed, &output_path, options)?;

  let sidecar_path = match options.metadata_mode {
    MetadataMode::None => None,
    MetadataMode::SidecarXmp => Some(write_xmp_sidecar(
      input,
      &output_path,
      options.format,
      raw_image.clean_make.as_str(),
      raw_image.clean_model.as_str(),
      developed.width(),
      developed.height(),
    )?),
  };

  Ok(ConversionSummary {
    input_path: input.to_path_buf(),
    output_path,
    sidecar_path,
    format: options.format,
    width: developed.width(),
    height: developed.height(),
    camera_make: raw_image.clean_make,
    camera_model: raw_image.clean_model,
  })
}

pub fn build_output_path(input: &Path, output_dir: Option<&Path>, format: OutputFormat) -> PathBuf {
  let stem = input.file_stem().unwrap_or_else(|| OsStr::new("output"));
  let mut file_name = stem.to_os_string();
  file_name.push(".");
  file_name.push(format.extension());

  match output_dir {
    Some(dir) => dir.join(file_name),
    None => input.with_file_name(file_name),
  }
}

pub fn is_supported_raw_file(path: &Path) -> bool {
  let Some(extension) = path.extension().and_then(OsStr::to_str) else {
    return false;
  };

  let upper = extension.to_ascii_uppercase();
  supported_extensions().iter().any(|candidate| *candidate == upper)
}

fn write_image(image: &DynamicImage, output_path: &Path, options: &ConversionOptions) -> Result<()> {
  match options.format {
    OutputFormat::Jpg => write_jpeg(image, output_path, options.jpeg_quality),
    OutputFormat::Png => write_png(image, output_path),
  }
}

fn write_jpeg(image: &DynamicImage, output_path: &Path, quality: u8) -> Result<()> {
  let file = File::create(output_path).map_err(|error| RasterFoxError::Io {
    path: output_path.to_path_buf(),
    message: error.to_string(),
  })?;
  let mut writer = BufWriter::new(file);
  let rgb = image.to_rgb8();
  let mut encoder = JpegEncoder::new_with_quality(&mut writer, quality);
  encoder
    .encode(rgb.as_raw(), rgb.width(), rgb.height(), ColorType::Rgb8.into())
    .map_err(|error| RasterFoxError::Encode {
      path: output_path.to_path_buf(),
      message: error.to_string(),
    })
}

fn write_png(image: &DynamicImage, output_path: &Path) -> Result<()> {
  let file = File::create(output_path).map_err(|error| RasterFoxError::Io {
    path: output_path.to_path_buf(),
    message: error.to_string(),
  })?;
  let mut writer = BufWriter::new(file);
  image.write_to(&mut writer, ImageFormat::Png).map_err(|error| RasterFoxError::Encode {
    path: output_path.to_path_buf(),
    message: error.to_string(),
  })
}

fn write_xmp_sidecar(
  input_path: &Path,
  output_path: &Path,
  format: OutputFormat,
  camera_make: &str,
  camera_model: &str,
  width: u32,
  height: u32,
) -> Result<PathBuf> {
  let sidecar_path = output_path.with_extension("xmp");
  let sidecar = format!(
    "<?xpacket begin=\"﻿\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n  <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n    <rdf:Description\n      rdf:about=\"\"\n      xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n      xmlns:exif=\"http://ns.adobe.com/exif/1.0/\"\n      xmlns:tiff=\"http://ns.adobe.com/tiff/1.0/\"\n      xmlns:rasterfox=\"https://rasterfox.app/ns/1.0/\"\n      dc:format=\"image/{format_name}\"\n      tiff:Make=\"{camera_make}\"\n      tiff:Model=\"{camera_model}\"\n      exif:PixelXDimension=\"{width}\"\n      exif:PixelYDimension=\"{height}\"\n      rasterfox:SourceFile=\"{source_file}\"\n      rasterfox:ConvertedFile=\"{converted_file}\" />\n  </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>\n",
    format_name = format,
    camera_make = escape_xml(camera_make),
    camera_model = escape_xml(camera_model),
    width = width,
    height = height,
    source_file = escape_xml(&input_path.to_string_lossy()),
    converted_file = escape_xml(&output_path.to_string_lossy()),
  );

  fs::write(&sidecar_path, sidecar).map_err(|error| RasterFoxError::Io {
    path: sidecar_path.clone(),
    message: error.to_string(),
  })?;

  Ok(sidecar_path)
}

fn escape_xml(value: &str) -> String {
  value
    .replace('&', "&amp;")
    .replace('<', "&lt;")
    .replace('>', "&gt;")
    .replace('"', "&quot;")
    .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
  use super::{MetadataMode, OutputFormat, build_output_path};
  use std::path::Path;

  #[test]
  fn output_path_uses_requested_extension() {
    let path = build_output_path(Path::new("sample.ARW"), None, OutputFormat::Png);
    assert_eq!(path, Path::new("sample.png"));
  }

  #[test]
  fn metadata_mode_serializes_as_kebab_case() {
    let json = serde_json::to_string(&MetadataMode::SidecarXmp).unwrap();
    assert_eq!(json, "\"sidecar-xmp\"");
  }
}
