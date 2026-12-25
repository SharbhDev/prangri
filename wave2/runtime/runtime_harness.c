/*
 * Wave 2 Prangri runtime state-machine parity harness (strict ISO C11).
 * Verifies wave2/runtime/runtime.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracles (pn-core, pn-render, pn-platform).
 */

#include "runtime.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_FramePacerState_t) == 32u, "FramePacerState size");
_Static_assert(sizeof(srx_FailoverState_t) == 32u, "FailoverState size");
_Static_assert(sizeof(srx_A11yCoalescerState_t) == 32u, "A11yCoalescerState size");
_Static_assert(sizeof(srx_OledShiftPod_t) == 8u, "OledShiftPod size");
_Static_assert(sizeof(srx_GpuRecoveryState_t) == 24u, "GpuRecoveryState size");

static int check_pacer(void) {
    if (sn_pacer_min_interval_us(SRX_PACINGMODE_MODEINTERACTIVE120HZ) != 8333ull
        || sn_pacer_min_interval_us(SRX_PACINGMODE_MODESTREAM15HZ) != 66667ull
        || sn_pacer_min_interval_us(SRX_PACINGMODE_MODEWALLBOARD2HZ) != 500000ull
        || sn_pacer_min_interval_us(SRX_PACINGMODE_MODEDORMANT0HZ) != 0ull) {
        fprintf(stderr, "pacer intervals mismatch\n");
        return 1;
    }

    srx_FramePacerState_t dormant = sn_pacer_init(SRX_PACINGMODE_MODEDORMANT0HZ);
    dormant = sn_pacer_mark_dirty(dormant);
    if (dormant.idle_timers != 0u || sn_pacer_should_render(dormant, 100000ull) != 0u) {
        fprintf(stderr, "dormant pacer rendered or set timer\n");
        return 1;
    }

    if (sn_pacer_simulate_frames(SRX_PACINGMODE_MODEDORMANT0HZ, 100u, 1000ull) != 0ull) {
        fprintf(stderr, "dormant simulation produced frames\n");
        return 1;
    }
    if (sn_pacer_simulate_frames(SRX_PACINGMODE_MODEINTERACTIVE120HZ, 10u, 5000ull) != 5ull) {
        fprintf(stderr, "120Hz simulation mismatch\n");
        return 1;
    }
    if (sn_pacer_simulate_frames(SRX_PACINGMODE_MODESTREAM15HZ, 10u, 35000ull) != 5ull) {
        fprintf(stderr, "15Hz simulation mismatch\n");
        return 1;
    }
    /* Regression: pacer_should_render must not wrap last_present_us + interval near UINT64_MAX */
    srx_FramePacerState_t near_max = sn_pacer_init(SRX_PACINGMODE_MODEINTERACTIVE120HZ);
    near_max = sn_pacer_record_present(near_max, UINT64_MAX - 100ull);
    near_max = sn_pacer_mark_dirty(near_max);
    if (sn_pacer_should_render(near_max, UINT64_MAX) != 0u) {
        fprintf(stderr, "pacer_should_render wrapped near UINT64_MAX\n");
        return 1;
    }
    return 0;
}

static int check_failover(void) {
    srx_FailoverState_t st = sn_failover_init();
    if (st.backend != SRX_WEBBACKEND_WEBGPU || st.session_intact != 1u) {
        fprintf(stderr, "failover init mismatch\n");
        return 1;
    }

    srx_FailoverState_t no_gpu = sn_failover_on_no_gpu(st);
    if (no_gpu.backend != SRX_WEBBACKEND_CANVAS2DFALLBACK
        || no_gpu.reason != SRX_FALLBACKREASON_REASONNONAVIGATORGPU
        || no_gpu.session_intact != 1u) {
        fprintf(stderr, "no_gpu fallback mismatch\n");
        return 1;
    }

    srx_FailoverState_t r1 = sn_failover_on_device_lost(st, 500ull);
    if (r1.backend != SRX_WEBBACKEND_WEBGPU || r1.atlas_rebuilds != 1u || r1.session_intact != 1u) {
        fprintf(stderr, "loss #1 reinit mismatch\n");
        return 1;
    }

    srx_FailoverState_t r2 = sn_failover_on_device_lost(r1, 1500ull);
    if (r2.backend != SRX_WEBBACKEND_CANVAS2DFALLBACK
        || r2.reason != SRX_FALLBACKREASON_REASONDEVICELOSTTWICE
        || r2.last_failover_ms != 1500ull
        || r2.session_intact != 1u) {
        fprintf(stderr, "loss #2 latch mismatch\n");
        return 1;
    }

    srx_FailoverState_t timeout = sn_failover_on_device_lost(st, 501ull);
    if (timeout.backend != SRX_WEBBACKEND_CANVAS2DFALLBACK
        || timeout.reason != SRX_FALLBACKREASON_REASONADAPTERINITFAILED
        || timeout.session_intact != 1u) {
        fprintf(stderr, "loss #1 timeout mismatch\n");
        return 1;
    }
    return 0;
}

