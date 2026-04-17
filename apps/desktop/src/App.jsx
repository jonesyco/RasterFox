import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

const initialForm = {
  format: "jpg",
  jpeg_quality: 92,
  metadata_mode: "sidecar-xmp",
  overwrite: false,
  recursive: false,
};

export default function App() {
  const [inputs, setInputs] = useState([]);
  const [outputDir, setOutputDir] = useState("");
  const [form, setForm] = useState(initialForm);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [results, setResults] = useState([]);

  async function pickFiles() {
    const selected = await open({
      multiple: true,
      filters: [
        { name: "Sony RAW", extensions: ["arw", "ARW"] },
        { name: "All supported RAW", extensions: ["arw", "dng", "nef", "orf", "raf", "rw2"] },
      ],
    });

    if (!selected) {
      return;
    }

    setInputs(Array.isArray(selected) ? selected : [selected]);
    setError("");
  }

  async function pickFolder() {
    const selected = await open({
      directory: true,
      multiple: false,
    });

    if (typeof selected === "string") {
      setOutputDir(selected);
      setError("");
    }
  }

  async function convert() {
    if (inputs.length === 0) {
      setError("Select at least one RAW file before converting.");
      return;
    }

    setBusy(true);
    setError("");

    try {
      const response = await invoke("perform_conversion", {
        request: {
          inputs,
          outputDir: outputDir || null,
          format: form.format,
          jpegQuality: Number(form.jpeg_quality),
          metadataMode: form.metadata_mode,
          overwrite: form.overwrite,
          recursive: form.recursive,
        },
      });
      setResults(response);
    } catch (invokeError) {
      setError(String(invokeError));
      setResults([]);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="app-shell">
      <section className="hero-panel">
        <p className="eyebrow">RasterFox</p>
        <h1>Convert Sony ARW files into delivery-ready JPG or PNG output.</h1>
        <p className="hero-copy">
          The desktop shell uses the same Rust pipeline as the CLI, so single-file and batch conversions behave consistently.
        </p>
      </section>

      <section className="control-panel">
        <div className="control-row">
          <button type="button" onClick={pickFiles}>Select RAW files</button>
          <button type="button" className="secondary" onClick={pickFolder}>Choose output folder</button>
          <button type="button" className="accent" disabled={busy} onClick={convert}>
            {busy ? "Converting..." : "Convert"}
          </button>
        </div>

        <div className="field-grid">
          <label>
            Output format
            <select value={form.format} onChange={(event) => setForm((current) => ({ ...current, format: event.target.value }))}>
              <option value="jpg">JPG</option>
              <option value="png">PNG</option>
            </select>
          </label>

          <label>
            JPG quality
            <input
              type="number"
              min="1"
              max="100"
              value={form.jpeg_quality}
              onChange={(event) => setForm((current) => ({ ...current, jpeg_quality: event.target.value }))}
              disabled={form.format !== "jpg"}
            />
          </label>

          <label>
            Metadata
            <select
              value={form.metadata_mode}
              onChange={(event) => setForm((current) => ({ ...current, metadata_mode: event.target.value }))}
            >
              <option value="sidecar-xmp">Sidecar XMP</option>
              <option value="none">None</option>
            </select>
          </label>
        </div>

        <div className="toggle-row">
          <label>
            <input
              type="checkbox"
              checked={form.overwrite}
              onChange={(event) => setForm((current) => ({ ...current, overwrite: event.target.checked }))}
            />
            Overwrite existing outputs
          </label>
          <label>
            <input
              type="checkbox"
              checked={form.recursive}
              onChange={(event) => setForm((current) => ({ ...current, recursive: event.target.checked }))}
            />
            Recurse through selected folders
          </label>
        </div>

        <div className="status-grid">
          <article>
            <span className="status-label">Inputs</span>
            <strong>{inputs.length}</strong>
            <p>{inputs.length ? inputs[0] : "No RAW files selected yet."}</p>
          </article>
          <article>
            <span className="status-label">Output</span>
            <strong>{outputDir ? "Custom folder" : "Adjacent to source"}</strong>
            <p>{outputDir || "Converted files will sit next to the original RAW files."}</p>
          </article>
        </div>
      </section>

      {error ? <p className="error-banner">{error}</p> : null}

      <section className="results-panel">
        <div className="results-header">
          <h2>Latest run</h2>
          <span>{results.length} converted</span>
        </div>
        <div className="results-list">
          {results.length === 0 ? (
            <p className="placeholder">No conversion results yet.</p>
          ) : (
            results.map((result) => (
              <article className="result-card" key={result.output_path}>
                <h3>{result.camera_make} {result.camera_model}</h3>
                <p>{result.input_path}</p>
                <p>{result.output_path}</p>
                <small>{result.width} × {result.height} · {result.format.toUpperCase()}</small>
              </article>
            ))
          )}
        </div>
      </section>
    </div>
  );
}
