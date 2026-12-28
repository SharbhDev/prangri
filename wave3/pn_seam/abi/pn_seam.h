#ifndef SRX_ABI_PN_SEAM_H
#define SRX_ABI_PN_SEAM_H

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

enum srx_arena__ArenaErr {
    SRX_ARENA__ARENAERR_ARENA__OUTOFMEMORY = 0u,
    SRX_ARENA__ARENAERR_ARENA__WRONGARENA = 1u,
    SRX_ARENA__ARENAERR_ARENA__OUTOFBOUNDS = 2u,
    SRX_ARENA__ARENAERR_ARENA__SIZEOVERFLOW = 3u
};

enum srx_epoch__EpochErr {
    SRX_EPOCH__EPOCHERR_EPOCH__TABLEFULL = 0u,
    SRX_EPOCH__EPOCHERR_EPOCH__INVALIDHANDLE = 1u
};

enum srx_intent__IntentErr {
    SRX_INTENT__INTENTERR_INTENT__QUEUEFULL = 0u,
    SRX_INTENT__INTENTERR_INTENT__REENTRANTDRAIN = 1u,
    SRX_INTENT__INTENTERR_INTENT__QUEUEEMPTY = 2u,
    SRX_INTENT__INTENTERR_INTENT__NOTDRAINING = 3u
};

typedef struct srx_arr_u8_4096 {
    uint8_t data[4096u];
} srx_arr_u8_4096_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_4096_t) == 4096u, "srx_arr_u8_4096_t size");

typedef struct srx_arena__FrameSlab4096 {
    uint32_t arena_id;
    uint32_t cursor;
    uint32_t peak;
    uint32_t resets;
    uint32_t oom_rejects;
    srx_arr_u8_4096_t buf;
} srx_arena__FrameSlab4096_t;
SRX_STATIC_ASSERT(sizeof(srx_arena__FrameSlab4096_t) == 4116u, "srx_arena__FrameSlab4096_t size");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, arena_id) == 0u, "srx_arena__FrameSlab4096_t.arena_id");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, cursor) == 4u, "srx_arena__FrameSlab4096_t.cursor");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, peak) == 8u, "srx_arena__FrameSlab4096_t.peak");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, resets) == 12u, "srx_arena__FrameSlab4096_t.resets");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, oom_rejects) == 16u, "srx_arena__FrameSlab4096_t.oom_rejects");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlab4096_t, buf) == 20u, "srx_arena__FrameSlab4096_t.buf");

typedef struct srx_arena__FrameSlice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_arena__FrameSlice_t;
SRX_STATIC_ASSERT(sizeof(srx_arena__FrameSlice_t) == 16u, "srx_arena__FrameSlice_t size");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlice_t, arena_id) == 0u, "srx_arena__FrameSlice_t.arena_id");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlice_t, offset) == 4u, "srx_arena__FrameSlice_t.offset");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlice_t, len) == 8u, "srx_arena__FrameSlice_t.len");
SRX_STATIC_ASSERT(offsetof(srx_arena__FrameSlice_t, reserved) == 12u, "srx_arena__FrameSlice_t.reserved");

typedef struct srx_arr_u32_64 {
    uint32_t data[64u];
} srx_arr_u32_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_64_t) == 256u, "srx_arr_u32_64_t size");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_epoch__ObserverTable64 {
    uint32_t workspace;
    uint32_t live_count;
    uint64_t total_reclaimed;
    srx_arr_u32_64_t panes;
    srx_arr_u32_64_t gens;
    srx_arr_u8_64_t live;
} srx_epoch__ObserverTable64_t;
SRX_STATIC_ASSERT(sizeof(srx_epoch__ObserverTable64_t) == 592u, "srx_epoch__ObserverTable64_t size");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, workspace) == 0u, "srx_epoch__ObserverTable64_t.workspace");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, live_count) == 4u, "srx_epoch__ObserverTable64_t.live_count");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, total_reclaimed) == 8u, "srx_epoch__ObserverTable64_t.total_reclaimed");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, panes) == 16u, "srx_epoch__ObserverTable64_t.panes");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, gens) == 272u, "srx_epoch__ObserverTable64_t.gens");
SRX_STATIC_ASSERT(offsetof(srx_epoch__ObserverTable64_t, live) == 528u, "srx_epoch__ObserverTable64_t.live");

typedef struct srx_intent__IntentItem {
    uint32_t op_tag;
    uint32_t payload;
} srx_intent__IntentItem_t;
SRX_STATIC_ASSERT(sizeof(srx_intent__IntentItem_t) == 8u, "srx_intent__IntentItem_t size");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentItem_t, op_tag) == 0u, "srx_intent__IntentItem_t.op_tag");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentItem_t, payload) == 4u, "srx_intent__IntentItem_t.payload");

typedef struct srx_arr_u32_256 {
    uint32_t data[256u];
} srx_arr_u32_256_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_256_t) == 1024u, "srx_arr_u32_256_t size");

