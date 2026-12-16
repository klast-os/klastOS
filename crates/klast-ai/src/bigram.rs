// SPDX-License-Identifier: GPL-3.0-only
//! **Cycle 1 — Character-Level Bigram (Markov) Language Model.**
//!
//! Before introducing embeddings or self-attention, a Bigram predictor demonstrates the skeleton
//! of every autoregressive language model in ~100 lines of pure Rust:
//! 1. **Count transitions (`counts[prev][next]`):** scan a training text once and tally how often
//!    character `next` immediately follows character `prev`.
//! 2. **Convert counts to log-probabilities (`ln(count)`):** build a row of 96 next-character
//!    scores from the single most recent character (`context_len = 1`).
//! 3. **Sample with temperature:** divide scores by `temperature`, apply [`crate::ops::softmax`],
//!    roll a random coin via [`crate::ops::XorShift64`], append the chosen character, and repeat.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;

use crate::ops::{XorShift64, ln_f32, sample_from_logits};

/// Size of the printable ASCII character vocabulary (`'\n'` at `0`, `' '..='~'` at `1..=95`).
pub const BIGRAM_VOCAB_SIZE: usize = 96;

/// Embedded bare-metal sample corpus used by `ai bigram <prompt>` on `klastOS`.
pub const DEFAULT_CORPUS: &str = "\
Mochi boots klastOS on bare metal in pure no_std Rust.
Mochi blinks the green LED on GPIO 17 and reads the button on GPIO 27.
Mochi sends typed messages between isolated actors without shared mutable state.
klastOS renders crisp windows in KlastWM at forty frames per second.
klastOS loads quantized INT8 tensors from the FAT32 SD card via StorageActor.
AiActor streams tokens cooperatively one slice at a time while KlastWM stays smooth.
A bigram model counts character pairs and rolls weighted dice with memory of one step.
A Nano-Transformer uses self-attention to connect distant words across the whole prompt.
Orange Pi RV2 accelerates thirty-two INT8 multiplications in parallel with RISC-V vectors.
Mochi purrs happily when every unit test passes and zero bytes leak on the kernel heap.
";

/// Maps a Unicode `char` onto our compact 96-slot printable ASCII alphabet (`0..96`).
#[inline]
pub const fn encode_ascii(ch: char) -> usize {
    match ch {
        '\n' => 0,
        ' '..='~' => (ch as usize) - (' ' as usize) + 1,
        _ => 1, // Map tabs or non-ASCII characters to space (`' '`).
    }
}

/// Maps a compact alphabet index (`0..96`) back to its printable ASCII `char`.
#[inline]
pub const fn decode_ascii(idx: usize) -> char {
    if idx == 0 {
        '\n'
    } else if idx < BIGRAM_VOCAB_SIZE {
        ((idx - 1) as u8 + b' ') as char
    } else {
        ' '
    }
}

/// First-order Markov (`96 x 96`) character transition counter and sampler.
#[derive(Debug, Clone)]
pub struct BigramModel {
    /// Heap-allocated `96 x 96` (`18 KiB`) frequency matrix `counts[prev_idx][next_idx]`,
    /// kept off the bare-metal call stack so actor turns remain lightweight.
    counts: Box<[[u16; BIGRAM_VOCAB_SIZE]; BIGRAM_VOCAB_SIZE]>,
    /// Total adjacent `(prev, next)` character transitions tallied during training.
    total_pairs: u32,
}

impl BigramModel {
    /// Trains a [`BigramModel`] in a single `O(N)` pass over `corpus`.
    pub fn train(corpus: &str) -> Self {
        let mut boxed_grid: Box<[[u16; BIGRAM_VOCAB_SIZE]; BIGRAM_VOCAB_SIZE]> =
            vec![[0u16; BIGRAM_VOCAB_SIZE]; BIGRAM_VOCAB_SIZE]
                .into_boxed_slice()
                .try_into()
                .expect("96x96 bigram table exact size");

        let mut total_pairs = 0u32;
        let mut iter = corpus.chars();
        if let Some(first) = iter.next() {
            let mut prev = encode_ascii(first);
            for ch in iter {
                let next = encode_ascii(ch);
                boxed_grid[prev][next] = boxed_grid[prev][next].saturating_add(1);
                total_pairs = total_pairs.saturating_add(1);
                prev = next;
            }
        }

        Self {
            counts: boxed_grid,
            total_pairs,
        }
    }

    /// Builds a [`BigramModel`] trained on [`DEFAULT_CORPUS`].
    pub fn from_default_corpus() -> Self {
        Self::train(DEFAULT_CORPUS)
    }

    /// Total adjacent character transitions recorded during training.
    #[inline]
    pub const fn total_pairs(&self) -> u32 {
        self.total_pairs
    }

    /// Number of non-zero `(prev -> next)` cells out of `96 * 96 = 9,216` possible pairs.
    pub fn active_transitions(&self) -> usize {
        let mut non_zero = 0usize;
        for row in self.counts.iter() {
            for &c in row.iter() {
                if c > 0 {
                    non_zero += 1;
                }
            }
        }
        non_zero
    }

