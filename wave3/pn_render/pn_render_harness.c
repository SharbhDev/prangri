#include <stdio.h>
#include "pn_render.h"

int main(void) {
    if (sn_render_pacer_verify() != 1u) {
        fprintf(stderr, "render_pacer_verify failed\n");
        return 1;
    }
    if (sn_render_failover_verify() != 1u) {
        fprintf(stderr, "render_failover_verify failed\n");
        return 1;
    }
    if (sn_render_tile_cache_verify() != 1u) {
        fprintf(stderr, "render_tile_cache_verify failed\n");
        return 1;
    }

    srx_pacer__FramePacerState_t p = sn_pacer__pacer_new(1u);
    if (sn_pacer__pacer_interval_us(1u) != 66667u || sn_pacer__pacer_idle_timers(&p) != 0u) {
        fprintf(stderr, "pacer interval or idle_timers mismatch\n");
        return 1;
    }
    sn_pacer__pacer_record_present(&p, 10000u);
    srx_pacer__DeadlineResult_t dl = sn_pacer__pacer_next_deadline_us(&p, 12000u, 1u);
    if (dl.has_deadline == 0u || dl.deadline_us != 76667u) {
        fprintf(stderr, "pacer deadline mismatch\n");
        return 1;
    }

    srx_failover__WebGpuFailoverState_t f = sn_failover__failover_new();
    if (sn_failover__failover_on_no_navigator_gpu(&f) != 1u || f.fallback_reason != 1u || f.session_intact == 0u) {
        fprintf(stderr, "failover no_navigator_gpu mismatch\n");
        return 1;
    }

    srx_cache__TileCache32_t c = sn_cache__tile_cache_new(3u, 90u);
    if (sn_cache__tile_cache_insert(&c, 101u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 102u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 103u, 30u) == 0u ||
        sn_cache__tile_cache_insert(&c, 104u, 30u) == 0u ||
        c.evictions != 1u || c.count != 3u || c.used_bytes != 90u) {
        fprintf(stderr, "tile cache eviction mismatch\n");
        return 1;
    }

    /* Regression: direct-initialized TileCache32 with max_tiles > 32 must clamp safely */
    srx_cache__TileCache32_t c_over = sn_cache__tile_cache_new(32u, 4096u);
    c_over.max_tiles = 64u;
    for (uint32_t k = 1u; k <= 40u; ++k) {
        if (sn_cache__tile_cache_insert(&c_over, (uint64_t)k, 16u) == 0u) {
            fprintf(stderr, "tile_cache_insert clamped insert failed at %u\n", k);
            return 1;
        }
    }
    if (c_over.count != 32u || c_over.evictions != 8u) {
        fprintf(stderr, "tile_cache_insert clamped capacity mismatch\n");
        return 1;
    }

    printf("OK wave3/pn_render C11 UBSan parity passed\n");
    return 0;
}
