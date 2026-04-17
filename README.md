# RasterFox

[![CI](https://img.shields.io/badge/CI-GitHub_Actions-2088FF?logo=githubactions&logoColor=white)](.github/workflows/ci.yml)
[![Release CLI](https://img.shields.io/badge/Release-CLI-6366f1?logo=github&logoColor=white)](.github/workflows/release-cli.yml)
[![Release Desktop](https://img.shields.io/badge/Release-Desktop-0f766e?logo=tauri&logoColor=white)](.github/workflows/release-desktop.yml)
![Rust](https://img.shields.io/badge/Rust-1.95%2B-000000?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8DB?logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-4c8bf5)
![Status](https://img.shields.io/badge/status-alpha-f59e0b)
[![License](https://img.shields.io/badge/license-ISC-22c55e)](LICENSE)

RasterFox is a cross-platform desktop and CLI application for converting Sony ARW RAW files to JPG or PNG. It uses a shared Rust core for decoding and image generation, with a Tauri desktop shell and a command-line interface layered on top.

## Highlights

- Shared Rust conversion pipeline for both CLI and desktop usage.
- JPG and PNG export.
- Single-file and batch-folder conversion.
- Cross-platform project structure targeting Windows, macOS, and Linux.
- Sidecar XMP metadata export in the current implementation.

## Current Status

RasterFox is in an early alpha state.

What is already implemented:
- A Rust core that decodes RAW input with `rawler` and develops it into a viewable image.
- A CLI for batch and single-file conversion.
- A desktop shell built with Tauri and React.
- Basic metadata preservation through `.xmp` sidecar output.

What is not finished yet:
- Embedded EXIF preservation in JPG and PNG output.
- Packaged installers and release artifacts.
- Real-world validation against a broader Sony ARW sample set.
- Rich desktop queue management and per-file progress reporting.

## Tech Stack

- Rust workspace for the conversion engine and app backends.
- `rawler` for RAW decoding and development.
- Tauri 2 for the desktop application shell.
- React and Vite for the desktop frontend.

## Project Layout

```text
.
|-- apps/
|   `-- desktop/          # React + Vite frontend and Tauri desktop app
|-- crates/
|   |-- cli/              # Command-line interface
|   `-- core/             # Shared conversion engine
|-- tests/
|   `-- samples/          # Intended location for RAW sample fixtures
|-- Cargo.toml            # Rust workspace manifest
`-- package.json          # Convenience scripts for workspace tasks
```

## Requirements

- Rust toolchain via `rustup`
- Node.js 22 or newer
- On Windows, Visual Studio Build Tools may be required for the MSVC toolchain
- On Windows, Tauri also requires Microsoft Edge WebView2 Runtime, which is typically already installed

## Getting Started

### 1. Install JavaScript dependencies

From the repository root:

```bash
cd apps/desktop
npm install
cd ../..
```

### 2. Verify the workspace

```bash
cargo check --workspace
cargo test --workspace
```

### 3. Run the CLI

```bash
npm run cli -- --help
```

Example:

```bash
cargo run -p rasterfox-cli -- --format jpg --quality 90 --output-dir ./exports ./path/to/raws
```

### 4. Run the desktop app

```bash
npm run desktop:dev
```

To create a desktop production build:

```bash
npm run desktop:build
```

## CLI Usage

Current CLI capabilities include:
- Converting one RAW file directly.
- Converting multiple files in one invocation.
- Walking a folder and converting supported RAW files.
- Selecting output format with `--format jpg` or `--format png`.
- Controlling JPG quality with `--quality`.
- Emitting sidecar metadata with `--metadata sidecar-xmp`.
- Overwriting existing output with `--overwrite`.

Example batch conversion:

```bash
rasterfox --format png --metadata sidecar-xmp --recursive --output-dir ./exports ./shoot
```

## Windows Notes

At the moment, Windows usage is source-based rather than installer-based.

Typical flow on Windows:

```powershell
Set-Location apps/desktop
npm install
Set-Location ../..

cargo check --workspace
cargo test --workspace

npm run desktop:dev
```

To install the CLI locally from source:

```powershell
cargo install --path crates/cli
rasterfox --help
```

## Metadata Behavior

RasterFox currently writes sidecar `.xmp` files alongside converted images instead of embedding the full source metadata directly into JPG or PNG files. This is a deliberate early-stage choice to avoid silently dropping tags while the metadata pipeline is still incomplete.

## Development Scripts

From the repository root:

```bash
npm run check
npm run test
npm run cli -- --help
npm run desktop:dev
npm run desktop:build
npm run desktop:frontend
```

## Roadmap

- Add embedded EXIF support where format constraints allow it.
- Improve desktop progress and batch queue UX.
- Add integration tests using real Sony ARW samples.
- Produce signed installers and release artifacts for Windows, macOS, and Linux.

## License

ISC
