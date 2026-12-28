/*
 * Wave 2 Prangri layout geometry parity harness (strict ISO C11).
 * Verifies wave2/layout/layout.sn generated C23 under -fsanitize=undefined
 * against the Rust bootstrap oracles (pn-core, pn-layout, pn-widgets).
 */

#include "layout.h"

#include <limits.h>
#include <stdint.h>
#include <stdio.h>

static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
static_assert(sizeof(srx_RectPod_t) == 16u, "RectPod size");
static_assert(sizeof(srx_InsetsPod_t) == 16u, "InsetsPod size");
static_assert(sizeof(srx_SplitPairPod_t) == 32u, "SplitPairPod size");

static int check_rect_contains(void) {
    srx_RectPod_t r = sn_rect_make(-120, -45, 200u, 100u);
    if (sn_rect_contains_point(r, -120, -45) != 1u
        || sn_rect_contains_point(r, 79, 54) != 1u
        || sn_rect_contains_point(r, 80, 54) != 0u
        || sn_rect_contains_point(r, 79, 55) != 0u
        || sn_rect_contains_point(r, -121, 0) != 0u) {
        fprintf(stderr, "rect_contains_point signed bounds mismatch\n");
        return 1;
    }

    srx_RectPod_t empty_w = sn_rect_make(0, 0, 0u, 10u);
    srx_RectPod_t empty_h = sn_rect_make(0, 0, 10u, 0u);
    if (sn_rect_contains_point(empty_w, 0, 0) != 0u
        || sn_rect_contains_point(empty_h, 0, 0) != 0u) {
        fprintf(stderr, "rect_contains_point empty rect mismatch\n");
        return 1;
    }
    return 0;
}

static int check_rect_intersect_and_clip(void) {
    srx_RectPod_t a = sn_rect_make(-50, -30, 100u, 80u);
    srx_RectPod_t b = sn_rect_make(10, -10, 60u, 100u);
    if (sn_rect_intersects(a, b) != 1u) {
        fprintf(stderr, "expected overlap\n");
        return 1;
    }
    srx_RectPod_t clip = sn_rect_clip_intersect(a, b);
    if (clip.x != 10 || clip.y != -10 || clip.width != 40u || clip.height != 60u) {
        fprintf(stderr, "clip mismatch: (%d,%d,%u,%u)\n", clip.x, clip.y, clip.width, clip.height);
        return 1;
    }

    /* Nested rect */
    srx_RectPod_t inner = sn_rect_make(-20, -10, 30u, 20u);
    srx_RectPod_t nclip = sn_rect_clip_intersect(a, inner);
    if (nclip.x != -20 || nclip.y != -10 || nclip.width != 30u || nclip.height != 20u) {
        fprintf(stderr, "nested clip mismatch\n");
        return 1;
    }

    /* Touching edge is disjoint */
    srx_RectPod_t touch = sn_rect_make(50, -30, 40u, 80u);
    if (sn_rect_intersects(a, touch) != 0u) {
        fprintf(stderr, "touching rects must not intersect\n");
        return 1;
    }
    srx_RectPod_t tclip = sn_rect_clip_intersect(a, touch);
    if (tclip.x != 0 || tclip.y != 0 || tclip.width != 0u || tclip.height != 0u) {
        fprintf(stderr, "touching clip must be empty\n");
        return 1;
    }

    /* Completely disjoint and empty */
    srx_RectPod_t far = sn_rect_make(500, 500, 10u, 10u);
    srx_RectPod_t empty = sn_rect_make(0, 0, 0u, 50u);
    if (sn_rect_intersects(a, far) != 0u || sn_rect_intersects(a, empty) != 0u) {
        fprintf(stderr, "disjoint/empty must not intersect\n");
        return 1;
    }
    return 0;
}

static int check_rect_inset(void) {
    srx_RectPod_t r = sn_rect_make(-10, 20, 100u, 80u);
    srx_InsetsPod_t ins = { 10u, 15u, 20u, 5u };
    srx_RectPod_t out = sn_rect_inset(r, ins);
    if (out.x != -5 || out.y != 30 || out.width != 80u || out.height != 50u) {
        fprintf(stderr, "rect_inset mismatch: (%d,%d,%u,%u)\n", out.x, out.y, out.width, out.height);
        return 1;
    }

    /* Over-inset clamps dimensions to zero */
    srx_InsetsPod_t huge = { 100u, 100u, 100u, 100u };
    srx_RectPod_t clamped = sn_rect_inset(r, huge);
    if (clamped.width != 0u || clamped.height != 0u) {
        fprintf(stderr, "over-inset must clamp to zero\n");
        return 1;
    }

    /* Saturation on max U32 insets without wrap UB */
    srx_InsetsPod_t sat = { UINT32_MAX, UINT32_MAX, UINT32_MAX, UINT32_MAX };
    srx_RectPod_t sat_out = sn_rect_inset(r, sat);
    if (sat_out.width != 0u || sat_out.height != 0u) {
        fprintf(stderr, "sat inset mismatch\n");
        return 1;
    }
    return 0;
}

