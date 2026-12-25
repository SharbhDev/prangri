/*
 * Wave 2 Prangri StranglerSeam state-machine parity harness (strict ISO C11).
 * Verifies wave2/seam/seam.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracle (pn-seam, G11, W4, VER-SURF-26).
 */

#include "seam.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_IntentQueueState_t) == 48u, "IntentQueueState size");
_Static_assert(sizeof(srx_IntentOpResult_t) == 56u, "IntentOpResult size");
_Static_assert(sizeof(srx_FrameArenaState_t) == 40u, "FrameArenaState size");
_Static_assert(sizeof(srx_FrameAllocResult_t) == 56u, "FrameAllocResult size");
_Static_assert(sizeof(srx_PaneEpochState_t) == 48u, "PaneEpochState size");
_Static_assert(sizeof(srx_RenderGuardState_t) == 56u, "RenderGuardState size");

static int check_intent_queue(void) {
    srx_IntentQueueState_t q = sn_intent_queue_init();
    uint32_t i = 0u;
    if (q.len != 0u || q.cap != 256u || q.draining != 0u) {
        fprintf(stderr, "intent queue init mismatch\n");
        return 1;
    }

    for (i = 0u; i < 256u; ++i) {
        srx_IntentOpResult_t res = sn_intent_queue_push(q);
        if (res.status != SRX_SEAMSTATUS_SEAMOK) {
            fprintf(stderr, "intent queue push %u failed\n", i);
            return 1;
        }
        q = res.state;
    }
    if (q.len != 256u || q.total_pushed != 256ull) {
        fprintf(stderr, "intent queue full count mismatch\n");
        return 1;
    }

    srx_IntentOpResult_t overflow = sn_intent_queue_push(q);
    if (overflow.status != SRX_SEAMSTATUS_SEAMQUEUEFULL
        || overflow.state.len != 256u
        || overflow.state.rejected_full != 1ull) {
        fprintf(stderr, "intent queue overflow mismatch\n");
        return 1;
    }
    q = overflow.state;

    srx_IntentOpResult_t d1 = sn_intent_queue_begin_drain(q);
    if (d1.status != SRX_SEAMSTATUS_SEAMOK || d1.state.draining != 1u) {
        fprintf(stderr, "intent queue begin_drain mismatch\n");
        return 1;
    }
    srx_IntentOpResult_t d_re = sn_intent_queue_begin_drain(d1.state);
    if (d_re.status != SRX_SEAMSTATUS_SEAMREENTRANTDRAIN
        || d_re.state.rejected_reentrant != 1ull) {
        fprintf(stderr, "intent queue re-entrant drain not rejected\n");
        return 1;
    }
    q = sn_intent_queue_finish_drain(d_re.state, 10u);
    if (q.draining != 0u || q.len != 246u || q.total_drained != 10ull) {
        fprintf(stderr, "intent queue finish_drain mismatch\n");
        return 1;
    }
    srx_IntentOpResult_t d2 = sn_intent_queue_begin_drain(q);
    if (d2.status != SRX_SEAMSTATUS_SEAMOK) {
        fprintf(stderr, "intent queue second drain failed\n");
        return 1;
    }
    return 0;
}

