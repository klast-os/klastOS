// SPDX-License-Identifier: GPL-3.0-only
//! Pure `#![no_std]` neural-network and symmetric `INT8` quantized math primitives.
//!
//! Because bare-metal targets (`armv6k-none-eabihf`, `aarch64-unknown-none`, `riscv64gc-unknown-none-elf`)
//! do not link `std` or C's `libm`, this module implements its own readable, deterministic
//! floating-point transcendentals (`sqrt_f32`, `exp_f32`, `ln_f32`, `sin_f32`, `cos_f32`) alongside
//! the core Transformer building blocks:
//! - [`dot_product_i8_scalar`] and [`matmul_q8`] (symmetric `INT8` quantized matrix-vector multiply)
//! - [`rmsnorm`] (Root-Mean-Square Layer Normalization)
//! - [`softmax`] and [`sample_from_logits`] (temperature-controlled categorical sampling)
//! - [`silu`] (Sigmoid Linear Unit activation for SwiGLU feed-forward blocks)
//! - [`rope`] (Rotary Position Embeddings for relative token distance)

use core::f32::consts::LN_2;
use core::sync::atomic::{AtomicU8, Ordering};

/// Natural logarithm of `10_000.0`, used to compute `10000^{-2i/d}` frequencies in [`rope`].
const LN_10000: f32 = 9.210_340_5;

/// `1 / ln(2)` for base-2 range reduction in [`exp_f32`].
const LOG2_E: f32 = 1.442_695;

// ============================================================================
// 1. Pure `#![no_std]` Elementary Math Helpers (Zero `libm` Dependency)
// ============================================================================

/// Branchless-friendly absolute value in `#![no_std]`.
#[inline]
pub fn abs_f32(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7FFF_FFFF)
}

/// Rounds `x` to the nearest `i32` (ties away from zero) without `std`.
#[inline]
pub fn round_to_i32(x: f32) -> i32 {
    if x >= 0.0 {
        (x + 0.5) as i32
    } else {
        (x - 0.5) as i32
    }
}

/// Deterministic `#![no_std]` square root (`sqrt(x)`) using an IEEE-754 half-exponent seed
/// followed by 4 Newton-Raphson iterations (`g <- 0.5 * (g + x / g)`).
///
/// Achieves full 24-bit `f32` accuracy (`< 1e-7` relative error) for positive normal floats.
#[inline]
pub fn sqrt_f32(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    // Halving the biased IEEE-754 exponent gives an immediate ~4-bit initial approximation.
    let mut g = f32::from_bits((x.to_bits() >> 1) + 0x1FC0_0000);
    g = 0.5 * (g + x / g);
    g = 0.5 * (g + x / g);
    g = 0.5 * (g + x / g);
    g = 0.5 * (g + x / g);
    g
}

/// Deterministic `#![no_std]` exponential (`e^x`) via base-2 range reduction:
/// `e^x = 2^k * e^r`, where `k = round(x / ln 2)` and `r in [-ln(2)/2, +ln(2)/2]`.
#[inline]
pub fn exp_f32(x: f32) -> f32 {
    if x <= -87.3 {
        return 0.0;
    }
    if x >= 88.7 {
        return f32::MAX;
    }

    let k = round_to_i32(x * LOG2_E);
    let r = x - (k as f32) * LN_2;

    // 6-term Horner Taylor polynomial for `e^r` on `|r| <= 0.3466` (< 2e-7 relative error).
    let poly = 1.0
        + r * (1.0
            + r * (0.5
                + r * (1.0 / 6.0
                    + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0))))));

    // Multiply by `2^k` directly through IEEE-754 exponent bits (split in two steps so `k = -127` stays normal).
    let k1 = k / 2;
    let k2 = k - k1;
    let pow2_a = f32::from_bits(((k1 + 127) as u32) << 23);
    let pow2_b = f32::from_bits(((k2 + 127) as u32) << 23);
    (poly * pow2_a) * pow2_b
}

