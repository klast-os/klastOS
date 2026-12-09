// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Compile-time mascot logo asset pipeline for `klastos-gfx`.
//!
//! Decodes `../../assets/klastos_logo.jpeg` (official KlastOS mascot **Mochi**) using a
//! self-contained zero-dependency baseline JPEG (`SOF0`) luminance decoder, converts each
//! pixel to an 8-bit ink alpha mask (`alpha = 255 - luminance`), and resamples via a
//! separable Lanczos3 (`a = 3`) filter into:
//! - `$OUT_DIR/klastos_logo_256_midnight.rgb` (`256x256x3` = 196,608 bytes) depicting Mochi
//!   in the *Midnight Microkernel* style (cool ice-white fur, glossy dark eyes & woodcut ink,
//!   luminous white sticker rim, isotropic electric-cyan `#28C8F4` aura on `#0D1117`, and crisp
//!   white `klastOS` wordmark) for the native dark boot splash screen
//! - `$OUT_DIR/klastos_logo_256.alpha` (`256x256` = 65,536 bytes) for `SplashTheme::LIGHT`
//! - `$OUT_DIR/klastos_logo_96.alpha` (`96x96` = 9,216 bytes) for the `klastfetch` badge

use std::collections::VecDeque;
use std::env;
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use std::fs;
use std::path::PathBuf;

const LOGO_REL_PATH: &str = "../../assets/klastos_logo.jpeg";

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

#[derive(Clone, Default)]
struct HuffTable {
    min_code: [i32; 17],
    max_code: [i32; 17],
    val_ptr: [usize; 17],
    values: Vec<u8>,
}

impl HuffTable {
    fn from_counts_and_vals(counts: &[u8; 16], values: Vec<u8>) -> Self {
        let mut min_code = [0i32; 17];
        let mut max_code = [-1i32; 17];
        let mut val_ptr = [0usize; 17];
        let mut code = 0i32;
        let mut k = 0usize;
        for bits in 1..=16 {
            let cnt = counts[bits - 1] as usize;
            if cnt == 0 {
                max_code[bits] = -1;
            } else {
                val_ptr[bits] = k;
                min_code[bits] = code;
                code += cnt as i32 - 1;
                max_code[bits] = code;
                k += cnt;
                code += 1;
            }
            code <<= 1;
        }
        Self {
            min_code,
            max_code,
            val_ptr,
            values,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ComponentSpec {
    id: u8,
    h_samp: usize,
    v_samp: usize,
    quant_id: usize,
    dc_tbl: usize,
    ac_tbl: usize,
}

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_cnt: u8,
    hit_marker: Option<u8>,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], start: usize) -> Self {
        Self {
            data,
            pos: start,
            bit_buf: 0,
            bit_cnt: 0,
            hit_marker: None,
        }
    }

    fn next_entropy_byte(&mut self) -> Option<u8> {
        if self.hit_marker.is_some() || self.pos >= self.data.len() {
            return None;
        }
        let b = self.data[self.pos];
        self.pos += 1;
        if b != 0xFF {
            return Some(b);
        }
        while self.pos < self.data.len() && self.data[self.pos] == 0xFF {
            self.pos += 1;
        }
        if self.pos >= self.data.len() {
            return None;
        }
        let m = self.data[self.pos];
        self.pos += 1;
        if m == 0x00 {
            Some(0xFF)
        } else {
            self.hit_marker = Some(m);
            None
        }
    }

    fn read_bit(&mut self) -> u32 {
        if self.bit_cnt == 0 {
            if let Some(b) = self.next_entropy_byte() {
                self.bit_buf = b as u32;
                self.bit_cnt = 8;
            } else {
                return 0;
            }
        }
        self.bit_cnt -= 1;
        (self.bit_buf >> self.bit_cnt) & 1
    }

    fn read_bits(&mut self, n: u8) -> i32 {
        let mut val = 0i32;
        for _ in 0..n {
            val = (val << 1) | (self.read_bit() as i32);
        }
        val
    }

    fn decode_huff(&mut self, tbl: &HuffTable) -> u8 {
        let mut code = 0i32;
        for bits in 1..=16 {
            code = (code << 1) | (self.read_bit() as i32);
            if tbl.max_code[bits] >= 0 && code <= tbl.max_code[bits] {
                let idx = tbl.val_ptr[bits] + (code - tbl.min_code[bits]) as usize;
                return tbl.values[idx];
            }
        }
        0
    }