typedef struct srx_intent__IntentRing256 {
    srx_arr_u32_256_t ops;
    srx_arr_u32_256_t payloads;
    uint32_t head;
    uint32_t tail;
    uint32_t len;
    uint8_t draining;
    uint64_t total_pushed;
    uint64_t total_drained;
    uint64_t rejected_full;
    uint64_t rejected_reentrant;
} srx_intent__IntentRing256_t;
SRX_STATIC_ASSERT(sizeof(srx_intent__IntentRing256_t) == 2096u, "srx_intent__IntentRing256_t size");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, ops) == 0u, "srx_intent__IntentRing256_t.ops");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, payloads) == 1024u, "srx_intent__IntentRing256_t.payloads");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, head) == 2048u, "srx_intent__IntentRing256_t.head");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, tail) == 2052u, "srx_intent__IntentRing256_t.tail");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, len) == 2056u, "srx_intent__IntentRing256_t.len");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, draining) == 2060u, "srx_intent__IntentRing256_t.draining");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, total_pushed) == 2064u, "srx_intent__IntentRing256_t.total_pushed");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, total_drained) == 2072u, "srx_intent__IntentRing256_t.total_drained");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, rejected_full) == 2080u, "srx_intent__IntentRing256_t.rejected_full");
SRX_STATIC_ASSERT(offsetof(srx_intent__IntentRing256_t, rejected_reentrant) == 2088u, "srx_intent__IntentRing256_t.rejected_reentrant");

srx_arena__FrameSlab4096_t sn_arena__frame_slab_new(uint32_t sn_v_arena_id);
uint32_t sn_arena__frame_slab_remaining(const srx_arena__FrameSlab4096_t * sn_v_a);
typedef struct srx_res_arena__FrameSlice_arena__ArenaErr {
    uint8_t is_ok;
    union {
        srx_arena__FrameSlice_t ok;
        uint64_t err;
    } data;
} srx_res_arena__FrameSlice_arena__ArenaErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_arena__FrameSlice_arena__ArenaErr_t) == 24u, "srx_res_arena__FrameSlice_arena__ArenaErr_t size");

srx_res_arena__FrameSlice_arena__ArenaErr_t sn_arena__frame_slab_alloc_zeroed(srx_arena__FrameSlab4096_t * sn_v_a, uint32_t sn_v_len);
typedef struct srx_res_u32_arena__ArenaErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_arena__ArenaErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_u32_arena__ArenaErr_t) == 16u, "srx_res_u32_arena__ArenaErr_t size");

srx_res_u32_arena__ArenaErr_t sn_arena__frame_slab_write_u8(srx_arena__FrameSlab4096_t * sn_v_a, srx_arena__FrameSlice_t sn_v_s, uint32_t sn_v_idx, uint8_t sn_v_val);
typedef struct srx_res_u8_arena__ArenaErr {
    uint8_t is_ok;
    union {
        uint8_t ok;
        uint64_t err;
    } data;
} srx_res_u8_arena__ArenaErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_u8_arena__ArenaErr_t) == 16u, "srx_res_u8_arena__ArenaErr_t size");

srx_res_u8_arena__ArenaErr_t sn_arena__frame_slab_read_u8(const srx_arena__FrameSlab4096_t * sn_v_a, srx_arena__FrameSlice_t sn_v_s, uint32_t sn_v_idx);
void sn_arena__frame_slab_reset(srx_arena__FrameSlab4096_t * sn_v_a);
srx_epoch__ObserverTable64_t sn_epoch__observer_table_new(uint32_t sn_v_workspace);
typedef struct srx_res_handle_u64_epoch__EpochErr {
    uint8_t is_ok;
    union {
        uint64_t ok;
        uint64_t err;
    } data;
} srx_res_handle_u64_epoch__EpochErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_handle_u64_epoch__EpochErr_t) == 16u, "srx_res_handle_u64_epoch__EpochErr_t size");

srx_res_handle_u64_epoch__EpochErr_t sn_epoch__observer_register(srx_epoch__ObserverTable64_t * sn_v_t, uint32_t sn_v_pane);
uint8_t sn_epoch__observer_is_live(const srx_epoch__ObserverTable64_t * sn_v_t, uint64_t sn_v_h);
uint32_t sn_epoch__observer_invalidate_pane(srx_epoch__ObserverTable64_t * sn_v_t, uint32_t sn_v_pane);
uint32_t sn_epoch__observer_morph_workspace(srx_epoch__ObserverTable64_t * sn_v_t, uint32_t sn_v_next_workspace);
srx_intent__IntentRing256_t sn_intent__intent_ring_new(void);
uint32_t sn_intent__intent_ring_len(const srx_intent__IntentRing256_t * sn_v_q);
typedef struct srx_res_u32_intent__IntentErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_intent__IntentErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_u32_intent__IntentErr_t) == 16u, "srx_res_u32_intent__IntentErr_t size");

srx_res_u32_intent__IntentErr_t sn_intent__intent_ring_push(srx_intent__IntentRing256_t * sn_v_q, uint32_t sn_v_op_tag, uint32_t sn_v_payload);
srx_res_u32_intent__IntentErr_t sn_intent__intent_ring_begin_drain(srx_intent__IntentRing256_t * sn_v_q);
typedef struct srx_res_intent__IntentItem_intent__IntentErr {
    uint8_t is_ok;
    union {
        srx_intent__IntentItem_t ok;
        uint64_t err;
    } data;
} srx_res_intent__IntentItem_intent__IntentErr_t;
SRX_STATIC_ASSERT(sizeof(srx_res_intent__IntentItem_intent__IntentErr_t) == 16u, "srx_res_intent__IntentItem_intent__IntentErr_t size");

srx_res_intent__IntentItem_intent__IntentErr_t sn_intent__intent_ring_pop(srx_intent__IntentRing256_t * sn_v_q);
uint32_t sn_intent__intent_ring_finish_drain(srx_intent__IntentRing256_t * sn_v_q);
uint32_t sn_seam_g11_ring_fifo_verify(void);
uint32_t sn_seam_slab_rw_verify(void);
uint32_t sn_seam_w4_morph_50_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_SEAM_H */
