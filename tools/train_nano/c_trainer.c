// SPDX-License-Identifier: GPL-3.0-only
// Native C99 / BLAS accelerator for `tools/train_nano/train.py` when PyTorch is not installed.
// Trains our exact Llama-style Nano-Transformer (RMSNorm + RoPE + Causal MHA + SwiGLU + Tied Embeddings)
// with analytic backpropagation, gradient norm clipping, Cosine LR decay, and AdamW.

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(__APPLE__)
#define ACCELERATE_NEW_LAPACK 1
#include <Accelerate/Accelerate.h>
#define HAS_CBLAS 1
#endif

// C = alpha * op(A) * op(B) + beta * C
static void matmul_f32(
    int trans_a, int trans_b,
    int M, int N, int K,
    float alpha,
    const float *A, int lda,
    const float *B, int ldb,
    float beta,
    float *C, int ldc
) {
#if defined(HAS_CBLAS)
    cblas_sgemm(
        CblasRowMajor,
        trans_a ? CblasTrans : CblasNoTrans,
        trans_b ? CblasTrans : CblasNoTrans,
        M, N, K,
        alpha, A, lda, B, ldb,
        beta, C, ldc
    );
#else
    for (int m = 0; m < M; ++m) {
        for (int n = 0; n < N; ++n) {
            float acc = 0.0f;
            for (int k = 0; k < K; ++k) {
                float av = trans_a ? A[k * lda + m] : A[m * lda + k];
                float bv = trans_b ? B[n * ldb + k] : B[k * ldb + n];
                acc += av * bv;
            }
            C[m * ldc + n] = alpha * acc + (beta == 0.0f ? 0.0f : beta * C[m * ldc + n]);
        }
    }
#endif
}

static uint64_t rng_next(uint64_t *state) {
    uint64_t x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    return x * 0x2545F4914F6CDD1DULL;
}

static float rng_uniform(uint64_t *state) {
    return (float)(rng_next(state) >> 40) * (1.0f / 16777216.0f);
}

static float rng_normal(uint64_t *state, float std_dev) {
    float u1 = rng_uniform(state);
    if (u1 < 1e-7f) u1 = 1e-7f;
    float u2 = rng_uniform(state);
    return std_dev * sqrtf(-2.0f * logf(u1)) * cosf(6.283185307f * u2);
}

static void rmsnorm_fwd(
    float *out, float *inv_rms_out,
    const float *x, const float *w,
    int T, int D
) {
    for (int t = 0; t < T; ++t) {
        const float *xt = x + t * D;
        float *yt = out + t * D;
        float ss = 0.0f;
        for (int i = 0; i < D; ++i) ss += xt[i] * xt[i];
        float r = 1.0f / sqrtf(ss / (float)D + 1e-5f);
        inv_rms_out[t] = r;
        for (int i = 0; i < D; ++i) yt[i] = w[i] * (xt[i] * r);
    }
}

// Accumulates into `dx` (+=) and `dw` (+=).
static void rmsnorm_bwd_accum(
    float *dx, float *dw,
    const float *dy, const float *x,
    const float *w, const float *inv_rms,
    int T, int D
) {
    float inv_d = 1.0f / (float)D;
    for (int t = 0; t < T; ++t) {
        const float *dyt = dy + t * D;
        const float *xt = x + t * D;
        float *dxt = dx + t * D;
        float r = inv_rms[t];
        float c = 0.0f;
        for (int i = 0; i < D; ++i) {
            float xr = xt[i] * r;
            dw[i] += dyt[i] * xr;
            c += (dyt[i] * w[i]) * xr;
        }
        c *= inv_d;
        for (int i = 0; i < D; ++i) {
            float xr = xt[i] * r;
            float ui = dyt[i] * w[i];
            dxt[i] += r * (ui - xr * c);
        }
    }
}

