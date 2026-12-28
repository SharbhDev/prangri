#ifndef SRX_ABI_SBC_H
#define SRX_ABI_SBC_H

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

enum srx_SbcFormat {
    SRX_SBCFORMAT_FMTUNKNOWN = 0u,
    SRX_SBCFORMAT_FMTC8 = 1u,
    SRX_SBCFORMAT_FMTRGB565 = 2u
};

enum srx_Breakpoint {
    SRX_BREAKPOINT_BPCOMPACT = 0u,
    SRX_BREAKPOINT_BPNARROWDESKTOP = 1u,
    SRX_BREAKPOINT_BPMEDIUM = 2u,
    SRX_BREAKPOINT_BPEXPANDED = 3u,
    SRX_BREAKPOINT_BPTENFOOT = 4u
};

enum srx_WorkspaceKind {
    SRX_WORKSPACEKIND_WSTHREADFIRST = 0u,
    SRX_WORKSPACEKIND_WSIDEFULL = 1u
};

enum srx_RiskTier {
    SRX_RISKTIER_RISKLOW = 0u,
    SRX_RISKTIER_RISKMEDIUM = 1u,
    SRX_RISKTIER_RISKHIGH = 2u,
    SRX_RISKTIER_RISKBLOCKED = 3u
};

enum srx_GuiBackend {
    SRX_GUIBACKEND_BACKENDGPUI = 0u,
    SRX_GUIBACKEND_BACKENDSRXSBC = 1u
};

typedef struct srx_PlaneCaps {
    uint8_t has_c8;
    uint8_t has_gamma_lut;
    uint16_t reserved;
} srx_PlaneCaps_t;
SRX_STATIC_ASSERT(sizeof(srx_PlaneCaps_t) == 4u, "srx_PlaneCaps_t size");
SRX_STATIC_ASSERT(offsetof(srx_PlaneCaps_t, has_c8) == 0u, "srx_PlaneCaps_t.has_c8");
SRX_STATIC_ASSERT(offsetof(srx_PlaneCaps_t, has_gamma_lut) == 1u, "srx_PlaneCaps_t.has_gamma_lut");
SRX_STATIC_ASSERT(offsetof(srx_PlaneCaps_t, reserved) == 2u, "srx_PlaneCaps_t.reserved");

typedef struct srx_SwapchainSpec {
    uint32_t width;
    uint32_t height;
    uint32_t format;
    uint32_t stride_bytes;
    uint32_t buffer_bytes;
    uint32_t double_buffer_bytes;
} srx_SwapchainSpec_t;
SRX_STATIC_ASSERT(sizeof(srx_SwapchainSpec_t) == 24u, "srx_SwapchainSpec_t size");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, width) == 0u, "srx_SwapchainSpec_t.width");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, height) == 4u, "srx_SwapchainSpec_t.height");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, format) == 8u, "srx_SwapchainSpec_t.format");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, stride_bytes) == 12u, "srx_SwapchainSpec_t.stride_bytes");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, buffer_bytes) == 16u, "srx_SwapchainSpec_t.buffer_bytes");
SRX_STATIC_ASSERT(offsetof(srx_SwapchainSpec_t, double_buffer_bytes) == 20u, "srx_SwapchainSpec_t.double_buffer_bytes");

typedef struct srx_DirtyRowSpan {
    uint32_t x0;
    uint32_t x1;
    uint8_t dirty;
    uint8_t pad0;
    uint16_t pad1;
} srx_DirtyRowSpan_t;
SRX_STATIC_ASSERT(sizeof(srx_DirtyRowSpan_t) == 12u, "srx_DirtyRowSpan_t size");
SRX_STATIC_ASSERT(offsetof(srx_DirtyRowSpan_t, x0) == 0u, "srx_DirtyRowSpan_t.x0");
SRX_STATIC_ASSERT(offsetof(srx_DirtyRowSpan_t, x1) == 4u, "srx_DirtyRowSpan_t.x1");
SRX_STATIC_ASSERT(offsetof(srx_DirtyRowSpan_t, dirty) == 8u, "srx_DirtyRowSpan_t.dirty");
SRX_STATIC_ASSERT(offsetof(srx_DirtyRowSpan_t, pad0) == 9u, "srx_DirtyRowSpan_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_DirtyRowSpan_t, pad1) == 10u, "srx_DirtyRowSpan_t.pad1");

typedef struct srx_DamageRect {
    uint32_t x;
    uint32_t y;
    uint32_t width;
    uint32_t height;
} srx_DamageRect_t;
SRX_STATIC_ASSERT(sizeof(srx_DamageRect_t) == 16u, "srx_DamageRect_t size");
SRX_STATIC_ASSERT(offsetof(srx_DamageRect_t, x) == 0u, "srx_DamageRect_t.x");
SRX_STATIC_ASSERT(offsetof(srx_DamageRect_t, y) == 4u, "srx_DamageRect_t.y");
SRX_STATIC_ASSERT(offsetof(srx_DamageRect_t, width) == 8u, "srx_DamageRect_t.width");
SRX_STATIC_ASSERT(offsetof(srx_DamageRect_t, height) == 12u, "srx_DamageRect_t.height");

typedef struct srx_LayoutMetricsPod {
    uint32_t breakpoint;
    uint16_t min_touch_pt;
    uint8_t left_rail_open;
    uint8_t fold_breadcrumb;
} srx_LayoutMetricsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_LayoutMetricsPod_t) == 8u, "srx_LayoutMetricsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_LayoutMetricsPod_t, breakpoint) == 0u, "srx_LayoutMetricsPod_t.breakpoint");
SRX_STATIC_ASSERT(offsetof(srx_LayoutMetricsPod_t, min_touch_pt) == 4u, "srx_LayoutMetricsPod_t.min_touch_pt");
SRX_STATIC_ASSERT(offsetof(srx_LayoutMetricsPod_t, left_rail_open) == 6u, "srx_LayoutMetricsPod_t.left_rail_open");
SRX_STATIC_ASSERT(offsetof(srx_LayoutMetricsPod_t, fold_breadcrumb) == 7u, "srx_LayoutMetricsPod_t.fold_breadcrumb");

