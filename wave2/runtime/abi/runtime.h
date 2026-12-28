#ifndef SRX_ABI_RUNTIME_H
#define SRX_ABI_RUNTIME_H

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

enum srx_PacingMode {
    SRX_PACINGMODE_MODEINTERACTIVE120HZ = 0u,
    SRX_PACINGMODE_MODESTREAM15HZ = 1u,
    SRX_PACINGMODE_MODEWALLBOARD2HZ = 2u,
    SRX_PACINGMODE_MODEDORMANT0HZ = 3u
};

enum srx_WebBackend {
    SRX_WEBBACKEND_WEBGPU = 0u,
    SRX_WEBBACKEND_CANVAS2DFALLBACK = 1u
};

enum srx_FallbackReason {
    SRX_FALLBACKREASON_REASONNONE = 0u,
    SRX_FALLBACKREASON_REASONNONAVIGATORGPU = 1u,
    SRX_FALLBACKREASON_REASONADAPTERINITFAILED = 2u,
    SRX_FALLBACKREASON_REASONDEVICELOSTTWICE = 3u,
    SRX_FALLBACKREASON_REASONUSERFORCED = 4u
};

typedef struct srx_FramePacerState {
    uint32_t mode;
    uint32_t idle_timers;
    uint64_t last_present_us;
    uint64_t frames_presented;
    uint8_t dirty;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t pad2;
} srx_FramePacerState_t;
SRX_STATIC_ASSERT(sizeof(srx_FramePacerState_t) == 32u, "srx_FramePacerState_t size");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, mode) == 0u, "srx_FramePacerState_t.mode");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, idle_timers) == 4u, "srx_FramePacerState_t.idle_timers");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, last_present_us) == 8u, "srx_FramePacerState_t.last_present_us");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, frames_presented) == 16u, "srx_FramePacerState_t.frames_presented");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, dirty) == 24u, "srx_FramePacerState_t.dirty");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, pad0) == 25u, "srx_FramePacerState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, pad1) == 26u, "srx_FramePacerState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_FramePacerState_t, pad2) == 28u, "srx_FramePacerState_t.pad2");

typedef struct srx_FailoverState {
    uint32_t backend;
    uint32_t losses;
    uint32_t atlas_rebuilds;
    uint32_t reason;
    uint64_t last_failover_ms;
    uint8_t session_intact;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t pad2;
} srx_FailoverState_t;
SRX_STATIC_ASSERT(sizeof(srx_FailoverState_t) == 32u, "srx_FailoverState_t size");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, backend) == 0u, "srx_FailoverState_t.backend");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, losses) == 4u, "srx_FailoverState_t.losses");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, atlas_rebuilds) == 8u, "srx_FailoverState_t.atlas_rebuilds");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, reason) == 12u, "srx_FailoverState_t.reason");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, last_failover_ms) == 16u, "srx_FailoverState_t.last_failover_ms");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, session_intact) == 24u, "srx_FailoverState_t.session_intact");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, pad0) == 25u, "srx_FailoverState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, pad1) == 26u, "srx_FailoverState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_FailoverState_t, pad2) == 28u, "srx_FailoverState_t.pad2");

typedef struct srx_A11yCoalescerState {
    uint8_t has_flushed;
    uint8_t has_pending;
    uint16_t pad0;
    uint32_t pad1;
    uint64_t last_flush_ms;
    uint64_t flushed_commits;
    uint64_t coalesced_drops;
} srx_A11yCoalescerState_t;
SRX_STATIC_ASSERT(sizeof(srx_A11yCoalescerState_t) == 32u, "srx_A11yCoalescerState_t size");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, has_flushed) == 0u, "srx_A11yCoalescerState_t.has_flushed");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, has_pending) == 1u, "srx_A11yCoalescerState_t.has_pending");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, pad0) == 2u, "srx_A11yCoalescerState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, pad1) == 4u, "srx_A11yCoalescerState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, last_flush_ms) == 8u, "srx_A11yCoalescerState_t.last_flush_ms");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, flushed_commits) == 16u, "srx_A11yCoalescerState_t.flushed_commits");
SRX_STATIC_ASSERT(offsetof(srx_A11yCoalescerState_t, coalesced_drops) == 24u, "srx_A11yCoalescerState_t.coalesced_drops");

