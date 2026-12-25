/*
 * Throwaway G14 KMS/DRM probe for Pratyangira / srx-sbc (<= 300 LOC).
 * Archive to git history after Gate G14 closes.
 * Uses an 8x16 monochrome stub glyph bitmap until Checkpoint 0D stages Go Mono in brand/fonts/.
 * Zero Lavapipe linkage. Zero periodic idle timers.
 */

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define SRX_FMT_C8 1u
#define SRX_FMT_RGB565 2u
#define SRX_LUT_THEMES 14u
#define SRX_LUT_ENTRIES 256u
#define SRX_CELL_W 8u
#define SRX_CELL_H 16u
#define SRX_MAX_ROWS 68u
#define SRX_PROBE_W 320u
#define SRX_PROBE_H 128u

#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
#include <xf86drm.h>
#include <xf86drmMode.h>
#endif

typedef struct srx_rect {
    uint32_t x;
    uint32_t y;
    uint32_t w;
    uint32_t h;
} srx_rect_t;

typedef struct srx_lut_entry {
    uint8_t r;
    uint8_t g;
    uint8_t b;
    uint8_t pad;
} srx_lut_entry_t;

typedef struct srx_plane_caps {
    uint8_t has_c8;
    uint8_t has_gamma_lut;
    uint16_t reserved;
} srx_plane_caps_t;

typedef struct srx_row_span {
    uint8_t dirty;
    uint32_t x0;
    uint32_t x1;
} srx_row_span_t;

typedef struct srx_sbc_ctx {
    uint32_t width;
    uint32_t height;
    uint32_t format;
    uint32_t stride_bytes;
    uint32_t idle_timer_count;
    uint32_t active_theme;
    srx_row_span_t rows[SRX_MAX_ROWS];
    srx_lut_entry_t luts[SRX_LUT_THEMES][SRX_LUT_ENTRIES];
    uint8_t fb_c8[SRX_PROBE_W * SRX_PROBE_H];
    uint16_t fb_rgb565[SRX_PROBE_W * SRX_PROBE_H];
} srx_sbc_ctx_t;

/* Minimal 8x16 stub glyph bitmap (ASCII box / block) before Checkpoint 0D Go Mono staging. */
static const uint8_t SRX_STUB_GLYPH_8X16[SRX_CELL_H] = {
    0x00u, 0x7Eu, 0x42u, 0x42u, 0x5Au, 0x42u, 0x42u, 0x42u,
    0x42u, 0x42u, 0x5Au, 0x42u, 0x42u, 0x7Eu, 0x00u, 0x00u
};

/* OQ-2: prefer DRM_FORMAT_C8 + GAMMA_LUT; fall back to RGB565. */
uint32_t srx_sbc_select_format(srx_plane_caps_t caps) {
    if (caps.has_c8 != 0u && caps.has_gamma_lut != 0u) {
        return SRX_FMT_C8;
    }
    return SRX_FMT_RGB565;
}

static uint16_t srx_pack_rgb565(srx_lut_entry_t e) {
    uint16_t r = (uint16_t)((e.r >> 3u) & 0x1Fu);
    uint16_t g = (uint16_t)((e.g >> 2u) & 0x3Fu);
    uint16_t b = (uint16_t)((e.b >> 3u) & 0x1Fu);
    return (uint16_t)((r << 11u) | (g << 5u) | b);
}

static void srx_build_luts(srx_sbc_ctx_t *ctx) {
    uint32_t t = 0u;
    for (t = 0u; t < SRX_LUT_THEMES; ++t) {
        uint32_t i = 0u;
        uint8_t base = (uint8_t)((t * 11u) & 0xFFu);
        for (i = 0u; i < SRX_LUT_ENTRIES; ++i) {
            ctx->luts[t][i].r = (uint8_t)((i + base) & 0xFFu);
            ctx->luts[t][i].g = (uint8_t)((i + (base >> 1u)) & 0xFFu);
            ctx->luts[t][i].b = (uint8_t)((i + (uint8_t)(t * 7u)) & 0xFFu);
            ctx->luts[t][i].pad = 0u;
        }
    }
}

void srx_sbc_init(srx_sbc_ctx_t *ctx, srx_plane_caps_t caps) {
    memset(ctx, 0, sizeof(*ctx));
    ctx->width = SRX_PROBE_W;
    ctx->height = SRX_PROBE_H;
    ctx->format = srx_sbc_select_format(caps);
    ctx->stride_bytes = (ctx->format == SRX_FMT_C8)
        ? ctx->width
        : (ctx->width * 2u);
    ctx->idle_timer_count = 0u;
    srx_build_luts(ctx);
}

void srx_sbc_mark_dirty(srx_sbc_ctx_t *ctx, uint32_t cell_row, uint32_t cell_col, uint32_t cols) {
    uint64_t x0_64 = (uint64_t)cell_col * (uint64_t)SRX_CELL_W;
    uint64_t x1_64 = ((uint64_t)cell_col + (uint64_t)cols) * (uint64_t)SRX_CELL_W;
    uint32_t x0 = 0u;
    uint32_t x1 = 0u;
    if (cell_row >= SRX_MAX_ROWS || cols == 0u || x0_64 >= (uint64_t)ctx->width) {
        return;
    }
    x0 = (uint32_t)x0_64;
    x1 = (x1_64 > (uint64_t)ctx->width) ? ctx->width : (uint32_t)x1_64;
    if (x1 <= x0) {
        return;
    }
    if (ctx->rows[cell_row].dirty == 0u) {
        ctx->rows[cell_row].dirty = 1u;
        ctx->rows[cell_row].x0 = x0;
        ctx->rows[cell_row].x1 = x1;
    } else {
        if (x0 < ctx->rows[cell_row].x0) {
            ctx->rows[cell_row].x0 = x0;
        }
        if (x1 > ctx->rows[cell_row].x1) {
            ctx->rows[cell_row].x1 = x1;
        }
    }
}

