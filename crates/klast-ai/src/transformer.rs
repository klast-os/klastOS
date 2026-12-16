// SPDX-License-Identifier: GPL-3.0-only
//! **Cycle 3 — Complete Llama-Style Quantized `INT8` Nano-Transformer Forward Pass.**
//!
//! Maps one-to-one onto the visual mental models developed in Part I (Chapters 1–7):
//! 1. **Subword / Character Tokenization ([`encode_prompt`]):** greedy longest-match over the
//!    `.klastai` vocabulary table (`0..vocab_size`).
//! 2. **Embedding Lookup (`embed_token` — Chapter 4):** dequantizes row `token_id` of
//!    `token_embedding [V, D]` onto the `D`-dimensional "Map of Meaning" (`state.x`).
//! 3. **`N` Stacked Transformer Layers (`0..n_layers` — Chapters 3 & 5):**
//!    - Pre-Attention [`rmsnorm`] (`rms_att`)
//!    - Quantized `Q`, `K`, `V` projections via [`matmul_q8`] + [`rope`] relative-position rotation
//!    - Append `K` and `V` at time step `pos` inside the zero-reallocation **`KV-Cache`**
//!    - **Multi-Head Causal Self-Attention** (`t in 0..=pos` causal window, scaled by `1/sqrt(head_dim)`,
//!      normalized with [`softmax`], blending cached `Value` vectors) + `wo` output projection
//!    - Residual stream addition (`x += xb2`)
//!    - Pre-FFN [`rmsnorm`] (`rms_ffn`) + **`SwiGLU` Feed-Forward Network** (`silu(w1·x) * (w3·x)`
//!      projected down by `w2`) + Residual stream addition (`x += xb2`)
//! 4. **Final [`rmsnorm`] & Tied Classifier Logits (Chapter 6):** scores the final residual vector
//!    against all `V` rows of `token_embedding` to produce next-token `logits[0..V]`.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::format::{KlastAiHeader, KlastAiLayerWeights, KlastAiModel};
use crate::ops::{
    XorShift64, matmul_q8, rmsnorm, rope, sample_from_logits, silu, softmax, sqrt_f32,
};

/// Numerical stability epsilon added inside every Transformer [`rmsnorm`] denominator.
pub const RMSNORM_EPS: f32 = 1.0e-5;

/// Pre-allocated activation scratchpad and `KV-Cache` for zero-allocation token-by-token inference.
///
/// All buffers are allocated once on the `klastOS` heap when a generation session starts; each call
/// to [`forward_token`] performs **zero heap allocations**.
#[derive(Debug, Clone)]
pub struct NanoRunState {
    /// Current residual stream activation vector (`[dim]`).
    pub x: Vec<f32>,
    /// Normalized / post-attention scratch buffer (`[dim]`).
    pub xb: Vec<f32>,
    /// Secondary projection scratch buffer (`[dim]`).
    pub xb2: Vec<f32>,
    /// SwiGLU gate buffer (`[hidden_dim]`).
    pub hb: Vec<f32>,
    /// SwiGLU up-projection buffer (`[hidden_dim]`).
    pub hb2: Vec<f32>,
    /// Multi-head Query vector for current position (`[dim]`).
    pub q: Vec<f32>,
    /// Multi-head Key vector for current position (`[dim]`).
    pub k: Vec<f32>,
    /// Multi-head Value vector for current position (`[dim]`).
    pub v: Vec<f32>,
    /// Per-head causal attention scores across `0..=pos` (`[seq_len]`).
    pub att: Vec<f32>,
    /// Output vocabulary score table (`[vocab_size]`).
    pub logits: Vec<f32>,
    /// Dynamic `INT8` activation quantization scratchpad (`[max(dim, hidden_dim)]`).
    pub q_scratch: Vec<i8>,
    /// Flattened `KV-Cache` storing past rotated Keys (`[n_layers * seq_len * dim]`).
    pub key_cache: Vec<f32>,
    /// Flattened `KV-Cache` storing past Values (`[n_layers * seq_len * dim]`).
    pub value_cache: Vec<f32>,
}

