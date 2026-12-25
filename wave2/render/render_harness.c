/*
 * Wave 2 Prangri display-list and pixel math parity harness (strict ISO C11).
 * Verifies wave2/render/render.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracles (pn-core, pn-render, pn-diff).
 */

#include "render.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_DisplayListState_t) == 24u, "DisplayListState size");

static int check_display_list(void) {
    srx_DisplayListState_t st = sn_dl_init();
    srx_DisplayListState_t bad_pop = sn_dl_push(st, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPCLIPPOP);
    if (bad_pop.status != SRX_DISPLAYLISTSTATUS_DLUNBALANCEDCLIPPOP) {
        fprintf(stderr, "unbalanced ClipPop not rejected\n");
        return 1;
    }

    uint32_t i = 0u;
    for (i = 0u; i < 32u; ++i) {
        st = sn_dl_push(st, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPCLIPPUSH);
        if (st.status != SRX_DISPLAYLISTSTATUS_DLOK) {
            fprintf(stderr, "clip push %u failed\n", i);
            return 1;
        }
    }
    srx_DisplayListState_t clip_ovf = sn_dl_push(st, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPCLIPPUSH);
    if (clip_ovf.status != SRX_DISPLAYLISTSTATUS_DLCLIPSTACKOVERFLOW) {
        fprintf(stderr, "clip overflow not rejected\n");
        return 1;
    }
    if (sn_dl_finalize(st) != SRX_DISPLAYLISTSTATUS_DLUNCLOSEDCLIPS) {
        fprintf(stderr, "unclosed clips not rejected by finalize\n");
        return 1;
    }
    for (i = 0u; i < 32u; ++i) {
        st = sn_dl_push(st, SRX_RENDERBANDKIND_BANDOVERLAY, SRX_DISPLAYOPKIND_OPCLIPPOP);
        if (st.status != SRX_DISPLAYLISTSTATUS_DLOK) {
            fprintf(stderr, "clip pop %u failed\n", i);
            return 1;
        }
    }
    st = sn_dl_push(st, SRX_RENDERBANDKIND_BANDGLYPHGRID, SRX_DISPLAYOPKIND_OPGLYPHSLAB);
    if (sn_dl_finalize(st) != SRX_DISPLAYLISTSTATUS_DLOK
        || st.band_chrome != 32u
        || st.band_overlay != 32u
        || st.band_glyph != 1u
        || st.op_count != 65u) {
        fprintf(stderr, "display list balanced band counts mismatch\n");
        return 1;
    }

    srx_DisplayListState_t full = sn_dl_init();
    for (i = 0u; i < 65536u; ++i) {
        full = sn_dl_push(full, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPFILLRECT);
    }
    if (full.op_count != 65536u || full.status != SRX_DISPLAYLISTSTATUS_DLOK) {
        fprintf(stderr, "display list fill to 65536 failed\n");
        return 1;
    }
    srx_DisplayListState_t ovf = sn_dl_push(full, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPFILLRECT);
    if (ovf.status != SRX_DISPLAYLISTSTATUS_DLCAPACITYEXCEEDED) {
        fprintf(stderr, "display list capacity overflow not rejected\n");
        return 1;
    }

    srx_DisplayListState_t max_band = { 0u, 0u, 0u, UINT32_MAX, UINT32_MAX, UINT32_MAX, SRX_DISPLAYLISTSTATUS_DLOK };
    max_band = sn_dl_push(max_band, SRX_RENDERBANDKIND_BANDCHROME, SRX_DISPLAYOPKIND_OPFILLRECT);
    if (max_band.band_chrome != UINT32_MAX) {
        fprintf(stderr, "display list band_chrome saturation failed\n");
        return 1;
    }
    return 0;
}

