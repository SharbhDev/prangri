//! Safe Rust wrappers over the statically linked Wave 2 Shulni C11 archive (`libprangri_wave2.a`).
//!
//! Every linked symbol takes and returns pure `#[repr(C)]` POD value types or primitives.
//! No raw pointers cross this boundary.

use crate::{
    SrxA11yCoalescerState, SrxAriaLiveState, SrxBrowserCapsPod, SrxCameraGuardState,
    SrxCameraRequestResult, SrxCellWrapState, SrxCellWrapStepResult, SrxDamageRect,
    SrxDiffSummaryPod, SrxDirtyRowSpan, SrxDisplayListState, SrxFailoverState, SrxFrameAllocResult,
    SrxFrameArenaState, SrxFramePacerState, SrxFrameSwapState, SrxFuzzyScoreState,
    SrxGpuRecoveryState, SrxImeCaretState, SrxInsetsPod, SrxIntentOpResult, SrxIntentQueueState,
    SrxKeyChordPod, SrxLayoutMetricsPod, SrxLineYLookupPod, SrxMarshalFrameBatchPod,
    SrxOledShiftPod, SrxPackedViewportHeaderPod, SrxPaletteSelectionState, SrxPaneEpochState,
    SrxPlaneCaps, SrxRectPod, SrxRenderGuardState, SrxSafetyBadgePod, SrxScrollbarThumbPod,
    SrxSeqlockReaderState, SrxSeqlockStepResult, SrxSlabAllocResult, SrxSlabArenaAllocResult,
    SrxSlabArenaCursor, SrxSlabHandlePod, SrxSlabRegionPod, SrxSlabTableState, SrxSplitPairPod,
    SrxSwapchainSpec, SrxTelemetryDecision, SrxTelemetryRateState, SrxTileCellPod,
    SrxViewportScrollState, SrxVisibleRangePod, SrxWebBundleMetricsPod,
};

mod sys;
mod text;

