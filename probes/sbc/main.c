/*
 * Throwaway G14 KMS/DRM probe for Pratyangira / srx-sbc (<= 300 LOC).
 * Archive to git history after Gate G14 closes.
 * Uses an 8x16 monochrome stub glyph bitmap until Checkpoint 0D stages Go Mono in brand/fonts/.
 * Zero Lavapipe linkage. Zero periodic idle timers.
 */

#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
#define _POSIX_C_SOURCE 200809L
#endif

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
#include <fcntl.h>
#include <unistd.h>
#include <xf86drm.h>
#include <xf86drmMode.h>
#endif

typedef struct srx_rect { uint32_t x, y, w, h; } srx_rect_t;
typedef struct srx_lut_entry { uint8_t r, g, b, pad; } srx_lut_entry_t;
typedef struct srx_plane_caps { uint8_t has_c8, has_gamma_lut; uint16_t reserved; } srx_plane_caps_t;
typedef struct srx_row_span { uint8_t dirty; uint32_t x0, x1; } srx_row_span_t;

typedef struct srx_sbc_ctx {
    uint32_t width, height, format, stride_bytes, idle_timer_count, active_theme;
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
    return (caps.has_c8 != 0u && caps.has_gamma_lut != 0u) ? SRX_FMT_C8 : SRX_FMT_RGB565;
}

static uint16_t srx_pack_rgb565(srx_lut_entry_t e) {
    uint16_t r = (uint16_t)((e.r >> 3u) & 0x1Fu);
    uint16_t g = (uint16_t)((e.g >> 2u) & 0x3Fu);
    uint16_t b = (uint16_t)((e.b >> 3u) & 0x1Fu);
    return (uint16_t)((r << 11u) | (g << 5u) | b);
}

static void srx_build_luts(srx_sbc_ctx_t *ctx) {
    uint32_t t, i;
    for (t = 0u; t < SRX_LUT_THEMES; ++t) {
        uint8_t base = (uint8_t)((t * 11u) & 0xFFu);
        for (i = 0u; i < SRX_LUT_ENTRIES; ++i) {
            ctx->luts[t][i] = (srx_lut_entry_t){
                (uint8_t)((i + base) & 0xFFu), (uint8_t)((i + (base >> 1u)) & 0xFFu),
                (uint8_t)((i + (uint8_t)(t * 7u)) & 0xFFu), 0u
            };
        }
    }
}

void srx_sbc_init(srx_sbc_ctx_t *ctx, srx_plane_caps_t caps) {
    memset(ctx, 0, sizeof(*ctx));
    ctx->width = SRX_PROBE_W;
    ctx->height = SRX_PROBE_H;
    ctx->format = srx_sbc_select_format(caps);
    ctx->stride_bytes = (ctx->format == SRX_FMT_C8) ? ctx->width : (ctx->width * 2u);
    ctx->idle_timer_count = 0u;
    srx_build_luts(ctx);
}

void srx_sbc_mark_dirty(srx_sbc_ctx_t *ctx, uint32_t cell_row, uint32_t cell_col, uint32_t cols) {
    uint64_t x0_64 = (uint64_t)cell_col * (uint64_t)SRX_CELL_W;
    uint64_t x1_64 = ((uint64_t)cell_col + (uint64_t)cols) * (uint64_t)SRX_CELL_W;
    uint32_t x0, x1;
    if (cell_row >= SRX_MAX_ROWS || cols == 0u || x0_64 >= (uint64_t)ctx->width) return;
    x0 = (uint32_t)x0_64;
    x1 = (x1_64 > (uint64_t)ctx->width) ? ctx->width : (uint32_t)x1_64;
    if (x1 <= x0) return;
    if (ctx->rows[cell_row].dirty == 0u) {
        ctx->rows[cell_row].dirty = 1u;
        ctx->rows[cell_row].x0 = x0;
        ctx->rows[cell_row].x1 = x1;
    } else {
        if (x0 < ctx->rows[cell_row].x0) ctx->rows[cell_row].x0 = x0;
        if (x1 > ctx->rows[cell_row].x1) ctx->rows[cell_row].x1 = x1;
    }
}

static void srx_blit_stub_glyph(srx_sbc_ctx_t *ctx, uint32_t x, uint32_t y, uint8_t fg_idx, uint8_t bg_idx) {
    uint32_t gy;
    for (gy = 0u; gy < SRX_CELL_H; ++gy) {
        uint32_t py = y + gy;
        uint8_t bits = SRX_STUB_GLYPH_8X16[gy];
        uint32_t gx;
        if (py >= ctx->height) break;
        for (gx = 0u; gx < SRX_CELL_W; ++gx) {
            uint32_t px = x + gx;
            uint8_t idx = ((bits & (uint8_t)(0x80u >> gx)) != 0u) ? fg_idx : bg_idx;
            if (px >= ctx->width) break;
            if (ctx->format == SRX_FMT_C8) {
                ctx->fb_c8[(py * ctx->width) + px] = idx;
            } else {
                uint32_t theme = ctx->active_theme % SRX_LUT_THEMES;
                ctx->fb_rgb565[(py * ctx->width) + px] = srx_pack_rgb565(ctx->luts[theme][idx]);
            }
        }
    }
}