static int check_split_rect_2(void) {
    srx_RectPod_t row_c = sn_rect_make(10, -20, 1281u, 720u);
    srx_SplitPairPod_t sp = sn_split_rect_2(row_c, SRX_SPLITAXIS_AXISROW, 1u, 2u, 3u);
    if (sp.first.x != 10 || sp.first.y != -20 || sp.first.width != 426u || sp.first.height != 720u) {
        fprintf(stderr, "row split first mismatch: (%d,%d,%u,%u)\n",
            sp.first.x, sp.first.y, sp.first.width, sp.first.height);
        return 1;
    }
    if (sp.second.x != 439 || sp.second.y != -20 || sp.second.width != 852u || sp.second.height != 720u) {
        fprintf(stderr, "row split second mismatch: (%d,%d,%u,%u)\n",
            sp.second.x, sp.second.y, sp.second.width, sp.second.height);
        return 1;
    }
    if (sp.first.width + sp.second.width + 3u != 1281u) {
        fprintf(stderr, "row split conservation violated\n");
        return 1;
    }

    srx_RectPod_t col_c = sn_rect_make(-5, 0, 400u, 101u);
    srx_SplitPairPod_t csp = sn_split_rect_2(col_c, SRX_SPLITAXIS_AXISCOLUMN, 0u, 0u, 4u);
    if (csp.first.height != 48u || csp.second.height != 49u
        || csp.second.y != 52 || csp.first.height + csp.second.height + 4u != 101u) {
        fprintf(stderr, "col split mismatch: h1=%u h2=%u y2=%d\n",
            csp.first.height, csp.second.height, csp.second.y);
        return 1;
    }

    srx_RectPod_t tiny = sn_rect_make(0, 0, 4u, 4u);
    srx_SplitPairPod_t gsp = sn_split_rect_2(tiny, SRX_SPLITAXIS_AXISROW, 1u, 1u, 10u);
    if (gsp.first.width != 0u || gsp.second.width != 0u) {
        fprintf(stderr, "gap > span must collapse spans to zero\n");
        return 1;
    }

    srx_RectPod_t near_max = sn_rect_make(INT32_MAX - 10, 0, 100u, 100u);
    srx_SplitPairPod_t nsp = sn_split_rect_2(near_max, SRX_SPLITAXIS_AXISROW, 1u, 1u, 0u);
    if (nsp.first.x != INT32_MAX - 10 || nsp.first.y != 0 || nsp.first.width != 5u
        || nsp.first.height != 100u || nsp.second.x != INT32_MAX - 5 || nsp.second.y != 0
        || nsp.second.width != 6u || nsp.second.height != 100u) {
        fprintf(stderr, "near-INT32_MAX row split mismatch\n");
        return 1;
    }

    srx_RectPod_t huge_wh = sn_rect_make(0, 0, UINT32_MAX, UINT32_MAX);
    srx_SplitPairPod_t hsp = sn_split_rect_2(huge_wh, SRX_SPLITAXIS_AXISROW, 1u, 1u, 0u);
    if (hsp.first.width != 0x40000000u || hsp.second.width != 0x40000000u
        || hsp.first.height != 0x80000000u || hsp.second.height != 0x80000000u
        || hsp.second.x != 0x40000000) {
        fprintf(stderr, "UINT32_MAX row split extent clamp mismatch\n");
        return 1;
    }

    srx_RectPod_t neg_wide = sn_rect_make(-1000000000, 0, UINT32_MAX, 100u);
    srx_SplitPairPod_t nwsp = sn_split_rect_2(neg_wide, SRX_SPLITAXIS_AXISROW, 3u, 1u, 0u);
    if (nwsp.first.width != 2360612736u || nwsp.second.x != 1360612736
        || nwsp.second.width != 786870912u
        || (int64_t)nwsp.second.x + (int64_t)nwsp.second.width != (int64_t)INT32_MAX + 1) {
        fprintf(stderr, "negative-origin wide row split mismatch\n");
        return 1;
    }
    return 0;
}

static int check_scroll_clamp_signed(void) {
    if (sn_scroll_clamp_signed(100u, -500, 1000u) != 0u
        || sn_scroll_clamp_signed(900u, 500, 1000u) != 1000u
        || sn_scroll_clamp_signed(500u, -120, 1000u) != 380u
        || sn_scroll_clamp_signed(500u, 120, 1000u) != 620u
        || sn_scroll_clamp_signed(500u, INT32_MIN, 1000u) != 0u
        || sn_scroll_clamp_signed(500u, INT32_MAX, 1000u) != 1000u) {
        fprintf(stderr, "scroll_clamp_signed mismatch\n");
        return 1;
    }
    return 0;
}

static int check_tv_safe_inset_rect(void) {
    srx_RectPod_t fhd = sn_tv_safe_inset_rect(sn_rect_make(0, 0, 1920u, 1080u));
    if (fhd.x != 96 || fhd.y != 54 || fhd.width != 1728u || fhd.height != 972u) {
        fprintf(stderr, "tv safe inset 1080p mismatch: (%d,%d,%u,%u)\n",
            fhd.x, fhd.y, fhd.width, fhd.height);
        return 1;
    }

    srx_RectPod_t shifted = sn_tv_safe_inset_rect(sn_rect_make(-20, 10, 1920u, 1080u));
    if (shifted.x != 76 || shifted.y != 64 || shifted.width != 1728u || shifted.height != 972u) {
        fprintf(stderr, "tv safe inset shifted mismatch\n");
        return 1;
    }

    srx_RectPod_t tiny = sn_tv_safe_inset_rect(sn_rect_make(0, 0, 10u, 10u));
    if (tiny.x != 0 || tiny.y != 0 || tiny.width != 10u || tiny.height != 10u) {
        fprintf(stderr, "tv safe inset tiny mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_rect_contains() != 0) { return 1; }
    if (check_rect_intersect_and_clip() != 0) { return 1; }
    if (check_rect_inset() != 0) { return 1; }
    if (check_split_rect_2() != 0) { return 1; }
    if (check_scroll_clamp_signed() != 0) { return 1; }
    if (check_tv_safe_inset_rect() != 0) { return 1; }
    printf("OK wave2/layout C23 UBSan parity passed\n");
    return 0;
}
