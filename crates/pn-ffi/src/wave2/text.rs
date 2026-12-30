//! Viewport, palette, text, and slab wrappers.

use super::*;

// ---------------------------------------------------------------------------
// wave2/widgets safe wrappers
// ---------------------------------------------------------------------------

pub fn viewport_init(total_height_px: u32, viewport_h_px: u32) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_init(total_height_px, viewport_h_px) }
}

pub fn viewport_max_scroll(st: SrxViewportScrollState) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_max_scroll(st) }
}

pub fn viewport_scroll_by(st: SrxViewportScrollState, delta_px: i32) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_scroll_by(st, delta_px) }
}

pub fn viewport_ensure_line_visible(
    st: SrxViewportScrollState,
    line_top_px: u32,
    line_h_px: u32,
) -> SrxViewportScrollState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_ensure_line_visible(st, line_top_px, line_h_px) }
}

pub fn viewport_scrollbar_thumb(
    st: SrxViewportScrollState,
    bounds_x: i32,
    bounds_y: i32,
    bounds_w: u32,
    bounds_h: u32,
) -> SrxScrollbarThumbPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_viewport_scrollbar_thumb(st, bounds_x, bounds_y, bounds_w, bounds_h) }
}

pub fn diff_line_sigil_ascii(kind: u32) -> u8 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_line_sigil_ascii(kind) }
}

pub fn diff_summary_init() -> SrxDiffSummaryPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_summary_init() }
}

pub fn diff_summary_record(st: SrxDiffSummaryPod, kind: u32) -> SrxDiffSummaryPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_diff_summary_record(st, kind) }
}

pub fn palette_init(match_count: u32, max_visible: u32) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_init(match_count, max_visible) }
}

pub fn palette_move_down(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_move_down(st) }
}

pub fn palette_move_up(st: SrxPaletteSelectionState) -> SrxPaletteSelectionState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_palette_move_up(st) }
}

pub fn fuzzy_init() -> SrxFuzzyScoreState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fuzzy_init() }
}

pub fn fuzzy_step_match(
    st: SrxFuzzyScoreState,
    cand_idx: u32,
    prev_is_sep: bool,
) -> SrxFuzzyScoreState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_fuzzy_step_match(st, cand_idx, u8::from(prev_is_sep)) }
}

pub fn safety_risk_tag_len(tier: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_safety_risk_tag_len(tier) }
}

#[allow(clippy::too_many_arguments)]
pub fn tv_tile_cell_rect(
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
) -> SrxTileCellPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_tv_tile_cell_rect(
            viewport_x, viewport_y, viewport_w, viewport_h, cols, rows, tile_col, tile_row,
            col_span, row_span, oled_dx, oled_dy,
        )
    }
}

// ---------------------------------------------------------------------------
// wave2/text safe wrappers
// ---------------------------------------------------------------------------

pub fn text_is_complex_codepoint(cp: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_is_complex_codepoint(cp) != 0 }
}

pub fn text_display_cell_width(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_display_cell_width(cp) }
}

pub fn text_utf16_len(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_utf16_len(cp) }
}

pub fn text_utf8_len(cp: u32) -> u32 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_utf8_len(cp) }
}

pub fn text_is_utf8_cont(b: u8) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_is_utf8_cont(b) != 0 }
}

pub fn text_wrap_init() -> SrxCellWrapState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_wrap_init() }
}

pub fn text_wrap_step(
    st: SrxCellWrapState,
    cp: u32,
    byte_idx: u32,
    max_cols: u32,
) -> SrxCellWrapStepResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_wrap_step(st, cp, byte_idx, max_cols) }
}

pub fn text_height_uniform_line_at_y(
    line_count: u32,
    line_height_px: u32,
    y_px: u32,
) -> SrxLineYLookupPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_text_height_uniform_line_at_y(line_count, line_height_px, y_px) }
}

pub fn text_height_uniform_visible_range(
    line_count: u32,
    line_height_px: u32,
    scroll_y_px: u32,
    viewport_h_px: u32,
) -> SrxVisibleRangePod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_text_height_uniform_visible_range(line_count, line_height_px, scroll_y_px, viewport_h_px)
    }
}

// ---------------------------------------------------------------------------
// wave2/slab safe wrappers (SN-PREREQ-2)
// ---------------------------------------------------------------------------

pub fn slab_is_power_of_two(v: u32) -> bool {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_is_power_of_two(v) != 0 }
}

pub fn slab_align_up(offset: u32, align: u32) -> u64 {
    // SAFETY: Pure value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_align_up(offset, align) }
}

pub fn slab_table_init(capacity: u32) -> SrxSlabTableState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_init(capacity) }
}

pub fn slab_table_alloc(st: SrxSlabTableState, kind: u16, flags: u16) -> SrxSlabAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_alloc(st, kind, flags) }
}

pub fn slab_table_validate_handle(
    st: SrxSlabTableState,
    h: SrxSlabHandlePod,
    slot_gen: u32,
    slot_live: bool,
) -> u32 {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_validate_handle(st, h, slot_gen, u8::from(slot_live)) }
}

pub fn slab_table_free(
    st: SrxSlabTableState,
    h: SrxSlabHandlePod,
    slot_gen: u32,
    slot_live: bool,
) -> SrxSlabAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_free(st, h, slot_gen, u8::from(slot_live)) }
}

pub fn slab_table_reset_epoch(st: SrxSlabTableState) -> SrxSlabTableState {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_table_reset_epoch(st) }
}

pub fn slab_arena_init(arena_id: u32, cap_bytes: u32) -> SrxSlabArenaCursor {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_init(arena_id, cap_bytes) }
}

pub fn slab_arena_alloc_aligned(
    cur: SrxSlabArenaCursor,
    byte_len: u32,
    align_bytes: u32,
) -> SrxSlabArenaAllocResult {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_alloc_aligned(cur, byte_len, align_bytes) }
}

pub fn slab_arena_reset(cur: SrxSlabArenaCursor) -> SrxSlabArenaCursor {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_arena_reset(cur) }
}

pub fn slab_region_valid(reg: SrxSlabRegionPod, cap_bytes: u32) -> bool {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe { sn_slab_region_valid(reg, cap_bytes) != 0 }
}

pub fn slab_marshal_frame_batch(
    frame_seq: u64,
    op_count: u32,
    dirty_panes: u32,
    slab_bytes_used: u32,
    handle_epoch_lo: u32,
) -> SrxMarshalFrameBatchPod {
    // SAFETY: Pure POD value call into build-verified `libprangri_wave2.a`.
    unsafe {
        sn_slab_marshal_frame_batch(
            frame_seq,
            op_count,
            dirty_panes,
            slab_bytes_used,
            handle_epoch_lo,
        )
    }
}
