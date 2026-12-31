/*
 * Wave 2 srx-sbc (Pratyangira) parity harness (strict ISO C11).
 * Verifies sbc.sn generated C23 against OQ-2, G13, G14, and srx-kit VER-SURF-26 contracts.
 */

#include "sbc.h"

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
static_assert(sizeof(srx_PlaneCaps_t) == 4u, "PlaneCaps size");
static_assert(sizeof(srx_SwapchainSpec_t) == 24u, "SwapchainSpec size");
static_assert(sizeof(srx_DirtyRowSpan_t) == 12u, "DirtyRowSpan size");
static_assert(sizeof(srx_DamageRect_t) == 16u, "DamageRect size");
static_assert(sizeof(srx_LayoutMetricsPod_t) == 8u, "LayoutMetricsPod size");
static_assert(sizeof(srx_SafetyBadgePod_t) == 8u, "SafetyBadgePod size");
static_assert(sizeof(srx_FrameSwapState_t) == 12u, "FrameSwapState POD size");

static int check_swapchain_and_oq2(void) {
    srx_PlaneCaps_t c8_caps = {1u, 1u, 0u};
    srx_PlaneCaps_t no_lut = {1u, 0u, 0u};
    srx_PlaneCaps_t no_c8 = {0u, 1u, 0u};
    srx_PlaneCaps_t none = {0u, 0u, 0u};
    srx_SwapchainSpec_t sc_c8 = sn_sbc_compute_swapchain(1920u, 1080u, c8_caps);
    srx_SwapchainSpec_t sc_fb = sn_sbc_compute_swapchain(1920u, 1080u, none);

    if (sn_sbc_select_format(c8_caps) != SRX_SBCFORMAT_FMTC8
        || sn_sbc_select_format(no_lut) != SRX_SBCFORMAT_FMTRGB565
        || sn_sbc_select_format(no_c8) != SRX_SBCFORMAT_FMTRGB565
        || sn_sbc_select_format(none) != SRX_SBCFORMAT_FMTRGB565) {
        fprintf(stderr, "OQ-2 format selection mismatch\n");
        return 1;
    }

    if (sc_c8.format != SRX_SBCFORMAT_FMTC8
        || sc_c8.stride_bytes != 1920u
        || sc_c8.buffer_bytes != 2073600u
        || sc_c8.double_buffer_bytes != 4147200u) {
        fprintf(stderr, "1080p C8 swapchain sizing mismatch\n");
        return 1;
    }

    if (sc_fb.format != SRX_SBCFORMAT_FMTRGB565
        || sc_fb.stride_bytes != 3840u
        || sc_fb.buffer_bytes != 4147200u
        || sc_fb.double_buffer_bytes != 8294400u) {
        fprintf(stderr, "1080p RGB565 swapchain sizing mismatch\n");
        return 1;
    }
    return 0;
}

static int check_rgb565_packing(void) {
    const uint8_t endpoints[] = {0u, 1u, 7u, 8u, 127u, 128u, 254u, 255u};
    uint32_t r = 0u;
    uint32_t g = 0u;
    uint32_t b = 0u;
    size_t i = 0u;
    size_t j = 0u;
    size_t k = 0u;

    /* 32 * 32 * 32 = 32,768 sampled triples. */
    for (r = 0u; r < 256u; r += 8u) {
        for (g = 0u; g < 256u; g += 8u) {
            for (b = 0u; b < 256u; b += 8u) {
                uint16_t exp = (uint16_t)(((r >> 3u) << 11u) | ((g >> 2u) << 5u) | (b >> 3u));
                uint16_t got = sn_sbc_pack_rgb565((uint8_t)r, (uint8_t)g, (uint8_t)b);
                if (got != exp) {
                    fprintf(stderr, "rgb565 mismatch (%u,%u,%u)\n", r, g, b);
                    return 1;
                }
            }
        }
    }

    for (i = 0u; i < sizeof(endpoints); ++i) {
        for (j = 0u; j < sizeof(endpoints); ++j) {
            for (k = 0u; k < sizeof(endpoints); ++k) {
                uint8_t er = endpoints[i];
                uint8_t eg = endpoints[j];
                uint8_t eb = endpoints[k];
                uint16_t exp = (uint16_t)((((uint32_t)er >> 3u) << 11u)
                    | (((uint32_t)eg >> 2u) << 5u)
                    | ((uint32_t)eb >> 3u));
                if (sn_sbc_pack_rgb565(er, eg, eb) != exp) {
                    fprintf(stderr, "rgb565 endpoint mismatch (%u,%u,%u)\n", er, eg, eb);
                    return 1;
                }
            }
        }
    }
    return 0;
}

