//! C11 ABI mirrors and optional safe wrappers over Wave 3 Shulni packages
//! (`wave3/pn_seam`, `wave3/pn_core`, `wave3/pn_widgets`, `wave3/pn_layout`, `wave3/pn_render`,
//! `wave3/pn_platform`, `wave3/pn_diff`, `wave3/pn_web`, `wave3/pn_sbc`, and `wave3/pn_shell`,
//! linked under `--features link-wave3`).

use ::core::mem::{offset_of, size_of};

// ---------------------------------------------------------------------------
// Shared fixed-size array wrappers emitted by srx-sn pkg-emit-c11
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_4096 {
    pub data: [u8; 4096],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_64 {
    pub data: [u32; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_64 {
    pub data: [u8; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_256 {
    pub data: [u32; 256],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_32 {
    pub data: [u64; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_32 {
    pub data: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_64 {
    pub data: [u64; 64],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_16 {
    pub data: [u32; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_16 {
    pub data: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_512 {
    pub data: [u8; 512],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_32 {
    pub data: [u32; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrI32_32 {
    pub data: [i32; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_129 {
    pub data: [u32; 129],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrI32_8 {
    pub data: [i32; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_8 {
    pub data: [u32; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_256 {
    pub data: [u8; 256],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU32_128 {
    pub data: [u32; 128],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_128 {
    pub data: [u8; 128],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_16 {
    pub data: [u64; 16],
}

// ---------------------------------------------------------------------------
// wave3/pn_seam
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlab4096 {
    pub arena_id: u32,
    pub cursor: u32,
    pub peak: u32,
    pub resets: u32,
    pub oom_rejects: u32,
    pub buf: SrxArrU8_4096,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlice {
    pub arena_id: u32,
    pub offset: u32,
    pub len: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxObserverTable64 {
    pub workspace: u32,
    pub live_count: u32,
    pub total_reclaimed: u64,
    pub panes: SrxArrU32_64,
    pub gens: SrxArrU32_64,
    pub live: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentItem {
    pub op_tag: u32,
    pub payload: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentRing256 {
    pub ops: SrxArrU32_256,
    pub payloads: SrxArrU32_256,
    pub head: u32,
    pub tail: u32,
    pub len: u32,
    pub draining: u8,
    pub total_pushed: u64,
    pub total_drained: u64,
    pub rejected_full: u64,
    pub rejected_reentrant: u64,
}

macro_rules! define_sn_result {
    ($res_name:ident, $union_name:ident, $ok_ty:ty) => {
        #[repr(C)]
        #[derive(Clone, Copy)]
        pub union $union_name {
            pub ok: $ok_ty,
            pub err: u64,
        }

        #[repr(C)]
        #[derive(Clone, Copy)]
        pub struct $res_name {
            pub is_ok: u8,
            pub data: $union_name,
        }

        impl $res_name {
            /// Converts the C11 tagged union result into a safe Rust `Result`.
            pub fn into_result(self) -> Result<$ok_ty, u64> {
                if self.is_ok != 0 {
                    // SAFETY: `is_ok != 0` guarantees the `ok` variant is active.
                    #[allow(unsafe_code)]
                    Ok(unsafe { self.data.ok })
                } else {
                    // SAFETY: `is_ok == 0` guarantees the `err` variant is active.
                    #[allow(unsafe_code)]
                    Err(unsafe { self.data.err })
                }
            }
        }
    };
}

define_sn_result!(
    SrxResFrameSliceArenaErr,
    SrxResFrameSliceArenaErrData,
    SrxFrameSlice
);
define_sn_result!(SrxResU32ArenaErr, SrxResU32ArenaErrData, u32);
define_sn_result!(SrxResU8ArenaErr, SrxResU8ArenaErrData, u8);
define_sn_result!(SrxResHandleU64EpochErr, SrxResHandleU64EpochErrData, u64);
define_sn_result!(SrxResU32IntentErr, SrxResU32IntentErrData, u32);
define_sn_result!(
    SrxResIntentItemIntentErr,
    SrxResIntentItemIntentErrData,
    SrxIntentItem
);

// ---------------------------------------------------------------------------
// wave3/pn_core
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOverlayStack32 {
    pub ids: SrxArrU64_32,
    pub orders: SrxArrU64_32,
    pub layers: SrxArrU8_32,
    pub traps_focus: SrxArrU8_32,
    pub len: u32,
    pub next_order: u64,
    pub xs: SrxArrI32_32,
    pub ys: SrxArrI32_32,
    pub ws: SrxArrU32_32,
    pub hs: SrxArrU32_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSignalGraph64 {
    pub owners: SrxArrU32_64,
    pub values: SrxArrU64_64,
    pub live: SrxArrU8_64,
    pub dep_mask: SrxArrU64_64,
    pub parent_mask: SrxArrU64_64,
    pub live_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTvGrid16 {
    pub cols: u8,
    pub rows: u8,
    pub count: u32,
    pub has_focus: u8,
    pub focused_id: u32,
    pub ids: SrxArrU32_16,
    pub tx: SrxArrU8_16,
    pub ty: SrxArrU8_16,
    pub cw: SrxArrU8_16,
    pub ch: SrxArrU8_16,
    pub stale: SrxArrU8_16,
    pub occ: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLocalEditGuardPod {
    pub expected_rev: u64,
    pub current_rev: u64,
    pub expected_gen: u64,
    pub current_gen: u64,
    pub utf8_bytes: u32,
    pub is_focused: u8,
    pub is_enabled: u8,
    pub is_readonly: u8,
    pub safety_modal_active: u8,
    pub ime_preedit_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTextFoldOut {
    pub c0: u32,
    pub c1: u32,
    pub c2: u32,
    pub len: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

define_sn_result!(SrxResU32OverlayErr, SrxResU32OverlayErrData, u32);
define_sn_result!(SrxResU64OverlayErr, SrxResU64OverlayErrData, u64);
define_sn_result!(SrxResU32SignalErr, SrxResU32SignalErrData, u32);
define_sn_result!(SrxResU64SignalErr, SrxResU64SignalErrData, u64);
define_sn_result!(SrxResTvGrid16TvErr, SrxResTvGrid16TvErrData, SrxTvGrid16);
define_sn_result!(SrxResU32TvErr, SrxResU32TvErrData, u32);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU16_32 {
    pub data: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_10 {
    pub data: [u8; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU16_10 {
    pub data: [u16; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_10 {
    pub data: [u64; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SrxVramHeadroomPod {
    pub has_budget: u8,
    pub has_usage: u8,
    pub budget_bytes: u64,
    pub usage_bytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelitySnapshotPod {
    pub min_tier: u8,
    pub max_tier: u8,
    pub refresh_mhz: u32,
    pub adapter_kind: u8,
    pub power_source: u8,
    pub thermal_level: u8,
    pub remote_kind: u8,
    pub probe_ok: u8,
    pub backdrop_mode: u8,
    pub theme_index: u8,
    pub reduced_motion: u8,
    pub reduced_transparency: u8,
    pub high_contrast: u8,
    pub true_black_oled: u8,
    pub memory_pressure: u8,
    pub software_fallback: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityPressurePod {
    pub has_host_ceiling: u8,
    pub host_max_tier: u8,
    pub software_fallback: u8,
    pub memory_pressure: u8,
    pub has_thermal: u8,
    pub thermal_level: u8,
    pub has_power: u8,
    pub power_source: u8,
    pub pressure_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityStateOut {
    pub mode: u8,
    pub requested: u8,
    pub effective: u8,
    pub clamp_mask: u16,
    pub latched_backdrop: u8,
    pub backdrop_opaque: u8,
    pub scrim_min_bps: u16,
    pub oscillation_level: u8,
    pub session_latched: u8,
    pub ewma_p95_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityPolicyState {
    pub min_tier: u8,
    pub max_tier: u8,
    pub refresh_mhz: u32,
    pub adapter_kind: u8,
    pub power_source: u8,
    pub thermal_level: u8,
    pub remote_kind: u8,
    pub probe_ok: u8,
    pub backdrop_mode: u8,
    pub theme_index: u8,
    pub reduced_motion: u8,
    pub reduced_transparency: u8,
    pub high_contrast: u8,
    pub true_black_oled: u8,
    pub memory_pressure: u8,
    pub software_fallback: u8,
    pub mode: u8,
    pub pinned_tier: u8,
    pub effective: u8,
    pub budget_tier: u8,
    pub clamp_mask: u16,
    pub has_host_ceiling: u8,
    pub host_max_tier: u8,
    pub latched_backdrop: u8,
    pub ewma_initialized: u8,
    pub oscillation_level: u8,
    pub session_latched: u8,
    pub window_start_ms: u64,
    pub ewma_p95_us: u64,
    pub last_timestamp_ms: u64,
    pub last_transition_ms: u64,
    pub quiescent_wall_ms: u64,
    pub clean_active_ms: u64,
    pub clean_active_frames: u32,
    pub active_cooldown_ms: u64,
    pub bins: SrxArrU16_32,
    pub tx_from: SrxArrU8_10,
    pub tx_to: SrxArrU8_10,
    pub tx_mask: SrxArrU16_10,
    pub tx_ts: SrxArrU64_10,
    pub tx_head: u32,
    pub tx_len: u32,
}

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

// ---------------------------------------------------------------------------
// wave3/pn_layout
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSplitOut8 {
    pub count: u32,
    pub x: SrxArrI32_8,
    pub y: SrxArrI32_8,
    pub width: SrxArrU32_8,
    pub height: SrxArrU32_8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHeightIndex128 {
    pub line_count: u32,
    pub prefix: SrxArrU32_129,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHeightOffset {
    pub found: u8,
    pub offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLineAtYResult {
    pub found: u8,
    pub line_idx: u32,
    pub offset_in_line: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLineRange {
    pub start: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxUtf8Line256 {
    pub bytes: SrxArrU8_256,
    pub len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxUtf8Step {
    pub codepoint: u32,
    pub byte_len: u32,
    pub valid: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOffsetResult {
    pub found: u8,
    pub offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWrapSpans32 {
    pub count: u32,
    pub starts: SrxArrU32_32,
    pub ends: SrxArrU32_32,
}

// ---------------------------------------------------------------------------
// wave3/pn_render
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDeadlineResult {
    pub has_deadline: u8,
    pub deadline_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFramePacerState {
    pub mode: u8,
    pub has_last_present: u8,
    pub last_present_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxNativeDeadlineResult {
    pub has_deadline: u8,
    pub deadline_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxNativeFramePacerState {
    pub mode: u8,
    pub has_last_present: u8,
    pub refresh_mhz: u32,
    pub last_present_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWebGpuFailoverState {
    pub backend: u8,
    pub losses: u32,
    pub atlas_rebuilds: u32,
    pub fallback_reason: u8,
    pub has_failover_ms: u8,
    pub last_failover_ms: u64,
    pub session_intact: u8,
    pub over_budget: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTileCache32 {
    pub max_tiles: u32,
    pub max_bytes: u32,
    pub count: u32,
    pub used_bytes: u32,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub hashes: SrxArrU64_32,
    pub sizes: SrxArrU32_32,
}

// ---------------------------------------------------------------------------
// wave3/pn_web
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCameraGuard32 {
    pub active_count: u32,
    pub stopped_tracks: u64,
    pub explicit_user_click: u8,
    pub tracks: SrxArrU64_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDomBridge256 {
    pub focused: u8,
    pub preedit_active: u8,
    pub caret_x_px: i32,
    pub caret_y_px: i32,
    pub caret_h_px: u32,
    pub sel_u16_start: u32,
    pub sel_u16_end: u32,
    pub aria_seq: u64,
    pub last_aria_len: u32,
    pub buf_len: u32,
    pub buf: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFindStats {
    pub count: u32,
    pub first_start: u32,
    pub first_end: u32,
    pub found: u8,
}

const _: () = {
    // Array wrappers
    assert!(size_of::<SrxArrU8_4096>() == 4096);
    assert!(size_of::<SrxArrU32_64>() == 256);
    assert!(size_of::<SrxArrU8_64>() == 64);
    assert!(size_of::<SrxArrU32_256>() == 1024);
    assert!(size_of::<SrxArrU64_32>() == 256);
    assert!(size_of::<SrxArrU8_32>() == 32);
    assert!(size_of::<SrxArrU64_64>() == 512);
    assert!(size_of::<SrxArrU32_16>() == 64);
    assert!(size_of::<SrxArrU8_16>() == 16);
    assert!(size_of::<SrxArrU8_512>() == 512);
    assert!(size_of::<SrxArrU32_32>() == 128);
    assert!(size_of::<SrxArrI32_32>() == 128);
    assert!(size_of::<SrxArrU32_129>() == 516);
    assert!(size_of::<SrxArrI32_8>() == 32);
    assert!(size_of::<SrxArrU32_8>() == 32);
    assert!(size_of::<SrxArrU8_256>() == 256);

    // wave3/pn_seam
    assert!(size_of::<SrxFrameSlab4096>() == 4116);
    assert!(offset_of!(SrxFrameSlab4096, buf) == 20);
    assert!(size_of::<SrxFrameSlice>() == 16);
    assert!(size_of::<SrxObserverTable64>() == 592);
    assert!(offset_of!(SrxObserverTable64, panes) == 16);
    assert!(offset_of!(SrxObserverTable64, gens) == 272);
    assert!(offset_of!(SrxObserverTable64, live) == 528);
    assert!(size_of::<SrxIntentItem>() == 8);
    assert!(size_of::<SrxIntentRing256>() == 2096);
    assert!(offset_of!(SrxIntentRing256, total_pushed) == 2064);
    assert!(size_of::<SrxResFrameSliceArenaErr>() == 24);
    assert!(size_of::<SrxResU32ArenaErr>() == 16);
    assert!(size_of::<SrxResU8ArenaErr>() == 16);
    assert!(size_of::<SrxResHandleU64EpochErr>() == 16);
    assert!(size_of::<SrxResU32IntentErr>() == 16);
    assert!(size_of::<SrxResIntentItemIntentErr>() == 16);

    // wave3/pn_core
    assert!(size_of::<SrxOverlayStack32>() == 1104);
    assert!(offset_of!(SrxOverlayStack32, next_order) == 584);
    assert!(offset_of!(SrxOverlayStack32, xs) == 592);
    assert!(offset_of!(SrxOverlayStack32, ys) == 720);
    assert!(offset_of!(SrxOverlayStack32, ws) == 848);
    assert!(offset_of!(SrxOverlayStack32, hs) == 976);
    assert!(size_of::<SrxSignalGraph64>() == 1864);
    assert!(offset_of!(SrxSignalGraph64, live_count) == 1856);
    assert!(size_of::<SrxTvGrid16>() == 224);
    assert!(offset_of!(SrxTvGrid16, occ) == 160);
    assert!(size_of::<SrxResU32OverlayErr>() == 16);
    assert!(size_of::<SrxResU64OverlayErr>() == 16);
    assert!(size_of::<SrxResU32SignalErr>() == 16);
    assert!(size_of::<SrxResU64SignalErr>() == 16);
    assert!(size_of::<SrxResTvGrid16TvErr>() == 232);
    assert!(size_of::<SrxResU32TvErr>() == 16);

    // wave3/pn_widgets
    assert!(size_of::<SrxDiffSummary>() == 16);
    assert!(size_of::<SrxUnifiedDiff64>() == 148);
    assert!(offset_of!(SrxUnifiedDiff64, summary) == 132);
    assert!(size_of::<SrxPaletteMatch>() == 12);
    assert!(size_of::<SrxPalette32>() == 816);
    assert!(offset_of!(SrxPalette32, match_idx) == 552);
    assert!(offset_of!(SrxPalette32, max_visible) == 812);
    assert!(size_of::<SrxVisibleRange>() == 8);
    assert!(size_of::<SrxThumbRect>() == 16);
    assert!(size_of::<SrxVirtualViewport128>() == 528);
    assert!(offset_of!(SrxVirtualViewport128, scroll_y_px) == 520);
    assert!(size_of::<SrxArrU32_128>() == 512);
    assert!(size_of::<SrxArrU8_128>() == 128);
    assert!(size_of::<SrxSafetyCapsuleState>() == 12);
    assert!(offset_of!(SrxSafetyCapsuleState, border_lut_idx) == 10);
    assert!(size_of::<SrxTvSafeRect>() == 16);
    assert!(size_of::<SrxEditorPaintStats>() == 16);
    assert!(offset_of!(SrxEditorPaintStats, ime_underline_emitted) == 12);
    assert!(size_of::<SrxCodeEditor128>() == 688);
    assert!(offset_of!(SrxCodeEditor128, buffer_rev) == 40);
    assert!(offset_of!(SrxCodeEditor128, line_lens) == 48);
    assert!(offset_of!(SrxCodeEditor128, is_complex) == 560);
    assert!(size_of::<SrxPointerCapturePod>() == 48);
    assert!(offset_of!(SrxPointerCapturePod, start_x) == 32);
    assert!(offset_of!(SrxPointerCapturePod, has_owner) == 40);
    assert!(offset_of!(SrxPointerCapturePod, pad2) == 47);
    assert!(size_of::<SrxPointerEndOut>() == 16);
    assert!(offset_of!(SrxPointerEndOut, had_owner) == 8);
    assert!(offset_of!(SrxPointerEndOut, pad5) == 15);
    assert!(size_of::<SrxSplitRatioPod>() == 16);
    assert!(offset_of!(SrxSplitRatioPod, has_preview) == 12);
    assert!(offset_of!(SrxSplitRatioPod, pad1) == 15);

    // wave3/pn_layout
    assert!(size_of::<SrxSplitRect>() == 16);
    assert!(size_of::<SrxSplitOut8>() == 132);
    assert!(offset_of!(SrxSplitOut8, width) == 68);
    assert!(size_of::<SrxHeightIndex128>() == 520);
    assert!(size_of::<SrxHeightOffset>() == 8);
    assert!(size_of::<SrxLineAtYResult>() == 12);
    assert!(size_of::<SrxLineRange>() == 8);
    assert!(size_of::<SrxUtf8Line256>() == 260);
    assert!(offset_of!(SrxUtf8Line256, len) == 256);
    assert!(size_of::<SrxUtf8Step>() == 12);
    assert!(size_of::<SrxOffsetResult>() == 8);
    assert!(size_of::<SrxWrapSpans32>() == 260);
    assert!(offset_of!(SrxWrapSpans32, ends) == 132);

    // wave3/pn_render
    assert!(size_of::<SrxDeadlineResult>() == 16);
    assert!(offset_of!(SrxDeadlineResult, deadline_us) == 8);
    assert!(size_of::<SrxFramePacerState>() == 16);
    assert!(offset_of!(SrxFramePacerState, last_present_us) == 8);
    assert!(size_of::<SrxWebGpuFailoverState>() == 32);
    assert!(offset_of!(SrxWebGpuFailoverState, last_failover_ms) == 16);
    assert!(offset_of!(SrxWebGpuFailoverState, session_intact) == 24);
    assert!(offset_of!(SrxWebGpuFailoverState, over_budget) == 25);
    assert!(size_of::<SrxTileCache32>() == 424);
    assert!(offset_of!(SrxTileCache32, hashes) == 40);
    assert!(offset_of!(SrxTileCache32, sizes) == 296);

    // wave3/pn_platform
    assert!(size_of::<SrxArrU64_16>() == 128);
    assert!(size_of::<SrxClipBuf256>() == 260);
    assert!(size_of::<SrxClipTextResult>() == 264);
    assert!(offset_of!(SrxClipTextResult, out) == 4);
    assert!(size_of::<SrxKeyChordPod>() == 8);
    assert!(size_of::<SrxKeymapTable32>() == 228);
    assert!(offset_of!(SrxKeymapTable32, key_codes) == 36);
    assert!(offset_of!(SrxKeymapTable32, mods) == 164);
    assert!(offset_of!(SrxKeymapTable32, actions) == 196);
    assert!(size_of::<SrxHostCapsPod>() == 4);
    assert!(size_of::<SrxRecoveryStepOut>() == 24);
    assert!(offset_of!(SrxRecoveryStepOut, wal_flushes) == 16);
    assert!(size_of::<SrxGpuRecovery16>() == 152);
    assert!(offset_of!(SrxGpuRecovery16, wal_flushes) == 8);
    assert!(offset_of!(SrxGpuRecovery16, timestamps) == 24);
    assert!(size_of::<SrxShmPayload64>() == 68);
    assert!(size_of::<SrxShmFrameHeader>() == 32);
    assert!(offset_of!(SrxShmFrameHeader, generation) == 8);
    assert!(offset_of!(SrxShmFrameHeader, fnv1a64) == 24);
    assert!(size_of::<SrxShmReaderState>() == 40);
    assert!(offset_of!(SrxShmReaderState, dropped_stale_frames) == 24);
    assert!(offset_of!(SrxShmReaderState, attempt) == 32);

    // wave3/pn_diff
    assert!(size_of::<SrxPixelDiffAcc>() == 72);
    assert!(offset_of!(SrxPixelDiffAcc, width) == 32);
    assert!(offset_of!(SrxPixelDiffAcc, max_channel_delta) == 64);
    assert!(offset_of!(SrxPixelDiffAcc, max_delta_obs) == 65);
    assert!(size_of::<SrxPixelDiffReportPod>() == 72);
    assert!(offset_of!(SrxPixelDiffReportPod, bbox_x) == 48);
    assert!(offset_of!(SrxPixelDiffReportPod, max_channel_delta_observed) == 64);
    assert!(offset_of!(SrxPixelDiffReportPod, has_bbox) == 65);
    assert!(offset_of!(SrxPixelDiffReportPod, passed) == 66);
    assert!(size_of::<SrxPpmBuf256>() == 260);
    assert!(offset_of!(SrxPpmBuf256, bytes) == 4);
    assert!(size_of::<SrxPpmHeaderOut>() == 40);
    assert!(offset_of!(SrxPpmHeaderOut, status) == 32);
    assert!(size_of::<SrxTokenParseOut>() == 12);
    assert!(offset_of!(SrxTokenParseOut, ok) == 8);
    assert!(size_of::<SrxSwatchColorsPod>() == 24);
    assert!(offset_of!(SrxSwatchColorsPod, accent) == 20);
    assert!(size_of::<SrxSafetyCardColorsPod>() == 12);
    assert!(offset_of!(SrxSafetyCardColorsPod, border) == 8);
    assert!(size_of::<SrxSwatchRectOp>() == 24);
    assert!(offset_of!(SrxSwatchRectOp, radius_px) == 20);
    assert!(offset_of!(SrxSwatchRectOp, band) == 22);
    assert!(offset_of!(SrxSwatchRectOp, valid) == 23);

    // wave3/pn_web
    assert!(size_of::<SrxCameraGuard32>() == 280);
    assert!(offset_of!(SrxCameraGuard32, stopped_tracks) == 8);
    assert!(offset_of!(SrxCameraGuard32, explicit_user_click) == 16);
    assert!(offset_of!(SrxCameraGuard32, tracks) == 24);
    assert!(size_of::<SrxDomBridge256>() == 296);
    assert!(offset_of!(SrxDomBridge256, caret_x_px) == 4);
    assert!(offset_of!(SrxDomBridge256, aria_seq) == 24);
    assert!(offset_of!(SrxDomBridge256, buf) == 40);
    assert!(size_of::<SrxFindStats>() == 16);
    assert!(offset_of!(SrxFindStats, found) == 12);

    // wave3/pn_sbc
    assert!(size_of::<SrxC8Palette256>() == 1028);
    assert!(offset_of!(SrxC8Palette256, entries) == 4);
    assert!(size_of::<SrxRgb8Pod>() == 4);
    assert!(size_of::<SrxPaletteSlotOut>() == 2);
    assert!(size_of::<SrxG14SamplePod>() == 32);
    assert!(offset_of!(SrxG14SamplePod, busy_write_rejects) == 24);
    assert!(size_of::<SrxG14VerdictPod>() == 5);
    assert!(size_of::<SrxSbcSwapState>() == 12);
    assert!(offset_of!(SrxSbcSwapState, slot1_busy) == 10);
    assert!(size_of::<SrxDirtyGrid64>() == 1168);
    assert!(offset_of!(SrxDirtyGrid64, cur_dirty) == 1040);
    assert!(offset_of!(SrxDirtyGrid64, prev_dirty) == 1104);
    assert!(size_of::<SrxGridDamageRect>() == 20);
    assert!(offset_of!(SrxGridDamageRect, valid) == 16);
    assert!(size_of::<SrxFocusRing8>() == 40);
    assert!(offset_of!(SrxFocusRing8, panes) == 8);
    assert!(size_of::<SrxAnsiBuf64>() == 68);
    assert!(size_of::<SrxAnsiKeyList32>() == 164);
    assert!(offset_of!(SrxAnsiKeyList32, kinds) == 132);

    // wave3/pn_shell
    assert!(size_of::<SrxGateSuiteState>() == 16);
    assert!(size_of::<SrxGateSuiteVerdict>() == 16);
    assert!(offset_of!(SrxGateSuiteVerdict, all_passed) == 14);
    assert!(size_of::<SrxModalBoundsPod>() == 16);
    assert!(size_of::<SrxShellModalState>() == 20);
    assert!(offset_of!(SrxShellModalState, pairing_pending) == 17);
    assert!(size_of::<SrxDtnSpoolHudPod>() == 20);
    assert!(offset_of!(SrxDtnSpoolHudPod, transport) == 16);
    assert!(size_of::<SrxPostureState>() == 24);
    assert!(offset_of!(SrxPostureState, radio_active) == 21);
    assert!(size_of::<SrxPostureBadgeFlags>() == 4);
    assert!(size_of::<SrxPaneRectPod>() == 20);
    assert!(offset_of!(SrxPaneRectPod, visible) == 16);
    assert!(size_of::<SrxWorkbenchState>() == 40);
    assert!(offset_of!(SrxWorkbenchState, ime_preedit) == 32);
    assert!(size_of::<SrxFrameStepOut>() == 24);
    assert!(offset_of!(SrxFrameStepOut, painted) == 20);
    assert!(size_of::<SrxSettleOut>() == 24);
    assert!(offset_of!(SrxSettleOut, frames_painted) == 0);
    assert!(offset_of!(SrxSettleOut, buffer_rev) == 8);
    assert!(offset_of!(SrxSettleOut, ticks_executed) == 16);
    assert!(offset_of!(SrxSettleOut, settled) == 20);
    assert!(size_of::<SrxVramHeadroomPod>() == 24);
    assert!(offset_of!(SrxVramHeadroomPod, has_budget) == 0);
    assert!(offset_of!(SrxVramHeadroomPod, has_usage) == 1);
    assert!(offset_of!(SrxVramHeadroomPod, budget_bytes) == 8);
    assert!(offset_of!(SrxVramHeadroomPod, usage_bytes) == 16);
};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxClipBuf256 {
    pub len: u32,
    pub bytes: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxClipTextResult {
    pub status: u8,
    pub out: SrxClipBuf256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxKeyChordPod {
    pub key_code: u32,
    pub ctrl: u8,
    pub alt: u8,
    pub shift: u8,
    pub meta: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxKeymapTable32 {
    pub count: u32,
    pub contexts: SrxArrU8_32,
    pub key_codes: SrxArrU32_32,
    pub mods: SrxArrU8_32,
    pub actions: SrxArrU8_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHostCapsPod {
    pub has_display: u8,
    pub has_tty: u8,
    pub software_fallback_ok: u8,
    pub is_windows: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRecoveryStepOut {
    pub outcome: u8,
    pub active_backend: u8,
    pub exit_code: i32,
    pub recent_resets: u32,
    pub wal_flushes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGpuRecovery16 {
    pub active_backend: u8,
    pub wal_flushes: u64,
    pub reset_count: u32,
    pub timestamps: SrxArrU64_16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmPayload64 {
    pub len: u32,
    pub bytes: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmFrameHeader {
    pub magic: u32,
    pub version: u16,
    pub generation: u64,
    pub cols: u16,
    pub rows: u16,
    pub payload_len: u32,
    pub fnv1a64: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmReaderState {
    pub has_good: u8,
    pub last_generation: u64,
    pub last_fnv1a64: u64,
    pub dropped_stale_frames: u64,
    pub attempt: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPixelDiffAcc {
    pub diff_pixels: u64,
    pub sum_delta: u64,
    pub left_fnv1a64: u64,
    pub right_fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub max_diff_ratio_ppm: u32,
    pub idx: u32,
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
    pub max_channel_delta: u8,
    pub max_delta_obs: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFgIouAcc {
    pub fg_left_pixels: u64,
    pub fg_right_pixels: u64,
    pub fg_intersection: u64,
    pub fg_union: u64,
    pub bg_r: u8,
    pub bg_g: u8,
    pub bg_b: u8,
    pub bg_a: u8,
    pub max_channel_delta: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFgIouReportPod {
    pub fg_left_pixels: u64,
    pub fg_right_pixels: u64,
    pub fg_intersection: u64,
    pub fg_union: u64,
    pub fg_iou_ppm: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPixelDiffReportPod {
    pub total_pixels: u64,
    pub diff_pixels: u64,
    pub left_fnv1a64: u64,
    pub right_fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub diff_ratio_ppm: u32,
    pub mean_abs_delta_x100: u32,
    pub bbox_x: i32,
    pub bbox_y: i32,
    pub bbox_w: u32,
    pub bbox_h: u32,
    pub max_channel_delta_observed: u8,
    pub has_bbox: u8,
    pub passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPpmBuf256 {
    pub len: u32,
    pub bytes: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPpmHeaderOut {
    pub fnv1a64: u64,
    pub width: u32,
    pub height: u32,
    pub maxval: u32,
    pub data_offset: u32,
    pub expected_payload: u32,
    pub actual_payload: u32,
    pub status: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTokenParseOut {
    pub next_pos: u32,
    pub value: u32,
    pub ok: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSwatchColorsPod {
    pub bg_canvas: u32,
    pub bg_recessed: u32,
    pub fg_primary: u32,
    pub fg_muted: u32,
    pub border: u32,
    pub accent: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSafetyCardColorsPod {
    pub bg: u32,
    pub fg: u32,
    pub border: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSwatchRectOp {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub color_argb: u32,
    pub radius_px: u16,
    pub band: u8,
    pub valid: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxC8Palette256 {
    pub len: u32,
    pub entries: SrxArrU32_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRgb8Pod {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub pad: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaletteSlotOut {
    pub slot: u8,
    pub status: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxG14SamplePod {
    pub idle_rss_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub dormant_cpu_millipct: u32,
    pub idle_timers: u32,
    pub busy_write_rejects: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxG14VerdictPod {
    pub within_probe_rss_target: u8,
    pub within_dormant_cpu_target: u8,
    pub within_1080p_cap: u8,
    pub stop_loss_triggered: u8,
    pub passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSbcSwapState {
    pub frames_presented: u32,
    pub busy_write_rejects: u32,
    pub front_slot: u8,
    pub slot0_busy: u8,
    pub slot1_busy: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGateSuiteState {
    pub recorded_mask: u32,
    pub passed_mask: u32,
    pub hard_fail_mask: u32,
    pub total_gates: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGateSuiteVerdict {
    pub total_gates: u32,
    pub passed_count: u32,
    pub failed_count: u32,
    pub tier0_pass: u8,
    pub hard_fail_breached: u8,
    pub all_passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxModalBoundsPod {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShellModalState {
    pub width: u32,
    pub height: u32,
    pub active_safety_mask: u8,
    pub palette_open: u8,
    pub lane_b_active: u8,
    pub lane_b_hazards_stripped: u8,
    pub optical_active: u8,
    pub optical_frames: u8,
    pub optical_sig_verified: u8,
    pub optical_airgap_enforced: u8,
    pub receipt_pending: u8,
    pub pairing_pending: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDtnSpoolHudPod {
    pub queued_bundles: u32,
    pub control_bundles: u32,
    pub bulk_bundles: u32,
    pub tombstones: u32,
    pub transport: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPostureState {
    pub dtn: SrxDtnSpoolHudPod,
    pub egress_state: u8,
    pub radio_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPostureBadgeFlags {
    pub show_airgap: u8,
    pub show_proximity: u8,
    pub show_dtn_hud: u8,
    pub pairing_allowed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaneRectPod {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub visible: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWorkbenchState {
    pub buffer_rev: u64,
    pub frames_painted: u64,
    pub width: u32,
    pub height: u32,
    pub workspace: u8,
    pub focused: u8,
    pub dirty_rail: u8,
    pub dirty_editor: u8,
    pub dirty_diff: u8,
    pub dirty_term: u8,
    pub chrome_dirty: u8,
    pub overlay_dirty: u8,
    pub ime_preedit: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameStepOut {
    pub buffer_rev: u64,
    pub dirty_panes: u32,
    pub untouched_panes: u32,
    pub visible_panes: u32,
    pub painted: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSettleOut {
    pub frames_painted: u64,
    pub buffer_rev: u64,
    pub ticks_executed: u32,
    pub settled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDirtyGrid64 {
    pub origin_x: u32,
    pub origin_y: u32,
    pub cols: u32,
    pub rows: u32,
    pub cur_x0: SrxArrU32_64,
    pub cur_x1: SrxArrU32_64,
    pub prev_x0: SrxArrU32_64,
    pub prev_x1: SrxArrU32_64,
    pub cur_dirty: SrxArrU8_64,
    pub prev_dirty: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGridDamageRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub valid: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFocusRing8 {
    pub len: u32,
    pub index: u32,
    pub panes: SrxArrU32_8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxAnsiBuf64 {
    pub len: u32,
    pub bytes: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxAnsiKeyList32 {
    pub len: u32,
    pub codes: SrxArrU32_32,
    pub kinds: SrxArrU8_32,
}

#[cfg(feature = "link-wave3")]
#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_seam
    fn sn_arena__frame_slab_new(arena_id: u32) -> SrxFrameSlab4096;
    fn sn_arena__frame_slab_remaining(a: *const SrxFrameSlab4096) -> u32;
    fn sn_arena__frame_slab_alloc_zeroed(
        a: *mut SrxFrameSlab4096,
        len: u32,
    ) -> SrxResFrameSliceArenaErr;
    fn sn_arena__frame_slab_write_u8(
        a: *mut SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
        val: u8,
    ) -> SrxResU32ArenaErr;
    fn sn_arena__frame_slab_read_u8(
        a: *const SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
    ) -> SrxResU8ArenaErr;
    fn sn_arena__frame_slab_reset(a: *mut SrxFrameSlab4096);

    fn sn_epoch__observer_table_new(workspace: u32) -> SrxObserverTable64;
    fn sn_epoch__observer_register(
        t: *mut SrxObserverTable64,
        pane: u32,
    ) -> SrxResHandleU64EpochErr;
    fn sn_epoch__observer_is_live(t: *const SrxObserverTable64, h: u64) -> u8;
    fn sn_epoch__observer_invalidate_pane(t: *mut SrxObserverTable64, pane: u32) -> u32;
    fn sn_epoch__observer_morph_workspace(t: *mut SrxObserverTable64, next_workspace: u32) -> u32;

    fn sn_intent__intent_ring_new() -> SrxIntentRing256;
    fn sn_intent__intent_ring_len(q: *const SrxIntentRing256) -> u32;
    fn sn_intent__intent_ring_push(
        q: *mut SrxIntentRing256,
        op_tag: u32,
        payload: u32,
    ) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_begin_drain(q: *mut SrxIntentRing256) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_pop(q: *mut SrxIntentRing256) -> SrxResIntentItemIntentErr;
    fn sn_intent__intent_ring_finish_drain(q: *mut SrxIntentRing256) -> u32;

    fn sn_seam_g11_ring_fifo_verify() -> u32;
    fn sn_seam_slab_rw_verify() -> u32;
    fn sn_seam_w4_morph_50_verify() -> u32;

    // wave3/pn_core
    fn sn_overlay__overlay_stack_new() -> SrxOverlayStack32;
    fn sn_overlay__overlay_push(
        s: *mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: u8,
    ) -> SrxResU32OverlayErr;
    #[allow(clippy::too_many_arguments)]
    fn sn_overlay__overlay_push_rect(
        s: *mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: u8,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
    ) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_mount_generation(s: *const SrxOverlayStack32, id: u64) -> u64;
    fn sn_overlay__overlay_dismiss(s: *mut SrxOverlayStack32, id: u64) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_resolve_safety_modal(
        s: *mut SrxOverlayStack32,
        id: u64,
    ) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_pop_protected(s: *mut SrxOverlayStack32) -> SrxResU64OverlayErr;
    fn sn_overlay__overlay_set_minimized(s: *mut SrxOverlayStack32, id: u64, minimized: u8) -> u8;
    fn sn_overlay__overlay_is_minimized(s: *const SrxOverlayStack32, id: u64) -> u8;
    fn sn_overlay__overlay_restore_minimized_safety_modal(
        s: *mut SrxOverlayStack32,
    ) -> SrxResU64OverlayErr;
    fn sn_overlay__overlay_is_webview_occluded(s: *const SrxOverlayStack32) -> u8;
    fn sn_overlay__overlay_active_focus_owner(s: *const SrxOverlayStack32) -> SrxResU64OverlayErr;

    fn sn_signals__signal_graph_new() -> SrxSignalGraph64;
    fn sn_signals__signal_live_for_owner(g: *const SrxSignalGraph64, owner: u32) -> u32;
    fn sn_signals__signal_create(
        g: *mut SrxSignalGraph64,
        owner: u32,
        initial: u64,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_get(g: *const SrxSignalGraph64, id: u32) -> SrxResU64SignalErr;
    fn sn_signals__signal_add_dep(
        g: *mut SrxSignalGraph64,
        derived: u32,
        dep: u32,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_set(g: *mut SrxSignalGraph64, id: u32, value: u64) -> SrxResU64SignalErr;
    fn sn_signals__signal_dispose_owner(g: *mut SrxSignalGraph64, owner: u32) -> u32;

    fn sn_tv__tv_grid_new(cols: u8, rows: u8) -> SrxResTvGrid16TvErr;
    fn sn_tv__tv_grid_add_tile(
        g: *mut SrxTvGrid16,
        id: u32,
        col: u8,
        row: u8,
        col_span: u8,
        row_span: u8,
    ) -> SrxResU32TvErr;
    fn sn_tv__tv_grid_neighbor_idx(g: *const SrxTvGrid16, from_idx: u32, dir: u32) -> u32;
    fn sn_tv__tv_grid_scc_count(g: *const SrxTvGrid16) -> u32;
    fn sn_tv__tv_grid_is_strongly_connected(g: *const SrxTvGrid16) -> u8;
    fn sn_tv__tv_grid_update_offline(g: *mut SrxTvGrid16, offline_secs: u64) -> u32;

    fn sn_core_g12_signals_verify() -> u32;
    fn sn_core_inv_gui_08_overlay_verify() -> u32;
    fn sn_core_ver_surf_50_tv_scc_verify() -> u32;
    fn sn_core_fidelity_verify() -> u32;
    fn sn_core_text_fold_verify() -> u32;
    fn sn_core_a11y_guard_verify() -> u32;
    fn sn_a11y_guard__validate_local_edit(g: *const SrxLocalEditGuardPod) -> u8;
    fn sn_text_fold__text_fold_is_combining(code: u32) -> u8;
    fn sn_text_fold__text_fold_scalar(code: u32) -> SrxTextFoldOut;

    fn sn_fidelity__fidelity_clamp_refresh_mhz(raw_mhz: u32) -> u32;
    fn sn_fidelity__fidelity_theme_scrim_min_bps(theme_index: u8) -> u16;
    fn sn_fidelity__fidelity_engine_new(
        snap: SrxFidelitySnapshotPod,
        now_ms: u64,
    ) -> SrxFidelityPolicyState;
    fn sn_fidelity__fidelity_set_mode(
        st: *mut SrxFidelityPolicyState,
        mode: u8,
        pinned_tier: u8,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_apply_pressure(
        st: *mut SrxFidelityPolicyState,
        ev: SrxFidelityPressurePod,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_record_frame(
        st: *mut SrxFidelityPolicyState,
        frame_us: u64,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_state(st: *const SrxFidelityPolicyState) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_classify_vram_pressure(vram: SrxVramHeadroomPod) -> u8;
    fn sn_fidelity__fidelity_apply_vram_to_state(
        state: SrxFidelityStateOut,
        vram: SrxVramHeadroomPod,
    ) -> SrxFidelityStateOut;

    // wave3/pn_widgets
    fn sn_diff__diff_sigil(kind: u8) -> u8;
    fn sn_diff__diff_new() -> SrxUnifiedDiff64;
    fn sn_diff__diff_push_line(d: *mut SrxUnifiedDiff64, kind: u8) -> u8;
    fn sn_diff__diff_summary(d: *const SrxUnifiedDiff64) -> SrxDiffSummary;

    fn sn_palette__palette_new(max_visible: u32) -> SrxPalette32;
    fn sn_palette__palette_push_empty_item(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_append_label_byte(p: *mut SrxPalette32, item_idx: u32, b: u8) -> u8;
    fn sn_palette__palette_score_item(
        p: *const SrxPalette32,
        item_idx: u32,
        query: SrxArrU8_16,
        qlen: u32,
    ) -> SrxPaletteMatch;
    fn sn_palette__palette_filter(p: *mut SrxPalette32, query: SrxArrU8_16, qlen: u32) -> u32;
    fn sn_palette__palette_move_down(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_move_up(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_selected_item(p: *const SrxPalette32) -> u32;

    fn sn_viewport__viewport_new(viewport_h_px: u32) -> SrxVirtualViewport128;
    fn sn_viewport__viewport_push_line(v: *mut SrxVirtualViewport128, height_px: u32) -> u8;
    fn sn_viewport__viewport_total_height(v: *const SrxVirtualViewport128) -> u32;
    fn sn_viewport__viewport_max_scroll(v: *const SrxVirtualViewport128) -> u32;
    fn sn_viewport__viewport_scroll_by(v: *mut SrxVirtualViewport128, delta_px: i32) -> u32;
    fn sn_viewport__viewport_ensure_line_visible(
        v: *mut SrxVirtualViewport128,
        line_idx: u32,
    ) -> u32;
    fn sn_viewport__viewport_visible_range(v: *const SrxVirtualViewport128) -> SrxVisibleRange;
    fn sn_viewport__viewport_scrollbar_thumb(
        v: *const SrxVirtualViewport128,
        bx: i32,
        by: i32,
        bw: u32,
        bh: u32,
    ) -> SrxThumbRect;

    fn sn_editor__editor_new(viewport_h_px: u32, line_height_px: u32) -> SrxCodeEditor128;
    fn sn_editor__editor_push_line(e: *mut SrxCodeEditor128, byte_len: u32, complex: u8) -> u8;
    fn sn_editor__editor_total_height(e: *const SrxCodeEditor128) -> u32;
    fn sn_editor__editor_max_scroll(e: *const SrxCodeEditor128) -> u32;
    fn sn_editor__editor_scroll_by(e: *mut SrxCodeEditor128, delta_px: i32) -> u32;
    fn sn_editor__editor_set_caret(e: *mut SrxCodeEditor128, line: u32, col: u32) -> u8;
    fn sn_editor__editor_set_selection(
        e: *mut SrxCodeEditor128,
        has_sel: u8,
        line: u32,
        col: u32,
    ) -> u8;
    fn sn_editor__editor_set_ime_preedit(e: *mut SrxCodeEditor128, active: u8) -> u8;
    fn sn_editor__editor_record_edit(e: *mut SrxCodeEditor128) -> u64;
    fn sn_editor__editor_paint_stats(e: *const SrxCodeEditor128) -> SrxEditorPaintStats;

    fn sn_safety__safety_risk_tag_len(risk_tier: u32) -> u32;
    fn sn_safety__safety_card_new(risk_tier: u32, cvd_safe: u8) -> SrxSafetyCapsuleState;
    fn sn_safety__safety_toggle_minimize(c: *mut SrxSafetyCapsuleState) -> u8;
    fn sn_safety__safety_handle_escape_blocked(c: *mut SrxSafetyCapsuleState) -> u8;
    fn sn_safety__tv_safe_inset(vx: i32, vy: i32, vw: u32, vh: u32) -> SrxTvSafeRect;
    #[allow(clippy::too_many_arguments)]
    fn sn_safety__tv_tile_rect(
        safe: SrxTvSafeRect,
        cols: u32,
        rows: u32,
        col: u32,
        row: u32,
        col_span: u32,
        row_span: u32,
        shift_dx: i32,
        shift_dy: i32,
    ) -> SrxTvSafeRect;

    fn sn_widgets_viewport_verify() -> u32;
    fn sn_widgets_diff_verify() -> u32;
    fn sn_widgets_palette_verify() -> u32;
    fn sn_widgets_safety_wallboard_verify() -> u32;
    fn sn_widgets_editor_verify() -> u32;
    fn sn_widgets_action_list_verify() -> u32;
    fn sn_widgets_focus_verify() -> u32;
    fn sn_focus__focus_ring_visible(
        profile: u8,
        is_high_contrast: u8,
        modality: u8,
        is_editable_text: u8,
        trigger_modality: u8,
    ) -> u8;
    fn sn_widgets_input_verify() -> u32;
    fn sn_input__pointer_capture_new() -> SrxPointerCapturePod;
    fn sn_input__pointer_capture_begin(
        c: *mut SrxPointerCapturePod,
        owner_id: u64,
        button: u8,
        x: i32,
        y: i32,
    ) -> u8;
    fn sn_input__pointer_capture_update_move(c: *mut SrxPointerCapturePod, x: i32, y: i32) -> u8;
    fn sn_input__pointer_capture_end(c: *mut SrxPointerCapturePod) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_cancel(c: *mut SrxPointerCapturePod) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_on_safety_modal_mounted(
        c: *mut SrxPointerCapturePod,
        mount_ms: u64,
    ) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_on_safety_modal_closed(c: *mut SrxPointerCapturePod) -> u8;
    fn sn_input__pointer_capture_allow_modal_confirm(
        c: *mut SrxPointerCapturePod,
        input: u8,
        now_ms: u64,
    ) -> u8;
    fn sn_input__esc_precedence_resolve(
        has_unminimized_safety_modal: u8,
        focus_inside_safety_modal: u8,
        ime_preedit_active: u8,
        transient_popover_open: u8,
        filter_or_selection_active: u8,
        has_dismissible_overlay: u8,
    ) -> u8;
    fn sn_widgets_split_ratio_verify() -> u32;
    fn sn_split_ratio__split_clamp_ratio_bp(ratio_bp: u32) -> u32;
    fn sn_split_ratio__split_ratio_new(
        direction: u8,
        ratio_bp: u32,
        gap_px: u32,
    ) -> SrxSplitRatioPod;
    fn sn_split_ratio__split_ratio_effective_bp(k: *const SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_set_preview(k: *mut SrxSplitRatioPod, ratio_bp: u32) -> u32;
    fn sn_split_ratio__split_ratio_commit_preview(k: *mut SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_revert_preview(k: *mut SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_nudge_bp(k: *mut SrxSplitRatioPod, delta_bp: i32) -> u32;

    fn sn_action_list__action_list_new() -> SrxActionList32;
    fn sn_action_list__action_list_push_item(list: *mut SrxActionList32, disabled: u8) -> u32;
    fn sn_action_list__action_list_append_label_byte(
        list: *mut SrxActionList32,
        idx: u32,
        byte: u8,
    ) -> u8;
    fn sn_action_list__action_list_append_detail_byte(
        list: *mut SrxActionList32,
        idx: u32,
        byte: u8,
    ) -> u8;
    fn sn_action_list__action_list_move_next(list: *mut SrxActionList32) -> u32;
    fn sn_action_list__action_list_move_prev(list: *mut SrxActionList32) -> u32;
    fn sn_action_list__action_list_filter(
        list: *const SrxActionList32,
        query: SrxArrU8_16,
        query_len: u32,
    ) -> SrxActionFilterOut32;

    // wave3/pn_layout
    fn sn_flex__split_pane_rects_8(
        container: SrxSplitRect,
        is_col: u8,
        weights: SrxArrU32_8,
        count: u32,
        gap_px: u32,
    ) -> SrxSplitOut8;

    fn sn_heights__height_index_new() -> SrxHeightIndex128;
    fn sn_heights__height_index_push(idx: *mut SrxHeightIndex128, height_px: u32) -> u8;
    fn sn_heights__height_index_total(idx: *const SrxHeightIndex128) -> u32;
    fn sn_heights__height_index_y_of_line(
        idx: *const SrxHeightIndex128,
        line: u32,
    ) -> SrxHeightOffset;
    fn sn_heights__height_index_line_at_y(
        idx: *const SrxHeightIndex128,
        y_px: u32,
    ) -> SrxLineAtYResult;
    fn sn_heights__height_index_visible_range(
        idx: *const SrxHeightIndex128,
        scroll_y_px: u32,
        viewport_h_px: u32,
    ) -> SrxLineRange;

    fn sn_text__line_new() -> SrxUtf8Line256;
    fn sn_text__line_push_byte(l: *mut SrxUtf8Line256, b: u8) -> u8;
    fn sn_text__decode_utf8_at(l: *const SrxUtf8Line256, byte_idx: u32) -> SrxUtf8Step;
    fn sn_text__byte_to_char_offset(l: *const SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult;
    fn sn_text__char_to_byte_offset(l: *const SrxUtf8Line256, char_off: u32) -> SrxOffsetResult;
    fn sn_text__byte_to_utf16_offset(l: *const SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult;
    fn sn_text__utf16_to_byte_offset(l: *const SrxUtf8Line256, u16_off: u32) -> SrxOffsetResult;
    fn sn_text__display_cell_width(code: u32) -> u32;
    fn sn_text__classify_line(l: *const SrxUtf8Line256) -> u32;
    fn sn_text__wrap_line_cells(l: *const SrxUtf8Line256, max_cols: u32) -> SrxWrapSpans32;

    fn sn_layout_ver_surf_36_text_verify() -> u32;
    fn sn_layout_ver_surf_36_heights_verify() -> u32;
    fn sn_layout_g12_flex_split_verify() -> u32;

    // wave3/pn_render
    fn sn_pacer__pacer_new(mode: u8) -> SrxFramePacerState;
    fn sn_pacer__pacer_set_mode(p: *mut SrxFramePacerState, mode: u8) -> u8;
    fn sn_pacer__pacer_interval_us(mode: u8) -> u64;
    fn sn_pacer__pacer_next_deadline_us(
        p: *const SrxFramePacerState,
        now_us: u64,
        dirty: u8,
    ) -> SrxDeadlineResult;
    fn sn_pacer__pacer_record_present(p: *mut SrxFramePacerState, now_us: u64) -> u64;
    fn sn_pacer__pacer_idle_timers(p: *const SrxFramePacerState) -> u32;
    fn sn_pacer__pacer_clamp_refresh_mhz(raw_mhz: u32) -> u32;
    fn sn_pacer__pacer_native_new(mode: u8, refresh_mhz: u32) -> SrxNativeFramePacerState;
    fn sn_pacer__pacer_native_set_mode(
        p: *mut SrxNativeFramePacerState,
        mode: u8,
        refresh_mhz: u32,
    ) -> u8;
    fn sn_pacer__pacer_native_interval_ns(mode: u8, refresh_mhz: u32) -> u64;
    fn sn_pacer__pacer_native_next_deadline_ns(
        p: *const SrxNativeFramePacerState,
        now_ns: u64,
        dirty: u8,
    ) -> SrxNativeDeadlineResult;
    fn sn_pacer__pacer_native_record_present_ns(
        p: *mut SrxNativeFramePacerState,
        now_ns: u64,
    ) -> u64;
    fn sn_pacer__pacer_native_idle_timers(p: *const SrxNativeFramePacerState) -> u32;

    fn sn_failover__failover_new() -> SrxWebGpuFailoverState;
    fn sn_failover__failover_on_no_navigator_gpu(st: *mut SrxWebGpuFailoverState) -> u8;
    fn sn_failover__failover_force_canvas2d(st: *mut SrxWebGpuFailoverState) -> u8;
    fn sn_failover__failover_on_device_lost(
        st: *mut SrxWebGpuFailoverState,
        reinit_or_failover_ms: u64,
    ) -> u8;

    fn sn_cache__tile_cache_new(max_tiles: u32, max_bytes: u32) -> SrxTileCache32;
    fn sn_cache__tile_cache_insert(c: *mut SrxTileCache32, tile_hash: u64, byte_size: u32) -> u8;
    fn sn_cache__tile_cache_get(c: *mut SrxTileCache32, tile_hash: u64) -> u8;

    fn sn_render_pacer_verify() -> u32;
    fn sn_render_native_pacer_verify() -> u32;
    fn sn_render_failover_verify() -> u32;
    fn sn_render_tile_cache_verify() -> u32;

    // wave3/pn_platform
    fn sn_clipboard__clip_buf_new() -> SrxClipBuf256;
    fn sn_clipboard__clip_buf_push(b: *mut SrxClipBuf256, byte: u8) -> u8;
    fn sn_clipboard__clip_quarantine_text(raw: *const SrxClipBuf256) -> SrxClipTextResult;
    fn sn_clipboard__clip_quarantine_image_magic(
        mime_kind: u8,
        header16: SrxArrU8_16,
        byte_len: u32,
    ) -> u8;

    fn sn_keymap__keymap_new() -> SrxKeymapTable32;
    fn sn_keymap__keymap_bind(
        km: *mut SrxKeymapTable32,
        context: u8,
        chord: SrxKeyChordPod,
        action: u8,
    ) -> u8;
    fn sn_keymap__keymap_with_defaults() -> SrxKeymapTable32;
    fn sn_keymap__keymap_resolve(
        km: *const SrxKeymapTable32,
        context: u8,
        chord: SrxKeyChordPod,
    ) -> u8;

    fn sn_recovery__recovery_new(initial_backend: u8) -> SrxGpuRecovery16;
    fn sn_recovery__recovery_on_device_lost(
        r: *mut SrxGpuRecovery16,
        now_ms: u64,
        caps: SrxHostCapsPod,
    ) -> SrxRecoveryStepOut;

    fn sn_shm__shm_payload_new() -> SrxShmPayload64;
    fn sn_shm__shm_payload_push(p: *mut SrxShmPayload64, byte: u8) -> u8;
    fn sn_shm__shm_viewport_fnv1a64(cols: u16, rows: u16, payload: *const SrxShmPayload64) -> u64;
    fn sn_shm__shm_reader_new() -> SrxShmReaderState;
    fn sn_shm__shm_reader_begin(st: *mut SrxShmReaderState) -> u32;
    fn sn_shm__shm_reader_step(
        st: *mut SrxShmReaderState,
        expected_mapping_bytes: u32,
        gen_before: u64,
        gen_after: u64,
        hdr: SrxShmFrameHeader,
        payload: *const SrxShmPayload64,
    ) -> u8;

    fn sn_platform_recovery_verify() -> u32;
    fn sn_platform_shm_verify() -> u32;
    fn sn_platform_clipboard_verify() -> u32;
    fn sn_platform_keymap_verify() -> u32;

    // wave3/pn_diff
    fn sn_pixeldiff__pixeldiff_check_dims(lw: u32, lh: u32, rw: u32, rh: u32) -> u8;
    fn sn_pixeldiff__pixeldiff_ppm_header_fnv1a64(width: u32, height: u32) -> u64;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_max_delta(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8;
    fn sn_pixeldiff__pixeldiff_init(
        width: u32,
        height: u32,
        max_channel_delta: u8,
        max_diff_ratio_ppm: u32,
    ) -> SrxPixelDiffAcc;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_step(
        acc: *mut SrxPixelDiffAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8;
    fn sn_pixeldiff__pixeldiff_finish(acc: *const SrxPixelDiffAcc) -> SrxPixelDiffReportPod;
    #[allow(clippy::too_many_arguments)]
    fn sn_pixeldiff__pixeldiff_heatmap_argb(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
        max_channel_delta: u8,
    ) -> u32;

    fn sn_ppm__ppm_buf_new() -> SrxPpmBuf256;
    fn sn_ppm__ppm_buf_push(b: *mut SrxPpmBuf256, byte: u8) -> u8;
    fn sn_ppm__ppm_parse_header_and_hash(
        buf: *const SrxPpmBuf256,
        total_bytes: u32,
    ) -> SrxPpmHeaderOut;
    fn sn_ppm__ppm_pixel_argb(
        buf: *const SrxPpmBuf256,
        data_offset: u32,
        width: u32,
        x: u32,
        y: u32,
    ) -> u32;

    fn sn_swatch__swatch_sheet_op(
        index: u32,
        colors: SrxSwatchColorsPod,
        low: SrxSafetyCardColorsPod,
        med: SrxSafetyCardColorsPod,
        high: SrxSafetyCardColorsPod,
        blocked: SrxSafetyCardColorsPod,
    ) -> SrxSwatchRectOp;

    fn sn_diff_pixeldiff_verify() -> u32;
    fn sn_diff_ppm_verify() -> u32;
    fn sn_diff_swatch_verify() -> u32;
    fn sn_diff_fg_iou_verify() -> u32;
    fn sn_fg_iou__fg_iou_init(bg_argb: u32, max_channel_delta: u8) -> SrxFgIouAcc;
    #[allow(clippy::too_many_arguments)]
    fn sn_fg_iou__fg_iou_step(
        acc: *mut SrxFgIouAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    );
    fn sn_fg_iou__fg_iou_finish(acc: *const SrxFgIouAcc) -> SrxFgIouReportPod;
    fn sn_fg_iou__fg_iou_passed(report: *const SrxFgIouReportPod, min_fg_iou_ppm: u32) -> u8;

    // wave3/pn_web
    fn sn_camera__camera_new() -> SrxCameraGuard32;
    fn sn_camera__camera_stop_all(g: *mut SrxCameraGuard32) -> u32;
    fn sn_camera__camera_request_track(
        g: *mut SrxCameraGuard32,
        track_id: u64,
        user_clicked: u8,
        permission_granted: u8,
    ) -> u32;
    fn sn_camera__camera_active_count(g: *const SrxCameraGuard32) -> u32;
    fn sn_camera__camera_stopped_total(g: *const SrxCameraGuard32) -> u64;

    fn sn_dom__dom_new() -> SrxDomBridge256;
    fn sn_dom__dom_set_focus(d: *mut SrxDomBridge256, focused: u8) -> u8;
    fn sn_dom__dom_set_preedit(d: *mut SrxDomBridge256, active: u8) -> u8;
    fn sn_dom__dom_sync_selection(
        d: *mut SrxDomBridge256,
        x_px: i32,
        y_px: i32,
        height_px: u32,
        u16_a: u32,
        u16_b: u32,
    ) -> u32;
    fn sn_dom__dom_announce_live(d: *mut SrxDomBridge256, msg_len: u32) -> u64;
    fn sn_dom__dom_buf_clear(d: *mut SrxDomBridge256);
    fn sn_dom__dom_buf_push(d: *mut SrxDomBridge256, byte: u8) -> u8;
    fn sn_dom__dom_find_needle(
        d: *const SrxDomBridge256,
        needle: SrxArrU8_32,
        nlen: u32,
        max_matches: u32,
    ) -> SrxFindStats;

    fn sn_security__security_validate_origin(cross_origin_isolated: u8, web_crypto: u8) -> u32;
    fn sn_security__security_validate_pairing(
        age_secs: u64,
        replayed: u8,
        rate_limited: u8,
        slug: SrxArrU8_64,
        slug_len: u32,
    ) -> u32;
    fn sn_security__security_validate_relay(
        url: SrxArrU8_128,
        url_len: u32,
        airgap_local: u8,
        origin_allowed: u8,
    ) -> u32;
    fn sn_security__security_validate_no_inline_style(html: SrxArrU8_256, html_len: u32) -> u8;
    fn sn_security__security_check_bundle_budget(
        gzip_bytes: u32,
        has_wgpu: u8,
        has_naga: u8,
        has_fonts: u8,
    ) -> u8;
    fn sn_security__security_check_tv_slope(rss_start: u64, rss_end: u64, elapsed_hours: u32)
    -> u8;

    fn sn_web_camera_verify() -> u32;
    fn sn_web_dom_verify() -> u32;
    fn sn_web_security_verify() -> u32;

    // wave3/pn_sbc
    fn sn_color__sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16;
    fn sn_color__sbc_unpack_rgb565(pixel: u16) -> SrxRgb8Pod;
    fn sn_color__c8_palette_new(bg_canvas_argb: u32) -> SrxC8Palette256;
    fn sn_color__c8_palette_has(p: *const SrxC8Palette256, index: u8) -> u8;
    fn sn_color__c8_palette_get(p: *const SrxC8Palette256, index: u8) -> u32;
    fn sn_color__c8_palette_push(p: *mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_exact(p: *const SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_or_insert(p: *mut SrxC8Palette256, argb: u32)
    -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_nearest(p: *const SrxC8Palette256, argb: u32) -> u8;

    fn sn_display__g14_evaluate_budget(sample: SrxG14SamplePod) -> SrxG14VerdictPod;
    fn sn_display__swap_state_new() -> SrxSbcSwapState;
    fn sn_display__swap_can_write(st: *const SrxSbcSwapState, slot: u8) -> u8;
    fn sn_display__swap_acquire_back(st: *const SrxSbcSwapState) -> u8;
    fn sn_display__swap_present(st: *mut SrxSbcSwapState, slot: u8) -> u8;
    fn sn_display__swap_release(st: *mut SrxSbcSwapState, slot: u8) -> u8;

    fn sn_grid__dirty_grid_new(
        origin_x: u32,
        origin_y: u32,
        cols: u32,
        rows: u32,
    ) -> SrxDirtyGrid64;
    fn sn_grid__dirty_grid_mark_span(
        g: *mut SrxDirtyGrid64,
        row: u32,
        col_start: u32,
        col_count: u32,
    ) -> u8;
    fn sn_grid__dirty_grid_mark_all(g: *mut SrxDirtyGrid64) -> u32;
    fn sn_grid__dirty_grid_dirty_row_count(g: *const SrxDirtyGrid64) -> u32;
    fn sn_grid__dirty_grid_has_pending_damage(g: *const SrxDirtyGrid64) -> u8;
    fn sn_grid__dirty_grid_row_damage(g: *const SrxDirtyGrid64, row: u32) -> SrxGridDamageRect;
    fn sn_grid__dirty_grid_commit_flush(g: *mut SrxDirtyGrid64) -> u32;

    fn sn_input__focus_ring_new() -> SrxFocusRing8;
    fn sn_input__focus_ring_push(r: *mut SrxFocusRing8, pane_id: u32) -> u8;
    fn sn_input__focus_ring_active(r: *const SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_next(r: *mut SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_prev(r: *mut SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_focus(r: *mut SrxFocusRing8, pane_id: u32) -> u8;
    fn sn_input__focus_ring_verify_scc(r: *const SrxFocusRing8) -> u8;
    fn sn_input__ansi_buf_new() -> SrxAnsiBuf64;
    fn sn_input__ansi_buf_push(b: *mut SrxAnsiBuf64, byte: u8) -> u8;
    fn sn_input__ansi_decode_keys(buf: *const SrxAnsiBuf64) -> SrxAnsiKeyList32;

    fn sn_sbc_color_verify() -> u32;
    fn sn_sbc_grid_verify() -> u32;
    fn sn_sbc_input_verify() -> u32;
    fn sn_sbc_display_verify() -> u32;

    // wave3/pn_shell
    fn sn_gates__gate_suite_new(total_gates: u32) -> SrxGateSuiteState;
    fn sn_gates__gate_suite_record(
        st: *mut SrxGateSuiteState,
        gate_idx: u32,
        passed: u8,
        is_hard_fail: u8,
    ) -> u8;
    fn sn_gates__gate_suite_verdict(st: *const SrxGateSuiteState) -> SrxGateSuiteVerdict;

    fn sn_modals__shell_modals_new(width: u32, height: u32) -> SrxShellModalState;
    fn sn_modals__shell_modal_safety_bounds(width: u32, height: u32) -> SrxModalBoundsPod;
    fn sn_modals__shell_modal_palette_bounds(width: u32, height: u32) -> SrxModalBoundsPod;
    fn sn_modals__shell_modals_is_safety_active(st: *const SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_clipboard_allowed(st: *const SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_open_optical(
        st: *mut SrxShellModalState,
        ws_non_empty: u8,
        head_non_empty: u8,
        frame_count: u8,
        sig_verified: u8,
        is_airgap_local: u8,
    ) -> u8;
    fn sn_modals__shell_modals_dismiss_optical(st: *mut SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_open_lane_b(st: *mut SrxShellModalState, hazards_stripped: u8)
    -> u8;
    fn sn_modals__shell_modals_resolve_lane_b(st: *mut SrxShellModalState, decision: u8) -> u8;
    fn sn_modals__shell_modals_open_proximity_pairing(
        st: *mut SrxShellModalState,
        is_airgap_local: u8,
        foreground_manual_only: u8,
    ) -> u8;
    fn sn_modals__shell_modals_open_receipt(st: *mut SrxShellModalState) -> u8;

    fn sn_posture__posture_new() -> SrxPostureState;
    fn sn_posture__posture_set_egress(st: *mut SrxPostureState, egress_state: u8) -> u8;
    fn sn_posture__posture_set_radio(st: *mut SrxPostureState, radio_active: u8) -> u8;
    fn sn_posture__posture_set_dtn(
        st: *mut SrxPostureState,
        hud: SrxDtnSpoolHudPod,
    ) -> SrxDtnSpoolHudPod;
    fn sn_posture__posture_badges(
        st: *const SrxPostureState,
        foreground_manual_only: u8,
    ) -> SrxPostureBadgeFlags;

    fn sn_workbench__workbench_new(width: u32, height: u32, workspace: u8) -> SrxWorkbenchState;
    fn sn_workbench__workbench_pane_rect(
        width: u32,
        height: u32,
        workspace: u8,
        pane: u8,
    ) -> SrxPaneRectPod;
    fn sn_workbench__workbench_mark_pane_dirty(wb: *mut SrxWorkbenchState, pane: u8) -> u8;
    fn sn_workbench__workbench_record_edit(wb: *mut SrxWorkbenchState, pane: u8) -> u64;
    fn sn_workbench__workbench_set_ime_preedit(wb: *mut SrxWorkbenchState, active: u8) -> u64;
    fn sn_workbench__workbench_morph_workspace(wb: *mut SrxWorkbenchState, next_ws: u8) -> u32;
    fn sn_workbench__workbench_cycle_focus(wb: *mut SrxWorkbenchState, forward: u8) -> u8;
    fn sn_workbench__workbench_step_frame(wb: *mut SrxWorkbenchState) -> SrxFrameStepOut;
    fn sn_workbench__workbench_settle(wb: *mut SrxWorkbenchState, max_ticks: u32) -> SrxSettleOut;

    fn sn_shell_posture_verify() -> u32;
    fn sn_shell_modals_verify() -> u32;
    fn sn_shell_workbench_verify() -> u32;
    fn sn_shell_gates_verify() -> u32;
}

/// Safe Rust wrappers over `wave3/pn_seam` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod seam {
    use super::*;

    pub fn frame_slab_new(arena_id: u32) -> SrxFrameSlab4096 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_new(arena_id)
        }
    }

    pub fn frame_slab_remaining(slab: &SrxFrameSlab4096) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_remaining(slab)
        }
    }

    pub fn frame_slab_alloc_zeroed(
        slab: &mut SrxFrameSlab4096,
        len: u32,
    ) -> Result<SrxFrameSlice, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_alloc_zeroed(slab, len) }.into_result()
    }

    pub fn frame_slab_write_u8(
        slab: &mut SrxFrameSlab4096,
        slice: SrxFrameSlice,
        idx: u32,
        val: u8,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_write_u8(slab, slice, idx, val) }.into_result()
    }

    pub fn frame_slab_read_u8(
        slab: &SrxFrameSlab4096,
        slice: SrxFrameSlice,
        idx: u32,
    ) -> Result<u8, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_arena__frame_slab_read_u8(slab, slice, idx) }.into_result()
    }

    pub fn frame_slab_reset(slab: &mut SrxFrameSlab4096) {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_arena__frame_slab_reset(slab);
        }
    }

    pub fn observer_table_new(workspace: u32) -> SrxObserverTable64 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_table_new(workspace)
        }
    }

    pub fn observer_register(table: &mut SrxObserverTable64, pane: u32) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_epoch__observer_register(table, pane) }.into_result()
    }

    pub fn observer_is_live(table: &SrxObserverTable64, handle: u64) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_is_live(table, handle) != 0
        }
    }

    pub fn observer_invalidate_pane(table: &mut SrxObserverTable64, pane: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_invalidate_pane(table, pane)
        }
    }

    pub fn observer_morph_workspace(table: &mut SrxObserverTable64, next_workspace: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_epoch__observer_morph_workspace(table, next_workspace)
        }
    }

    pub fn intent_ring_new() -> SrxIntentRing256 {
        // SAFETY: Pure value constructor matching `pn_seam.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_new()
        }
    }

    pub fn intent_ring_len(ring: &SrxIntentRing256) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_len(ring)
        }
    }

    pub fn intent_ring_push(
        ring: &mut SrxIntentRing256,
        op_tag: u32,
        payload: u32,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_push(ring, op_tag, payload) }.into_result()
    }

    pub fn intent_ring_begin_drain(ring: &mut SrxIntentRing256) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_begin_drain(ring) }.into_result()
    }

    pub fn intent_ring_pop(ring: &mut SrxIntentRing256) -> Result<SrxIntentItem, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_intent__intent_ring_pop(ring) }.into_result()
    }

    pub fn intent_ring_finish_drain(ring: &mut SrxIntentRing256) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_intent__intent_ring_finish_drain(ring)
        }
    }

    pub fn g11_ring_fifo_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_g11_ring_fifo_verify()
        }
    }

    pub fn slab_rw_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_slab_rw_verify()
        }
    }

    pub fn w4_morph_50_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_seam_w4_morph_50_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_core` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod core {
    use super::*;

    pub fn overlay_stack_new() -> SrxOverlayStack32 {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_stack_new()
        }
    }

    pub fn overlay_push(
        stack: &mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: bool,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_push(stack, id, layer, u8::from(traps_focus)) }.into_result()
    }

    /// Pushes an overlay with bounds; zero width or height returns `Err(4)` (`InvalidBounds`).
    pub fn overlay_push_rect(
        stack: &mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: bool,
        bounds: (i32, i32, u32, u32),
    ) -> Result<u32, u64> {
        let (x, y, w, h) = bounds;
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_push_rect(stack, id, layer, u8::from(traps_focus), x, y, w, h)
        }
        .into_result()
    }

    pub fn overlay_mount_generation(stack: &SrxOverlayStack32, id: u64) -> u64 {
        // SAFETY: Shared reference is non-null, aligned, and valid for reads.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_mount_generation(stack, id)
        }
    }

    pub fn overlay_dismiss(stack: &mut SrxOverlayStack32, id: u64) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_dismiss(stack, id) }.into_result()
    }

    pub fn overlay_resolve_safety_modal(
        stack: &mut SrxOverlayStack32,
        id: u64,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_resolve_safety_modal(stack, id) }.into_result()
    }

    pub fn overlay_pop_protected(stack: &mut SrxOverlayStack32) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_pop_protected(stack) }.into_result()
    }

    pub fn overlay_set_minimized(stack: &mut SrxOverlayStack32, id: u64, minimized: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_set_minimized(stack, id, u8::from(minimized)) != 0
        }
    }

    pub fn overlay_is_minimized(stack: &SrxOverlayStack32, id: u64) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_is_minimized(stack, id) != 0
        }
    }

    pub fn overlay_restore_minimized_safety_modal(
        stack: &mut SrxOverlayStack32,
    ) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_restore_minimized_safety_modal(stack) }.into_result()
    }

    pub fn overlay_is_webview_occluded(stack: &SrxOverlayStack32) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_overlay__overlay_is_webview_occluded(stack) != 0
        }
    }

    pub fn overlay_active_focus_owner(stack: &SrxOverlayStack32) -> Result<u64, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_overlay__overlay_active_focus_owner(stack) }.into_result()
    }

    pub fn signal_graph_new() -> SrxSignalGraph64 {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_graph_new()
        }
    }

    pub fn signal_live_for_owner(graph: &SrxSignalGraph64, owner: u32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_live_for_owner(graph, owner)
        }
    }

    pub fn signal_create(
        graph: &mut SrxSignalGraph64,
        owner: u32,
        initial: u64,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_create(graph, owner, initial) }.into_result()
    }

    pub fn signal_get(graph: &SrxSignalGraph64, id: u32) -> Result<u64, u64> {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_get(graph, id) }.into_result()
    }

    pub fn signal_add_dep(
        graph: &mut SrxSignalGraph64,
        derived: u32,
        dep: u32,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_add_dep(graph, derived, dep) }.into_result()
    }

    pub fn signal_set(graph: &mut SrxSignalGraph64, id: u32, value: u64) -> Result<u64, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_signals__signal_set(graph, id, value) }.into_result()
    }

    pub fn signal_dispose_owner(graph: &mut SrxSignalGraph64, owner: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_signals__signal_dispose_owner(graph, owner)
        }
    }

    pub fn tv_grid_new(cols: u8, rows: u8) -> Result<SrxTvGrid16, u64> {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe { sn_tv__tv_grid_new(cols, rows) }.into_result()
    }

    pub fn tv_grid_add_tile(
        grid: &mut SrxTvGrid16,
        id: u32,
        col: u8,
        row: u8,
        col_span: u8,
        row_span: u8,
    ) -> Result<u32, u64> {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe { sn_tv__tv_grid_add_tile(grid, id, col, row, col_span, row_span) }.into_result()
    }

    pub fn tv_grid_neighbor_idx(grid: &SrxTvGrid16, from_idx: u32, dir: u32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_neighbor_idx(grid, from_idx, dir)
        }
    }

    pub fn tv_grid_scc_count(grid: &SrxTvGrid16) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_scc_count(grid)
        }
    }

    pub fn tv_grid_is_strongly_connected(grid: &SrxTvGrid16) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_is_strongly_connected(grid) != 0
        }
    }

    pub fn tv_grid_update_offline(grid: &mut SrxTvGrid16, offline_secs: u64) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_tv__tv_grid_update_offline(grid, offline_secs)
        }
    }

    pub fn g12_signals_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_g12_signals_verify()
        }
    }

    pub fn inv_gui_08_overlay_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_inv_gui_08_overlay_verify()
        }
    }

    pub fn ver_surf_50_tv_scc_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_ver_surf_50_tv_scc_verify()
        }
    }

    pub fn fidelity_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_fidelity_verify()
        }
    }

    pub fn text_fold_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_text_fold_verify()
        }
    }

    pub fn a11y_guard_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_core_a11y_guard_verify()
        }
    }

    pub fn validate_local_edit(guard: &SrxLocalEditGuardPod) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_a11y_guard__validate_local_edit(guard) != 0
        }
    }

    pub fn text_fold_is_combining(code: u32) -> bool {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_text_fold__text_fold_is_combining(code) != 0
        }
    }

    pub fn text_fold_scalar(code: u32) -> SrxTextFoldOut {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_text_fold__text_fold_scalar(code)
        }
    }

    pub fn fidelity_clamp_refresh_mhz(raw_mhz: u32) -> u32 {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_clamp_refresh_mhz(raw_mhz)
        }
    }

    pub fn fidelity_theme_scrim_min_bps(theme_index: u8) -> u16 {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_theme_scrim_min_bps(theme_index)
        }
    }

    pub fn fidelity_engine_new(
        snap: SrxFidelitySnapshotPod,
        now_ms: u64,
    ) -> SrxFidelityPolicyState {
        // SAFETY: Pure value constructor matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_engine_new(snap, now_ms)
        }
    }

    pub fn fidelity_set_mode(
        st: &mut SrxFidelityPolicyState,
        mode: u8,
        pinned_tier: u8,
        now_ms: u64,
    ) -> SrxFidelityStateOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_set_mode(st, mode, pinned_tier, now_ms)
        }
    }

    pub fn fidelity_apply_pressure(
        st: &mut SrxFidelityPolicyState,
        ev: SrxFidelityPressurePod,
        now_ms: u64,
    ) -> SrxFidelityStateOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_apply_pressure(st, ev, now_ms)
        }
    }

    pub fn fidelity_record_frame(
        st: &mut SrxFidelityPolicyState,
        frame_us: u64,
        now_ms: u64,
    ) -> SrxFidelityStateOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_record_frame(st, frame_us, now_ms)
        }
    }

    pub fn fidelity_classify_vram_pressure(vram: SrxVramHeadroomPod) -> u8 {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_classify_vram_pressure(vram)
        }
    }

    pub fn fidelity_apply_vram_to_state(
        state: SrxFidelityStateOut,
        vram: SrxVramHeadroomPod,
    ) -> SrxFidelityStateOut {
        // SAFETY: Pure value function matching `pn_core.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_apply_vram_to_state(state, vram)
        }
    }

    pub fn fidelity_state(st: &SrxFidelityPolicyState) -> SrxFidelityStateOut {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_fidelity__fidelity_state(st)
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_widgets` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod widgets {
    use super::*;

    pub fn diff_sigil(kind: u8) -> u8 {
        // SAFETY: Pure value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff__diff_sigil(kind)
        }
    }

    pub fn diff_new() -> SrxUnifiedDiff64 {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff__diff_new()
        }
    }

    pub fn diff_push_line(diff: &mut SrxUnifiedDiff64, kind: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff__diff_push_line(diff, kind) != 0
        }
    }

    pub fn diff_summary(diff: &SrxUnifiedDiff64) -> SrxDiffSummary {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff__diff_summary(diff)
        }
    }

    pub fn palette_new(max_visible: u32) -> SrxPalette32 {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_new(max_visible)
        }
    }

    pub fn palette_push_empty_item(pal: &mut SrxPalette32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_push_empty_item(pal)
        }
    }

    pub fn palette_append_label_byte(pal: &mut SrxPalette32, item_idx: u32, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_append_label_byte(pal, item_idx, byte) != 0
        }
    }

    pub fn palette_score_item(
        pal: &SrxPalette32,
        item_idx: u32,
        query: SrxArrU8_16,
        qlen: u32,
    ) -> SrxPaletteMatch {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_score_item(pal, item_idx, query, qlen)
        }
    }

    pub fn palette_filter(pal: &mut SrxPalette32, query: SrxArrU8_16, qlen: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_filter(pal, query, qlen)
        }
    }

    pub fn palette_move_down(pal: &mut SrxPalette32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_move_down(pal)
        }
    }

    pub fn palette_move_up(pal: &mut SrxPalette32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_move_up(pal)
        }
    }

    pub fn palette_selected_item(pal: &SrxPalette32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_palette__palette_selected_item(pal)
        }
    }

    pub fn viewport_new(viewport_h_px: u32) -> SrxVirtualViewport128 {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_new(viewport_h_px)
        }
    }

    pub fn viewport_push_line(vp: &mut SrxVirtualViewport128, height_px: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_push_line(vp, height_px) != 0
        }
    }

    pub fn viewport_total_height(vp: &SrxVirtualViewport128) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_total_height(vp)
        }
    }

    pub fn viewport_max_scroll(vp: &SrxVirtualViewport128) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_max_scroll(vp)
        }
    }

    pub fn viewport_scroll_by(vp: &mut SrxVirtualViewport128, delta_px: i32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_scroll_by(vp, delta_px)
        }
    }

    pub fn viewport_ensure_line_visible(vp: &mut SrxVirtualViewport128, line_idx: u32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_ensure_line_visible(vp, line_idx)
        }
    }

    pub fn viewport_visible_range(vp: &SrxVirtualViewport128) -> SrxVisibleRange {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_visible_range(vp)
        }
    }

    pub fn viewport_scrollbar_thumb(
        vp: &SrxVirtualViewport128,
        bx: i32,
        by: i32,
        bw: u32,
        bh: u32,
    ) -> SrxThumbRect {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_viewport__viewport_scrollbar_thumb(vp, bx, by, bw, bh)
        }
    }

    pub fn viewport_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_viewport_verify()
        }
    }

    pub fn diff_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_diff_verify()
        }
    }

    pub fn palette_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_palette_verify()
        }
    }

    pub fn safety_risk_tag_len(risk_tier: u32) -> u32 {
        // SAFETY: Pure value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__safety_risk_tag_len(risk_tier)
        }
    }

    pub fn safety_card_new(risk_tier: u32, cvd_safe: bool) -> SrxSafetyCapsuleState {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__safety_card_new(risk_tier, u8::from(cvd_safe))
        }
    }

    pub fn safety_toggle_minimize(card: &mut SrxSafetyCapsuleState) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__safety_toggle_minimize(card) != 0
        }
    }

    pub fn safety_handle_escape_blocked(card: &mut SrxSafetyCapsuleState) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__safety_handle_escape_blocked(card) != 0
        }
    }

    pub fn tv_safe_inset(vx: i32, vy: i32, vw: u32, vh: u32) -> SrxTvSafeRect {
        // SAFETY: Pure value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__tv_safe_inset(vx, vy, vw, vh)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tv_tile_rect(
        safe: SrxTvSafeRect,
        cols: u32,
        rows: u32,
        col: u32,
        row: u32,
        col_span: u32,
        row_span: u32,
        shift_dx: i32,
        shift_dy: i32,
    ) -> SrxTvSafeRect {
        // SAFETY: Pure value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_safety__tv_tile_rect(
                safe, cols, rows, col, row, col_span, row_span, shift_dx, shift_dy,
            )
        }
    }

    pub fn editor_new(viewport_h_px: u32, line_height_px: u32) -> SrxCodeEditor128 {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_new(viewport_h_px, line_height_px)
        }
    }

    pub fn editor_push_line(editor: &mut SrxCodeEditor128, byte_len: u32, complex: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_push_line(editor, byte_len, u8::from(complex)) != 0
        }
    }

    pub fn editor_total_height(editor: &SrxCodeEditor128) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_total_height(editor)
        }
    }

    pub fn editor_max_scroll(editor: &SrxCodeEditor128) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_max_scroll(editor)
        }
    }

    pub fn editor_scroll_by(editor: &mut SrxCodeEditor128, delta_px: i32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_scroll_by(editor, delta_px)
        }
    }

    pub fn editor_set_caret(editor: &mut SrxCodeEditor128, line: u32, col: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_set_caret(editor, line, col) != 0
        }
    }

    pub fn editor_set_selection(
        editor: &mut SrxCodeEditor128,
        has_sel: bool,
        line: u32,
        col: u32,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_set_selection(editor, u8::from(has_sel), line, col) != 0
        }
    }

    pub fn editor_set_ime_preedit(editor: &mut SrxCodeEditor128, active: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_set_ime_preedit(editor, u8::from(active)) != 0
        }
    }

    pub fn editor_record_edit(editor: &mut SrxCodeEditor128) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_record_edit(editor)
        }
    }

    pub fn editor_paint_stats(editor: &SrxCodeEditor128) -> SrxEditorPaintStats {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_editor__editor_paint_stats(editor)
        }
    }

    pub fn safety_wallboard_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_safety_wallboard_verify()
        }
    }

    pub fn editor_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_editor_verify()
        }
    }

    pub fn action_list_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_action_list_verify()
        }
    }

    pub fn action_list_new() -> SrxActionList32 {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_new()
        }
    }

    pub fn action_list_push_item(list: &mut SrxActionList32, disabled: bool) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_push_item(list, u8::from(disabled))
        }
    }

    pub fn action_list_append_label_byte(list: &mut SrxActionList32, idx: u32, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_append_label_byte(list, idx, byte) != 0
        }
    }

    pub fn action_list_append_detail_byte(list: &mut SrxActionList32, idx: u32, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_append_detail_byte(list, idx, byte) != 0
        }
    }

    pub fn action_list_move_next(list: &mut SrxActionList32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_move_next(list)
        }
    }

    pub fn action_list_move_prev(list: &mut SrxActionList32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_move_prev(list)
        }
    }

    pub fn action_list_filter(
        list: &SrxActionList32,
        query: SrxArrU8_16,
        query_len: u32,
    ) -> SrxActionFilterOut32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_action_list__action_list_filter(list, query, query_len)
        }
    }

    pub fn focus_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_focus_verify()
        }
    }

    pub fn focus_ring_visible(
        profile: u8,
        is_high_contrast: bool,
        modality: u8,
        is_editable_text: bool,
        trigger_modality: u8,
    ) -> bool {
        // SAFETY: Pure scalar value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_focus__focus_ring_visible(
                profile,
                u8::from(is_high_contrast),
                modality,
                u8::from(is_editable_text),
                trigger_modality,
            ) != 0
        }
    }

    pub fn input_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_input_verify()
        }
    }

    pub fn pointer_capture_new() -> SrxPointerCapturePod {
        // SAFETY: Pure value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_new()
        }
    }

    pub fn pointer_capture_begin(
        cap: &mut SrxPointerCapturePod,
        owner_id: u64,
        button: u8,
        x: i32,
        y: i32,
    ) -> bool {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_begin(cap, owner_id, button, x, y) != 0
        }
    }

    pub fn pointer_capture_update_move(cap: &mut SrxPointerCapturePod, x: i32, y: i32) -> bool {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_update_move(cap, x, y) != 0
        }
    }

    pub fn pointer_capture_end(cap: &mut SrxPointerCapturePod) -> SrxPointerEndOut {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_end(cap)
        }
    }

    pub fn pointer_capture_cancel(cap: &mut SrxPointerCapturePod) -> SrxPointerEndOut {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_cancel(cap)
        }
    }

    pub fn pointer_capture_on_safety_modal_mounted(
        cap: &mut SrxPointerCapturePod,
        mount_ms: u64,
    ) -> SrxPointerEndOut {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_on_safety_modal_mounted(cap, mount_ms)
        }
    }

    pub fn pointer_capture_on_safety_modal_closed(cap: &mut SrxPointerCapturePod) -> bool {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_on_safety_modal_closed(cap) != 0
        }
    }

    pub fn pointer_capture_allow_modal_confirm(
        cap: &mut SrxPointerCapturePod,
        input: u8,
        now_ms: u64,
    ) -> bool {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__pointer_capture_allow_modal_confirm(cap, input, now_ms) != 0
        }
    }

    pub fn esc_precedence_resolve(
        has_unminimized_safety_modal: bool,
        focus_inside_safety_modal: bool,
        ime_preedit_active: bool,
        transient_popover_open: bool,
        filter_or_selection_active: bool,
        has_dismissible_overlay: bool,
    ) -> u8 {
        // SAFETY: Pure scalar value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__esc_precedence_resolve(
                u8::from(has_unminimized_safety_modal),
                u8::from(focus_inside_safety_modal),
                u8::from(ime_preedit_active),
                u8::from(transient_popover_open),
                u8::from(filter_or_selection_active),
                u8::from(has_dismissible_overlay),
            )
        }
    }

    pub fn split_ratio_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_widgets_split_ratio_verify()
        }
    }

    pub fn split_clamp_ratio_bp(ratio_bp: u32) -> u32 {
        // SAFETY: Pure scalar value function matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_clamp_ratio_bp(ratio_bp)
        }
    }

    pub fn split_ratio_new(direction: u8, ratio_bp: u32, gap_px: u32) -> SrxSplitRatioPod {
        // SAFETY: Pure scalar value constructor matching `pn_widgets.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_new(direction, ratio_bp, gap_px)
        }
    }

    pub fn split_ratio_effective_bp(kernel: &SrxSplitRatioPod) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_effective_bp(kernel)
        }
    }

    pub fn split_ratio_set_preview(kernel: &mut SrxSplitRatioPod, ratio_bp: u32) -> u32 {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_set_preview(kernel, ratio_bp)
        }
    }

    pub fn split_ratio_commit_preview(kernel: &mut SrxSplitRatioPod) -> u32 {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_commit_preview(kernel)
        }
    }

    pub fn split_ratio_revert_preview(kernel: &mut SrxSplitRatioPod) -> u32 {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_revert_preview(kernel)
        }
    }

    pub fn split_ratio_nudge_bp(kernel: &mut SrxSplitRatioPod, delta_bp: i32) -> u32 {
        // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
        #[allow(unsafe_code)]
        unsafe {
            sn_split_ratio__split_ratio_nudge_bp(kernel, delta_bp)
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_layout` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod layout {
    use super::*;

    pub fn split_pane_rects_8(
        container: SrxSplitRect,
        is_col: bool,
        weights: SrxArrU32_8,
        count: u32,
        gap_px: u32,
    ) -> SrxSplitOut8 {
        // SAFETY: Pure value function matching `pn_layout.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_flex__split_pane_rects_8(container, u8::from(is_col), weights, count, gap_px)
        }
    }

    pub fn height_index_new() -> SrxHeightIndex128 {
        // SAFETY: Pure value constructor matching `pn_layout.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_new()
        }
    }

    pub fn height_index_push(idx: &mut SrxHeightIndex128, height_px: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_push(idx, height_px) != 0
        }
    }

    pub fn height_index_total(idx: &SrxHeightIndex128) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_total(idx)
        }
    }

    pub fn height_index_y_of_line(idx: &SrxHeightIndex128, line: u32) -> SrxHeightOffset {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_y_of_line(idx, line)
        }
    }

    pub fn height_index_line_at_y(idx: &SrxHeightIndex128, y_px: u32) -> SrxLineAtYResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_line_at_y(idx, y_px)
        }
    }

    pub fn height_index_visible_range(
        idx: &SrxHeightIndex128,
        scroll_y_px: u32,
        viewport_h_px: u32,
    ) -> SrxLineRange {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_heights__height_index_visible_range(idx, scroll_y_px, viewport_h_px)
        }
    }

    pub fn line_new() -> SrxUtf8Line256 {
        // SAFETY: Pure value constructor matching `pn_layout.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__line_new()
        }
    }

    pub fn line_push_byte(line: &mut SrxUtf8Line256, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__line_push_byte(line, byte) != 0
        }
    }

    pub fn decode_utf8_at(line: &SrxUtf8Line256, byte_idx: u32) -> SrxUtf8Step {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__decode_utf8_at(line, byte_idx)
        }
    }

    pub fn byte_to_char_offset(line: &SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__byte_to_char_offset(line, byte_off)
        }
    }

    pub fn char_to_byte_offset(line: &SrxUtf8Line256, char_off: u32) -> SrxOffsetResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__char_to_byte_offset(line, char_off)
        }
    }

    pub fn byte_to_utf16_offset(line: &SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__byte_to_utf16_offset(line, byte_off)
        }
    }

    pub fn utf16_to_byte_offset(line: &SrxUtf8Line256, u16_off: u32) -> SrxOffsetResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__utf16_to_byte_offset(line, u16_off)
        }
    }

    pub fn display_cell_width(code: u32) -> u32 {
        // SAFETY: Pure value function matching `pn_layout.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__display_cell_width(code)
        }
    }

    pub fn classify_line(line: &SrxUtf8Line256) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__classify_line(line)
        }
    }

    pub fn wrap_line_cells(line: &SrxUtf8Line256, max_cols: u32) -> SrxWrapSpans32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_text__wrap_line_cells(line, max_cols)
        }
    }

    pub fn ver_surf_36_text_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_layout_ver_surf_36_text_verify()
        }
    }

    pub fn ver_surf_36_heights_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_layout_ver_surf_36_heights_verify()
        }
    }

    pub fn g12_flex_split_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_layout_g12_flex_split_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_render` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod render {
    use super::*;

    pub fn pacer_new(mode: u8) -> SrxFramePacerState {
        // SAFETY: Pure value constructor matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_new(mode)
        }
    }

    pub fn pacer_set_mode(p: &mut SrxFramePacerState, mode: u8) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_set_mode(p, mode)
        }
    }

    pub fn pacer_interval_us(mode: u8) -> u64 {
        // SAFETY: Pure value function matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_interval_us(mode)
        }
    }

    pub fn pacer_next_deadline_us(
        p: &SrxFramePacerState,
        now_us: u64,
        dirty: bool,
    ) -> SrxDeadlineResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_next_deadline_us(p, now_us, u8::from(dirty))
        }
    }

    pub fn pacer_record_present(p: &mut SrxFramePacerState, now_us: u64) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_record_present(p, now_us)
        }
    }

    pub fn pacer_idle_timers(p: &SrxFramePacerState) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_idle_timers(p)
        }
    }

    pub fn failover_new() -> SrxWebGpuFailoverState {
        // SAFETY: Pure value constructor matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_failover__failover_new()
        }
    }

    pub fn failover_on_no_navigator_gpu(st: &mut SrxWebGpuFailoverState) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_failover__failover_on_no_navigator_gpu(st)
        }
    }

    pub fn failover_force_canvas2d(st: &mut SrxWebGpuFailoverState) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_failover__failover_force_canvas2d(st)
        }
    }

    pub fn failover_on_device_lost(
        st: &mut SrxWebGpuFailoverState,
        reinit_or_failover_ms: u64,
    ) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_failover__failover_on_device_lost(st, reinit_or_failover_ms)
        }
    }

    pub fn tile_cache_new(max_tiles: u32, max_bytes: u32) -> SrxTileCache32 {
        // SAFETY: Pure value constructor matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_cache__tile_cache_new(max_tiles, max_bytes)
        }
    }

    pub fn tile_cache_insert(c: &mut SrxTileCache32, tile_hash: u64, byte_size: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_cache__tile_cache_insert(c, tile_hash, byte_size) != 0
        }
    }

    pub fn tile_cache_get(c: &mut SrxTileCache32, tile_hash: u64) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_cache__tile_cache_get(c, tile_hash) != 0
        }
    }

    pub fn pacer_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_render_pacer_verify()
        }
    }

    pub fn native_pacer_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_render_native_pacer_verify()
        }
    }

    pub fn pacer_clamp_refresh_mhz(raw_mhz: u32) -> u32 {
        // SAFETY: Pure value function matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_clamp_refresh_mhz(raw_mhz)
        }
    }

    pub fn pacer_native_new(mode: u8, refresh_mhz: u32) -> SrxNativeFramePacerState {
        // SAFETY: Pure value constructor matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_new(mode, refresh_mhz)
        }
    }

    pub fn pacer_native_set_mode(
        p: &mut SrxNativeFramePacerState,
        mode: u8,
        refresh_mhz: u32,
    ) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_set_mode(p, mode, refresh_mhz)
        }
    }

    pub fn pacer_native_interval_ns(mode: u8, refresh_mhz: u32) -> u64 {
        // SAFETY: Pure value function matching `pn_render.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_interval_ns(mode, refresh_mhz)
        }
    }

    pub fn pacer_native_next_deadline_ns(
        p: &SrxNativeFramePacerState,
        now_ns: u64,
        dirty: bool,
    ) -> SrxNativeDeadlineResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_next_deadline_ns(p, now_ns, u8::from(dirty))
        }
    }

    pub fn pacer_native_record_present_ns(p: &mut SrxNativeFramePacerState, now_ns: u64) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_record_present_ns(p, now_ns)
        }
    }

    pub fn pacer_native_idle_timers(p: &SrxNativeFramePacerState) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_pacer__pacer_native_idle_timers(p)
        }
    }

    pub fn failover_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_render_failover_verify()
        }
    }

    pub fn tile_cache_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_render_tile_cache_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_platform` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod platform {
    use super::*;

    pub fn clip_buf_new() -> SrxClipBuf256 {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_clipboard__clip_buf_new()
        }
    }

    pub fn clip_buf_push(b: &mut SrxClipBuf256, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_clipboard__clip_buf_push(b, byte) != 0
        }
    }

    pub fn clip_quarantine_text(raw: &SrxClipBuf256) -> SrxClipTextResult {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_clipboard__clip_quarantine_text(raw)
        }
    }

    pub fn clip_quarantine_image_magic(mime_kind: u8, header16: SrxArrU8_16, byte_len: u32) -> u8 {
        // SAFETY: Pure value function matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_clipboard__clip_quarantine_image_magic(mime_kind, header16, byte_len)
        }
    }

    pub fn keymap_new() -> SrxKeymapTable32 {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_keymap__keymap_new()
        }
    }

    pub fn keymap_bind(
        km: &mut SrxKeymapTable32,
        context: u8,
        chord: SrxKeyChordPod,
        action: u8,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_keymap__keymap_bind(km, context, chord, action) != 0
        }
    }

    pub fn keymap_with_defaults() -> SrxKeymapTable32 {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_keymap__keymap_with_defaults()
        }
    }

    pub fn keymap_resolve(km: &SrxKeymapTable32, context: u8, chord: SrxKeyChordPod) -> u8 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_keymap__keymap_resolve(km, context, chord)
        }
    }

    pub fn recovery_new(initial_backend: u8) -> SrxGpuRecovery16 {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_recovery__recovery_new(initial_backend)
        }
    }

    pub fn recovery_on_device_lost(
        r: &mut SrxGpuRecovery16,
        now_ms: u64,
        caps: SrxHostCapsPod,
    ) -> SrxRecoveryStepOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_recovery__recovery_on_device_lost(r, now_ms, caps)
        }
    }

    pub fn shm_payload_new() -> SrxShmPayload64 {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_payload_new()
        }
    }

    pub fn shm_payload_push(p: &mut SrxShmPayload64, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_payload_push(p, byte) != 0
        }
    }

    pub fn shm_viewport_fnv1a64(cols: u16, rows: u16, payload: &SrxShmPayload64) -> u64 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_viewport_fnv1a64(cols, rows, payload)
        }
    }

    pub fn shm_reader_new() -> SrxShmReaderState {
        // SAFETY: Pure value constructor matching `pn_platform.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_reader_new()
        }
    }

    pub fn shm_reader_begin(st: &mut SrxShmReaderState) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_reader_begin(st)
        }
    }

    pub fn shm_reader_step(
        st: &mut SrxShmReaderState,
        expected_mapping_bytes: u32,
        gen_before: u64,
        gen_after: u64,
        hdr: SrxShmFrameHeader,
        payload: &SrxShmPayload64,
    ) -> u8 {
        // SAFETY: Shared/exclusive references are non-null, aligned, and valid.
        #[allow(unsafe_code)]
        unsafe {
            sn_shm__shm_reader_step(
                st,
                expected_mapping_bytes,
                gen_before,
                gen_after,
                hdr,
                payload,
            )
        }
    }

    pub fn recovery_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_platform_recovery_verify()
        }
    }

    pub fn shm_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_platform_shm_verify()
        }
    }

    pub fn clipboard_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_platform_clipboard_verify()
        }
    }

    pub fn keymap_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_platform_keymap_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_diff` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod diff {
    use super::*;

    pub fn pixeldiff_check_dims(lw: u32, lh: u32, rw: u32, rh: u32) -> u8 {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_check_dims(lw, lh, rw, rh)
        }
    }

    pub fn pixeldiff_ppm_header_fnv1a64(width: u32, height: u32) -> u64 {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_ppm_header_fnv1a64(width, height)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pixeldiff_max_delta(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8 {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_max_delta(lr, lg, lb, la, rr, rg, rb, ra)
        }
    }

    pub fn pixeldiff_init(
        width: u32,
        height: u32,
        max_channel_delta: u8,
        max_diff_ratio_ppm: u32,
    ) -> SrxPixelDiffAcc {
        // SAFETY: Pure value constructor matching `pn_diff.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_init(width, height, max_channel_delta, max_diff_ratio_ppm)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pixeldiff_step(
        acc: &mut SrxPixelDiffAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_step(acc, lr, lg, lb, la, rr, rg, rb, ra)
        }
    }

    pub fn pixeldiff_finish(acc: &SrxPixelDiffAcc) -> SrxPixelDiffReportPod {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_finish(acc)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pixeldiff_heatmap_argb(
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
        max_channel_delta: u8,
    ) -> u32 {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_pixeldiff__pixeldiff_heatmap_argb(lr, lg, lb, la, rr, rg, rb, ra, max_channel_delta)
        }
    }

    pub fn ppm_buf_new() -> SrxPpmBuf256 {
        // SAFETY: Pure value constructor matching `pn_diff.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_ppm__ppm_buf_new()
        }
    }

    pub fn ppm_buf_push(b: &mut SrxPpmBuf256, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_ppm__ppm_buf_push(b, byte) != 0
        }
    }

    pub fn ppm_parse_header_and_hash(buf: &SrxPpmBuf256, total_bytes: u32) -> SrxPpmHeaderOut {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_ppm__ppm_parse_header_and_hash(buf, total_bytes)
        }
    }

    pub fn ppm_pixel_argb(buf: &SrxPpmBuf256, data_offset: u32, width: u32, x: u32, y: u32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_ppm__ppm_pixel_argb(buf, data_offset, width, x, y)
        }
    }

    pub fn swatch_sheet_op(
        index: u32,
        colors: SrxSwatchColorsPod,
        low: SrxSafetyCardColorsPod,
        med: SrxSafetyCardColorsPod,
        high: SrxSafetyCardColorsPod,
        blocked: SrxSafetyCardColorsPod,
    ) -> SrxSwatchRectOp {
        // SAFETY: Pure value function matching `pn_diff.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_swatch__swatch_sheet_op(index, colors, low, med, high, blocked)
        }
    }

    pub fn pixeldiff_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff_pixeldiff_verify()
        }
    }

    pub fn fg_iou_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff_fg_iou_verify()
        }
    }

    pub fn fg_iou_init(bg_argb: u32, max_channel_delta: u8) -> SrxFgIouAcc {
        // SAFETY: Pure scalar constructor matching `pn_diff.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_fg_iou__fg_iou_init(bg_argb, max_channel_delta)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fg_iou_step(
        acc: &mut SrxFgIouAcc,
        lr: u8,
        lg: u8,
        lb: u8,
        la: u8,
        rr: u8,
        rg: u8,
        rb: u8,
        ra: u8,
    ) {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_fg_iou__fg_iou_step(acc, lr, lg, lb, la, rr, rg, rb, ra);
        }
    }

    pub fn fg_iou_finish(acc: &SrxFgIouAcc) -> SrxFgIouReportPod {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_fg_iou__fg_iou_finish(acc)
        }
    }

    pub fn fg_iou_passed(report: &SrxFgIouReportPod, min_fg_iou_ppm: u32) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_fg_iou__fg_iou_passed(report, min_fg_iou_ppm) != 0
        }
    }

    pub fn ppm_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff_ppm_verify()
        }
    }

    pub fn swatch_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_diff_swatch_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_web` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod web {
    use super::*;

    pub fn camera_new() -> SrxCameraGuard32 {
        // SAFETY: Pure value constructor matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_camera__camera_new()
        }
    }

    pub fn camera_stop_all(g: &mut SrxCameraGuard32) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_camera__camera_stop_all(g)
        }
    }

    pub fn camera_request_track(
        g: &mut SrxCameraGuard32,
        track_id: u64,
        user_clicked: bool,
        permission_granted: bool,
    ) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_camera__camera_request_track(
                g,
                track_id,
                u8::from(user_clicked),
                u8::from(permission_granted),
            )
        }
    }

    pub fn camera_active_count(g: &SrxCameraGuard32) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_camera__camera_active_count(g)
        }
    }

    pub fn camera_stopped_total(g: &SrxCameraGuard32) -> u64 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_camera__camera_stopped_total(g)
        }
    }

    pub fn dom_new() -> SrxDomBridge256 {
        // SAFETY: Pure value constructor matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_new()
        }
    }

    pub fn dom_set_focus(d: &mut SrxDomBridge256, focused: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_set_focus(d, u8::from(focused)) != 0
        }
    }

    pub fn dom_set_preedit(d: &mut SrxDomBridge256, active: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_set_preedit(d, u8::from(active)) != 0
        }
    }

    pub fn dom_sync_selection(
        d: &mut SrxDomBridge256,
        x_px: i32,
        y_px: i32,
        height_px: u32,
        u16_a: u32,
        u16_b: u32,
    ) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_sync_selection(d, x_px, y_px, height_px, u16_a, u16_b)
        }
    }

    pub fn dom_announce_live(d: &mut SrxDomBridge256, msg_len: u32) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_announce_live(d, msg_len)
        }
    }

    pub fn dom_buf_clear(d: &mut SrxDomBridge256) {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_buf_clear(d);
        }
    }

    pub fn dom_buf_push(d: &mut SrxDomBridge256, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_buf_push(d, byte) != 0
        }
    }

    pub fn dom_find_needle(
        d: &SrxDomBridge256,
        needle: SrxArrU8_32,
        nlen: u32,
        max_matches: u32,
    ) -> SrxFindStats {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_dom__dom_find_needle(d, needle, nlen, max_matches)
        }
    }

    pub fn security_validate_origin(cross_origin_isolated: bool, web_crypto: bool) -> u32 {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_validate_origin(
                u8::from(cross_origin_isolated),
                u8::from(web_crypto),
            )
        }
    }

    pub fn security_validate_pairing(
        age_secs: u64,
        replayed: bool,
        rate_limited: bool,
        slug: SrxArrU8_64,
        slug_len: u32,
    ) -> u32 {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_validate_pairing(
                age_secs,
                u8::from(replayed),
                u8::from(rate_limited),
                slug,
                slug_len,
            )
        }
    }

    pub fn security_validate_relay(
        url: SrxArrU8_128,
        url_len: u32,
        airgap_local: bool,
        origin_allowed: bool,
    ) -> u32 {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_validate_relay(
                url,
                url_len,
                u8::from(airgap_local),
                u8::from(origin_allowed),
            )
        }
    }

    pub fn security_validate_no_inline_style(html: SrxArrU8_256, html_len: u32) -> bool {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_validate_no_inline_style(html, html_len) != 0
        }
    }

    pub fn security_check_bundle_budget(
        gzip_bytes: u32,
        has_wgpu: bool,
        has_naga: bool,
        has_fonts: bool,
    ) -> bool {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_check_bundle_budget(
                gzip_bytes,
                u8::from(has_wgpu),
                u8::from(has_naga),
                u8::from(has_fonts),
            ) != 0
        }
    }

    pub fn security_check_tv_slope(rss_start: u64, rss_end: u64, elapsed_hours: u32) -> bool {
        // SAFETY: Pure value function matching `pn_web.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_security__security_check_tv_slope(rss_start, rss_end, elapsed_hours) != 0
        }
    }

    pub fn web_camera_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_web_camera_verify()
        }
    }

    pub fn web_dom_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_web_dom_verify()
        }
    }

    pub fn web_security_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_web_security_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_sbc` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod sbc {
    use super::*;

    pub fn pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__sbc_pack_rgb565(r, g, b)
        }
    }

    pub fn unpack_rgb565(pixel: u16) -> SrxRgb8Pod {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__sbc_unpack_rgb565(pixel)
        }
    }

    pub fn c8_palette_new(bg_canvas_argb: u32) -> SrxC8Palette256 {
        // SAFETY: Pure value constructor matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_new(bg_canvas_argb)
        }
    }

    pub fn c8_palette_has(p: &SrxC8Palette256, index: u8) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_has(p, index) != 0
        }
    }

    pub fn c8_palette_get(p: &SrxC8Palette256, index: u8) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_get(p, index)
        }
    }

    pub fn c8_palette_push(p: &mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_push(p, argb)
        }
    }

    pub fn c8_palette_find_exact(p: &SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_find_exact(p, argb)
        }
    }

    pub fn c8_palette_find_or_insert(p: &mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_find_or_insert(p, argb)
        }
    }

    pub fn c8_palette_find_nearest(p: &SrxC8Palette256, argb: u32) -> u8 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_color__c8_palette_find_nearest(p, argb)
        }
    }

    pub fn g14_evaluate_budget(sample: SrxG14SamplePod) -> SrxG14VerdictPod {
        // SAFETY: Pure value function matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__g14_evaluate_budget(sample)
        }
    }

    pub fn swap_state_new() -> SrxSbcSwapState {
        // SAFETY: Pure value constructor matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__swap_state_new()
        }
    }

    pub fn swap_can_write(st: &SrxSbcSwapState, slot: u8) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__swap_can_write(st, slot) != 0
        }
    }

    pub fn swap_acquire_back(st: &SrxSbcSwapState) -> u8 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__swap_acquire_back(st)
        }
    }

    pub fn swap_present(st: &mut SrxSbcSwapState, slot: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__swap_present(st, slot) != 0
        }
    }

    pub fn swap_release(st: &mut SrxSbcSwapState, slot: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_display__swap_release(st, slot) != 0
        }
    }

    pub fn dirty_grid_new(origin_x: u32, origin_y: u32, cols: u32, rows: u32) -> SrxDirtyGrid64 {
        // SAFETY: Pure value constructor matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_new(origin_x, origin_y, cols, rows)
        }
    }

    pub fn dirty_grid_mark_span(
        g: &mut SrxDirtyGrid64,
        row: u32,
        col_start: u32,
        col_count: u32,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_mark_span(g, row, col_start, col_count) != 0
        }
    }

    pub fn dirty_grid_mark_all(g: &mut SrxDirtyGrid64) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_mark_all(g)
        }
    }

    pub fn dirty_grid_dirty_row_count(g: &SrxDirtyGrid64) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_dirty_row_count(g)
        }
    }

    pub fn dirty_grid_has_pending_damage(g: &SrxDirtyGrid64) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_has_pending_damage(g) != 0
        }
    }

    pub fn dirty_grid_row_damage(g: &SrxDirtyGrid64, row: u32) -> SrxGridDamageRect {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_row_damage(g, row)
        }
    }

    pub fn dirty_grid_commit_flush(g: &mut SrxDirtyGrid64) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_grid__dirty_grid_commit_flush(g)
        }
    }

    pub fn focus_ring_new() -> SrxFocusRing8 {
        // SAFETY: Pure value constructor matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_new()
        }
    }

    pub fn focus_ring_push(r: &mut SrxFocusRing8, pane_id: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_push(r, pane_id) != 0
        }
    }

    pub fn focus_ring_active(r: &SrxFocusRing8) -> u32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_active(r)
        }
    }

    pub fn focus_ring_next(r: &mut SrxFocusRing8) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_next(r)
        }
    }

    pub fn focus_ring_prev(r: &mut SrxFocusRing8) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_prev(r)
        }
    }

    pub fn focus_ring_focus(r: &mut SrxFocusRing8, pane_id: u32) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_focus(r, pane_id) != 0
        }
    }

    pub fn focus_ring_verify_scc(r: &SrxFocusRing8) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__focus_ring_verify_scc(r) != 0
        }
    }

    pub fn ansi_buf_new() -> SrxAnsiBuf64 {
        // SAFETY: Pure value constructor matching `pn_sbc.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__ansi_buf_new()
        }
    }

    pub fn ansi_buf_push(b: &mut SrxAnsiBuf64, byte: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__ansi_buf_push(b, byte) != 0
        }
    }

    pub fn ansi_decode_keys(buf: &SrxAnsiBuf64) -> SrxAnsiKeyList32 {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_input__ansi_decode_keys(buf)
        }
    }

    pub fn color_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_sbc_color_verify()
        }
    }

    pub fn grid_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_sbc_grid_verify()
        }
    }

    pub fn input_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_sbc_input_verify()
        }
    }

    pub fn display_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_sbc_display_verify()
        }
    }
}

/// Safe Rust wrappers over `wave3/pn_shell` (`libprangri_wave3.a`).
#[cfg(feature = "link-wave3")]
pub mod shell {
    use super::*;

    pub fn gate_suite_new(total_gates: u32) -> SrxGateSuiteState {
        // SAFETY: Pure value constructor matching `pn_shell.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_gates__gate_suite_new(total_gates)
        }
    }

    pub fn gate_suite_record(
        st: &mut SrxGateSuiteState,
        gate_idx: u32,
        passed: bool,
        is_hard_fail: bool,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_gates__gate_suite_record(st, gate_idx, u8::from(passed), u8::from(is_hard_fail)) != 0
        }
    }

    pub fn gate_suite_verdict(st: &SrxGateSuiteState) -> SrxGateSuiteVerdict {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_gates__gate_suite_verdict(st)
        }
    }

    pub fn modals_new(width: u32, height: u32) -> SrxShellModalState {
        // SAFETY: Pure value constructor matching `pn_shell.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_new(width, height)
        }
    }

    pub fn modal_safety_bounds(width: u32, height: u32) -> SrxModalBoundsPod {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modal_safety_bounds(width, height)
        }
    }

    pub fn modal_palette_bounds(width: u32, height: u32) -> SrxModalBoundsPod {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modal_palette_bounds(width, height)
        }
    }

    pub fn modals_is_safety_active(st: &SrxShellModalState) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_is_safety_active(st) != 0
        }
    }

    pub fn modals_clipboard_allowed(st: &SrxShellModalState) -> bool {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_clipboard_allowed(st) != 0
        }
    }

    pub fn modals_open_optical(
        st: &mut SrxShellModalState,
        ws_non_empty: bool,
        head_non_empty: bool,
        frame_count: u8,
        sig_verified: bool,
        is_airgap_local: bool,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_open_optical(
                st,
                u8::from(ws_non_empty),
                u8::from(head_non_empty),
                frame_count,
                u8::from(sig_verified),
                u8::from(is_airgap_local),
            ) != 0
        }
    }

    pub fn modals_dismiss_optical(st: &mut SrxShellModalState) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_dismiss_optical(st) != 0
        }
    }

    pub fn modals_open_lane_b(st: &mut SrxShellModalState, hazards_stripped: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_open_lane_b(st, u8::from(hazards_stripped)) != 0
        }
    }

    pub fn modals_resolve_lane_b(st: &mut SrxShellModalState, decision: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_resolve_lane_b(st, decision) != 0
        }
    }

    pub fn modals_open_proximity_pairing(
        st: &mut SrxShellModalState,
        is_airgap_local: bool,
        foreground_manual_only: bool,
    ) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_open_proximity_pairing(
                st,
                u8::from(is_airgap_local),
                u8::from(foreground_manual_only),
            ) != 0
        }
    }

    pub fn modals_open_receipt(st: &mut SrxShellModalState) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_modals__shell_modals_open_receipt(st) != 0
        }
    }

    pub fn posture_new() -> SrxPostureState {
        // SAFETY: Pure value constructor matching `pn_shell.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_posture__posture_new()
        }
    }

    pub fn posture_set_egress(st: &mut SrxPostureState, egress_state: u8) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_posture__posture_set_egress(st, egress_state)
        }
    }

    pub fn posture_set_radio(st: &mut SrxPostureState, radio_active: bool) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_posture__posture_set_radio(st, u8::from(radio_active)) != 0
        }
    }

    pub fn posture_set_dtn(st: &mut SrxPostureState, hud: SrxDtnSpoolHudPod) -> SrxDtnSpoolHudPod {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_posture__posture_set_dtn(st, hud)
        }
    }

    pub fn posture_badges(
        st: &SrxPostureState,
        foreground_manual_only: bool,
    ) -> SrxPostureBadgeFlags {
        // SAFETY: Shared reference is non-null, aligned, and valid for read.
        #[allow(unsafe_code)]
        unsafe {
            sn_posture__posture_badges(st, u8::from(foreground_manual_only))
        }
    }

    pub fn workbench_new(width: u32, height: u32, workspace: u8) -> SrxWorkbenchState {
        // SAFETY: Pure value constructor matching `pn_shell.h`.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_new(width, height, workspace)
        }
    }

    pub fn workbench_pane_rect(width: u32, height: u32, workspace: u8, pane: u8) -> SrxPaneRectPod {
        // SAFETY: Pure scalar function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_pane_rect(width, height, workspace, pane)
        }
    }

    pub fn workbench_mark_pane_dirty(wb: &mut SrxWorkbenchState, pane: u8) -> bool {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_mark_pane_dirty(wb, pane) != 0
        }
    }

    pub fn workbench_record_edit(wb: &mut SrxWorkbenchState, pane: u8) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_record_edit(wb, pane)
        }
    }

    pub fn workbench_set_ime_preedit(wb: &mut SrxWorkbenchState, active: bool) -> u64 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_set_ime_preedit(wb, u8::from(active))
        }
    }

    pub fn workbench_morph_workspace(wb: &mut SrxWorkbenchState, next_ws: u8) -> u32 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_morph_workspace(wb, next_ws)
        }
    }

    pub fn workbench_cycle_focus(wb: &mut SrxWorkbenchState, forward: bool) -> u8 {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_cycle_focus(wb, u8::from(forward))
        }
    }

    pub fn workbench_step_frame(wb: &mut SrxWorkbenchState) -> SrxFrameStepOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_step_frame(wb)
        }
    }

    pub fn workbench_settle(wb: &mut SrxWorkbenchState, max_ticks: u32) -> SrxSettleOut {
        // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
        #[allow(unsafe_code)]
        unsafe {
            sn_workbench__workbench_settle(wb, max_ticks)
        }
    }

    pub fn posture_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_shell_posture_verify()
        }
    }

    pub fn modals_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_shell_modals_verify()
        }
    }

    pub fn workbench_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_shell_workbench_verify()
        }
    }

    pub fn gates_verify() -> u32 {
        // SAFETY: Self-contained verification function with no pointer arguments.
        #[allow(unsafe_code)]
        unsafe {
            sn_shell_gates_verify()
        }
    }
}