/// Deterministic `#![no_std]` natural logarithm (`ln(x)`) for `x > 0.0`.
///
/// Extracts the IEEE-754 exponent `x = m * 2^e` with `m in [0.7071, 1.4142]` and evaluates
/// the rapid odd-power hyperbolic-arctangent series `ln(m) = 2 * sum(u^(2k+1) / (2k+1))`
/// where `u = (m - 1) / (m + 1)`.
#[inline]
pub fn ln_f32(x: f32) -> f32 {
    if x <= 0.0 {
        return -1.0e30;
    }
    let bits = x.to_bits();
    let mut exp = ((bits >> 23) & 0xFF) as i32 - 127;
    // Normalize mantissa into `[1.0, 2.0)`.
    let mut m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000);
    if m > 1.414_213_5 {
        m *= 0.5;
        exp += 1;
    }

    let u = (m - 1.0) / (m + 1.0);
    let u2 = u * u;
    let ln_m = 2.0
        * u
        * (1.0 + u2 * ((1.0 / 3.0) + u2 * ((1.0 / 5.0) + u2 * ((1.0 / 7.0) + u2 * (1.0 / 9.0)))));
    (exp as f32) * LN_2 + ln_m
}

/// Folds an arbitrary radian angle `x` into `[-pi/2, +pi/2]` using `f64` range reduction
/// (eliminating float cancellation at large RoPE token positions) and returns `(folded, negate)`.
#[inline]
fn reduce_trig_angle(x: f32) -> (f32, bool) {
    const TAU_F64: f64 = core::f64::consts::TAU;
    const PI_F64: f64 = core::f64::consts::PI;
    const FRAC_PI_2_F64: f64 = core::f64::consts::FRAC_PI_2;

    let xd = x as f64;
    let turns = if xd >= 0.0 {
        (xd / TAU_F64 + 0.5) as i64
    } else {
        (xd / TAU_F64 - 0.5) as i64
    };
    let mut a = xd - (turns as f64) * TAU_F64;
    let mut flip = false;
    if a > FRAC_PI_2_F64 {
        a = PI_F64 - a;
        flip = true;
    } else if a < -FRAC_PI_2_F64 {
        a = -PI_F64 - a;
        flip = true;
    }
    (a as f32, flip)
}

/// Deterministic `#![no_std]` sine (`sin(x)`) accurate to `< 5e-7` across RoPE angles.
#[inline]
pub fn sin_f32(x: f32) -> f32 {
    let (a, _) = reduce_trig_angle(x);
    let a2 = a * a;
    a * (1.0
        - a2 * ((1.0 / 6.0)
            - a2 * ((1.0 / 120.0) - a2 * ((1.0 / 5040.0) - a2 * (1.0 / 362_880.0)))))
}

/// Deterministic `#![no_std]` cosine (`cos(x)`) accurate to `< 5e-7` across RoPE angles.
#[inline]
pub fn cos_f32(x: f32) -> f32 {
    let (a, flip) = reduce_trig_angle(x);
    let a2 = a * a;
    let c = 1.0
        - a2 * (0.5
            - a2 * ((1.0 / 24.0)
                - a2 * ((1.0 / 720.0) - a2 * ((1.0 / 40_320.0) - a2 * (1.0 / 3_628_800.0)))));
    if flip { -c } else { c }
}

// ============================================================================
// 2. Deterministic PRNG & Temperature Sampling
// ============================================================================

/// Tiny deterministic 64-bit `XorShift64*` pseudo-random number generator for token sampling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Creates a new generator from `seed` (substituting a non-zero default if `seed == 0`).
    #[inline]
    pub const fn new(seed: u64) -> Self {
        let s = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Self { state: s }
    }

    /// Advances the state and returns the next 64-bit pseudo-random integer.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Returns a uniform float in `[0.0, 1.0)` using the top 24 bits of [`Self::next_u64`].
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        let top24 = (self.next_u64() >> 40) as u32;
        (top24 as f32) * (1.0 / 16_777_216.0)
    }
}

/// Returns the index of the largest value in `values` (`0` if `values` is empty).
pub fn argmax(values: &[f32]) -> usize {
    let mut best_idx = 0usize;
    let mut best_val = f32::NEG_INFINITY;
    for (idx, &v) in values.iter().enumerate() {
        if v > best_val {
            best_val = v;
            best_idx = idx;
        }
    }
    best_idx
}