static int check_dirty_rect_coalescing(void) {
    srx_DirtyRowSpan_t span = {0u, 0u, 0u, 0u, 0u};
    srx_DamageRect_t rect;

    /* Clean span flushes to empty rect. */
    rect = sn_sbc_flush_row_rect(span, 2u, 16u);
    if (rect.width != 0u || rect.height != 0u) {
        fprintf(stderr, "clean span flushed non-empty rect\n");
        return 1;
    }

    /* Zero count is a no-op. */
    span = sn_sbc_coalesce_row_span(span, 4u, 0u, 8u, 320u);
    if (span.dirty != 0u) {
        fprintf(stderr, "zero-count marked span dirty\n");
        return 1;
    }

    /* Merge two non-adjacent cell runs: [16,48) U [40,64) = [16,64). */
    span = sn_sbc_coalesce_row_span(span, 2u, 4u, 8u, 320u);
    span = sn_sbc_coalesce_row_span(span, 5u, 3u, 8u, 320u);
    rect = sn_sbc_flush_row_rect(span, 1u, 16u);
    if (rect.x != 16u || rect.y != 16u || rect.width != 48u || rect.height != 16u) {
        fprintf(stderr, "coalesced rect mismatch: (%u,%u,%u,%u)\n", rect.x, rect.y, rect.width, rect.height);
        return 1;
    }

    /* Clamp right edge to max_w = 320. */
    span = sn_sbc_coalesce_row_span(span, 38u, 10u, 8u, 320u);
    if (span.x0 != 16u || span.x1 != 320u || span.dirty != 1u) {
        fprintf(stderr, "clamp to max_w failed\n");
        return 1;
    }

    /* Out-of-bounds start col leaves span unchanged. */
    span = sn_sbc_coalesce_row_span(span, 40u, 2u, 8u, 320u);
    if (span.x0 != 16u || span.x1 != 320u) {
        fprintf(stderr, "out-of-bounds start modified span\n");
        return 1;
    }
    /* Regression: large col/count must not wrap U32 inside sbc_coalesce_row_span or swapchain */
    {
        srx_DirtyRowSpan_t clean = {0u, 0u, 0u, 0u, 0u};
        srx_DirtyRowSpan_t oob_col = sn_sbc_coalesce_row_span(clean, 536870912u, 1u, 8u, 320u);
        if (oob_col.dirty != 0u) {
            fprintf(stderr, "coalesce wrapped col*cell_w to 0\n");
            return 1;
        }
        srx_DirtyRowSpan_t huge_cnt = sn_sbc_coalesce_row_span(clean, 2u, 4294967294u, 8u, 320u);
        if (huge_cnt.dirty != 1u || huge_cnt.x0 != 16u || huge_cnt.x1 != 320u) {
            fprintf(stderr, "coalesce wrapped end_col*cell_w\n");
            return 1;
        }
        srx_PlaneCaps_t caps = {0u, 0u, 0u};
        srx_SwapchainSpec_t big_sc = sn_sbc_compute_swapchain(100000u, 100000u, caps);
        if (big_sc.buffer_bytes != 4294967295u || big_sc.double_buffer_bytes != 4294967295u) {
            fprintf(stderr, "swapchain wrapped U32 instead of saturating\n");
            return 1;
        }
    }
    return 0;
}

