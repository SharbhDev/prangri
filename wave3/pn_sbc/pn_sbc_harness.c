#include <stdio.h>
#include "pn_sbc.h"

int main(void) {
    if (sn_sbc_color_verify() != 1u) {
        fprintf(stderr, "sbc_color_verify failed\n");
        return 1;
    }
    if (sn_sbc_grid_verify() != 1u) {
        fprintf(stderr, "sbc_grid_verify failed\n");
        return 1;
    }
    if (sn_sbc_input_verify() != 1u) {
        fprintf(stderr, "sbc_input_verify failed\n");
        return 1;
    }
    if (sn_sbc_display_verify() != 1u) {
        fprintf(stderr, "sbc_display_verify failed\n");
        return 1;
    }

    srx_color__C8Palette256_t pal = sn_color__c8_palette_new(0xFF000000u);
    for (uint32_t i = 1u; i < 256u; ++i) {
        srx_color__PaletteSlotOut_t slot = sn_color__c8_palette_push(&pal, 0xFF000000u | i);
        if (slot.status != 0u || slot.slot != (uint8_t)i) {
            fprintf(stderr, "palette push mismatch at %u\n", i);
            return 1;
        }
    }
    if (sn_color__c8_palette_push(&pal, 0xFFFFFFFFu).status != 1u) {
        fprintf(stderr, "palette full error missing\n");
        return 1;
    }

    srx_grid__DirtyGrid64_t g = sn_grid__dirty_grid_new(0u, 0u, 10u, 4u);
    (void)sn_grid__dirty_grid_commit_flush(&g);
    (void)sn_grid__dirty_grid_commit_flush(&g);
    if (sn_grid__dirty_grid_has_pending_damage(&g) != 0u) {
        fprintf(stderr, "dirty grid still dirty after 2 flushes\n");
        return 1;
    }
    (void)sn_grid__dirty_grid_mark_span(&g, 2u, 1u, 2u);
    (void)sn_grid__dirty_grid_mark_span(&g, 2u, 5u, 1u);
    srx_grid__GridDamageRect_t d = sn_grid__dirty_grid_row_damage(&g, 2u);
    if (d.valid != 1u || d.x != 8u || d.width != 40u || d.y != 32u) {
        fprintf(stderr, "dirty grid coalesce mismatch\n");
        return 1;
    }

    srx_input__FocusRing8_t ring = sn_input__focus_ring_new();
    (void)sn_input__focus_ring_push(&ring, 1u);
    (void)sn_input__focus_ring_push(&ring, 1u);
    if (sn_input__focus_ring_verify_scc(&ring) != 0u) {
        fprintf(stderr, "duplicate focus ring should fail SCC\n");
        return 1;
    }

    srx_display__G14SamplePod_t bad = {40000000u, 1920u, 1080u, 6000u, 0u, 0u};
    srx_display__G14VerdictPod_t v = sn_display__g14_evaluate_budget(bad);
    if (v.passed != 0u || v.stop_loss_triggered != 1u) {
        fprintf(stderr, "g14 stop-loss mismatch\n");
        return 1;
    }

    /* Regression: large cols must saturate width_px instead of wrapping to 0 */
    srx_grid__DirtyGrid64_t g_big = sn_grid__dirty_grid_new(4294967290u, 4294967290u, 536870912u, 2u);
    if (sn_grid__dirty_grid_dirty_row_count(&g_big) != 2u) {
        fprintf(stderr, "dirty_grid_new wrapped width_px on large cols\n");
        return 1;
    }
    srx_grid__GridDamageRect_t d_big = sn_grid__dirty_grid_row_damage(&g_big, 1u);
    if (d_big.valid != 1u || d_big.width != 4294967295u || d_big.y != 4294967295u) {
        fprintf(stderr, "dirty_grid_row_damage saturation regression\n");
        return 1;
    }

    /* Regression: focus_ring_next/prev clamp forged len > MAX_FOCUS_PANES */
    srx_input__FocusRing8_t ring_forged = sn_input__focus_ring_new();
    for (uint32_t i = 0u; i < 8u; ++i) {
        (void)sn_input__focus_ring_push(&ring_forged, 10u + i);
    }
    ring_forged.len = 20u;
    ring_forged.index = 7u;
    if (sn_input__focus_ring_next(&ring_forged) != 10u || sn_input__focus_ring_prev(&ring_forged) != 17u) {
        fprintf(stderr, "focus_ring clamped wrap regression\n");
        return 1;
    }

    printf("OK wave3/pn_sbc C11 UBSan parity passed\n");
    return 0;
}