/// Converts unnormalized `logits` into probabilities via `temperature` + [`softmax`] and samples
/// one token index using `rng`.
///
/// When `temperature <= 1e-5`, performs deterministic greedy decoding ([`argmax`]).
pub fn sample_from_logits(logits: &mut [f32], temperature: f32, rng: &mut XorShift64) -> usize {
    if logits.is_empty() {
        return 0;
    }
    if temperature <= 1.0e-5 {
        return argmax(logits);
    }

    let inv_temp = 1.0 / temperature;
    for v in logits.iter_mut() {
        *v *= inv_temp;
    }
    softmax(logits);

    let coin = rng.next_f32();
    let mut cdf = 0.0f32;
    for (idx, &p) in logits.iter().enumerate() {
        cdf += p;
        if coin < cdf {
            return idx;
        }
    }
    logits.len() - 1
}

// ============================================================================
// 3. Symmetric `INT8` Quantization & Matrix Multiplication
// ============================================================================

/// Borrowed view of a 2D row-major `INT8`-quantized weight matrix of shape `[rows, cols]`.
///
/// Each row `r` stores its own `FP32` dequantization factor `scales[r]`, so a quantized weight
/// `data[r * cols + c]` represents the approximate real weight `(data[r * cols + c] as f32) * scales[r]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuantizedTensor<'a> {
    /// Contiguous row-major `i8` weights (`rows * cols` elements).
    pub data: &'a [i8],
    /// Per-row `f32` scale factors (`rows` elements).
    pub scales: &'a [f32],
    /// Number of output rows.
    pub rows: usize,
    /// Number of input columns per row.
    pub cols: usize,
}

impl<'a> QuantizedTensor<'a> {
    /// Constructs a validated [`QuantizedTensor`] view, panicking on dimension mismatch.
    #[inline]
    pub fn new(data: &'a [i8], scales: &'a [f32], rows: usize, cols: usize) -> Self {
        assert_eq!(
            data.len(),
            rows * cols,
            "QuantizedTensor::new: data.len() must equal rows * cols"
        );
        assert_eq!(
            scales.len(),
            rows,
            "QuantizedTensor::new: scales.len() must equal rows"
        );
        Self {
            data,
            scales,
            rows,
            cols,
        }
    }
}

/// Dynamically quantizes an `FP32` vector `src` into symmetric `INT8` (`-127..=127`) inside `dst_q`,
/// returning the single `FP32` scale factor `max(|src|) / 127.0`.
pub fn quantize_slice_i8(src: &[f32], dst_q: &mut [i8]) -> f32 {
    assert_eq!(
        src.len(),
        dst_q.len(),
        "quantize_slice_i8: src and dst_q length mismatch"
    );

    let mut max_abs = 0.0f32;
    for &v in src {
        let a = abs_f32(v);
        if a > max_abs {
            max_abs = a;
        }
    }

    if max_abs == 0.0 {
        dst_q.fill(0);
        return 0.0;
    }

    let scale = max_abs / 127.0;
    let inv_scale = 127.0 / max_abs;
    for (q_slot, &v) in dst_q.iter_mut().zip(src.iter()) {
        let rounded = round_to_i32(v * inv_scale).clamp(-127, 127);
        *q_slot = rounded as i8;
    }
    scale
}

/// Execution backend selected for symmetric `INT8` dot products inside [`matmul_q8`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DotBackend {
    /// Portable `#![no_std]` scalar Rust loop ([`dot_product_i8_scalar`]).
    Scalar = 0,
    /// Ratified 64-bit RISC-V Vector 1.0 (`RVV 1.0`) SIMD kernel (`dot_product_i8_rvv`).
    Rvv10 = 1,
}

static ACTIVE_DOT_BACKEND: AtomicU8 = AtomicU8::new(DotBackend::Scalar as u8);

/// Returns `true` when this binary was compiled for `riscv64` with the RVV 1.0 assembly kernel.
#[inline]
pub const fn has_rvv10_compiled() -> bool {
    cfg!(target_arch = "riscv64")
}

/// Selects the active [`DotBackend`] used by [`dot_product_i8`] and [`matmul_q8`].
///
/// On non-`riscv64` targets, requests for [`DotBackend::Rvv10`] safely clamp to [`DotBackend::Scalar`].
#[inline]
pub fn set_dot_backend(backend: DotBackend) {
    let effective = if has_rvv10_compiled() {
        backend
    } else {
        DotBackend::Scalar
    };
    ACTIVE_DOT_BACKEND.store(effective as u8, Ordering::Release);
}

/// Reads the currently active [`DotBackend`].
#[inline]
pub fn active_dot_backend() -> DotBackend {
    if has_rvv10_compiled() && ACTIVE_DOT_BACKEND.load(Ordering::Acquire) == (DotBackend::Rvv10 as u8)
    {
        DotBackend::Rvv10
    } else {
        DotBackend::Scalar
    }
}