static int check_breakpoints_morph_and_badges(void) {
    const struct {
        uint32_t width;
        uint32_t bp;
        uint16_t touch;
        uint8_t rail;
        uint8_t fold;
    } bps[] = {
        {0u, SRX_BREAKPOINT_BPCOMPACT, 44u, 0u, 1u},
        {320u, SRX_BREAKPOINT_BPCOMPACT, 44u, 0u, 1u},
        {599u, SRX_BREAKPOINT_BPCOMPACT, 44u, 0u, 1u},
        {600u, SRX_BREAKPOINT_BPNARROWDESKTOP, 44u, 0u, 1u},
        {767u, SRX_BREAKPOINT_BPNARROWDESKTOP, 44u, 0u, 1u},
        {768u, SRX_BREAKPOINT_BPMEDIUM, 44u, 1u, 0u},
        {1023u, SRX_BREAKPOINT_BPMEDIUM, 44u, 1u, 0u},
        {1024u, SRX_BREAKPOINT_BPEXPANDED, 28u, 1u, 0u},
        {1919u, SRX_BREAKPOINT_BPEXPANDED, 28u, 1u, 0u},
        {1920u, SRX_BREAKPOINT_BPTENFOOT, 64u, 1u, 0u},
        {3840u, SRX_BREAKPOINT_BPTENFOOT, 64u, 1u, 0u}
    };
    size_t i = 0u;
    uint32_t morph = 0u;
    uint32_t mode = SRX_WORKSPACEKIND_WSTHREADFIRST;
    uint8_t used_normal[256] = {0u};
    uint8_t used_cvd[256] = {0u};
    uint32_t tier = 0u;

    for (i = 0u; i < sizeof(bps) / sizeof(bps[0]); ++i) {
        srx_LayoutMetricsPod_t m = sn_sbc_layout_metrics(bps[i].width);
        if (m.breakpoint != bps[i].bp
            || m.min_touch_pt != bps[i].touch
            || m.left_rail_open != bps[i].rail
            || m.fold_breadcrumb != bps[i].fold) {
            fprintf(stderr, "breakpoint mismatch at width %u\n", bps[i].width);
            return 1;
        }
    }

    /* VER-SURF-26: 50 ThreadFirst <-> IdeFull morph cycles. */
    for (morph = 0u; morph < 50u; ++morph) {
        mode = (mode == SRX_WORKSPACEKIND_WSTHREADFIRST)
            ? SRX_WORKSPACEKIND_WSIDEFULL
            : SRX_WORKSPACEKIND_WSTHREADFIRST;
        if (mode == SRX_WORKSPACEKIND_WSIDEFULL) {
            if (!sn_sbc_pane_visible(mode, 0u)
                || !sn_sbc_pane_visible(mode, 1u)
                || !sn_sbc_pane_visible(mode, 3u)
                || sn_sbc_pane_visible(mode, 4u)) {
                fprintf(stderr, "IdeFull pane visibility mismatch at morph %u\n", morph);
                return 1;
            }
        } else {
            if (sn_sbc_pane_visible(mode, 0u)
                || sn_sbc_pane_visible(mode, 1u)
                || !sn_sbc_pane_visible(mode, 3u)
                || !sn_sbc_pane_visible(mode, 4u)) {
                fprintf(stderr, "ThreadFirst pane visibility mismatch at morph %u\n", morph);
                return 1;
            }
        }
    }

    /* SafetyBadgePod sealed flag + distinct LUT indices across normal and cvd_safe banks. */
    for (tier = 0u; tier < 4u; ++tier) {
        srx_SafetyBadgePod_t bn = sn_sbc_safety_badge(tier, 0u);
        srx_SafetyBadgePod_t bc = sn_sbc_safety_badge(tier, 1u);
        if (!bn.sealed || !bc.sealed) {
            fprintf(stderr, "safety badge not sealed at tier %u\n", tier);
            return 1;
        }
        if (used_normal[bn.bg_lut_idx] || used_normal[bn.fg_lut_idx] || used_normal[bn.border_lut_idx]
            || used_cvd[bc.bg_lut_idx] || used_cvd[bc.fg_lut_idx] || used_cvd[bc.border_lut_idx]
            || bn.bg_lut_idx == bc.bg_lut_idx) {
            fprintf(stderr, "safety badge LUT collision at tier %u\n", tier);
            return 1;
        }
        used_normal[bn.bg_lut_idx] = 1u;
        used_normal[bn.fg_lut_idx] = 1u;
        used_normal[bn.border_lut_idx] = 1u;
        used_cvd[bc.bg_lut_idx] = 1u;
        used_cvd[bc.fg_lut_idx] = 1u;
        used_cvd[bc.border_lut_idx] = 1u;
    }

    if (sn_sbc_idle_timer_count() != 0u
        || sn_sbc_frame_budget_us(1u) != 33333u
        || sn_sbc_frame_budget_us(0u) != 16667u
        || sn_sbc_select_gui_backend(0u) != SRX_GUIBACKEND_BACKENDGPUI
        || sn_sbc_select_gui_backend(1u) != SRX_GUIBACKEND_BACKENDSRXSBC) {
        fprintf(stderr, "budget/timer/backend mismatch\n");
        return 1;
    }
    return 0;
}

