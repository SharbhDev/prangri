#ifndef SRX_ABI_SLAB_H
#define SRX_ABI_SLAB_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

#ifndef SRX_STATIC_ASSERT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define SRX_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifndef SRX_ZERO_INIT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_ZERO_INIT {}
#else
#define SRX_ZERO_INIT {0}
#endif
#endif

#ifndef SRX_SLICE_LIT
#ifdef __cplusplus
#define SRX_SLICE_LIT(len_u) srx_slice_t{0u, 0u, (len_u), 0u}
#else
#define SRX_SLICE_LIT(len_u) (srx_slice_t){0u, 0u, (len_u), 0u}
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#ifndef SRX_SLICE_T_DEFINED
#define SRX_SLICE_T_DEFINED
typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
SRX_STATIC_ASSERT(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
SRX_STATIC_ASSERT(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");
#endif

enum srx_SlabStatus {
    SRX_SLABSTATUS_SLABOK = 0u,
    SRX_SLABSTATUS_SLABFULL = 1u,
    SRX_SLABSTATUS_SLABOUTOFBOUNDS = 2u,
    SRX_SLABSTATUS_SLABSTALEGENERATION = 3u,
    SRX_SLABSTATUS_SLABNOTLIVE = 4u,
    SRX_SLABSTATUS_SLABINVALIDALIGN = 5u,
    SRX_SLABSTATUS_SLABOUTOFMEMORY = 6u
};

typedef struct srx_SlabHandlePod {
    uint32_t index;
    uint32_t generation;
    uint16_t kind;
    uint16_t flags;
    uint32_t reserved;
} srx_SlabHandlePod_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabHandlePod_t) == 16u, "srx_SlabHandlePod_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabHandlePod_t, index) == 0u, "srx_SlabHandlePod_t.index");
SRX_STATIC_ASSERT(offsetof(srx_SlabHandlePod_t, generation) == 4u, "srx_SlabHandlePod_t.generation");
SRX_STATIC_ASSERT(offsetof(srx_SlabHandlePod_t, kind) == 8u, "srx_SlabHandlePod_t.kind");
SRX_STATIC_ASSERT(offsetof(srx_SlabHandlePod_t, flags) == 10u, "srx_SlabHandlePod_t.flags");
SRX_STATIC_ASSERT(offsetof(srx_SlabHandlePod_t, reserved) == 12u, "srx_SlabHandlePod_t.reserved");

typedef struct srx_SlabRegionPod {
    uint32_t arena_id;
    uint32_t byte_offset;
    uint32_t byte_len;
    uint32_t align_bytes;
} srx_SlabRegionPod_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabRegionPod_t) == 16u, "srx_SlabRegionPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabRegionPod_t, arena_id) == 0u, "srx_SlabRegionPod_t.arena_id");
SRX_STATIC_ASSERT(offsetof(srx_SlabRegionPod_t, byte_offset) == 4u, "srx_SlabRegionPod_t.byte_offset");
SRX_STATIC_ASSERT(offsetof(srx_SlabRegionPod_t, byte_len) == 8u, "srx_SlabRegionPod_t.byte_len");
SRX_STATIC_ASSERT(offsetof(srx_SlabRegionPod_t, align_bytes) == 12u, "srx_SlabRegionPod_t.align_bytes");

typedef struct srx_SlabTableState {
    uint32_t capacity;
    uint32_t live_count;
    uint32_t free_count;
    uint32_t next_bump_slot;
    uint64_t epoch;
    uint64_t alloc_ops;
    uint64_t free_ops;
    uint64_t stale_rejects;
    uint64_t oob_rejects;
    uint64_t overflow_rejects;
} srx_SlabTableState_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabTableState_t) == 64u, "srx_SlabTableState_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, capacity) == 0u, "srx_SlabTableState_t.capacity");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, live_count) == 4u, "srx_SlabTableState_t.live_count");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, free_count) == 8u, "srx_SlabTableState_t.free_count");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, next_bump_slot) == 12u, "srx_SlabTableState_t.next_bump_slot");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, epoch) == 16u, "srx_SlabTableState_t.epoch");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, alloc_ops) == 24u, "srx_SlabTableState_t.alloc_ops");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, free_ops) == 32u, "srx_SlabTableState_t.free_ops");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, stale_rejects) == 40u, "srx_SlabTableState_t.stale_rejects");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, oob_rejects) == 48u, "srx_SlabTableState_t.oob_rejects");
SRX_STATIC_ASSERT(offsetof(srx_SlabTableState_t, overflow_rejects) == 56u, "srx_SlabTableState_t.overflow_rejects");

typedef struct srx_SlabAllocResult {
    srx_SlabTableState_t state;
    srx_SlabHandlePod_t handle;
    uint32_t status;
    uint32_t pad0;
} srx_SlabAllocResult_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabAllocResult_t) == 88u, "srx_SlabAllocResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabAllocResult_t, state) == 0u, "srx_SlabAllocResult_t.state");
SRX_STATIC_ASSERT(offsetof(srx_SlabAllocResult_t, handle) == 64u, "srx_SlabAllocResult_t.handle");
SRX_STATIC_ASSERT(offsetof(srx_SlabAllocResult_t, status) == 80u, "srx_SlabAllocResult_t.status");
SRX_STATIC_ASSERT(offsetof(srx_SlabAllocResult_t, pad0) == 84u, "srx_SlabAllocResult_t.pad0");