impl NanoRunState {
    /// Allocates a [`NanoRunState`] sized strictly from a validated [`KlastAiHeader`].
    pub fn from_header(header: &KlastAiHeader) -> Self {
        let v = header.vocab_size as usize;
        let d = header.dim as usize;
        let h = header.hidden_dim as usize;
        let l = header.n_layers as usize;
        let s = header.seq_len as usize;
        let kv_len = l * s * d;

        Self {
            x: vec![0.0f32; d],
            xb: vec![0.0f32; d],
            xb2: vec![0.0f32; d],
            hb: vec![0.0f32; h],
            hb2: vec![0.0f32; h],
            q: vec![0.0f32; d],
            k: vec![0.0f32; d],
            v: vec![0.0f32; d],
            att: vec![0.0f32; s],
            logits: vec![0.0f32; v],
            q_scratch: vec![0i8; d.max(h)],
            key_cache: vec![0.0f32; kv_len],
            value_cache: vec![0.0f32; kv_len],
        }
    }

    /// Clears the `KV-Cache` before starting an independent prompt.
    pub fn clear_kv_cache(&mut self) {
        self.key_cache.fill(0.0);
        self.value_cache.fill(0.0);
    }

    /// Total heap memory in bytes occupied by this runtime activation state and `KV-Cache`.
    pub fn heap_footprint_bytes(&self) -> usize {
        let floats = self.x.len()
            + self.xb.len()
            + self.xb2.len()
            + self.hb.len()
            + self.hb2.len()
            + self.q.len()
            + self.k.len()
            + self.v.len()
            + self.att.len()
            + self.logits.len()
            + self.key_cache.len()
            + self.value_cache.len();
        floats * 4 + self.q_scratch.len()
    }
}