uint32_t srx_sbc_flush_dirty(srx_sbc_ctx_t *ctx, srx_rect_t *out_rects, uint32_t max_rects) {
    uint32_t emitted = 0u, r;
    for (r = 0u; r < SRX_MAX_ROWS; ++r) {
        uint32_t y = r * SRX_CELL_H, x;
        if (ctx->rows[r].dirty == 0u || y >= ctx->height || ctx->rows[r].x1 <= ctx->rows[r].x0) {
            ctx->rows[r].dirty = 0u;
            continue;
        }
        for (x = ctx->rows[r].x0; x < ctx->rows[r].x1; x += SRX_CELL_W) {
            srx_blit_stub_glyph(ctx, x, y, 220u, 8u);
        }
        if (out_rects != NULL && emitted < max_rects) {
            out_rects[emitted++] = (srx_rect_t){
                ctx->rows[r].x0, y, ctx->rows[r].x1 - ctx->rows[r].x0, SRX_CELL_H
            };
        }
        ctx->rows[r] = (srx_row_span_t){0u, 0u, 0u};
    }
    return emitted;
}

#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
static uint8_t srx_crtc_has_gamma_lut(int drm_fd, uint32_t crtc_id) {
    drmModeObjectProperties *props = drmModeObjectGetProperties(drm_fd, crtc_id, DRM_MODE_OBJECT_CRTC);
    uint8_t found = 0u;
    if (props == NULL) return 0u;
    for (uint32_t j = 0u; j < props->count_props && found == 0u; ++j) {
        drmModePropertyRes *prop = drmModeGetProperty(drm_fd, props->props[j]);
        if (prop != NULL) {
            if (strcmp(prop->name, "GAMMA_LUT") == 0) found = 1u;
            drmModeFreeProperty(prop);
        }
    }
    drmModeFreeObjectProperties(props);
    return found;
}
static uint8_t srx_plane_gamma_lut(int drm_fd, const drmModePlane *p, const drmModeRes *res) {
    if (p->crtc_id != 0u) return srx_crtc_has_gamma_lut(drm_fd, p->crtc_id);
    if (p->possible_crtcs == 0u || res == NULL) return 0u;
    for (int c = 0; c < res->count_crtcs && c < 32; ++c) {
        if ((p->possible_crtcs & (1u << (uint32_t)c)) != 0u && srx_crtc_has_gamma_lut(drm_fd, res->crtcs[c]) != 0u) return 1u;
    }
    return 0u;
}
srx_plane_caps_t srx_sbc_probe_drm_plane(int drm_fd, uint32_t plane_id) {
    srx_plane_caps_t caps = {0u, 0u, 0u};
    drmModePlane *plane = drmModeGetPlane(drm_fd, plane_id);
    if (plane == NULL) return caps;
    for (uint32_t i = 0u; i < plane->count_formats; ++i) {
        if (plane->formats[i] == 0x20203843u) caps.has_c8 = 1u; /* DRM_FORMAT_C8 */
    }
    drmModeRes *res = (plane->crtc_id == 0u && plane->possible_crtcs != 0u) ? drmModeGetResources(drm_fd) : NULL;
    caps.has_gamma_lut = srx_plane_gamma_lut(drm_fd, plane, res);
    if (res != NULL) drmModeFreeResources(res);
    drmModeFreePlane(plane);
    return caps;
}
static int srx_probe_drm_card(const char *dev, srx_plane_caps_t *out_caps) {
    srx_plane_caps_t caps = {0u, 0u, 0u};
    int fd = open(dev, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return -1;
    (void)drmSetClientCap(fd, DRM_CLIENT_CAP_UNIVERSAL_PLANES, 1u);
    drmModeRes *res = drmModeGetResources(fd);
    drmModePlaneRes *pres = drmModeGetPlaneResources(fd);
    if (res == NULL || pres == NULL || pres->count_planes == 0u) {
        if (pres != NULL) drmModeFreePlaneResources(pres);
        if (res != NULL) drmModeFreeResources(res);
        close(fd);
        return -1;
    }
    for (uint32_t i = 0u; i < pres->count_planes; ++i) {
        srx_plane_caps_t pc = srx_sbc_probe_drm_plane(fd, pres->planes[i]);
        if (pc.has_c8 != 0u) caps.has_c8 = 1u;
        if (pc.has_gamma_lut != 0u) caps.has_gamma_lut = 1u;
    }
    for (int c = 0; c < res->count_crtcs && caps.has_gamma_lut == 0u; ++c) {
        if (srx_crtc_has_gamma_lut(fd, res->crtcs[c]) != 0u) caps.has_gamma_lut = 1u;
    }
    drmModeFreePlaneResources(pres);
    drmModeFreeResources(res);
    close(fd);
    *out_caps = caps;
    return 0;
}
#endif

#ifdef SRX_SBC_STANDALONE
#include <stdio.h>
#include <stdlib.h>

static srx_sbc_ctx_t g_ctx;

#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
static unsigned long srx_read_vm_rss_kib(void) {
    FILE *fp = fopen("/proc/self/status", "r");
    char line[256];
    unsigned long kib = 0ul;
    if (fp == NULL) return 0ul;
    while (fgets(line, (int)sizeof(line), fp) != NULL) {
        if (strncmp(line, "VmRSS:", 6) == 0) {
            const char *p = line + 6;
            while (*p == ' ' || *p == '\t') ++p;
            kib = strtoul(p, NULL, 10);
            break;
        }
    }
    fclose(fp);
    return kib;
}
#endif

int main(void) {
    srx_plane_caps_t c8_caps = {1u, 1u, 0u};
    srx_plane_caps_t fb_caps = {0u, 0u, 0u};
    srx_rect_t rects[8];
    uint32_t count = 0u;

    srx_sbc_init(&g_ctx, c8_caps);
    if (g_ctx.format != SRX_FMT_C8 || g_ctx.idle_timer_count != 0u) {
        fprintf(stderr, "sbc C8 selection failed\n"); return 1;
    }
    srx_sbc_mark_dirty(&g_ctx, 1u, 2u, 4u);
    srx_sbc_mark_dirty(&g_ctx, 1u, 5u, 3u);
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || rects[0].x != 16u || rects[0].w != 48u) {
        fprintf(stderr, "sbc dirty-rect coalescing failed\n"); return 1;
    }
    if (srx_sbc_select_format((srx_plane_caps_t){1u, 0u, 0u}) != SRX_FMT_RGB565) return 1;
    srx_sbc_init(&g_ctx, fb_caps);
    if (g_ctx.format != SRX_FMT_RGB565 || g_ctx.stride_bytes != SRX_PROBE_W * 2u) {
        fprintf(stderr, "sbc RGB565 fallback failed\n"); return 1;
    }
    srx_sbc_mark_dirty(&g_ctx, 0u, 0u, 2u);
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || g_ctx.fb_rgb565[(1u * SRX_PROBE_W) + 2u] == 0u) {
        fprintf(stderr, "sbc RGB565 blit failed\n"); return 1;
    }
    srx_sbc_mark_dirty(&g_ctx, 0u, 0x20000000u, 4u);
    srx_sbc_mark_dirty(&g_ctx, 0u, 1u, UINT32_MAX);
    g_ctx.active_theme = 999u;
    count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
    if (count != 1u || rects[0].x != 8u || rects[0].w != SRX_PROBE_W - 8u) {
        fprintf(stderr, "sbc overflow/OOB clamp failed\n"); return 1;
    }