/// Computes the exact 32-bit integer dot product `sum(a[i] * b[i])` of two equal-length `i8` slices
/// using portable scalar Rust arithmetic.
///
/// Accumulating into `i32` guarantees zero overflow for vector widths up to `131,000` elements
/// (`-128 * -128 = 16,384` per tap; `i32::MAX / 16,384 = 131,071`).
#[inline]
pub fn dot_product_i8_scalar(a: &[i8], b: &[i8]) -> i32 {
    assert_eq!(
        a.len(),
        b.len(),
        "dot_product_i8_scalar: slice length mismatch"
    );
    let mut acc: i32 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        acc += (x as i32) * (y as i32);
    }
    acc
}

/// Computes the exact 32-bit integer dot product `sum(a[i] * b[i])` using ratified **RISC-V Vector
/// 1.0 (`RVV 1.0`)** instructions (`vsetvli`, `vle8.v`, `vwmacc.vv`, and `vredsum.vs`).
///
/// ### How the Vector-Length-Agnostic (`VLA`) Loop Works on Orange Pi RV2 (`VLEN = 256` bits)
/// 1. `v8..v11` (`e32, m4`) form `32` independent `INT32` lane accumulators initialized to `0`.
/// 2. Each strip-mined iteration claims `t0 = min(len, 32)` `INT8` lanes via `vsetvli`, loads
///    `a[..t0]` and `b[..t0]` with `vle8.v`, sign-extends both to `INT16` (`e16, m2`, tail-undisturbed
///    `tu` so partial final strips preserve lanes `t0..31`), and executes **`vwmacc.vv`** (`32` parallel
///    `i16 * i16 -> i32` multiply-accumulates directly into `v8..v11` with zero `i16` overflow!).
/// 3. After the loop, a single **`vredsum.vs`** horizontally sums all `32` `INT32` lanes into `v12[0]`
///    and `vmv.x.s` transfers the exact `i32` total back to a general-purpose scalar register.
///
/// # Safety
/// The caller must guarantee that the hart executes with `sstatus.VS != Off` on an
/// RVV 1.0-capable machine (the BSP verifies this via `probe_rvv_vlen_bits()` before
/// enabling [`DotBackend::Rvv10`]); executing vector instructions with VS=Off traps.
/// `a` and `b` must have equal length (asserted).
#[cfg(target_arch = "riscv64")]
#[allow(unsafe_code)]
#[inline]
pub unsafe fn dot_product_i8_rvv(a: &[i8], b: &[i8]) -> i32 {
    assert_eq!(
        a.len(),
        b.len(),
        "dot_product_i8_rvv: slice length mismatch"
    );
    if a.is_empty() {
        return 0;
    }

    let pa = a.as_ptr();
    let pb = b.as_ptr();
    let len = a.len();
    let acc: isize;

    // SAFETY:
    // - Caller guarantees `sstatus.VS != Off` on an RVV 1.0-capable hart (verified at boot via
    //   `probe_rvv_vlen_bits()` before `DotBackend::Rvv10` is enabled).
    // - `pa` and `pb` are valid for `len` contiguous `i8` reads (`vle8.v` reads strictly `t0 <= len`
    //   bytes per iteration and advances `pa`/`pb` by `t0` until `len == 0`).
    // - `.option push; .option arch, +v` scopes RVV 1.0 instruction assembly strictly to this block.
    unsafe {
        core::arch::asm!(
            ".option push",
            ".option arch, +v",
            // Zero all VLMAX 32-bit lane accumulators in register group v8..v11 (SEW=32, LMUL=4)
            "vsetvli    t1, zero, e32, m4, ta, ma",
            "vmv.v.i    v8, 0",
            // Zero element 0 of the scalar reduction seed register v12 (SEW=32, LMUL=1, vl=1)
            "li         t1, 1",
            "vsetvli    zero, t1, e32, m1, ta, ma",
            "vmv.s.x    v12, zero",
            // Strip-mining loop (32 x INT8 MACs/iter on 256-bit SpacemiT K1; 16/iter on 128-bit RVV).
            // Under `e16, m2` (SEW=16, LMUL=2), `vle8.v` encodes EEW=8 directly so EMUL=(8/16)*2 = m1,
            // avoiding any second `vsetvli` inside the hot loop while keeping `tu` tail safety!
            "1:",
            "vsetvli    t0, {len}, e16, m2, tu, ma",
            "vle8.v     v0, ({pa})",
            "vle8.v     v1, ({pb})",
            "vsext.vf2  v2, v0",
            "vsext.vf2  v4, v1",
            "vwmacc.vv  v8, v2, v4",
            "add        {pa}, {pa}, t0",
            "add        {pb}, {pb}, t0",
            "sub        {len}, {len}, t0",
            "bnez       {len}, 1b",
            // Single post-loop horizontal reduction across all 32-bit lanes -> v12[0] -> {acc}
            "vsetvli    t1, zero, e32, m4, ta, ma",
            "vredsum.vs v12, v8, v12",
            "vmv.x.s    {acc}, v12",
            ".option pop",
            pa = inout(reg) pa => _,
            pb = inout(reg) pb => _,
            len = inout(reg) len => _,
            acc = out(reg) acc,
            out("t0") _,
            out("t1") _,
            options(readonly, nostack),
        );
    }

    acc as i32
}

