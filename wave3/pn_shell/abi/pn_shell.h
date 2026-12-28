#ifndef SRX_ABI_PN_SHELL_H
#define SRX_ABI_PN_SHELL_H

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

typedef struct srx_gates__GateSuiteState {
    uint32_t recorded_mask;
    uint32_t passed_mask;
    uint32_t hard_fail_mask;
    uint32_t total_gates;
} srx_gates__GateSuiteState_t;
SRX_STATIC_ASSERT(sizeof(srx_gates__GateSuiteState_t) == 16u, "srx_gates__GateSuiteState_t size");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteState_t, recorded_mask) == 0u, "srx_gates__GateSuiteState_t.recorded_mask");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteState_t, passed_mask) == 4u, "srx_gates__GateSuiteState_t.passed_mask");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteState_t, hard_fail_mask) == 8u, "srx_gates__GateSuiteState_t.hard_fail_mask");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteState_t, total_gates) == 12u, "srx_gates__GateSuiteState_t.total_gates");

typedef struct srx_gates__GateSuiteVerdict {
    uint32_t total_gates;
    uint32_t passed_count;
    uint32_t failed_count;
    uint8_t tier0_pass;
    uint8_t hard_fail_breached;
    uint8_t all_passed;
} srx_gates__GateSuiteVerdict_t;
SRX_STATIC_ASSERT(sizeof(srx_gates__GateSuiteVerdict_t) == 16u, "srx_gates__GateSuiteVerdict_t size");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, total_gates) == 0u, "srx_gates__GateSuiteVerdict_t.total_gates");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, passed_count) == 4u, "srx_gates__GateSuiteVerdict_t.passed_count");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, failed_count) == 8u, "srx_gates__GateSuiteVerdict_t.failed_count");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, tier0_pass) == 12u, "srx_gates__GateSuiteVerdict_t.tier0_pass");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, hard_fail_breached) == 13u, "srx_gates__GateSuiteVerdict_t.hard_fail_breached");
SRX_STATIC_ASSERT(offsetof(srx_gates__GateSuiteVerdict_t, all_passed) == 14u, "srx_gates__GateSuiteVerdict_t.all_passed");

typedef struct srx_modals__ModalBoundsPod {
    int32_t x;
    int32_t y;
    uint32_t w;
    uint32_t h;
} srx_modals__ModalBoundsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_modals__ModalBoundsPod_t) == 16u, "srx_modals__ModalBoundsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_modals__ModalBoundsPod_t, x) == 0u, "srx_modals__ModalBoundsPod_t.x");
SRX_STATIC_ASSERT(offsetof(srx_modals__ModalBoundsPod_t, y) == 4u, "srx_modals__ModalBoundsPod_t.y");
SRX_STATIC_ASSERT(offsetof(srx_modals__ModalBoundsPod_t, w) == 8u, "srx_modals__ModalBoundsPod_t.w");
SRX_STATIC_ASSERT(offsetof(srx_modals__ModalBoundsPod_t, h) == 12u, "srx_modals__ModalBoundsPod_t.h");

typedef struct srx_modals__ShellModalState {
    uint32_t width;
    uint32_t height;
    uint8_t active_safety_mask;
    uint8_t palette_open;
    uint8_t lane_b_active;
    uint8_t lane_b_hazards_stripped;
    uint8_t optical_active;
    uint8_t optical_frames;
    uint8_t optical_sig_verified;
    uint8_t optical_airgap_enforced;
    uint8_t receipt_pending;
    uint8_t pairing_pending;
} srx_modals__ShellModalState_t;
SRX_STATIC_ASSERT(sizeof(srx_modals__ShellModalState_t) == 20u, "srx_modals__ShellModalState_t size");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, width) == 0u, "srx_modals__ShellModalState_t.width");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, height) == 4u, "srx_modals__ShellModalState_t.height");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, active_safety_mask) == 8u, "srx_modals__ShellModalState_t.active_safety_mask");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, palette_open) == 9u, "srx_modals__ShellModalState_t.palette_open");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, lane_b_active) == 10u, "srx_modals__ShellModalState_t.lane_b_active");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, lane_b_hazards_stripped) == 11u, "srx_modals__ShellModalState_t.lane_b_hazards_stripped");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, optical_active) == 12u, "srx_modals__ShellModalState_t.optical_active");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, optical_frames) == 13u, "srx_modals__ShellModalState_t.optical_frames");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, optical_sig_verified) == 14u, "srx_modals__ShellModalState_t.optical_sig_verified");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, optical_airgap_enforced) == 15u, "srx_modals__ShellModalState_t.optical_airgap_enforced");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, receipt_pending) == 16u, "srx_modals__ShellModalState_t.receipt_pending");
SRX_STATIC_ASSERT(offsetof(srx_modals__ShellModalState_t, pairing_pending) == 17u, "srx_modals__ShellModalState_t.pairing_pending");

