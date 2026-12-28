#ifndef SRX_ABI_SEAM_H
#define SRX_ABI_SEAM_H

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

enum srx_SeamStatus {
    SRX_SEAMSTATUS_SEAMOK = 0u,
    SRX_SEAMSTATUS_SEAMQUEUEFULL = 1u,
    SRX_SEAMSTATUS_SEAMREENTRANTDRAIN = 2u,
    SRX_SEAMSTATUS_SEAMOUTOFMEMORY = 3u
};

enum srx_SeamPaneId {
    SRX_SEAMPANEID_PANERAIL = 0u,
    SRX_SEAMPANEID_PANEEDITOR = 1u,
    SRX_SEAMPANEID_PANEDIFF = 2u,
    SRX_SEAMPANEID_PANETERMINAL = 3u
};

typedef struct srx_IntentQueueState {
    uint32_t len;
    uint32_t cap;
    uint8_t draining;
    uint8_t pad0;
    uint16_t pad1;
    uint64_t total_pushed;
    uint64_t total_drained;
    uint64_t rejected_full;
    uint64_t rejected_reentrant;
} srx_IntentQueueState_t;
SRX_STATIC_ASSERT(sizeof(srx_IntentQueueState_t) == 48u, "srx_IntentQueueState_t size");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, len) == 0u, "srx_IntentQueueState_t.len");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, cap) == 4u, "srx_IntentQueueState_t.cap");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, draining) == 8u, "srx_IntentQueueState_t.draining");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, pad0) == 9u, "srx_IntentQueueState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, pad1) == 10u, "srx_IntentQueueState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, total_pushed) == 16u, "srx_IntentQueueState_t.total_pushed");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, total_drained) == 24u, "srx_IntentQueueState_t.total_drained");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, rejected_full) == 32u, "srx_IntentQueueState_t.rejected_full");
SRX_STATIC_ASSERT(offsetof(srx_IntentQueueState_t, rejected_reentrant) == 40u, "srx_IntentQueueState_t.rejected_reentrant");

typedef struct srx_IntentOpResult {
    srx_IntentQueueState_t state;
    uint32_t status;
    uint32_t pad0;
} srx_IntentOpResult_t;
SRX_STATIC_ASSERT(sizeof(srx_IntentOpResult_t) == 56u, "srx_IntentOpResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_IntentOpResult_t, state) == 0u, "srx_IntentOpResult_t.state");
SRX_STATIC_ASSERT(offsetof(srx_IntentOpResult_t, status) == 48u, "srx_IntentOpResult_t.status");
SRX_STATIC_ASSERT(offsetof(srx_IntentOpResult_t, pad0) == 52u, "srx_IntentOpResult_t.pad0");

typedef struct srx_FrameArenaState {
    uint64_t capacity;
    uint64_t used;
    uint64_t peak_used;
    uint64_t resets;
    uint64_t oom_rejects;
} srx_FrameArenaState_t;
SRX_STATIC_ASSERT(sizeof(srx_FrameArenaState_t) == 40u, "srx_FrameArenaState_t size");
SRX_STATIC_ASSERT(offsetof(srx_FrameArenaState_t, capacity) == 0u, "srx_FrameArenaState_t.capacity");
SRX_STATIC_ASSERT(offsetof(srx_FrameArenaState_t, used) == 8u, "srx_FrameArenaState_t.used");
SRX_STATIC_ASSERT(offsetof(srx_FrameArenaState_t, peak_used) == 16u, "srx_FrameArenaState_t.peak_used");
SRX_STATIC_ASSERT(offsetof(srx_FrameArenaState_t, resets) == 24u, "srx_FrameArenaState_t.resets");
SRX_STATIC_ASSERT(offsetof(srx_FrameArenaState_t, oom_rejects) == 32u, "srx_FrameArenaState_t.oom_rejects");

typedef struct srx_FrameAllocResult {
    srx_FrameArenaState_t state;
    uint64_t offset;
    uint32_t status;
    uint32_t pad0;
} srx_FrameAllocResult_t;
SRX_STATIC_ASSERT(sizeof(srx_FrameAllocResult_t) == 56u, "srx_FrameAllocResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_FrameAllocResult_t, state) == 0u, "srx_FrameAllocResult_t.state");
SRX_STATIC_ASSERT(offsetof(srx_FrameAllocResult_t, offset) == 40u, "srx_FrameAllocResult_t.offset");
SRX_STATIC_ASSERT(offsetof(srx_FrameAllocResult_t, status) == 48u, "srx_FrameAllocResult_t.status");
SRX_STATIC_ASSERT(offsetof(srx_FrameAllocResult_t, pad0) == 52u, "srx_FrameAllocResult_t.pad0");

typedef struct srx_PaneEpochState {
    uint64_t epoch_rail;
    uint64_t epoch_editor;
    uint64_t epoch_diff;
    uint64_t epoch_terminal;
    uint32_t workspace;
    uint32_t active_observers;
    uint64_t total_reclaimed;
} srx_PaneEpochState_t;
SRX_STATIC_ASSERT(sizeof(srx_PaneEpochState_t) == 48u, "srx_PaneEpochState_t size");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, epoch_rail) == 0u, "srx_PaneEpochState_t.epoch_rail");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, epoch_editor) == 8u, "srx_PaneEpochState_t.epoch_editor");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, epoch_diff) == 16u, "srx_PaneEpochState_t.epoch_diff");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, epoch_terminal) == 24u, "srx_PaneEpochState_t.epoch_terminal");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, workspace) == 32u, "srx_PaneEpochState_t.workspace");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, active_observers) == 36u, "srx_PaneEpochState_t.active_observers");
SRX_STATIC_ASSERT(offsetof(srx_PaneEpochState_t, total_reclaimed) == 40u, "srx_PaneEpochState_t.total_reclaimed");