/// Dispatches `sum(a[i] * b[i])` to [`dot_product_i8_rvv`] (when [`DotBackend::Rvv10`] is active on
/// `riscv64`) or [`dot_product_i8_scalar`].
#[inline]
#[cfg_attr(target_arch = "riscv64", allow(unsafe_code))]
pub fn dot_product_i8(a: &[i8], b: &[i8]) -> i32 {
    #[cfg(target_arch = "riscv64")]
    {
        if active_dot_backend() == DotBackend::Rvv10 {
            // SAFETY: `DotBackend::Rvv10` is only enabled by the BSP after
            // `probe_rvv_vlen_bits()` confirmed an RVV 1.0 hart with `sstatus.VS != Off`,
            // so the vector instructions cannot trap; slice lengths are asserted equal.
            return unsafe { dot_product_i8_rvv(a, b) };
        }
    }
    dot_product_i8_scalar(a, b)
}

/// Symmetric `INT8` quantized matrix-vector multiplication: `out = W * x`.
///
/// 1. Quantizes the input activation `x` (`len == w.cols`) once into caller-supplied `x_q_scratch`.
/// 2. For every output row `r in 0..w.rows`, computes the `INT8` dot product via the active
///    [`DotBackend`] (`Scalar` or `RISC-V RVV 1.0`) and rescales once by `w.scales[r] * x_scale`.
#[cfg_attr(target_arch = "riscv64", allow(unsafe_code))]
pub fn matmul_q8(
    out: &mut [f32],
    x: &[f32],
    x_q_scratch: &mut [i8],
    w: &QuantizedTensor<'_>,
) {
    assert_eq!(out.len(), w.rows, "matmul_q8: out.len() must equal w.rows");
    assert_eq!(x.len(), w.cols, "matmul_q8: x.len() must equal w.cols");
    assert!(
        x_q_scratch.len() >= w.cols,
        "matmul_q8: x_q_scratch must hold at least w.cols elements"
    );

    let x_q = &mut x_q_scratch[..w.cols];
    let x_scale = quantize_slice_i8(x, x_q);
    if x_scale == 0.0 {
        out.fill(0.0);
        return;
    }

    #[cfg(target_arch = "riscv64")]
    if active_dot_backend() == DotBackend::Rvv10 {
        for (r, out_slot) in out.iter_mut().enumerate() {
            let row_offset = r * w.cols;
            let w_row = &w.data[row_offset..row_offset + w.cols];
            // SAFETY: `DotBackend::Rvv10` is only enabled after the BSP probed RVV 1.0
            // (`sstatus.VS != Off`), and `w_row`/`x_q` both have length `w.cols`.
            let acc_i32 = unsafe { dot_product_i8_rvv(w_row, x_q) };
            *out_slot = (acc_i32 as f32) * (w.scales[r] * x_scale);
        }
        return;
    }

    for (r, out_slot) in out.iter_mut().enumerate() {
        let row_offset = r * w.cols;
        let w_row = &w.data[row_offset..row_offset + w.cols];
        let acc_i32 = dot_product_i8_scalar(w_row, x_q);
        *out_slot = (acc_i32 as f32) * (w.scales[r] * x_scale);
    }
}

