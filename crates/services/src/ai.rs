// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Cooperative language-modeling service actor (`AiActor`, registered as `"ai"`).
//!
//! `AiActor` runs both Cycle-1 Bigram chains and Cycle-3 quantized `INT8` Nano-Transformers
//! (`KlastAiModel` + `NanoGenerator`) in bounded cooperative slices (`Message::AiStep`) so
//! `CompositorActor` (`KlastWM` @ 40 FPS), keyboard input (`Ctrl+C` cancellation, `Ctrl+T` layout
//! toggle, `KlastEdit` `Ctrl+Space` inline completion), and `StorageActor` never stall.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use klast_ai::{
    BigramModel, DotBackend, KlastAiHeader, KlastAiModel, NanoGenerator, NanoRunState, XorShift64,
    active_dot_backend, argmax, encode_prompt, forward_token, has_rvv10_compiled, set_dot_backend,
};
use klastos_kernel::{
    Actor, ActorId, AiCmd, AiEvent, Context, Message, StorageCmd, StorageEvent, SystemCmd,
};

use crate::storage::STORAGE_ACTOR_NAME;

/// Symbolic directory name registered by [`AiActor`].
pub const AI_ACTOR_NAME: &str = "ai";

/// Default pre-staged Cycle-2 architecture demo `.klastai` model path on FAT32.
pub const DEFAULT_MODEL_PATH: &str = "/models/nano_mochi.klastai";

/// Pre-trained Cycle-3 **Mochi Storyteller** Nano-Transformer (`dim=128, n_layers=4, n_heads=4`).
pub const STORY_MODEL_PATH: &str = "/models/mochi_stories.klastai";

/// Pre-trained Cycle-3 **KlastScript Helper** Nano-Transformer (`dim=128, n_layers=4, n_heads=4`).
pub const CODE_MODEL_PATH: &str = "/models/klastscript_helper.klastai";

/// Number of Bigram characters sampled per cooperative scheduler turn before yielding.
pub const BIGRAM_CHARS_PER_SLICE: u16 = 4;

/// Maximum prompt tokens prefilled into the Nano-Transformer `KV-Cache` per cooperative turn.
pub const TRANSFORMER_PREFILL_PER_SLICE: usize = 2;

/// Default number of full Nano-Transformer forward passes timed per backend in `ai bench`.
pub const DEFAULT_BENCH_STEPS: u16 = 16;

/// Hardware vector-ISA and cycle-counter hooks injected by a Board Support Package (e.g.
/// `bsp-orangepi-rv2`) so [`AiActor`] remains 100% unsafe-free and architecture-agnostic while
/// reporting real CPU cycle counts and `Scalar Rust` vs. `RISC-V RVV 1.0` speedups.
#[derive(Clone, Copy)]
pub struct AiHardwareCaps {
    /// Human-readable CPU / vector-unit label displayed in `ai bench`.
    pub cpu_label: &'static str,
    /// Probed RISC-V Vector 1.0 hardware register width (`VLEN`) in bits (`256` on Orange Pi RV2, `0` on ARM).
    pub rvv_vlen_bits: u32,
    /// Optional direct hardware wall-clock tick reader (`rdtime` on RISC-V, matching `Context::clock_hz`).
    pub read_ticks: Option<fn() -> u64>,
    /// Optional direct hardware CPU cycle counter reader (`rdcycle` on RISC-V).
    pub read_cycles: Option<fn() -> u64>,
}

impl AiHardwareCaps {
    /// Default portable scalar-only hardware descriptor used when no vector BSP hooks are supplied.
    pub const PORTABLE_DEFAULT: Self = Self {
        cpu_label: "Portable Scalar CPU (no RVV 1.0 vector unit detected)",
        rvv_vlen_bits: 0,
        read_ticks: None,
        read_cycles: None,
    };
}

impl Default for AiHardwareCaps {
    fn default() -> Self {
        Self::PORTABLE_DEFAULT
    }
}

struct ActiveBigramJob {
    reply_to: ActorId,
    prev_char: char,
    remaining: u16,
    generated: u16,
    slices: u32,
    temperature: f32,
    rng: XorShift64,
    start_ticks: u64,
}