typedef struct srx_posture__DtnSpoolHudPod {
    uint32_t queued_bundles;
    uint32_t control_bundles;
    uint32_t bulk_bundles;
    uint32_t tombstones;
    uint8_t transport;
} srx_posture__DtnSpoolHudPod_t;
SRX_STATIC_ASSERT(sizeof(srx_posture__DtnSpoolHudPod_t) == 20u, "srx_posture__DtnSpoolHudPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_posture__DtnSpoolHudPod_t, queued_bundles) == 0u, "srx_posture__DtnSpoolHudPod_t.queued_bundles");
SRX_STATIC_ASSERT(offsetof(srx_posture__DtnSpoolHudPod_t, control_bundles) == 4u, "srx_posture__DtnSpoolHudPod_t.control_bundles");
SRX_STATIC_ASSERT(offsetof(srx_posture__DtnSpoolHudPod_t, bulk_bundles) == 8u, "srx_posture__DtnSpoolHudPod_t.bulk_bundles");
SRX_STATIC_ASSERT(offsetof(srx_posture__DtnSpoolHudPod_t, tombstones) == 12u, "srx_posture__DtnSpoolHudPod_t.tombstones");
SRX_STATIC_ASSERT(offsetof(srx_posture__DtnSpoolHudPod_t, transport) == 16u, "srx_posture__DtnSpoolHudPod_t.transport");

typedef struct srx_posture__PostureState {
    srx_posture__DtnSpoolHudPod_t dtn;
    uint8_t egress_state;
    uint8_t radio_active;
} srx_posture__PostureState_t;
SRX_STATIC_ASSERT(sizeof(srx_posture__PostureState_t) == 24u, "srx_posture__PostureState_t size");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureState_t, dtn) == 0u, "srx_posture__PostureState_t.dtn");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureState_t, egress_state) == 20u, "srx_posture__PostureState_t.egress_state");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureState_t, radio_active) == 21u, "srx_posture__PostureState_t.radio_active");

typedef struct srx_posture__PostureBadgeFlags {
    uint8_t show_airgap;
    uint8_t show_proximity;
    uint8_t show_dtn_hud;
    uint8_t pairing_allowed;
} srx_posture__PostureBadgeFlags_t;
SRX_STATIC_ASSERT(sizeof(srx_posture__PostureBadgeFlags_t) == 4u, "srx_posture__PostureBadgeFlags_t size");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureBadgeFlags_t, show_airgap) == 0u, "srx_posture__PostureBadgeFlags_t.show_airgap");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureBadgeFlags_t, show_proximity) == 1u, "srx_posture__PostureBadgeFlags_t.show_proximity");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureBadgeFlags_t, show_dtn_hud) == 2u, "srx_posture__PostureBadgeFlags_t.show_dtn_hud");
SRX_STATIC_ASSERT(offsetof(srx_posture__PostureBadgeFlags_t, pairing_allowed) == 3u, "srx_posture__PostureBadgeFlags_t.pairing_allowed");