// ============================================================================
// 4. Normalization, Softmax, SiLU & Rotary Position Embeddings (RoPE)
// ============================================================================

/// Root-Mean-Square Layer Normalization (`RMSNorm`):
/// `out[i] = weight[i] * x[i] / sqrt(mean(x^2) + eps)`.
pub fn rmsnorm(out: &mut [f32], x: &[f32], weight: &[f32], eps: f32) {
    assert_eq!(out.len(), x.len(), "rmsnorm: out and x length mismatch");
    assert_eq!(
        weight.len(),
        x.len(),
        "rmsnorm: weight and x length mismatch"
    );
    if x.is_empty() {
        return;
    }

    let mut sum_sq = 0.0f32;
    for &v in x {
        sum_sq += v * v;
    }
    let mean_sq = sum_sq / (x.len() as f32);
    let inv_rms = 1.0 / sqrt_f32(mean_sq + eps);

    for ((dst, &val), &w) in out.iter_mut().zip(x.iter()).zip(weight.iter()) {
        *dst = w * (val * inv_rms);
    }
}

/// Numerically stable in-place `Softmax`: subtracts `max(x)` before exponentiating so
/// [`exp_f32`] never overflows, producing probabilities in `[0.0, 1.0]` summing to `1.0`.
pub fn softmax(x: &mut [f32]) {
    if x.is_empty() {
        return;
    }

    let mut max_val = x[0];
    for &v in &x[1..] {
        if v > max_val {
            max_val = v;
        }
    }

    let mut sum = 0.0f32;
    for slot in x.iter_mut() {
        let e = exp_f32(*slot - max_val);
        *slot = e;
        sum += e;
    }

    if sum > 0.0 {
        let inv_sum = 1.0 / sum;
        for slot in x.iter_mut() {
            *slot *= inv_sum;
        }
    }
}

/// Sigmoid Linear Unit (`SiLU`, also called `Swish`): `silu(x) = x / (1 + e^{-x})`.
///
/// Used as the smooth gating activation inside modern Transformer `SwiGLU` feed-forward layers.
#[inline]
pub fn silu(x: f32) -> f32 {
    x / (1.0 + exp_f32(-x))
}

/// Applies [`silu`] to every element of `values` in place.
#[inline]
pub fn silu_inplace(values: &mut [f32]) {
    for v in values.iter_mut() {
        *v = silu(*v);
    }
}

