use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_widgets
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDiffSummary {
    pub additions: u32,
    pub deletions: u32,
    pub hunks: u32,
    pub context_lines: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxUnifiedDiff64 {
    pub kinds: SrxArrU8_64,
    pub sigils: SrxArrU8_64,
    pub count: u32,
    pub summary: SrxDiffSummary,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaletteMatch {
    pub item_idx: u32,
    pub score: i32,
    pub matched: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxActionList32 {
    pub count: u32,
    pub focus_idx: u32,
    pub disabled: SrxArrU8_32,
    pub label_lens: SrxArrU8_32,
    pub detail_lens: SrxArrU8_32,
    pub labels: SrxArrU8_512,
    pub details: SrxArrU8_512,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxActionFilterOut32 {
    pub count: u32,
    pub indices: SrxArrU32_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFoldedBuf64 {
    pub data: SrxArrU32_64,
    pub len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPalette32 {
    pub item_count: u32,
    pub labels: SrxArrU8_512,
    pub label_lens: SrxArrU8_32,
    pub match_count: u32,
    pub match_idx: SrxArrU32_32,
    pub match_score: SrxArrI32_32,
    pub selected: u32,
    pub max_visible: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxVisibleRange {
    pub start_line: u32,
    pub end_line: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxThumbRect {
    pub visible: u8,
    pub bar_x: i32,
    pub thumb_y: i32,
    pub thumb_h: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxVirtualViewport128 {
    pub line_count: u32,
    pub prefix: SrxArrU32_129,
    pub scroll_y_px: u32,
    pub viewport_h_px: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSafetyCapsuleState {
    pub risk_tier: u32,
    pub cvd_safe: u8,
    pub minimized: u8,
    pub esc_hint_visible: u8,
    pub sealed: u8,
    pub bg_lut_idx: u8,
    pub fg_lut_idx: u8,
    pub border_lut_idx: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTvSafeRect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxEditorPaintStats {
    pub visible_lines: u32,
    pub glyph_slab_lines: u32,
    pub shaped_run_lines: u32,
    pub ime_underline_emitted: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCodeEditor128 {
    pub line_count: u32,
    pub line_height_px: u32,
    pub viewport_h_px: u32,
    pub scroll_y_px: u32,
    pub caret_line: u32,
    pub caret_col: u32,
    pub has_selection: u8,
    pub sel_line: u32,
    pub sel_col: u32,
    pub ime_preedit_active: u8,
    pub buffer_rev: u64,
    pub line_lens: SrxArrU32_128,
    pub is_complex: SrxArrU8_128,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPointerCapturePod {
    pub owner_id: u64,
    pub modal_mount_ms: u64,
    pub modal_cooldown_until_ms: u64,
    pub cooldown_rejections: u64,
    pub start_x: i32,
    pub start_y: i32,
    pub has_owner: u8,
    pub button: u8,
    pub dragging: u8,
    pub modal_active: u8,
    pub fresh_down_after_cooldown: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPointerEndOut {
    pub owner_id: u64,
    pub had_owner: u8,
    pub was_dragging: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
    pub pad3: u8,
    pub pad4: u8,
    pub pad5: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitRatioPod {
    pub ratio_bp: u32,
    pub preview_ratio_bp: u32,
    pub gap_px: u32,
    pub has_preview: u8,
    pub direction: u8,
    pub pad0: u8,
    pub pad1: u8,
}