    /// Raw count of how many times `next` immediately followed `prev` in the training corpus.
    #[inline]
    pub fn transition_count(&self, prev: char, next: char) -> u16 {
        self.counts[encode_ascii(prev)][encode_ascii(next)]
    }

    /// Normalized row probability distribution `P(next | prev)` with optional Laplace `smoothing`.
    pub fn row_probabilities(&self, prev: char, smoothing: f32) -> [f32; BIGRAM_VOCAB_SIZE] {
        let row = &self.counts[encode_ascii(prev)];
        let mut probs = [0.0f32; BIGRAM_VOCAB_SIZE];
        let mut sum = 0.0f32;
        for (dst, &cnt) in probs.iter_mut().zip(row.iter()) {
            let v = (cnt as f32) + smoothing;
            *dst = v;
            sum += v;
        }
        if sum > 0.0 {
            let inv = 1.0 / sum;
            for p in probs.iter_mut() {
                *p *= inv;
            }
        } else {
            probs[encode_ascii(' ')] = 1.0;
        }
        probs
    }

    /// Samples one next character given `prev` using `temperature` (`0.0` = greedy most-frequent).
    ///
    /// Unseen transitions (`count == 0`) are masked to `-1e9` whenever `prev` was observed in the
    /// corpus, keeping generated text grounded in real character transitions rather than random ASCII noise.
    pub fn sample_next(&self, prev: char, temperature: f32, rng: &mut XorShift64) -> char {
        let mut row_idx = encode_ascii(prev);
        let row_sum: u32 = self.counts[row_idx].iter().map(|&c| c as u32).sum();
        if row_sum == 0 {
            // Unseen trailing prompt character: fall back cleanly to space (`' '`) or `'M'`.
            row_idx = encode_ascii(' ');
            let space_sum: u32 = self.counts[row_idx].iter().map(|&c| c as u32).sum();
            if space_sum == 0 {
                return ' ';
            }
        }

        let mut logits = [-1.0e9f32; BIGRAM_VOCAB_SIZE];
        for (idx, &cnt) in self.counts[row_idx].iter().enumerate() {
            if cnt > 0 {
                logits[idx] = ln_f32(cnt as f32);
            }
        }

        let next_idx = sample_from_logits(&mut logits, temperature, rng);
        decode_ascii(next_idx)
    }

    /// Generates `max_chars` characters continuing from `prompt`.
    pub fn generate(&self, prompt: &str, max_chars: usize, temperature: f32, seed: u64) -> String {
        let mut rng = XorShift64::new(seed);
        let mut out = String::with_capacity(prompt.len() + max_chars);
        out.push_str(prompt);
        let mut prev = prompt.chars().last().unwrap_or('M');
        for _ in 0..max_chars {
            let next = self.sample_next(prev, temperature, &mut rng);
            out.push(next);
            prev = next;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_codec_roundtrips_all_96_symbols() {
        for idx in 0..BIGRAM_VOCAB_SIZE {
            let ch = decode_ascii(idx);
            assert_eq!(encode_ascii(ch), idx, "mismatch at symbol index {idx}");
        }
        assert_eq!(decode_ascii(0), '\n');
        assert_eq!(decode_ascii(1), ' ');
        assert_eq!(decode_ascii(95), '~');
    }

    #[test]
    fn bigram_counts_and_probabilities_are_exact() {
        let model = BigramModel::train("ababa");
        assert_eq!(model.total_pairs(), 4);
        assert_eq!(model.transition_count('a', 'b'), 2);
        assert_eq!(model.transition_count('b', 'a'), 2);
        assert_eq!(model.transition_count('a', 'a'), 0);

        let probs_a = model.row_probabilities('a', 0.0);
        assert!((probs_a[encode_ascii('b')] - 1.0).abs() < 1.0e-6);

        let smoothed = model.row_probabilities('a', 1.0);
        let sum: f32 = smoothed.iter().sum();
        assert!((sum - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn default_corpus_greedy_and_seeded_generation_work() {
        let model = BigramModel::from_default_corpus();
        assert!(model.total_pairs() > 600);
        assert!(model.active_transitions() > 150);
        // "Mochi" appears multiple times, so 'M' -> 'o' must be strongly observed!
        assert!(model.transition_count('M', 'o') >= 4);

        let mut rng = XorShift64::new(42);
        assert_eq!(model.sample_next('M', 0.0, &mut rng), 'o');

        let text_a = model.generate("Mochi ", 48, 0.75, 0xCAFE_BABE);
        let text_b = model.generate("Mochi ", 48, 0.75, 0xCAFE_BABE);
        assert_eq!(text_a, text_b, "same seed must yield deterministic output");
        assert_eq!(text_a.chars().count(), "Mochi ".chars().count() + 48);
    }
}