    fn consume_restart_marker(&mut self) {
        self.bit_buf = 0;
        self.bit_cnt = 0;
        if let Some(m) = self.hit_marker.take()
            && (0xD0..=0xD7).contains(&m)
        {
            return;
        }
        while self.pos < self.data.len() {
            if self.data[self.pos] == 0xFF {
                self.pos += 1;
                while self.pos < self.data.len() && self.data[self.pos] == 0xFF {
                    self.pos += 1;
                }
                if self.pos < self.data.len() {
                    let m = self.data[self.pos];
                    self.pos += 1;
                    if (0xD0..=0xD7).contains(&m) {
                        return;
                    }
                }
            } else {
                self.pos += 1;
            }
        }
    }
}

#[inline]
fn extend_sign(bits: i32, size: u8) -> i32 {
    if size == 0 {
        return 0;
    }
    let half = 1i32 << (size - 1);
    if bits < half {
        bits - ((1i32 << size) - 1)
    } else {
        bits
    }
}

/// Decodes a baseline (`SOF0`) JPEG file into an 8-bit grayscale luminance (`Y`) image
/// `(width, height, y_pixels)`.
fn decode_jpeg_luminance(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    assert!(
        bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8,
        "klastos_logo.jpeg missing JPEG SOI marker (0xFFD8)"
    );

    let mut qtables = [[0i32; 64]; 4];
    let mut dc_tables: [HuffTable; 4] = Default::default();
    let mut ac_tables: [HuffTable; 4] = Default::default();
    let mut comps: Vec<ComponentSpec> = Vec::new();
    let mut width = 0usize;
    let mut height = 0usize;
    let mut restart_interval = 0usize;
    let mut scan_start = 0usize;

    let mut pos = 2usize;
    while pos + 1 < bytes.len() {
        if bytes[pos] != 0xFF {
            pos += 1;
            continue;
        }
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let marker = bytes[pos];
        pos += 1;

        if marker == 0xD9 || marker == 0x00 {
            continue;
        }
        assert!(pos + 2 <= bytes.len(), "truncated JPEG marker segment");
        let seg_len = ((bytes[pos] as usize) << 8) | (bytes[pos + 1] as usize);
        let seg_end = pos + seg_len;
        assert!(seg_end <= bytes.len(), "JPEG segment exceeds file length");
        let seg = &bytes[pos + 2..seg_end];

        match marker {
            // DQT: Quantization Table(s)
            0xDB => {
                let mut sp = 0usize;
                while sp < seg.len() {
                    let pq_tq = seg[sp];
                    sp += 1;
                    let precision = pq_tq >> 4;
                    let tq = (pq_tq & 0x0F) as usize;
                    for k in 0..64 {
                        let qv = if precision == 0 {
                            let v = seg[sp] as i32;
                            sp += 1;
                            v
                        } else {
                            let v = ((seg[sp] as i32) << 8) | (seg[sp + 1] as i32);
                            sp += 2;
                            v
                        };
                        qtables[tq][k] = qv;
                    }
                }
            }
            // DRI: Restart Interval
            0xDD => {
                restart_interval = ((seg[0] as usize) << 8) | (seg[1] as usize);
            }
            // SOF0: Baseline DCT Frame Header
            0xC0 => {
                let _precision = seg[0];
                height = ((seg[1] as usize) << 8) | (seg[2] as usize);
                width = ((seg[3] as usize) << 8) | (seg[4] as usize);
                let ncomp = seg[5] as usize;
                comps.clear();
                for c in 0..ncomp {
                    let base = 6 + c * 3;
                    let hv = seg[base + 1];
                    comps.push(ComponentSpec {
                        id: seg[base],
                        h_samp: (hv >> 4) as usize,
                        v_samp: (hv & 0x0F) as usize,
                        quant_id: seg[base + 2] as usize,
                        dc_tbl: 0,
                        ac_tbl: 0,
                    });
                }
            }
            // DHT: Huffman Table(s)
            0xC4 => {
                let mut sp = 0usize;
                while sp < seg.len() {
                    let tc_th = seg[sp];
                    sp += 1;
                    let tc = tc_th >> 4;
                    let th = (tc_th & 0x0F) as usize;
                    let mut counts = [0u8; 16];
                    counts.copy_from_slice(&seg[sp..sp + 16]);
                    sp += 16;
                    let total_vals: usize = counts.iter().map(|&c| c as usize).sum();
                    let vals = seg[sp..sp + total_vals].to_vec();
                    sp += total_vals;
                    let table = HuffTable::from_counts_and_vals(&counts, vals);
                    if tc == 0 {
                        dc_tables[th] = table;
                    } else {
                        ac_tables[th] = table;
                    }
                }
            }
            // SOS: Start of Scan
            0xDA => {
                let ns = seg[0] as usize;
                for s in 0..ns {
                    let cid = seg[1 + s * 2];
                    let td_ta = seg[1 + s * 2 + 1];
                    if let Some(comp) = comps.iter_mut().find(|c| c.id == cid) {
                        comp.dc_tbl = (td_ta >> 4) as usize;
                        comp.ac_tbl = (td_ta & 0x0F) as usize;
                    }
                }
                scan_start = seg_end;
                break;
            }
            0xC2 => {
                panic!(
                    "klastos_logo.jpeg is encoded as Progressive JPEG (SOF2); please save as standard Baseline JPEG (SOF0)"
                );
            }
            _ => {}
        }

        pos = seg_end;
    }

    assert!(width > 0 && height > 0 && !comps.is_empty(), "invalid JPEG SOF0 header");

    // Precompute separable 8x8 IDCT cosine basis: `basis[u][x] = 0.5 * C(u) * cos((2x+1)*u*pi/16)`
    let mut basis = [[0.0f32; 8]; 8];
    for (u, basis_row) in basis.iter_mut().enumerate() {
        let cu = if u == 0 { FRAC_1_SQRT_2 } else { 1.0 };
        for (x, cell) in basis_row.iter_mut().enumerate() {
            *cell = 0.5 * cu * (((2 * x + 1) * u) as f32 * PI / 16.0).cos();
        }
    }

    let max_h = comps.iter().map(|c| c.h_samp).max().unwrap_or(1);
    let max_v = comps.iter().map(|c| c.v_samp).max().unwrap_or(1);
    let mcu_w = max_h * 8;
    let mcu_h = max_v * 8;
    let mcus_x = width.div_ceil(mcu_w);
    let mcus_y = height.div_ceil(mcu_h);

    let y_h = comps[0].h_samp;
    let y_v = comps[0].v_samp;
    let scale_x = max_h / y_h;
    let scale_y = max_v / y_v;

    let mut lum = vec![255u8; width * height];
    let mut dc_pred = vec![0i32; comps.len()];
    let mut reader = BitReader::new(bytes, scan_start);
    let mut mcu_counter = 0usize;

    for my in 0..mcus_y {
        for mx in 0..mcus_x {
            if restart_interval > 0 && mcu_counter > 0 && (mcu_counter % restart_interval) == 0 {
                reader.consume_restart_marker();
                dc_pred.fill(0);
            }
            mcu_counter += 1;

            for (ci, comp) in comps.iter().enumerate() {
                let qtbl = &qtables[comp.quant_id];
                let dctbl = &dc_tables[comp.dc_tbl];
                let actbl = &ac_tables[comp.ac_tbl];

                for bv in 0..comp.v_samp {
                    for bh in 0..comp.h_samp {
                        let mut block = [0.0f32; 64];

                        // Decode DC coefficient
                        let s_dc = reader.decode_huff(dctbl) & 0x0F;
                        let diff = if s_dc > 0 {
                            extend_sign(reader.read_bits(s_dc), s_dc)
                        } else {
                            0
                        };
                        dc_pred[ci] += diff;
                        block[0] = (dc_pred[ci] * qtbl[0]) as f32;

                        // Decode 63 AC coefficients
                        let mut k = 1usize;
                        while k < 64 {
                            let rs = reader.decode_huff(actbl);
                            if rs == 0x00 {
                                break; // EOB
                            }
                            if rs == 0xF0 {
                                k += 16; // ZRL
                                continue;
                            }
                            let run = (rs >> 4) as usize;
                            let sz = rs & 0x0F;
                            k += run;
                            if k >= 64 {
                                break;
                            }
                            let ac_val = extend_sign(reader.read_bits(sz), sz);
                            if ci == 0 {
                                block[ZIGZAG[k]] = (ac_val * qtbl[k]) as f32;
                            }
                            k += 1;
                        }

                        // Only run 2D IDCT for Component 0 (`Y` luminance)
                        if ci != 0 {
                            continue;
                        }

                        // 1D IDCT across rows
                        let mut tmp = [0.0f32; 64];
                        for row in 0..8 {
                            let rbase = row * 8;
                            for x in 0..8 {
                                let mut sum = 0.0f32;
                                for u in 0..8 {
                                    sum += block[rbase + u] * basis[u][x];
                                }
                                tmp[rbase + x] = sum;
                            }
                        }

                        // 1D IDCT down columns & write out pixels
                        let dst_ox = mx * mcu_w + bh * 8 * scale_x;
                        let dst_oy = my * mcu_h + bv * 8 * scale_y;
                        for x in 0..8 {
                            for y in 0..8 {
                                let mut sum = 0.0f32;
                                for v in 0..8 {
                                    sum += tmp[v * 8 + x] * basis[v][y];
                                }
                                let px_val = (sum + 128.0).round().clamp(0.0, 255.0) as u8;
                                for sy in 0..scale_y {
                                    for sx in 0..scale_x {
                                        let gx = dst_ox + x * scale_x + sx;
                                        let gy = dst_oy + y * scale_y + sy;
                                        if gx < width && gy < height {
                                            lum[gy * width + gx] = px_val;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    (width, height, lum)
}

/// Converts 8-bit grayscale luminance (`0` = black ink, `255` = white paper) into an 8-bit
/// alpha mask (`alpha = 255 - luminance`), gating slight JPEG white-paper compression noise
/// (`lum >= 251 -> 0`) so the background and inner body stay `0` (100% transparent) while
/// ink strokes stay `255` (opaque) and curved edges retain smooth anti-aliased values `1..254`.
fn luminance_to_alpha(lum: &[u8]) -> Vec<u8> {
    lum.iter()
        .map(|&y| if y >= 251 { 0 } else { 255u8.saturating_sub(y) })
        .collect()
}

#[inline]
fn sinc(x: f32) -> f32 {
    if x.abs() < 1.0e-6 {
        1.0
    } else {
        let px = PI * x;
        px.sin() / px
    }
}

#[inline]
fn lanczos3_weight(x: f32) -> f32 {
    let ax = x.abs();
    if ax < 3.0 {
        sinc(ax) * sinc(ax / 3.0)
    } else {
        0.0
    }
}

/// Separable 2-pass Lanczos3 (`a = 3`) anti-aliased resampler from `(src_w, src_h)` to `(dst_w, dst_h)`.
fn resize_lanczos3(src: &[u8], src_w: usize, src_h: usize, dst_w: usize, dst_h: usize) -> Vec<u8> {
    let scale_x = src_w as f32 / dst_w as f32;
    let support_x = 3.0 * scale_x.max(1.0);
    let filter_scale_x = 1.0 / scale_x.max(1.0);

    // Precompute horizontal contributor weights for each `dx`
    let mut h_contributors: Vec<(usize, Vec<f32>)> = Vec::with_capacity(dst_w);
    for dx in 0..dst_w {
        let center = (dx as f32 + 0.5) * scale_x - 0.5;
        let left = (center - support_x).floor().max(0.0) as usize;
        let right = (center + support_x).ceil().min((src_w - 1) as f32) as usize;
        let mut weights = Vec::with_capacity(right.saturating_sub(left) + 1);
        let mut w_sum = 0.0f32;
        for sx in left..=right {
            let w = lanczos3_weight((sx as f32 - center) * filter_scale_x);
            weights.push(w);
            w_sum += w;
        }
        if w_sum.abs() > 1.0e-6 {
            for w in &mut weights {
                *w /= w_sum;
            }
        }
        h_contributors.push((left, weights));
    }

    // Pass 1: Horizontal resample `(src_w, src_h)` -> `(dst_w, src_h)`
    let mut horiz = vec![0.0f32; dst_w * src_h];
    for sy in 0..src_h {
        let src_row = &src[sy * src_w..(sy + 1) * src_w];
        let dst_row = &mut horiz[sy * dst_w..(sy + 1) * dst_w];
        for (dx, (left, weights)) in h_contributors.iter().enumerate() {
            let mut acc = 0.0f32;
            for (k, &w) in weights.iter().enumerate() {
                acc += (src_row[left + k] as f32) * w;
            }
            dst_row[dx] = acc;
        }
    }

    // Pass 2: Vertical resample `(dst_w, src_h)` -> `(dst_w, dst_h)`
    let scale_y = src_h as f32 / dst_h as f32;
    let support_y = 3.0 * scale_y.max(1.0);
    let filter_scale_y = 1.0 / scale_y.max(1.0);

    let mut out = vec![0u8; dst_w * dst_h];
    for dy in 0..dst_h {
        let center = (dy as f32 + 0.5) * scale_y - 0.5;
        let top = (center - support_y).floor().max(0.0) as usize;
        let bottom = (center + support_y).ceil().min((src_h - 1) as f32) as usize;
        let mut weights = Vec::with_capacity(bottom.saturating_sub(top) + 1);
        let mut w_sum = 0.0f32;
        for sy in top..=bottom {
            let w = lanczos3_weight((sy as f32 - center) * filter_scale_y);
            weights.push(w);
            w_sum += w;
        }
        if w_sum.abs() > 1.0e-6 {
            for w in &mut weights {
                *w /= w_sum;
            }
        }

        let dst_row = &mut out[dy * dst_w..(dy + 1) * dst_w];
        for (dx, out_px) in dst_row.iter_mut().enumerate() {
            let mut acc = 0.0f32;
            for (k, &w) in weights.iter().enumerate() {
                acc += horiz[(top + k) * dst_w + dx] * w;
            }
            *out_px = acc.round().clamp(0.0, 255.0) as u8;
        }
    }

    out
}

/// Synthesizes the `256x256` RGB (`klastos_logo_256_midnight.rgb`) *Midnight Microkernel*
/// depiction of Mochi directly from the `1024x1024` ink coverage plane:
/// 1. Flood-fills the exterior background from the border so Mochi's enclosed fur, face, and
///    sticker rim are topologically separated from the outer `#0D1117` background.
/// 2. Peels the thin outermost black wire (`<= 5.6px` Euclidean distance from exterior) so the
///    crisp white sticker margin (`#F7FBFF`) forms Mochi's outer contour.
/// 3. Computes an isotropic Euclidean (`L2`) electric-cyan (`#28C8F4`) rim aura around Mochi,
///    shades Mochi's interior with cool ice-white fur (`#EAF5FC`) and glossy dark eyes/woodcut
///    ink (`#0D1722`), composites the crisp `#F0F6FC` `klastOS` wordmark underneath, and
///    resamples `(R, G, B)` via separable Lanczos3 to `256x256`.
fn synthesize_midnight_splash_rgb(ink_1024: &[u8]) -> Vec<u8> {
    const N: usize = 1024;
    assert_eq!(ink_1024.len(), N * N);

    let tip_bottom = ((N as f32) * 0.842) as usize;
    let neck_y = ((N as f32) * 0.815) as usize;
    let cx0 = ((N as f32) * 0.42) as usize;
    let cx1 = ((N as f32) * 0.58) as usize;

    let is_wordmark = |x: usize, y: usize| -> bool {
        y >= neck_y && (y >= tip_bottom || !(cx0..=cx1).contains(&x))
    };

    // 1. Flood-fill exterior background from all 4 image edges
    let mut ext = vec![false; N * N];
    let mut q: VecDeque<(usize, usize)> = VecDeque::new();
    for i in 0..N {
        for (x, y) in [(i, 0), (i, N - 1), (0, i), (N - 1, i)] {
            let idx = y * N + x;
            if !ext[idx] {
                ext[idx] = true;
                q.push_back((x, y));
            }
        }
    }

    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && nx < N as isize && ny >= 0 && ny < N as isize {
                let (ux, uy) = (nx as usize, ny as usize);
                let ni = uy * N + ux;
                if !ext[ni] && (is_wordmark(ux, uy) || ink_1024[ni] < 110) {
                    ext[ni] = true;
                    q.push_back((ux, uy));
                }
            }
        }
    }

    // 2. Nearest-seed Euclidean (`L2`) distance inward from exterior to peel outer thin wire
    const INF: f32 = 1.0e9;
    const NEIGH8: [(isize, isize); 8] = [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ];

    let mut d2_ext = vec![INF; N * N];
    let mut seed_x = vec![0i32; N * N];
    let mut seed_y = vec![0i32; N * N];
    let mut dq: VecDeque<(usize, usize)> = VecDeque::new();

    for y in 0..N {
        let row = y * N;
        for x in 0..N {
            let idx = row + x;
            if ext[idx] {
                d2_ext[idx] = 0.0;
                let touches_inner = (x > 0 && !ext[idx - 1])
                    || (x + 1 < N && !ext[idx + 1])
                    || (y > 0 && !ext[idx - N])
                    || (y + 1 < N && !ext[idx + N]);
                if touches_inner {
                    seed_x[idx] = x as i32;
                    seed_y[idx] = y as i32;
                    dq.push_back((x, y));
                }
            }
        }
    }

    while let Some((x, y)) = dq.pop_front() {
        let idx = y * N + x;
        let (sx, sy) = (seed_x[idx], seed_y[idx]);
        for (dx, dy) in NEIGH8 {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && nx < N as isize && ny >= 0 && ny < N as isize {
                let (ux, uy) = (nx as usize, ny as usize);
                let ni = uy * N + ux;
                if !ext[ni] {
                    let ddx = (ux as i32 - sx) as f32;
                    let ddy = (uy as i32 - sy) as f32;
                    let nd2 = ddx * ddx + ddy * ddy;
                    if nd2 <= 22.0 * 22.0 && nd2 + 1.0e-4 < d2_ext[ni] {
                        d2_ext[ni] = nd2;
                        seed_x[ni] = sx;
                        seed_y[ni] = sy;
                        dq.push_back((ux, uy));
                    }
                }
            }
        }
    }

    const PEEL_R: f32 = 5.6;
    let mut inside_sticker = vec![false; N * N];
    for idx in 0..(N * N) {
        if !ext[idx] && d2_ext[idx] > PEEL_R * PEEL_R {
            inside_sticker[idx] = true;
        }
    }

    // 3. Nearest-seed Euclidean (`L2`) distance outward from `inside_sticker` for cyan aura
    const MAX_HALO: f32 = 50.0;
    let mut d2_halo = vec![INF; N * N];
    let mut hseed_x = vec![0i32; N * N];
    let mut hseed_y = vec![0i32; N * N];
    let mut hq: VecDeque<(usize, usize)> = VecDeque::new();

    for y in 0..N {
        let row = y * N;
        for x in 0..N {
            let idx = row + x;
            if inside_sticker[idx] {
                d2_halo[idx] = 0.0;
                let touches_outer = (x > 0 && !inside_sticker[idx - 1])
                    || (x + 1 < N && !inside_sticker[idx + 1])
                    || (y > 0 && !inside_sticker[idx - N])
                    || (y + 1 < N && !inside_sticker[idx + N]);
                if touches_outer {
                    hseed_x[idx] = x as i32;
                    hseed_y[idx] = y as i32;
                    hq.push_back((x, y));
                }
            }
        }
    }

    while let Some((x, y)) = hq.pop_front() {
        let idx = y * N + x;
        let (sx, sy) = (hseed_x[idx], hseed_y[idx]);
        for (dx, dy) in NEIGH8 {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && nx < N as isize && ny >= 0 && ny < N as isize {
                let (ux, uy) = (nx as usize, ny as usize);
                let ni = uy * N + ux;
                if !inside_sticker[ni] {
                    let ddx = (ux as i32 - sx) as f32;
                    let ddy = (uy as i32 - sy) as f32;
                    let nd2 = ddx * ddx + ddy * ddy;
                    if nd2 <= MAX_HALO * MAX_HALO && nd2 + 1.0e-4 < d2_halo[ni] {
                        d2_halo[ni] = nd2;
                        hseed_x[ni] = sx;
                        hseed_y[ni] = sy;
                        hq.push_back((ux, uy));
                    }
                }
            }
        }
    }

    const BG: (u32, u32, u32) = (0x0D, 0x11, 0x17);
    const FUR: (u32, u32, u32) = (0xEA, 0xF5, 0xFC);
    const RIM: (u32, u32, u32) = (0xF7, 0xFB, 0xFF);
    const INK: (u32, u32, u32) = (0x0D, 0x17, 0x22);
    const HALO: (f32, f32, f32) = (0x28 as f32, 0xC8 as f32, 0xF4 as f32);

    let mut r_1024 = vec![0u8; N * N];
    let mut g_1024 = vec![0u8; N * N];
    let mut b_1024 = vec![0u8; N * N];

    for y in 0..N {
        let row = y * N;
        for x in 0..N {
            let idx = row + x;
            if inside_sticker[idx] {
                let de = d2_ext[idx].sqrt();
                let a_ink = if de < 8.2 { 0u32 } else { ink_1024[idx] as u32 };
                let edge_cov = ((de - PEEL_R) / 1.6).clamp(0.0, 1.0);
                let base = if de < 18.0 { RIM } else { FUR };
                let inv = 255 - a_ink;

                let mut ir = ((INK.0 * a_ink + base.0 * inv) / 255) as f32;
                let mut ig = ((INK.1 * a_ink + base.1 * inv) / 255) as f32;
                let mut ib = ((INK.2 * a_ink + base.2 * inv) / 255) as f32;

                if edge_cov < 1.0 {
                    let hr = BG.0 as f32 + (HALO.0 - BG.0 as f32) * 0.74;
                    let hg = BG.1 as f32 + (HALO.1 - BG.1 as f32) * 0.74;
                    let hb = BG.2 as f32 + (HALO.2 - BG.2 as f32) * 0.74;
                    ir = ir * edge_cov + hr * (1.0 - edge_cov);
                    ig = ig * edge_cov + hg * (1.0 - edge_cov);
                    ib = ib * edge_cov + hb * (1.0 - edge_cov);
                }

                r_1024[idx] = ir.round().clamp(0.0, 255.0) as u8;
                g_1024[idx] = ig.round().clamp(0.0, 255.0) as u8;
                b_1024[idx] = ib.round().clamp(0.0, 255.0) as u8;
            } else {
                let hd2 = d2_halo[idx];
                let (mut rr, mut gg, mut bb) = if hd2 <= MAX_HALO * MAX_HALO {
                    let hd = hd2.sqrt();
                    let t = 1.0 - (hd / MAX_HALO);
                    let glow = t.powf(2.2) * 0.74;
                    (
                        (BG.0 as f32 + (HALO.0 - BG.0 as f32) * glow).round().clamp(0.0, 255.0)
                            as u32,
                        (BG.1 as f32 + (HALO.1 - BG.1 as f32) * glow).round().clamp(0.0, 255.0)
                            as u32,
                        (BG.2 as f32 + (HALO.2 - BG.2 as f32) * glow).round().clamp(0.0, 255.0)
                            as u32,
                    )
                } else {
                    BG
                };

                if is_wordmark(x, y) {
                    let wa = ink_1024[idx] as u32;
                    if wa > 0 {
                        let inv = 255 - wa;
                        rr = (0xF0 * wa + rr * inv) / 255;
                        gg = (0xF6 * wa + gg * inv) / 255;
                        bb = (0xFC * wa + bb * inv) / 255;
                    }
                }

                r_1024[idx] = rr as u8;
                g_1024[idx] = gg as u8;
                b_1024[idx] = bb as u8;
            }
        }
    }

    let r_256 = resize_lanczos3(&r_1024, N, N, 256, 256);
    let g_256 = resize_lanczos3(&g_1024, N, N, 256, 256);
    let b_256 = resize_lanczos3(&b_1024, N, N, 256, 256);

    let mut rgb_256 = Vec::with_capacity(256 * 256 * 3);
    for i in 0..(256 * 256) {
        rgb_256.push(r_256[i]);
        rgb_256.push(g_256[i]);
        rgb_256.push(b_256[i]);
    }
    rgb_256
}

fn main() {
    println!("cargo:rerun-if-changed={LOGO_REL_PATH}");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let logo_path = manifest_dir.join(LOGO_REL_PATH);
    let raw_jpeg = fs::read(&logo_path).unwrap_or_else(|e| {
        panic!(
            "failed to read official Mochi mascot logo at '{}': {e}",
            logo_path.display()
        )
    });

    let (w, h, lum) = decode_jpeg_luminance(&raw_jpeg);
    let full_mask = luminance_to_alpha(&lum);

    let ink_1024 = resize_lanczos3(&full_mask, w, h, 1024, 1024);
    let midnight_rgb_256 = synthesize_midnight_splash_rgb(&ink_1024);
    let alpha_256 = resize_lanczos3(&full_mask, w, h, 256, 256);
    let alpha_96 = resize_lanczos3(&full_mask, w, h, 96, 96);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("klastos_logo_256_midnight.rgb"), &midnight_rgb_256)
        .expect("failed to write klastos_logo_256_midnight.rgb");
    fs::write(out_dir.join("klastos_logo_256.alpha"), &alpha_256)
        .expect("failed to write klastos_logo_256.alpha");
    fs::write(out_dir.join("klastos_logo_96.alpha"), &alpha_96)
        .expect("failed to write klastos_logo_96.alpha");
}