struct ActiveTransformerJob {
    reply_to: ActorId,
    generator: NanoGenerator,
    remaining: u16,
    generated: u16,
    slices: u32,
    echo_prompt: bool,
    stop_at_block_end: bool,
    tail_buf: String,
    start_ticks: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BenchPhase {
    Scalar,
    Rvv10,
}

struct ActiveBenchJob {
    reply_to: ActorId,
    model_path: String,
    steps: u16,
    pos: usize,
    current_tok: usize,
    prompt_tokens: Vec<usize>,
    state: NanoRunState,
    phase: BenchPhase,
    run_rvv_phase: bool,
    saved_backend: DotBackend,
    phase_wall_start_ticks: u64,
    scalar_hw_ticks: u64,
    scalar_wall_ticks: u64,
    scalar_cycles: u64,
    scalar_trace: Vec<u16>,
    rvv_hw_ticks: u64,
    rvv_wall_ticks: u64,
    rvv_cycles: u64,
    rvv_trace: Vec<u16>,
}

enum ActiveJob {
    Bigram(ActiveBigramJob),
    Transformer(ActiveTransformerJob),
    Benchmark(ActiveBenchJob),
}

enum PendingStorageLoad {
    Inspect {
        reply_to: ActorId,
        path: String,
    },
    Generate {
        reply_to: ActorId,
        model_path: String,
        prompt: String,
        max_tokens: u16,
        temp_centi: u16,
        seed: Option<u64>,
        echo_prompt: bool,
        stop_at_block_end: bool,
    },
    Benchmark {
        reply_to: ActorId,
        model_path: String,
        steps: u16,
    },
}

/// Cooperative bare-metal AI inference and `.klastai` model-inspection service actor.
pub struct AiActor {
    bigram: Option<BigramModel>,
    cached_model: Option<(String, KlastAiModel)>,
    active_job: Option<ActiveJob>,
    stalled_on_inbox: bool,
    pending_load: Option<PendingStorageLoad>,
    run_seq: u64,
    hw_caps: AiHardwareCaps,
}

impl Default for AiActor {
    fn default() -> Self {
        Self::new()
    }
}

impl AiActor {
    /// Creates an idle [`AiActor`] with default portable scalar capability metadata.
    pub const fn new() -> Self {
        Self::with_hw_caps(AiHardwareCaps::PORTABLE_DEFAULT)
    }

    /// Creates an idle [`AiActor`] configured with board-specific vector/cycle-counter hooks.
    pub const fn with_hw_caps(hw_caps: AiHardwareCaps) -> Self {
        Self {
            bigram: None,
            cached_model: None,
            active_job: None,
            stalled_on_inbox: false,
            pending_load: None,
            run_seq: 0,
            hw_caps,
        }
    }

    fn ensure_bigram(&mut self) -> &BigramModel {
        if self.bigram.is_none() {
            self.bigram = Some(BigramModel::from_default_corpus());
        }
        self.bigram.as_ref().expect("bigram initialized")
    }