typedef struct srx_OledShiftPod {
    int32_t dx;
    int32_t dy;
} srx_OledShiftPod_t;
SRX_STATIC_ASSERT(sizeof(srx_OledShiftPod_t) == 8u, "srx_OledShiftPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_OledShiftPod_t, dx) == 0u, "srx_OledShiftPod_t.dx");
SRX_STATIC_ASSERT(offsetof(srx_OledShiftPod_t, dy) == 4u, "srx_OledShiftPod_t.dy");

typedef struct srx_GpuRecoveryState {
    uint64_t window_start_ms;
    uint32_t resets_in_window;
    uint32_t wal_flushes;
    uint8_t software_fallback;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t pad2;
} srx_GpuRecoveryState_t;
SRX_STATIC_ASSERT(sizeof(srx_GpuRecoveryState_t) == 24u, "srx_GpuRecoveryState_t size");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, window_start_ms) == 0u, "srx_GpuRecoveryState_t.window_start_ms");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, resets_in_window) == 8u, "srx_GpuRecoveryState_t.resets_in_window");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, wal_flushes) == 12u, "srx_GpuRecoveryState_t.wal_flushes");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, software_fallback) == 16u, "srx_GpuRecoveryState_t.software_fallback");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, pad0) == 17u, "srx_GpuRecoveryState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, pad1) == 18u, "srx_GpuRecoveryState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_GpuRecoveryState_t, pad2) == 20u, "srx_GpuRecoveryState_t.pad2");

uint64_t sn_pacer_min_interval_us(uint32_t sn_v_mode);
srx_FramePacerState_t sn_pacer_init(uint32_t sn_v_mode);
srx_FramePacerState_t sn_pacer_mark_dirty(srx_FramePacerState_t sn_v_state);
uint8_t sn_pacer_should_render(srx_FramePacerState_t sn_v_state, uint64_t sn_v_now_us);
srx_FramePacerState_t sn_pacer_record_present(srx_FramePacerState_t sn_v_state, uint64_t sn_v_now_us);
uint64_t sn_pacer_simulate_frames(uint32_t sn_v_mode, uint32_t sn_v_steps, uint64_t sn_v_step_us);
srx_FailoverState_t sn_failover_init(void);
srx_FailoverState_t sn_failover_on_no_gpu(srx_FailoverState_t sn_v_state);
srx_FailoverState_t sn_failover_on_device_lost(srx_FailoverState_t sn_v_state, uint64_t sn_v_recovery_ms);
srx_A11yCoalescerState_t sn_a11y_init(void);
srx_A11yCoalescerState_t sn_a11y_push_input(srx_A11yCoalescerState_t sn_v_state);
srx_A11yCoalescerState_t sn_a11y_push_stream(srx_A11yCoalescerState_t sn_v_state, uint64_t sn_v_now_ms);
srx_A11yCoalescerState_t sn_a11y_poll_stream(srx_A11yCoalescerState_t sn_v_state, uint64_t sn_v_now_ms);
uint8_t sn_a11y_check_buffer_rev(uint64_t sn_v_expected_rev, uint64_t sn_v_current_rev);
int32_t sn_oled_tri_wave(int32_t sn_v_p);
int32_t sn_oled_clamp_symmetric(int32_t sn_v_v, int32_t sn_v_lim);
srx_OledShiftPod_t sn_tv_oled_shift(uint64_t sn_v_tick, uint32_t sn_v_width, uint32_t sn_v_height);
srx_GpuRecoveryState_t sn_recovery_init(void);
srx_GpuRecoveryState_t sn_recovery_on_device_lost(srx_GpuRecoveryState_t sn_v_state, uint64_t sn_v_now_ms);
uint8_t sn_overlay_is_webview_occluded(uint8_t sn_v_has_webview, uint8_t sn_v_has_safety_modal);
uint8_t sn_overlay_blocks_global_shortcut(uint8_t sn_v_has_safety_modal);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_RUNTIME_H */
