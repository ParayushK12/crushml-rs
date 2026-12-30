# crushml-rs — 3-Month Engineering Roadmap (`SWoC27`)

This document outlines the 12-week technical roadmap for **crushml-rs**, evolving it from its verified `v0.1.1` `.safetensors` core into a full pure-Rust model compression, runtime verification, and edge/browser deployment toolkit.

> **Note for `SWoC27` Contributors:** Only **Month 1** issues are open right now. Month 2 and Month 3 issues are parked and will be reopened once Month 1 ships.

---

## Architecture Direction

```mermaid
flowchart LR
    A[".safetensors / .onnx"] --> B["Inspect, Calibrate & Profile Sensitivity"]
    B --> C["Quantization Passes: FP16 / INT8 / INT4 / Mixed"]
    C --> D[".safetensors / .gguf / .onnx Output"]
    C --> E["CI Budget Gate (crushml check)"]
    C --> F["Local Studio UI + PyO3 Core + ort Runtime"]
```

---

## Month 1 — Formats, Layer Sensitivity & CLI Ergonomics *(Weeks 1–4)*

**Goal:** Make checkpoints inspectable per tensor, configurable from the CLI, and exportable to standard inference formats beyond `.safetensors`.

- **Week 1 — CLI Ergonomics & Docs**
  - Add `--variants` filtering (`fp16`, `int8_tensor`, `int8_channel`, `int4_packed`) to `crushml run` (`Easy`, [#5](https://github.com/yashmehla/crushml-rs/issues/5)).
  - Add `--quiet` and `--no-browser` flags for headless/script runs (`Easy`, [#11](https://github.com/yashmehla/crushml-rs/issues/11)).
  - Add `--best-only` flag to keep only the winning artifact on disk (`Easy`, [#21](https://github.com/yashmehla/crushml-rs/issues/21)).
  - Format sizes (`MB`/`GB`) and parameter counts (`M`/`B`) human-readably in CLI and `report.md` (`Easy`, [#22](https://github.com/yashmehla/crushml-rs/issues/22)).
  - Add runnable Rustdoc examples (`cargo test --doc`) and CLI reference table (`Easy`, [#12](https://github.com/yashmehla/crushml-rs/issues/12)).
- **Week 2 — Checkpoint Inspection, Metadata & Layer Sensitivity**
  - Preserve `__metadata__` header entries when writing quantized `.safetensors` files (`Easy`, [#20](https://github.com/yashmehla/crushml-rs/issues/20)).
  - Add `crushml inspect <model.safetensors>` summary command without running full compression (`Medium`, [#13](https://github.com/yashmehla/crushml-rs/issues/13)).
  - Add `crushml diff <a> <b>` to compare two checkpoints tensor-by-tensor (`Medium`, [#25](https://github.com/yashmehla/crushml-rs/issues/25)).
  - Record per-layer quantization MSE, max absolute difference, and cosine drift in `report.md` and CLI tables (`Medium`, [#4](https://github.com/yashmehla/crushml-rs/issues/4)).
- **Weeks 3–4 — FP8, Sharded Checkpoints & GGUF Export**
  - Support `F8_E4M3` and `F8_E5M2` dtypes in `.safetensors` parser (`Medium`, [#23](https://github.com/yashmehla/crushml-rs/issues/23)).
  - Support sharded Hugging Face checkpoints via `model.safetensors.index.json` (`Medium`, [#24](https://github.com/yashmehla/crushml-rs/issues/24)).
  - Implement a pure-Rust GGUF binary writer supporting `Q8_0` and `Q4_0` block quantization (`Hard`, [#1](https://github.com/yashmehla/crushml-rs/issues/1)).

**Month 1 Deliverable (`v0.2.0`):** `crushml` inspects checkpoints, outputs standard `.gguf` weights, and pinpoints sensitive layers.

---

## Month 2 — Mixed Precision, Calibration & CI Regression Gates *(Weeks 5–8)*

**Goal:** Protect model accuracy with mixed-precision/clipping optimization, benchmark kernels, and automate size/quality checks in CI/CD.

- **Week 5 — Calibration Loader & Studio Persistence**
  - Persist display contrast state in `localStorage` (`crushml-rs-mode`) (`Easy`, [#3](https://github.com/yashmehla/crushml-rs/issues/3)).
  - Parse numeric feature calibration batches from `.csv` / `.jsonl` via `--calib` (`Easy`, [#14](https://github.com/yashmehla/crushml-rs/issues/14)).
- **Week 6 — Mixed Precision & Kernel Benchmarking**
  - Add `--keep-fp16 <patterns>` (e.g. `norm,head,embeddings`) so sensitive layers stay in `F16` while linear/MLP weights compress to `INT8`/`INT4` (`Medium`, [#8](https://github.com/yashmehla/crushml-rs/issues/8)).
  - Add `criterion` micro-benchmarks for `FP16`, `INT8`, and `INT4` kernels (`Medium`, [#15](https://github.com/yashmehla/crushml-rs/issues/15)).
- **Weeks 7–8 — CI Budget Gates & MSE-Optimal INT4 Clipping**
  - Introduce `crushml check <model> --budget crush.toml` CI regression gate (`Medium`, [#7](https://github.com/yashmehla/crushml-rs/issues/7)).
  - Implement per-block MSE-optimal clipping search (`--int4-clip-search`) to reduce outlier distortion in `INT4` (`Hard`, [#16](https://github.com/yashmehla/crushml-rs/issues/16)).

**Month 2 Deliverable (`v0.3.0`):** Mixed-precision + outlier-aware quantization, `criterion` benchmarks, and automated CI budget gating.

---

## Month 3 — Pure-Rust ONNX, Runtime Eval, Python Core & Studio *(Weeks 9–12)*

**Goal:** Bring pure-Rust `.onnx` rewriting, optional `ort` runtime validation, unified `PyO3` Python bindings, and interactive studio diagnostics.

- **Week 9 — Interactive Studio Diagnostics**
  - Add one-click clipboard copy for `infer.rs` / `infer.ts` and table-to-Pareto hover sync (`Easy`, [#6](https://github.com/yashmehla/crushml-rs/issues/6)).
  - Render per-layer quantization error bars in the web studio (`Easy`, [#17](https://github.com/yashmehla/crushml-rs/issues/17)).
- **Week 10 — Property-Based Testing & ONNX Protobuf Rewriter**
  - Add `proptest` fuzz invariants across quantization roundtrips and `.safetensors` framing (`Medium`, [#18](https://github.com/yashmehla/crushml-rs/issues/18)).
  - Build a zero-C++ `.onnx` protobuf decoder/encoder (`src/onnx.rs`) emitting `FP16` and `QDQ INT8` graphs (`Hard`, [#9](https://github.com/yashmehla/crushml-rs/issues/9)).
- **Weeks 11–12 — `ort` Runtime Validation & `PyO3` Python Bindings**
  - Add optional `--features runtime` backed by `ort` for real `.onnx` validation scoring (`Hard`, [#19](https://github.com/yashmehla/crushml-rs/issues/19)).
  - Expose `crushml-rs` primitives behind `--features python` (`PyO3` + `maturin`) so the companion Python [`crushml`](https://github.com/yashmehla/crushml) package shares one Rust core (`Hard`, [#10](https://github.com/yashmehla/crushml-rs/issues/10)).

**Month 3 Deliverable (`v0.4.0`):** Unified Rust core powering `.safetensors`, `.gguf`, `.onnx`, CI budgets, `ort` validation, and Python wheels.

---

## How to Pick an Issue (`SWoC27`)

1. Browse open issues by label: [`Easy`](https://github.com/yashmehla/crushml-rs/labels/Easy) · [`Medium`](https://github.com/yashmehla/crushml-rs/labels/Medium) · [`Hard`](https://github.com/yashmehla/crushml-rs/labels/Hard).
2. Comment on an issue to request assignment.
3. Follow [CONTRIBUTING.md](CONTRIBUTING.md) and ensure `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass before opening your PR.
