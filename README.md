<div align="center">

# crushml (Rust)

**Blazing-fast, zero-Python ML model quantizer, `.safetensors` compressor & edge/browser bundler.**  
Sweep `FP32` → `FP16` → `INT8` (per-tensor & per-channel) → packed `INT4` in parallel with `rayon`, inspect cosine fidelity & latency, and launch a single-binary local studio.

[![CI](https://github.com/yashmehla/crushml-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/yashmehla/crushml-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/crushml.svg)](https://crates.io/crates/crushml)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Good First Issues](https://img.shields.io/github/issues/yashmehla/crushml-rs/good%20first%20issue?label=good%20first%20issues&color=7057ff)](https://github.com/yashmehla/crushml-rs/labels/good%20first%20issue)
[![SWoC27](https://img.shields.io/github/issues/yashmehla/crushml-rs/SWoC27?label=SWoC27&color=9f1239)](https://github.com/yashmehla/crushml-rs/labels/SWoC27)

</div>

<p align="center">
  <img src="https://raw.githubusercontent.com/yashmehla/crushml-rs/main/docs/studio.jpg" alt="crushml-rs Quantization Studio" width="100%" />
</p>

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

## Real-World Benchmark (`sentence-transformers/all-MiniLM-L6-v2`)

Tested on [`all-MiniLM-L6-v2/model.safetensors`](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2) (**104 tensors, 22,713,728 parameters**, preserving `I64` `embeddings.position_ids` verbatim; full 5-variant sweep + disk writes completed in ~10.2s):

| Variant | DType | Size (KB) | Saved | Cosine Sim | Dequant p50 (ms) |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `fp32_baseline` | `F32` | 88,738.63 | 0.0% | 1.000000 | 22.66 |
| `fp16` | `F16` | 44,376.87 | 50.0% | 1.000000 | 93.21 |
| `int8_tensor` | `I8` | 22,207.54 | 75.0% | 0.996826 | 21.95 |
| `int8_channel` | `I8` | 22,411.21 | 74.7% | **0.999962** | 23.06 |
| **`int4_packed`** | `I4_PACKED` | **13,889.26** | **84.3%** | 0.995167 | **12.30** |

> `int4_packed` shrinks `all-MiniLM-L6-v2` **6.39x** (`88.7 MB` -> `13.9 MB`), while `int8_channel` cuts size by **74.7%** at **0.999962** cosine similarity.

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

## 3-Month Roadmap (`SWoC27`)

Detailed week-by-week plan in [**ROADMAP.md**](ROADMAP.md):

| Phase | Focus | Key Issues |
| :--- | :--- | :--- |
| **Month 1** | Formats, sensitivity & CLI ergonomics (`--variants`, per-tensor MSE, **GGUF** `Q4_0`/`Q8_0`) | [#5](https://github.com/yashmehla/crushml-rs/issues/5) (`Easy`) · [#4](https://github.com/yashmehla/crushml-rs/issues/4) (`Medium`) · [#1](https://github.com/yashmehla/crushml-rs/issues/1) (`Hard`) |
| **Month 2** | Mixed precision (`--keep-fp16`), CI budget gate (`crushml check`), studio persistence | [#3](https://github.com/yashmehla/crushml-rs/issues/3) (`Easy`) · [#8](https://github.com/yashmehla/crushml-rs/issues/8) (`Medium`) · [#7](https://github.com/yashmehla/crushml-rs/issues/7) (`Medium`) |
| **Month 3** | Pure-Rust `.onnx` QDQ rewriter, **`PyO3`** Python bindings, interactive studio hover sync | [#6](https://github.com/yashmehla/crushml-rs/issues/6) (`Easy`) · [#9](https://github.com/yashmehla/crushml-rs/issues/9) (`Hard`) · [#10](https://github.com/yashmehla/crushml-rs/issues/10) (`Hard`) |

---

## Development & Contributing

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and our open [`SWoC27`](https://github.com/yashmehla/crushml-rs/labels/SWoC27) issues ([`Easy`](https://github.com/yashmehla/crushml-rs/labels/Easy) · [`Medium`](https://github.com/yashmehla/crushml-rs/labels/Medium) · [`Hard`](https://github.com/yashmehla/crushml-rs/labels/Hard)).

---

## License

MIT © [Yash Mehla](https://github.com/yashmehla)