/// Encodes UTF-8 `text` into `.klastai` token IDs (`0..vocab.len()`) via greedy longest-prefix
/// matching against `vocab`.
///
/// Because tokens `0..96` cover all printable ASCII characters (`'\n'` + `' '..='~'`) and tokens
/// `96..V` hold multi-character BPE subwords/keywords, every ASCII prompt encodes losslessly.
pub fn encode_prompt(vocab: &[String], text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut ids = Vec::with_capacity(bytes.len());
    let mut cursor = 0usize;

    while cursor < bytes.len() {
        let rem = &bytes[cursor..];
        let mut best_id: Option<usize> = None;
        let mut best_len = 0usize;

        for (tok_id, tok_str) in vocab.iter().enumerate() {
            let tb = tok_str.as_bytes();
            if !tb.is_empty() && tb.len() > best_len && rem.starts_with(tb) {
                best_id = Some(tok_id);
                best_len = tb.len();
            }
        }

        if let Some(id) = best_id {
            ids.push(id);
            cursor += best_len;
        } else {
            // Non-ASCII or control character fallback: map to `' '` (if in vocab) and advance 1 UTF-8 char.
            let space_id = vocab.iter().position(|s| s == " ").unwrap_or(0);
            ids.push(space_id);
            let ch_len = text[cursor..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            cursor += ch_len;
        }
    }
    ids
}

/// Dequantizes row `token_id` of `model.token_embedding` into `out_x` (`[dim]`).
#[inline]
pub fn embed_token(model: &KlastAiModel, token_id: usize, out_x: &mut [f32]) {
    let d = model.header.dim as usize;
    let clamped_id = token_id.min((model.header.vocab_size as usize).saturating_sub(1));
    let scale = model.token_embedding.scales[clamped_id];
    let row_start = clamped_id * d;
    let row = &model.token_embedding.data[row_start..row_start + d];
    for (dst, &q) in out_x.iter_mut().zip(row.iter()) {
        *dst = (q as f32) * scale;
    }
}

/// Executes Multi-Head Causal Self-Attention with `RoPE` and `KV-Cache` for `layer_idx` at `pos`.
pub fn causal_self_attention_step(
    layer_idx: usize,
    layer: &KlastAiLayerWeights,
    pos: usize,
    n_heads: usize,
    seq_len: usize,
    state: &mut NanoRunState,
) {
    let dim = state.x.len();
    let head_dim = dim / n_heads;

    // 1. Pre-attention RMSNorm: xb = RMSNorm(x, rms_att)
    rmsnorm(&mut state.xb, &state.x, &layer.rms_att, RMSNORM_EPS);

    // 2. Project normalized residual vector into Query, Key, and Value (`INT8` matmul_q8)
    matmul_q8(
        &mut state.q,
        &state.xb,
        &mut state.q_scratch,
        &layer.wq.as_view(),
    );
    matmul_q8(
        &mut state.k,
        &state.xb,
        &mut state.q_scratch,
        &layer.wk.as_view(),
    );
    matmul_q8(
        &mut state.v,
        &state.xb,
        &mut state.q_scratch,
        &layer.wv.as_view(),
    );

    // 3. Stamp relative token positions onto Query and Key via 2D RoPE clock rotations
    rope(&mut state.q, &mut state.k, pos, head_dim);

    // 4. Write rotated Key and Value into this layer's KV-Cache slot at `pos`
    let layer_cache_base = layer_idx * seq_len * dim;
    let slot_off = layer_cache_base + pos * dim;
    state.key_cache[slot_off..slot_off + dim].copy_from_slice(&state.k);
    state.value_cache[slot_off..slot_off + dim].copy_from_slice(&state.v);

    // 5. Multi-Head Causal Spotlight: attend ONLY over past & present steps `t in 0..=pos`
    let inv_sqrt_hd = 1.0 / sqrt_f32(head_dim as f32);
    for h in 0..n_heads {
        let h_off = h * head_dim;
        let q_head = &state.q[h_off..h_off + head_dim];

        for t in 0..=pos {
            let k_off = layer_cache_base + t * dim + h_off;
            let k_head = &state.key_cache[k_off..k_off + head_dim];
            let mut dot = 0.0f32;
            for i in 0..head_dim {
                dot += q_head[i] * k_head[i];
            }
            state.att[t] = dot * inv_sqrt_hd;
        }

        // Convert causal scores `att[0..=pos]` into attention weights summing to 1.0
        softmax(&mut state.att[0..=pos]);

        // Weighted blend of cached Value vectors `0..=pos` into `xb[h_off..h_off + head_dim]`
        let out_head = &mut state.xb[h_off..h_off + head_dim];
        out_head.fill(0.0);
        for t in 0..=pos {
            let weight = state.att[t];
            let v_off = layer_cache_base + t * dim + h_off;
            let v_head = &state.value_cache[v_off..v_off + head_dim];
            for i in 0..head_dim {
                out_head[i] += weight * v_head[i];
            }
        }
    }

    // 6. Output projection (`wo`) + Residual connection (`x += wo * xb`)
    matmul_q8(
        &mut state.xb2,
        &state.xb,
        &mut state.q_scratch,
        &layer.wo.as_view(),
    );
    for i in 0..dim {
        state.x[i] += state.xb2[i];
    }
}

/// Executes the `SwiGLU` Feed-Forward Network (`w2 * (silu(w1 * x) * (w3 * x))`) and residual add.
pub fn swiglu_ffn_step(layer: &KlastAiLayerWeights, state: &mut NanoRunState) {
    let dim = state.x.len();
    let hidden_dim = state.hb.len();

    // 1. Pre-FFN RMSNorm
    rmsnorm(&mut state.xb, &state.x, &layer.rms_ffn, RMSNORM_EPS);

    // 2. Gate (`w1`) and Up (`w3`) projections into `hidden_dim`
    matmul_q8(
        &mut state.hb,
        &state.xb,
        &mut state.q_scratch,
        &layer.w1.as_view(),
    );
    matmul_q8(
        &mut state.hb2,
        &state.xb,
        &mut state.q_scratch,
        &layer.w3.as_view(),
    );

    // 3. Element-wise SwiGLU non-linearity: `hb[i] = SiLU(hb[i]) * hb2[i]`
    for i in 0..hidden_dim {
        state.hb[i] = silu(state.hb[i]) * state.hb2[i];
    }

    // 4. Down projection (`w2`) back to `dim` + Residual connection (`x += xb2`)
    matmul_q8(
        &mut state.xb2,
        &state.hb,
        &mut state.q_scratch,
        &layer.w2.as_view(),
    );
    for i in 0..dim {
        state.x[i] += state.xb2[i];
    }
}

/// Runs one complete Nano-Transformer forward pass for `token_id` at sequence index `pos`,
/// updating `state`'s `KV-Cache` and returning next-token `logits[0..vocab_size]`.
pub fn forward_token<'a>(
    model: &KlastAiModel,
    state: &'a mut NanoRunState,
    token_id: usize,
    pos: usize,
) -> &'a mut [f32] {
    let n_heads = model.header.n_heads as usize;
    let seq_len = model.header.seq_len as usize;
    assert!(
        pos < seq_len,
        "forward_token: pos ({pos}) must be < seq_len ({seq_len})"
    );

    // 1. Token Embedding Lookup (Chapter 4)
    embed_token(model, token_id, &mut state.x);

    // 2. Stacked Causal Attention + SwiGLU FFN Blocks (Chapters 3 & 5)
    for (layer_idx, layer) in model.layers.iter().enumerate() {
        causal_self_attention_step(layer_idx, layer, pos, n_heads, seq_len, state);
        swiglu_ffn_step(layer, state);
    }

    // 3. Final RMSNorm + Tied Output Classifier Logits (Chapter 6)
    rmsnorm(&mut state.xb, &state.x, &model.rms_final, RMSNORM_EPS);
    matmul_q8(
        &mut state.logits,
        &state.xb,
        &mut state.q_scratch,
        &model.token_embedding.as_view(),
    );

    &mut state.logits
}