static void rope_apply(
    float *vec, const float *cos_tbl, const float *sin_tbl,
    int T, int n_heads, int head_dim, int inverse
) {
    int half = head_dim / 2;
    int D = n_heads * head_dim;
    float s_sign = inverse ? -1.0f : 1.0f;
    for (int t = 0; t < T; ++t) {
        const float *ct = cos_tbl + t * half;
        const float *st = sin_tbl + t * half;
        for (int h = 0; h < n_heads; ++h) {
            float *vh = vec + t * D + h * head_dim;
            for (int p = 0; p < half; ++p) {
                float v0 = vh[2 * p];
                float v1 = vh[2 * p + 1];
                float c = ct[p];
                float s = s_sign * st[p];
                vh[2 * p]     = v0 * c - v1 * s;
                vh[2 * p + 1] = v0 * s + v1 * c;
            }
        }
    }
}

typedef struct {
    int V, D, H, L, NH, S;
    size_t total_params;
    float *params;
    float *grads;
    float *adam_m;
    float *adam_v;
    uint8_t *decay_mask;

    // Pointers into `params` / `grads` (exact `.klastai` serialization order!)
    float **rms_att, **rms_ffn;
    float *rms_final;
    float *tok_emb;
    float **wq, **wk, **wv, **wo, **w1, **w2, **w3;

    float **d_rms_att, **d_rms_ffn;
    float *d_rms_final;
    float *d_tok_emb;
    float **d_wq, **d_wk, **d_wv, **d_wo, **d_w1, **d_w2, **d_w3;
} ModelBuffers;

static void bind_layout(ModelBuffers *mb) {
    int V = mb->V, D = mb->D, H = mb->H, L = mb->L;
    size_t rms_cnt = (size_t)(2 * L + 1) * (size_t)D;
    size_t emb_cnt = (size_t)V * (size_t)D;
    size_t layer_q_cnt = 4 * (size_t)D * (size_t)D + 3 * (size_t)H * (size_t)D;
    mb->total_params = rms_cnt + emb_cnt + (size_t)L * layer_q_cnt;

    mb->params = (float *)calloc(mb->total_params, sizeof(float));
    mb->grads  = (float *)calloc(mb->total_params, sizeof(float));
    mb->adam_m = (float *)calloc(mb->total_params, sizeof(float));
    mb->adam_v = (float *)calloc(mb->total_params, sizeof(float));
    mb->decay_mask = (uint8_t *)calloc(mb->total_params, sizeof(uint8_t));

    mb->rms_att = (float **)malloc(L * sizeof(float *));
    mb->rms_ffn = (float **)malloc(L * sizeof(float *));
    mb->wq = (float **)malloc(L * sizeof(float *));
    mb->wk = (float **)malloc(L * sizeof(float *));
    mb->wv = (float **)malloc(L * sizeof(float *));
    mb->wo = (float **)malloc(L * sizeof(float *));
    mb->w1 = (float **)malloc(L * sizeof(float *));
    mb->w2 = (float **)malloc(L * sizeof(float *));
    mb->w3 = (float **)malloc(L * sizeof(float *));

    mb->d_rms_att = (float **)malloc(L * sizeof(float *));
    mb->d_rms_ffn = (float **)malloc(L * sizeof(float *));
    mb->d_wq = (float **)malloc(L * sizeof(float *));
    mb->d_wk = (float **)malloc(L * sizeof(float *));
    mb->d_wv = (float **)malloc(L * sizeof(float *));
    mb->d_wo = (float **)malloc(L * sizeof(float *));
    mb->d_w1 = (float **)malloc(L * sizeof(float *));
    mb->d_w2 = (float **)malloc(L * sizeof(float *));
    mb->d_w3 = (float **)malloc(L * sizeof(float *));

    size_t cur = 0;
    for (int l = 0; l < L; ++l) {
        mb->rms_att[l] = mb->params + cur; mb->d_rms_att[l] = mb->grads + cur; cur += D;
        mb->rms_ffn[l] = mb->params + cur; mb->d_rms_ffn[l] = mb->grads + cur; cur += D;
    }
    mb->rms_final = mb->params + cur; mb->d_rms_final = mb->grads + cur; cur += D;

    // Matrix weights get weight decay = 1 (RMSNorm gains keep decay = 0)
    size_t mat_start = cur;
    mb->tok_emb = mb->params + cur; mb->d_tok_emb = mb->grads + cur; cur += emb_cnt;
    for (int l = 0; l < L; ++l) {
        mb->wq[l] = mb->params + cur; mb->d_wq[l] = mb->grads + cur; cur += (size_t)D * D;
        mb->wk[l] = mb->params + cur; mb->d_wk[l] = mb->grads + cur; cur += (size_t)D * D;
        mb->wv[l] = mb->params + cur; mb->d_wv[l] = mb->grads + cur; cur += (size_t)D * D;
        mb->wo[l] = mb->params + cur; mb->d_wo[l] = mb->grads + cur; cur += (size_t)D * D;
        mb->w1[l] = mb->params + cur; mb->d_w1[l] = mb->grads + cur; cur += (size_t)H * D;
        mb->w2[l] = mb->params + cur; mb->d_w2[l] = mb->grads + cur; cur += (size_t)D * H;
        mb->w3[l] = mb->params + cur; mb->d_w3[l] = mb->grads + cur; cur += (size_t)H * D;
    }
    for (size_t i = mat_start; i < mb->total_params; ++i) {
        mb->decay_mask[i] = 1;
    }
}