use sys::{
    sn_a11y_check_buffer_rev, sn_a11y_init, sn_a11y_poll_stream, sn_a11y_push_input,
    sn_a11y_push_stream, sn_argb_blend_source_over, sn_clip_check_image_header,
    sn_clip_check_text_byte, sn_clip_check_text_len, sn_diff_line_sigil_ascii, sn_diff_ratio_ppm,
    sn_diff_summary_init, sn_diff_summary_record, sn_dl_finalize, sn_dl_init, sn_dl_push,
    sn_epoch_init, sn_epoch_invalidate_pane, sn_epoch_morph_workspace, sn_epoch_register_observer,
    sn_epoch_simulate_morphs, sn_failover_init, sn_failover_on_device_lost, sn_failover_on_no_gpu,
    sn_fnv1a64_init, sn_fnv1a64_step, sn_frame_arena_alloc, sn_frame_arena_init,
    sn_frame_arena_reset, sn_fuzzy_init, sn_fuzzy_step_match, sn_guard_begin_ime_preedit,
    sn_guard_commit_ime_preedit, sn_guard_init, sn_guard_record_edit, sn_guard_record_frame,
    sn_guard_record_pane_repaint, sn_intent_queue_begin_drain, sn_intent_queue_finish_drain,
    sn_intent_queue_init, sn_intent_queue_push, sn_keymap_resolve_default, sn_oled_clamp_symmetric,
    sn_oled_tri_wave, sn_overlay_blocks_global_shortcut, sn_overlay_is_webview_occluded,
    sn_pacer_init, sn_pacer_mark_dirty, sn_pacer_min_interval_us, sn_pacer_record_present,
    sn_pacer_should_render, sn_pacer_simulate_frames, sn_palette_init, sn_palette_move_down,
    sn_palette_move_up, sn_pixel_max_channel_delta, sn_recovery_init, sn_recovery_on_device_lost,
    sn_rect_clip_intersect, sn_rect_contains_point, sn_rect_inset, sn_rect_intersects,
    sn_rect_make, sn_safety_risk_tag_len, sn_sbc_blitter_within_1080p_cap,
    sn_sbc_breakpoint_from_width, sn_sbc_coalesce_row_span, sn_sbc_compute_swapchain,
    sn_sbc_flush_row_rect, sn_sbc_frame_budget_us, sn_sbc_idle_timer_count, sn_sbc_layout_metrics,
    sn_sbc_min_touch_target_pt, sn_sbc_pack_rgb565, sn_sbc_pane_visible, sn_sbc_safety_badge,
    sn_sbc_select_format, sn_sbc_select_gui_backend, sn_sbc_swap_acquire_back,
    sn_sbc_swap_can_write_slot, sn_sbc_swap_init, sn_sbc_swap_present, sn_sbc_swap_release,
    sn_scroll_clamp_signed, sn_shm_reader_init, sn_shm_validate_sample,
    sn_shm_viewport_header_fnv1a64, sn_slab_align_up, sn_slab_arena_alloc_aligned,
    sn_slab_arena_init, sn_slab_arena_reset, sn_slab_is_power_of_two, sn_slab_marshal_frame_batch,
    sn_slab_region_valid, sn_slab_table_alloc, sn_slab_table_free, sn_slab_table_init,
    sn_slab_table_reset_epoch, sn_slab_table_validate_handle, sn_split_rect_2, sn_telemetry_init,
    sn_telemetry_record_device_lost, sn_text_display_cell_width, sn_text_height_uniform_line_at_y,
    sn_text_height_uniform_visible_range, sn_text_is_complex_codepoint, sn_text_is_utf8_cont,
    sn_text_utf8_len, sn_text_utf16_len, sn_text_wrap_init, sn_text_wrap_step, sn_tv_oled_shift,
    sn_tv_safe_inset_rect, sn_tv_tile_cell_rect, sn_ui_state_validate_header,
    sn_viewport_ensure_line_visible, sn_viewport_init, sn_viewport_max_scroll,
    sn_viewport_scroll_by, sn_viewport_scrollbar_thumb, sn_web_aria_announce, sn_web_aria_init,
    sn_web_camera_init, sn_web_camera_request_track, sn_web_camera_stop_all,
    sn_web_check_tv_soak_slope, sn_web_check_w5_bundle_budget, sn_web_ime_init,
    sn_web_ime_set_focus, sn_web_ime_set_preedit, sn_web_ime_sync_selection,
    sn_web_validate_origin_isolation, sn_web_validate_pairing_ticket_meta,
    sn_web_validate_relay_policy,
};
pub use text::{
    diff_line_sigil_ascii, diff_summary_init, diff_summary_record, fuzzy_init, fuzzy_step_match,
    palette_init, palette_move_down, palette_move_up, safety_risk_tag_len, slab_align_up,
    slab_arena_alloc_aligned, slab_arena_init, slab_arena_reset, slab_is_power_of_two,
    slab_marshal_frame_batch, slab_region_valid, slab_table_alloc, slab_table_free,
    slab_table_init, slab_table_reset_epoch, slab_table_validate_handle, text_display_cell_width,
    text_height_uniform_line_at_y, text_height_uniform_visible_range, text_is_complex_codepoint,
    text_is_utf8_cont, text_utf8_len, text_utf16_len, text_wrap_init, text_wrap_step,
    tv_tile_cell_rect, viewport_ensure_line_visible, viewport_init, viewport_max_scroll,
    viewport_scroll_by, viewport_scrollbar_thumb,
};

// ---------------------------------------------------------------------------
// wave2/sbc safe wrappers
// ---------------------------------------------------------------------------

pub fn sbc_select_format(caps: SrxPlaneCaps) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a` (SRX_ABI_VERSION = 1).
    unsafe { sn_sbc_select_format(caps) }
}

pub fn sbc_compute_swapchain(width: u32, height: u32, caps: SrxPlaneCaps) -> SrxSwapchainSpec {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a` (SRX_ABI_VERSION = 1).
    unsafe { sn_sbc_compute_swapchain(width, height, caps) }
}

pub fn sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_pack_rgb565(r, g, b) }
}

pub fn sbc_coalesce_row_span(
    existing: SrxDirtyRowSpan,
    col: u32,
    count: u32,
    cell_w: u32,
    max_w: u32,
) -> SrxDirtyRowSpan {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_coalesce_row_span(existing, col, count, cell_w, max_w) }
}

pub fn sbc_flush_row_rect(span: SrxDirtyRowSpan, row: u32, cell_h: u32) -> SrxDamageRect {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_flush_row_rect(span, row, cell_h) }
}

pub fn sbc_breakpoint_from_width(width_px: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_breakpoint_from_width(width_px) }
}

pub fn sbc_min_touch_target_pt(bp: u32) -> u16 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_min_touch_target_pt(bp) }
}

pub fn sbc_layout_metrics(width_px: u32) -> SrxLayoutMetricsPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_layout_metrics(width_px) }
}