static int check_g13_swapchain_1000_frames_and_blitter_cap(void) {
    srx_FrameSwapState_t state;
    uint32_t frame = 0u;

    if (!sn_sbc_blitter_within_1080p_cap(1920u, 1080u)
        || !sn_sbc_blitter_within_1080p_cap(1280u, 720u)
        || !sn_sbc_blitter_within_1080p_cap(800u, 480u)
        || sn_sbc_blitter_within_1080p_cap(0u, 1080u)
        || sn_sbc_blitter_within_1080p_cap(1920u, 0u)
        || sn_sbc_blitter_within_1080p_cap(1921u, 1080u)
        || sn_sbc_blitter_within_1080p_cap(1920u, 1081u)
        || sn_sbc_blitter_within_1080p_cap(3840u, 2160u)) {
        fprintf(stderr, "1080p blitter cap check mismatch\n");
        return 1;
    }

    state = sn_sbc_swap_init();
    if (state.front_slot != 0u || !state.slot0_busy || state.slot1_busy
        || state.frames_presented != 0u || state.busy_write_rejects != 0u) {
        fprintf(stderr, "swapchain init state mismatch\n");
        return 1;
    }

    for (frame = 0u; frame < 1000u; ++frame) {
        uint8_t prev_front = state.front_slot;
        uint8_t back = sn_sbc_swap_acquire_back(state);
        if (back > 1u || back == prev_front || !sn_sbc_swap_can_write_slot(state, back)) {
            fprintf(stderr, "swapchain acquire failed at frame %u\n", frame);
            return 1;
        }
        state = sn_sbc_swap_present(state, back);
        if (state.front_slot != back
            || sn_sbc_swap_can_write_slot(state, back)
            || state.frames_presented != frame + 1u
            || state.busy_write_rejects != 0u) {
            fprintf(stderr, "swapchain present invariant failed at frame %u\n", frame);
            return 1;
        }
        state = sn_sbc_swap_release(state, prev_front);
    }

    /* Fail-closed negative paths: busy present rejects, full swapchain returns 255. */
    {
        uint8_t cur_front = state.front_slot;
        uint8_t back = sn_sbc_swap_acquire_back(state);
        srx_FrameSwapState_t rejected = sn_sbc_swap_present(state, cur_front);
        srx_FrameSwapState_t both_busy = sn_sbc_swap_present(state, back);
        srx_FrameSwapState_t bad_slot = sn_sbc_swap_present(state, 2u);
        if (rejected.front_slot != cur_front || rejected.busy_write_rejects != 1u
            || bad_slot.front_slot != cur_front || bad_slot.busy_write_rejects != 1u
            || sn_sbc_swap_acquire_back(both_busy) != 255u) {
            fprintf(stderr, "swapchain fail-closed rejection mismatch\n");
            return 1;
        }
    }
    return 0;
}

int main(void) {
    if (check_swapchain_and_oq2() != 0
        || check_rgb565_packing() != 0
        || check_dirty_rect_coalescing() != 0
        || check_breakpoints_morph_and_badges() != 0
        || check_g13_swapchain_1000_frames_and_blitter_cap() != 0) {
        return 1;
    }
    printf("wave2 sbc parity ok: rgb565=32768 breakpoints+morph50+coalesce+swapchain+badge+frames1000+1080p verified, idle_timers=0\n");
    return 0;
}
