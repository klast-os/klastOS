// SPDX-License-Identifier: GPL-3.0-only
//! **Cycle 2 — The `.klastai` (`KAI1`) Inspectable Binary Model Format.**
//!
//! `.klastai` is a zero-magic, `hexdump`-friendly binary container for symmetric `INT8`-quantized
//! Nano-Transformer models on `klastOS`. Every header field sits on an aligned 4-byte little-endian
//! boundary so learners can decode the entire 32-byte header (`0x00..0x20`) directly from two lines
//! of `hexdump`:
//!
//! ```text
//! Offset  Bytes  Type     Field        Meaning
//! ------  -----  -------  -----------  ----------------------------------------------
//! 0x00      4 B  [u8; 4]  magic        ASCII b"KAI1" (0x4B 0x41 0x49 0x31)
//! 0x04      4 B  u32 LE   version      Format version (1)
//! 0x08      4 B  u32 LE   vocab_size   Vocabulary token count (V)
//! 0x0C      4 B  u32 LE   dim          Residual / embedding vector width (D)
//! 0x10      4 B  u32 LE   hidden_dim   SwiGLU feed-forward hidden width (H)
//! 0x14      4 B  u32 LE   n_layers     Number of Transformer blocks (L)
//! 0x18      4 B  u32 LE   n_heads      Number of attention heads (N_H; head_dim = D / N_H)
//! 0x1C      4 B  u32 LE   seq_len      Maximum context window length in tokens (S)
//! ```
//!
//! Immediately after byte `0x20`:
//! 1. **`FP32` `RMSNorm` gain vectors** (`(2 * L + 1) * D` little-endian `f32` values):
//!    for each layer `0..L`: `rms_att[D]`, `rms_ffn[D]`; followed by `rms_final[D]`.
//! 2. **Quantized `INT8` weight blocks** (each stored as `rows` little-endian `f32` scale factors
//!    followed by `rows * cols` row-major signed `i8` weights):
//!    - `token_embedding [V, D]` (also shared as tied output classifier weights)
//!    - per layer `0..L`: `wq [D, D]`, `wk [D, D]`, `wv [D, D]`, `wo [D, D]`,
//!      `w1 [H, D]`, `w2 [D, H]`, `w3 [H, D]`
//! 3. **Optional trailing vocabulary table:** `V` length-prefixed UTF-8 strings (`[len: u8][bytes]`).
//!    When omitted, tokens default to the 96-symbol printable ASCII alphabet (`'\n'` + `' '..='~'`).

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use crate::bigram::decode_ascii;
use crate::ops::{QuantizedTensor, quantize_slice_i8, sin_f32};

/// 4-byte ASCII magic signature at offset `0x00` of every `.klastai` file.
pub const KLASTAI_MAGIC: [u8; 4] = *b"KAI1";

/// Current `.klastai` binary specification version (`1`).
pub const KLASTAI_VERSION: u32 = 1;

/// Exact byte length of the fixed `.klastai` file header (`32` bytes = two 16-byte `hexdump` rows).
pub const KLASTAI_HEADER_BYTES: usize = 32;

/// Upper sanity cap on model dimensions for bare-metal `klastOS` boards.
const MAX_SANITY_DIM: u32 = 4096;
const MAX_SANITY_VOCAB: u32 = 65_536;
const MAX_SANITY_LAYERS: u32 = 64;
const MAX_SANITY_SEQ_LEN: u32 = 8192;