pub fn sbc_pane_visible(mode: u32, pane_kind: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_pane_visible(mode, pane_kind) != 0 }
}

pub fn sbc_safety_badge(risk_tier: u32, cvd_safe: bool) -> SrxSafetyBadgePod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_safety_badge(risk_tier, u8::from(cvd_safe)) }
}

pub fn sbc_frame_budget_us(is_sbc_target: bool) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_frame_budget_us(u8::from(is_sbc_target)) }
}

pub fn sbc_idle_timer_count() -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_idle_timer_count() }
}

pub fn sbc_select_gui_backend(prefer_sbc: bool) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_select_gui_backend(u8::from(prefer_sbc)) }
}

pub fn sbc_blitter_within_1080p_cap(width: u32, height: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_blitter_within_1080p_cap(width, height) != 0 }
}

pub fn sbc_swap_init() -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_init() }
}

pub fn sbc_swap_can_write_slot(state: SrxFrameSwapState, slot: u8) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_can_write_slot(state, slot) != 0 }
}

pub fn sbc_swap_acquire_back(state: SrxFrameSwapState) -> u8 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_acquire_back(state) }
}

pub fn sbc_swap_present(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_present(state, slot) }
}

pub fn sbc_swap_release(state: SrxFrameSwapState, slot: u8) -> SrxFrameSwapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_sbc_swap_release(state, slot) }
}

// ---------------------------------------------------------------------------
// wave2/runtime safe wrappers
// ---------------------------------------------------------------------------

pub fn pacer_min_interval_us(mode: u32) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_min_interval_us(mode) }
}

pub fn pacer_init(mode: u32) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_init(mode) }
}

pub fn pacer_mark_dirty(state: SrxFramePacerState) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_mark_dirty(state) }
}

pub fn pacer_should_render(state: SrxFramePacerState, now_us: u64) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_should_render(state, now_us) != 0 }
}

pub fn pacer_record_present(state: SrxFramePacerState, now_us: u64) -> SrxFramePacerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_record_present(state, now_us) }
}

pub fn pacer_simulate_frames(mode: u32, steps: u32, step_us: u64) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pacer_simulate_frames(mode, steps, step_us) }
}

pub fn failover_init() -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_init() }
}

pub fn failover_on_no_gpu(state: SrxFailoverState) -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_on_no_gpu(state) }
}

pub fn failover_on_device_lost(state: SrxFailoverState, recovery_ms: u64) -> SrxFailoverState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_failover_on_device_lost(state, recovery_ms) }
}

pub fn a11y_init() -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_init() }
}

pub fn a11y_push_input(state: SrxA11yCoalescerState) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_push_input(state) }
}

pub fn a11y_push_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_push_stream(state, now_ms) }
}

pub fn a11y_poll_stream(state: SrxA11yCoalescerState, now_ms: u64) -> SrxA11yCoalescerState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_poll_stream(state, now_ms) }
}

pub fn a11y_check_buffer_rev(expected_rev: u64, current_rev: u64) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_a11y_check_buffer_rev(expected_rev, current_rev) != 0 }
}

pub fn oled_tri_wave(p: i32) -> i32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_oled_tri_wave(p) }
}

pub fn oled_clamp_symmetric(v: i32, lim: i32) -> i32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_oled_clamp_symmetric(v, lim) }
}

pub fn tv_oled_shift(tick: u64, width: u32, height: u32) -> SrxOledShiftPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_tv_oled_shift(tick, width, height) }
}

pub fn recovery_init() -> SrxGpuRecoveryState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_recovery_init() }
}

pub fn recovery_on_device_lost(state: SrxGpuRecoveryState, now_ms: u64) -> SrxGpuRecoveryState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_recovery_on_device_lost(state, now_ms) }
}

pub fn overlay_is_webview_occluded(has_webview: bool, has_safety_modal: bool) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_overlay_is_webview_occluded(u8::from(has_webview), u8::from(has_safety_modal)) != 0
    }
}

pub fn overlay_blocks_global_shortcut(has_safety_modal: bool) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_overlay_blocks_global_shortcut(u8::from(has_safety_modal)) != 0 }
}

// ---------------------------------------------------------------------------
// wave2/layout safe wrappers
// ---------------------------------------------------------------------------

pub fn rect_make(x: i32, y: i32, width: u32, height: u32) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_make(x, y, width, height) }
}

pub fn rect_contains_point(r: SrxRectPod, px: i32, py: i32) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_contains_point(r, px, py) != 0 }
}

