// SPDX-License-Identifier: GPL-3.0-only
//! # `klast-ai`
//!
//! Zero-dependency `#![no_std]` + `alloc` language-modeling and symmetric `INT8` Nano-Transformer
//! primitives for `klastOS` and Volume III (*AI Demystified: Building a Nano-Transformer from
//! Scratch on klastOS & Orange Pi RV2*):
//! - **Chapter 3 Foundations:** [`neuron_weighted_sum`], [`relu`], and `examples/tiny_xor.rs`.
//! - **Cycle 1 ([`bigram`]):** ~100-line character-level Bigram/Markov statistical predictor with
//!   an embedded sample corpus and temperature-controlled sampling.
//! - **Cycle 2 ([`format`] & [`ops`]):** `hexdump`-inspectable `.klastai` (`KAI1`) binary model
//!   format plus pure `#![no_std]` quantized math (`dot_product_i8_scalar`, `matmul_q8`,
//!   `rmsnorm`, `softmax`, `silu`, and `rope`).
//! - **Cycle 3 ([`transformer`]):** Complete Llama-style quantized Nano-Transformer forward pass
//!   (`embed_token`, `causal_self_attention_step` with `RoPE` & `KV-Cache`, `swiglu_ffn_step`,
//!   greedy BPE subword `encode_prompt`, and stateful cooperative [`NanoGenerator`]).
//! - **Cycle 4 ([`ops::DotBackend`]):** Ratified 64-bit RISC-V Vector 1.0 (`RVV 1.0`) SIMD
//!   `INT8` dot-product acceleration (`dot_product_i8_rvv` on `riscv64`) with runtime scalar/RVV
//!   backend switching for live hardware benchmarking (`ai bench`).

#![no_std]
// 100% of portable Rust in `klast-ai` is unsafe-free (`#![deny(unsafe_code)]`); only the
// single `#[cfg(target_arch = "riscv64")]` ratified RVV 1.0 inline-assembly routine
// `ops::dot_product_i8_rvv` opts into `#[allow(unsafe_code)]`.
#![deny(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod bigram;
pub mod format;
pub mod ops;
pub mod transformer;

pub use bigram::{BIGRAM_VOCAB_SIZE, BigramModel, DEFAULT_CORPUS, decode_ascii, encode_ascii};
pub use format::{
    FormatError, KLASTAI_HEADER_BYTES, KLASTAI_MAGIC, KLASTAI_VERSION, KlastAiHeader,
    KlastAiLayerWeights, KlastAiModel, OwnedQuantizedTensor, TensorDescriptor,
    build_demo_klastai_bytes,
};
#[cfg(target_arch = "riscv64")]
pub use ops::dot_product_i8_rvv;
pub use ops::{
    DotBackend, QuantizedTensor, XorShift64, active_dot_backend, argmax, dot_product_i8,
    dot_product_i8_scalar, has_rvv10_compiled, matmul_q8, quantize_slice_i8, rmsnorm, rope,
    sample_from_logits, set_dot_backend, silu, silu_inplace, softmax,
};
pub use transformer::{
    NanoGenerator, NanoRunState, RMSNORM_EPS, causal_self_attention_step, embed_token,
    encode_prompt, forward_token, generate_text, swiglu_ffn_step,
};

/// Single artificial neuron weighted sum: `z = sum(w[i] * x[i]) + bias`.
#[inline]
pub fn neuron_weighted_sum(inputs: &[f32], weights: &[f32], bias: f32) -> f32 {
    let mut z = bias;
    for (w, x) in weights.iter().zip(inputs.iter()) {
        z += (*w) * (*x);
    }
    z
}

/// Rectified Linear Unit (`ReLU`): passes positive signals unchanged and clamps negatives to `0.0`.
#[inline]
pub fn relu(z: f32) -> f32 {
    if z > 0.0 { z } else { 0.0 }
}
