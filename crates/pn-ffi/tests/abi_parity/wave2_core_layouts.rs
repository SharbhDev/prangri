// Wave 2 layouts: sbc, runtime, layout, seam, and render.

fn wave2_core_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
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
}
