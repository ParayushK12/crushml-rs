# crushml-rs — 3-Month Engineering Roadmap (`SWoC27`)

This document outlines the 12-week technical roadmap for **crushml-rs**, evolving it from its verified `v0.1.1` `.safetensors` core into a full pure-Rust model compression, runtime verification, and edge/browser deployment toolkit.

---

## Architecture Direction

```mermaid
flowchart LR
    A[".safetensors / .onnx"] --> B["Layer Sensitivity & Calibration"]
    B --> C["Quantization Passes: FP16 / INT8 / INT4 / Mixed"]
    C --> D[".safetensors / .gguf / .onnx Output"]
    C --> E["CI Budget Gate (crushml check)"]
    C --> F["Local Studio UI + PyO3 Core"]
```

---

## Month 1 — Formats, Layer Sensitivity & CLI Ergonomics *(Weeks 1–4)*

**Goal:** Make quantization inspectable per tensor, configurable from the CLI, and exportable to standard inference formats beyond `.safetensors`.

- **Week 1 — Selective Variant Sweeps (`Easy`, [#5](https://github.com/yashmehla/crushml-rs/issues/5))**
  - Add `--variants` filtering (`fp16`, `int8_tensor`, `int8_channel`, `int4_packed`) to `crushml run`.
  - Always retain `fp32_baseline` metrics for delta comparisons without generating unused artifacts.
- **Week 2 — Per-Tensor Sensitivity & Error Breakdown (`Medium`, [#4](https://github.com/yashmehla/crushml-rs/issues/4))**
  - Record per-layer quantization MSE, max absolute difference, and cosine similarity inside `CrushResult` (`results.json`).
  - Surface the highest-drift layers in `report.md` and CLI tables so users spot sensitive tensors (e.g., `embeddings`, `layernorm`, `lm_head`) immediately.
- **Weeks 3–4 — Standard GGUF Export (`Hard`, [#1](https://github.com/yashmehla/crushml-rs/issues/1))**
  - Implement a pure-Rust GGUF binary writer supporting `Q8_0` and `Q4_0` block quantization.
  - Enable `--format safetensors|gguf` so compressed weights run directly in `llama.cpp`, `candle`, and `ollama`.

**Month 1 Deliverable (`v0.2.0`):** `crushml` outputs standard `.gguf` weights and pinpoints exact sensitive layers.

---

## Month 2 — Mixed Precision, Calibration & CI Regression Gates *(Weeks 5–8)*

**Goal:** Protect model accuracy with mixed-precision recipes and automate size/quality checks inside CI/CD pipelines.

- **Week 5 — Studio Persistence & UX Polish (`Easy`, [#3](https://github.com/yashmehla/crushml-rs/issues/3))**
  - Persist display contrast state in `localStorage` (`crushml-rs-mode`) and synchronize SVG chart styling on initial load.
- **Week 6 — Mixed-Precision Keep-Lists (`Medium`, [#8](https://github.com/yashmehla/crushml-rs/issues/8))**
  - Add `--keep-fp16 <patterns>` (e.g. `norm,head,embeddings`) so sensitive tensors remain in `F16` while linear/MLP weights compress to `INT8` or `INT4`.
  - Benchmark accuracy/cosine gains on real Transformer checkpoints (`all-MiniLM-L6-v2` and vision backbones).
- **Weeks 7–8 — CI/CD Model Budget Gate (`Medium`, [#7](https://github.com/yashmehla/crushml-rs/issues/7))**
  - Introduce `crushml check <model> --budget crush.toml` (plus `--max-kb`, `--min-cosine`, `--max-p50-ms`).
  - Return non-zero exit codes with actionable diff tables when a model commit violates edge deployment budgets.
  - Add calibration dataset loading (`--calib`) and `criterion` micro-benchmarks for SIMD/Rayon kernels.

**Month 2 Deliverable (`v0.3.0`):** Mixed-precision quantization + automated CI regression gating.

---

## Month 3 — Pure-Rust ONNX, Unified Python Core & Interactive Studio *(Weeks 9–12)*

**Goal:** Bring pure-Rust `.onnx` rewriting, unify the Python ecosystem via `PyO3`, and finish interactive studio diagnostics.

- **Week 9 — Interactive Studio Cross-Highlighting (`Easy`, [#6](https://github.com/yashmehla/crushml-rs/issues/6))**
  - Add one-click clipboard copy for `infer.rs` / `infer.ts` and highlight matching Pareto Frontier nodes when hovering rows in the sweep table.
  - Surface per-layer sensitivity bars in the web UI.
- **Weeks 10–11 — Pure-Rust `.onnx` Protobuf Reader & QDQ Writer (`Hard`, [#9](https://github.com/yashmehla/crushml-rs/issues/9))**
  - Build a lightweight zero-C++ protobuf wire decoder/encoder (`src/onnx.rs`) for `ModelProto` / `TensorProto`.
  - Emit `FP16` and weight-quantized `INT8` (`QuantizeLinear` / `DequantizeLinear`) `.onnx` models ready for `onnxruntime-web` (WebGPU/WASM).
- **Week 12 — `PyO3` + `maturin` Python Bindings (`Hard`, [#10](https://github.com/yashmehla/crushml-rs/issues/10))**
  - Expose `crushml-rs` primitives behind `--features python` so the companion Python [`crushml`](https://github.com/yashmehla/crushml) package shares one ultra-fast Rust core.
  - Add property tests (`proptest`) across arbitrary tensor shapes and dtypes, and publish `v0.4.0`.

**Month 3 Deliverable (`v0.4.0`):** Unified Rust core powering `.safetensors`, `.gguf`, `.onnx`, CI budgets, and Python wheels.

---

## How to Pick an Issue (`SWoC27`)

1. Browse open issues by label: [`Easy`](https://github.com/yashmehla/crushml-rs/labels/Easy) · [`Medium`](https://github.com/yashmehla/crushml-rs/labels/Medium) · [`Hard`](https://github.com/yashmehla/crushml-rs/labels/Hard).
2. Comment on an issue to request assignment.
3. Follow [CONTRIBUTING.md](CONTRIBUTING.md) and ensure `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass before opening your PR.