/// Validation or deserialization error encountered while parsing a `.klastai` binary blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// File is shorter than the 32-byte `KAI1` header.
    HeaderTooShort {
        /// Actual byte count received.
        actual_bytes: usize,
    },
    /// First four bytes did not match `b"KAI1"`.
    BadMagic([u8; 4]),
    /// Unsupported format version number.
    UnsupportedVersion(u32),
    /// Header hyperparameter violated structural Transformer constraints (e.g. `dim % n_heads != 0`).
    InvalidHyperparameter(&'static str),
    /// File ended before all declared `FP32` and `INT8` weight tensors were read.
    TruncatedPayload {
        /// Minimum expected byte count from header math.
        expected_min_bytes: usize,
        /// Actual file size in bytes.
        actual_bytes: usize,
    },
    /// Trailing vocabulary table was truncated or contained invalid UTF-8.
    MalformedVocabTable(&'static str),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeaderTooShort { actual_bytes } => write!(
                f,
                ".klastai file too short for 32-byte header ({actual_bytes} B)"
            ),
            Self::BadMagic(found) => write!(
                f,
                "invalid .klastai magic {:02x?} (expected b\"KAI1\" = [4b, 41, 49, 31])",
                found
            ),
            Self::UnsupportedVersion(v) => {
                write!(f, "unsupported .klastai format version {v} (expected 1)")
            }
            Self::InvalidHyperparameter(msg) => write!(f, "invalid .klastai header: {msg}"),
            Self::TruncatedPayload {
                expected_min_bytes,
                actual_bytes,
            } => write!(
                f,
                "truncated .klastai tensor payload: expected >= {expected_min_bytes} B, got {actual_bytes} B"
            ),
            Self::MalformedVocabTable(msg) => write!(f, "malformed .klastai vocabulary: {msg}"),
        }
    }
}

/// Metadata describing the byte offset and dimensions of a single tensor inside a `.klastai` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorDescriptor {
    /// Human-readable tensor identifier (e.g., `"token_embedding"`, `"layer0.wq"`).
    pub name: String,
    /// Output rows (`1` for 1D `RMSNorm` vectors).
    pub rows: usize,
    /// Input columns (`D` for 1D `RMSNorm` vectors).
    pub cols: usize,
    /// Starting byte offset inside the `.klastai` file.
    pub byte_offset: usize,
    /// Bytes used by `FP32` values (`rows * 4` per-row scales, or `cols * 4` for `RMSNorm`).
    pub fp32_bytes: usize,
    /// Bytes used by quantized `INT8` weights (`0` for unquantized `RMSNorm` vectors).
    pub int8_bytes: usize,
}

impl TensorDescriptor {
    /// Total serialized bytes occupied by this tensor (`fp32_bytes + int8_bytes`).
    #[inline]
    pub const fn total_bytes(&self) -> usize {
        self.fp32_bytes + self.int8_bytes
    }

    /// Number of logical model parameters stored in this tensor (`rows * cols`).
    #[inline]
    pub const fn param_count(&self) -> usize {
        self.rows * self.cols
    }
}

/// Fixed 32-byte little-endian `.klastai` (`KAI1`) model architecture header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KlastAiHeader {
    /// Format version (`1`).
    pub version: u32,
    /// Number of tokens in vocabulary (`V`).
    pub vocab_size: u32,
    /// Embedding and residual stream width (`D`).
    pub dim: u32,
    /// SwiGLU feed-forward hidden dimension (`H`).
    pub hidden_dim: u32,
    /// Number of stacked Transformer layers (`L`).
    pub n_layers: u32,
    /// Number of query/key attention heads (`N_H`).
    pub n_heads: u32,
    /// Maximum context window length in tokens (`S`).
    pub seq_len: u32,
}

