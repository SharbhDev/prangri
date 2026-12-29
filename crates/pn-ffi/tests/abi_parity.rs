//! Live parity test parsing every `_Static_assert`/`SRX_STATIC_ASSERT` from all ten `wave2/*/abi/*.h` headers.

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use pn_ffi::*;

const WAVE2_MODULES: &[&str] = &[
    "sbc", "runtime", "layout", "seam", "render", "web", "platform", "widgets", "text", "slab",
];

struct StructLayout {
    size: usize,
    offsets: &'static [(&'static str, usize)],
}

fn rust_layouts() -> BTreeMap<&'static str, StructLayout> {
    let mut m = BTreeMap::new();
    m.insert(
        "srx_slice_t",
        StructLayout {
            size: size_of::<SrxSlice>(),
            offsets: &[
                ("arena_id", offset_of!(SrxSlice, arena_id)),
                ("offset", offset_of!(SrxSlice, offset)),
                ("len", offset_of!(SrxSlice, len)),
                ("reserved", offset_of!(SrxSlice, reserved)),
            ],
        },
    );
    // sbc
    m.insert(
        "srx_PlaneCaps_t",
        StructLayout {
            size: size_of::<SrxPlaneCaps>(),
            offsets: &[
                ("has_c8", offset_of!(SrxPlaneCaps, has_c8)),
                ("has_gamma_lut", offset_of!(SrxPlaneCaps, has_gamma_lut)),
                ("reserved", offset_of!(SrxPlaneCaps, reserved)),
            ],
        },
    );
    m.insert(
        "srx_SwapchainSpec_t",
        StructLayout {
            size: size_of::<SrxSwapchainSpec>(),
            offsets: &[
                ("width", offset_of!(SrxSwapchainSpec, width)),
                ("height", offset_of!(SrxSwapchainSpec, height)),
                ("format", offset_of!(SrxSwapchainSpec, format)),
                ("stride_bytes", offset_of!(SrxSwapchainSpec, stride_bytes)),
                ("buffer_bytes", offset_of!(SrxSwapchainSpec, buffer_bytes)),
                (
                    "double_buffer_bytes",
                    offset_of!(SrxSwapchainSpec, double_buffer_bytes),
                ),
            ],
        },
    );
    m.insert(
        "srx_DirtyRowSpan_t",
        StructLayout {
            size: size_of::<SrxDirtyRowSpan>(),
            offsets: &[
                ("x0", offset_of!(SrxDirtyRowSpan, x0)),
                ("x1", offset_of!(SrxDirtyRowSpan, x1)),
                ("dirty", offset_of!(SrxDirtyRowSpan, dirty)),
                ("pad0", offset_of!(SrxDirtyRowSpan, pad0)),
                ("pad1", offset_of!(SrxDirtyRowSpan, pad1)),
            ],
        },
    );
    m.insert(
        "srx_DamageRect_t",
        StructLayout {
            size: size_of::<SrxDamageRect>(),
            offsets: &[
                ("x", offset_of!(SrxDamageRect, x)),
                ("y", offset_of!(SrxDamageRect, y)),
                ("width", offset_of!(SrxDamageRect, width)),
                ("height", offset_of!(SrxDamageRect, height)),
            ],
        },
    );
    m.insert(
        "srx_LayoutMetricsPod_t",
        StructLayout {
            size: size_of::<SrxLayoutMetricsPod>(),
            offsets: &[
                ("breakpoint", offset_of!(SrxLayoutMetricsPod, breakpoint)),
                (
                    "min_touch_pt",
                    offset_of!(SrxLayoutMetricsPod, min_touch_pt),
                ),
                (
                    "left_rail_open",
                    offset_of!(SrxLayoutMetricsPod, left_rail_open),
                ),
                (
                    "fold_breadcrumb",
                    offset_of!(SrxLayoutMetricsPod, fold_breadcrumb),
                ),
            ],
        },
    );
    m.insert(
        "srx_SafetyBadgePod_t",
        StructLayout {
            size: size_of::<SrxSafetyBadgePod>(),
            offsets: &[
                ("risk_tier", offset_of!(SrxSafetyBadgePod, risk_tier)),
                ("bg_lut_idx", offset_of!(SrxSafetyBadgePod, bg_lut_idx)),
                ("fg_lut_idx", offset_of!(SrxSafetyBadgePod, fg_lut_idx)),
                (
                    "border_lut_idx",
                    offset_of!(SrxSafetyBadgePod, border_lut_idx),
                ),
                ("sealed", offset_of!(SrxSafetyBadgePod, sealed)),
            ],
        },
    );
    m.insert(
        "srx_FrameSwapState_t",
        StructLayout {
            size: size_of::<SrxFrameSwapState>(),
            offsets: &[
                ("front_slot", offset_of!(SrxFrameSwapState, front_slot)),
                ("slot0_busy", offset_of!(SrxFrameSwapState, slot0_busy)),
                ("slot1_busy", offset_of!(SrxFrameSwapState, slot1_busy)),
                ("pad0", offset_of!(SrxFrameSwapState, pad0)),
                (
                    "frames_presented",
                    offset_of!(SrxFrameSwapState, frames_presented),
                ),
                (
                    "busy_write_rejects",
                    offset_of!(SrxFrameSwapState, busy_write_rejects),
                ),
            ],
        },
    );
    // runtime
    m.insert(
        "srx_FramePacerState_t",
        StructLayout {
            size: size_of::<SrxFramePacerState>(),
            offsets: &[
                ("mode", offset_of!(SrxFramePacerState, mode)),
                ("idle_timers", offset_of!(SrxFramePacerState, idle_timers)),
                (
                    "last_present_us",
                    offset_of!(SrxFramePacerState, last_present_us),
                ),
                (
                    "frames_presented",
                    offset_of!(SrxFramePacerState, frames_presented),
                ),
                ("dirty", offset_of!(SrxFramePacerState, dirty)),
                ("pad0", offset_of!(SrxFramePacerState, pad0)),
                ("pad1", offset_of!(SrxFramePacerState, pad1)),
                ("pad2", offset_of!(SrxFramePacerState, pad2)),
            ],
        },
    );
    m.insert(
        "srx_FailoverState_t",
        StructLayout {
            size: size_of::<SrxFailoverState>(),
            offsets: &[
                ("backend", offset_of!(SrxFailoverState, backend)),
                ("losses", offset_of!(SrxFailoverState, losses)),
                (
                    "atlas_rebuilds",
                    offset_of!(SrxFailoverState, atlas_rebuilds),
                ),
                ("reason", offset_of!(SrxFailoverState, reason)),
                (
                    "last_failover_ms",
                    offset_of!(SrxFailoverState, last_failover_ms),
                ),
                (
                    "session_intact",
                    offset_of!(SrxFailoverState, session_intact),
                ),
                ("pad0", offset_of!(SrxFailoverState, pad0)),
                ("pad1", offset_of!(SrxFailoverState, pad1)),
                ("pad2", offset_of!(SrxFailoverState, pad2)),
            ],
        },
    );
    m.insert(
        "srx_A11yCoalescerState_t",
        StructLayout {
            size: size_of::<SrxA11yCoalescerState>(),
            offsets: &[
                (
                    "has_flushed",
                    offset_of!(SrxA11yCoalescerState, has_flushed),
                ),
                (
                    "has_pending",
                    offset_of!(SrxA11yCoalescerState, has_pending),
                ),
                ("pad0", offset_of!(SrxA11yCoalescerState, pad0)),
                ("pad1", offset_of!(SrxA11yCoalescerState, pad1)),
                (
                    "last_flush_ms",
                    offset_of!(SrxA11yCoalescerState, last_flush_ms),
                ),
                (
                    "flushed_commits",
                    offset_of!(SrxA11yCoalescerState, flushed_commits),
                ),
                (
                    "coalesced_drops",
                    offset_of!(SrxA11yCoalescerState, coalesced_drops),
                ),
            ],
        },
    );
    m.insert(
        "srx_OledShiftPod_t",
        StructLayout {
            size: size_of::<SrxOledShiftPod>(),
            offsets: &[
                ("dx", offset_of!(SrxOledShiftPod, dx)),
                ("dy", offset_of!(SrxOledShiftPod, dy)),
            ],
        },
    );
    m.insert(
        "srx_GpuRecoveryState_t",
        StructLayout {
            size: size_of::<SrxGpuRecoveryState>(),
            offsets: &[
                (
                    "window_start_ms",
                    offset_of!(SrxGpuRecoveryState, window_start_ms),
                ),
                (
                    "resets_in_window",
                    offset_of!(SrxGpuRecoveryState, resets_in_window),
                ),
                ("wal_flushes", offset_of!(SrxGpuRecoveryState, wal_flushes)),
                (
                    "software_fallback",
                    offset_of!(SrxGpuRecoveryState, software_fallback),
                ),
                ("pad0", offset_of!(SrxGpuRecoveryState, pad0)),
                ("pad1", offset_of!(SrxGpuRecoveryState, pad1)),
                ("pad2", offset_of!(SrxGpuRecoveryState, pad2)),
            ],
        },
    );
    // layout
    m.insert(
        "srx_RectPod_t",
        StructLayout {
            size: size_of::<SrxRectPod>(),
            offsets: &[
                ("x", offset_of!(SrxRectPod, x)),
                ("y", offset_of!(SrxRectPod, y)),
                ("width", offset_of!(SrxRectPod, width)),
                ("height", offset_of!(SrxRectPod, height)),
            ],
        },
    );
    m.insert(
        "srx_InsetsPod_t",
        StructLayout {
            size: size_of::<SrxInsetsPod>(),
            offsets: &[
                ("top", offset_of!(SrxInsetsPod, top)),
                ("right", offset_of!(SrxInsetsPod, right)),
                ("bottom", offset_of!(SrxInsetsPod, bottom)),
                ("left", offset_of!(SrxInsetsPod, left)),
            ],
        },
    );
    m.insert(
        "srx_SplitPairPod_t",
        StructLayout {
            size: size_of::<SrxSplitPairPod>(),
            offsets: &[
                ("first", offset_of!(SrxSplitPairPod, first)),
                ("second", offset_of!(SrxSplitPairPod, second)),
            ],
        },
    );
    // seam
    m.insert(
        "srx_IntentQueueState_t",
        StructLayout {
            size: size_of::<SrxIntentQueueState>(),
            offsets: &[
                ("len", offset_of!(SrxIntentQueueState, len)),
                ("cap", offset_of!(SrxIntentQueueState, cap)),
                ("draining", offset_of!(SrxIntentQueueState, draining)),
                ("pad0", offset_of!(SrxIntentQueueState, pad0)),
                ("pad1", offset_of!(SrxIntentQueueState, pad1)),
                (
                    "total_pushed",
                    offset_of!(SrxIntentQueueState, total_pushed),
                ),
                (
                    "total_drained",
                    offset_of!(SrxIntentQueueState, total_drained),
                ),
                (
                    "rejected_full",
                    offset_of!(SrxIntentQueueState, rejected_full),
                ),
                (
                    "rejected_reentrant",
                    offset_of!(SrxIntentQueueState, rejected_reentrant),
                ),
            ],
        },
    );
    m.insert(
        "srx_IntentOpResult_t",
        StructLayout {
            size: size_of::<SrxIntentOpResult>(),
            offsets: &[
                ("state", offset_of!(SrxIntentOpResult, state)),
                ("status", offset_of!(SrxIntentOpResult, status)),
                ("pad0", offset_of!(SrxIntentOpResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_FrameArenaState_t",
        StructLayout {
            size: size_of::<SrxFrameArenaState>(),
            offsets: &[
                ("capacity", offset_of!(SrxFrameArenaState, capacity)),
                ("used", offset_of!(SrxFrameArenaState, used)),
                ("peak_used", offset_of!(SrxFrameArenaState, peak_used)),
                ("resets", offset_of!(SrxFrameArenaState, resets)),
                ("oom_rejects", offset_of!(SrxFrameArenaState, oom_rejects)),
            ],
        },
    );
    m.insert(
        "srx_FrameAllocResult_t",
        StructLayout {
            size: size_of::<SrxFrameAllocResult>(),
            offsets: &[
                ("state", offset_of!(SrxFrameAllocResult, state)),
                ("offset", offset_of!(SrxFrameAllocResult, offset)),
                ("status", offset_of!(SrxFrameAllocResult, status)),
                ("pad0", offset_of!(SrxFrameAllocResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_PaneEpochState_t",
        StructLayout {
            size: size_of::<SrxPaneEpochState>(),
            offsets: &[
                ("epoch_rail", offset_of!(SrxPaneEpochState, epoch_rail)),
                ("epoch_editor", offset_of!(SrxPaneEpochState, epoch_editor)),
                ("epoch_diff", offset_of!(SrxPaneEpochState, epoch_diff)),
                (
                    "epoch_terminal",
                    offset_of!(SrxPaneEpochState, epoch_terminal),
                ),
                ("workspace", offset_of!(SrxPaneEpochState, workspace)),
                (
                    "active_observers",
                    offset_of!(SrxPaneEpochState, active_observers),
                ),
                (
                    "total_reclaimed",
                    offset_of!(SrxPaneEpochState, total_reclaimed),
                ),
            ],
        },
    );
    m.insert(
        "srx_RenderGuardState_t",
        StructLayout {
            size: size_of::<SrxRenderGuardState>(),
            offsets: &[
                ("buffer_rev", offset_of!(SrxRenderGuardState, buffer_rev)),
                (
                    "dormant_frames",
                    offset_of!(SrxRenderGuardState, dormant_frames),
                ),
                (
                    "repaints_rail",
                    offset_of!(SrxRenderGuardState, repaints_rail),
                ),
                (
                    "repaints_editor",
                    offset_of!(SrxRenderGuardState, repaints_editor),
                ),
                (
                    "repaints_diff",
                    offset_of!(SrxRenderGuardState, repaints_diff),
                ),
                (
                    "repaints_terminal",
                    offset_of!(SrxRenderGuardState, repaints_terminal),
                ),
                (
                    "ime_preedit_active",
                    offset_of!(SrxRenderGuardState, ime_preedit_active),
                ),
                ("pad0", offset_of!(SrxRenderGuardState, pad0)),
                ("pad1", offset_of!(SrxRenderGuardState, pad1)),
                ("pad2", offset_of!(SrxRenderGuardState, pad2)),
            ],
        },
    );
    // render
    m.insert(
        "srx_DisplayListState_t",
        StructLayout {
            size: size_of::<SrxDisplayListState>(),
            offsets: &[
                ("op_count", offset_of!(SrxDisplayListState, op_count)),
                ("clip_depth", offset_of!(SrxDisplayListState, clip_depth)),
                ("pad0", offset_of!(SrxDisplayListState, pad0)),
                ("band_chrome", offset_of!(SrxDisplayListState, band_chrome)),
                ("band_glyph", offset_of!(SrxDisplayListState, band_glyph)),
                (
                    "band_overlay",
                    offset_of!(SrxDisplayListState, band_overlay),
                ),
                ("status", offset_of!(SrxDisplayListState, status)),
            ],
        },
    );
    // web
    m.insert(
        "srx_BrowserCapsPod_t",
        StructLayout {
            size: size_of::<SrxBrowserCapsPod>(),
            offsets: &[
                (
                    "cross_origin_isolated",
                    offset_of!(SrxBrowserCapsPod, cross_origin_isolated),
                ),
                ("web_crypto", offset_of!(SrxBrowserCapsPod, web_crypto)),
                (
                    "has_navigator_gpu",
                    offset_of!(SrxBrowserCapsPod, has_navigator_gpu),
                ),
                ("airgap_local", offset_of!(SrxBrowserCapsPod, airgap_local)),
            ],
        },
    );
    m.insert(
        "srx_WebBundleMetricsPod_t",
        StructLayout {
            size: size_of::<SrxWebBundleMetricsPod>(),
            offsets: &[
                ("gzip_bytes", offset_of!(SrxWebBundleMetricsPod, gzip_bytes)),
                (
                    "contains_wgpu",
                    offset_of!(SrxWebBundleMetricsPod, contains_wgpu),
                ),
                (
                    "contains_naga",
                    offset_of!(SrxWebBundleMetricsPod, contains_naga),
                ),
                (
                    "contains_font_binaries",
                    offset_of!(SrxWebBundleMetricsPod, contains_font_binaries),
                ),
                ("pad0", offset_of!(SrxWebBundleMetricsPod, pad0)),
            ],
        },
    );
    m.insert(
        "srx_CameraGuardState_t",
        StructLayout {
            size: size_of::<SrxCameraGuardState>(),
            offsets: &[
                (
                    "active_tracks",
                    offset_of!(SrxCameraGuardState, active_tracks),
                ),
                (
                    "stopped_tracks",
                    offset_of!(SrxCameraGuardState, stopped_tracks),
                ),
                (
                    "explicit_user_click",
                    offset_of!(SrxCameraGuardState, explicit_user_click),
                ),
                ("pad0", offset_of!(SrxCameraGuardState, pad0)),
                ("pad1", offset_of!(SrxCameraGuardState, pad1)),
            ],
        },
    );
    m.insert(
        "srx_CameraRequestResult_t",
        StructLayout {
            size: size_of::<SrxCameraRequestResult>(),
            offsets: &[
                ("state", offset_of!(SrxCameraRequestResult, state)),
                ("error_code", offset_of!(SrxCameraRequestResult, error_code)),
                ("pad0", offset_of!(SrxCameraRequestResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_ImeCaretState_t",
        StructLayout {
            size: size_of::<SrxImeCaretState>(),
            offsets: &[
                ("x_px", offset_of!(SrxImeCaretState, x_px)),
                ("y_px", offset_of!(SrxImeCaretState, y_px)),
                ("height_px", offset_of!(SrxImeCaretState, height_px)),
                ("utf16_start", offset_of!(SrxImeCaretState, utf16_start)),
                ("utf16_end", offset_of!(SrxImeCaretState, utf16_end)),
                ("focused", offset_of!(SrxImeCaretState, focused)),
                (
                    "preedit_active",
                    offset_of!(SrxImeCaretState, preedit_active),
                ),
                ("pad0", offset_of!(SrxImeCaretState, pad0)),
            ],
        },
    );
    m.insert(
        "srx_AriaLiveState_t",
        StructLayout {
            size: size_of::<SrxAriaLiveState>(),
            offsets: &[
                ("seq", offset_of!(SrxAriaLiveState, seq)),
                ("announcements", offset_of!(SrxAriaLiveState, announcements)),
            ],
        },
    );
    // platform
    m.insert(
        "srx_PackedViewportHeaderPod_t",
        StructLayout {
            size: size_of::<SrxPackedViewportHeaderPod>(),
            offsets: &[
                ("magic", offset_of!(SrxPackedViewportHeaderPod, magic)),
                ("version", offset_of!(SrxPackedViewportHeaderPod, version)),
                ("cols", offset_of!(SrxPackedViewportHeaderPod, cols)),
                ("rows", offset_of!(SrxPackedViewportHeaderPod, rows)),
                ("pad0", offset_of!(SrxPackedViewportHeaderPod, pad0)),
                ("pad1", offset_of!(SrxPackedViewportHeaderPod, pad1)),
                (
                    "generation",
                    offset_of!(SrxPackedViewportHeaderPod, generation),
                ),
                (
                    "payload_len",
                    offset_of!(SrxPackedViewportHeaderPod, payload_len),
                ),
                ("fnv1a64", offset_of!(SrxPackedViewportHeaderPod, fnv1a64)),
            ],
        },
    );
    m.insert(
        "srx_SeqlockReaderState_t",
        StructLayout {
            size: size_of::<SrxSeqlockReaderState>(),
            offsets: &[
                (
                    "has_last_good",
                    offset_of!(SrxSeqlockReaderState, has_last_good),
                ),
                ("pad0", offset_of!(SrxSeqlockReaderState, pad0)),
                ("pad1", offset_of!(SrxSeqlockReaderState, pad1)),
                (
                    "consecutive_retries",
                    offset_of!(SrxSeqlockReaderState, consecutive_retries),
                ),
                (
                    "last_good_generation",
                    offset_of!(SrxSeqlockReaderState, last_good_generation),
                ),
                (
                    "last_good_fnv1a64",
                    offset_of!(SrxSeqlockReaderState, last_good_fnv1a64),
                ),
                (
                    "dropped_stale_frames",
                    offset_of!(SrxSeqlockReaderState, dropped_stale_frames),
                ),
            ],
        },
    );
    m.insert(
        "srx_SeqlockStepResult_t",
        StructLayout {
            size: size_of::<SrxSeqlockStepResult>(),
            offsets: &[
                ("state", offset_of!(SrxSeqlockStepResult, state)),
                ("status", offset_of!(SrxSeqlockStepResult, status)),
                ("pad0", offset_of!(SrxSeqlockStepResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_KeyChordPod_t",
        StructLayout {
            size: size_of::<SrxKeyChordPod>(),
            offsets: &[
                ("key", offset_of!(SrxKeyChordPod, key)),
                ("ctrl", offset_of!(SrxKeyChordPod, ctrl)),
                ("alt", offset_of!(SrxKeyChordPod, alt)),
                ("shift", offset_of!(SrxKeyChordPod, shift)),
                ("meta", offset_of!(SrxKeyChordPod, meta)),
            ],
        },
    );
    m.insert(
        "srx_TelemetryRateState_t",
        StructLayout {
            size: size_of::<SrxTelemetryRateState>(),
            offsets: &[
                (
                    "device_lost_seen",
                    offset_of!(SrxTelemetryRateState, device_lost_seen),
                ),
                (
                    "recorded_count",
                    offset_of!(SrxTelemetryRateState, recorded_count),
                ),
                (
                    "dropped_count",
                    offset_of!(SrxTelemetryRateState, dropped_count),
                ),
                ("pad0", offset_of!(SrxTelemetryRateState, pad0)),
                (
                    "last_recorded_ms",
                    offset_of!(SrxTelemetryRateState, last_recorded_ms),
                ),
            ],
        },
    );
    m.insert(
        "srx_TelemetryDecision_t",
        StructLayout {
            size: size_of::<SrxTelemetryDecision>(),
            offsets: &[
                ("state", offset_of!(SrxTelemetryDecision, state)),
                ("accepted", offset_of!(SrxTelemetryDecision, accepted)),
                ("pad0", offset_of!(SrxTelemetryDecision, pad0)),
                ("pad1", offset_of!(SrxTelemetryDecision, pad1)),
                ("pad2", offset_of!(SrxTelemetryDecision, pad2)),
            ],
        },
    );
    // widgets
    m.insert(
        "srx_ViewportScrollState_t",
        StructLayout {
            size: size_of::<SrxViewportScrollState>(),
            offsets: &[
                (
                    "total_height_px",
                    offset_of!(SrxViewportScrollState, total_height_px),
                ),
                (
                    "viewport_h_px",
                    offset_of!(SrxViewportScrollState, viewport_h_px),
                ),
                (
                    "scroll_y_px",
                    offset_of!(SrxViewportScrollState, scroll_y_px),
                ),
                ("pad0", offset_of!(SrxViewportScrollState, pad0)),
            ],
        },
    );
    m.insert(
        "srx_ScrollbarThumbPod_t",
        StructLayout {
            size: size_of::<SrxScrollbarThumbPod>(),
            offsets: &[
                ("visible", offset_of!(SrxScrollbarThumbPod, visible)),
                ("pad0", offset_of!(SrxScrollbarThumbPod, pad0)),
                ("pad1", offset_of!(SrxScrollbarThumbPod, pad1)),
                ("bar_x", offset_of!(SrxScrollbarThumbPod, bar_x)),
                ("thumb_y", offset_of!(SrxScrollbarThumbPod, thumb_y)),
                ("thumb_h", offset_of!(SrxScrollbarThumbPod, thumb_h)),
            ],
        },
    );
    m.insert(
        "srx_DiffSummaryPod_t",
        StructLayout {
            size: size_of::<SrxDiffSummaryPod>(),
            offsets: &[
                ("additions", offset_of!(SrxDiffSummaryPod, additions)),
                ("deletions", offset_of!(SrxDiffSummaryPod, deletions)),
                ("hunks", offset_of!(SrxDiffSummaryPod, hunks)),
                (
                    "context_lines",
                    offset_of!(SrxDiffSummaryPod, context_lines),
                ),
            ],
        },
    );
    m.insert(
        "srx_PaletteSelectionState_t",
        StructLayout {
            size: size_of::<SrxPaletteSelectionState>(),
            offsets: &[
                (
                    "match_count",
                    offset_of!(SrxPaletteSelectionState, match_count),
                ),
                ("selected", offset_of!(SrxPaletteSelectionState, selected)),
                (
                    "scroll_top",
                    offset_of!(SrxPaletteSelectionState, scroll_top),
                ),
                (
                    "max_visible",
                    offset_of!(SrxPaletteSelectionState, max_visible),
                ),
            ],
        },
    );
    m.insert(
        "srx_FuzzyScoreState_t",
        StructLayout {
            size: size_of::<SrxFuzzyScoreState>(),
            offsets: &[
                ("score", offset_of!(SrxFuzzyScoreState, score)),
                (
                    "matched_count",
                    offset_of!(SrxFuzzyScoreState, matched_count),
                ),
                (
                    "has_last_match",
                    offset_of!(SrxFuzzyScoreState, has_last_match),
                ),
                ("pad0", offset_of!(SrxFuzzyScoreState, pad0)),
                ("pad1", offset_of!(SrxFuzzyScoreState, pad1)),
                (
                    "last_match_idx",
                    offset_of!(SrxFuzzyScoreState, last_match_idx),
                ),
            ],
        },
    );
    m.insert(
        "srx_TileCellPod_t",
        StructLayout {
            size: size_of::<SrxTileCellPod>(),
            offsets: &[
                ("x", offset_of!(SrxTileCellPod, x)),
                ("y", offset_of!(SrxTileCellPod, y)),
                ("width", offset_of!(SrxTileCellPod, width)),
                ("height", offset_of!(SrxTileCellPod, height)),
            ],
        },
    );
    // text
    m.insert(
        "srx_CellWrapState_t",
        StructLayout {
            size: size_of::<SrxCellWrapState>(),
            offsets: &[
                (
                    "line_start_byte",
                    offset_of!(SrxCellWrapState, line_start_byte),
                ),
                ("col_used", offset_of!(SrxCellWrapState, col_used)),
                ("wraps_emitted", offset_of!(SrxCellWrapState, wraps_emitted)),
                ("pad0", offset_of!(SrxCellWrapState, pad0)),
            ],
        },
    );
    m.insert(
        "srx_CellWrapStepResult_t",
        StructLayout {
            size: size_of::<SrxCellWrapStepResult>(),
            offsets: &[
                ("state", offset_of!(SrxCellWrapStepResult, state)),
                (
                    "emit_end_byte",
                    offset_of!(SrxCellWrapStepResult, emit_end_byte),
                ),
                ("wrapped", offset_of!(SrxCellWrapStepResult, wrapped)),
                ("pad0", offset_of!(SrxCellWrapStepResult, pad0)),
                ("pad1", offset_of!(SrxCellWrapStepResult, pad1)),
            ],
        },
    );
    m.insert(
        "srx_LineYLookupPod_t",
        StructLayout {
            size: size_of::<SrxLineYLookupPod>(),
            offsets: &[
                ("found", offset_of!(SrxLineYLookupPod, found)),
                ("pad0", offset_of!(SrxLineYLookupPod, pad0)),
                ("pad1", offset_of!(SrxLineYLookupPod, pad1)),
                ("line_idx", offset_of!(SrxLineYLookupPod, line_idx)),
                (
                    "offset_in_line_px",
                    offset_of!(SrxLineYLookupPod, offset_in_line_px),
                ),
                ("pad2", offset_of!(SrxLineYLookupPod, pad2)),
            ],
        },
    );
    m.insert(
        "srx_VisibleRangePod_t",
        StructLayout {
            size: size_of::<SrxVisibleRangePod>(),
            offsets: &[
                ("start_line", offset_of!(SrxVisibleRangePod, start_line)),
                ("end_line", offset_of!(SrxVisibleRangePod, end_line)),
            ],
        },
    );
    // slab (SN-PREREQ-2)
    m.insert(
        "srx_SlabHandlePod_t",
        StructLayout {
            size: size_of::<SrxSlabHandlePod>(),
            offsets: &[
                ("index", offset_of!(SrxSlabHandlePod, index)),
                ("generation", offset_of!(SrxSlabHandlePod, generation)),
                ("kind", offset_of!(SrxSlabHandlePod, kind)),
                ("flags", offset_of!(SrxSlabHandlePod, flags)),
                ("reserved", offset_of!(SrxSlabHandlePod, reserved)),
            ],
        },
    );
    m.insert(
        "srx_SlabRegionPod_t",
        StructLayout {
            size: size_of::<SrxSlabRegionPod>(),
            offsets: &[
                ("arena_id", offset_of!(SrxSlabRegionPod, arena_id)),
                ("byte_offset", offset_of!(SrxSlabRegionPod, byte_offset)),
                ("byte_len", offset_of!(SrxSlabRegionPod, byte_len)),
                ("align_bytes", offset_of!(SrxSlabRegionPod, align_bytes)),
            ],
        },
    );
    m.insert(
        "srx_SlabTableState_t",
        StructLayout {
            size: size_of::<SrxSlabTableState>(),
            offsets: &[
                ("capacity", offset_of!(SrxSlabTableState, capacity)),
                ("live_count", offset_of!(SrxSlabTableState, live_count)),
                ("free_count", offset_of!(SrxSlabTableState, free_count)),
                (
                    "next_bump_slot",
                    offset_of!(SrxSlabTableState, next_bump_slot),
                ),
                ("epoch", offset_of!(SrxSlabTableState, epoch)),
                ("alloc_ops", offset_of!(SrxSlabTableState, alloc_ops)),
                ("free_ops", offset_of!(SrxSlabTableState, free_ops)),
                (
                    "stale_rejects",
                    offset_of!(SrxSlabTableState, stale_rejects),
                ),
                ("oob_rejects", offset_of!(SrxSlabTableState, oob_rejects)),
                (
                    "overflow_rejects",
                    offset_of!(SrxSlabTableState, overflow_rejects),
                ),
            ],
        },
    );
    m.insert(
        "srx_SlabAllocResult_t",
        StructLayout {
            size: size_of::<SrxSlabAllocResult>(),
            offsets: &[
                ("state", offset_of!(SrxSlabAllocResult, state)),
                ("handle", offset_of!(SrxSlabAllocResult, handle)),
                ("status", offset_of!(SrxSlabAllocResult, status)),
                ("pad0", offset_of!(SrxSlabAllocResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_SlabArenaCursor_t",
        StructLayout {
            size: size_of::<SrxSlabArenaCursor>(),
            offsets: &[
                ("arena_id", offset_of!(SrxSlabArenaCursor, arena_id)),
                ("cap_bytes", offset_of!(SrxSlabArenaCursor, cap_bytes)),
                ("cursor_bytes", offset_of!(SrxSlabArenaCursor, cursor_bytes)),
                ("peak_bytes", offset_of!(SrxSlabArenaCursor, peak_bytes)),
                ("alloc_count", offset_of!(SrxSlabArenaCursor, alloc_count)),
                ("reset_count", offset_of!(SrxSlabArenaCursor, reset_count)),
                ("oom_rejects", offset_of!(SrxSlabArenaCursor, oom_rejects)),
                ("pad0", offset_of!(SrxSlabArenaCursor, pad0)),
            ],
        },
    );
    m.insert(
        "srx_SlabArenaAllocResult_t",
        StructLayout {
            size: size_of::<SrxSlabArenaAllocResult>(),
            offsets: &[
                ("cursor", offset_of!(SrxSlabArenaAllocResult, cursor)),
                ("region", offset_of!(SrxSlabArenaAllocResult, region)),
                ("status", offset_of!(SrxSlabArenaAllocResult, status)),
                ("pad0", offset_of!(SrxSlabArenaAllocResult, pad0)),
            ],
        },
    );
    m.insert(
        "srx_MarshalFrameBatchPod_t",
        StructLayout {
            size: size_of::<SrxMarshalFrameBatchPod>(),
            offsets: &[
                ("frame_seq", offset_of!(SrxMarshalFrameBatchPod, frame_seq)),
                ("op_count", offset_of!(SrxMarshalFrameBatchPod, op_count)),
                (
                    "dirty_panes",
                    offset_of!(SrxMarshalFrameBatchPod, dirty_panes),
                ),
                (
                    "slab_bytes_used",
                    offset_of!(SrxMarshalFrameBatchPod, slab_bytes_used),
                ),
                (
                    "handle_epoch_lo",
                    offset_of!(SrxMarshalFrameBatchPod, handle_epoch_lo),
                ),
                ("fnv1a64", offset_of!(SrxMarshalFrameBatchPod, fnv1a64)),
            ],
        },
    );
    m
}

fn parse_u_lit(raw: &str) -> Result<usize, String> {
    let trimmed = raw.trim().trim_end_matches('u');
    trimmed
        .parse::<usize>()
        .map_err(|e| format!("invalid integer literal '{raw}': {e}"))
}

#[test]
fn all_wave2_c11_headers_match_rust_mirrors() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;
    let layouts = rust_layouts();
    let mut size_checks = 0usize;
    let mut offset_checks = 0usize;

    for module in WAVE2_MODULES {
        let header_path = repo_root.join(format!("wave2/{module}/abi/{module}.h"));
        let src = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            src.contains(&format!("#define SRX_ABI_VERSION {SRX_ABI_VERSION}u")),
            "{}: missing SRX_ABI_VERSION == {SRX_ABI_VERSION}u",
            header_path.display()
        );

        for line in src.lines() {
            let t = line.trim();
            if let Some(rest) = t
                .strip_prefix("_Static_assert(sizeof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(sizeof("))
            {
                let Some((ty_name, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed sizeof assert: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed sizeof assert rhs: {t}"));
                };
                let c_size = parse_u_lit(num_raw)?;
                let Some(rust) = layouts.get(ty_name.trim()) else {
                    return Err(format!("missing Rust mirror for C struct '{ty_name}'"));
                };
                assert_eq!(rust.size, c_size, "{module}: size mismatch for {ty_name}");
                size_checks += 1;
            } else if let Some(rest) = t
                .strip_prefix("_Static_assert(offsetof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(offsetof("))
            {
                let Some((pair, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed offsetof assert: {t}"));
                };
                let Some((ty_name, field_name)) = pair.split_once(',') else {
                    return Err(format!("malformed offsetof target: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed offsetof rhs: {t}"));
                };
                let c_off = parse_u_lit(num_raw)?;
                let ty = ty_name.trim();
                let field = field_name.trim();
                let Some(rust) = layouts.get(ty) else {
                    return Err(format!("missing Rust mirror for C struct '{ty}'"));
                };
                let Some((_, r_off)) = rust.offsets.iter().find(|(n, _)| *n == field) else {
                    return Err(format!("missing Rust offset entry for {ty}.{field}"));
                };
                assert_eq!(*r_off, c_off, "{module}: offset mismatch for {ty}.{field}");
                offset_checks += 1;
            }
        }
    }

    assert!(
        size_checks >= layouts.len(),
        "checked {size_checks} sizes, expected >= {}",
        layouts.len()
    );
    assert!(
        offset_checks >= 150,
        "expected >= 150 offset checks, got {offset_checks}"
    );
    Ok(())
}

extern "C" fn ok_cb(_ctx: *mut c_void) -> u32 {
    42
}

extern "C" fn panic_cb(_ctx: *mut c_void) -> u32 {
    guard_ffi_callback(|| -> u32 { panic!("simulated FFI boundary panic") })
}

#[test]
fn catch_unwind_guard_traps_panics_cleanly() {
    assert_eq!(guard_ffi_callback(|| 7), 7);
    assert_eq!(
        guard_ffi_callback(|| -> u32 { panic!("boom") }),
        SRX_FFI_PANIC_STATUS
    );
    // SAFETY: `ok_cb` and `panic_cb` ignore `ctx` and are valid `extern "C"` functions.
    #[allow(unsafe_code)]
    unsafe {
        assert_eq!(invoke_c_callback_guarded(ok_cb, core::ptr::null_mut()), 42);
        assert_eq!(
            invoke_c_callback_guarded(panic_cb, core::ptr::null_mut()),
            SRX_FFI_PANIC_STATUS
        );
    }
}

fn wave3_rust_layouts() -> BTreeMap<&'static str, StructLayout> {
    use pn_ffi::wave3::*;
    let mut m = BTreeMap::new();
    m.insert(
        "srx_arr_u16_32_t",
        StructLayout {
            size: size_of::<SrxArrU16_32>(),
            offsets: &[("data", offset_of!(SrxArrU16_32, data))],
        },
    );
    m.insert(
        "srx_arr_u8_10_t",
        StructLayout {
            size: size_of::<SrxArrU8_10>(),
            offsets: &[("data", offset_of!(SrxArrU8_10, data))],
        },
    );
    m.insert(
        "srx_arr_u16_10_t",
        StructLayout {
            size: size_of::<SrxArrU16_10>(),
            offsets: &[("data", offset_of!(SrxArrU16_10, data))],
        },
    );
    m.insert(
        "srx_arr_u64_10_t",
        StructLayout {
            size: size_of::<SrxArrU64_10>(),
            offsets: &[("data", offset_of!(SrxArrU64_10, data))],
        },
    );
    m.insert(
        "srx_fidelity__FidelitySnapshotPod_t",
        StructLayout {
            size: size_of::<SrxFidelitySnapshotPod>(),
            offsets: &[
                ("min_tier", offset_of!(SrxFidelitySnapshotPod, min_tier)),
                ("max_tier", offset_of!(SrxFidelitySnapshotPod, max_tier)),
                (
                    "refresh_mhz",
                    offset_of!(SrxFidelitySnapshotPod, refresh_mhz),
                ),
                (
                    "adapter_kind",
                    offset_of!(SrxFidelitySnapshotPod, adapter_kind),
                ),
                (
                    "power_source",
                    offset_of!(SrxFidelitySnapshotPod, power_source),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelitySnapshotPod, thermal_level),
                ),
                (
                    "remote_kind",
                    offset_of!(SrxFidelitySnapshotPod, remote_kind),
                ),
                ("probe_ok", offset_of!(SrxFidelitySnapshotPod, probe_ok)),
                (
                    "backdrop_mode",
                    offset_of!(SrxFidelitySnapshotPod, backdrop_mode),
                ),
                (
                    "theme_index",
                    offset_of!(SrxFidelitySnapshotPod, theme_index),
                ),
                (
                    "reduced_motion",
                    offset_of!(SrxFidelitySnapshotPod, reduced_motion),
                ),
                (
                    "reduced_transparency",
                    offset_of!(SrxFidelitySnapshotPod, reduced_transparency),
                ),
                (
                    "high_contrast",
                    offset_of!(SrxFidelitySnapshotPod, high_contrast),
                ),
                (
                    "true_black_oled",
                    offset_of!(SrxFidelitySnapshotPod, true_black_oled),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelitySnapshotPod, memory_pressure),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelitySnapshotPod, software_fallback),
                ),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityPressurePod_t",
        StructLayout {
            size: size_of::<SrxFidelityPressurePod>(),
            offsets: &[
                (
                    "has_host_ceiling",
                    offset_of!(SrxFidelityPressurePod, has_host_ceiling),
                ),
                (
                    "host_max_tier",
                    offset_of!(SrxFidelityPressurePod, host_max_tier),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelityPressurePod, software_fallback),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelityPressurePod, memory_pressure),
                ),
                (
                    "has_thermal",
                    offset_of!(SrxFidelityPressurePod, has_thermal),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelityPressurePod, thermal_level),
                ),
                ("has_power", offset_of!(SrxFidelityPressurePod, has_power)),
                (
                    "power_source",
                    offset_of!(SrxFidelityPressurePod, power_source),
                ),
                (
                    "pressure_active",
                    offset_of!(SrxFidelityPressurePod, pressure_active),
                ),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityStateOut_t",
        StructLayout {
            size: size_of::<SrxFidelityStateOut>(),
            offsets: &[
                ("mode", offset_of!(SrxFidelityStateOut, mode)),
                ("requested", offset_of!(SrxFidelityStateOut, requested)),
                ("effective", offset_of!(SrxFidelityStateOut, effective)),
                ("clamp_mask", offset_of!(SrxFidelityStateOut, clamp_mask)),
                (
                    "latched_backdrop",
                    offset_of!(SrxFidelityStateOut, latched_backdrop),
                ),
                (
                    "backdrop_opaque",
                    offset_of!(SrxFidelityStateOut, backdrop_opaque),
                ),
                (
                    "scrim_min_bps",
                    offset_of!(SrxFidelityStateOut, scrim_min_bps),
                ),
                (
                    "oscillation_level",
                    offset_of!(SrxFidelityStateOut, oscillation_level),
                ),
                (
                    "session_latched",
                    offset_of!(SrxFidelityStateOut, session_latched),
                ),
                ("ewma_p95_us", offset_of!(SrxFidelityStateOut, ewma_p95_us)),
            ],
        },
    );
    m.insert(
        "srx_fidelity__VramHeadroomPod_t",
        StructLayout {
            size: size_of::<SrxVramHeadroomPod>(),
            offsets: &[
                ("has_budget", offset_of!(SrxVramHeadroomPod, has_budget)),
                ("has_usage", offset_of!(SrxVramHeadroomPod, has_usage)),
                ("budget_bytes", offset_of!(SrxVramHeadroomPod, budget_bytes)),
                ("usage_bytes", offset_of!(SrxVramHeadroomPod, usage_bytes)),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityPolicyState_t",
        StructLayout {
            size: size_of::<SrxFidelityPolicyState>(),
            offsets: &[
                ("min_tier", offset_of!(SrxFidelityPolicyState, min_tier)),
                ("max_tier", offset_of!(SrxFidelityPolicyState, max_tier)),
                (
                    "refresh_mhz",
                    offset_of!(SrxFidelityPolicyState, refresh_mhz),
                ),
                (
                    "adapter_kind",
                    offset_of!(SrxFidelityPolicyState, adapter_kind),
                ),
                (
                    "power_source",
                    offset_of!(SrxFidelityPolicyState, power_source),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelityPolicyState, thermal_level),
                ),
                (
                    "remote_kind",
                    offset_of!(SrxFidelityPolicyState, remote_kind),
                ),
                ("probe_ok", offset_of!(SrxFidelityPolicyState, probe_ok)),
                (
                    "backdrop_mode",
                    offset_of!(SrxFidelityPolicyState, backdrop_mode),
                ),
                (
                    "theme_index",
                    offset_of!(SrxFidelityPolicyState, theme_index),
                ),
                (
                    "reduced_motion",
                    offset_of!(SrxFidelityPolicyState, reduced_motion),
                ),
                (
                    "reduced_transparency",
                    offset_of!(SrxFidelityPolicyState, reduced_transparency),
                ),
                (
                    "high_contrast",
                    offset_of!(SrxFidelityPolicyState, high_contrast),
                ),
                (
                    "true_black_oled",
                    offset_of!(SrxFidelityPolicyState, true_black_oled),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelityPolicyState, memory_pressure),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelityPolicyState, software_fallback),
                ),
                ("mode", offset_of!(SrxFidelityPolicyState, mode)),
                (
                    "pinned_tier",
                    offset_of!(SrxFidelityPolicyState, pinned_tier),
                ),
                ("effective", offset_of!(SrxFidelityPolicyState, effective)),
                (
                    "budget_tier",
                    offset_of!(SrxFidelityPolicyState, budget_tier),
                ),
                ("clamp_mask", offset_of!(SrxFidelityPolicyState, clamp_mask)),
                (
                    "has_host_ceiling",
                    offset_of!(SrxFidelityPolicyState, has_host_ceiling),
                ),
                (
                    "host_max_tier",
                    offset_of!(SrxFidelityPolicyState, host_max_tier),
                ),
                (
                    "latched_backdrop",
                    offset_of!(SrxFidelityPolicyState, latched_backdrop),
                ),
                (
                    "ewma_initialized",
                    offset_of!(SrxFidelityPolicyState, ewma_initialized),
                ),
                (
                    "oscillation_level",
                    offset_of!(SrxFidelityPolicyState, oscillation_level),
                ),
                (
                    "session_latched",
                    offset_of!(SrxFidelityPolicyState, session_latched),
                ),
                (
                    "window_start_ms",
                    offset_of!(SrxFidelityPolicyState, window_start_ms),
                ),
                (
                    "ewma_p95_us",
                    offset_of!(SrxFidelityPolicyState, ewma_p95_us),
                ),
                (
                    "last_timestamp_ms",
                    offset_of!(SrxFidelityPolicyState, last_timestamp_ms),
                ),
                (
                    "last_transition_ms",
                    offset_of!(SrxFidelityPolicyState, last_transition_ms),
                ),
                (
                    "quiescent_wall_ms",
                    offset_of!(SrxFidelityPolicyState, quiescent_wall_ms),
                ),
                (
                    "clean_active_ms",
                    offset_of!(SrxFidelityPolicyState, clean_active_ms),
                ),
                (
                    "clean_active_frames",
                    offset_of!(SrxFidelityPolicyState, clean_active_frames),
                ),
                (
                    "active_cooldown_ms",
                    offset_of!(SrxFidelityPolicyState, active_cooldown_ms),
                ),
                ("bins", offset_of!(SrxFidelityPolicyState, bins)),
                ("tx_from", offset_of!(SrxFidelityPolicyState, tx_from)),
                ("tx_to", offset_of!(SrxFidelityPolicyState, tx_to)),
                ("tx_mask", offset_of!(SrxFidelityPolicyState, tx_mask)),
                ("tx_ts", offset_of!(SrxFidelityPolicyState, tx_ts)),
                ("tx_head", offset_of!(SrxFidelityPolicyState, tx_head)),
                ("tx_len", offset_of!(SrxFidelityPolicyState, tx_len)),
            ],
        },
    );
    m.insert(
        "srx_pacer__NativeDeadlineResult_t",
        StructLayout {
            size: size_of::<SrxNativeDeadlineResult>(),
            offsets: &[
                (
                    "has_deadline",
                    offset_of!(SrxNativeDeadlineResult, has_deadline),
                ),
                (
                    "deadline_ns",
                    offset_of!(SrxNativeDeadlineResult, deadline_ns),
                ),
            ],
        },
    );
    m.insert(
        "srx_pacer__NativeFramePacerState_t",
        StructLayout {
            size: size_of::<SrxNativeFramePacerState>(),
            offsets: &[
                ("mode", offset_of!(SrxNativeFramePacerState, mode)),
                (
                    "has_last_present",
                    offset_of!(SrxNativeFramePacerState, has_last_present),
                ),
                (
                    "refresh_mhz",
                    offset_of!(SrxNativeFramePacerState, refresh_mhz),
                ),
                (
                    "last_present_ns",
                    offset_of!(SrxNativeFramePacerState, last_present_ns),
                ),
            ],
        },
    );
    m.insert(
        "srx_slice_t",
        StructLayout {
            size: size_of::<SrxSlice>(),
            offsets: &[
                ("arena_id", offset_of!(SrxSlice, arena_id)),
                ("offset", offset_of!(SrxSlice, offset)),
                ("len", offset_of!(SrxSlice, len)),
                ("reserved", offset_of!(SrxSlice, reserved)),
            ],
        },
    );
    m.insert(
        "srx_arr_u8_4096_t",
        StructLayout {
            size: size_of::<SrxArrU8_4096>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_64_t",
        StructLayout {
            size: size_of::<SrxArrU32_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_64_t",
        StructLayout {
            size: size_of::<SrxArrU8_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_256_t",
        StructLayout {
            size: size_of::<SrxArrU32_256>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u64_32_t",
        StructLayout {
            size: size_of::<SrxArrU64_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_32_t",
        StructLayout {
            size: size_of::<SrxArrU8_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u64_64_t",
        StructLayout {
            size: size_of::<SrxArrU64_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_16_t",
        StructLayout {
            size: size_of::<SrxArrU32_16>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_16_t",
        StructLayout {
            size: size_of::<SrxArrU8_16>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arena__FrameSlab4096_t",
        StructLayout {
            size: size_of::<SrxFrameSlab4096>(),
            offsets: &[
                ("arena_id", offset_of!(SrxFrameSlab4096, arena_id)),
                ("cursor", offset_of!(SrxFrameSlab4096, cursor)),
                ("peak", offset_of!(SrxFrameSlab4096, peak)),
                ("resets", offset_of!(SrxFrameSlab4096, resets)),
                ("oom_rejects", offset_of!(SrxFrameSlab4096, oom_rejects)),
                ("buf", offset_of!(SrxFrameSlab4096, buf)),
            ],
        },
    );
    m.insert(
        "srx_arena__FrameSlice_t",
        StructLayout {
            size: size_of::<SrxFrameSlice>(),
            offsets: &[
                ("arena_id", offset_of!(SrxFrameSlice, arena_id)),
                ("offset", offset_of!(SrxFrameSlice, offset)),
                ("len", offset_of!(SrxFrameSlice, len)),
                ("reserved", offset_of!(SrxFrameSlice, reserved)),
            ],
        },
    );
    m.insert(
        "srx_epoch__ObserverTable64_t",
        StructLayout {
            size: size_of::<SrxObserverTable64>(),
            offsets: &[
                ("workspace", offset_of!(SrxObserverTable64, workspace)),
                ("live_count", offset_of!(SrxObserverTable64, live_count)),
                (
                    "total_reclaimed",
                    offset_of!(SrxObserverTable64, total_reclaimed),
                ),
                ("panes", offset_of!(SrxObserverTable64, panes)),
                ("gens", offset_of!(SrxObserverTable64, gens)),
                ("live", offset_of!(SrxObserverTable64, live)),
            ],
        },
    );
    m.insert(
        "srx_intent__IntentItem_t",
        StructLayout {
            size: size_of::<SrxIntentItem>(),
            offsets: &[
                ("op_tag", offset_of!(SrxIntentItem, op_tag)),
                ("payload", offset_of!(SrxIntentItem, payload)),
            ],
        },
    );
    m.insert(
        "srx_intent__IntentRing256_t",
        StructLayout {
            size: size_of::<SrxIntentRing256>(),
            offsets: &[
                ("ops", offset_of!(SrxIntentRing256, ops)),
                ("payloads", offset_of!(SrxIntentRing256, payloads)),
                ("head", offset_of!(SrxIntentRing256, head)),
                ("tail", offset_of!(SrxIntentRing256, tail)),
                ("len", offset_of!(SrxIntentRing256, len)),
                ("draining", offset_of!(SrxIntentRing256, draining)),
                ("total_pushed", offset_of!(SrxIntentRing256, total_pushed)),
                ("total_drained", offset_of!(SrxIntentRing256, total_drained)),
                ("rejected_full", offset_of!(SrxIntentRing256, rejected_full)),
                (
                    "rejected_reentrant",
                    offset_of!(SrxIntentRing256, rejected_reentrant),
                ),
            ],
        },
    );
    m.insert(
        "srx_res_arena__FrameSlice_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResFrameSliceArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResU32ArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u8_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResU8ArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_handle_u64_epoch__EpochErr_t",
        StructLayout {
            size: size_of::<SrxResHandleU64EpochErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_intent__IntentErr_t",
        StructLayout {
            size: size_of::<SrxResU32IntentErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_intent__IntentItem_intent__IntentErr_t",
        StructLayout {
            size: size_of::<SrxResIntentItemIntentErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_overlay__OverlayStack32_t",
        StructLayout {
            size: size_of::<SrxOverlayStack32>(),
            offsets: &[
                ("ids", offset_of!(SrxOverlayStack32, ids)),
                ("orders", offset_of!(SrxOverlayStack32, orders)),
                ("layers", offset_of!(SrxOverlayStack32, layers)),
                ("traps_focus", offset_of!(SrxOverlayStack32, traps_focus)),
                ("len", offset_of!(SrxOverlayStack32, len)),
                ("next_order", offset_of!(SrxOverlayStack32, next_order)),
                ("xs", offset_of!(SrxOverlayStack32, xs)),
                ("ys", offset_of!(SrxOverlayStack32, ys)),
                ("ws", offset_of!(SrxOverlayStack32, ws)),
                ("hs", offset_of!(SrxOverlayStack32, hs)),
            ],
        },
    );
    m.insert(
        "srx_signals__SignalGraph64_t",
        StructLayout {
            size: size_of::<SrxSignalGraph64>(),
            offsets: &[
                ("owners", offset_of!(SrxSignalGraph64, owners)),
                ("values", offset_of!(SrxSignalGraph64, values)),
                ("live", offset_of!(SrxSignalGraph64, live)),
                ("dep_mask", offset_of!(SrxSignalGraph64, dep_mask)),
                ("parent_mask", offset_of!(SrxSignalGraph64, parent_mask)),
                ("live_count", offset_of!(SrxSignalGraph64, live_count)),
            ],
        },
    );
    m.insert(
        "srx_a11y_guard__LocalEditGuardPod_t",
        StructLayout {
            size: size_of::<SrxLocalEditGuardPod>(),
            offsets: &[
                (
                    "expected_rev",
                    offset_of!(SrxLocalEditGuardPod, expected_rev),
                ),
                ("current_rev", offset_of!(SrxLocalEditGuardPod, current_rev)),
                (
                    "expected_gen",
                    offset_of!(SrxLocalEditGuardPod, expected_gen),
                ),
                ("current_gen", offset_of!(SrxLocalEditGuardPod, current_gen)),
                ("utf8_bytes", offset_of!(SrxLocalEditGuardPod, utf8_bytes)),
                ("is_focused", offset_of!(SrxLocalEditGuardPod, is_focused)),
                ("is_enabled", offset_of!(SrxLocalEditGuardPod, is_enabled)),
                ("is_readonly", offset_of!(SrxLocalEditGuardPod, is_readonly)),
                (
                    "safety_modal_active",
                    offset_of!(SrxLocalEditGuardPod, safety_modal_active),
                ),
                (
                    "ime_preedit_active",
                    offset_of!(SrxLocalEditGuardPod, ime_preedit_active),
                ),
            ],
        },
    );
    m.insert(
        "srx_text_fold__TextFoldOut_t",
        StructLayout {
            size: size_of::<SrxTextFoldOut>(),
            offsets: &[
                ("c0", offset_of!(SrxTextFoldOut, c0)),
                ("c1", offset_of!(SrxTextFoldOut, c1)),
                ("c2", offset_of!(SrxTextFoldOut, c2)),
                ("len", offset_of!(SrxTextFoldOut, len)),
                ("pad0", offset_of!(SrxTextFoldOut, pad0)),
                ("pad1", offset_of!(SrxTextFoldOut, pad1)),
                ("pad2", offset_of!(SrxTextFoldOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_tv__TvGrid16_t",
        StructLayout {
            size: size_of::<SrxTvGrid16>(),
            offsets: &[
                ("cols", offset_of!(SrxTvGrid16, cols)),
                ("rows", offset_of!(SrxTvGrid16, rows)),
                ("count", offset_of!(SrxTvGrid16, count)),
                ("has_focus", offset_of!(SrxTvGrid16, has_focus)),
                ("focused_id", offset_of!(SrxTvGrid16, focused_id)),
                ("ids", offset_of!(SrxTvGrid16, ids)),
                ("tx", offset_of!(SrxTvGrid16, tx)),
                ("ty", offset_of!(SrxTvGrid16, ty)),
                ("cw", offset_of!(SrxTvGrid16, cw)),
                ("ch", offset_of!(SrxTvGrid16, ch)),
                ("stale", offset_of!(SrxTvGrid16, stale)),
                ("occ", offset_of!(SrxTvGrid16, occ)),
            ],
        },
    );
    m.insert(
        "srx_res_u32_overlay__OverlayErr_t",
        StructLayout {
            size: size_of::<SrxResU32OverlayErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u64_overlay__OverlayErr_t",
        StructLayout {
            size: size_of::<SrxResU64OverlayErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_signals__SignalErr_t",
        StructLayout {
            size: size_of::<SrxResU32SignalErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u64_signals__SignalErr_t",
        StructLayout {
            size: size_of::<SrxResU64SignalErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_tv__TvGrid16_tv__TvErr_t",
        StructLayout {
            size: size_of::<SrxResTvGrid16TvErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_tv__TvErr_t",
        StructLayout {
            size: size_of::<SrxResU32TvErr>(),
            offsets: &[],
        },
    );
    // wave3/pn_widgets
    m.insert(
        "srx_arr_u8_512_t",
        StructLayout {
            size: size_of::<SrxArrU8_512>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_32_t",
        StructLayout {
            size: size_of::<SrxArrU32_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_i32_32_t",
        StructLayout {
            size: size_of::<SrxArrI32_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_129_t",
        StructLayout {
            size: size_of::<SrxArrU32_129>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_diff__DiffSummary_t",
        StructLayout {
            size: size_of::<SrxDiffSummary>(),
            offsets: &[
                ("additions", offset_of!(SrxDiffSummary, additions)),
                ("deletions", offset_of!(SrxDiffSummary, deletions)),
                ("hunks", offset_of!(SrxDiffSummary, hunks)),
                ("context_lines", offset_of!(SrxDiffSummary, context_lines)),
            ],
        },
    );
    m.insert(
        "srx_diff__UnifiedDiff64_t",
        StructLayout {
            size: size_of::<SrxUnifiedDiff64>(),
            offsets: &[
                ("kinds", offset_of!(SrxUnifiedDiff64, kinds)),
                ("sigils", offset_of!(SrxUnifiedDiff64, sigils)),
                ("count", offset_of!(SrxUnifiedDiff64, count)),
                ("summary", offset_of!(SrxUnifiedDiff64, summary)),
            ],
        },
    );
    m.insert(
        "srx_action_list__ActionList32_t",
        StructLayout {
            size: size_of::<SrxActionList32>(),
            offsets: &[
                ("count", offset_of!(SrxActionList32, count)),
                ("focus_idx", offset_of!(SrxActionList32, focus_idx)),
                ("disabled", offset_of!(SrxActionList32, disabled)),
                ("label_lens", offset_of!(SrxActionList32, label_lens)),
                ("detail_lens", offset_of!(SrxActionList32, detail_lens)),
                ("labels", offset_of!(SrxActionList32, labels)),
                ("details", offset_of!(SrxActionList32, details)),
            ],
        },
    );
    m.insert(
        "srx_action_list__ActionFilterOut32_t",
        StructLayout {
            size: size_of::<SrxActionFilterOut32>(),
            offsets: &[
                ("count", offset_of!(SrxActionFilterOut32, count)),
                ("indices", offset_of!(SrxActionFilterOut32, indices)),
            ],
        },
    );
    m.insert(
        "srx_action_list__FoldedBuf64_t",
        StructLayout {
            size: size_of::<SrxFoldedBuf64>(),
            offsets: &[
                ("data", offset_of!(SrxFoldedBuf64, data)),
                ("len", offset_of!(SrxFoldedBuf64, len)),
            ],
        },
    );
    m.insert(
        "srx_input__PointerCapturePod_t",
        StructLayout {
            size: size_of::<SrxPointerCapturePod>(),
            offsets: &[
                ("owner_id", offset_of!(SrxPointerCapturePod, owner_id)),
                (
                    "modal_mount_ms",
                    offset_of!(SrxPointerCapturePod, modal_mount_ms),
                ),
                (
                    "modal_cooldown_until_ms",
                    offset_of!(SrxPointerCapturePod, modal_cooldown_until_ms),
                ),
                (
                    "cooldown_rejections",
                    offset_of!(SrxPointerCapturePod, cooldown_rejections),
                ),
                ("start_x", offset_of!(SrxPointerCapturePod, start_x)),
                ("start_y", offset_of!(SrxPointerCapturePod, start_y)),
                ("has_owner", offset_of!(SrxPointerCapturePod, has_owner)),
                ("button", offset_of!(SrxPointerCapturePod, button)),
                ("dragging", offset_of!(SrxPointerCapturePod, dragging)),
                (
                    "modal_active",
                    offset_of!(SrxPointerCapturePod, modal_active),
                ),
                (
                    "fresh_down_after_cooldown",
                    offset_of!(SrxPointerCapturePod, fresh_down_after_cooldown),
                ),
                ("pad0", offset_of!(SrxPointerCapturePod, pad0)),
                ("pad1", offset_of!(SrxPointerCapturePod, pad1)),
                ("pad2", offset_of!(SrxPointerCapturePod, pad2)),
            ],
        },
    );
    m.insert(
        "srx_input__PointerEndOut_t",
        StructLayout {
            size: size_of::<SrxPointerEndOut>(),
            offsets: &[
                ("owner_id", offset_of!(SrxPointerEndOut, owner_id)),
                ("had_owner", offset_of!(SrxPointerEndOut, had_owner)),
                ("was_dragging", offset_of!(SrxPointerEndOut, was_dragging)),
                ("pad0", offset_of!(SrxPointerEndOut, pad0)),
                ("pad1", offset_of!(SrxPointerEndOut, pad1)),
                ("pad2", offset_of!(SrxPointerEndOut, pad2)),
                ("pad3", offset_of!(SrxPointerEndOut, pad3)),
                ("pad4", offset_of!(SrxPointerEndOut, pad4)),
                ("pad5", offset_of!(SrxPointerEndOut, pad5)),
            ],
        },
    );
    m.insert(
        "srx_split_ratio__SplitRatioPod_t",
        StructLayout {
            size: size_of::<SrxSplitRatioPod>(),
            offsets: &[
                ("ratio_bp", offset_of!(SrxSplitRatioPod, ratio_bp)),
                (
                    "preview_ratio_bp",
                    offset_of!(SrxSplitRatioPod, preview_ratio_bp),
                ),
                ("gap_px", offset_of!(SrxSplitRatioPod, gap_px)),
                ("has_preview", offset_of!(SrxSplitRatioPod, has_preview)),
                ("direction", offset_of!(SrxSplitRatioPod, direction)),
                ("pad0", offset_of!(SrxSplitRatioPod, pad0)),
                ("pad1", offset_of!(SrxSplitRatioPod, pad1)),
            ],
        },
    );
    m.insert(
        "srx_palette__PaletteMatch_t",
        StructLayout {
            size: size_of::<SrxPaletteMatch>(),
            offsets: &[
                ("item_idx", offset_of!(SrxPaletteMatch, item_idx)),
                ("score", offset_of!(SrxPaletteMatch, score)),
                ("matched", offset_of!(SrxPaletteMatch, matched)),
            ],
        },
    );
    m.insert(
        "srx_palette__Palette32_t",
        StructLayout {
            size: size_of::<SrxPalette32>(),
            offsets: &[
                ("item_count", offset_of!(SrxPalette32, item_count)),
                ("labels", offset_of!(SrxPalette32, labels)),
                ("label_lens", offset_of!(SrxPalette32, label_lens)),
                ("match_count", offset_of!(SrxPalette32, match_count)),
                ("match_idx", offset_of!(SrxPalette32, match_idx)),
                ("match_score", offset_of!(SrxPalette32, match_score)),
                ("selected", offset_of!(SrxPalette32, selected)),
                ("max_visible", offset_of!(SrxPalette32, max_visible)),
            ],
        },
    );
    m.insert(
        "srx_viewport__VisibleRange_t",
        StructLayout {
            size: size_of::<SrxVisibleRange>(),
            offsets: &[
                ("start_line", offset_of!(SrxVisibleRange, start_line)),
                ("end_line", offset_of!(SrxVisibleRange, end_line)),
            ],
        },
    );
    m.insert(
        "srx_viewport__ThumbRect_t",
        StructLayout {
            size: size_of::<SrxThumbRect>(),
            offsets: &[
                ("visible", offset_of!(SrxThumbRect, visible)),
                ("bar_x", offset_of!(SrxThumbRect, bar_x)),
                ("thumb_y", offset_of!(SrxThumbRect, thumb_y)),
                ("thumb_h", offset_of!(SrxThumbRect, thumb_h)),
            ],
        },
    );
    m.insert(
        "srx_viewport__VirtualViewport128_t",
        StructLayout {
            size: size_of::<SrxVirtualViewport128>(),
            offsets: &[
                ("line_count", offset_of!(SrxVirtualViewport128, line_count)),
                ("prefix", offset_of!(SrxVirtualViewport128, prefix)),
                (
                    "scroll_y_px",
                    offset_of!(SrxVirtualViewport128, scroll_y_px),
                ),
                (
                    "viewport_h_px",
                    offset_of!(SrxVirtualViewport128, viewport_h_px),
                ),
            ],
        },
    );
    m.insert(
        "srx_arr_u32_128_t",
        StructLayout {
            size: size_of::<SrxArrU32_128>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_128_t",
        StructLayout {
            size: size_of::<SrxArrU8_128>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_safety__SafetyCapsuleState_t",
        StructLayout {
            size: size_of::<SrxSafetyCapsuleState>(),
            offsets: &[
                ("risk_tier", offset_of!(SrxSafetyCapsuleState, risk_tier)),
                ("cvd_safe", offset_of!(SrxSafetyCapsuleState, cvd_safe)),
                ("minimized", offset_of!(SrxSafetyCapsuleState, minimized)),
                (
                    "esc_hint_visible",
                    offset_of!(SrxSafetyCapsuleState, esc_hint_visible),
                ),
                ("sealed", offset_of!(SrxSafetyCapsuleState, sealed)),
                ("bg_lut_idx", offset_of!(SrxSafetyCapsuleState, bg_lut_idx)),
                ("fg_lut_idx", offset_of!(SrxSafetyCapsuleState, fg_lut_idx)),
                (
                    "border_lut_idx",
                    offset_of!(SrxSafetyCapsuleState, border_lut_idx),
                ),
            ],
        },
    );
    m.insert(
        "srx_safety__TvSafeRect_t",
        StructLayout {
            size: size_of::<SrxTvSafeRect>(),
            offsets: &[
                ("x", offset_of!(SrxTvSafeRect, x)),
                ("y", offset_of!(SrxTvSafeRect, y)),
                ("w", offset_of!(SrxTvSafeRect, w)),
                ("h", offset_of!(SrxTvSafeRect, h)),
            ],
        },
    );
    m.insert(
        "srx_editor__EditorPaintStats_t",
        StructLayout {
            size: size_of::<SrxEditorPaintStats>(),
            offsets: &[
                (
                    "visible_lines",
                    offset_of!(SrxEditorPaintStats, visible_lines),
                ),
                (
                    "glyph_slab_lines",
                    offset_of!(SrxEditorPaintStats, glyph_slab_lines),
                ),
                (
                    "shaped_run_lines",
                    offset_of!(SrxEditorPaintStats, shaped_run_lines),
                ),
                (
                    "ime_underline_emitted",
                    offset_of!(SrxEditorPaintStats, ime_underline_emitted),
                ),
            ],
        },
    );
    m.insert(
        "srx_editor__CodeEditor128_t",
        StructLayout {
            size: size_of::<SrxCodeEditor128>(),
            offsets: &[
                ("line_count", offset_of!(SrxCodeEditor128, line_count)),
                (
                    "line_height_px",
                    offset_of!(SrxCodeEditor128, line_height_px),
                ),
                ("viewport_h_px", offset_of!(SrxCodeEditor128, viewport_h_px)),
                ("scroll_y_px", offset_of!(SrxCodeEditor128, scroll_y_px)),
                ("caret_line", offset_of!(SrxCodeEditor128, caret_line)),
                ("caret_col", offset_of!(SrxCodeEditor128, caret_col)),
                ("has_selection", offset_of!(SrxCodeEditor128, has_selection)),
                ("sel_line", offset_of!(SrxCodeEditor128, sel_line)),
                ("sel_col", offset_of!(SrxCodeEditor128, sel_col)),
                (
                    "ime_preedit_active",
                    offset_of!(SrxCodeEditor128, ime_preedit_active),
                ),
                ("buffer_rev", offset_of!(SrxCodeEditor128, buffer_rev)),
                ("line_lens", offset_of!(SrxCodeEditor128, line_lens)),
                ("is_complex", offset_of!(SrxCodeEditor128, is_complex)),
            ],
        },
    );
    // wave3/pn_layout
    m.insert(
        "srx_arr_i32_8_t",
        StructLayout {
            size: size_of::<SrxArrI32_8>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_8_t",
        StructLayout {
            size: size_of::<SrxArrU32_8>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_256_t",
        StructLayout {
            size: size_of::<SrxArrU8_256>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_flex__SplitRect_t",
        StructLayout {
            size: size_of::<SrxSplitRect>(),
            offsets: &[
                ("x", offset_of!(SrxSplitRect, x)),
                ("y", offset_of!(SrxSplitRect, y)),
                ("width", offset_of!(SrxSplitRect, width)),
                ("height", offset_of!(SrxSplitRect, height)),
            ],
        },
    );
    m.insert(
        "srx_flex__SplitOut8_t",
        StructLayout {
            size: size_of::<SrxSplitOut8>(),
            offsets: &[
                ("count", offset_of!(SrxSplitOut8, count)),
                ("x", offset_of!(SrxSplitOut8, x)),
                ("y", offset_of!(SrxSplitOut8, y)),
                ("width", offset_of!(SrxSplitOut8, width)),
                ("height", offset_of!(SrxSplitOut8, height)),
            ],
        },
    );
    m.insert(
        "srx_heights__HeightIndex128_t",
        StructLayout {
            size: size_of::<SrxHeightIndex128>(),
            offsets: &[
                ("line_count", offset_of!(SrxHeightIndex128, line_count)),
                ("prefix", offset_of!(SrxHeightIndex128, prefix)),
            ],
        },
    );
    m.insert(
        "srx_heights__HeightOffset_t",
        StructLayout {
            size: size_of::<SrxHeightOffset>(),
            offsets: &[
                ("found", offset_of!(SrxHeightOffset, found)),
                ("offset", offset_of!(SrxHeightOffset, offset)),
            ],
        },
    );
    m.insert(
        "srx_heights__LineAtYResult_t",
        StructLayout {
            size: size_of::<SrxLineAtYResult>(),
            offsets: &[
                ("found", offset_of!(SrxLineAtYResult, found)),
                ("line_idx", offset_of!(SrxLineAtYResult, line_idx)),
                (
                    "offset_in_line",
                    offset_of!(SrxLineAtYResult, offset_in_line),
                ),
            ],
        },
    );
    m.insert(
        "srx_heights__LineRange_t",
        StructLayout {
            size: size_of::<SrxLineRange>(),
            offsets: &[
                ("start", offset_of!(SrxLineRange, start)),
                ("end", offset_of!(SrxLineRange, end)),
            ],
        },
    );
    m.insert(
        "srx_text__Utf8Line256_t",
        StructLayout {
            size: size_of::<SrxUtf8Line256>(),
            offsets: &[
                ("bytes", offset_of!(SrxUtf8Line256, bytes)),
                ("len", offset_of!(SrxUtf8Line256, len)),
            ],
        },
    );
    m.insert(
        "srx_text__Utf8Step_t",
        StructLayout {
            size: size_of::<SrxUtf8Step>(),
            offsets: &[
                ("codepoint", offset_of!(SrxUtf8Step, codepoint)),
                ("byte_len", offset_of!(SrxUtf8Step, byte_len)),
                ("valid", offset_of!(SrxUtf8Step, valid)),
            ],
        },
    );
    m.insert(
        "srx_text__OffsetResult_t",
        StructLayout {
            size: size_of::<SrxOffsetResult>(),
            offsets: &[
                ("found", offset_of!(SrxOffsetResult, found)),
                ("offset", offset_of!(SrxOffsetResult, offset)),
            ],
        },
    );
    m.insert(
        "srx_text__WrapSpans32_t",
        StructLayout {
            size: size_of::<SrxWrapSpans32>(),
            offsets: &[
                ("count", offset_of!(SrxWrapSpans32, count)),
                ("starts", offset_of!(SrxWrapSpans32, starts)),
                ("ends", offset_of!(SrxWrapSpans32, ends)),
            ],
        },
    );
    // wave3/pn_render
    m.insert(
        "srx_pacer__DeadlineResult_t",
        StructLayout {
            size: size_of::<SrxDeadlineResult>(),
            offsets: &[
                ("has_deadline", offset_of!(SrxDeadlineResult, has_deadline)),
                ("deadline_us", offset_of!(SrxDeadlineResult, deadline_us)),
            ],
        },
    );
    m.insert(
        "srx_pacer__FramePacerState_t",
        StructLayout {
            size: size_of::<SrxFramePacerState>(),
            offsets: &[
                ("mode", offset_of!(SrxFramePacerState, mode)),
                (
                    "has_last_present",
                    offset_of!(SrxFramePacerState, has_last_present),
                ),
                (
                    "last_present_us",
                    offset_of!(SrxFramePacerState, last_present_us),
                ),
            ],
        },
    );
    m.insert(
        "srx_failover__WebGpuFailoverState_t",
        StructLayout {
            size: size_of::<SrxWebGpuFailoverState>(),
            offsets: &[
                ("backend", offset_of!(SrxWebGpuFailoverState, backend)),
                ("losses", offset_of!(SrxWebGpuFailoverState, losses)),
                (
                    "atlas_rebuilds",
                    offset_of!(SrxWebGpuFailoverState, atlas_rebuilds),
                ),
                (
                    "fallback_reason",
                    offset_of!(SrxWebGpuFailoverState, fallback_reason),
                ),
                (
                    "has_failover_ms",
                    offset_of!(SrxWebGpuFailoverState, has_failover_ms),
                ),
                (
                    "last_failover_ms",
                    offset_of!(SrxWebGpuFailoverState, last_failover_ms),
                ),
                (
                    "session_intact",
                    offset_of!(SrxWebGpuFailoverState, session_intact),
                ),
                (
                    "over_budget",
                    offset_of!(SrxWebGpuFailoverState, over_budget),
                ),
            ],
        },
    );
    m.insert(
        "srx_cache__TileCache32_t",
        StructLayout {
            size: size_of::<SrxTileCache32>(),
            offsets: &[
                ("max_tiles", offset_of!(SrxTileCache32, max_tiles)),
                ("max_bytes", offset_of!(SrxTileCache32, max_bytes)),
                ("count", offset_of!(SrxTileCache32, count)),
                ("used_bytes", offset_of!(SrxTileCache32, used_bytes)),
                ("hits", offset_of!(SrxTileCache32, hits)),
                ("misses", offset_of!(SrxTileCache32, misses)),
                ("evictions", offset_of!(SrxTileCache32, evictions)),
                ("hashes", offset_of!(SrxTileCache32, hashes)),
                ("sizes", offset_of!(SrxTileCache32, sizes)),
            ],
        },
    );
    // wave3/pn_platform
    m.insert(
        "srx_arr_u64_16_t",
        StructLayout {
            size: size_of::<SrxArrU64_16>(),
            offsets: &[("data", offset_of!(SrxArrU64_16, data))],
        },
    );
    m.insert(
        "srx_clipboard__ClipBuf256_t",
        StructLayout {
            size: size_of::<SrxClipBuf256>(),
            offsets: &[
                ("len", offset_of!(SrxClipBuf256, len)),
                ("bytes", offset_of!(SrxClipBuf256, bytes)),
            ],
        },
    );
    m.insert(
        "srx_clipboard__ClipTextResult_t",
        StructLayout {
            size: size_of::<SrxClipTextResult>(),
            offsets: &[
                ("status", offset_of!(SrxClipTextResult, status)),
                ("out", offset_of!(SrxClipTextResult, out)),
            ],
        },
    );
    m.insert(
        "srx_keymap__KeyChordPod_t",
        StructLayout {
            size: size_of::<SrxKeyChordPod>(),
            offsets: &[
                ("key_code", offset_of!(SrxKeyChordPod, key_code)),
                ("ctrl", offset_of!(SrxKeyChordPod, ctrl)),
                ("alt", offset_of!(SrxKeyChordPod, alt)),
                ("shift", offset_of!(SrxKeyChordPod, shift)),
                ("meta", offset_of!(SrxKeyChordPod, meta)),
            ],
        },
    );
    m.insert(
        "srx_keymap__KeymapTable32_t",
        StructLayout {
            size: size_of::<SrxKeymapTable32>(),
            offsets: &[
                ("count", offset_of!(SrxKeymapTable32, count)),
                ("contexts", offset_of!(SrxKeymapTable32, contexts)),
                ("key_codes", offset_of!(SrxKeymapTable32, key_codes)),
                ("mods", offset_of!(SrxKeymapTable32, mods)),
                ("actions", offset_of!(SrxKeymapTable32, actions)),
            ],
        },
    );
    m.insert(
        "srx_recovery__HostCapsPod_t",
        StructLayout {
            size: size_of::<SrxHostCapsPod>(),
            offsets: &[
                ("has_display", offset_of!(SrxHostCapsPod, has_display)),
                ("has_tty", offset_of!(SrxHostCapsPod, has_tty)),
                (
                    "software_fallback_ok",
                    offset_of!(SrxHostCapsPod, software_fallback_ok),
                ),
                ("is_windows", offset_of!(SrxHostCapsPod, is_windows)),
            ],
        },
    );
    m.insert(
        "srx_recovery__RecoveryStepOut_t",
        StructLayout {
            size: size_of::<SrxRecoveryStepOut>(),
            offsets: &[
                ("outcome", offset_of!(SrxRecoveryStepOut, outcome)),
                (
                    "active_backend",
                    offset_of!(SrxRecoveryStepOut, active_backend),
                ),
                ("exit_code", offset_of!(SrxRecoveryStepOut, exit_code)),
                (
                    "recent_resets",
                    offset_of!(SrxRecoveryStepOut, recent_resets),
                ),
                ("wal_flushes", offset_of!(SrxRecoveryStepOut, wal_flushes)),
            ],
        },
    );
    m.insert(
        "srx_recovery__GpuRecovery16_t",
        StructLayout {
            size: size_of::<SrxGpuRecovery16>(),
            offsets: &[
                (
                    "active_backend",
                    offset_of!(SrxGpuRecovery16, active_backend),
                ),
                ("wal_flushes", offset_of!(SrxGpuRecovery16, wal_flushes)),
                ("reset_count", offset_of!(SrxGpuRecovery16, reset_count)),
                ("timestamps", offset_of!(SrxGpuRecovery16, timestamps)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmPayload64_t",
        StructLayout {
            size: size_of::<SrxShmPayload64>(),
            offsets: &[
                ("len", offset_of!(SrxShmPayload64, len)),
                ("bytes", offset_of!(SrxShmPayload64, bytes)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmFrameHeader_t",
        StructLayout {
            size: size_of::<SrxShmFrameHeader>(),
            offsets: &[
                ("magic", offset_of!(SrxShmFrameHeader, magic)),
                ("version", offset_of!(SrxShmFrameHeader, version)),
                ("generation", offset_of!(SrxShmFrameHeader, generation)),
                ("cols", offset_of!(SrxShmFrameHeader, cols)),
                ("rows", offset_of!(SrxShmFrameHeader, rows)),
                ("payload_len", offset_of!(SrxShmFrameHeader, payload_len)),
                ("fnv1a64", offset_of!(SrxShmFrameHeader, fnv1a64)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmReaderState_t",
        StructLayout {
            size: size_of::<SrxShmReaderState>(),
            offsets: &[
                ("has_good", offset_of!(SrxShmReaderState, has_good)),
                (
                    "last_generation",
                    offset_of!(SrxShmReaderState, last_generation),
                ),
                ("last_fnv1a64", offset_of!(SrxShmReaderState, last_fnv1a64)),
                (
                    "dropped_stale_frames",
                    offset_of!(SrxShmReaderState, dropped_stale_frames),
                ),
                ("attempt", offset_of!(SrxShmReaderState, attempt)),
            ],
        },
    );
    // wave3/pn_diff
    m.insert(
        "srx_pixeldiff__PixelDiffAcc_t",
        StructLayout {
            size: size_of::<SrxPixelDiffAcc>(),
            offsets: &[
                ("diff_pixels", offset_of!(SrxPixelDiffAcc, diff_pixels)),
                ("sum_delta", offset_of!(SrxPixelDiffAcc, sum_delta)),
                ("left_fnv1a64", offset_of!(SrxPixelDiffAcc, left_fnv1a64)),
                ("right_fnv1a64", offset_of!(SrxPixelDiffAcc, right_fnv1a64)),
                ("width", offset_of!(SrxPixelDiffAcc, width)),
                ("height", offset_of!(SrxPixelDiffAcc, height)),
                (
                    "max_diff_ratio_ppm",
                    offset_of!(SrxPixelDiffAcc, max_diff_ratio_ppm),
                ),
                ("idx", offset_of!(SrxPixelDiffAcc, idx)),
                ("min_x", offset_of!(SrxPixelDiffAcc, min_x)),
                ("min_y", offset_of!(SrxPixelDiffAcc, min_y)),
                ("max_x", offset_of!(SrxPixelDiffAcc, max_x)),
                ("max_y", offset_of!(SrxPixelDiffAcc, max_y)),
                (
                    "max_channel_delta",
                    offset_of!(SrxPixelDiffAcc, max_channel_delta),
                ),
                ("max_delta_obs", offset_of!(SrxPixelDiffAcc, max_delta_obs)),
            ],
        },
    );
    m.insert(
        "srx_fg_iou__FgIouAcc_t",
        StructLayout {
            size: size_of::<SrxFgIouAcc>(),
            offsets: &[
                ("fg_left_pixels", offset_of!(SrxFgIouAcc, fg_left_pixels)),
                ("fg_right_pixels", offset_of!(SrxFgIouAcc, fg_right_pixels)),
                ("fg_intersection", offset_of!(SrxFgIouAcc, fg_intersection)),
                ("fg_union", offset_of!(SrxFgIouAcc, fg_union)),
                ("bg_r", offset_of!(SrxFgIouAcc, bg_r)),
                ("bg_g", offset_of!(SrxFgIouAcc, bg_g)),
                ("bg_b", offset_of!(SrxFgIouAcc, bg_b)),
                ("bg_a", offset_of!(SrxFgIouAcc, bg_a)),
                (
                    "max_channel_delta",
                    offset_of!(SrxFgIouAcc, max_channel_delta),
                ),
            ],
        },
    );
    m.insert(
        "srx_fg_iou__FgIouReportPod_t",
        StructLayout {
            size: size_of::<SrxFgIouReportPod>(),
            offsets: &[
                (
                    "fg_left_pixels",
                    offset_of!(SrxFgIouReportPod, fg_left_pixels),
                ),
                (
                    "fg_right_pixels",
                    offset_of!(SrxFgIouReportPod, fg_right_pixels),
                ),
                (
                    "fg_intersection",
                    offset_of!(SrxFgIouReportPod, fg_intersection),
                ),
                ("fg_union", offset_of!(SrxFgIouReportPod, fg_union)),
                ("fg_iou_ppm", offset_of!(SrxFgIouReportPod, fg_iou_ppm)),
            ],
        },
    );
    m.insert(
        "srx_pixeldiff__PixelDiffReportPod_t",
        StructLayout {
            size: size_of::<SrxPixelDiffReportPod>(),
            offsets: &[
                (
                    "total_pixels",
                    offset_of!(SrxPixelDiffReportPod, total_pixels),
                ),
                (
                    "diff_pixels",
                    offset_of!(SrxPixelDiffReportPod, diff_pixels),
                ),
                (
                    "left_fnv1a64",
                    offset_of!(SrxPixelDiffReportPod, left_fnv1a64),
                ),
                (
                    "right_fnv1a64",
                    offset_of!(SrxPixelDiffReportPod, right_fnv1a64),
                ),
                ("width", offset_of!(SrxPixelDiffReportPod, width)),
                ("height", offset_of!(SrxPixelDiffReportPod, height)),
                (
                    "diff_ratio_ppm",
                    offset_of!(SrxPixelDiffReportPod, diff_ratio_ppm),
                ),
                (
                    "mean_abs_delta_x100",
                    offset_of!(SrxPixelDiffReportPod, mean_abs_delta_x100),
                ),
                ("bbox_x", offset_of!(SrxPixelDiffReportPod, bbox_x)),
                ("bbox_y", offset_of!(SrxPixelDiffReportPod, bbox_y)),
                ("bbox_w", offset_of!(SrxPixelDiffReportPod, bbox_w)),
                ("bbox_h", offset_of!(SrxPixelDiffReportPod, bbox_h)),
                (
                    "max_channel_delta_observed",
                    offset_of!(SrxPixelDiffReportPod, max_channel_delta_observed),
                ),
                ("has_bbox", offset_of!(SrxPixelDiffReportPod, has_bbox)),
                ("passed", offset_of!(SrxPixelDiffReportPod, passed)),
            ],
        },
    );
    m.insert(
        "srx_ppm__PpmBuf256_t",
        StructLayout {
            size: size_of::<SrxPpmBuf256>(),
            offsets: &[
                ("len", offset_of!(SrxPpmBuf256, len)),
                ("bytes", offset_of!(SrxPpmBuf256, bytes)),
            ],
        },
    );
    m.insert(
        "srx_ppm__PpmHeaderOut_t",
        StructLayout {
            size: size_of::<SrxPpmHeaderOut>(),
            offsets: &[
                ("fnv1a64", offset_of!(SrxPpmHeaderOut, fnv1a64)),
                ("width", offset_of!(SrxPpmHeaderOut, width)),
                ("height", offset_of!(SrxPpmHeaderOut, height)),
                ("maxval", offset_of!(SrxPpmHeaderOut, maxval)),
                ("data_offset", offset_of!(SrxPpmHeaderOut, data_offset)),
                (
                    "expected_payload",
                    offset_of!(SrxPpmHeaderOut, expected_payload),
                ),
                (
                    "actual_payload",
                    offset_of!(SrxPpmHeaderOut, actual_payload),
                ),
                ("status", offset_of!(SrxPpmHeaderOut, status)),
            ],
        },
    );
    m.insert(
        "srx_ppm__TokenParseOut_t",
        StructLayout {
            size: size_of::<SrxTokenParseOut>(),
            offsets: &[
                ("next_pos", offset_of!(SrxTokenParseOut, next_pos)),
                ("value", offset_of!(SrxTokenParseOut, value)),
                ("ok", offset_of!(SrxTokenParseOut, ok)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SwatchColorsPod_t",
        StructLayout {
            size: size_of::<SrxSwatchColorsPod>(),
            offsets: &[
                ("bg_canvas", offset_of!(SrxSwatchColorsPod, bg_canvas)),
                ("bg_recessed", offset_of!(SrxSwatchColorsPod, bg_recessed)),
                ("fg_primary", offset_of!(SrxSwatchColorsPod, fg_primary)),
                ("fg_muted", offset_of!(SrxSwatchColorsPod, fg_muted)),
                ("border", offset_of!(SrxSwatchColorsPod, border)),
                ("accent", offset_of!(SrxSwatchColorsPod, accent)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SafetyCardColorsPod_t",
        StructLayout {
            size: size_of::<SrxSafetyCardColorsPod>(),
            offsets: &[
                ("bg", offset_of!(SrxSafetyCardColorsPod, bg)),
                ("fg", offset_of!(SrxSafetyCardColorsPod, fg)),
                ("border", offset_of!(SrxSafetyCardColorsPod, border)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SwatchRectOp_t",
        StructLayout {
            size: size_of::<SrxSwatchRectOp>(),
            offsets: &[
                ("x", offset_of!(SrxSwatchRectOp, x)),
                ("y", offset_of!(SrxSwatchRectOp, y)),
                ("w", offset_of!(SrxSwatchRectOp, w)),
                ("h", offset_of!(SrxSwatchRectOp, h)),
                ("color_argb", offset_of!(SrxSwatchRectOp, color_argb)),
                ("radius_px", offset_of!(SrxSwatchRectOp, radius_px)),
                ("band", offset_of!(SrxSwatchRectOp, band)),
                ("valid", offset_of!(SrxSwatchRectOp, valid)),
            ],
        },
    );
    // wave3/pn_web
    m.insert(
        "srx_camera__CameraGuard32_t",
        StructLayout {
            size: size_of::<SrxCameraGuard32>(),
            offsets: &[
                ("active_count", offset_of!(SrxCameraGuard32, active_count)),
                (
                    "stopped_tracks",
                    offset_of!(SrxCameraGuard32, stopped_tracks),
                ),
                (
                    "explicit_user_click",
                    offset_of!(SrxCameraGuard32, explicit_user_click),
                ),
                ("tracks", offset_of!(SrxCameraGuard32, tracks)),
            ],
        },
    );
    m.insert(
        "srx_dom__DomBridge256_t",
        StructLayout {
            size: size_of::<SrxDomBridge256>(),
            offsets: &[
                ("focused", offset_of!(SrxDomBridge256, focused)),
                (
                    "preedit_active",
                    offset_of!(SrxDomBridge256, preedit_active),
                ),
                ("caret_x_px", offset_of!(SrxDomBridge256, caret_x_px)),
                ("caret_y_px", offset_of!(SrxDomBridge256, caret_y_px)),
                ("caret_h_px", offset_of!(SrxDomBridge256, caret_h_px)),
                ("sel_u16_start", offset_of!(SrxDomBridge256, sel_u16_start)),
                ("sel_u16_end", offset_of!(SrxDomBridge256, sel_u16_end)),
                ("aria_seq", offset_of!(SrxDomBridge256, aria_seq)),
                ("last_aria_len", offset_of!(SrxDomBridge256, last_aria_len)),
                ("buf_len", offset_of!(SrxDomBridge256, buf_len)),
                ("buf", offset_of!(SrxDomBridge256, buf)),
            ],
        },
    );
    m.insert(
        "srx_dom__FindStats_t",
        StructLayout {
            size: size_of::<SrxFindStats>(),
            offsets: &[
                ("count", offset_of!(SrxFindStats, count)),
                ("first_start", offset_of!(SrxFindStats, first_start)),
                ("first_end", offset_of!(SrxFindStats, first_end)),
                ("found", offset_of!(SrxFindStats, found)),
            ],
        },
    );
    // wave3/pn_sbc
    m.insert(
        "srx_color__C8Palette256_t",
        StructLayout {
            size: size_of::<SrxC8Palette256>(),
            offsets: &[
                ("len", offset_of!(SrxC8Palette256, len)),
                ("entries", offset_of!(SrxC8Palette256, entries)),
            ],
        },
    );
    m.insert(
        "srx_color__Rgb8Pod_t",
        StructLayout {
            size: size_of::<SrxRgb8Pod>(),
            offsets: &[
                ("r", offset_of!(SrxRgb8Pod, r)),
                ("g", offset_of!(SrxRgb8Pod, g)),
                ("b", offset_of!(SrxRgb8Pod, b)),
                ("pad", offset_of!(SrxRgb8Pod, pad)),
            ],
        },
    );
    m.insert(
        "srx_color__PaletteSlotOut_t",
        StructLayout {
            size: size_of::<SrxPaletteSlotOut>(),
            offsets: &[
                ("slot", offset_of!(SrxPaletteSlotOut, slot)),
                ("status", offset_of!(SrxPaletteSlotOut, status)),
            ],
        },
    );
    m.insert(
        "srx_display__G14SamplePod_t",
        StructLayout {
            size: size_of::<SrxG14SamplePod>(),
            offsets: &[
                (
                    "idle_rss_bytes",
                    offset_of!(SrxG14SamplePod, idle_rss_bytes),
                ),
                ("width", offset_of!(SrxG14SamplePod, width)),
                ("height", offset_of!(SrxG14SamplePod, height)),
                (
                    "dormant_cpu_millipct",
                    offset_of!(SrxG14SamplePod, dormant_cpu_millipct),
                ),
                ("idle_timers", offset_of!(SrxG14SamplePod, idle_timers)),
                (
                    "busy_write_rejects",
                    offset_of!(SrxG14SamplePod, busy_write_rejects),
                ),
            ],
        },
    );
    m.insert(
        "srx_display__G14VerdictPod_t",
        StructLayout {
            size: size_of::<SrxG14VerdictPod>(),
            offsets: &[
                (
                    "within_probe_rss_target",
                    offset_of!(SrxG14VerdictPod, within_probe_rss_target),
                ),
                (
                    "within_dormant_cpu_target",
                    offset_of!(SrxG14VerdictPod, within_dormant_cpu_target),
                ),
                (
                    "within_1080p_cap",
                    offset_of!(SrxG14VerdictPod, within_1080p_cap),
                ),
                (
                    "stop_loss_triggered",
                    offset_of!(SrxG14VerdictPod, stop_loss_triggered),
                ),
                ("passed", offset_of!(SrxG14VerdictPod, passed)),
            ],
        },
    );
    m.insert(
        "srx_display__SbcSwapState_t",
        StructLayout {
            size: size_of::<SrxSbcSwapState>(),
            offsets: &[
                (
                    "frames_presented",
                    offset_of!(SrxSbcSwapState, frames_presented),
                ),
                (
                    "busy_write_rejects",
                    offset_of!(SrxSbcSwapState, busy_write_rejects),
                ),
                ("front_slot", offset_of!(SrxSbcSwapState, front_slot)),
                ("slot0_busy", offset_of!(SrxSbcSwapState, slot0_busy)),
                ("slot1_busy", offset_of!(SrxSbcSwapState, slot1_busy)),
            ],
        },
    );
    m.insert(
        "srx_grid__DirtyGrid64_t",
        StructLayout {
            size: size_of::<SrxDirtyGrid64>(),
            offsets: &[
                ("origin_x", offset_of!(SrxDirtyGrid64, origin_x)),
                ("origin_y", offset_of!(SrxDirtyGrid64, origin_y)),
                ("cols", offset_of!(SrxDirtyGrid64, cols)),
                ("rows", offset_of!(SrxDirtyGrid64, rows)),
                ("cur_x0", offset_of!(SrxDirtyGrid64, cur_x0)),
                ("cur_x1", offset_of!(SrxDirtyGrid64, cur_x1)),
                ("prev_x0", offset_of!(SrxDirtyGrid64, prev_x0)),
                ("prev_x1", offset_of!(SrxDirtyGrid64, prev_x1)),
                ("cur_dirty", offset_of!(SrxDirtyGrid64, cur_dirty)),
                ("prev_dirty", offset_of!(SrxDirtyGrid64, prev_dirty)),
            ],
        },
    );
    m.insert(
        "srx_grid__GridDamageRect_t",
        StructLayout {
            size: size_of::<SrxGridDamageRect>(),
            offsets: &[
                ("x", offset_of!(SrxGridDamageRect, x)),
                ("y", offset_of!(SrxGridDamageRect, y)),
                ("width", offset_of!(SrxGridDamageRect, width)),
                ("height", offset_of!(SrxGridDamageRect, height)),
                ("valid", offset_of!(SrxGridDamageRect, valid)),
            ],
        },
    );
    m.insert(
        "srx_input__FocusRing8_t",
        StructLayout {
            size: size_of::<SrxFocusRing8>(),
            offsets: &[
                ("len", offset_of!(SrxFocusRing8, len)),
                ("index", offset_of!(SrxFocusRing8, index)),
                ("panes", offset_of!(SrxFocusRing8, panes)),
            ],
        },
    );
    m.insert(
        "srx_input__AnsiBuf64_t",
        StructLayout {
            size: size_of::<SrxAnsiBuf64>(),
            offsets: &[
                ("len", offset_of!(SrxAnsiBuf64, len)),
                ("bytes", offset_of!(SrxAnsiBuf64, bytes)),
            ],
        },
    );
    m.insert(
        "srx_input__AnsiKeyList32_t",
        StructLayout {
            size: size_of::<SrxAnsiKeyList32>(),
            offsets: &[
                ("len", offset_of!(SrxAnsiKeyList32, len)),
                ("codes", offset_of!(SrxAnsiKeyList32, codes)),
                ("kinds", offset_of!(SrxAnsiKeyList32, kinds)),
            ],
        },
    );
    // wave3/pn_shell
    m.insert(
        "srx_gates__GateSuiteState_t",
        StructLayout {
            size: size_of::<SrxGateSuiteState>(),
            offsets: &[
                (
                    "recorded_mask",
                    offset_of!(SrxGateSuiteState, recorded_mask),
                ),
                ("passed_mask", offset_of!(SrxGateSuiteState, passed_mask)),
                (
                    "hard_fail_mask",
                    offset_of!(SrxGateSuiteState, hard_fail_mask),
                ),
                ("total_gates", offset_of!(SrxGateSuiteState, total_gates)),
            ],
        },
    );
    m.insert(
        "srx_gates__GateSuiteVerdict_t",
        StructLayout {
            size: size_of::<SrxGateSuiteVerdict>(),
            offsets: &[
                ("total_gates", offset_of!(SrxGateSuiteVerdict, total_gates)),
                (
                    "passed_count",
                    offset_of!(SrxGateSuiteVerdict, passed_count),
                ),
                (
                    "failed_count",
                    offset_of!(SrxGateSuiteVerdict, failed_count),
                ),
                ("tier0_pass", offset_of!(SrxGateSuiteVerdict, tier0_pass)),
                (
                    "hard_fail_breached",
                    offset_of!(SrxGateSuiteVerdict, hard_fail_breached),
                ),
                ("all_passed", offset_of!(SrxGateSuiteVerdict, all_passed)),
            ],
        },
    );
    m.insert(
        "srx_modals__ModalBoundsPod_t",
        StructLayout {
            size: size_of::<SrxModalBoundsPod>(),
            offsets: &[
                ("x", offset_of!(SrxModalBoundsPod, x)),
                ("y", offset_of!(SrxModalBoundsPod, y)),
                ("w", offset_of!(SrxModalBoundsPod, w)),
                ("h", offset_of!(SrxModalBoundsPod, h)),
            ],
        },
    );
    m.insert(
        "srx_modals__ShellModalState_t",
        StructLayout {
            size: size_of::<SrxShellModalState>(),
            offsets: &[
                ("width", offset_of!(SrxShellModalState, width)),
                ("height", offset_of!(SrxShellModalState, height)),
                (
                    "active_safety_mask",
                    offset_of!(SrxShellModalState, active_safety_mask),
                ),
                ("palette_open", offset_of!(SrxShellModalState, palette_open)),
                (
                    "lane_b_active",
                    offset_of!(SrxShellModalState, lane_b_active),
                ),
                (
                    "lane_b_hazards_stripped",
                    offset_of!(SrxShellModalState, lane_b_hazards_stripped),
                ),
                (
                    "optical_active",
                    offset_of!(SrxShellModalState, optical_active),
                ),
                (
                    "optical_frames",
                    offset_of!(SrxShellModalState, optical_frames),
                ),
                (
                    "optical_sig_verified",
                    offset_of!(SrxShellModalState, optical_sig_verified),
                ),
                (
                    "optical_airgap_enforced",
                    offset_of!(SrxShellModalState, optical_airgap_enforced),
                ),
                (
                    "receipt_pending",
                    offset_of!(SrxShellModalState, receipt_pending),
                ),
                (
                    "pairing_pending",
                    offset_of!(SrxShellModalState, pairing_pending),
                ),
            ],
        },
    );
    m.insert(
        "srx_posture__DtnSpoolHudPod_t",
        StructLayout {
            size: size_of::<SrxDtnSpoolHudPod>(),
            offsets: &[
                (
                    "queued_bundles",
                    offset_of!(SrxDtnSpoolHudPod, queued_bundles),
                ),
                (
                    "control_bundles",
                    offset_of!(SrxDtnSpoolHudPod, control_bundles),
                ),
                ("bulk_bundles", offset_of!(SrxDtnSpoolHudPod, bulk_bundles)),
                ("tombstones", offset_of!(SrxDtnSpoolHudPod, tombstones)),
                ("transport", offset_of!(SrxDtnSpoolHudPod, transport)),
            ],
        },
    );
    m.insert(
        "srx_posture__PostureState_t",
        StructLayout {
            size: size_of::<SrxPostureState>(),
            offsets: &[
                ("dtn", offset_of!(SrxPostureState, dtn)),
                ("egress_state", offset_of!(SrxPostureState, egress_state)),
                ("radio_active", offset_of!(SrxPostureState, radio_active)),
            ],
        },
    );
    m.insert(
        "srx_posture__PostureBadgeFlags_t",
        StructLayout {
            size: size_of::<SrxPostureBadgeFlags>(),
            offsets: &[
                ("show_airgap", offset_of!(SrxPostureBadgeFlags, show_airgap)),
                (
                    "show_proximity",
                    offset_of!(SrxPostureBadgeFlags, show_proximity),
                ),
                (
                    "show_dtn_hud",
                    offset_of!(SrxPostureBadgeFlags, show_dtn_hud),
                ),
                (
                    "pairing_allowed",
                    offset_of!(SrxPostureBadgeFlags, pairing_allowed),
                ),
            ],
        },
    );
    m.insert(
        "srx_workbench__PaneRectPod_t",
        StructLayout {
            size: size_of::<SrxPaneRectPod>(),
            offsets: &[
                ("x", offset_of!(SrxPaneRectPod, x)),
                ("y", offset_of!(SrxPaneRectPod, y)),
                ("w", offset_of!(SrxPaneRectPod, w)),
                ("h", offset_of!(SrxPaneRectPod, h)),
                ("visible", offset_of!(SrxPaneRectPod, visible)),
            ],
        },
    );
    m.insert(
        "srx_workbench__WorkbenchState_t",
        StructLayout {
            size: size_of::<SrxWorkbenchState>(),
            offsets: &[
                ("buffer_rev", offset_of!(SrxWorkbenchState, buffer_rev)),
                (
                    "frames_painted",
                    offset_of!(SrxWorkbenchState, frames_painted),
                ),
                ("width", offset_of!(SrxWorkbenchState, width)),
                ("height", offset_of!(SrxWorkbenchState, height)),
                ("workspace", offset_of!(SrxWorkbenchState, workspace)),
                ("focused", offset_of!(SrxWorkbenchState, focused)),
                ("dirty_rail", offset_of!(SrxWorkbenchState, dirty_rail)),
                ("dirty_editor", offset_of!(SrxWorkbenchState, dirty_editor)),
                ("dirty_diff", offset_of!(SrxWorkbenchState, dirty_diff)),
                ("dirty_term", offset_of!(SrxWorkbenchState, dirty_term)),
                ("chrome_dirty", offset_of!(SrxWorkbenchState, chrome_dirty)),
                (
                    "overlay_dirty",
                    offset_of!(SrxWorkbenchState, overlay_dirty),
                ),
                ("ime_preedit", offset_of!(SrxWorkbenchState, ime_preedit)),
            ],
        },
    );
    m.insert(
        "srx_workbench__FrameStepOut_t",
        StructLayout {
            size: size_of::<SrxFrameStepOut>(),
            offsets: &[
                ("buffer_rev", offset_of!(SrxFrameStepOut, buffer_rev)),
                ("dirty_panes", offset_of!(SrxFrameStepOut, dirty_panes)),
                (
                    "untouched_panes",
                    offset_of!(SrxFrameStepOut, untouched_panes),
                ),
                ("visible_panes", offset_of!(SrxFrameStepOut, visible_panes)),
                ("painted", offset_of!(SrxFrameStepOut, painted)),
            ],
        },
    );
    m.insert(
        "srx_workbench__SettleOut_t",
        StructLayout {
            size: size_of::<SrxSettleOut>(),
            offsets: &[
                ("frames_painted", offset_of!(SrxSettleOut, frames_painted)),
                ("buffer_rev", offset_of!(SrxSettleOut, buffer_rev)),
                ("ticks_executed", offset_of!(SrxSettleOut, ticks_executed)),
                ("settled", offset_of!(SrxSettleOut, settled)),
            ],
        },
    );
    m
}

#[test]
fn all_wave3_c11_headers_match_rust_mirrors() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;
    let layouts = wave3_rust_layouts();
    let mut size_checks = 0usize;
    let mut offset_checks = 0usize;

    for pkg in [
        "pn_seam",
        "pn_core",
        "pn_widgets",
        "pn_layout",
        "pn_render",
        "pn_platform",
        "pn_diff",
        "pn_web",
        "pn_sbc",
        "pn_shell",
    ] {
        let header_path = repo_root.join(format!("wave3/{pkg}/abi/{pkg}.h"));
        let src = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            src.contains(&format!("#define SRX_ABI_VERSION {SRX_ABI_VERSION}u")),
            "{}: missing SRX_ABI_VERSION == {SRX_ABI_VERSION}u",
            header_path.display()
        );

        for line in src.lines() {
            let t = line.trim();
            if let Some(rest) = t
                .strip_prefix("_Static_assert(sizeof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(sizeof("))
            {
                let Some((ty_name, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed sizeof assert: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed sizeof assert rhs: {t}"));
                };
                let c_size = parse_u_lit(num_raw)?;
                let Some(rust) = layouts.get(ty_name.trim()) else {
                    return Err(format!(
                        "missing Rust mirror for Wave 3 C struct '{ty_name}'"
                    ));
                };
                assert_eq!(rust.size, c_size, "{pkg}: size mismatch for {ty_name}");
                size_checks += 1;
            } else if let Some(rest) = t
                .strip_prefix("_Static_assert(offsetof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(offsetof("))
            {
                let Some((pair, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed offsetof assert: {t}"));
                };
                let Some((ty_name, field_name)) = pair.split_once(',') else {
                    return Err(format!("malformed offsetof target: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed offsetof rhs: {t}"));
                };
                let c_off = parse_u_lit(num_raw)?;
                let ty = ty_name.trim();
                let field = field_name.trim();
                let Some(rust) = layouts.get(ty) else {
                    return Err(format!("missing Rust mirror for Wave 3 C struct '{ty}'"));
                };
                let Some((_, r_off)) = rust.offsets.iter().find(|(n, _)| *n == field) else {
                    return Err(format!("missing Rust offset entry for {ty}.{field}"));
                };
                assert_eq!(*r_off, c_off, "{pkg}: offset mismatch for {ty}.{field}");
                offset_checks += 1;
            }
        }
    }

    assert!(
        size_checks >= layouts.len(),
        "checked {size_checks} Wave 3 sizes, expected >= {}",
        layouts.len()
    );
    assert!(
        offset_checks >= 270,
        "expected >= 270 Wave 3 offset checks, got {offset_checks}"
    );
    Ok(())
}

#[test]
fn all_abi_headers_and_cpp23_smokes_enforce_polyglot_guards() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;

    for module in WAVE2_MODULES {
        let path = repo_root.join(format!("wave2/{module}/abi/{module}.h"));
        let src = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        assert!(
            src.contains("#ifdef __cplusplus"),
            "{}: missing __cplusplus guard",
            path.display()
        );
        assert!(
            src.contains("extern \"C\""),
            "{}: missing extern \"C\" guard",
            path.display()
        );
        assert!(
            src.contains("SRX_STATIC_ASSERT("),
            "{}: missing SRX_STATIC_ASSERT macro usage",
            path.display()
        );
    }

    let wave3_pkgs = [
        "pn_seam",
        "pn_core",
        "pn_widgets",
        "pn_layout",
        "pn_render",
        "pn_platform",
        "pn_diff",
        "pn_web",
        "pn_sbc",
        "pn_shell",
    ];
    for pkg in wave3_pkgs {
        let header_path = repo_root.join(format!("wave3/{pkg}/abi/{pkg}.h"));
        let header = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            header.contains("#ifdef __cplusplus"),
            "{}: missing __cplusplus guard",
            header_path.display()
        );
        assert!(
            header.contains("extern \"C\""),
            "{}: missing extern \"C\" guard",
            header_path.display()
        );
        assert!(
            header.contains("SRX_STATIC_ASSERT("),
            "{}: missing SRX_STATIC_ASSERT macro usage",
            header_path.display()
        );

        let smoke_path = repo_root.join(format!("wave3/{pkg}/{pkg}_cpp23_smoke.cpp"));
        let smoke = fs::read_to_string(&smoke_path)
            .map_err(|e| format!("read {}: {e}", smoke_path.display()))?;
        assert!(
            smoke.contains(&format!("#include \"{pkg}.h\"")),
            "{}: missing direct include of {pkg}.h",
            smoke_path.display()
        );
        assert!(
            !smoke.contains("#define _Static_assert"),
            "{}: still contains _Static_assert shim",
            smoke_path.display()
        );
        assert!(
            !smoke.contains("extern \"C\""),
            "{}: still contains extern \"C\" shim",
            smoke_path.display()
        );
    }

    let host_h_path = repo_root.join("crates/pn-ffi/abi/pn_host.h");
    let host_h = fs::read_to_string(&host_h_path)
        .map_err(|e| format!("read {}: {e}", host_h_path.display()))?;
    assert!(
        host_h.contains("#ifdef __cplusplus"),
        "pn_host.h: missing __cplusplus guard"
    );
    assert!(
        host_h.contains("extern \"C\""),
        "pn_host.h: missing extern \"C\" guard"
    );
    assert!(
        host_h.contains("PN_STATIC_ASSERT("),
        "pn_host.h: missing PN_STATIC_ASSERT macro"
    );
    let raw_asserts = host_h
        .lines()
        .filter(|line| {
            let t = line.trim();
            t.contains("_Static_assert(") && !t.starts_with("#define PN_STATIC_ASSERT(")
        })
        .count();
    assert_eq!(
        raw_asserts, 0,
        "pn_host.h: found {raw_asserts} unguarded _Static_assert lines"
    );

    let host_cpp_path = repo_root.join("crates/pn-ffi/abi/pn_host_cpp23_check.cpp");
    let host_cpp = fs::read_to_string(&host_cpp_path)
        .map_err(|e| format!("read {}: {e}", host_cpp_path.display()))?;
    assert!(
        host_cpp.contains("#include \"pn_host.h\""),
        "pn_host_cpp23_check.cpp: missing direct include of pn_host.h"
    );
    assert!(
        !host_cpp.contains("#define _Static_assert"),
        "pn_host_cpp23_check.cpp: contains _Static_assert shim"
    );
    assert!(
        !host_cpp.contains("extern \"C\""),
        "pn_host_cpp23_check.cpp: contains extern \"C\" shim"
    );
    Ok(())
}