typedef struct srx_workbench__PaneRectPod {
    int32_t x;
    int32_t y;
    uint32_t w;
    uint32_t h;
    uint8_t visible;
} srx_workbench__PaneRectPod_t;
SRX_STATIC_ASSERT(sizeof(srx_workbench__PaneRectPod_t) == 20u, "srx_workbench__PaneRectPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_workbench__PaneRectPod_t, x) == 0u, "srx_workbench__PaneRectPod_t.x");
SRX_STATIC_ASSERT(offsetof(srx_workbench__PaneRectPod_t, y) == 4u, "srx_workbench__PaneRectPod_t.y");
SRX_STATIC_ASSERT(offsetof(srx_workbench__PaneRectPod_t, w) == 8u, "srx_workbench__PaneRectPod_t.w");
SRX_STATIC_ASSERT(offsetof(srx_workbench__PaneRectPod_t, h) == 12u, "srx_workbench__PaneRectPod_t.h");
SRX_STATIC_ASSERT(offsetof(srx_workbench__PaneRectPod_t, visible) == 16u, "srx_workbench__PaneRectPod_t.visible");

typedef struct srx_workbench__WorkbenchState {
    uint64_t buffer_rev;
    uint64_t frames_painted;
    uint32_t width;
    uint32_t height;
    uint8_t workspace;
    uint8_t focused;
    uint8_t dirty_rail;
    uint8_t dirty_editor;
    uint8_t dirty_diff;
    uint8_t dirty_term;
    uint8_t chrome_dirty;
    uint8_t overlay_dirty;
    uint8_t ime_preedit;
} srx_workbench__WorkbenchState_t;
SRX_STATIC_ASSERT(sizeof(srx_workbench__WorkbenchState_t) == 40u, "srx_workbench__WorkbenchState_t size");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, buffer_rev) == 0u, "srx_workbench__WorkbenchState_t.buffer_rev");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, frames_painted) == 8u, "srx_workbench__WorkbenchState_t.frames_painted");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, width) == 16u, "srx_workbench__WorkbenchState_t.width");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, height) == 20u, "srx_workbench__WorkbenchState_t.height");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, workspace) == 24u, "srx_workbench__WorkbenchState_t.workspace");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, focused) == 25u, "srx_workbench__WorkbenchState_t.focused");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, dirty_rail) == 26u, "srx_workbench__WorkbenchState_t.dirty_rail");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, dirty_editor) == 27u, "srx_workbench__WorkbenchState_t.dirty_editor");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, dirty_diff) == 28u, "srx_workbench__WorkbenchState_t.dirty_diff");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, dirty_term) == 29u, "srx_workbench__WorkbenchState_t.dirty_term");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, chrome_dirty) == 30u, "srx_workbench__WorkbenchState_t.chrome_dirty");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, overlay_dirty) == 31u, "srx_workbench__WorkbenchState_t.overlay_dirty");
SRX_STATIC_ASSERT(offsetof(srx_workbench__WorkbenchState_t, ime_preedit) == 32u, "srx_workbench__WorkbenchState_t.ime_preedit");