typedef struct srx_SlabArenaCursor {
    uint32_t arena_id;
    uint32_t cap_bytes;
    uint32_t cursor_bytes;
    uint32_t peak_bytes;
    uint32_t alloc_count;
    uint32_t reset_count;
    uint32_t oom_rejects;
    uint32_t pad0;
} srx_SlabArenaCursor_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabArenaCursor_t) == 32u, "srx_SlabArenaCursor_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, arena_id) == 0u, "srx_SlabArenaCursor_t.arena_id");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, cap_bytes) == 4u, "srx_SlabArenaCursor_t.cap_bytes");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, cursor_bytes) == 8u, "srx_SlabArenaCursor_t.cursor_bytes");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, peak_bytes) == 12u, "srx_SlabArenaCursor_t.peak_bytes");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, alloc_count) == 16u, "srx_SlabArenaCursor_t.alloc_count");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, reset_count) == 20u, "srx_SlabArenaCursor_t.reset_count");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, oom_rejects) == 24u, "srx_SlabArenaCursor_t.oom_rejects");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaCursor_t, pad0) == 28u, "srx_SlabArenaCursor_t.pad0");

typedef struct srx_SlabArenaAllocResult {
    srx_SlabArenaCursor_t cursor;
    srx_SlabRegionPod_t region;
    uint32_t status;
    uint32_t pad0;
} srx_SlabArenaAllocResult_t;
SRX_STATIC_ASSERT(sizeof(srx_SlabArenaAllocResult_t) == 56u, "srx_SlabArenaAllocResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaAllocResult_t, cursor) == 0u, "srx_SlabArenaAllocResult_t.cursor");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaAllocResult_t, region) == 32u, "srx_SlabArenaAllocResult_t.region");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaAllocResult_t, status) == 48u, "srx_SlabArenaAllocResult_t.status");
SRX_STATIC_ASSERT(offsetof(srx_SlabArenaAllocResult_t, pad0) == 52u, "srx_SlabArenaAllocResult_t.pad0");

typedef struct srx_MarshalFrameBatchPod {
    uint64_t frame_seq;
    uint32_t op_count;
    uint32_t dirty_panes;
    uint32_t slab_bytes_used;
    uint32_t handle_epoch_lo;
    uint64_t fnv1a64;
} srx_MarshalFrameBatchPod_t;
SRX_STATIC_ASSERT(sizeof(srx_MarshalFrameBatchPod_t) == 32u, "srx_MarshalFrameBatchPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, frame_seq) == 0u, "srx_MarshalFrameBatchPod_t.frame_seq");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, op_count) == 8u, "srx_MarshalFrameBatchPod_t.op_count");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, dirty_panes) == 12u, "srx_MarshalFrameBatchPod_t.dirty_panes");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, slab_bytes_used) == 16u, "srx_MarshalFrameBatchPod_t.slab_bytes_used");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, handle_epoch_lo) == 20u, "srx_MarshalFrameBatchPod_t.handle_epoch_lo");
SRX_STATIC_ASSERT(offsetof(srx_MarshalFrameBatchPod_t, fnv1a64) == 24u, "srx_MarshalFrameBatchPod_t.fnv1a64");

uint8_t sn_slab_is_power_of_two(uint32_t sn_v_v);
uint64_t sn_slab_align_up(uint32_t sn_v_offset, uint32_t sn_v_align);
srx_SlabTableState_t sn_slab_table_init(uint32_t sn_v_capacity);
srx_SlabAllocResult_t sn_slab_table_alloc(srx_SlabTableState_t sn_v_st, uint16_t sn_v_kind, uint16_t sn_v_flags);
uint32_t sn_slab_table_validate_handle(srx_SlabTableState_t sn_v_st, srx_SlabHandlePod_t sn_v_h, uint32_t sn_v_slot_gen, uint8_t sn_v_slot_live);
srx_SlabAllocResult_t sn_slab_table_free(srx_SlabTableState_t sn_v_st, srx_SlabHandlePod_t sn_v_h, uint32_t sn_v_slot_gen, uint8_t sn_v_slot_live);
srx_SlabTableState_t sn_slab_table_reset_epoch(srx_SlabTableState_t sn_v_st);
srx_SlabArenaCursor_t sn_slab_arena_init(uint32_t sn_v_arena_id, uint32_t sn_v_cap_bytes);
srx_SlabArenaAllocResult_t sn_slab_arena_alloc_aligned(srx_SlabArenaCursor_t sn_v_cur, uint32_t sn_v_byte_len, uint32_t sn_v_align_bytes);
srx_SlabArenaCursor_t sn_slab_arena_reset(srx_SlabArenaCursor_t sn_v_cur);
uint8_t sn_slab_region_valid(srx_SlabRegionPod_t sn_v_reg, uint32_t sn_v_cap_bytes);
srx_MarshalFrameBatchPod_t sn_slab_marshal_frame_batch(uint64_t sn_v_frame_seq, uint32_t sn_v_op_count, uint32_t sn_v_dirty_panes, uint32_t sn_v_slab_bytes_used, uint32_t sn_v_handle_epoch_lo);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_SLAB_H */