impl KlastAiHeader {
    /// Parses and validates a 32-byte [`KlastAiHeader`] from the start of `bytes`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        if bytes.len() < KLASTAI_HEADER_BYTES {
            return Err(FormatError::HeaderTooShort {
                actual_bytes: bytes.len(),
            });
        }

        let magic = [bytes[0], bytes[1], bytes[2], bytes[3]];
        if magic != KLASTAI_MAGIC {
            return Err(FormatError::BadMagic(magic));
        }

        let version = read_u32_le(bytes, 0x04);
        if version != KLASTAI_VERSION {
            return Err(FormatError::UnsupportedVersion(version));
        }

        let header = Self {
            version,
            vocab_size: read_u32_le(bytes, 0x08),
            dim: read_u32_le(bytes, 0x0C),
            hidden_dim: read_u32_le(bytes, 0x10),
            n_layers: read_u32_le(bytes, 0x14),
            n_heads: read_u32_le(bytes, 0x18),
            seq_len: read_u32_le(bytes, 0x1C),
        };
        header.validate()?;
        Ok(header)
    }

    /// Serializes this header into its exact 32-byte little-endian on-disk representation.
    pub fn to_bytes(&self) -> [u8; KLASTAI_HEADER_BYTES] {
        let mut out = [0u8; KLASTAI_HEADER_BYTES];
        out[0x00..0x04].copy_from_slice(&KLASTAI_MAGIC);
        out[0x04..0x08].copy_from_slice(&self.version.to_le_bytes());
        out[0x08..0x0C].copy_from_slice(&self.vocab_size.to_le_bytes());
        out[0x0C..0x10].copy_from_slice(&self.dim.to_le_bytes());
        out[0x10..0x14].copy_from_slice(&self.hidden_dim.to_le_bytes());
        out[0x14..0x18].copy_from_slice(&self.n_layers.to_le_bytes());
        out[0x18..0x1C].copy_from_slice(&self.n_heads.to_le_bytes());
        out[0x1C..0x20].copy_from_slice(&self.seq_len.to_le_bytes());
        out
    }

    /// Validates all hyperparameter bounds and `RoPE` even-head-width invariants.
    pub fn validate(&self) -> Result<(), FormatError> {
        if self.vocab_size == 0 || self.vocab_size > MAX_SANITY_VOCAB {
            return Err(FormatError::InvalidHyperparameter(
                "vocab_size must be in 1..=65536",
            ));
        }
        if self.dim == 0 || self.dim > MAX_SANITY_DIM {
            return Err(FormatError::InvalidHyperparameter(
                "dim must be in 1..=4096",
            ));
        }
        if self.hidden_dim == 0 || self.hidden_dim > MAX_SANITY_DIM * 4 {
            return Err(FormatError::InvalidHyperparameter(
                "hidden_dim must be in 1..=16384",
            ));
        }
        if self.n_layers == 0 || self.n_layers > MAX_SANITY_LAYERS {
            return Err(FormatError::InvalidHyperparameter(
                "n_layers must be in 1..=64",
            ));
        }
        if self.n_heads == 0 || !self.dim.is_multiple_of(self.n_heads) {
            return Err(FormatError::InvalidHyperparameter(
                "dim must be evenly divisible by n_heads",
            ));
        }
        let head_dim = self.dim / self.n_heads;
        if head_dim < 2 || !head_dim.is_multiple_of(2) {
            return Err(FormatError::InvalidHyperparameter(
                "head_dim (dim / n_heads) must be an even integer >= 2 for RoPE",
            ));
        }
        if self.seq_len == 0 || self.seq_len > MAX_SANITY_SEQ_LEN {
            return Err(FormatError::InvalidHyperparameter(
                "seq_len must be in 1..=8192",
            ));
        }
        Ok(())
    }

    /// Width of each individual attention head (`dim / n_heads`).
    #[inline]
    pub const fn head_dim(&self) -> usize {
        (self.dim / self.n_heads) as usize
    }

    /// Count of unquantized `FP32` `RMSNorm` parameters (`(2 * n_layers + 1) * dim`).
    #[inline]
    pub const fn rmsnorm_params(&self) -> usize {
        (2 * (self.n_layers as usize) + 1) * (self.dim as usize)
    }

    /// Count of symmetric `INT8`-quantized matrix parameters across embeddings, attention, and FFN.
    #[inline]
    pub const fn quantized_params(&self) -> usize {
        let v = self.vocab_size as usize;
        let d = self.dim as usize;
        let h = self.hidden_dim as usize;
        let l = self.n_layers as usize;
        let embed = v * d;
        let per_layer = 4 * (d * d) + 3 * (h * d);
        embed + l * per_layer
    }

    /// Total learnable parameters in the model (`rmsnorm_params + quantized_params`).
    #[inline]
    pub const fn total_params(&self) -> usize {
        self.rmsnorm_params() + self.quantized_params()
    }

    /// Number of per-row `FP32` quantization scale factors stored across all `INT8` matrices.
    #[inline]
    pub const fn total_scale_floats(&self) -> usize {
        let v = self.vocab_size as usize;
        let d = self.dim as usize;
        let h = self.hidden_dim as usize;
        let l = self.n_layers as usize;
        v + l * (4 * d + 2 * h + d)
    }

    /// Minimum valid `.klastai` file size in bytes (32 B header + `RMSNorm` + scales + `INT8` weights).
    #[inline]
    pub const fn min_file_bytes(&self) -> usize {
        KLASTAI_HEADER_BYTES
            + self.rmsnorm_params() * 4
            + self.total_scale_floats() * 4
            + self.quantized_params()
    }

    /// Size in bytes that the exact same parameters would occupy if stored as unquantized `FP32`.
    #[inline]
    pub const fn fp32_equivalent_bytes(&self) -> usize {
        self.total_params() * 4
    }

    /// Builds the ordered byte-offset map of every `RMSNorm` and `INT8` tensor in the file.
    pub fn tensor_descriptors(&self) -> Vec<TensorDescriptor> {
        let v = self.vocab_size as usize;
        let d = self.dim as usize;
        let h = self.hidden_dim as usize;
        let l = self.n_layers as usize;

        let mut list = Vec::with_capacity(2 + l * 9);
        let mut cursor = KLASTAI_HEADER_BYTES;

        // 1. FP32 RMSNorm vectors
        for layer in 0..l {
            list.push(TensorDescriptor {
                name: format!("layer{layer}.rms_att"),
                rows: 1,
                cols: d,
                byte_offset: cursor,
                fp32_bytes: d * 4,
                int8_bytes: 0,
            });
            cursor += d * 4;

            list.push(TensorDescriptor {
                name: format!("layer{layer}.rms_ffn"),
                rows: 1,
                cols: d,
                byte_offset: cursor,
                fp32_bytes: d * 4,
                int8_bytes: 0,
            });
            cursor += d * 4;
        }
        list.push(TensorDescriptor {
            name: String::from("rms_final"),
            rows: 1,
            cols: d,
            byte_offset: cursor,
            fp32_bytes: d * 4,
            int8_bytes: 0,
        });
        cursor += d * 4;

        // 2. INT8 Quantized matrices (`[f32 scales: rows * 4][i8 weights: rows * cols]`)
        let mut push_q8 = |name: String, rows: usize, cols: usize| {
            let fp32_bytes = rows * 4;
            let int8_bytes = rows * cols;
            list.push(TensorDescriptor {
                name,
                rows,
                cols,
                byte_offset: cursor,
                fp32_bytes,
                int8_bytes,
            });
            cursor += fp32_bytes + int8_bytes;
        };

        push_q8(String::from("token_embedding"), v, d);
        for layer in 0..l {
            push_q8(format!("layer{layer}.wq"), d, d);
            push_q8(format!("layer{layer}.wk"), d, d);
            push_q8(format!("layer{layer}.wv"), d, d);
            push_q8(format!("layer{layer}.wo"), d, d);
            push_q8(format!("layer{layer}.w1"), h, d);
            push_q8(format!("layer{layer}.w2"), d, h);
            push_q8(format!("layer{layer}.w3"), h, d);
        }

        list
    }
}