typedef struct srx_workbench__FrameStepOut {
    uint64_t buffer_rev;
    uint32_t dirty_panes;
    uint32_t untouched_panes;
    uint32_t visible_panes;
    uint8_t painted;
} srx_workbench__FrameStepOut_t;
SRX_STATIC_ASSERT(sizeof(srx_workbench__FrameStepOut_t) == 24u, "srx_workbench__FrameStepOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_workbench__FrameStepOut_t, buffer_rev) == 0u, "srx_workbench__FrameStepOut_t.buffer_rev");
SRX_STATIC_ASSERT(offsetof(srx_workbench__FrameStepOut_t, dirty_panes) == 8u, "srx_workbench__FrameStepOut_t.dirty_panes");
SRX_STATIC_ASSERT(offsetof(srx_workbench__FrameStepOut_t, untouched_panes) == 12u, "srx_workbench__FrameStepOut_t.untouched_panes");
SRX_STATIC_ASSERT(offsetof(srx_workbench__FrameStepOut_t, visible_panes) == 16u, "srx_workbench__FrameStepOut_t.visible_panes");
SRX_STATIC_ASSERT(offsetof(srx_workbench__FrameStepOut_t, painted) == 20u, "srx_workbench__FrameStepOut_t.painted");

typedef struct srx_workbench__SettleOut {
    uint64_t frames_painted;
    uint64_t buffer_rev;
    uint32_t ticks_executed;
    uint8_t settled;
} srx_workbench__SettleOut_t;
SRX_STATIC_ASSERT(sizeof(srx_workbench__SettleOut_t) == 24u, "srx_workbench__SettleOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_workbench__SettleOut_t, frames_painted) == 0u, "srx_workbench__SettleOut_t.frames_painted");
SRX_STATIC_ASSERT(offsetof(srx_workbench__SettleOut_t, buffer_rev) == 8u, "srx_workbench__SettleOut_t.buffer_rev");
SRX_STATIC_ASSERT(offsetof(srx_workbench__SettleOut_t, ticks_executed) == 16u, "srx_workbench__SettleOut_t.ticks_executed");
SRX_STATIC_ASSERT(offsetof(srx_workbench__SettleOut_t, settled) == 20u, "srx_workbench__SettleOut_t.settled");

srx_gates__GateSuiteState_t sn_gates__gate_suite_new(uint32_t sn_v_total_gates);
uint8_t sn_gates__gate_suite_record(srx_gates__GateSuiteState_t * sn_v_st, uint32_t sn_v_gate_idx, uint8_t sn_v_passed, uint8_t sn_v_is_hard_fail);
srx_gates__GateSuiteVerdict_t sn_gates__gate_suite_verdict(const srx_gates__GateSuiteState_t * sn_v_st);
srx_modals__ShellModalState_t sn_modals__shell_modals_new(uint32_t sn_v_width, uint32_t sn_v_height);
srx_modals__ModalBoundsPod_t sn_modals__shell_modal_safety_bounds(uint32_t sn_v_width, uint32_t sn_v_height);
srx_modals__ModalBoundsPod_t sn_modals__shell_modal_palette_bounds(uint32_t sn_v_width, uint32_t sn_v_height);
uint8_t sn_modals__shell_modals_is_safety_active(const srx_modals__ShellModalState_t * sn_v_st);
uint8_t sn_modals__shell_modals_clipboard_allowed(const srx_modals__ShellModalState_t * sn_v_st);
uint8_t sn_modals__shell_modals_open_optical(srx_modals__ShellModalState_t * sn_v_st, uint8_t sn_v_ws_non_empty, uint8_t sn_v_head_non_empty, uint8_t sn_v_frame_count, uint8_t sn_v_sig_verified, uint8_t sn_v_is_airgap_local);
uint8_t sn_modals__shell_modals_dismiss_optical(srx_modals__ShellModalState_t * sn_v_st);
uint8_t sn_modals__shell_modals_open_lane_b(srx_modals__ShellModalState_t * sn_v_st, uint8_t sn_v_hazards_stripped);
uint8_t sn_modals__shell_modals_resolve_lane_b(srx_modals__ShellModalState_t * sn_v_st, uint8_t sn_v_decision);
uint8_t sn_modals__shell_modals_open_proximity_pairing(srx_modals__ShellModalState_t * sn_v_st, uint8_t sn_v_is_airgap_local, uint8_t sn_v_foreground_manual_only);
uint8_t sn_modals__shell_modals_open_receipt(srx_modals__ShellModalState_t * sn_v_st);
srx_posture__PostureState_t sn_posture__posture_new(void);
uint8_t sn_posture__posture_set_egress(srx_posture__PostureState_t * sn_v_st, uint8_t sn_v_egress_state);
uint8_t sn_posture__posture_set_radio(srx_posture__PostureState_t * sn_v_st, uint8_t sn_v_radio_active);
srx_posture__DtnSpoolHudPod_t sn_posture__posture_set_dtn(srx_posture__PostureState_t * sn_v_st, srx_posture__DtnSpoolHudPod_t sn_v_hud);
srx_posture__PostureBadgeFlags_t sn_posture__posture_badges(const srx_posture__PostureState_t * sn_v_st, uint8_t sn_v_foreground_manual_only);
srx_workbench__WorkbenchState_t sn_workbench__workbench_new(uint32_t sn_v_width, uint32_t sn_v_height, uint8_t sn_v_workspace);
srx_workbench__PaneRectPod_t sn_workbench__workbench_pane_rect(uint32_t sn_v_width, uint32_t sn_v_height, uint8_t sn_v_workspace, uint8_t sn_v_pane);
uint8_t sn_workbench__workbench_mark_pane_dirty(srx_workbench__WorkbenchState_t * sn_v_wb, uint8_t sn_v_pane);
uint64_t sn_workbench__workbench_record_edit(srx_workbench__WorkbenchState_t * sn_v_wb, uint8_t sn_v_pane);
uint64_t sn_workbench__workbench_set_ime_preedit(srx_workbench__WorkbenchState_t * sn_v_wb, uint8_t sn_v_active);
uint32_t sn_workbench__workbench_morph_workspace(srx_workbench__WorkbenchState_t * sn_v_wb, uint8_t sn_v_next_ws);
uint8_t sn_workbench__workbench_cycle_focus(srx_workbench__WorkbenchState_t * sn_v_wb, uint8_t sn_v_forward);
srx_workbench__FrameStepOut_t sn_workbench__workbench_step_frame(srx_workbench__WorkbenchState_t * sn_v_wb);
srx_workbench__SettleOut_t sn_workbench__workbench_settle(srx_workbench__WorkbenchState_t * sn_v_wb, uint32_t sn_v_max_ticks);
uint32_t sn_shell_posture_verify(void);
uint32_t sn_shell_modals_verify(void);
uint32_t sn_shell_workbench_verify(void);
uint32_t sn_shell_gates_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_SHELL_H */
