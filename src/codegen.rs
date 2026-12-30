//! Ready-to-deploy Rust and TypeScript inference snippet generators.

/// Generate a minimal zero-bloat Rust loader snippet for the quantized `.safetensors` bundle.
pub fn generate_rust_snippet(artifact_filename: &str, variant: &str) -> String {
    format!(
        r#"//! Drop-in Rust loader for `{artifact_filename}` ({variant})
use crushml::safetensors::read_safetensors;
use std::path::Path;

fn main() -> Result<(), String> {{
    let tensors = read_safetensors(Path::new("{artifact_filename}"))?;
    println!("Loaded {{}} tensors from {artifact_filename}", tensors.len());
    for t in &tensors {{
        println!("  - {{}} [{{:?}}] shape={{:?}}", t.name, t.dtype, t.shape);
    }}
    Ok(())
}}
"#
    )
}

/// Generate a browser / Next.js inference snippet using `onnxruntime-web` (WebGPU + WASM fallback).
pub fn generate_ts_web_snippet(artifact_filename: &str, input_shape: &[usize]) -> String {
    let dims = input_shape
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let total: usize = input_shape.iter().copied().map(|d| d.max(1)).product();
    format!(
        r#"// Drop-in Next.js / Browser inference (WebGPU with WASM fallback)
// npm install onnxruntime-web
import * as ort from "onnxruntime-web";

let sessionPromise: Promise<ort.InferenceSession> | null = null;

export async function getSession(modelUrl = "/{artifact_filename}") {{
  if (!sessionPromise) {{
    sessionPromise = ort.InferenceSession.create(modelUrl, {{
      executionProviders: ["webgpu", "wasm"],
    }});
  }}
  return sessionPromise;
}}

export async function predict(features: Float32Array) {{
  const session = await getSession();
  const inputName = session.inputNames[0];
  const tensor = new ort.Tensor("float32", features, [{dims}]); // length = {total}
  const results = await session.run({{ [inputName]: tensor }});
  return results[session.outputNames[0]].data as Float32Array;
}}
"#
    )
}