/// Owned `INT8`-quantized 2D matrix (`scales` + `data`) loaded safely from a `.klastai` file.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnedQuantizedTensor {
    /// Per-row `FP32` dequantization scale factors (`rows` elements).
    pub scales: Vec<f32>,
    /// Contiguous row-major `INT8` weights (`rows * cols` elements).
    pub data: Vec<i8>,
    /// Number of output rows.
    pub rows: usize,
    /// Number of input columns per row.
    pub cols: usize,
}

impl OwnedQuantizedTensor {
    /// Quantizes an `FP32` row-major matrix of shape `[rows, cols]` into an [`OwnedQuantizedTensor`].
    pub fn from_fp32_matrix(src: &[f32], rows: usize, cols: usize) -> Self {
        assert_eq!(src.len(), rows * cols);
        let mut scales = vec![0.0f32; rows];
        let mut data = vec![0i8; rows * cols];
        for (r, scale_slot) in scales.iter_mut().enumerate() {
            let start = r * cols;
            let end = start + cols;
            *scale_slot = quantize_slice_i8(&src[start..end], &mut data[start..end]);
        }
        Self {
            scales,
            data,
            rows,
            cols,
        }
    }

    /// Borrows this tensor as a zero-copy [`QuantizedTensor`] view for [`crate::ops::matmul_q8`].
    #[inline]
    pub fn as_view(&self) -> QuantizedTensor<'_> {
        QuantizedTensor::new(&self.data, &self.scales, self.rows, self.cols)
    }

    fn write_into(&self, dst: &mut Vec<u8>) {
        for &s in &self.scales {
            dst.extend_from_slice(&s.to_le_bytes());
        }
        for &q in &self.data {
            dst.push(q as u8);
        }
    }
}

