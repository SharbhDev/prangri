//! C declarations for the Wave 2 Shulni objects.

use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave2/sbc
    pub(super) fn sn_sbc_select_format(caps: SrxPlaneCaps) -> u32;
    pub(super) fn sn_sbc_compute_swapchain(
        width: u32,
        height: u32,
        caps: SrxPlaneCaps,
    ) -> SrxSwapchainSpec;
    pub(super) fn sn_sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16;
    pub(super) fn sn_sbc_coalesce_row_span(
        existing: SrxDirtyRowSpan,
        col: u32,
        count: u32,
        cell_w: u32,
        max_w: u32,
    ) -> SrxDirtyRowSpan;
    pub(super) fn sn_sbc_flush_row_rect(
        span: SrxDirtyRowSpan,
        row: u32,
        cell_h: u32,
    ) -> SrxDamageRect;
    pub(super) fn sn_sbc_breakpoint_from_width(width_px: u32) -> u32;
    pub(super) fn sn_sbc_min_touch_target_pt(bp: u32) -> u16;
    pub(super) fn sn_sbc_layout_metrics(width_px: u32) -> SrxLayoutMetricsPod;
    pub(super) fn sn_sbc_pane_visible(mode: u32, pane_kind: u32) -> u8;
    pub(super) fn sn_sbc_safety_badge(risk_tier: u32, cvd_safe: u8) -> SrxSafetyBadgePod;
    pub(super) fn sn_sbc_frame_budget_us(is_sbc_target: u8) -> u32;
    pub(super) fn sn_sbc_idle_timer_count() -> u32;
    pub(super) fn sn_sbc_select_gui_backend(prefer_sbc: u8) -> u32;
    pub(super) fn sn_sbc_blitter_within_1080p_cap(width: u32, height: u32) -> u8;
    pub(super) fn sn_sbc_swap_init() -> SrxFrameSwapState;
    pub(super) fn sn_sbc_swap_can_write_slot(state: SrxFrameSwapState, slot: u8) -> u8;
    pub(super) fn sn_sbc_swap_acquire_back(state: SrxFrameSwapState) -> u8;
    pub(super) fn sn_sbc_swap_present(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState;
    pub(super) fn sn_sbc_swap_release(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState;

    // wave2/runtime
    pub(super) fn sn_pacer_min_interval_us(mode: u32) -> u64;
    pub(super) fn sn_pacer_init(mode: u32) -> SrxFramePacerState;
    pub(super) fn sn_pacer_mark_dirty(state: SrxFramePacerState) -> SrxFramePacerState;
    pub(super) fn sn_pacer_should_render(state: SrxFramePacerState, now_us: u64) -> u8;
    pub(super) fn sn_pacer_record_present(
        state: SrxFramePacerState,
        now_us: u64,
    ) -> SrxFramePacerState;
    pub(super) fn sn_pacer_simulate_frames(mode: u32, steps: u32, step_us: u64) -> u64;
    pub(super) fn sn_failover_init() -> SrxFailoverState;
    pub(super) fn sn_failover_on_no_gpu(state: SrxFailoverState) -> SrxFailoverState;
    pub(super) fn sn_failover_on_device_lost(
        state: SrxFailoverState,
        recovery_ms: u64,
    ) -> SrxFailoverState;
    pub(super) fn sn_a11y_init() -> SrxA11yCoalescerState;
    pub(super) fn sn_a11y_push_input(state: SrxA11yCoalescerState) -> SrxA11yCoalescerState;
    pub(super) fn sn_a11y_push_stream(
        state: SrxA11yCoalescerState,
        now_ms: u64,
    ) -> SrxA11yCoalescerState;
    pub(super) fn sn_a11y_poll_stream(
        state: SrxA11yCoalescerState,
        now_ms: u64,
    ) -> SrxA11yCoalescerState;
    pub(super) fn sn_a11y_check_buffer_rev(expected_rev: u64, current_rev: u64) -> u8;
    pub(super) fn sn_oled_tri_wave(p: i32) -> i32;
    pub(super) fn sn_oled_clamp_symmetric(v: i32, lim: i32) -> i32;
    pub(super) fn sn_tv_oled_shift(tick: u64, width: u32, height: u32) -> SrxOledShiftPod;
    pub(super) fn sn_recovery_init() -> SrxGpuRecoveryState;
    pub(super) fn sn_recovery_on_device_lost(
        state: SrxGpuRecoveryState,
        now_ms: u64,
    ) -> SrxGpuRecoveryState;
    pub(super) fn sn_overlay_is_webview_occluded(has_webview: u8, has_safety_modal: u8) -> u8;
    pub(super) fn sn_overlay_blocks_global_shortcut(has_safety_modal: u8) -> u8;

    // wave2/layout
    pub(super) fn sn_rect_make(x: i32, y: i32, width: u32, height: u32) -> SrxRectPod;
    pub(super) fn sn_rect_contains_point(r: SrxRectPod, px: i32, py: i32) -> u8;
    pub(super) fn sn_rect_intersects(a: SrxRectPod, b: SrxRectPod) -> u8;
    pub(super) fn sn_rect_clip_intersect(a: SrxRectPod, b: SrxRectPod) -> SrxRectPod;
    pub(super) fn sn_rect_inset(r: SrxRectPod, ins: SrxInsetsPod) -> SrxRectPod;
    pub(super) fn sn_split_rect_2(
        container: SrxRectPod,
        axis: u32,
        first_weight: u32,
        second_weight: u32,
        gap_px: u32,
    ) -> SrxSplitPairPod;
    pub(super) fn sn_scroll_clamp_signed(scroll_y: u32, delta_px: i32, max_scroll: u32) -> u32;
    pub(super) fn sn_tv_safe_inset_rect(viewport: SrxRectPod) -> SrxRectPod;

    // wave2/seam
    pub(super) fn sn_intent_queue_init() -> SrxIntentQueueState;
    pub(super) fn sn_intent_queue_push(st: SrxIntentQueueState) -> SrxIntentOpResult;
    pub(super) fn sn_intent_queue_begin_drain(st: SrxIntentQueueState) -> SrxIntentOpResult;
    pub(super) fn sn_intent_queue_finish_drain(
        st: SrxIntentQueueState,
        drained_count: u32,
    ) -> SrxIntentQueueState;
    pub(super) fn sn_frame_arena_init(capacity: u64) -> SrxFrameArenaState;
    pub(super) fn sn_frame_arena_alloc(st: SrxFrameArenaState, bytes: u64) -> SrxFrameAllocResult;
    pub(super) fn sn_frame_arena_reset(st: SrxFrameArenaState) -> SrxFrameArenaState;
    pub(super) fn sn_epoch_init(workspace: u32) -> SrxPaneEpochState;
    pub(super) fn sn_epoch_register_observer(st: SrxPaneEpochState) -> SrxPaneEpochState;
    pub(super) fn sn_epoch_invalidate_pane(
        st: SrxPaneEpochState,
        pane: u32,
        pane_observers: u32,
    ) -> SrxPaneEpochState;
    pub(super) fn sn_epoch_morph_workspace(
        st: SrxPaneEpochState,
        next_workspace: u32,
    ) -> SrxPaneEpochState;
    pub(super) fn sn_epoch_simulate_morphs(
        morphs: u32,
        observers_per_morph: u32,
    ) -> SrxPaneEpochState;
    pub(super) fn sn_guard_init() -> SrxRenderGuardState;
    pub(super) fn sn_guard_begin_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    pub(super) fn sn_guard_commit_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    pub(super) fn sn_guard_record_edit(st: SrxRenderGuardState) -> SrxRenderGuardState;
    pub(super) fn sn_guard_record_pane_repaint(
        st: SrxRenderGuardState,
        pane: u32,
    ) -> SrxRenderGuardState;
    pub(super) fn sn_guard_record_frame(
        st: SrxRenderGuardState,
        panes_repainted: u32,
    ) -> SrxRenderGuardState;

    // wave2/render
    pub(super) fn sn_dl_init() -> SrxDisplayListState;
    pub(super) fn sn_dl_push(
        st: SrxDisplayListState,
        band: u32,
        op_kind: u32,
    ) -> SrxDisplayListState;
    pub(super) fn sn_dl_finalize(st: SrxDisplayListState) -> u32;
    pub(super) fn sn_argb_blend_source_over(dst_argb: u32, src_argb: u32) -> u32;
    pub(super) fn sn_fnv1a64_init() -> u64;
    pub(super) fn sn_fnv1a64_step(hash: u64, byte: u8) -> u64;
    pub(super) fn sn_pixel_max_channel_delta(a_argb: u32, b_argb: u32) -> u8;
    pub(super) fn sn_diff_ratio_ppm(diff_pixels: u64, total_pixels: u64) -> u32;

    // wave2/web
    pub(super) fn sn_web_validate_origin_isolation(caps: SrxBrowserCapsPod) -> u32;
    pub(super) fn sn_web_validate_pairing_ticket_meta(
        age_secs: u64,
        replayed: u8,
        rate_limited: u8,
        slug_len: u32,
        slug_chars_ok: u8,
    ) -> u32;
    pub(super) fn sn_web_validate_relay_policy(
        airgap_local: u8,
        origin_allowed: u8,
        has_forbidden_chars: u8,
    ) -> u32;
    pub(super) fn sn_web_check_w5_bundle_budget(metrics: SrxWebBundleMetricsPod) -> u8;
    pub(super) fn sn_web_check_tv_soak_slope(
        rss_start_bytes: u64,
        rss_end_bytes: u64,
        elapsed_hours: u32,
    ) -> u8;
    pub(super) fn sn_web_camera_init() -> SrxCameraGuardState;
    pub(super) fn sn_web_camera_stop_all(state: SrxCameraGuardState) -> SrxCameraGuardState;
    pub(super) fn sn_web_camera_request_track(
        state: SrxCameraGuardState,
        user_clicked: u8,
        permission_granted: u8,
    ) -> SrxCameraRequestResult;
    pub(super) fn sn_web_ime_init() -> SrxImeCaretState;
    pub(super) fn sn_web_ime_sync_selection(
        state: SrxImeCaretState,
        x_px: i32,
        y_px: i32,
        height_px: u32,
        utf16_a: u32,
        utf16_b: u32,
    ) -> SrxImeCaretState;
    pub(super) fn sn_web_ime_set_focus(state: SrxImeCaretState, focused: u8) -> SrxImeCaretState;
    pub(super) fn sn_web_ime_set_preedit(state: SrxImeCaretState, active: u8) -> SrxImeCaretState;
    pub(super) fn sn_web_aria_init() -> SrxAriaLiveState;
    pub(super) fn sn_web_aria_announce(state: SrxAriaLiveState) -> SrxAriaLiveState;

    // wave2/platform
    pub(super) fn sn_shm_reader_init() -> SrxSeqlockReaderState;
    pub(super) fn sn_shm_viewport_header_fnv1a64(cols: u16, rows: u16) -> u64;
    pub(super) fn sn_shm_validate_sample(
        st: SrxSeqlockReaderState,
        hdr: SrxPackedViewportHeaderPod,
        gen_before: u64,
        gen_after: u64,
        expected_mapping_bytes: u64,
        computed_fnv1a64: u64,
    ) -> SrxSeqlockStepResult;
    pub(super) fn sn_clip_check_text_byte(byte: u8) -> u32;
    pub(super) fn sn_clip_check_text_len(len: u64) -> u32;
    pub(super) fn sn_clip_check_image_header(
        mime: u32,
        len: u64,
        magic_be0: u32,
        magic_be1: u32,
        magic_be2: u32,
    ) -> u32;
    pub(super) fn sn_keymap_resolve_default(context: u32, chord: SrxKeyChordPod) -> u32;
    pub(super) fn sn_ui_state_validate_header(schema_ver: u32, mode: u32, ratio_bps: u32) -> u32;
    pub(super) fn sn_telemetry_init() -> SrxTelemetryRateState;
    pub(super) fn sn_telemetry_record_device_lost(
        st: SrxTelemetryRateState,
        now_ms: u64,
    ) -> SrxTelemetryDecision;

    // wave2/widgets
    pub(super) fn sn_viewport_init(
        total_height_px: u32,
        viewport_h_px: u32,
    ) -> SrxViewportScrollState;
    pub(super) fn sn_viewport_max_scroll(st: SrxViewportScrollState) -> u32;
    pub(super) fn sn_viewport_scroll_by(
        st: SrxViewportScrollState,
        delta_px: i32,
    ) -> SrxViewportScrollState;
    pub(super) fn sn_viewport_ensure_line_visible(
        st: SrxViewportScrollState,
        line_top_px: u32,
        line_h_px: u32,
    ) -> SrxViewportScrollState;
    pub(super) fn sn_viewport_scrollbar_thumb(
        st: SrxViewportScrollState,
        bounds_x: i32,
        bounds_y: i32,
        bounds_w: u32,
        bounds_h: u32,
    ) -> SrxScrollbarThumbPod;
    pub(super) fn sn_diff_line_sigil_ascii(kind: u32) -> u8;
    pub(super) fn sn_diff_summary_init() -> SrxDiffSummaryPod;
    pub(super) fn sn_diff_summary_record(st: SrxDiffSummaryPod, kind: u32) -> SrxDiffSummaryPod;
    pub(super) fn sn_palette_init(match_count: u32, max_visible: u32) -> SrxPaletteSelectionState;
    pub(super) fn sn_palette_move_down(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState;
    pub(super) fn sn_palette_move_up(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState;
    pub(super) fn sn_fuzzy_init() -> SrxFuzzyScoreState;
    pub(super) fn sn_fuzzy_step_match(
        st: SrxFuzzyScoreState,
        cand_idx: u32,
        prev_is_sep: u8,
    ) -> SrxFuzzyScoreState;
    pub(super) fn sn_safety_risk_tag_len(tier: u32) -> u32;
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sn_tv_tile_cell_rect(
        viewport_x: i32,
        viewport_y: i32,
        viewport_w: u32,
        viewport_h: u32,
        cols: u32,
        rows: u32,
        tile_col: u32,
        tile_row: u32,
        col_span: u32,
        row_span: u32,
        oled_dx: i32,
        oled_dy: i32,
    ) -> SrxTileCellPod;

    // wave2/text
    pub(super) fn sn_text_is_complex_codepoint(cp: u32) -> u8;
    pub(super) fn sn_text_display_cell_width(cp: u32) -> u32;
    pub(super) fn sn_text_utf16_len(cp: u32) -> u32;
    pub(super) fn sn_text_utf8_len(cp: u32) -> u32;
    pub(super) fn sn_text_is_utf8_cont(b: u8) -> u8;
    pub(super) fn sn_text_wrap_init() -> SrxCellWrapState;
    pub(super) fn sn_text_wrap_step(
        st: SrxCellWrapState,
        cp: u32,
        byte_idx: u32,
        max_cols: u32,
    ) -> SrxCellWrapStepResult;
    pub(super) fn sn_text_height_uniform_line_at_y(
        line_count: u32,
        line_height_px: u32,
        y_px: u32,
    ) -> SrxLineYLookupPod;
    pub(super) fn sn_text_height_uniform_visible_range(
        line_count: u32,
        line_height_px: u32,
        scroll_y_px: u32,
        viewport_h_px: u32,
    ) -> SrxVisibleRangePod;

    // wave2/slab
    pub(super) fn sn_slab_is_power_of_two(v: u32) -> u8;
    pub(super) fn sn_slab_align_up(offset: u32, align: u32) -> u64;
    pub(super) fn sn_slab_table_init(capacity: u32) -> SrxSlabTableState;
    pub(super) fn sn_slab_table_alloc(
        st: SrxSlabTableState,
        kind: u16,
        flags: u16,
    ) -> SrxSlabAllocResult;
    pub(super) fn sn_slab_table_validate_handle(
        st: SrxSlabTableState,
        h: SrxSlabHandlePod,
        slot_gen: u32,
        slot_live: u8,
    ) -> u32;
    pub(super) fn sn_slab_table_free(
        st: SrxSlabTableState,
        h: SrxSlabHandlePod,
        slot_gen: u32,
        slot_live: u8,
    ) -> SrxSlabAllocResult;
    pub(super) fn sn_slab_table_reset_epoch(st: SrxSlabTableState) -> SrxSlabTableState;
    pub(super) fn sn_slab_arena_init(arena_id: u32, cap_bytes: u32) -> SrxSlabArenaCursor;
    pub(super) fn sn_slab_arena_alloc_aligned(
        cur: SrxSlabArenaCursor,
        byte_len: u32,
        align_bytes: u32,
    ) -> SrxSlabArenaAllocResult;
    pub(super) fn sn_slab_arena_reset(cur: SrxSlabArenaCursor) -> SrxSlabArenaCursor;
    pub(super) fn sn_slab_region_valid(reg: SrxSlabRegionPod, cap_bytes: u32) -> u8;
    pub(super) fn sn_slab_marshal_frame_batch(
        frame_seq: u64,
        op_count: u32,
        dirty_panes: u32,
        slab_bytes_used: u32,
        handle_epoch_lo: u32,
    ) -> SrxMarshalFrameBatchPod;
}
