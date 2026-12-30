//! C11 POD mirrors of the Wave 2 headers.

/// Shared 16-byte handle-indexed flat-slab slice descriptor (`wave2/*/abi/*.h`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlice {
    pub arena_id: u32,
    pub offset: u32,
    pub len: u32,
    pub reserved: u32,
}

// ---------------------------------------------------------------------------
// wave2/sbc
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPlaneCaps {
    pub has_c8: u8,
    pub has_gamma_lut: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSwapchainSpec {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub stride_bytes: u32,
    pub buffer_bytes: u32,
    pub double_buffer_bytes: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDirtyRowSpan {
    pub x0: u32,
    pub x1: u32,
    pub dirty: u8,
    pub pad0: u8,
    pub pad1: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDamageRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLayoutMetricsPod {
    pub breakpoint: u32,
    pub min_touch_pt: u16,
    pub left_rail_open: u8,
    pub fold_breadcrumb: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSafetyBadgePod {
    pub risk_tier: u32,
    pub bg_lut_idx: u8,
    pub fg_lut_idx: u8,
    pub border_lut_idx: u8,
    pub sealed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSwapState {
    pub front_slot: u8,
    pub slot0_busy: u8,
    pub slot1_busy: u8,
    pub pad0: u8,
    pub frames_presented: u32,
    pub busy_write_rejects: u32,
}

// ---------------------------------------------------------------------------
// wave2/runtime
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFramePacerState {
    pub mode: u32,
    pub idle_timers: u32,
    pub last_present_us: u64,
    pub frames_presented: u64,
    pub dirty: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub pad2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFailoverState {
    pub backend: u32,
    pub losses: u32,
    pub atlas_rebuilds: u32,
    pub reason: u32,
    pub last_failover_ms: u64,
    pub session_intact: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub pad2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxA11yCoalescerState {
    pub has_flushed: u8,
    pub has_pending: u8,
    pub pad0: u16,
    pub pad1: u32,
    pub last_flush_ms: u64,
    pub flushed_commits: u64,
    pub coalesced_drops: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOledShiftPod {
    pub dx: i32,
    pub dy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGpuRecoveryState {
    pub window_start_ms: u64,
    pub resets_in_window: u32,
    pub wal_flushes: u32,
    pub software_fallback: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub pad2: u32,
}

// ---------------------------------------------------------------------------
// wave2/layout
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRectPod {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxInsetsPod {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitPairPod {
    pub first: SrxRectPod,
    pub second: SrxRectPod,
}

// ---------------------------------------------------------------------------
// wave2/seam
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentQueueState {
    pub len: u32,
    pub cap: u32,
    pub draining: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub total_pushed: u64,
    pub total_drained: u64,
    pub rejected_full: u64,
    pub rejected_reentrant: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentOpResult {
    pub state: SrxIntentQueueState,
    pub status: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameArenaState {
    pub capacity: u64,
    pub used: u64,
    pub peak_used: u64,
    pub resets: u64,
    pub oom_rejects: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameAllocResult {
    pub state: SrxFrameArenaState,
    pub offset: u64,
    pub status: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaneEpochState {
    pub epoch_rail: u64,
    pub epoch_editor: u64,
    pub epoch_diff: u64,
    pub epoch_terminal: u64,
    pub workspace: u32,
    pub active_observers: u32,
    pub total_reclaimed: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRenderGuardState {
    pub buffer_rev: u64,
    pub dormant_frames: u64,
    pub repaints_rail: u64,
    pub repaints_editor: u64,
    pub repaints_diff: u64,
    pub repaints_terminal: u64,
    pub ime_preedit_active: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub pad2: u32,
}

// ---------------------------------------------------------------------------
// wave2/render
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDisplayListState {
    pub op_count: u32,
    pub clip_depth: u16,
    pub pad0: u16,
    pub band_chrome: u32,
    pub band_glyph: u32,
    pub band_overlay: u32,
    pub status: u32,
}

// ---------------------------------------------------------------------------
// wave2/web
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxBrowserCapsPod {
    pub cross_origin_isolated: u8,
    pub web_crypto: u8,
    pub has_navigator_gpu: u8,
    pub airgap_local: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWebBundleMetricsPod {
    pub gzip_bytes: u32,
    pub contains_wgpu: u8,
    pub contains_naga: u8,
    pub contains_font_binaries: u8,
    pub pad0: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCameraGuardState {
    pub active_tracks: u32,
    pub stopped_tracks: u32,
    pub explicit_user_click: u8,
    pub pad0: u8,
    pub pad1: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCameraRequestResult {
    pub state: SrxCameraGuardState,
    pub error_code: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxImeCaretState {
    pub x_px: i32,
    pub y_px: i32,
    pub height_px: u32,
    pub utf16_start: u32,
    pub utf16_end: u32,
    pub focused: u8,
    pub preedit_active: u8,
    pub pad0: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxAriaLiveState {
    pub seq: u64,
    pub announcements: u64,
}

// ---------------------------------------------------------------------------
// wave2/platform
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPackedViewportHeaderPod {
    pub magic: u32,
    pub version: u16,
    pub cols: u16,
    pub rows: u16,
    pub pad0: u16,
    pub pad1: u32,
    pub generation: u64,
    pub payload_len: u64,
    pub fnv1a64: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSeqlockReaderState {
    pub has_last_good: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub consecutive_retries: u32,
    pub last_good_generation: u64,
    pub last_good_fnv1a64: u64,
    pub dropped_stale_frames: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSeqlockStepResult {
    pub state: SrxSeqlockReaderState,
    pub status: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxKeyChordPod {
    pub key: u32,
    pub ctrl: u8,
    pub alt: u8,
    pub shift: u8,
    pub meta: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTelemetryRateState {
    pub device_lost_seen: u32,
    pub recorded_count: u32,
    pub dropped_count: u32,
    pub pad0: u32,
    pub last_recorded_ms: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTelemetryDecision {
    pub state: SrxTelemetryRateState,
    pub accepted: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub pad2: u32,
}

// ---------------------------------------------------------------------------
// wave2/widgets
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxViewportScrollState {
    pub total_height_px: u32,
    pub viewport_h_px: u32,
    pub scroll_y_px: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxScrollbarThumbPod {
    pub visible: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub bar_x: i32,
    pub thumb_y: i32,
    pub thumb_h: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDiffSummaryPod {
    pub additions: u64,
    pub deletions: u64,
    pub hunks: u64,
    pub context_lines: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaletteSelectionState {
    pub match_count: u32,
    pub selected: u32,
    pub scroll_top: u32,
    pub max_visible: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFuzzyScoreState {
    pub score: i32,
    pub matched_count: u32,
    pub has_last_match: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub last_match_idx: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTileCellPod {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

// ---------------------------------------------------------------------------
// wave2/text
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCellWrapState {
    pub line_start_byte: u32,
    pub col_used: u32,
    pub wraps_emitted: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCellWrapStepResult {
    pub state: SrxCellWrapState,
    pub emit_end_byte: u32,
    pub wrapped: u8,
    pub pad0: u8,
    pub pad1: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLineYLookupPod {
    pub found: u8,
    pub pad0: u8,
    pub pad1: u16,
    pub line_idx: u32,
    pub offset_in_line_px: u32,
    pub pad2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxVisibleRangePod {
    pub start_line: u32,
    pub end_line: u32,
}

// ---------------------------------------------------------------------------
// wave2/slab (SN-PREREQ-2)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabHandlePod {
    pub index: u32,
    pub generation: u32,
    pub kind: u16,
    pub flags: u16,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabRegionPod {
    pub arena_id: u32,
    pub byte_offset: u32,
    pub byte_len: u32,
    pub align_bytes: u32,
}

impl SrxSlabRegionPod {
    /// Converts this flat-slab region into the canonical 16-byte [`SrxSlice`] descriptor.
    #[must_use]
    pub const fn to_slice(self) -> SrxSlice {
        SrxSlice {
            arena_id: self.arena_id,
            offset: self.byte_offset,
            len: self.byte_len,
            reserved: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabTableState {
    pub capacity: u32,
    pub live_count: u32,
    pub free_count: u32,
    pub next_bump_slot: u32,
    pub epoch: u64,
    pub alloc_ops: u64,
    pub free_ops: u64,
    pub stale_rejects: u64,
    pub oob_rejects: u64,
    pub overflow_rejects: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabAllocResult {
    pub state: SrxSlabTableState,
    pub handle: SrxSlabHandlePod,
    pub status: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabArenaCursor {
    pub arena_id: u32,
    pub cap_bytes: u32,
    pub cursor_bytes: u32,
    pub peak_bytes: u32,
    pub alloc_count: u32,
    pub reset_count: u32,
    pub oom_rejects: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSlabArenaAllocResult {
    pub cursor: SrxSlabArenaCursor,
    pub region: SrxSlabRegionPod,
    pub status: u32,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxMarshalFrameBatchPod {
    pub frame_seq: u64,
    pub op_count: u32,
    pub dirty_panes: u32,
    pub slab_bytes_used: u32,
    pub handle_epoch_lo: u32,
    pub fnv1a64: u64,
}