/// Per-layer weights (`RMSNorm` vectors + Attention `wq,wk,wv,wo` + SwiGLU `w1,w2,w3`).
#[derive(Debug, Clone, PartialEq)]
pub struct KlastAiLayerWeights {
    /// Pre-attention `RMSNorm` gain (`[dim]`).
    pub rms_att: Vec<f32>,
    /// Pre-FFN `RMSNorm` gain (`[dim]`).
    pub rms_ffn: Vec<f32>,
    /// Query projection (`[dim, dim]`).
    pub wq: OwnedQuantizedTensor,
    /// Key projection (`[dim, dim]`).
    pub wk: OwnedQuantizedTensor,
    /// Value projection (`[dim, dim]`).
    pub wv: OwnedQuantizedTensor,
    /// Multi-head output projection (`[dim, dim]`).
    pub wo: OwnedQuantizedTensor,
    /// SwiGLU gate projection (`[hidden_dim, dim]`).
    pub w1: OwnedQuantizedTensor,
    /// SwiGLU down projection (`[dim, hidden_dim]`).
    pub w2: OwnedQuantizedTensor,
    /// SwiGLU up projection (`[hidden_dim, dim]`).
    pub w3: OwnedQuantizedTensor,
}

/// Complete deserialized `.klastai` (`KAI1`) Nano-Transformer model in `#![no_std]` heap memory.
#[derive(Debug, Clone, PartialEq)]
pub struct KlastAiModel {
    /// Validated 32-byte `KAI1` architecture header.
    pub header: KlastAiHeader,
    /// Quantized token embedding matrix (`[vocab_size, dim]`, shared with output classifier).
    pub token_embedding: OwnedQuantizedTensor,
    /// Stacked Transformer block weights (`n_layers` elements).
    pub layers: Vec<KlastAiLayerWeights>,
    /// Final pre-logit `RMSNorm` gain (`[dim]`).
    pub rms_final: Vec<f32>,
    /// Decoded UTF-8 token strings (`vocab_size` entries).
    pub vocab: Vec<String>,
}

impl KlastAiModel {
    /// Parses and validates a complete `.klastai` model from `bytes` without any `unsafe` code.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        let header = KlastAiHeader::from_bytes(bytes)?;
        let min_bytes = header.min_file_bytes();
        if bytes.len() < min_bytes {
            return Err(FormatError::TruncatedPayload {
                expected_min_bytes: min_bytes,
                actual_bytes: bytes.len(),
            });
        }

        let v = header.vocab_size as usize;
        let d = header.dim as usize;
        let h = header.hidden_dim as usize;
        let l = header.n_layers as usize;

        let mut cursor = KLASTAI_HEADER_BYTES;

        // 1. Read FP32 RMSNorm vectors
        let mut rms_att_list = Vec::with_capacity(l);
        let mut rms_ffn_list = Vec::with_capacity(l);
        for _ in 0..l {
            rms_att_list.push(read_f32_vec(bytes, &mut cursor, d));
            rms_ffn_list.push(read_f32_vec(bytes, &mut cursor, d));
        }
        let rms_final = read_f32_vec(bytes, &mut cursor, d);

        // 2. Read quantized INT8 tensor blocks
        let token_embedding = read_q8_tensor(bytes, &mut cursor, v, d);
        let mut layers = Vec::with_capacity(l);
        for ((rms_att, rms_ffn), _) in rms_att_list
            .into_iter()
            .zip(rms_ffn_list.into_iter())
            .zip(0..l)
        {
            let wq = read_q8_tensor(bytes, &mut cursor, d, d);
            let wk = read_q8_tensor(bytes, &mut cursor, d, d);
            let wv = read_q8_tensor(bytes, &mut cursor, d, d);
            let wo = read_q8_tensor(bytes, &mut cursor, d, d);
            let w1 = read_q8_tensor(bytes, &mut cursor, h, d);
            let w2 = read_q8_tensor(bytes, &mut cursor, d, h);
            let w3 = read_q8_tensor(bytes, &mut cursor, h, d);
            layers.push(KlastAiLayerWeights {
                rms_att,
                rms_ffn,
                wq,
                wk,
                wv,
                wo,
                w1,
                w2,
                w3,
            });
        }

        debug_assert_eq!(cursor, min_bytes);