typedef struct srx_RenderGuardState {
    uint64_t buffer_rev;
    uint64_t dormant_frames;
    uint64_t repaints_rail;
    uint64_t repaints_editor;
    uint64_t repaints_diff;
    uint64_t repaints_terminal;
    uint8_t ime_preedit_active;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t pad2;
} srx_RenderGuardState_t;
SRX_STATIC_ASSERT(sizeof(srx_RenderGuardState_t) == 56u, "srx_RenderGuardState_t size");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, buffer_rev) == 0u, "srx_RenderGuardState_t.buffer_rev");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, dormant_frames) == 8u, "srx_RenderGuardState_t.dormant_frames");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, repaints_rail) == 16u, "srx_RenderGuardState_t.repaints_rail");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, repaints_editor) == 24u, "srx_RenderGuardState_t.repaints_editor");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, repaints_diff) == 32u, "srx_RenderGuardState_t.repaints_diff");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, repaints_terminal) == 40u, "srx_RenderGuardState_t.repaints_terminal");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, ime_preedit_active) == 48u, "srx_RenderGuardState_t.ime_preedit_active");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, pad0) == 49u, "srx_RenderGuardState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, pad1) == 50u, "srx_RenderGuardState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_RenderGuardState_t, pad2) == 52u, "srx_RenderGuardState_t.pad2");

srx_IntentQueueState_t sn_intent_queue_init(void);
srx_IntentOpResult_t sn_intent_queue_push(srx_IntentQueueState_t sn_v_st);
srx_IntentOpResult_t sn_intent_queue_begin_drain(srx_IntentQueueState_t sn_v_st);
srx_IntentQueueState_t sn_intent_queue_finish_drain(srx_IntentQueueState_t sn_v_st, uint32_t sn_v_drained_count);
srx_FrameArenaState_t sn_frame_arena_init(uint64_t sn_v_capacity);
srx_FrameAllocResult_t sn_frame_arena_alloc(srx_FrameArenaState_t sn_v_st, uint64_t sn_v_bytes);
srx_FrameArenaState_t sn_frame_arena_reset(srx_FrameArenaState_t sn_v_st);
srx_PaneEpochState_t sn_epoch_init(uint32_t sn_v_workspace);
srx_PaneEpochState_t sn_epoch_register_observer(srx_PaneEpochState_t sn_v_st);
srx_PaneEpochState_t sn_epoch_invalidate_pane(srx_PaneEpochState_t sn_v_st, uint32_t sn_v_pane, uint32_t sn_v_pane_observers);
srx_PaneEpochState_t sn_epoch_morph_workspace(srx_PaneEpochState_t sn_v_st, uint32_t sn_v_next_workspace);
srx_PaneEpochState_t sn_epoch_simulate_morphs(uint32_t sn_v_morphs, uint32_t sn_v_observers_per_morph);
srx_RenderGuardState_t sn_guard_init(void);
srx_RenderGuardState_t sn_guard_begin_ime_preedit(srx_RenderGuardState_t sn_v_st);
srx_RenderGuardState_t sn_guard_commit_ime_preedit(srx_RenderGuardState_t sn_v_st);
srx_RenderGuardState_t sn_guard_record_edit(srx_RenderGuardState_t sn_v_st);
srx_RenderGuardState_t sn_guard_record_pane_repaint(srx_RenderGuardState_t sn_v_st, uint32_t sn_v_pane);
srx_RenderGuardState_t sn_guard_record_frame(srx_RenderGuardState_t sn_v_st, uint32_t sn_v_panes_repainted);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_SEAM_H */