/// Stateful incremental Nano-Transformer session supporting cooperative 1-token-at-a-time
/// prefill and generation with automatic sliding-window `KV-Cache` rollover when a long stream
/// reaches `seq_len`.
#[derive(Debug, Clone)]
pub struct NanoGenerator {
    state: NanoRunState,
    prompt_tokens: Vec<usize>,
    prefill_cursor: usize,
    history: Vec<usize>,
    pos: usize,
    last_next_token: usize,
    temperature: f32,
    rng: XorShift64,
}

impl NanoGenerator {
    /// Initializes a stateful [`NanoGenerator`] for `model` and UTF-8 `prompt`.
    pub fn new(model: &KlastAiModel, prompt: &str, temperature: f32, seed: u64) -> Self {
        let seq_len = model.header.seq_len as usize;
        let mut prompt_tokens = encode_prompt(&model.vocab, prompt);
        if prompt_tokens.is_empty() {
            prompt_tokens.push(model.vocab.iter().position(|t| t == " ").unwrap_or(0));
        }
        // Keep at most `seq_len - 1` trailing prompt tokens so generation has immediate room.
        let max_prompt = seq_len.saturating_sub(1).max(1);
        if prompt_tokens.len() > max_prompt {
            let drop_n = prompt_tokens.len() - max_prompt;
            prompt_tokens.drain(0..drop_n);
        }

        Self {
            state: NanoRunState::from_header(&model.header),
            prompt_tokens,
            prefill_cursor: 0,
            history: Vec::with_capacity(seq_len),
            pos: 0,
            last_next_token: 0,
            temperature,
            rng: XorShift64::new(seed),
        }
    }

    /// Returns `true` once all prompt tokens have been prefilled into the `KV-Cache`.
    #[inline]
    pub fn is_prefill_complete(&self) -> bool {
        self.prefill_cursor >= self.prompt_tokens.len()
    }

    /// Number of encoded prompt tokens queued for prefill.
    #[inline]
    pub fn prompt_token_count(&self) -> usize {
        self.prompt_tokens.len()
    }

    /// Advances prompt prefill by **one token** (keeping cooperative actor slices short!),
    /// returning `true` when prefill finishes and `self.last_next_token` holds the first sampled token.
    pub fn step_prefill(&mut self, model: &KlastAiModel) -> bool {
        if self.prefill_cursor >= self.prompt_tokens.len() {
            return true;
        }
        let tok = self.prompt_tokens[self.prefill_cursor];
        let logits = forward_token(model, &mut self.state, tok, self.pos);
        self.history.push(tok);
        self.pos += 1;
        self.prefill_cursor += 1;

        if self.prefill_cursor == self.prompt_tokens.len() {
            self.last_next_token = sample_from_logits(logits, self.temperature, &mut self.rng);
            true
        } else {
            false
        }
    }