static int check_frame_arena(void) {
    srx_FrameArenaState_t a = sn_frame_arena_init(256ull);
    srx_FrameAllocResult_t r1 = sn_frame_arena_alloc(a, 64ull);
    if (r1.status != SRX_SEAMSTATUS_SEAMOK || r1.offset != 0ull || r1.state.used != 64ull) {
        fprintf(stderr, "arena alloc 1 mismatch\n");
        return 1;
    }
    srx_FrameAllocResult_t r2 = sn_frame_arena_alloc(r1.state, 128ull);
    if (r2.status != SRX_SEAMSTATUS_SEAMOK || r2.offset != 64ull || r2.state.used != 192ull) {
        fprintf(stderr, "arena alloc 2 mismatch\n");
        return 1;
    }
    srx_FrameAllocResult_t oom = sn_frame_arena_alloc(r2.state, UINT64_MAX);
    if (oom.status != SRX_SEAMSTATUS_SEAMOUTOFMEMORY
        || oom.state.used != 192ull
        || oom.state.oom_rejects != 1ull) {
        fprintf(stderr, "arena overflow guard mismatch\n");
        return 1;
    }
    srx_FrameArenaState_t reset = sn_frame_arena_reset(oom.state);
    if (reset.used != 0ull || reset.peak_used != 192ull || reset.resets != 1ull) {
        fprintf(stderr, "arena reset mismatch\n");
        return 1;
    }
    /* Regression: frame_arena_alloc must not underflow when used > capacity */
    srx_FrameArenaState_t over = { 256ull, 512ull, 512ull, 0ull, 0ull };
    srx_FrameAllocResult_t rej = sn_frame_arena_alloc(over, 1ull);
    if (rej.status != SRX_SEAMSTATUS_SEAMOUTOFMEMORY || rej.state.oom_rejects != 1ull) {
        fprintf(stderr, "frame_arena_alloc underflowed when used > capacity\n");
        return 1;
    }
    return 0;
}

static int check_epoch_arena(void) {
    srx_PaneEpochState_t st = sn_epoch_simulate_morphs(50u, 4u);
    if (st.active_observers != 4u
        || st.total_reclaimed != 200ull
        || st.epoch_rail != 51ull
        || st.epoch_editor != 51ull
        || st.epoch_diff != 51ull
        || st.epoch_terminal != 51ull) {
        fprintf(stderr, "epoch 50-morph mismatch: obs=%u rec=%llu rail=%llu\n",
            st.active_observers,
            (unsigned long long)st.total_reclaimed,
            (unsigned long long)st.epoch_rail);
        return 1;
    }

    srx_PaneEpochState_t inv = sn_epoch_invalidate_pane(st, SRX_SEAMPANEID_PANEDIFF, 2u);
    if (inv.epoch_diff != 52ull
        || inv.epoch_rail != 51ull
        || inv.epoch_editor != 51ull
        || inv.epoch_terminal != 51ull
        || inv.active_observers != 2u
        || inv.total_reclaimed != 202ull) {
        fprintf(stderr, "epoch single-pane invalidation mismatch\n");
        return 1;
    }
    return 0;
}

static int check_render_guard(void) {
    srx_RenderGuardState_t g = sn_guard_init();
    g = sn_guard_record_edit(g);
    if (g.buffer_rev != 1ull) {
        fprintf(stderr, "guard idle edit mismatch\n");
        return 1;
    }
    g = sn_guard_begin_ime_preedit(g);
    g = sn_guard_record_edit(g);
    if (g.ime_preedit_active != 1u || g.buffer_rev != 1ull) {
        fprintf(stderr, "guard IME freeze mismatch\n");
        return 1;
    }
    g = sn_guard_commit_ime_preedit(g);
    if (g.ime_preedit_active != 0u || g.buffer_rev != 2ull) {
        fprintf(stderr, "guard IME commit mismatch\n");
        return 1;
    }
    g = sn_guard_record_pane_repaint(g, SRX_SEAMPANEID_PANEEDITOR);
    g = sn_guard_record_pane_repaint(g, SRX_SEAMPANEID_PANEEDITOR);
    g = sn_guard_record_frame(g, 1u);
    g = sn_guard_record_frame(g, 0u);
    if (g.repaints_editor != 2ull
        || g.repaints_rail != 0ull
        || g.repaints_diff != 0ull
        || g.repaints_terminal != 0ull
        || g.dormant_frames != 1ull) {
        fprintf(stderr, "guard repaint/dormant mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_intent_queue() != 0) { return 1; }
    if (check_frame_arena() != 0) { return 1; }
    if (check_epoch_arena() != 0) { return 1; }
    if (check_render_guard() != 0) { return 1; }
    printf("OK wave2/seam C11 UBSan parity passed\n");
    return 0;
}
