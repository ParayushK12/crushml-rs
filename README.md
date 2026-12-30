<div align="center">

# crushml (Rust)

**Blazing-fast, zero-Python ML model quantizer, `.safetensors` compressor & edge/browser bundler.**  
Sweep `FP32` → `FP16` → `INT8` (per-tensor & per-channel) → packed `INT4` in parallel with `rayon`, inspect cosine fidelity & latency, and launch a single-binary local studio.

[![CI](https://github.com/yashmehla/crushml-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yashmehla/crushml-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/crushml.svg)](https://crates.io/crates/crushml)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Good First Issues](https://img.shields.io/github/issues/yashmehla/crushml-rs/good%20first%20issue?label=good%20first%20issues&color=7057ff)](https://github.com/yashmehla/crushml-rs/labels/good%20first%20issue)

</div>

---

## Why `crushml` in Rust?

- **Zero Python / C++ Runtime Bloat:** Compiles to a single ~2–4 MB native binary with an embedded `.safetensors` parser/writer, quantization engine, and HTTP studio UI.
- **5 Precisions in One Sweep:** Evaluates `FP32`, IEEE 754 `FP16`, symmetric `INT8` (per-tensor & per-channel), and **packed 4-bit `INT4`** (2 weights per byte, ~8× compression).
- **Parallel Execution (`rayon`):** Decodes and quantizes tensor graphs across all CPU cores with reconstruction cosine similarity, max absolute error, prediction flips, and `p50`/`p95` inference latency.
- **Library + CLI + Local Studio:** Use it directly as a Rust crate (`crushml::run_crush`) or launch the interactive Pareto Frontier web studio (`--ui`).
- **Companion Python Package:** Looking for PyTorch / ONNX Runtime / scikit-learn support? Check out [`yashmehla/crushml`](https://github.com/yashmehla/crushml).

---

## Installation

```bash
cargo install crushml
```

Or build from source:

```bash
git clone https://github.com/yashmehla/crushml-rs.git
cd crushml-rs
cargo install --path .
```

---

## Quick Start

```bash
# Run the built-in benchmark & open the Pareto Frontier web studio
crushml run --demo --ui

# Quantize any Hugging Face / Candle / PyTorch .safetensors file
crushml run model.safetensors --ui

# Machine-readable JSON output for CI pipelines
crushml run model.safetensors --json

# Re-open a saved run in the local studio
crushml ui .crushml/run-1735550000/results.json
```

---

## Library Usage

```rust
use crushml::{run_crush, CrushConfig};

fn main() -> Result<(), String> {
    let result = run_crush(&CrushConfig {
        demo: true,
        ..Default::default()
    })?;
    println!(
        "Recommended: {} ({:.2}x smaller)",
        result.recommended_variant, result.compression_ratio
    );
    Ok(())
}
```

---

## Development & Contributing

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and our [`good first issue`](https://github.com/yashmehla/crushml-rs/labels/good%20first%20issue) / [`help wanted`](https://github.com/yashmehla/crushml-rs/labels/help%20wanted) issues.

---

## License

MIT © [Yash Mehla](https://github.com/yashmehla)
