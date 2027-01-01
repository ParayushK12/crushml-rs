use crushml::gguf_reader::{
    dequantize_q4_0, dequantize_q4_1, dequantize_q8_0, dequantize_q8_1, parse_gguf, read_gguf,
    GgufType, MetaValue, BLOCK_LEN,
};
use crushml::quantize::{cosine_similarity, max_abs_diff};
use crushml::safetensors::DType;
use half::f16;

const F32: u32 = 0;
const Q4_0: u32 = 2;
const Q4_1: u32 = 3;
const Q8_0: u32 = 8;
const Q8_1: u32 = 9;

/// Writes GGUF bytes field by field, so the reader is not checked against its own code.
struct Builder {
    version: u32,
    alignment: usize,
    kv: Vec<(String, u32, Vec<u8>)>,
    /// Name, dimensions in file order, type, data.
    tensors: Vec<(String, Vec<u64>, u32, Vec<u8>)>,
}

fn string(s: &str) -> Vec<u8> {
    let mut out = (s.len() as u64).to_le_bytes().to_vec();
    out.extend_from_slice(s.as_bytes());
    out
}

impl Builder {
    fn new() -> Self {
        Self {
            version: 3,
            alignment: 32,
            kv: Vec::new(),
            tensors: Vec::new(),
        }
    }

    fn kv(mut self, key: &str, value_type: u32, value: impl AsRef<[u8]>) -> Self {
        self.kv
            .push((key.into(), value_type, value.as_ref().to_vec()));
        self
    }

    fn tensor(mut self, name: &str, dims: &[u64], kind: u32, data: Vec<u8>) -> Self {
        self.tensors.push((name.into(), dims.to_vec(), kind, data));
        self
    }

    fn build(&self) -> Vec<u8> {
        let mut out = b"GGUF".to_vec();
        out.extend(self.version.to_le_bytes());
        out.extend((self.tensors.len() as u64).to_le_bytes());
        out.extend((self.kv.len() as u64).to_le_bytes());
        for (key, value_type, value) in &self.kv {
            out.extend(string(key));
            out.extend(value_type.to_le_bytes());
            out.extend(value);
        }
        let mut data = Vec::new();
        for (name, dims, kind, raw) in &self.tensors {
            out.extend(string(name));
            out.extend((dims.len() as u32).to_le_bytes());
            for d in dims {
                out.extend(d.to_le_bytes());
            }
            out.extend(kind.to_le_bytes());
            out.extend((data.len() as u64).to_le_bytes());
            data.extend(raw);
            data.resize(data.len().next_multiple_of(self.alignment), 0);
        }
        out.resize(out.len().next_multiple_of(self.alignment), 0);
        out.extend(data);
        out
    }
}

/// The reference ggml `Q8_0` quantizer.
fn quantize_q8_0(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::new();
    for block in values.chunks_exact(BLOCK_LEN) {
        let max = block.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
        let scale = max / 127.0;
        let inverse = if scale == 0.0 { 0.0 } else { 1.0 / scale };
        out.extend(f16::from_f32(scale).to_le_bytes());
        out.extend(block.iter().map(|v| (v * inverse).round() as i8 as u8));
    }
    out
}

/// The reference ggml `Q4_0` quantizer.
fn quantize_q4_0(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::new();
    for block in values.chunks_exact(BLOCK_LEN) {
        let max = block
            .iter()
            .fold(0.0_f32, |m, &v| if v.abs() > m.abs() { v } else { m });
        let scale = max / -8.0;
        let inverse = if scale == 0.0 { 0.0 } else { 1.0 / scale };
        let nibble = |v: f32| ((v * inverse + 8.5) as u8).min(15);
        out.extend(f16::from_f32(scale).to_le_bytes());
        out.extend((0..16).map(|i| nibble(block[i]) | (nibble(block[i + 16]) << 4)));
    }
    out
}

fn weights(len: usize) -> Vec<f32> {
    (0..len)
        .map(|i| (i as f32 * 0.37).sin() * 0.5 + (i as f32 * 0.011).cos() * 0.1)
        .collect()
}