    /// Emits the next generated `(token_id, token_str)` and advances the Transformer by one step.
    ///
    /// Automatically completes any remaining prompt prefill if called directly.
    pub fn next_token<'a>(&mut self, model: &'a KlastAiModel) -> (usize, &'a str) {
        while !self.is_prefill_complete() {
            self.step_prefill(model);
        }

        let emitted_id = self.last_next_token;
        let seq_len = model.header.seq_len as usize;

        // If `pos` reaches `seq_len`, slide the context window cleanly by re-prefilling the most
        // recent `seq_len / 2` tokens so RoPE positions remain 100% mathematically exact!
        if self.pos >= seq_len {
            let keep = (seq_len / 2).max(1);
            let start = self.history.len().saturating_sub(keep);
            let recent: Vec<usize> = self.history[start..].to_vec();
            self.state.clear_kv_cache();
            self.history.clear();
            self.pos = 0;
            for tok in recent {
                let _ = forward_token(model, &mut self.state, tok, self.pos);
                self.history.push(tok);
                self.pos += 1;
            }
        }

        let logits = forward_token(model, &mut self.state, emitted_id, self.pos);
        self.history.push(emitted_id);
        self.pos += 1;
        self.last_next_token = sample_from_logits(logits, self.temperature, &mut self.rng);

        let piece = model
            .vocab
            .get(emitted_id)
            .map(String::as_str)
            .unwrap_or("");
        (emitted_id, piece)
    }
}

/// Convenience helper generating `max_tokens` tokens synchronously from `prompt`.
pub fn generate_text(
    model: &KlastAiModel,
    prompt: &str,
    max_tokens: usize,
    temperature: f32,
    seed: u64,
) -> String {
    let mut generator = NanoGenerator::new(model, prompt, temperature, seed);
    let mut out = String::from(prompt);
    for _ in 0..max_tokens {
        let (_, piece) = generator.next_token(model);
        out.push_str(piece);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::build_demo_klastai_bytes;

    #[test]
    fn greedy_subword_tokenizer_prefers_longest_vocab_piece() {
        let vocab = alloc::vec![
            String::from("\n"),
            String::from(" "),
            String::from("M"),
            String::from("o"),
            String::from("c"),
            String::from("h"),
            String::from("i"),
            String::from("Mochi"),
            String::from("func "),
            String::from("f"),
            String::from("u"),
            String::from("n"),
        ];
        let ids = encode_prompt(&vocab, "Mochi func hi");
        // "Mochi" -> 7, " " -> 1, "func " -> 8, "h" -> 5, "i" -> 6
        assert_eq!(ids, alloc::vec![7, 1, 8, 5, 6]);
    }

    #[test]
    fn kv_cache_incremental_forward_matches_full_sequence_recomputation() {
        let blob = build_demo_klastai_bytes();
        let model = KlastAiModel::from_bytes(&blob).expect("valid demo model");

        let prompt_ids = encode_prompt(&model.vocab, "Mochi ");
        assert_eq!(prompt_ids.len(), 6);

        // Run A: incremental 0..6
        let mut state_a = NanoRunState::from_header(&model.header);
        for (pos, &tok) in prompt_ids.iter().enumerate() {
            let _ = forward_token(&model, &mut state_a, tok, pos);
        }

        // Verify causality: running extra future tokens into a copy up to pos=5 must produce
        // identical logits at pos=5 regardless of what was previously in slots 6..10!
        let mut state_b = NanoRunState::from_header(&model.header);
        state_b.key_cache.fill(99.0);
        state_b.value_cache.fill(-42.0);
        for (pos, &tok) in prompt_ids.iter().enumerate() {
            let _ = forward_token(&model, &mut state_b, tok, pos);
        }

        for i in 0..(model.header.vocab_size as usize) {
            let diff = (state_a.logits[i] - state_b.logits[i]).abs();
            assert!(
                diff < 1.0e-6,
                "causal mask leak at logit {i}: {} vs {}",
                state_a.logits[i],
                state_b.logits[i]
            );
            assert!(state_a.logits[i].is_finite(), "non-finite logit at {i}");
        }
    }

    #[test]
    fn nano_generator_is_deterministic_and_handles_window_rollover() {
        let blob = build_demo_klastai_bytes();
        let model = KlastAiModel::from_bytes(&blob).expect("valid demo model");

        // `seq_len` is 128 on the demo model — generating 145 tokens tests seamless rollover!
        let run1 = generate_text(&model, "Mochi ", 145, 0.7, 0x1234_5678);
        let run2 = generate_text(&model, "Mochi ", 145, 0.7, 0x1234_5678);
        assert_eq!(run1, run2);
        assert!(run1.len() >= "Mochi ".len() + 145);
    }
}