static int check_a11y(void) {
    srx_A11yCoalescerState_t st = sn_a11y_init();
    st = sn_a11y_push_input(st);
    if (st.flushed_commits != 1ull) {
        fprintf(stderr, "a11y 0ms input mismatch\n");
        return 1;
    }

    st = sn_a11y_push_stream(st, 100ull);
    st = sn_a11y_push_stream(st, 120ull);
    st = sn_a11y_push_stream(st, 130ull);
    if (st.flushed_commits != 2ull || st.has_pending != 1u || st.coalesced_drops != 1ull) {
        fprintf(stderr, "a11y throttle mismatch\n");
        return 1;
    }

    st = sn_a11y_poll_stream(st, 166ull);
    if (st.flushed_commits != 2ull || st.has_pending != 1u) {
        fprintf(stderr, "a11y early poll flushed\n");
        return 1;
    }

    st = sn_a11y_poll_stream(st, 167ull);
    if (st.flushed_commits != 3ull || st.has_pending != 0u) {
        fprintf(stderr, "a11y due poll failed\n");
        return 1;
    }

    if (sn_a11y_check_buffer_rev(7ull, 7ull) != 1u
        || sn_a11y_check_buffer_rev(7ull, 8ull) != 0u) {
        fprintf(stderr, "a11y buffer rev CAS mismatch\n");
        return 1;
    }
    return 0;
}

static int32_t ref_tri(int32_t p) {
    int32_t wave = (p <= 4) ? p : ((p <= 12) ? (8 - p) : (p - 16));
    if (wave < -4) {
        return -4;
    }
    if (wave > 4) {
        return 4;
    }
    return wave;
}

static int check_oled_shift(void) {
    const uint32_t widths[3] = {1920u, 80u, 10u};
    const uint32_t heights[3] = {1080u, 40u, 10u};
    uint32_t s = 0u;
    uint64_t t = 0ull;

    for (s = 0u; s < 3u; ++s) {
        uint32_t w = widths[s];
        uint32_t h = heights[s];
        uint32_t inset_x = w / 20u;
        uint32_t inset_y = h / 20u;
        uint32_t inset = (inset_x < inset_y) ? inset_x : inset_y;
        int32_t max_shift = (inset < 6u) ? (int32_t)inset : 6;

        for (t = 0ull; t < 64ull; ++t) {
            srx_OledShiftPod_t got = sn_tv_oled_shift(t, w, h);
            int32_t dx = got.dx;
            int32_t dy = got.dy;
            int32_t ex = (ref_tri((int32_t)(t % 16ull)) * 3) / 2;
            int32_t ey = (ref_tri((int32_t)((t / 4ull) % 16ull)) * 3) / 2;
            if (ex < -max_shift) { ex = -max_shift; }
            if (ex > max_shift) { ex = max_shift; }
            if (ey < -max_shift) { ey = -max_shift; }
            if (ey > max_shift) { ey = max_shift; }
            if (dx != ex || dy != ey) {
                fprintf(stderr, "oled_shift mismatch w=%u h=%u t=%llu got=(%d,%d) exp=(%d,%d)\n",
                    w, h, (unsigned long long)t, dx, dy, ex, ey);
                return 1;
            }
        }
    }
    return 0;
}

static int check_recovery_and_overlay(void) {
    srx_GpuRecoveryState_t r = sn_recovery_init();
    r = sn_recovery_on_device_lost(r, 1000ull);
    r = sn_recovery_on_device_lost(r, 10000ull);
    if (r.software_fallback != 0u || r.resets_in_window != 2u || r.wal_flushes != 2u) {
        fprintf(stderr, "recovery 2 resets mismatch\n");
        return 1;
    }

    r = sn_recovery_on_device_lost(r, 80000ull);
    if (r.software_fallback != 0u || r.resets_in_window != 1u || r.wal_flushes != 3u) {
        fprintf(stderr, "recovery window reset mismatch\n");
        return 1;
    }

    r = sn_recovery_on_device_lost(r, 90000ull);
    r = sn_recovery_on_device_lost(r, 100000ull);
    if (r.software_fallback != 1u || r.resets_in_window != 3u || r.wal_flushes != 5u) {
        fprintf(stderr, "recovery 3-in-60s trigger mismatch\n");
        return 1;
    }

    if (sn_overlay_is_webview_occluded(1u, 1u) != 1u
        || sn_overlay_is_webview_occluded(1u, 0u) != 0u
        || sn_overlay_is_webview_occluded(0u, 1u) != 0u
        || sn_overlay_blocks_global_shortcut(1u) != 1u
        || sn_overlay_blocks_global_shortcut(0u) != 0u) {
        fprintf(stderr, "overlay occlusion mismatch\n");
        return 1;
    }
    /* Regression: a11y and failover/recovery must not wrap deadlines or counters */
    srx_A11yCoalescerState_t a11y_max = sn_a11y_init();
    a11y_max = sn_a11y_push_stream(a11y_max, UINT64_MAX - 10ull);
    a11y_max = sn_a11y_push_stream(a11y_max, UINT64_MAX);
    if (a11y_max.flushed_commits != 1ull || a11y_max.has_pending != 1u) {
        fprintf(stderr, "a11y_push_stream wrapped near UINT64_MAX\n");
        return 1;
    }
    srx_FailoverState_t sat_f = sn_failover_init();
    sat_f.losses = 4294967295u;
    sat_f = sn_failover_on_device_lost(sat_f, 100ull);
    if (sat_f.backend != SRX_WEBBACKEND_CANVAS2DFALLBACK || sat_f.losses != 4294967295u) {
        fprintf(stderr, "failover_on_device_lost wrapped losses\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_pacer() != 0) { return 1; }
    if (check_failover() != 0) { return 1; }
    if (check_a11y() != 0) { return 1; }
    if (check_oled_shift() != 0) { return 1; }
    if (check_recovery_and_overlay() != 0) { return 1; }
    printf("OK wave2/runtime C11 UBSan parity passed\n");
    return 0;
}