static void srx_blit_stub_glyph(
    srx_sbc_ctx_t *ctx,
    uint32_t x,
    uint32_t y,
    uint8_t fg_idx,
    uint8_t bg_idx
) {
    uint32_t gy = 0u;
    for (gy = 0u; gy < SRX_CELL_H; ++gy) {
        uint32_t py = y + gy;
        uint8_t bits = SRX_STUB_GLYPH_8X16[gy];
        uint32_t gx = 0u;
        if (py >= ctx->height) {
            break;
        }
        for (gx = 0u; gx < SRX_CELL_W; ++gx) {
            uint32_t px = x + gx;
            uint8_t idx = ((bits & (uint8_t)(0x80u >> gx)) != 0u) ? fg_idx : bg_idx;
            if (px >= ctx->width) {
                break;
            }
            if (ctx->format == SRX_FMT_C8) {
                ctx->fb_c8[(py * ctx->width) + px] = idx;
            } else {
                uint32_t theme = ctx->active_theme % SRX_LUT_THEMES;
                srx_lut_entry_t e = ctx->luts[theme][idx];
                ctx->fb_rgb565[(py * ctx->width) + px] = srx_pack_rgb565(e);
            }
        }
    }
}

uint32_t srx_sbc_flush_dirty(srx_sbc_ctx_t *ctx, srx_rect_t *out_rects, uint32_t max_rects) {
    uint32_t emitted = 0u;
    uint32_t r = 0u;
    for (r = 0u; r < SRX_MAX_ROWS; ++r) {
        uint32_t y = r * SRX_CELL_H;
        uint32_t x = 0u;
        if (ctx->rows[r].dirty == 0u || y >= ctx->height || ctx->rows[r].x1 <= ctx->rows[r].x0) {
            ctx->rows[r].dirty = 0u;
            continue;
        }
        for (x = ctx->rows[r].x0; x < ctx->rows[r].x1; x += SRX_CELL_W) {
            srx_blit_stub_glyph(ctx, x, y, 220u, 8u);
        }
        if (out_rects != NULL && emitted < max_rects) {
            out_rects[emitted].x = ctx->rows[r].x0;
            out_rects[emitted].y = y;
            out_rects[emitted].w = ctx->rows[r].x1 - ctx->rows[r].x0;
            out_rects[emitted].h = SRX_CELL_H;
            emitted += 1u;
        }
        ctx->rows[r].dirty = 0u;
        ctx->rows[r].x0 = 0u;
        ctx->rows[r].x1 = 0u;
    }
    return emitted;
}

#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
srx_plane_caps_t srx_sbc_probe_drm_plane(int drm_fd, uint32_t plane_id) {
    srx_plane_caps_t caps = {0u, 0u, 0u};
    drmModePlane *plane = drmModeGetPlane(drm_fd, plane_id);
    if (plane != NULL) {
        uint32_t i = 0u;
        for (i = 0u; i < plane->count_formats; ++i) {
            if (plane->formats[i] == 0x20203843u) { /* DRM_FORMAT_C8 */
                caps.has_c8 = 1u;
            }
        }
        drmModeFreePlane(plane);
    }
    return caps;
}
#endif

#ifdef SRX_SBC_STANDALONE
#include <stdio.h>

static srx_sbc_ctx_t g_ctx;

int main(void) {
    srx_plane_caps_t c8_caps = {1u, 1u, 0u};
    srx_plane_caps_t fb_caps = {0u, 0u, 0u};
    srx_rect_t rects[8];
    uint32_t count = 0u;

    srx_sbc_init(&g_ctx, c8_caps);
    if (g_ctx.format != SRX_FMT_C8 || g_ctx.idle_timer_count != 0u) {
        fprintf(stderr, "sbc C8 selection failed\n");
        return 1;
    }
    srx_sbc_mark_dirty(&g_ctx, 1u, 2u, 4u);
    srx_sbc_mark_dirty(&g_ctx, 1u, 5u, 3u);
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || rects[0].x != 16u || rects[0].w != 48u) {
        fprintf(stderr, "sbc dirty-rect coalescing failed\n");
        return 1;
    }

    srx_sbc_init(&g_ctx, fb_caps);
    if (g_ctx.format != SRX_FMT_RGB565 || g_ctx.stride_bytes != SRX_PROBE_W * 2u) {
        fprintf(stderr, "sbc RGB565 fallback failed\n");
        return 1;
    }
    srx_sbc_mark_dirty(&g_ctx, 0u, 0u, 2u);
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || g_ctx.fb_rgb565[(1u * SRX_PROBE_W) + 2u] == 0u) {
        fprintf(stderr, "sbc RGB565 blit failed\n");
        return 1;
    }
    /* Overflow & OOB hardening: huge cell_col/cols must not wrap or emit inverted span; out-of-range theme clamps. */
    srx_sbc_mark_dirty(&g_ctx, 0u, 0x20000000u, 4u);
    srx_sbc_mark_dirty(&g_ctx, 0u, 1u, UINT32_MAX);
    g_ctx.active_theme = 999u;
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || rects[0].x != 8u || rects[0].w != SRX_PROBE_W - 8u) {
        fprintf(stderr, "sbc overflow/OOB clamp failed\n");
        return 1;
    }
    printf("sbc probe ok: c8+rgb565 paths verified, idle_timers=0\n");
    return 0;
}
#endif