typedef struct srx_SafetyBadgePod {
    uint32_t risk_tier;
    uint8_t bg_lut_idx;
    uint8_t fg_lut_idx;
    uint8_t border_lut_idx;
    uint8_t sealed;
} srx_SafetyBadgePod_t;
SRX_STATIC_ASSERT(sizeof(srx_SafetyBadgePod_t) == 8u, "srx_SafetyBadgePod_t size");
SRX_STATIC_ASSERT(offsetof(srx_SafetyBadgePod_t, risk_tier) == 0u, "srx_SafetyBadgePod_t.risk_tier");
SRX_STATIC_ASSERT(offsetof(srx_SafetyBadgePod_t, bg_lut_idx) == 4u, "srx_SafetyBadgePod_t.bg_lut_idx");
SRX_STATIC_ASSERT(offsetof(srx_SafetyBadgePod_t, fg_lut_idx) == 5u, "srx_SafetyBadgePod_t.fg_lut_idx");
SRX_STATIC_ASSERT(offsetof(srx_SafetyBadgePod_t, border_lut_idx) == 6u, "srx_SafetyBadgePod_t.border_lut_idx");
SRX_STATIC_ASSERT(offsetof(srx_SafetyBadgePod_t, sealed) == 7u, "srx_SafetyBadgePod_t.sealed");

typedef struct srx_FrameSwapState {
    uint8_t front_slot;
    uint8_t slot0_busy;
    uint8_t slot1_busy;
    uint8_t pad0;
    uint32_t frames_presented;
    uint32_t busy_write_rejects;
} srx_FrameSwapState_t;
SRX_STATIC_ASSERT(sizeof(srx_FrameSwapState_t) == 12u, "srx_FrameSwapState_t size");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, front_slot) == 0u, "srx_FrameSwapState_t.front_slot");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, slot0_busy) == 1u, "srx_FrameSwapState_t.slot0_busy");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, slot1_busy) == 2u, "srx_FrameSwapState_t.slot1_busy");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, pad0) == 3u, "srx_FrameSwapState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, frames_presented) == 4u, "srx_FrameSwapState_t.frames_presented");
SRX_STATIC_ASSERT(offsetof(srx_FrameSwapState_t, busy_write_rejects) == 8u, "srx_FrameSwapState_t.busy_write_rejects");

uint32_t sn_sbc_select_format(srx_PlaneCaps_t sn_v_caps);
srx_SwapchainSpec_t sn_sbc_compute_swapchain(uint32_t sn_v_width, uint32_t sn_v_height, srx_PlaneCaps_t sn_v_caps);
uint16_t sn_sbc_pack_rgb565(uint8_t sn_v_r, uint8_t sn_v_g, uint8_t sn_v_b);
srx_DirtyRowSpan_t sn_sbc_coalesce_row_span(srx_DirtyRowSpan_t sn_v_existing, uint32_t sn_v_col, uint32_t sn_v_count, uint32_t sn_v_cell_w, uint32_t sn_v_max_w);
srx_DamageRect_t sn_sbc_flush_row_rect(srx_DirtyRowSpan_t sn_v_span, uint32_t sn_v_row, uint32_t sn_v_cell_h);
uint32_t sn_sbc_breakpoint_from_width(uint32_t sn_v_width_px);
uint16_t sn_sbc_min_touch_target_pt(uint32_t sn_v_bp);
srx_LayoutMetricsPod_t sn_sbc_layout_metrics(uint32_t sn_v_width_px);
uint8_t sn_sbc_pane_visible(uint32_t sn_v_mode, uint32_t sn_v_pane_kind);
srx_SafetyBadgePod_t sn_sbc_safety_badge(uint32_t sn_v_risk_tier, uint8_t sn_v_cvd_safe);
uint32_t sn_sbc_frame_budget_us(uint8_t sn_v_is_sbc_target);
uint32_t sn_sbc_idle_timer_count(void);
uint32_t sn_sbc_select_gui_backend(uint8_t sn_v_prefer_sbc);
uint8_t sn_sbc_blitter_within_1080p_cap(uint32_t sn_v_width, uint32_t sn_v_height);
srx_FrameSwapState_t sn_sbc_swap_init(void);
uint8_t sn_sbc_swap_can_write_slot(srx_FrameSwapState_t sn_v_state, uint8_t sn_v_slot);
uint8_t sn_sbc_swap_acquire_back(srx_FrameSwapState_t sn_v_state);
srx_FrameSwapState_t sn_sbc_swap_present(srx_FrameSwapState_t sn_v_state, uint8_t sn_v_slot);
srx_FrameSwapState_t sn_sbc_swap_release(srx_FrameSwapState_t sn_v_state, uint8_t sn_v_slot);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_SBC_H */