fn f32_bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A file with metadata, a plain tensor that needs padding, and both block types.
fn sample() -> Vec<u8> {
    let w = weights(128);
    Builder::new()
        .kv("general.architecture", 8, string("bert"))
        .kv("general.file_type", 4, 7_u32.to_le_bytes())
        .tensor("norm", &[3], F32, f32_bytes(&[1.0, -2.0, 0.5]))
        .tensor("q8", &[64, 2], Q8_0, quantize_q8_0(&w))
        .tensor("q4", &[32, 4], Q4_0, quantize_q4_0(&w))
        .build()
}

#[test]
fn reads_header_and_tensor_descriptors() {
    let path = std::env::temp_dir().join(format!("crushml-gguf-{}.gguf", std::process::id()));
    std::fs::write(&path, sample()).unwrap();
    let file = read_gguf(&path);
    std::fs::remove_file(&path).unwrap();
    let file = file.unwrap();

    assert_eq!((file.version, file.alignment), (3, 32));
    assert_eq!(
        file.metadata["general.architecture"],
        MetaValue::String("bert".into())
    );
    assert_eq!(file.metadata["general.file_type"], MetaValue::U32(7));

    let summary: Vec<_> = file
        .tensors
        .iter()
        .map(|t| {
            (
                t.name.as_str(),
                t.dtype.clone(),
                t.shape.clone(),
                t.offset,
                t.raw.len(),
            )
        })
        .collect();
    // 12 bytes are padded to 32. The 4 blocks of 34 bytes are padded from 136 to 160.
    assert_eq!(
        summary,
        [
            ("norm", GgufType::Plain(DType::F32), vec![3], 0, 12),
            ("q8", GgufType::Q8_0, vec![2, 64], 32, 136),
            ("q4", GgufType::Q4_0, vec![4, 32], 192, 72),
        ]
    );
    assert_eq!(
        file.tensor("norm").unwrap().to_f32().unwrap(),
        [1.0, -2.0, 0.5]
    );
    assert!(file.tensor("missing").is_none());
}

#[test]
fn reads_every_metadata_type() {
    let mut strings = 8_u32.to_le_bytes().to_vec();
    strings.extend(2_u64.to_le_bytes());
    strings.extend(string("a"));
    strings.extend(string("é"));
    let bytes = Builder::new()
        .kv("u8", 0, [200])
        .kv("i8", 1, (-5_i8).to_le_bytes())
        .kv("u16", 2, 60_000_u16.to_le_bytes())
        .kv("i16", 3, (-300_i16).to_le_bytes())
        .kv("u32", 4, 4_000_000_000_u32.to_le_bytes())
        .kv("i32", 5, (-70_000_i32).to_le_bytes())
        .kv("f32", 6, 1.5_f32.to_le_bytes())
        .kv("bool", 7, [1])
        .kv("strings", 9, strings)
        .kv("u64", 10, u64::MAX.to_le_bytes())
        .kv("i64", 11, i64::MIN.to_le_bytes())
        .kv("f64", 12, 0.1_f64.to_le_bytes())
        .build();
    let meta = parse_gguf(&bytes).unwrap().metadata;
    let expected = [
        ("u8", MetaValue::U8(200)),
        ("i8", MetaValue::I8(-5)),
        ("u16", MetaValue::U16(60_000)),
        ("i16", MetaValue::I16(-300)),
        ("u32", MetaValue::U32(4_000_000_000)),
        ("i32", MetaValue::I32(-70_000)),
        ("f32", MetaValue::F32(1.5)),
        ("bool", MetaValue::Bool(true)),
        (
            "strings",
            MetaValue::Array(vec![
                MetaValue::String("a".into()),
                MetaValue::String("é".into()),
            ]),
        ),
        ("u64", MetaValue::U64(u64::MAX)),
        ("i64", MetaValue::I64(i64::MIN)),
        ("f64", MetaValue::F64(0.1)),
    ];
    assert_eq!(meta.len(), expected.len());
    for (key, value) in expected {
        assert_eq!(meta[key], value, "{key}");
    }
}