int main(int argc, char **argv) {
    if (argc < 12) {
        fprintf(stderr, "usage: c_trainer <tokens.bin> <out_weights.bin> <V> <D> <H> <L> <NH> <S> <steps> <batch> <lr> [seed]\n");
        return 1;
    }

    const char *tokens_path = argv[1];
    const char *out_path    = argv[2];
    int V     = atoi(argv[3]);
    int D     = atoi(argv[4]);
    int H     = atoi(argv[5]);
    int L     = atoi(argv[6]);
    int NH    = atoi(argv[7]);
    int S     = atoi(argv[8]);
    int steps = atoi(argv[9]);
    int batch = atoi(argv[10]);
    float max_lr = (float)atof(argv[11]);
    uint64_t rng = (argc >= 13) ? (uint64_t)strtoull(argv[12], NULL, 10) : 20260401ULL;

    FILE *tf = fopen(tokens_path, "rb");
    if (!tf) { perror("fopen tokens"); return 1; }
    fseek(tf, 0, SEEK_END);
    long fbytes = ftell(tf);
    fseek(tf, 0, SEEK_SET);
    size_t n_tokens = (size_t)(fbytes / (long)sizeof(uint16_t));
    if (n_tokens < (size_t)(S + 2)) {
        fprintf(stderr, "dataset too short (%zu tokens) for seq_len=%d\n", n_tokens, S);
        fclose(tf);
        return 1;
    }
    uint16_t *corpus = (uint16_t *)malloc(n_tokens * sizeof(uint16_t));
    if (fread(corpus, sizeof(uint16_t), n_tokens, tf) != n_tokens) {
        fprintf(stderr, "failed reading token stream\n");
        fclose(tf);
        return 1;
    }
    fclose(tf);

    ModelBuffers mb;
    memset(&mb, 0, sizeof(mb));
    mb.V = V; mb.D = D; mb.H = H; mb.L = L; mb.NH = NH; mb.S = S;
    bind_layout(&mb);

    // Initialize RMSNorm gains to 1.0 and matrices with Xavier/GPT-2 residual scaling.
    size_t rms_total = (size_t)(2 * L + 1) * (size_t)D;
    for (size_t i = 0; i < rms_total; ++i) mb.params[i] = 1.0f;

    float std_base = 1.0f / sqrtf((float)D);
    float std_res  = std_base / sqrtf(2.0f * (float)L);
    for (size_t i = 0; i < (size_t)V * D; ++i) mb.tok_emb[i] = rng_normal(&rng, std_base);
    for (int l = 0; l < L; ++l) {
        for (int i = 0; i < D * D; ++i) mb.wq[l][i] = rng_normal(&rng, std_base);
        for (int i = 0; i < D * D; ++i) mb.wk[l][i] = rng_normal(&rng, std_base);
        for (int i = 0; i < D * D; ++i) mb.wv[l][i] = rng_normal(&rng, std_base);
        for (int i = 0; i < D * D; ++i) mb.wo[l][i] = rng_normal(&rng, std_res);
        for (int i = 0; i < H * D; ++i) mb.w1[l][i] = rng_normal(&rng, std_base);
        for (int i = 0; i < D * H; ++i) mb.w2[l][i] = rng_normal(&rng, std_res);
        for (int i = 0; i < H * D; ++i) mb.w3[l][i] = rng_normal(&rng, std_base);
    }

    int head_dim = D / NH;
    int half_hd  = head_dim / 2;
    float *cos_tbl = (float *)malloc((size_t)S * half_hd * sizeof(float));
    float *sin_tbl = (float *)malloc((size_t)S * half_hd * sizeof(float));
    for (int pos = 0; pos < S; ++pos) {
        for (int p = 0; p < half_hd; ++p) {
            float freq = powf(10000.0f, -(float)(2 * p) / (float)head_dim);
            float ang  = (float)pos * freq;
            cos_tbl[pos * half_hd + p] = cosf(ang);
            sin_tbl[pos * half_hd + p] = sinf(ang);
        }
    }

    // Saved forward activations for one sequence of length S
    float *x_act       = (float *)malloc((size_t)(L + 1) * S * D * sizeof(float));
    float *xn_att      = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *inv_rms_att = (float *)malloc((size_t)L * S * sizeof(float));
    float *q_rot       = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *k_rot       = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *v_act       = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *probs       = (float *)calloc((size_t)L * NH * S * S, sizeof(float));
    float *att_out     = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *x_mid       = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *xn_ffn      = (float *)malloc((size_t)L * S * D * sizeof(float));
    float *inv_rms_ffn = (float *)malloc((size_t)L * S * sizeof(float));
    float *g1_act      = (float *)malloc((size_t)L * S * H * sizeof(float));
    float *u3_act      = (float *)malloc((size_t)L * S * H * sizeof(float));
    float *h_swiglu    = (float *)malloc((size_t)L * S * H * sizeof(float));
    float *x_final_n   = (float *)malloc((size_t)S * D * sizeof(float));
    float *inv_rms_fin = (float *)malloc((size_t)S * sizeof(float));
    float *logits      = (float *)malloc((size_t)S * V * sizeof(float));

    // Backward scratch buffers
    float *dx       = (float *)malloc((size_t)S * D * sizeof(float));
    float *dx_mid   = (float *)malloc((size_t)S * D * sizeof(float));
    float *dxn      = (float *)malloc((size_t)S * D * sizeof(float));
    float *dh       = (float *)malloc((size_t)S * H * sizeof(float));
    float *dg1      = (float *)malloc((size_t)S * H * sizeof(float));
    float *du3      = (float *)malloc((size_t)S * H * sizeof(float));
    float *datt     = (float *)malloc((size_t)S * D * sizeof(float));
    float *dq       = (float *)malloc((size_t)S * D * sizeof(float));
    float *dk       = (float *)malloc((size_t)S * D * sizeof(float));
    float *dv       = (float *)malloc((size_t)S * D * sizeof(float));
    float *dprob    = (float *)malloc((size_t)S * sizeof(float));
    float *tmp_proj = (float *)malloc((size_t)S * D * sizeof(float));

    float inv_sqrt_hd = 1.0f / sqrtf((float)head_dim);
    size_t max_start = n_tokens - (size_t)S - 1;

    // Collect paragraph/line start offsets (positions right after '\n' = token 0, plus offset 0)
    // so 50% of training windows start cleanly at prompt-like line/story beginnings (`pos = 0`)!
    size_t *line_starts = (size_t *)malloc((max_start + 1) * sizeof(size_t));
    size_t n_line_starts = 0;
    line_starts[n_line_starts++] = 0;
    for (size_t idx = 1; idx <= max_start; ++idx) {
        if (corpus[idx - 1] == 0 && corpus[idx] != 0) {
            line_starts[n_line_starts++] = idx;
        }
    }

    for (int step = 1; step <= steps; ++step) {
        memset(mb.grads, 0, mb.total_params * sizeof(float));
        float step_loss = 0.0f;
        float inv_bt = 1.0f / (float)(batch * S);

        for (int b = 0; b < batch; ++b) {
            size_t start;
            if (n_line_starts > 0 && (b % 2 == 0)) {
                start = line_starts[rng_next(&rng) % n_line_starts];
            } else {
                start = (size_t)(rng_next(&rng) % (max_start + 1));
            }
            const uint16_t *toks = corpus + start;
            const uint16_t *tgts = corpus + start + 1;

            // 1. Embed tokens `0..S`
            for (int t = 0; t < S; ++t) {
                memcpy(x_act + t * D, mb.tok_emb + (size_t)toks[t] * D, (size_t)D * sizeof(float));
            }

            // 2. Forward through L layers
            for (int l = 0; l < L; ++l) {
                const float *xin = x_act + (size_t)l * S * D;
                float *xout      = x_act + (size_t)(l + 1) * S * D;
                float *xna       = xn_att + (size_t)l * S * D;
                float *ql        = q_rot + (size_t)l * S * D;
                float *kl        = k_rot + (size_t)l * S * D;
                float *vl        = v_act + (size_t)l * S * D;
                float *ao        = att_out + (size_t)l * S * D;
                float *xm        = x_mid + (size_t)l * S * D;
                float *xnf       = xn_ffn + (size_t)l * S * D;
                float *g1        = g1_act + (size_t)l * S * H;
                float *u3        = u3_act + (size_t)l * S * H;
                float *hs        = h_swiglu + (size_t)l * S * H;

                rmsnorm_fwd(xna, inv_rms_att + (size_t)l * S, xin, mb.rms_att[l], S, D);
                matmul_f32(0, 1, S, D, D, 1.0f, xna, D, mb.wq[l], D, 0.0f, ql, D);
                matmul_f32(0, 1, S, D, D, 1.0f, xna, D, mb.wk[l], D, 0.0f, kl, D);
                matmul_f32(0, 1, S, D, D, 1.0f, xna, D, mb.wv[l], D, 0.0f, vl, D);

                rope_apply(ql, cos_tbl, sin_tbl, S, NH, head_dim, 0);
                rope_apply(kl, cos_tbl, sin_tbl, S, NH, head_dim, 0);

                memset(ao, 0, (size_t)S * D * sizeof(float));
                for (int h = 0; h < NH; ++h) {
                    int hoff = h * head_dim;
                    float *plh = probs + ((size_t)l * NH + h) * S * S;
                    for (int t = 0; t < S; ++t) {
                        const float *qt = ql + t * D + hoff;
                        float *pt = plh + t * S;
                        float max_sc = -1e30f;
                        for (int s = 0; s <= t; ++s) {
                            const float *ks = kl + s * D + hoff;
                            float dot = 0.0f;
                            for (int i = 0; i < head_dim; ++i) dot += qt[i] * ks[i];
                            float sc = dot * inv_sqrt_hd;
                            pt[s] = sc;
                            if (sc > max_sc) max_sc = sc;
                        }
                        float sum_e = 0.0f;
                        for (int s = 0; s <= t; ++s) {
                            float e = expf(pt[s] - max_sc);
                            pt[s] = e;
                            sum_e += e;
                        }
                        float inv_se = 1.0f / sum_e;
                        float *aot = ao + t * D + hoff;
                        for (int s = 0; s <= t; ++s) {
                            float w_ts = pt[s] * inv_se;
                            pt[s] = w_ts;
                            const float *vs = vl + s * D + hoff;
                            for (int i = 0; i < head_dim; ++i) aot[i] += w_ts * vs[i];
                        }
                    }
                }

                matmul_f32(0, 1, S, D, D, 1.0f, ao, D, mb.wo[l], D, 0.0f, tmp_proj, D);
                for (int i = 0; i < S * D; ++i) xm[i] = xin[i] + tmp_proj[i];

                rmsnorm_fwd(xnf, inv_rms_ffn + (size_t)l * S, xm, mb.rms_ffn[l], S, D);
                matmul_f32(0, 1, S, H, D, 1.0f, xnf, D, mb.w1[l], D, 0.0f, g1, H);
                matmul_f32(0, 1, S, H, D, 1.0f, xnf, D, mb.w3[l], D, 0.0f, u3, H);
                for (int i = 0; i < S * H; ++i) {
                    float sig = 1.0f / (1.0f + expf(-g1[i]));
                    hs[i] = (g1[i] * sig) * u3[i];
                }
                matmul_f32(0, 1, S, D, H, 1.0f, hs, H, mb.w2[l], H, 0.0f, tmp_proj, D);
                for (int i = 0; i < S * D; ++i) xout[i] = xm[i] + tmp_proj[i];
            }

            // 3. Final RMSNorm + Tied Output Classifier + Cross-Entropy Loss
            rmsnorm_fwd(x_final_n, inv_rms_fin, x_act + (size_t)L * S * D, mb.rms_final, S, D);
            matmul_f32(0, 1, S, V, D, 1.0f, x_final_n, D, mb.tok_emb, D, 0.0f, logits, V);

            for (int t = 0; t < S; ++t) {
                float *lt = logits + t * V;
                float max_l = lt[0];
                for (int v = 1; v < V; ++v) if (lt[v] > max_l) max_l = lt[v];
                float sum_e = 0.0f;
                for (int v = 0; v < V; ++v) {
                    lt[v] = expf(lt[v] - max_l);
                    sum_e += lt[v];
                }
                float inv_se = 1.0f / sum_e;
                int target = (int)tgts[t];
                float p_tgt = lt[target] * inv_se;
                if (p_tgt < 1e-12f) p_tgt = 1e-12f;
                step_loss += -logf(p_tgt) * inv_bt;

                for (int v = 0; v < V; ++v) {
                    float p = lt[v] * inv_se;
                    lt[v] = (p - (v == target ? 1.0f : 0.0f)) * inv_bt;
                }
            }

            // 4. Backward through Tied Classifier & Final RMSNorm (`logits` now holds `dlogits`)
            matmul_f32(1, 0, V, D, S, 1.0f, logits, V, x_final_n, D, 1.0f, mb.d_tok_emb, D);
            matmul_f32(0, 0, S, D, V, 1.0f, logits, V, mb.tok_emb, D, 0.0f, dxn, D);
            memset(dx, 0, (size_t)S * D * sizeof(float));
            rmsnorm_bwd_accum(dx, mb.d_rms_final, dxn, x_act + (size_t)L * S * D, mb.rms_final, inv_rms_fin, S, D);

            // 5. Backward through L layers
            for (int l = L - 1; l >= 0; --l) {
                const float *xin = x_act + (size_t)l * S * D;
                const float *xna = xn_att + (size_t)l * S * D;
                const float *ql  = q_rot + (size_t)l * S * D;
                const float *kl  = k_rot + (size_t)l * S * D;
                const float *vl  = v_act + (size_t)l * S * D;
                const float *ao  = att_out + (size_t)l * S * D;
                const float *xm  = x_mid + (size_t)l * S * D;
                const float *xnf = xn_ffn + (size_t)l * S * D;
                const float *g1  = g1_act + (size_t)l * S * H;
                const float *u3  = u3_act + (size_t)l * S * H;
                const float *hs  = h_swiglu + (size_t)l * S * H;

                // SwiGLU FFN backward
                memcpy(dx_mid, dx, (size_t)S * D * sizeof(float));
                matmul_f32(1, 0, D, H, S, 1.0f, dx, D, hs, H, 1.0f, mb.d_w2[l], H);
                matmul_f32(0, 0, S, H, D, 1.0f, dx, D, mb.w2[l], H, 0.0f, dh, H);

                for (int i = 0; i < S * H; ++i) {
                    float sig = 1.0f / (1.0f + expf(-g1[i]));
                    float silu_g = g1[i] * sig;
                    float dsilu  = sig * (1.0f + g1[i] * (1.0f - sig));
                    du3[i] = dh[i] * silu_g;
                    dg1[i] = dh[i] * u3[i] * dsilu;
                }
                matmul_f32(1, 0, H, D, S, 1.0f, dg1, H, xnf, D, 1.0f, mb.d_w1[l], D);
                matmul_f32(1, 0, H, D, S, 1.0f, du3, H, xnf, D, 1.0f, mb.d_w3[l], D);
                matmul_f32(0, 0, S, D, H, 1.0f, dg1, H, mb.w1[l], D, 0.0f, dxn, D);
                matmul_f32(0, 0, S, D, H, 1.0f, du3, H, mb.w3[l], D, 1.0f, dxn, D);
                rmsnorm_bwd_accum(dx_mid, mb.d_rms_ffn[l], dxn, xm, mb.rms_ffn[l], inv_rms_ffn + (size_t)l * S, S, D);

                // Multi-Head Causal Self-Attention backward
                memcpy(dx, dx_mid, (size_t)S * D * sizeof(float));
                matmul_f32(1, 0, D, D, S, 1.0f, dx_mid, D, ao, D, 1.0f, mb.d_wo[l], D);
                matmul_f32(0, 0, S, D, D, 1.0f, dx_mid, D, mb.wo[l], D, 0.0f, datt, D);

                memset(dq, 0, (size_t)S * D * sizeof(float));
                memset(dk, 0, (size_t)S * D * sizeof(float));
                memset(dv, 0, (size_t)S * D * sizeof(float));

                for (int h = 0; h < NH; ++h) {
                    int hoff = h * head_dim;
                    const float *plh = probs + ((size_t)l * NH + h) * S * S;
                    for (int t = 0; t < S; ++t) {
                        const float *pt  = plh + t * S;
                        const float *dat = datt + t * D + hoff;
                        const float *qt  = ql + t * D + hoff;
                        float *dqt       = dq + t * D + hoff;

                        float sum_p_dp = 0.0f;
                        for (int s = 0; s <= t; ++s) {
                            const float *vs = vl + s * D + hoff;
                            float *dvs      = dv + s * D + hoff;
                            float dp = 0.0f;
                            float p_ts = pt[s];
                            for (int i = 0; i < head_dim; ++i) {
                                dp += dat[i] * vs[i];
                                dvs[i] += p_ts * dat[i];
                            }
                            dprob[s] = dp;
                            sum_p_dp += p_ts * dp;
                        }

                        for (int s = 0; s <= t; ++s) {
                            float dsc = pt[s] * (dprob[s] - sum_p_dp) * inv_sqrt_hd;
                            const float *ks = kl + s * D + hoff;
                            float *dks      = dk + s * D + hoff;
                            for (int i = 0; i < head_dim; ++i) {
                                dqt[i] += dsc * ks[i];
                                dks[i] += dsc * qt[i];
                            }
                        }
                    }
                }

                rope_apply(dq, cos_tbl, sin_tbl, S, NH, head_dim, 1);
                rope_apply(dk, cos_tbl, sin_tbl, S, NH, head_dim, 1);

                matmul_f32(1, 0, D, D, S, 1.0f, dq, D, xna, D, 1.0f, mb.d_wq[l], D);
                matmul_f32(1, 0, D, D, S, 1.0f, dk, D, xna, D, 1.0f, mb.d_wk[l], D);
                matmul_f32(1, 0, D, D, S, 1.0f, dv, D, xna, D, 1.0f, mb.d_wv[l], D);

                matmul_f32(0, 0, S, D, D, 1.0f, dq, D, mb.wq[l], D, 0.0f, dxn, D);
                matmul_f32(0, 0, S, D, D, 1.0f, dk, D, mb.wk[l], D, 1.0f, dxn, D);
                matmul_f32(0, 0, S, D, D, 1.0f, dv, D, mb.wv[l], D, 1.0f, dxn, D);

                rmsnorm_bwd_accum(dx, mb.d_rms_att[l], dxn, xin, mb.rms_att[l], inv_rms_att + (size_t)l * S, S, D);
            }

            // 6. Input Embedding backward
            for (int t = 0; t < S; ++t) {
                float *de = mb.d_tok_emb + (size_t)toks[t] * D;
                const float *dxt = dx + t * D;
                for (int i = 0; i < D; ++i) de[i] += dxt[i];
            }
        }

        // Global L2 gradient clipping at 1.0
        double gnorm_sq = 0.0;
        for (size_t i = 0; i < mb.total_params; ++i) {
            double g = (double)mb.grads[i];
            gnorm_sq += g * g;
        }
        float gnorm = (float)sqrt(gnorm_sq);
        float gscale = (gnorm > 1.0f) ? (1.0f / gnorm) : 1.0f;

        // Cosine learning-rate schedule with 5% linear warmup
        int warmup = steps / 20;
        if (warmup < 10) warmup = 10;
        float lr = max_lr;
        if (step < warmup) {
            lr = max_lr * ((float)step / (float)warmup);
        } else if (steps > warmup) {
            float prog = (float)(step - warmup) / (float)(steps - warmup);
            lr = (0.1f * max_lr) + 0.45f * max_lr * (1.0f + cosf(3.14159265f * prog));
        }

        // AdamW parameter update (beta1=0.9, beta2=0.98, eps=1e-8, wd=0.01)
        const float b1 = 0.9f, b2 = 0.98f, eps = 1e-8f, wd = 0.01f;
        float bc1 = 1.0f - powf(b1, (float)step);
        float bc2 = 1.0f - powf(b2, (float)step);
        for (size_t i = 0; i < mb.total_params; ++i) {
            float g = mb.grads[i] * gscale;
            float m = b1 * mb.adam_m[i] + (1.0f - b1) * g;
            float v = b2 * mb.adam_v[i] + (1.0f - b2) * (g * g);
            mb.adam_m[i] = m;
            mb.adam_v[i] = v;
            float m_hat = m / bc1;
            float v_hat = v / bc2;
            float p = mb.params[i];
            if (mb.decay_mask[i]) {
                p -= lr * wd * p;
            }
            p -= lr * (m_hat / (sqrtf(v_hat) + eps));
            mb.params[i] = p;
        }

        if (step == 1 || step % 100 == 0 || step == steps) {
            printf("  [step %4d/%4d] loss = %.4f | lr = %.5f | grad_norm = %.3f\n",
                   step, steps, step_loss, lr, gnorm);
            fflush(stdout);
        }
    }

    FILE *of = fopen(out_path, "wb");
    if (!of) { perror("fopen out_weights"); return 1; }
    if (fwrite(mb.params, sizeof(float), mb.total_params, of) != mb.total_params) {
        fprintf(stderr, "failed writing trained FP32 parameters\n");
        fclose(of);
        return 1;
    }
    fclose(of);
    return 0;
}
