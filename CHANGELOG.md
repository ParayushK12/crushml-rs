# Changelog

## [0.1.0] - 2026-12-30

### Added
- Zero-dependency `.safetensors` binary parser and writer (`F32`, `F16`, `BF16`, `I8`, `U8`).
- Multi-threaded quantization sweep (`FP32`, `FP16`, `INT8` per-tensor & per-channel, packed `INT4`).
- CLI (`crushml run`, `crushml ui`, `--demo`, `--json`) and Rust library API (`crushml::run_crush`).
- Embedded HTTP studio UI (`tiny_http`) with log10 Pareto Frontier SVG chart and generated `infer.rs` / `infer.ts` snippets.