#[test]
fn dequantizes_known_blocks() {
    let mut q8 = f16::from_f32(0.5).to_le_bytes().to_vec();
    q8.extend((0..32).map(|i| (i - 16_i8) as u8));
    let expected: Vec<f32> = (0..32).map(|i| (i - 16) as f32 * 0.5).collect();
    assert_eq!(dequantize_q8_0(&q8), expected);

    // Low nibbles count up from 0 and high nibbles count down from 15.
    let mut q4 = f16::from_f32(-0.25).to_le_bytes().to_vec();
    q4.extend((0..16_u8).map(|i| i | ((15 - i) << 4)));
    let expected: Vec<f32> = (0..16)
        .chain((0..16).rev())
        .map(|n| (n - 8) as f32 * -0.25)
        .collect();
    assert_eq!(dequantize_q4_0(&q4), expected);

    // Independent hand-constructed Q4_1 block: d = 0.5, m = -3.0.
    // Low nibbles count up from 0 and high nibbles count down from 15.
    let mut q4_1 = f16::from_f32(0.5).to_le_bytes().to_vec();
    q4_1.extend(f16::from_f32(-3.0).to_le_bytes());
    q4_1.extend((0..16_u8).map(|i| i | ((15 - i) << 4)));
    let expected_q4_1: Vec<f32> = (0..16)
        .chain((0..16).rev())
        .map(|n| n as f32 * 0.5 - 3.0)
        .collect();
    assert_eq!(dequantize_q4_1(&q4_1), expected_q4_1);

    // Independent hand-constructed Q8_1 block: d = 0.25, arbitrary nonzero s = 99.0.
    // Element reconstruction MUST compute `q * d` and ignore `s`.
    let mut q8_1 = f16::from_f32(0.25).to_le_bytes().to_vec();
    q8_1.extend(f16::from_f32(99.0).to_le_bytes());
    q8_1.extend((0..32).map(|i| (i - 16_i8) as u8));
    let expected_q8_1: Vec<f32> = (0..32).map(|i| (i - 16) as f32 * 0.25).collect();
    assert_eq!(dequantize_q8_1(&q8_1), expected_q8_1);

    // Trailing bytes that do not fill a complete block are ignored by direct decoders.
    q4_1.extend([0xAA; 19]);
    q8_1.extend([0xBB; 35]);
    assert_eq!(dequantize_q4_1(&q4_1), expected_q4_1);
    assert_eq!(dequantize_q8_1(&q8_1), expected_q8_1);
}