        // 3. Parse optional trailing vocabulary table (`[u8 len][utf8...] * vocab_size`)
        let vocab = if cursor == bytes.len() {
            default_vocab_strings(v)
        } else {
            let mut toks = Vec::with_capacity(v);
            for _ in 0..v {
                if cursor >= bytes.len() {
                    return Err(FormatError::MalformedVocabTable(
                        "unexpected EOF while reading token length",
                    ));
                }
                let tlen = bytes[cursor] as usize;
                cursor += 1;
                if cursor + tlen > bytes.len() {
                    return Err(FormatError::MalformedVocabTable(
                        "token byte slice exceeds file size",
                    ));
                }
                let s = core::str::from_utf8(&bytes[cursor..cursor + tlen]).map_err(|_| {
                    FormatError::MalformedVocabTable("token entry is not valid UTF-8")
                })?;
                toks.push(String::from(s));
                cursor += tlen;
            }
            toks
        };

        Ok(Self {
            header,
            token_embedding,
            layers,
            rms_final,
            vocab,
        })
    }

    /// Serializes this [`KlastAiModel`] into a valid `.klastai` (`KAI1` v1) byte buffer.
    pub fn to_bytes(&self) -> Vec<u8> {
        let vocab_extra: usize = self.vocab.iter().map(|t| 1 + t.len()).sum();
        let mut out = Vec::with_capacity(self.header.min_file_bytes() + vocab_extra);
        out.extend_from_slice(&self.header.to_bytes());

        for layer in &self.layers {
            write_f32_slice(&layer.rms_att, &mut out);
            write_f32_slice(&layer.rms_ffn, &mut out);
        }
        write_f32_slice(&self.rms_final, &mut out);

        self.token_embedding.write_into(&mut out);
        for layer in &self.layers {
            layer.wq.write_into(&mut out);
            layer.wk.write_into(&mut out);
            layer.wv.write_into(&mut out);
            layer.wo.write_into(&mut out);
            layer.w1.write_into(&mut out);
            layer.w2.write_into(&mut out);
            layer.w3.write_into(&mut out);
        }

        if self.vocab.len() == self.header.vocab_size as usize {
            for tok in &self.vocab {
                let b = tok.as_bytes();
                let clamped = b.len().min(255);
                out.push(clamped as u8);
                out.extend_from_slice(&b[..clamped]);
            }
        }

        out
    }
}

/// Builds a deterministic, inspectable `92.3 KiB` demo `.klastai` binary (`88,384` parameters:
/// `vocab_size=96, dim=64, hidden_dim=128, n_layers=2, n_heads=4, seq_len=128`) used by unit
/// tests and staged at `/models/nano_mochi.klastai` on the `klastOS` FAT32 SD image.
pub fn build_demo_klastai_bytes() -> Vec<u8> {
    let header = KlastAiHeader {
        version: KLASTAI_VERSION,
        vocab_size: 96,
        dim: 64,
        hidden_dim: 128,
        n_layers: 2,
        n_heads: 4,
        seq_len: 128,
    };

    let make_synth_q8 = |rows: usize, cols: usize, phase_seed: u32| -> OwnedQuantizedTensor {
        let mut fp32_vals = Vec::with_capacity(rows * cols);
        for i in 0..(rows * cols) {
            let phase = ((i as u32).wrapping_mul(17).wrapping_add(phase_seed) % 1024) as f32;
            fp32_vals.push(0.25 * sin_f32(phase * 0.012_271_847));
        }
        OwnedQuantizedTensor::from_fp32_matrix(&fp32_vals, rows, cols)
    };

    let d = header.dim as usize;
    let h = header.hidden_dim as usize;
    let v = header.vocab_size as usize;

    let token_embedding = make_synth_q8(v, d, 11);
    let mut layers = Vec::with_capacity(header.n_layers as usize);
    for l in 0..(header.n_layers as u32) {
        let base = 100 + l * 97;
        layers.push(KlastAiLayerWeights {
            rms_att: vec![1.0f32; d],
            rms_ffn: vec![1.0f32; d],
            wq: make_synth_q8(d, d, base + 1),
            wk: make_synth_q8(d, d, base + 2),
            wv: make_synth_q8(d, d, base + 3),
            wo: make_synth_q8(d, d, base + 4),
            w1: make_synth_q8(h, d, base + 5),
            w2: make_synth_q8(d, h, base + 6),
            w3: make_synth_q8(h, d, base + 7),
        });
    }

    let model = KlastAiModel {
        header,
        token_embedding,
        layers,
        rms_final: vec![1.0f32; d],
        vocab: default_vocab_strings(v),
    };
    model.to_bytes()
}