#if defined(__linux__) && defined(SRX_SBC_HAS_DRM)
    {
        const char *dev = getenv("SRX_DRM_DEVICE");
        srx_plane_caps_t hw_caps = {0u, 0u, 0u};
        unsigned long rss_kib = 0ul;
        if (dev == NULL || dev[0] == '\0') dev = "/dev/dri/card0";
        if (srx_probe_drm_card(dev, &hw_caps) != 0) {
            fprintf(stderr, "sbc drm probe failed for %s\n", dev);
            return 1;
        }
        srx_sbc_init(&g_ctx, hw_caps);
        srx_sbc_mark_dirty(&g_ctx, 0u, 0u, 4u);
        count = srx_sbc_flush_dirty(&g_ctx, rects, 8u);
        if (count != 1u || g_ctx.idle_timer_count != 0u) return 1;
        rss_kib = srx_read_vm_rss_kib();
        if (rss_kib == 0ul || rss_kib > 32768ul) {
            fprintf(stderr, "sbc VmRSS out of bounds: %lu KiB\n", rss_kib);
            return 1;
        }
        printf("sbc probe ok: c8+rgb565 paths verified, drm_dev=%s, has_c8=%u, has_gamma_lut=%u, selected_fmt=%u, vm_rss_kib=%lu, idle_timers=0\n",
            dev, (unsigned)hw_caps.has_c8, (unsigned)hw_caps.has_gamma_lut, (unsigned)g_ctx.format, rss_kib);
    }
#else
    printf("sbc probe ok: c8+rgb565 paths verified, idle_timers=0\n");
#endif
    return 0;
}
#endif
