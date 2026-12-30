// Wave 2 layouts: web, platform, widgets, text, and slab.

fn wave2_surface_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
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
}