#[inline]
fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn read_f32_vec(bytes: &[u8], cursor: &mut usize, count: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let o = *cursor;
        let val = f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        out.push(val);
        *cursor += 4;
    }
    out
}

fn read_q8_tensor(
    bytes: &[u8],
    cursor: &mut usize,
    rows: usize,
    cols: usize,
) -> OwnedQuantizedTensor {
    let scales = read_f32_vec(bytes, cursor, rows);
    let total = rows * cols;
    let mut data = Vec::with_capacity(total);
    for &b in &bytes[*cursor..*cursor + total] {
        data.push(b as i8);
    }
    *cursor += total;
    OwnedQuantizedTensor {
        scales,
        data,
        rows,
        cols,
    }
}

fn write_f32_slice(slice: &[f32], dst: &mut Vec<u8>) {
    for &v in slice {
        dst.extend_from_slice(&v.to_le_bytes());
    }
}

fn default_vocab_strings(vocab_size: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(vocab_size);
    for idx in 0..vocab_size {
        let mut s = String::with_capacity(4);
        if idx < 96 {
            s.push(decode_ascii(idx));
        } else {
            s = format!("<tok{idx}>");
        }
        out.push(s);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_hexdump_layout_and_parameter_counts_are_exact() {
        let blob = build_demo_klastai_bytes();
        // Verify exact 32-byte header fields for `hexdump` inspection!
        assert_eq!(&blob[0x00..0x04], b"KAI1");
        assert_eq!(read_u32_le(&blob, 0x04), 1); // version
        assert_eq!(read_u32_le(&blob, 0x08), 96); // vocab_size
        assert_eq!(read_u32_le(&blob, 0x0C), 64); // dim
        assert_eq!(read_u32_le(&blob, 0x10), 128); // hidden_dim
        assert_eq!(read_u32_le(&blob, 0x14), 2); // n_layers
        assert_eq!(read_u32_le(&blob, 0x18), 4); // n_heads
        assert_eq!(read_u32_le(&blob, 0x1C), 128); // seq_len

        let hdr = KlastAiHeader::from_bytes(&blob).expect("valid demo header");
        assert_eq!(hdr.head_dim(), 16);
        assert_eq!(hdr.rmsnorm_params(), 320);
        assert_eq!(hdr.quantized_params(), 88_064);
        assert_eq!(hdr.total_params(), 88_384);
        assert_eq!(hdr.min_file_bytes(), 94_368);
        assert_eq!(blob.len(), 94_368 + 192); // + 96 * 2-byte ASCII vocab entries = 94,560 B

        // Round-trip full model parse + re-serialize
        let parsed = KlastAiModel::from_bytes(&blob).expect("valid demo model");
        assert_eq!(parsed.layers.len(), 2);
        assert_eq!(parsed.vocab.len(), 96);
        assert_eq!(parsed.vocab[0], "\n");
        assert_eq!(parsed.vocab[1], " ");
        assert_eq!(parsed.to_bytes(), blob);
    }

    #[test]
    fn rejects_bad_magic_odd_head_dim_and_truncation() {
        let mut blob = build_demo_klastai_bytes();
        assert_eq!(
            KlastAiHeader::from_bytes(&blob[..16]),
            Err(FormatError::HeaderTooShort { actual_bytes: 16 })
        );

        let mut bad_magic = blob.clone();
        bad_magic[0..4].copy_from_slice(b"GGUF");
        assert_eq!(
            KlastAiHeader::from_bytes(&bad_magic),
            Err(FormatError::BadMagic(*b"GGUF"))
        );

        // Make dim=60, n_heads=4 -> head_dim=15 (odd, invalid for RoPE!)
        let mut odd_head = blob.clone();
        odd_head[0x0C..0x10].copy_from_slice(&60u32.to_le_bytes());
        assert!(matches!(
            KlastAiHeader::from_bytes(&odd_head),
            Err(FormatError::InvalidHyperparameter(_))
        ));

        // Truncate payload by 100 bytes below `min_file_bytes`
        blob.truncate(1024);
        assert!(matches!(
            KlastAiModel::from_bytes(&blob),
            Err(FormatError::TruncatedPayload { .. })
        ));
    }
}