#[test]
fn reads_external_ggml_q4_1_and_q8_1_fixtures_and_alignment() {
    // Bytes generated independently by compiling GGML `quantize_row_q4_1_ref` and
    // `quantize_row_q8_1_ref` from:
    // https://github.com/ggml-org/llama.cpp/blob/1eaa3059aaa0c7d61c950bf6a35657cec2582816/ggml/src/ggml-quants.c#L147-L333
    // Inputs:
    //   block 0: 10.0 + i * 0.25 (i in 0..32)
    //   block 1: -12.0 + (i - 32) * 0.5 (i in 32..64)
    let q4_1_ref = vec![
        0x22, 0x38, 0x00, 0x49, 0x80, 0x80, 0x91, 0x91, 0xa2, 0xa2, 0xb3, 0xb3, 0xc4, 0xc4, 0xd5,
        0xd5, 0xe6, 0xe6, 0xf7, 0xf7, 0x22, 0x3c, 0x00, 0xca, 0x80, 0x80, 0x91, 0x91, 0xa2, 0xa2,
        0xb3, 0xb3, 0xc4, 0xc4, 0xd5, 0xd5, 0xe6, 0xe6, 0xf7, 0xf7,
    ];
    let q8_1_ref = vec![
        0x79, 0x30, 0xf0, 0x5e, 0x48, 0x49, 0x4b, 0x4d, 0x4f, 0x50, 0x52, 0x54, 0x56, 0x58, 0x59,
        0x5b, 0x5d, 0x5f, 0x61, 0x62, 0x64, 0x66, 0x68, 0x6a, 0x6b, 0x6d, 0x6f, 0x71, 0x72, 0x74,
        0x76, 0x78, 0x7a, 0x7b, 0x7d, 0x7f, 0x0c, 0x2e, 0x41, 0xd8, 0x81, 0x86, 0x8c, 0x91, 0x96,
        0x9b, 0xa1, 0xa6, 0xab, 0xb1, 0xb6, 0xbb, 0xc0, 0xc6, 0xcb, 0xd0, 0xd6, 0xdb, 0xe0, 0xe6,
        0xeb, 0xf0, 0xf5, 0xfb, 0x00, 0x05, 0x0b, 0x10, 0x15, 0x1a, 0x20, 0x25,
    ];
    let original: Vec<f32> = (0..64)
        .map(|i| {
            if i < 32 {
                10.0 + i as f32 * 0.25
            } else {
                -12.0 + (i - 32) as f32 * 0.5
            }
        })
        .collect();

    // Verify 32-byte offset padding: 20 B -> next offset 32; 36 B -> next offset 64;
    // 40 B -> next offset 64.
    let bytes = Builder::new()
        .tensor("q4_1_one", &[32], Q4_1, q4_1_ref[..20].to_vec())
        .tensor("q8_1_one", &[32], Q8_1, q8_1_ref[..36].to_vec())
        .tensor("q4_1_two", &[32, 2], Q4_1, q4_1_ref)
        .tensor("q8_1_two", &[32, 2], Q8_1, q8_1_ref)
        .build();

    let file = parse_gguf(&bytes).unwrap();
    let summary: Vec<_> = file
        .tensors
        .iter()
        .map(|t| {
            (
                t.name.as_str(),
                &t.dtype,
                t.shape.as_slice(),
                t.offset,
                t.raw.len(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("q4_1_one", &GgufType::Q4_1, [32].as_slice(), 0, 20),
            ("q8_1_one", &GgufType::Q8_1, [32].as_slice(), 32, 36),
            ("q4_1_two", &GgufType::Q4_1, [2, 32].as_slice(), 96, 40),
            ("q8_1_two", &GgufType::Q8_1, [2, 32].as_slice(), 160, 72),
        ]
    );

    let d4 = file.tensor("q4_1_two").unwrap().to_f32().unwrap();
    let d8 = file.tensor("q8_1_two").unwrap().to_f32().unwrap();
    assert!(max_abs_diff(&original, &d4) <= 0.501);
    assert!(max_abs_diff(&original, &d8) <= 0.08);
    assert!(cosine_similarity(&original, &d4) > 0.999);
    assert!(cosine_similarity(&original, &d8) > 0.99999);
}

#[test]
fn rejects_invalid_and_truncated_q4_1_and_q8_1_tensors() {
    let cases = [
        (
            "not a multiple of 32",
            Builder::new()
                .tensor("t", &[16, 2], Q4_1, vec![0; 20])
                .build(),
        ),
        (
            "not a multiple of 32",
            Builder::new()
                .tensor("t", &[16, 2], Q8_1, vec![0; 36])
                .build(),
        ),
        (
            "past the end of the file",
            Builder::new().tensor("t", &[64], Q4_1, vec![0; 19]).build(),
        ),
        (
            "past the end of the file",
            Builder::new().tensor("t", &[64], Q8_1, vec![0; 35]).build(),
        ),
    ];
    for (expected, bytes) in cases {
        let err = parse_gguf(&bytes).expect_err(expected);
        assert!(err.contains(expected), "expected '{expected}', got '{err}'");
    }

    // Truncating a valid single-block file before the final block byte fails.
    for (kind, raw_len) in [(Q4_1, 20), (Q8_1, 36)] {
        let full = Builder::new()
            .tensor("t", &[32], kind, vec![0; raw_len])
            .build();
        let padding = raw_len.next_multiple_of(32) - raw_len;
        let truncated = &full[..full.len() - padding - 1];
        assert!(parse_gguf(truncated).is_err(), "kind {kind}");
    }
}

#[test]
fn quantized_tensors_stay_close_to_the_weights() {
    let file = parse_gguf(&sample()).unwrap();
    let original = weights(128);
    for (name, min_cosine, max_diff) in [("q8", 0.9999, 0.003), ("q4", 0.995, 0.08)] {
        let decoded = file.tensor(name).unwrap().to_f32().unwrap();
        assert_eq!(decoded.len(), original.len(), "{name}");
        let cosine = cosine_similarity(&original, &decoded);
        assert!(cosine > min_cosine, "{name} cosine {cosine}");
        let diff = max_abs_diff(&original, &decoded);
        assert!(diff < max_diff, "{name} max diff {diff}");
    }
}

#[test]
fn honours_general_alignment() {
    let mut builder = Builder::new()
        .kv("general.alignment", 4, 64_u32.to_le_bytes())
        .tensor("a", &[1], F32, f32_bytes(&[1.0]))
        .tensor("b", &[1], F32, f32_bytes(&[2.0]));
    builder.alignment = 64;
    let file = parse_gguf(&builder.build()).unwrap();
    assert_eq!(file.alignment, 64);
    assert_eq!(file.tensor("b").unwrap().offset, 64);
    assert_eq!(file.tensor("b").unwrap().to_f32().unwrap(), [2.0]);

    // Offsets written for 32 do not fit a file that says 64.
    builder.alignment = 32;
    let err = parse_gguf(&builder.build()).unwrap_err();
    assert!(err.contains("offset 32, expected 64"), "{err}");
}

#[test]
fn rejects_malformed_files() {
    let one = || f32_bytes(&[1.0]);
    let mut old = Builder::new();
    old.version = 1;
    let mut big_endian = Builder::new();
    big_endian.version = 3_u32.swap_bytes();
    let mut nested = 9_u32.to_le_bytes().to_vec();
    nested.extend(1_u64.to_le_bytes());
    let mut endless = 0_u32.to_le_bytes().to_vec();
    endless.extend(u64::MAX.to_le_bytes());

    let cases = [
        ("wrong magic", b"GGML\x03\0\0\0".to_vec()),
        ("version 1", old.build()),
        ("little-endian", big_endian.build()),
        (
            "Unknown GGUF metadata type 13",
            Builder::new().kv("k", 13, []).build(),
        ),
        (
            "Invalid GGUF bool 2",
            Builder::new().kv("k", 7, [2]).build(),
        ),
        ("Nested", Builder::new().kv("k", 9, nested).build()),
        ("Truncated", Builder::new().kv("k", 9, endless).build()),
        (
            "Truncated",
            Builder::new().kv("k", 8, u64::MAX.to_le_bytes()).build(),
        ),
        (
            "Duplicate GGUF metadata key",
            Builder::new().kv("k", 0, [1]).kv("k", 0, [2]).build(),
        ),
        (
            "Invalid general.alignment",
            Builder::new()
                .kv("general.alignment", 4, 0_u32.to_le_bytes())
                .build(),
        ),
        (
            "Duplicate GGUF tensor",
            Builder::new()
                .tensor("t", &[1], F32, one())
                .tensor("t", &[1], F32, one())
                .build(),
        ),
        (
            "Unsupported ggml type 12",
            Builder::new().tensor("t", &[1], 12, one()).build(),
        ),
        (
            "5 dimensions",
            Builder::new().tensor("t", &[1; 5], F32, one()).build(),
        ),
        (
            "not a multiple of 32",
            Builder::new()
                .tensor("t", &[16, 2], Q8_0, vec![0; 34])
                .build(),
        ),
        (
            "too large",
            Builder::new()
                .tensor("t", &[u64::MAX, 2], F32, one())
                .build(),
        ),
        (
            "past the end of the file",
            Builder::new().tensor("t", &[64], F32, one()).build(),
        ),
    ];
    for (expected, bytes) in cases {
        let err = parse_gguf(&bytes).expect_err(expected);
        assert!(err.contains(expected), "expected '{expected}', got '{err}'");
    }
}

#[test]
fn damaged_files_never_panic() {
    let good = sample();
    let last = parse_gguf(&good).unwrap();
    let last = last.tensors.last().unwrap();
    let padding = last.raw.len().next_multiple_of(32) - last.raw.len();
    // Only the padding after the last tensor may be missing.
    for len in 0..good.len() - padding {
        assert!(parse_gguf(&good[..len]).is_err(), "cut at {len}");
    }
    for i in 0..good.len() {
        for value in [0x00, 0x7F, 0xFF] {
            let mut bad = good.clone();
            bad[i] = value;
            let _ = parse_gguf(&bad);
        }
    }
}