pub fn rect_intersects(a: SrxRectPod, b: SrxRectPod) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_intersects(a, b) != 0 }
}

pub fn rect_clip_intersect(a: SrxRectPod, b: SrxRectPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_clip_intersect(a, b) }
}

pub fn rect_inset(r: SrxRectPod, ins: SrxInsetsPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_rect_inset(r, ins) }
}

pub fn split_rect_2(
    container: SrxRectPod,
    axis: u32,
    first_weight: u32,
    second_weight: u32,
    gap_px: u32,
) -> SrxSplitPairPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_split_rect_2(container, axis, first_weight, second_weight, gap_px) }
}

pub fn scroll_clamp_signed(scroll_y: u32, delta_px: i32, max_scroll: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_scroll_clamp_signed(scroll_y, delta_px, max_scroll) }
}

pub fn tv_safe_inset_rect(viewport: SrxRectPod) -> SrxRectPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_tv_safe_inset_rect(viewport) }
}

// ---------------------------------------------------------------------------
// wave2/seam safe wrappers
// ---------------------------------------------------------------------------

pub fn intent_queue_init() -> SrxIntentQueueState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_init() }
}

pub fn intent_queue_push(st: SrxIntentQueueState) -> SrxIntentOpResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_push(st) }
}

pub fn intent_queue_begin_drain(st: SrxIntentQueueState) -> SrxIntentOpResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_begin_drain(st) }
}

pub fn intent_queue_finish_drain(
    st: SrxIntentQueueState,
    drained_count: u32,
) -> SrxIntentQueueState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_intent_queue_finish_drain(st, drained_count) }
}

pub fn frame_arena_init(capacity: u64) -> SrxFrameArenaState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_init(capacity) }
}

pub fn frame_arena_alloc(st: SrxFrameArenaState, bytes: u64) -> SrxFrameAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_alloc(st, bytes) }
}

pub fn frame_arena_reset(st: SrxFrameArenaState) -> SrxFrameArenaState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_frame_arena_reset(st) }
}

pub fn epoch_init(workspace: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_init(workspace) }
}

pub fn epoch_register_observer(st: SrxPaneEpochState) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_register_observer(st) }
}

pub fn epoch_invalidate_pane(
    st: SrxPaneEpochState,
    pane: u32,
    pane_observers: u32,
) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_invalidate_pane(st, pane, pane_observers) }
}

pub fn epoch_morph_workspace(st: SrxPaneEpochState, next_workspace: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_morph_workspace(st, next_workspace) }
}

pub fn epoch_simulate_morphs(morphs: u32, observers_per_morph: u32) -> SrxPaneEpochState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_epoch_simulate_morphs(morphs, observers_per_morph) }
}

pub fn guard_init() -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_init() }
}

pub fn guard_begin_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_begin_ime_preedit(st) }
}

pub fn guard_commit_ime_preedit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_commit_ime_preedit(st) }
}

pub fn guard_record_edit(st: SrxRenderGuardState) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_edit(st) }
}

pub fn guard_record_pane_repaint(st: SrxRenderGuardState, pane: u32) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_pane_repaint(st, pane) }
}

pub fn guard_record_frame(st: SrxRenderGuardState, panes_repainted: u32) -> SrxRenderGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_guard_record_frame(st, panes_repainted) }
}

// ---------------------------------------------------------------------------
// wave2/render safe wrappers
// ---------------------------------------------------------------------------

pub fn dl_init() -> SrxDisplayListState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_init() }
}

pub fn dl_push(st: SrxDisplayListState, band: u32, op_kind: u32) -> SrxDisplayListState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_push(st, band, op_kind) }
}

pub fn dl_finalize(st: SrxDisplayListState) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_dl_finalize(st) }
}

pub fn argb_blend_source_over(dst_argb: u32, src_argb: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_argb_blend_source_over(dst_argb, src_argb) }
}

pub fn fnv1a64_init() -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fnv1a64_init() }
}

pub fn fnv1a64_step(hash: u64, byte: u8) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fnv1a64_step(hash, byte) }
}

pub fn pixel_max_channel_delta(a_argb: u32, b_argb: u32) -> u8 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_pixel_max_channel_delta(a_argb, b_argb) }
}

pub fn diff_ratio_ppm(diff_pixels: u64, total_pixels: u64) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_ratio_ppm(diff_pixels, total_pixels) }
}

// ---------------------------------------------------------------------------
// wave2/web safe wrappers
// ---------------------------------------------------------------------------

