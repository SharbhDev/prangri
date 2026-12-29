#include <stdint.h>
#include <stdio.h>
#include "pn_seam.h"

int main(void) {
    /* Self-verifying Shulni package entry points */
    if (sn_seam_g11_ring_fifo_verify() != 1u) {
        fprintf(stderr, "seam_g11_ring_fifo_verify failed\n");
        return 1;
    }
    if (sn_seam_slab_rw_verify() != 1u) {
        fprintf(stderr, "seam_slab_rw_verify failed\n");
        return 1;
    }
    if (sn_seam_w4_morph_50_verify() != 1u) {
        fprintf(stderr, "seam_w4_morph_50_verify failed\n");
        return 1;
    }

    /* Direct C11 host calls on mutable IntentRing256 */
    srx_intent__IntentRing256_t q = sn_intent__intent_ring_new();
    srx_res_u32_intent__IntentErr_t p0 = sn_intent__intent_ring_push(&q, 1u, 100u);
    srx_res_u32_intent__IntentErr_t p1 = sn_intent__intent_ring_push(&q, 2u, 200u);
    if (p0.is_ok == 0u || p1.is_ok == 0u || sn_intent__intent_ring_len(&q) != 2u) {
        fprintf(stderr, "direct intent push failed\n");
        return 1;
    }
    srx_res_intent__IntentItem_intent__IntentErr_t bad_pop = sn_intent__intent_ring_pop(&q);
    if (bad_pop.is_ok != 0u) {
        fprintf(stderr, "pop without begin_drain must fail\n");
        return 1;
    }
    srx_res_u32_intent__IntentErr_t dr = sn_intent__intent_ring_begin_drain(&q);
    srx_res_intent__IntentItem_intent__IntentErr_t it0 = sn_intent__intent_ring_pop(&q);
    srx_res_intent__IntentItem_intent__IntentErr_t it1 = sn_intent__intent_ring_pop(&q);
    if (dr.is_ok == 0u || it0.is_ok == 0u || it0.data.ok.payload != 100u ||
        it1.is_ok == 0u || it1.data.ok.payload != 200u) {
        fprintf(stderr, "direct intent FIFO drain failed\n");
        return 1;
    }
    if (sn_intent__intent_ring_finish_drain(&q) != 0u) {
        fprintf(stderr, "intent finish_drain expected len=0\n");
        return 1;
    }

    /* Direct C11 host calls on mutable FrameSlab4096 */
    srx_arena__FrameSlab4096_t slab = sn_arena__frame_slab_new(3u);
    srx_res_arena__FrameSlice_arena__ArenaErr_t alloc = sn_arena__frame_slab_alloc_zeroed(&slab, 16u);
    if (alloc.is_ok == 0u || sn_arena__frame_slab_remaining(&slab) != 4080u) {
        fprintf(stderr, "direct slab alloc failed\n");
        return 1;
    }
    srx_res_u32_arena__ArenaErr_t wr = sn_arena__frame_slab_write_u8(&slab, alloc.data.ok, 7u, 0xABu);
    srx_res_u8_arena__ArenaErr_t rd = sn_arena__frame_slab_read_u8(&slab, alloc.data.ok, 7u);
    if (wr.is_ok == 0u || rd.is_ok == 0u || rd.data.ok != 0xABu) {
        fprintf(stderr, "direct slab read/write failed\n");
        return 1;
    }
    sn_arena__frame_slab_reset(&slab);
    if (slab.cursor != 0u || slab.peak != 16u || slab.resets != 1u) {
        fprintf(stderr, "direct slab reset failed\n");
        return 1;
    }

    /* Direct C11 host calls on ObserverTable64 with Handle<U64> */
    srx_epoch__ObserverTable64_t tbl = sn_epoch__observer_table_new(0u);
    srx_res_handle_u64_epoch__EpochErr_t h0 = sn_epoch__observer_register(&tbl, 1u);
    srx_res_handle_u64_epoch__EpochErr_t h1 = sn_epoch__observer_register(&tbl, 2u);
    if (h0.is_ok == 0u || h1.is_ok == 0u || sn_epoch__observer_is_live(&tbl, h0.data.ok) == 0u) {
        fprintf(stderr, "direct observer register failed\n");
        return 1;
    }
    if (sn_epoch__observer_invalidate_pane(&tbl, 1u) != 1u ||
        sn_epoch__observer_is_live(&tbl, h0.data.ok) != 0u ||
        sn_epoch__observer_is_live(&tbl, h1.data.ok) == 0u) {
        fprintf(stderr, "direct observer invalidate_pane failed\n");
        return 1;
    }
    if (sn_epoch__observer_morph_workspace(&tbl, 1u) != 1u ||
        sn_epoch__observer_is_live(&tbl, h1.data.ok) != 0u ||
        tbl.live_count != 0u || tbl.total_reclaimed != 2u) {
        fprintf(stderr, "direct observer morph_workspace failed\n");
        return 1;
    }

    /* Regression: forged slab.cursor > FRAME_SLAB_CAP must not underflow remaining or read OOB */
    srx_arena__FrameSlab4096_t forged_slab = sn_arena__frame_slab_new(9u);
    forged_slab.cursor = 5000u;
    if (sn_arena__frame_slab_remaining(&forged_slab) != 0u) {
        fprintf(stderr, "frame_slab_remaining underflowed on forged cursor\n");
        return 1;
    }
    srx_arena__FrameSlice_t oob_slice = {9u, 4096u, 4u, 0u};
    if (sn_arena__frame_slab_read_u8(&forged_slab, oob_slice, 0u).is_ok != 0u) {
        fprintf(stderr, "frame_slab_read_u8 allowed OOB access past FRAME_SLAB_CAP\n");
        return 1;
    }

    /* Regression: saturation across FrameSlab4096, ObserverTable64, and IntentRing256 */
    srx_arena__FrameSlab4096_t s_sat = sn_arena__frame_slab_new(11u);
    s_sat.oom_rejects = UINT32_MAX;
    s_sat.resets = UINT32_MAX;
    (void)sn_arena__frame_slab_alloc_zeroed(&s_sat, 5000u);
    sn_arena__frame_slab_reset(&s_sat);
    if (s_sat.oom_rejects != UINT32_MAX || s_sat.resets != UINT32_MAX) {
        fprintf(stderr, "frame_slab counter saturation failed\n");
        return 1;
    }

    srx_epoch__ObserverTable64_t t_sat = sn_epoch__observer_table_new(0u);
    (void)sn_epoch__observer_register(&t_sat, 1u);
    (void)sn_epoch__observer_register(&t_sat, 2u);
    t_sat.live_count = 0u;
    t_sat.total_reclaimed = UINT64_MAX;
    if (sn_epoch__observer_invalidate_pane(&t_sat, 1u) != 1u ||
        sn_epoch__observer_morph_workspace(&t_sat, 1u) != 1u ||
        t_sat.live_count != 0u || t_sat.total_reclaimed != UINT64_MAX) {
        fprintf(stderr, "observer_table forged live_count/reclaimed guard failed\n");
        return 1;
    }

    srx_intent__IntentRing256_t q_sat = sn_intent__intent_ring_new();
    q_sat.total_pushed = UINT64_MAX;
    q_sat.total_drained = UINT64_MAX;
    q_sat.rejected_full = UINT64_MAX;
    q_sat.rejected_reentrant = UINT64_MAX;
    (void)sn_intent__intent_ring_push(&q_sat, 1u, 2u);
    (void)sn_intent__intent_ring_begin_drain(&q_sat);
    (void)sn_intent__intent_ring_begin_drain(&q_sat);
    (void)sn_intent__intent_ring_pop(&q_sat);
    (void)sn_intent__intent_ring_finish_drain(&q_sat);
    q_sat.len = 256u;
    (void)sn_intent__intent_ring_push(&q_sat, 3u, 4u);
    if (q_sat.total_pushed != UINT64_MAX || q_sat.total_drained != UINT64_MAX ||
        q_sat.rejected_full != UINT64_MAX || q_sat.rejected_reentrant != UINT64_MAX) {
        fprintf(stderr, "intent_ring counter saturation failed\n");
        return 1;
    }

    printf("OK wave3/pn_seam C23 UBSan parity passed\n");
    return 0;
}