    fn next_seed(&mut self, explicit: Option<u64>, ctx: &Context<'_>) -> u64 {
        self.run_seq = self.run_seq.wrapping_add(1);
        explicit.unwrap_or_else(|| {
            ctx.now_ticks()
                ^ self.run_seq.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ 0x4B41_4931_2026_0003
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn launch_transformer_job(
        &mut self,
        reply_to: ActorId,
        model_path: &str,
        prompt: String,
        max_tokens: u16,
        temp_centi: u16,
        seed: Option<u64>,
        echo_prompt: bool,
        stop_at_block_end: bool,
        ctx: &mut Context<'_>,
    ) {
        let actual_seed = self.next_seed(seed, ctx);
        let Some((_, model)) = self.cached_model.as_ref() else {
            return;
        };

        let clamped_tokens = max_tokens.clamp(1, 512);
        let temperature = (temp_centi as f32) / 100.0;
        let generator = NanoGenerator::new(model, &prompt, temperature, actual_seed);

        if echo_prompt {
            let hdr = &model.header;
            let banner = format!(
                "[AiActor Nano-Transformer | {} | L={} H={} D={} V={} | prompt={} toks | temp={}.{:02}]\n{prompt}",
                model_path,
                hdr.n_layers,
                hdr.n_heads,
                hdr.dim,
                hdr.vocab_size,
                generator.prompt_token_count(),
                temp_centi / 100,
                temp_centi % 100
            );
            let _ = ctx.send(
                reply_to,
                Message::AiResponse(AiEvent::StreamChunk { text: banner }),
            );
        }

        let mut tail_buf = String::with_capacity(16);
        for ch in prompt
            .chars()
            .rev()
            .take(8)
            .collect::<alloc::vec::Vec<_>>()
            .into_iter()
            .rev()
        {
            tail_buf.push(ch);
        }

        self.active_job = Some(ActiveJob::Transformer(ActiveTransformerJob {
            reply_to,
            generator,
            remaining: clamped_tokens,
            generated: 0,
            slices: 0,
            echo_prompt,
            stop_at_block_end,
            tail_buf,
            start_ticks: ctx.now_ticks(),
        }));
        self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
    }

    fn launch_benchmark_job(
        &mut self,
        reply_to: ActorId,
        model_path: String,
        steps: u16,
        ctx: &mut Context<'_>,
    ) {
        let Some((_, model)) = self.cached_model.as_ref() else {
            return;
        };

        let max_ctx = (model.header.seq_len as u16).max(1);
        let clamped_steps = steps.clamp(1, 64).min(max_ctx);
        let mut prompt_tokens = encode_prompt(&model.vocab, "Mochi found a glowing");
        if prompt_tokens.is_empty() {
            prompt_tokens.push(0);
        }
        let first_tok = prompt_tokens[0];
        let state = NanoRunState::from_header(&model.header);
        let run_rvv_phase = has_rvv10_compiled() && self.hw_caps.rvv_vlen_bits >= 128;

        self.active_job = Some(ActiveJob::Benchmark(ActiveBenchJob {
            reply_to,
            model_path,
            steps: clamped_steps,
            pos: 0,
            current_tok: first_tok,
            prompt_tokens,
            state,
            phase: BenchPhase::Scalar,
            run_rvv_phase,
            saved_backend: active_dot_backend(),
            phase_wall_start_ticks: ctx.now_ticks(),
            scalar_hw_ticks: 0,
            scalar_wall_ticks: 0,
            scalar_cycles: 0,
            scalar_trace: Vec::with_capacity(clamped_steps as usize),
            rvv_hw_ticks: 0,
            rvv_wall_ticks: 0,
            rvv_cycles: 0,
            rvv_trace: Vec::with_capacity(clamped_steps as usize),
        }));
        self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
    }

    fn format_benchmark_report(&self, model: &KlastAiModel, bjob: &ActiveBenchJob, ctx: &Context<'_>) -> String {
        let hdr = &model.header;
        let steps_u64 = (bjob.steps as u64).max(1);
        // Because `.klastai` ties `token_embedding [V, D]` to the final output classifier `matmul_q8`,
        // every `forward_token` executes `matmul_q8` across all `quantized_params()` INT8 weights!
        let macs_per_token = hdr.quantized_params() as u64;

        let scalar_ticks = if self.hw_caps.read_ticks.is_some() && bjob.scalar_hw_ticks > 0 {
            bjob.scalar_hw_ticks
        } else {
            bjob.scalar_wall_ticks
        };
        let scalar_us = ctx.ticks_to_micros(scalar_ticks).max(1);
        let scalar_us_per_tok = scalar_us / steps_u64;
        let scalar_tok_s_x10 = (steps_u64 * 10_000_000) / scalar_us;
        let scalar_cyc_per_tok = bjob.scalar_cycles / steps_u64;

        let mut out = String::with_capacity(1100);
        let _ = writeln!(
            out,
            "KlastAI Bare-Metal Nano-Transformer Benchmark (ai bench):"
        );
        let _ = writeln!(
            out,
            "  Model            : {} (L={} H={} D={} FFN={} V={})",
            bjob.model_path, hdr.n_layers, hdr.n_heads, hdr.dim, hdr.hidden_dim, hdr.vocab_size
        );
        let _ = writeln!(
            out,
            "  Workload         : {} forward passes x {} INT8 MACs/tok ({} total MACs)",
            bjob.steps,
            macs_per_token,
            macs_per_token * steps_u64
        );
        let _ = writeln!(out, "  Hardware Target  : {}", self.hw_caps.cpu_label);
        if bjob.run_rvv_phase {
            let lanes = self.hw_caps.rvv_vlen_bits / 8;
            let _ = writeln!(
                out,
                "  Vector Unit      : RISC-V RVV 1.0 active (VLEN={}-bit, {}x INT8 lanes/instruction)",
                self.hw_caps.rvv_vlen_bits, lanes
            );
        } else {
            let _ = writeln!(
                out,
                "  Vector Unit      : Scalar baseline (RVV 1.0 activates on riscv64gcv / Orange Pi RV2)"
            );
        }
        let _ = writeln!(
            out,
            "  BACKEND                        CYCLES/TOK     MS/TOKEN    TOKENS/SEC   SPEEDUP"
        );
        let _ = writeln!(
            out,
            "  ------------------------------------------------------------------------------"
        );

        let scalar_cyc_str = if scalar_cyc_per_tok > 0 {
            format!("{scalar_cyc_per_tok}")
        } else {
            String::from("n/a")
        };
        let _ = writeln!(
            out,
            "  {:<29} {:>11}  {:>7}.{:03}  {:>9}.{}     1.00x",
            "Scalar Rust (i8->i32 loop)",
            scalar_cyc_str,
            scalar_us_per_tok / 1000,
            scalar_us_per_tok % 1000,
            scalar_tok_s_x10 / 10,
            scalar_tok_s_x10 % 10,
        );

        if bjob.run_rvv_phase {
            let rvv_ticks = if self.hw_caps.read_ticks.is_some() && bjob.rvv_hw_ticks > 0 {
                bjob.rvv_hw_ticks
            } else {
                bjob.rvv_wall_ticks
            };
            let rvv_us = ctx.ticks_to_micros(rvv_ticks).max(1);
            let rvv_us_per_tok = rvv_us / steps_u64;
            let rvv_tok_s_x10 = (steps_u64 * 10_000_000) / rvv_us;
            let rvv_cyc_per_tok = bjob.rvv_cycles / steps_u64;
            let speedup_x100 = if bjob.scalar_cycles > 0 && bjob.rvv_cycles > 0 {
                (bjob.scalar_cycles * 100) / bjob.rvv_cycles.max(1)
            } else {
                (scalar_us * 100) / rvv_us.max(1)
            };
            let rvv_cyc_str = if rvv_cyc_per_tok > 0 {
                format!("{rvv_cyc_per_tok}")
            } else {
                String::from("n/a")
            };
            let rvv_label = format!("RISC-V RVV 1.0 ({}-bit SIMD)", self.hw_caps.rvv_vlen_bits);
            let _ = writeln!(
                out,
                "  {:<29} {:>11}  {:>7}.{:03}  {:>9}.{}  {:>4}.{:02}x",
                rvv_label,
                rvv_cyc_str,
                rvv_us_per_tok / 1000,
                rvv_us_per_tok % 1000,
                rvv_tok_s_x10 / 10,
                rvv_tok_s_x10 % 10,
                speedup_x100 / 100,
                speedup_x100 % 100,
            );
            let parity_ok = bjob.scalar_trace == bjob.rvv_trace;
            let _ = writeln!(
                out,
                "  ------------------------------------------------------------------------------"
            );
            let _ = writeln!(
                out,
                "  Numerical Parity : {} (Scalar & RVV 1.0 produced identical token IDs across {} steps)",
                if parity_ok { "PASS" } else { "MISMATCH" },
                bjob.steps
            );
        } else {
            let _ = writeln!(
                out,
                "  ------------------------------------------------------------------------------"
            );
        }
        out
    }

    fn step_active_job(&mut self, ctx: &mut Context<'_>) {
        let Some(job) = self.active_job.take() else {
            self.stalled_on_inbox = false;
            return;
        };

        let reply_to = match &job {
            ActiveJob::Bigram(b) => b.reply_to,
            ActiveJob::Transformer(t) => t.reply_to,
            ActiveJob::Benchmark(m) => m.reply_to,
        };

        // Backpressure check: leave headroom in recipient's inbox so console & GUI events fit.
        if ctx.available_inbox_slots(reply_to) < 3 {
            self.stalled_on_inbox = true;
            self.active_job = Some(job);
            return;
        }
        self.stalled_on_inbox = false;

        match job {
            ActiveJob::Bigram(mut bjob) => {
                let count = bjob.remaining.min(BIGRAM_CHARS_PER_SLICE).max(1);
                let model = self.ensure_bigram();

                let mut chunk = String::with_capacity(count as usize + 4);
                let mut prev = bjob.prev_char;
                for _ in 0..count {
                    let next = model.sample_next(prev, bjob.temperature, &mut bjob.rng);
                    chunk.push(next);
                    prev = next;
                }

                bjob.prev_char = prev;
                bjob.remaining = bjob.remaining.saturating_sub(count);
                bjob.generated = bjob.generated.saturating_add(count);
                bjob.slices = bjob.slices.saturating_add(1);

                let _ = ctx.send(
                    bjob.reply_to,
                    Message::AiResponse(AiEvent::StreamChunk { text: chunk }),
                );

                if bjob.remaining == 0 {
                    let elapsed_us =
                        ctx.ticks_to_micros(ctx.now_ticks().wrapping_sub(bjob.start_ticks));
                    let summary = format!(
                        "\n[AiActor: {} chars streamed across {} cooperative slices in {}.{:03} ms]\n",
                        bjob.generated,
                        bjob.slices,
                        elapsed_us / 1000,
                        elapsed_us % 1000
                    );
                    let _ = ctx.send(
                        bjob.reply_to,
                        Message::AiResponse(AiEvent::StreamFinished { summary }),
                    );
                } else {
                    self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
                    self.active_job = Some(ActiveJob::Bigram(bjob));
                }
            }

            ActiveJob::Transformer(mut tjob) => {
                let Some((_, model)) = self.cached_model.as_ref() else {
                    let _ = ctx.send(
                        tjob.reply_to,
                        Message::AiResponse(AiEvent::Error {
                            message: String::from("cached .klastai model unexpectedly evicted"),
                        }),
                    );
                    return;
                };

                tjob.slices = tjob.slices.saturating_add(1);

                // Phase 1: Cooperative KV-Cache prompt prefill (up to 2 tokens per turn).
                if !tjob.generator.is_prefill_complete() {
                    for _ in 0..TRANSFORMER_PREFILL_PER_SLICE {
                        if tjob.generator.step_prefill(model) {
                            break;
                        }
                    }
                    self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
                    self.active_job = Some(ActiveJob::Transformer(tjob));
                    return;
                }

                // Phase 2: Generate 1 subword/character token per cooperative turn.
                let (_, piece_str) = tjob.generator.next_token(model);
                let mut piece = String::from(piece_str);
                tjob.remaining = tjob.remaining.saturating_sub(1);
                tjob.generated = tjob.generated.saturating_add(1);

                let mut hit_block_stop = false;
                if tjob.stop_at_block_end {
                    tjob.tail_buf.push_str(&piece);
                    if tjob.tail_buf.len() > 24 {
                        let keep_from = tjob.tail_buf.len() - 16;
                        let safe_idx = tjob
                            .tail_buf
                            .char_indices()
                            .map(|(i, _)| i)
                            .find(|&i| i >= keep_from)
                            .unwrap_or(0);
                        tjob.tail_buf.drain(0..safe_idx);
                    }
                    if tjob.generated >= 2 && tjob.tail_buf.contains("\n\n") {
                        hit_block_stop = true;
                        // Trim trailing extra blank newline on inline completions so editor stays tidy.
                        while piece.ends_with('\n') && tjob.tail_buf.ends_with("\n\n") {
                            piece.pop();
                            tjob.tail_buf.pop();
                        }
                    }
                }

                if !piece.is_empty() {
                    let _ = ctx.send(
                        tjob.reply_to,
                        Message::AiResponse(AiEvent::StreamChunk { text: piece }),
                    );
                }

                if tjob.remaining == 0 || hit_block_stop {
                    let elapsed_us =
                        ctx.ticks_to_micros(ctx.now_ticks().wrapping_sub(tjob.start_ticks));
                    let summary = if tjob.echo_prompt {
                        format!(
                            "\n[AiActor: {} tokens generated across {} cooperative slices in {}.{:03} ms]\n",
                            tjob.generated,
                            tjob.slices,
                            elapsed_us / 1000,
                            elapsed_us % 1000
                        )
                    } else {
                        format!(
                            "[AiActor: {} tokens in {}.{:03} ms]",
                            tjob.generated,
                            elapsed_us / 1000,
                            elapsed_us % 1000
                        )
                    };
                    let _ = ctx.send(
                        tjob.reply_to,
                        Message::AiResponse(AiEvent::StreamFinished { summary }),
                    );
                } else {
                    self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
                    self.active_job = Some(ActiveJob::Transformer(tjob));
                }
            }

            ActiveJob::Benchmark(mut mjob) => {
                let Some((_, model)) = self.cached_model.as_ref() else {
                    set_dot_backend(mjob.saved_backend);
                    let _ = ctx.send(
                        mjob.reply_to,
                        Message::AiResponse(AiEvent::Error {
                            message: String::from("cached .klastai model unexpectedly evicted"),
                        }),
                    );
                    return;
                };

                let target_backend = match mjob.phase {
                    BenchPhase::Scalar => DotBackend::Scalar,
                    BenchPhase::Rvv10 => DotBackend::Rvv10,
                };

                set_dot_backend(target_backend);
                let t0 = self.hw_caps.read_ticks.map(|f| f()).unwrap_or(0);
                let c0 = self.hw_caps.read_cycles.map(|f| f()).unwrap_or(0);

                forward_token(model, &mut mjob.state, mjob.current_tok, mjob.pos);

                let c1 = self.hw_caps.read_cycles.map(|f| f()).unwrap_or(0);
                let t1 = self.hw_caps.read_ticks.map(|f| f()).unwrap_or(0);
                set_dot_backend(mjob.saved_backend);

                let greedy_next = argmax(&mjob.state.logits);
                let dt_hw = t1.wrapping_sub(t0);
                let dc_hw = c1.wrapping_sub(c0);

                match mjob.phase {
                    BenchPhase::Scalar => {
                        mjob.scalar_hw_ticks = mjob.scalar_hw_ticks.saturating_add(dt_hw);
                        mjob.scalar_cycles = mjob.scalar_cycles.saturating_add(dc_hw);
                        mjob.scalar_trace.push(greedy_next as u16);
                    }
                    BenchPhase::Rvv10 => {
                        mjob.rvv_hw_ticks = mjob.rvv_hw_ticks.saturating_add(dt_hw);
                        mjob.rvv_cycles = mjob.rvv_cycles.saturating_add(dc_hw);
                        mjob.rvv_trace.push(greedy_next as u16);
                    }
                }

                mjob.pos += 1;
                if mjob.pos < mjob.prompt_tokens.len() {
                    mjob.current_tok = mjob.prompt_tokens[mjob.pos];
                } else {
                    mjob.current_tok = greedy_next;
                }

                if mjob.pos < (mjob.steps as usize) {
                    self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
                    self.active_job = Some(ActiveJob::Benchmark(mjob));
                    return;
                }

                // Completed all steps for the current phase!
                match mjob.phase {
                    BenchPhase::Scalar => {
                        mjob.scalar_wall_ticks =
                            ctx.now_ticks().wrapping_sub(mjob.phase_wall_start_ticks);
                        if mjob.run_rvv_phase {
                            mjob.phase = BenchPhase::Rvv10;
                            mjob.pos = 0;
                            mjob.current_tok = mjob.prompt_tokens[0];
                            mjob.state.clear_kv_cache();
                            mjob.phase_wall_start_ticks = ctx.now_ticks();
                            self.stalled_on_inbox =
                                ctx.send(ctx.self_id(), Message::AiStep).is_err();
                            self.active_job = Some(ActiveJob::Benchmark(mjob));
                            return;
                        }
                    }
                    BenchPhase::Rvv10 => {
                        mjob.rvv_wall_ticks =
                            ctx.now_ticks().wrapping_sub(mjob.phase_wall_start_ticks);
                    }
                }

                set_dot_backend(mjob.saved_backend);
                let report = self.format_benchmark_report(model, &mjob, ctx);
                let _ = ctx.send(
                    mjob.reply_to,
                    Message::AiResponse(AiEvent::ModelInfo { report }),
                );
            }
        }
    }
}

/// Validates `data` as a `.klastai` (`KAI1`) binary model and formats a human-readable
/// architecture, parameter-count, quantization-savings, and byte-offset inspection report.
pub fn format_klastai_info_report(path: &str, data: &[u8]) -> Result<String, String> {
    let header = KlastAiHeader::from_bytes(data).map_err(|e| format!("{e}"))?;
    let model = KlastAiModel::from_bytes(data).map_err(|e| format!("{e}"))?;

    let descriptors = header.tensor_descriptors();
    let total_params = header.total_params();
    let q8_params = header.quantized_params();
    let rms_params = header.rmsnorm_params();
    let scale_floats = header.total_scale_floats();
    let fp32_bytes = header.fp32_equivalent_bytes();
    let file_bytes = data.len();
    let ratio_x100 = if file_bytes > 0 {
        ((fp32_bytes as u64) * 100) / (file_bytes as u64)
    } else {
        100
    };

    let mut out = String::with_capacity(1400);
    let _ = writeln!(
        out,
        "KlastAI Binary Model Inspector (.klastai / magic: b\"KAI1\" v{}):",
        header.version
    );
    let _ = writeln!(out, "  File Path        : {path}");
    let _ = writeln!(
        out,
        "  File Size        : {} B ({}.{} KiB)  vs  {} B FP32 ({}.{:02}x smaller)",
        file_bytes,
        file_bytes / 1024,
        ((file_bytes % 1024) * 10) / 1024,
        fp32_bytes,
        ratio_x100 / 100,
        ratio_x100 % 100
    );
    let _ = writeln!(
        out,
        "  Architecture     : Nano-Transformer (RMSNorm + RoPE + MHA + SwiGLU)"
    );
    let _ = writeln!(
        out,
        "  Dimensions       : vocab_size={} | dim={} | hidden_dim={}",
        header.vocab_size, header.dim, header.hidden_dim
    );
    let _ = writeln!(
        out,
        "  Attention & Ctx  : n_layers={} | n_heads={} (head_dim={}) | seq_len={}",
        header.n_layers,
        header.n_heads,
        header.head_dim(),
        header.seq_len
    );
    let _ = writeln!(
        out,
        "  Parameters       : {} total ({} INT8 weights + {} FP32 RMSNorm)",
        total_params, q8_params, rms_params
    );
    let _ = writeln!(
        out,
        "  Quantization     : Symmetric INT8 + {} per-row FP32 scales ({} B)",
        scale_floats,
        scale_floats * 4
    );
    let _ = writeln!(
        out,
        "  Vocabulary       : {} decoded UTF-8 tokens",
        model.vocab.len()
    );
    let _ = writeln!(
        out,
        "  OFFSET      TENSOR               SHAPE        SCALES(FP32)  WEIGHTS(INT8)"
    );
    let _ = writeln!(
        out,
        "  -------------------------------------------------------------------------"
    );
    let _ = writeln!(
        out,
        "  0x00000000  <KAI1 header>        [32 B]                0 B            0 B"
    );

    let preview_count = descriptors.len().min(13);
    for desc in &descriptors[..preview_count] {
        let shape = if desc.int8_bytes == 0 {
            format!("[{}]", desc.cols)
        } else {
            format!("[{}, {}]", desc.rows, desc.cols)
        };
        let _ = writeln!(
            out,
            "  {:#010x}  {:<19}  {:<11}  {:>10} B  {:>11} B",
            desc.byte_offset, desc.name, shape, desc.fp32_bytes, desc.int8_bytes
        );
    }
    if descriptors.len() > preview_count {
        let remaining = descriptors.len() - preview_count;
        let _ = writeln!(
            out,
            "  ...         ({remaining} additional layer tensors verified up to {:#010x})",
            header.min_file_bytes()
        );
    }
    let _ = writeln!(
        out,
        "  Tip: run 'hexdump {path} 64' to inspect the raw 32-byte KAI1 header!"
    );
    Ok(out)
}

impl Actor for AiActor {
    fn name(&self) -> &'static str {
        AI_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {}

            Message::Tick { .. } => {
                if self.active_job.is_some() && self.stalled_on_inbox {
                    self.step_active_job(ctx);
                }
            }

            Message::AiStep => {
                self.step_active_job(ctx);
            }

            Message::AiRequest { reply_to, cmd } => match cmd {
                AiCmd::Cancel => {
                    self.pending_load = None;
                    self.stalled_on_inbox = false;
                    if let Some(job) = self.active_job.take() {
                        let (dest, summary) = match job {
                            ActiveJob::Bigram(b) => (
                                b.reply_to,
                                format!(
                                    "\n[AiActor: interrupted after {} chars ({} slices)]\n",
                                    b.generated, b.slices
                                ),
                            ),
                            ActiveJob::Transformer(t) => (
                                t.reply_to,
                                if t.echo_prompt {
                                    format!(
                                        "\n[AiActor: interrupted after {} tokens ({} slices)]\n",
                                        t.generated, t.slices
                                    )
                                } else {
                                    format!("[AiActor: interrupted after {} tokens]", t.generated)
                                },
                            ),
                            ActiveJob::Benchmark(m) => {
                                set_dot_backend(m.saved_backend);
                                (
                                    m.reply_to,
                                    format!(
                                        "\n[AiActor: benchmark interrupted at step {}/{}]\n",
                                        m.pos, m.steps
                                    ),
                                )
                            }
                        };
                        let _ = ctx.send(dest, Message::AiResponse(AiEvent::StreamFinished { summary }));
                    }
                }

                AiCmd::BigramGenerate {
                    prompt,
                    max_chars,
                    temp_centi,
                    seed,
                } => {
                    self.active_job = None;
                    self.pending_load = None;

                    let (pairs, active_cells) = {
                        let m = self.ensure_bigram();
                        (m.total_pairs(), m.active_transitions())
                    };

                    let clamped_chars = max_chars.clamp(1, 1024);
                    let temperature = (temp_centi as f32) / 100.0;
                    let actual_seed = self.next_seed(seed, ctx);

                    let effective_prompt = if prompt.is_empty() {
                        String::from("Mochi ")
                    } else {
                        prompt
                    };
                    let prev_char = effective_prompt.chars().last().unwrap_or('M');

                    let header_and_prompt = format!(
                        "[AiActor Cycle-1 Bigram | vocab=96 ({active_cells} transitions / {pairs} pairs) | temp={}.{:02}]\n{effective_prompt}",
                        temp_centi / 100,
                        temp_centi % 100
                    );
                    let _ = ctx.send(
                        reply_to,
                        Message::AiResponse(AiEvent::StreamChunk {
                            text: header_and_prompt,
                        }),
                    );

                    self.active_job = Some(ActiveJob::Bigram(ActiveBigramJob {
                        reply_to,
                        prev_char,
                        remaining: clamped_chars,
                        generated: 0,
                        slices: 0,
                        temperature,
                        rng: XorShift64::new(actual_seed),
                        start_ticks: ctx.now_ticks(),
                    }));
                    self.stalled_on_inbox = ctx.send(ctx.self_id(), Message::AiStep).is_err();
                }

                AiCmd::InspectModel { path } => {
                    let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("'{STORAGE_ACTOR_NAME}' actor not found"),
                            }),
                        );
                        return;
                    };
                    self.pending_load = Some(PendingStorageLoad::Inspect {
                        reply_to,
                        path: path.clone(),
                    });
                    if let Err(err) = ctx.send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile { path },
                        },
                    ) {
                        self.pending_load = None;
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("storage request failed: {err}"),
                            }),
                        );
                    }
                }

                AiCmd::TransformerGenerate {
                    model_path,
                    prompt,
                    max_tokens,
                    temp_centi,
                    seed,
                    echo_prompt,
                    stop_at_block_end,
                } => {
                    self.active_job = None;
                    self.pending_load = None;

                    // Fast path: reuse already-parsed `.klastai` model if cached!
                    if self
                        .cached_model
                        .as_ref()
                        .is_some_and(|(cached_path, _)| cached_path == &model_path)
                    {
                        self.launch_transformer_job(
                            reply_to,
                            &model_path,
                            prompt,
                            max_tokens,
                            temp_centi,
                            seed,
                            echo_prompt,
                            stop_at_block_end,
                            ctx,
                        );
                        return;
                    }

                    let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("'{STORAGE_ACTOR_NAME}' actor not found"),
                            }),
                        );
                        return;
                    };

                    let req_path = model_path.clone();
                    self.pending_load = Some(PendingStorageLoad::Generate {
                        reply_to,
                        model_path,
                        prompt,
                        max_tokens,
                        temp_centi,
                        seed,
                        echo_prompt,
                        stop_at_block_end,
                    });
                    if let Err(err) = ctx.send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile { path: req_path },
                        },
                    ) {
                        self.pending_load = None;
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("storage request failed: {err}"),
                            }),
                        );
                    }
                }

                AiCmd::Benchmark { model_path, steps } => {
                    self.active_job = None;
                    self.pending_load = None;

                    if self
                        .cached_model
                        .as_ref()
                        .is_some_and(|(cached_path, _)| cached_path == &model_path)
                    {
                        self.launch_benchmark_job(reply_to, model_path, steps, ctx);
                        return;
                    }

                    let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("'{STORAGE_ACTOR_NAME}' actor not found"),
                            }),
                        );
                        return;
                    };

                    let req_path = model_path.clone();
                    self.pending_load = Some(PendingStorageLoad::Benchmark {
                        reply_to,
                        model_path,
                        steps,
                    });
                    if let Err(err) = ctx.send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile { path: req_path },
                        },
                    ) {
                        self.pending_load = None;
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("storage request failed: {err}"),
                            }),
                        );
                    }
                }
            },

            Message::StorageResponse(event) => {
                let Some(pending) = self.pending_load.take() else {
                    return;
                };
                match (pending, event) {
                    (PendingStorageLoad::Inspect { reply_to, .. }, StorageEvent::FileData { path, data }) => {
                        match format_klastai_info_report(&path, &data) {
                            Ok(report) => {
                                let _ = ctx.send(
                                    reply_to,
                                    Message::AiResponse(AiEvent::ModelInfo { report }),
                                );
                            }
                            Err(err) => {
                                let _ = ctx.send(
                                    reply_to,
                                    Message::AiResponse(AiEvent::Error {
                                        message: format!("invalid model '{path}': {err}"),
                                    }),
                                );
                            }
                        }
                    }

                    (
                        PendingStorageLoad::Generate {
                            reply_to,
                            model_path,
                            prompt,
                            max_tokens,
                            temp_centi,
                            seed,
                            echo_prompt,
                            stop_at_block_end,
                        },
                        StorageEvent::FileData { data, .. },
                    ) => {
                        // Drop any previous cached model BEFORE allocating the new one to cap peak heap.
                        self.cached_model = None;
                        match KlastAiModel::from_bytes(&data) {
                            Ok(parsed) => {
                                self.cached_model = Some((model_path.clone(), parsed));
                                self.launch_transformer_job(
                                    reply_to,
                                    &model_path,
                                    prompt,
                                    max_tokens,
                                    temp_centi,
                                    seed,
                                    echo_prompt,
                                    stop_at_block_end,
                                    ctx,
                                );
                            }
                            Err(err) => {
                                let _ = ctx.send(
                                    reply_to,
                                    Message::AiResponse(AiEvent::Error {
                                        message: format!("invalid .klastai '{model_path}': {err}"),
                                    }),
                                );
                            }
                        }
                    }

                    (
                        PendingStorageLoad::Benchmark {
                            reply_to,
                            model_path,
                            steps,
                        },
                        StorageEvent::FileData { data, .. },
                    ) => {
                        self.cached_model = None;
                        match KlastAiModel::from_bytes(&data) {
                            Ok(parsed) => {
                                self.cached_model = Some((model_path.clone(), parsed));
                                self.launch_benchmark_job(reply_to, model_path, steps, ctx);
                            }
                            Err(err) => {
                                let _ = ctx.send(
                                    reply_to,
                                    Message::AiResponse(AiEvent::Error {
                                        message: format!("invalid .klastai '{model_path}': {err}"),
                                    }),
                                );
                            }
                        }
                    }

                    (
                        PendingStorageLoad::Inspect { reply_to, path }
                        | PendingStorageLoad::Generate {
                            reply_to,
                            model_path: path,
                            ..
                        }
                        | PendingStorageLoad::Benchmark {
                            reply_to,
                            model_path: path,
                            ..
                        },
                        StorageEvent::Error { message } | StorageEvent::BlobError { message, .. },
                    ) => {
                        let _ = ctx.send(
                            reply_to,
                            Message::AiResponse(AiEvent::Error {
                                message: format!("cannot load '{path}': {message}"),
                            }),
                        );
                    }

                    _ => {}
                }
            }

            Message::SystemControl(SystemCmd::PrepareShutdown) => {
                self.active_job = None;
                self.pending_load = None;
                self.stalled_on_inbox = false;
            }

            _ => {}
        }
    }
}