static uint32_t ref_blend(uint32_t dst, uint32_t src) {
    uint32_t sa = (src >> 24) & 0xFFu;
    if (sa == 0u) {
        return dst;
    }
    if (sa == 255u) {
        return 0xFF000000u | (src & 0x00FFFFFFu);
    }
    uint32_t sr = (src >> 16) & 0xFFu;
    uint32_t sg = (src >> 8) & 0xFFu;
    uint32_t sb = src & 0xFFu;
    uint32_t da = (dst >> 24) & 0xFFu;
    uint32_t dr = (dst >> 16) & 0xFFu;
    uint32_t dg = (dst >> 8) & 0xFFu;
    uint32_t db = dst & 0xFFu;
    uint32_t inv = 255u - sa;
    uint32_t or_ = (sr * sa + dr * inv + 127u) / 255u;
    uint32_t og = (sg * sa + dg * inv + 127u) / 255u;
    uint32_t ob = (sb * sa + db * inv + 127u) / 255u;
    uint32_t oa = (sa * 255u + da * inv + 127u) / 255u;
    if (oa > 255u) { oa = 255u; }
    return (oa << 24) | (or_ << 16) | (og << 8) | ob;
}

static int check_blend_and_hash(void) {
    const uint32_t dsts[4] = { 0x00000000u, 0xFF0000FFu, 0x80123456u, 0xFFABCDEFu };
    const uint32_t srcs[5] = { 0x00FF0000u, 0xFFFF0000u, 0x80FF0000u, 0x4033AA66u, 0xCCFFFFFFu };
    size_t i = 0u;
    size_t j = 0u;
    for (i = 0u; i < 4u; ++i) {
        for (j = 0u; j < 5u; ++j) {
            uint32_t got = sn_argb_blend_source_over(dsts[i], srcs[j]);
            uint32_t exp = ref_blend(dsts[i], srcs[j]);
            if (got != exp) {
                fprintf(stderr, "blend mismatch dst=%08x src=%08x got=%08x exp=%08x\n",
                    dsts[i], srcs[j], got, exp);
                return 1;
            }
        }
    }

    const char *msg = "Prangri";
    uint64_t h_got = sn_fnv1a64_init();
    uint64_t h_exp = 0xcbf29ce484222325ull;
    for (i = 0u; msg[i] != '\0'; ++i) {
        uint8_t byte = (uint8_t)msg[i];
        h_got = sn_fnv1a64_step(h_got, byte);
        h_exp = (h_exp ^ (uint64_t)byte) * 0x00000100000001b3ull;
    }
    if (h_got != h_exp) {
        fprintf(stderr, "fnv1a64 mismatch got=%016llx exp=%016llx\n",
            (unsigned long long)h_got, (unsigned long long)h_exp);
        return 1;
    }
    return 0;
}

static int check_pixel_diff(void) {
    if (sn_pixel_max_channel_delta(0xFF102030u, 0xFF102030u) != 0u
        || sn_pixel_max_channel_delta(0xFF102030u, 0xFF152030u) != 5u
        || sn_pixel_max_channel_delta(0x00102030u, 0x80102030u) != 0x80u
        || sn_pixel_max_channel_delta(0xFF102030u, 0xFF1020FFu) != 0xCFu) {
        fprintf(stderr, "pixel_max_channel_delta mismatch\n");
        return 1;
    }
    if (sn_diff_ratio_ppm(0ull, 0ull) != 0u
        || sn_diff_ratio_ppm(123ull, 1000ull) != 123000u
        || sn_diff_ratio_ppm(1000ull, 1000ull) != 1000000u
        || sn_diff_ratio_ppm(2000ull, 1000ull) != 1000000u
        || sn_diff_ratio_ppm(20000000000000ull, 200000000000000ull) != 100000u) {
        fprintf(stderr, "diff_ratio_ppm mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_display_list() != 0) { return 1; }
    if (check_blend_and_hash() != 0) { return 1; }
    if (check_pixel_diff() != 0) { return 1; }
    printf("OK wave2/render C11 UBSan parity passed\n");
    return 0;
}