/// Applies Rotary Position Embeddings (`RoPE`) in place to multi-head Query (`q`) and Key (`k`)
/// vectors at sequence index `pos`.
///
/// Each attention head of even width `head_dim` is partitioned into 2D coordinate pairs
/// `(v[2*i], v[2*i + 1])`, rotated by `angle = pos * 10000^{-2*i / head_dim}` so attention dot
/// products naturally encode relative token distance `(pos_q - pos_k)`.
pub fn rope(q: &mut [f32], k: &mut [f32], pos: usize, head_dim: usize) {
    assert!(
        head_dim >= 2 && head_dim.is_multiple_of(2),
        "rope: head_dim must be a positive even integer"
    );
    assert!(
        q.len().is_multiple_of(head_dim),
        "rope: q.len() must be a multiple of head_dim"
    );
    assert!(
        k.len().is_multiple_of(head_dim),
        "rope: k.len() must be a multiple of head_dim"
    );

    let pos_f = pos as f32;
    let head_dim_f = head_dim as f32;

    for pair_idx in 0..(head_dim / 2) {
        let exponent = ((2 * pair_idx) as f32) / head_dim_f;
        let freq = exp_f32(-exponent * LN_10000);
        let angle = pos_f * freq;
        let cos_a = cos_f32(angle);
        let sin_a = sin_f32(angle);

        let c0 = 2 * pair_idx;
        let c1 = c0 + 1;

        for head in q.chunks_exact_mut(head_dim) {
            let v0 = head[c0];
            let v1 = head[c1];
            head[c0] = v0 * cos_a - v1 * sin_a;
            head[c1] = v0 * sin_a + v1 * cos_a;
        }

        for head in k.chunks_exact_mut(head_dim) {
            let v0 = head[c0];
            let v1 = head[c1];
            head[c0] = v0 * cos_a - v1 * sin_a;
            head[c1] = v0 * sin_a + v1 * cos_a;
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec;
    use std::vec::Vec;

    use super::*;

    #[test]
    fn nostd_elementary_math_matches_std_libm() {
        for &val in &[0.0001f32, 0.25, 1.0, 2.0, 17.5, 1024.0, 65_536.0] {
            let got_sqrt = sqrt_f32(val);
            let ref_sqrt = val.sqrt();
            assert!(
                (got_sqrt - ref_sqrt).abs() <= ref_sqrt * 1.0e-6 + 1.0e-7,
                "sqrt_f32({val}) = {got_sqrt}, std = {ref_sqrt}"
            );

            let got_ln = ln_f32(val);
            let ref_ln = val.ln();
            assert!(
                (got_ln - ref_ln).abs() <= 1.0e-5,
                "ln_f32({val}) = {got_ln}, std = {ref_ln}"
            );
        }

        for &x in &[-12.0f32, -3.5, -0.7, 0.0, 0.42, 2.5, 10.0] {
            let got_exp = exp_f32(x);
            let ref_exp = x.exp();
            assert!(
                (got_exp - ref_exp).abs() <= ref_exp * 2.0e-6 + 1.0e-7,
                "exp_f32({x}) = {got_exp}, std = {ref_exp}"
            );
        }

        for step in -64..=64 {
            let angle = (step as f32) * 0.37;
            let got_s = sin_f32(angle);
            let got_c = cos_f32(angle);
            assert!(
                (got_s - angle.sin()).abs() < 3.0e-6,
                "sin_f32({angle}) = {got_s}, std = {}",
                angle.sin()
            );
            assert!(
                (got_c - angle.cos()).abs() < 3.0e-6,
                "cos_f32({angle}) = {got_c}, std = {}",
                angle.cos()
            );
        }
    }

    #[test]
    fn dot_product_i8_scalar_exact_and_no_i8_overflow() {
        let a = [127i8, -128, 64, -32, 15, -10, 127, 127];
        let b = [127i8, -128, -64, 32, 10, 20, 127, 127];
        let expected: i32 = a
            .iter()
            .zip(b.iter())
            .map(|(&x, &y)| (x as i32) * (y as i32))
            .sum();
        assert_eq!(dot_product_i8_scalar(&a, &b), expected);
        set_dot_backend(DotBackend::Scalar);
        assert_eq!(active_dot_backend(), DotBackend::Scalar);
        assert_eq!(dot_product_i8(&a, &b), expected);
    }

    #[test]
    fn matmul_q8_tracks_fp32_reference_closely() {
        let rows = 3usize;
        let cols = 8usize;
        let w_f32: [f32; 24] = [
            0.50, -0.25, 0.75, -1.00, 0.10, 0.40, -0.60, 0.30, // row 0
            -0.80, 0.20, 0.15, -0.35, 0.90, -0.45, 0.25, -0.10, // row 1
            0.05, 0.12, -0.18, 0.22, -0.09, 0.31, -0.27, 0.14, // row 2
        ];
        let x_f32: [f32; 8] = [1.20, -0.70, 0.45, 0.90, -1.10, 0.30, -0.50, 0.80];

        // Quantize weight matrix row-by-row.
        let mut w_q = vec![0i8; rows * cols];
        let mut w_scales = vec![0.0f32; rows];
        for r in 0..rows {
            w_scales[r] =
                quantize_slice_i8(&w_f32[r * cols..(r + 1) * cols], &mut w_q[r * cols..(r + 1) * cols]);
        }

        let tensor = QuantizedTensor::new(&w_q, &w_scales, rows, cols);
        let mut out_q8 = [0.0f32; 3];
        let mut scratch = [0i8; 8];
        matmul_q8(&mut out_q8, &x_f32, &mut scratch, &tensor);

        for (r, &got) in out_q8.iter().enumerate().take(rows) {
            let mut ref_sum = 0.0f32;
            for (c, &xv) in x_f32.iter().enumerate() {
                ref_sum += w_f32[r * cols + c] * xv;
            }
            let err = (got - ref_sum).abs();
            assert!(
                err < 0.03,
                "row {r}: matmul_q8={got:.5}, fp32_ref={ref_sum:.5}, err={err:.5}"
            );
        }
    }

    #[test]
    fn rmsnorm_matches_fp32_reference() {
        let x = [1.5f32, -2.0, 0.5, 3.0];
        let weight = [1.0f32, 0.8, 1.2, 0.5];
        let eps = 1.0e-5f32;
        let mut out = [0.0f32; 4];
        rmsnorm(&mut out, &x, &weight, eps);

        let ms: f32 = x.iter().map(|v| v * v).sum::<f32>() / (x.len() as f32);
        let denom = (ms + eps).sqrt();
        for i in 0..x.len() {
            let expected = weight[i] * (x[i] / denom);
            assert!(
                (out[i] - expected).abs() < 1.0e-6,
                "idx {i}: got {}, expected {}",
                out[i],
                expected
            );
        }
    }

    #[test]
    fn softmax_is_shift_invariant_and_sums_to_one() {
        let mut a = [2.0f32, 1.0, 0.25, -1.5];
        let mut b = [1026.0f32, 1025.0, 1024.25, 1022.5]; // +1024 shift tests overflow immunity
        softmax(&mut a);
        softmax(&mut b);

        let sum_a: f32 = a.iter().sum();
        assert!((sum_a - 1.0).abs() < 1.0e-6, "softmax sum = {sum_a}");
        for i in 0..a.len() {
            assert!((a[i] - b[i]).abs() < 1.0e-6);
        }
        assert!(a[0] > a[1] && a[1] > a[2] && a[2] > a[3]);
    }

    #[test]
    fn silu_matches_std_formula() {
        for &x in &[-6.0f32, -2.0, -0.5, 0.0, 0.5, 2.0, 6.0] {
            let expected = x / (1.0 + (-x).exp());
            let got = silu(x);
            assert!(
                (got - expected).abs() < 2.0e-6,
                "silu({x}) = {got}, expected {expected}"
            );
        }
    }

    #[test]
    fn rope_preserves_vector_norms_and_encodes_relative_position() {
        // Two 4D heads (`dim = 8`, `head_dim = 4`)
        let orig_q = [1.0f32, 0.5, -0.3, 0.8, 0.2, -0.9, 0.4, 0.7];
        let orig_k = [0.6f32, -0.4, 0.9, 0.1, -0.5, 0.3, 0.8, -0.2];

        // Relative distance property: `<RoPE(q, pos+delta), RoPE(k, pos)>` depends only on `delta`!
        let compute_head0_dot = |pos_q: usize, pos_k: usize| -> f32 {
            let mut q_a = orig_q;
            let mut dummy_k = orig_k;
            rope(&mut q_a, &mut dummy_k, pos_q, 4);

            let mut dummy_q = orig_q;
            let mut k_b = orig_k;
            rope(&mut dummy_q, &mut k_b, pos_k, 4);

            let norm_before: f32 = orig_q[..4].iter().map(|v| v * v).sum();
            let norm_after: f32 = q_a[..4].iter().map(|v| v * v).sum();
            assert!(
                (norm_before - norm_after).abs() < 1.0e-5,
                "RoPE must be an orthogonal rotation preserving L2 norm"
            );

            q_a[..4]
                .iter()
                .zip(k_b[..4].iter())
                .map(|(x, y)| x * y)
                .sum::<f32>()
        };

        let dot_3_to_10 = compute_head0_dot(10, 3); // relative delta = 7
        let dot_20_to_27 = compute_head0_dot(27, 20); // same relative delta = 7
        assert!(
            (dot_3_to_10 - dot_20_to_27).abs() < 2.0e-5,
            "RoPE relative-distance invariance violated: {dot_3_to_10} vs {dot_20_to_27}"
        );

        // Also verify against direct `std` f32 sin/cos reference at `pos = 5`.
        let mut q_test = orig_q;
        let mut k_test = orig_k;
        rope(&mut q_test, &mut k_test, 5, 4);

        let mut ref_q: Vec<f32> = orig_q.to_vec();
        for head in ref_q.chunks_exact_mut(4) {
            for pair in 0..2 {
                let freq = 10_000.0f32.powf(-(2.0 * pair as f32) / 4.0);
                let ang = 5.0 * freq;
                let (c, s) = (ang.cos(), ang.sin());
                let (v0, v1) = (head[2 * pair], head[2 * pair + 1]);
                head[2 * pair] = v0 * c - v1 * s;
                head[2 * pair + 1] = v0 * s + v1 * c;
            }
        }
        for i in 0..8 {
            assert!(
                (q_test[i] - ref_q[i]).abs() < 1.0e-5,
                "idx {i}: got {}, std ref {}",
                q_test[i],
                ref_q[i]
            );
        }
    }
}