pub fn web_validate_origin_isolation(caps: SrxBrowserCapsPod) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_validate_origin_isolation(caps) }
}

pub fn web_validate_pairing_ticket_meta(
    age_secs: u64,
    replayed: bool,
    rate_limited: bool,
    slug_len: u32,
    slug_chars_ok: bool,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_validate_pairing_ticket_meta(
            age_secs,
            u8::from(replayed),
            u8::from(rate_limited),
            slug_len,
            u8::from(slug_chars_ok),
        )
    }
}

pub fn web_validate_relay_policy(
    airgap_local: bool,
    origin_allowed: bool,
    has_forbidden_chars: bool,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_validate_relay_policy(
            u8::from(airgap_local),
            u8::from(origin_allowed),
            u8::from(has_forbidden_chars),
        )
    }
}

pub fn web_check_w5_bundle_budget(metrics: SrxWebBundleMetricsPod) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_check_w5_bundle_budget(metrics) != 0 }
}

pub fn web_check_tv_soak_slope(
    rss_start_bytes: u64,
    rss_end_bytes: u64,
    elapsed_hours: u32,
) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_check_tv_soak_slope(rss_start_bytes, rss_end_bytes, elapsed_hours) != 0 }
}

pub fn web_camera_init() -> SrxCameraGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_camera_init() }
}

pub fn web_camera_stop_all(state: SrxCameraGuardState) -> SrxCameraGuardState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_camera_stop_all(state) }
}

pub fn web_camera_request_track(
    state: SrxCameraGuardState,
    user_clicked: bool,
    permission_granted: bool,
) -> SrxCameraRequestResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_web_camera_request_track(state, u8::from(user_clicked), u8::from(permission_granted))
    }
}

pub fn web_ime_init() -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_init() }
}

pub fn web_ime_sync_selection(
    state: SrxImeCaretState,
    x_px: i32,
    y_px: i32,
    height_px: u32,
    utf16_a: u32,
    utf16_b: u32,
) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_sync_selection(state, x_px, y_px, height_px, utf16_a, utf16_b) }
}

pub fn web_ime_set_focus(state: SrxImeCaretState, focused: bool) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_set_focus(state, u8::from(focused)) }
}

pub fn web_ime_set_preedit(state: SrxImeCaretState, active: bool) -> SrxImeCaretState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_ime_set_preedit(state, u8::from(active)) }
}

pub fn web_aria_init() -> SrxAriaLiveState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_aria_init() }
}

pub fn web_aria_announce(state: SrxAriaLiveState) -> SrxAriaLiveState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_web_aria_announce(state) }
}

// ---------------------------------------------------------------------------
// wave2/platform safe wrappers
// ---------------------------------------------------------------------------

pub fn shm_reader_init() -> SrxSeqlockReaderState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_shm_reader_init() }
}

pub fn shm_viewport_header_fnv1a64(cols: u16, rows: u16) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_shm_viewport_header_fnv1a64(cols, rows) }
}

pub fn shm_validate_sample(
    st: SrxSeqlockReaderState,
    hdr: SrxPackedViewportHeaderPod,
    gen_before: u64,
    gen_after: u64,
    expected_mapping_bytes: u64,
    computed_fnv1a64: u64,
) -> SrxSeqlockStepResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_shm_validate_sample(
            st,
            hdr,
            gen_before,
            gen_after,
            expected_mapping_bytes,
            computed_fnv1a64,
        )
    }
}

pub fn clip_check_text_byte(byte: u8) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_text_byte(byte) }
}

pub fn clip_check_text_len(len: u64) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_text_len(len) }
}

pub fn clip_check_image_header(
    mime: u32,
    len: u64,
    magic_be0: u32,
    magic_be1: u32,
    magic_be2: u32,
) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_clip_check_image_header(mime, len, magic_be0, magic_be1, magic_be2) }
}

pub fn keymap_resolve_default(context: u32, chord: SrxKeyChordPod) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_keymap_resolve_default(context, chord) }
}

pub fn ui_state_validate_header(schema_ver: u32, mode: u32, ratio_bps: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_ui_state_validate_header(schema_ver, mode, ratio_bps) }
}

pub fn telemetry_init() -> SrxTelemetryRateState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_telemetry_init() }
}

pub fn telemetry_record_device_lost(
    st: SrxTelemetryRateState,
    now_ms: u64,
) -> SrxTelemetryDecision {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_telemetry_record_device_lost(st, now_ms) }
}
