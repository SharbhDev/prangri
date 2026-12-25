#include <stdint.h>
#include <stdio.h>
#include "abi/slab.h"

int main(void) {
    /* Power-of-two and alignment checks */
    if (sn_slab_is_power_of_two(0u) != 0u || sn_slab_is_power_of_two(3u) != 0u ||
        sn_slab_is_power_of_two(1u) == 0u || sn_slab_is_power_of_two(64u) == 0u ||
        sn_slab_is_power_of_two(4096u) == 0u) {
        fprintf(stderr, "power_of_two failed\n");
        return 1;
    }
    if (sn_slab_align_up(0u, 16u) != 0u || sn_slab_align_up(1u, 16u) != 16u ||
        sn_slab_align_up(16u, 16u) != 16u || sn_slab_align_up(17u, 8u) != 24u ||
        sn_slab_align_up(0xffffffffu, 16u) != 4294967296ULL) {
        fprintf(stderr, "align_up failed\n");
        return 1;
    }

    /* Handle table init clamping and alloc/validate/free/ABA/OOB */
    srx_SlabTableState_t clamped = sn_slab_table_init(100000u);
    if (clamped.capacity != 65536u || clamped.epoch != 1u || clamped.live_count != 0u) {
        fprintf(stderr, "table_init clamp failed\n");
        return 1;
    }

    srx_SlabTableState_t tbl = sn_slab_table_init(2u);
    srx_SlabAllocResult_t a0 = sn_slab_table_alloc(tbl, 7u, 1u);
    if (a0.status != SRX_SLABSTATUS_SLABOK || a0.handle.index != 0u ||
        a0.handle.generation != 1u || a0.handle.kind != 7u || a0.handle.flags != 1u) {
        fprintf(stderr, "alloc 0 failed\n");
        return 1;
    }
    srx_SlabAllocResult_t a1 = sn_slab_table_alloc(a0.state, 8u, 0u);
    if (a1.status != SRX_SLABSTATUS_SLABOK || a1.handle.index != 1u) {
        fprintf(stderr, "alloc 1 failed\n");
        return 1;
    }
    srx_SlabAllocResult_t full = sn_slab_table_alloc(a1.state, 9u, 0u);
    if (full.status != SRX_SLABSTATUS_SLABFULL || full.state.overflow_rejects != 1u) {
        fprintf(stderr, "table full check failed\n");
        return 1;
    }

    /* Validation: OK, OOB, not live, stale generation */
    if (sn_slab_table_validate_handle(full.state, a0.handle, 1u, 1u) != SRX_SLABSTATUS_SLABOK) {
        fprintf(stderr, "validate live handle failed\n");
        return 1;
    }
    srx_SlabHandlePod_t oob = a0.handle;
    oob.index = 2u;
    if (sn_slab_table_validate_handle(full.state, oob, 1u, 1u) != SRX_SLABSTATUS_SLABOUTOFBOUNDS) {
        fprintf(stderr, "validate OOB failed\n");
        return 1;
    }
    if (sn_slab_table_validate_handle(full.state, a0.handle, 1u, 0u) != SRX_SLABSTATUS_SLABNOTLIVE) {
        fprintf(stderr, "validate not-live failed\n");
        return 1;
    }
    if (sn_slab_table_validate_handle(full.state, a0.handle, 2u, 1u) != SRX_SLABSTATUS_SLABSTALEGENERATION) {
        fprintf(stderr, "validate stale gen failed\n");
        return 1;
    }

    /* Free errors and success */
    srx_SlabAllocResult_t bad_oob = sn_slab_table_free(full.state, oob, 1u, 1u);
    if (bad_oob.status != SRX_SLABSTATUS_SLABOUTOFBOUNDS || bad_oob.state.oob_rejects != 1u) {
        fprintf(stderr, "free OOB counter failed\n");
        return 1;
    }
    srx_SlabAllocResult_t bad_stale = sn_slab_table_free(bad_oob.state, a0.handle, 2u, 1u);
    if (bad_stale.status != SRX_SLABSTATUS_SLABSTALEGENERATION || bad_stale.state.stale_rejects != 1u) {
        fprintf(stderr, "free stale counter failed\n");
        return 1;
    }
    srx_SlabAllocResult_t freed = sn_slab_table_free(bad_stale.state, a0.handle, 1u, 1u);
    if (freed.status != SRX_SLABSTATUS_SLABOK || freed.state.live_count != 1u ||
        freed.state.free_count != 1u || freed.state.free_ops != 1u) {
        fprintf(stderr, "free ok failed\n");
        return 1;
    }

    /* O(1) epoch reset invalidates prior handles */
    srx_SlabTableState_t reset_tbl = sn_slab_table_reset_epoch(freed.state);
    if (reset_tbl.live_count != 0u || reset_tbl.free_count != 0u ||
        reset_tbl.next_bump_slot != 0u || reset_tbl.epoch != 2u ||
        reset_tbl.alloc_ops != 2u || reset_tbl.free_ops != 1u) {
        fprintf(stderr, "reset_epoch failed\n");
        return 1;
    }

    /* Aligned flat-slab arena bump, invalid align, OOM, and O(1) reset */
    srx_SlabArenaCursor_t cur = sn_slab_arena_init(3u, 128u);
    srx_SlabArenaAllocResult_t bad_align = sn_slab_arena_alloc_aligned(cur, 8u, 3u);
    if (bad_align.status != SRX_SLABSTATUS_SLABINVALIDALIGN) {
        fprintf(stderr, "invalid align check failed\n");
        return 1;
    }
    srx_SlabArenaAllocResult_t r1 = sn_slab_arena_alloc_aligned(cur, 5u, 1u);
    if (r1.status != SRX_SLABSTATUS_SLABOK || r1.region.byte_offset != 0u || r1.cursor.cursor_bytes != 5u) {
        fprintf(stderr, "arena alloc 1 failed\n");
        return 1;
    }
    srx_SlabArenaAllocResult_t r2 = sn_slab_arena_alloc_aligned(r1.cursor, 16u, 64u);
    if (r2.status != SRX_SLABSTATUS_SLABOK || r2.region.byte_offset != 64u ||
        r2.cursor.cursor_bytes != 80u || r2.cursor.peak_bytes != 80u ||
        sn_slab_region_valid(r2.region, 128u) == 0u) {
        fprintf(stderr, "arena alloc 2 failed\n");
        return 1;
    }
    srx_SlabArenaAllocResult_t oom = sn_slab_arena_alloc_aligned(r2.cursor, 64u, 16u);
    if (oom.status != SRX_SLABSTATUS_SLABOUTOFMEMORY || oom.cursor.oom_rejects != 1u) {
        fprintf(stderr, "arena OOM failed\n");
        return 1;
    }
    srx_SlabArenaCursor_t cur_r = sn_slab_arena_reset(oom.cursor);
    if (cur_r.cursor_bytes != 0u || cur_r.peak_bytes != 80u ||
        cur_r.reset_count != 1u || cur_r.oom_rejects != 1u) {
        fprintf(stderr, "arena reset failed\n");
        return 1;
    }

    /* Frame batch FNV-1a determinism */
    srx_MarshalFrameBatchPod_t b1 = sn_slab_marshal_frame_batch(120u, 64u, 1u, 4096u, 2u);
    srx_MarshalFrameBatchPod_t b2 = sn_slab_marshal_frame_batch(120u, 64u, 1u, 4096u, 2u);
    srx_MarshalFrameBatchPod_t b3 = sn_slab_marshal_frame_batch(121u, 64u, 1u, 4096u, 2u);
    if (b1.fnv1a64 != b2.fnv1a64 || b1.fnv1a64 == b3.fnv1a64 || b1.fnv1a64 == 0u) {
        fprintf(stderr, "marshal_frame_batch checksum failed\n");
        return 1;
    }

    /* Counter saturation in table and arena */
    srx_SlabTableState_t max_tbl = { 2u, 2u, 2u, 2u, 1ull, UINT64_MAX, UINT64_MAX, UINT64_MAX, UINT64_MAX, UINT64_MAX };
    srx_SlabAllocResult_t sat_full = sn_slab_table_alloc(max_tbl, 1u, 0u);
    if (sat_full.status != SRX_SLABSTATUS_SLABFULL || sat_full.state.overflow_rejects != UINT64_MAX) {
        fprintf(stderr, "table overflow_rejects saturation failed\n");
        return 1;
    }
    srx_SlabAllocResult_t sat_free = sn_slab_table_free(max_tbl, a0.handle, 1u, 1u);
    if (sat_free.status != SRX_SLABSTATUS_SLABOK || sat_free.state.free_ops != UINT64_MAX || sat_free.state.free_count != 2u) {
        fprintf(stderr, "table free counter saturation failed\n");
        return 1;
    }
    srx_SlabArenaCursor_t max_cur = { 3u, 128u, 0u, 0u, UINT32_MAX, UINT32_MAX, UINT32_MAX, 0u };
    srx_SlabArenaAllocResult_t sat_alloc = sn_slab_arena_alloc_aligned(max_cur, 8u, 8u);
    if (sat_alloc.status != SRX_SLABSTATUS_SLABOK || sat_alloc.cursor.alloc_count != UINT32_MAX) {
        fprintf(stderr, "arena alloc_count saturation failed\n");
        return 1;
    }
    srx_SlabArenaAllocResult_t sat_oom = sn_slab_arena_alloc_aligned(max_cur, 256u, 8u);
    if (sat_oom.status != SRX_SLABSTATUS_SLABOUTOFMEMORY || sat_oom.cursor.oom_rejects != UINT32_MAX) {
        fprintf(stderr, "arena oom_rejects saturation failed\n");
        return 1;
    }
    srx_SlabArenaCursor_t sat_rst = sn_slab_arena_reset(max_cur);
    if (sat_rst.reset_count != UINT32_MAX) {
        fprintf(stderr, "arena reset_count saturation failed\n");
        return 1;
    }

    printf("OK wave2/slab C11 UBSan parity passed\n");
    return 0;
}
