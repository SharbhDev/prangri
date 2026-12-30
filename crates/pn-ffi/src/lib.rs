//! Isolated `#![deny(unsafe_code)]` C11 ABI mirror and panic-guarded callback leaf crate.
//!
//! All ten pure logic workspace crates remain under `#![forbid(unsafe_code)]`.
//! Every struct mirrors its tracked `wave2/<mod>/abi/<mod>.h` and
//! `wave3/<pkg>/abi/<pkg>.h` declarations with compile-time `size_of` and
//! `offset_of!` assertions (`specs/abi.md`).

#![deny(unsafe_code)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};

#[cfg(feature = "desktop-host")]
pub mod desktop_host;
pub mod fault_ring;
#[cfg(feature = "native-fonts")]
pub mod fonts;
pub mod host_abi;
#[cfg(feature = "kit-driver")]
pub mod kit_driver;
pub mod os_fidelity;
pub mod os_leaf;
pub mod rollback;
#[cfg(feature = "sbc-kms")]
pub mod sbc_evidence;
#[cfg(feature = "sbc-kms")]
pub mod sbc_input;
#[cfg(feature = "sbc-kms")]
pub mod sbc_kiosk;
#[cfg(feature = "sbc-kms")]
#[allow(unsafe_code)]
pub mod sbc_kms;
#[cfg(feature = "sbc-kms")]
#[allow(unsafe_code)]
pub mod sbc_runtime;
#[cfg(feature = "sbc-kms")]
pub mod sbc_session;
#[cfg(feature = "sbc-kms")]
#[allow(unsafe_code)]
pub mod sbc_uinput;
#[cfg(all(feature = "shm-reader", any(target_os = "linux", target_os = "macos")))]
#[allow(unsafe_code)]
pub mod shm_reader;
#[cfg(feature = "surface-leaves")]
pub mod surfaces;
#[cfg(any(
    all(feature = "sbc-kms", target_os = "linux"),
    all(feature = "shm-reader", any(target_os = "linux", target_os = "macos"))
))]
#[allow(unsafe_code)]
mod sys_mmap;
#[cfg(feature = "link-wave2")]
#[allow(unsafe_code)]
pub mod wave2;

pub mod wave3;

/// Canonical ABI version shared across all Wave 2 Shulni C11 headers.
pub const SRX_ABI_VERSION: u32 = 1;

/// Sentinel status returned when a Rust callback panics across an FFI boundary.
pub const SRX_FFI_PANIC_STATUS: u32 = u32::MAX;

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

// Compile-time layout assertions mirroring every wave2/*/abi/*.h _Static_assert.
const _: () = {
    assert!(size_of::<SrxSlice>() == 16);
    assert!(offset_of!(SrxSlice, offset) == 4);

    assert!(size_of::<SrxPlaneCaps>() == 4);
    assert!(size_of::<SrxSwapchainSpec>() == 24);
    assert!(size_of::<SrxDirtyRowSpan>() == 12);
    assert!(size_of::<SrxDamageRect>() == 16);
    assert!(size_of::<SrxLayoutMetricsPod>() == 8);
    assert!(size_of::<SrxSafetyBadgePod>() == 8);
    assert!(size_of::<SrxFrameSwapState>() == 12);

    assert!(size_of::<SrxFramePacerState>() == 32);
    assert!(size_of::<SrxFailoverState>() == 32);
    assert!(size_of::<SrxA11yCoalescerState>() == 32);
    assert!(size_of::<SrxOledShiftPod>() == 8);
    assert!(size_of::<SrxGpuRecoveryState>() == 24);

    assert!(size_of::<SrxRectPod>() == 16);
    assert!(size_of::<SrxInsetsPod>() == 16);
    assert!(size_of::<SrxSplitPairPod>() == 32);
    assert!(offset_of!(SrxSplitPairPod, second) == 16);

    assert!(size_of::<SrxIntentQueueState>() == 48);
    assert!(size_of::<SrxIntentOpResult>() == 56);
    assert!(size_of::<SrxFrameArenaState>() == 40);
    assert!(size_of::<SrxFrameAllocResult>() == 56);
    assert!(size_of::<SrxPaneEpochState>() == 48);
    assert!(size_of::<SrxRenderGuardState>() == 56);

    assert!(size_of::<SrxDisplayListState>() == 24);

    assert!(size_of::<SrxBrowserCapsPod>() == 4);
    assert!(size_of::<SrxWebBundleMetricsPod>() == 8);
    assert!(size_of::<SrxCameraGuardState>() == 12);
    assert!(size_of::<SrxCameraRequestResult>() == 20);
    assert!(size_of::<SrxImeCaretState>() == 24);
    assert!(size_of::<SrxAriaLiveState>() == 16);

    assert!(size_of::<SrxPackedViewportHeaderPod>() == 40);
    assert!(size_of::<SrxSeqlockReaderState>() == 32);
    assert!(size_of::<SrxSeqlockStepResult>() == 40);
    assert!(size_of::<SrxKeyChordPod>() == 8);
    assert!(size_of::<SrxTelemetryRateState>() == 24);
    assert!(size_of::<SrxTelemetryDecision>() == 32);

    assert!(size_of::<SrxViewportScrollState>() == 16);
    assert!(size_of::<SrxScrollbarThumbPod>() == 16);
    assert!(size_of::<SrxDiffSummaryPod>() == 32);
    assert!(size_of::<SrxPaletteSelectionState>() == 16);
    assert!(size_of::<SrxFuzzyScoreState>() == 16);
    assert!(size_of::<SrxTileCellPod>() == 16);

    assert!(size_of::<SrxCellWrapState>() == 16);
    assert!(size_of::<SrxCellWrapStepResult>() == 24);
    assert!(size_of::<SrxLineYLookupPod>() == 16);
    assert!(size_of::<SrxVisibleRangePod>() == 8);

    assert!(size_of::<SrxSlabHandlePod>() == 16);
    assert!(size_of::<SrxSlabRegionPod>() == 16);
    assert!(size_of::<SrxSlabTableState>() == 64);
    assert!(size_of::<SrxSlabAllocResult>() == 88);
    assert!(offset_of!(SrxSlabAllocResult, handle) == 64);
    assert!(size_of::<SrxSlabArenaCursor>() == 32);
    assert!(size_of::<SrxSlabArenaAllocResult>() == 56);
    assert!(offset_of!(SrxSlabArenaAllocResult, region) == 32);
    assert!(size_of::<SrxMarshalFrameBatchPod>() == 32);
    assert!(offset_of!(SrxMarshalFrameBatchPod, fnv1a64) == 24);
};

/// Executes a Rust callback behind `catch_unwind` so panics never cross `extern "C"`.
pub fn guard_ffi_callback<F>(f: F) -> u32
where
    F: FnOnce() -> u32 + UnwindSafe,
{
    catch_unwind(f).unwrap_or(SRX_FFI_PANIC_STATUS)
}

/// Invokes an `extern "C"` callback through [`trampoline::srx_ffi_invoke_guarded`].
///
/// # Safety
/// `cb` must be valid to call with `ctx` under the C ABI.
#[allow(unsafe_code)]
pub unsafe fn invoke_c_callback_guarded(
    cb: extern "C" fn(*mut c_void) -> u32,
    ctx: *mut c_void,
) -> u32 {
    // SAFETY: Caller guarantees `cb` is valid to call with `ctx` under the C ABI.
    unsafe { trampoline::srx_ffi_invoke_guarded(Some(cb), ctx) }
}

/// Single audited `unsafe` trampoline isolating `extern "C"` calls with `catch_unwind`.
pub mod trampoline {
    use super::{
        AssertUnwindSafe, SRX_FFI_PANIC_STATUS, SrxGpuRecoveryState, c_void, catch_unwind,
    };
    use crate::fault_ring::{FfiFaultKind, FfiFaultRing};
    use core::sync::atomic::{AtomicU64, Ordering};

    static PN_FFI_PANIC_TOTAL: AtomicU64 = AtomicU64::new(0);
    static PN_GPU_RESET_TOTAL: AtomicU64 = AtomicU64::new(0);

    /// Increments and returns the monotonic scrubbed count of trapped FFI panics.
    pub fn record_ffi_panic() -> u64 {
        PN_FFI_PANIC_TOTAL
            .fetch_add(1, Ordering::Relaxed)
            .saturating_add(1)
    }

    /// Returns the monotonic scrubbed count of Rust panics trapped across the FFI boundary.
    #[must_use]
    pub fn pn_ffi_panic_total() -> u64 {
        PN_FFI_PANIC_TOTAL.load(Ordering::Relaxed)
    }

    /// Returns the monotonic scrubbed count of GPU reset events observed by `pn-ffi`.
    #[must_use]
    pub fn gpu_reset_total() -> u64 {
        PN_GPU_RESET_TOTAL.load(Ordering::Relaxed)
    }

    /// Records one scrubbed GPU reset event and returns the updated monotonic total.
    pub fn record_gpu_reset() -> u64 {
        PN_GPU_RESET_TOTAL
            .fetch_add(1, Ordering::Relaxed)
            .saturating_add(1)
    }

    /// Updates the monotonic GPU reset counter from a [`SrxGpuRecoveryState`] snapshot.
    pub fn record_gpu_reset_from_state(state: &SrxGpuRecoveryState) -> u64 {
        let resets = u64::from(state.resets_in_window);
        if resets == 0 {
            return gpu_reset_total();
        }
        PN_GPU_RESET_TOTAL
            .fetch_max(resets, Ordering::Relaxed)
            .max(resets)
    }

    /// Invokes `cb(ctx)` when present, trapping Rust panics into [`SRX_FFI_PANIC_STATUS`]
    /// and incrementing [`pn_ffi_panic_total`] without leaking panic text.
    ///
    /// # Safety
    /// When `cb` is `Some(f)`, `f` must be valid to call with `ctx` under the C ABI.
    #[allow(unsafe_code)]
    pub unsafe extern "C" fn srx_ffi_invoke_guarded(
        cb: Option<extern "C" fn(*mut c_void) -> u32>,
        ctx: *mut c_void,
    ) -> u32 {
        let Some(f) = cb else {
            return SRX_FFI_PANIC_STATUS;
        };
        match catch_unwind(AssertUnwindSafe(|| f(ctx))) {
            Ok(code) => code,
            Err(_) => {
                PN_FFI_PANIC_TOTAL.fetch_add(1, Ordering::Relaxed);
                SRX_FFI_PANIC_STATUS
            }
        }
    }

    /// Invokes `cb(ctx)` with `catch_unwind`, incrementing [`pn_ffi_panic_total`] and recording
    /// numeric fault entries (`NullPointer` or `CallbackPanic`) into `ring`.
    ///
    /// # Safety
    /// When `cb` is `Some(f)`, `f` must be valid to call with `ctx` under the C ABI.
    #[allow(unsafe_code)]
    pub unsafe fn srx_ffi_invoke_guarded_with_ring(
        cb: Option<extern "C" fn(*mut c_void) -> u32>,
        ctx: *mut c_void,
        ring: &mut FfiFaultRing,
        leaf_id: u32,
        now_ms: u64,
    ) -> u32 {
        let Some(f) = cb else {
            ring.record(
                leaf_id,
                FfiFaultKind::NullPointer,
                SRX_FFI_PANIC_STATUS,
                0,
                now_ms,
            );
            return SRX_FFI_PANIC_STATUS;
        };
        match catch_unwind(AssertUnwindSafe(|| f(ctx))) {
            Ok(code) => {
                ring.record_success(leaf_id);
                code
            }
            Err(_) => {
                PN_FFI_PANIC_TOTAL.fetch_add(1, Ordering::Relaxed);
                ring.record(
                    leaf_id,
                    FfiFaultKind::CallbackPanic,
                    SRX_FFI_PANIC_STATUS,
                    0,
                    now_ms,
                );
                SRX_FFI_PANIC_STATUS
            }
        }
    }
}

#[cfg(test)]
mod telemetry_bridge_tests {
    use super::fault_ring::{FfiFaultKind, FfiFaultRing, LEAF_PRESENT};
    use super::host_abi::invoke_host_callback;
    use super::trampoline::{
        gpu_reset_total, pn_ffi_panic_total, record_gpu_reset, record_gpu_reset_from_state,
        srx_ffi_invoke_guarded, srx_ffi_invoke_guarded_with_ring,
    };
    use super::{SRX_FFI_PANIC_STATUS, SrxGpuRecoveryState, c_void};

    extern "C" fn ok_cb(_ctx: *mut c_void) -> u32 {
        7
    }

    #[test]
    fn trampoline_counts_panics_and_gpu_resets_without_leaking_text() -> Result<(), &'static str> {
        let before_panics = pn_ffi_panic_total();
        let before_resets = gpu_reset_total();
        let mut ring = FfiFaultRing::new();

        // Catch a Rust closure panic through `host_abi::invoke_host_callback`.
        let p_status = invoke_host_callback(&mut ring, LEAF_PRESENT, 900, || {
            panic!("secret-must-not-leak-in-telemetry");
        });
        assert_eq!(p_status, SRX_FFI_PANIC_STATUS);
        assert!(pn_ffi_panic_total() > before_panics);

        let status = {
            #[allow(unsafe_code)]
            // SAFETY: `ok_cb` ignores `ctx` and follows the C ABI.
            unsafe {
                let s1 = srx_ffi_invoke_guarded(None, core::ptr::null_mut());
                let s2 = srx_ffi_invoke_guarded_with_ring(
                    None,
                    core::ptr::null_mut(),
                    &mut ring,
                    LEAF_PRESENT,
                    1_000,
                );
                let s3 = srx_ffi_invoke_guarded_with_ring(
                    Some(ok_cb),
                    core::ptr::null_mut(),
                    &mut ring,
                    LEAF_PRESENT,
                    1_010,
                );
                (s1, s2, s3)
            }
        };
        assert_eq!(status, (SRX_FFI_PANIC_STATUS, SRX_FFI_PANIC_STATUS, 7));
        assert_eq!(
            ring.entry_at(1).map(|e| e.kind),
            Some(FfiFaultKind::NullPointer as u8)
        );

        let after_reset = record_gpu_reset();
        assert!(after_reset > before_resets);
        let state = SrxGpuRecoveryState {
            window_start_ms: 0,
            resets_in_window: 5,
            wal_flushes: 0,
            software_fallback: 0,
            pad0: 0,
            pad1: 0,
            pad2: 0,
        };
        assert!(record_gpu_reset_from_state(&state) >= 5);

        let payload = ring.encode_client_telemetry_push_json(
            "pn-peer-test",
            pn_ffi_panic_total(),
            gpu_reset_total(),
            42,
        )?;
        assert!(!payload.contains("secret-must-not-leak"));
        assert!(payload.contains("\"peer_id\":\"pn-peer-test\""));
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Adaptive Fidelity / Morph pure C-ABI pods (ADR-0009, additive post-Wave-3)
// ---------------------------------------------------------------------------

/// `#[repr(C)]` snapshot POD mirroring `pn_core::morph::HostCapabilitySnapshot` flags.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxMorphSnapshotPod {
    pub display_refresh_mhz: u32,
    pub gpu_kind: u8,
    pub power_source: u8,
    pub thermal_state: u8,
    pub remote_session: u8,
    pub backdrop_mode: u8,
    pub flags: u8,
    pub health_ok_mask: u8,
    pub reserved: u8,
    pub psi_some_avg10_bps: u16,
    pub pad0: u16,
}

/// `#[repr(C)]` slider POD mirroring `pn_core::morph::MorphSliderState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxMorphSliderPod {
    pub auto: u8,
    pub level_pct: u8,
    pub preferred_profile: u8,
    pub active_profile: u8,
}

/// `#[repr(C)]` intent POD mirroring `pn_core::morph::EffectIntent`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxMorphEffectIntentPod {
    pub profile: u8,
    pub blur_enabled: u8,
    pub shadow_enabled: u8,
    pub shader_pass: u8,
    pub effect_mix_bps: u16,
    pub motion_horizon_ms: u16,
}

impl SrxMorphEffectIntentPod {
    /// Converts a pure-Rust field tuple into its stable C-ABI pod representation.
    pub const fn from_fields(
        profile: u8,
        effect_mix_bps: u16,
        blur_enabled: bool,
        shadow_enabled: bool,
        motion_horizon_ms: u16,
        shader_pass: u8,
    ) -> Self {
        Self {
            profile,
            blur_enabled: if blur_enabled { 1 } else { 0 },
            shadow_enabled: if shadow_enabled { 1 } else { 0 },
            shader_pass,
            effect_mix_bps,
            motion_horizon_ms,
        }
    }
}

const _: () = {
    assert!(size_of::<SrxMorphSnapshotPod>() == 16);
    assert!(offset_of!(SrxMorphSnapshotPod, gpu_kind) == 4);
    assert!(offset_of!(SrxMorphSnapshotPod, psi_some_avg10_bps) == 12);
    assert!(size_of::<SrxMorphSliderPod>() == 4);
    assert!(offset_of!(SrxMorphSliderPod, active_profile) == 3);
    assert!(size_of::<SrxMorphEffectIntentPod>() == 8);
    assert!(offset_of!(SrxMorphEffectIntentPod, effect_mix_bps) == 4);
    assert!(offset_of!(SrxMorphEffectIntentPod, motion_horizon_ms) == 6);
};

#[cfg(test)]
mod morph_abi_tests {
    use super::*;
    use pn_core::morph::{
        FidelityProfile, GpuAdapterKind, HostCapabilitySnapshot, MorphPolicyEngine,
        MorphSliderState, PowerSource, ProbeHealthMap, RemoteKind, ShaderPassId, ThermalLevel,
        TierRange,
    };

    #[test]
    fn morph_effect_intent_pod_matches_pn_core_engine_outputs() {
        let snap = HostCapabilitySnapshot {
            display_refresh_mhz: 240_000,
            gpu_kind: GpuAdapterKind::Discrete,
            power_source: PowerSource::Ac,
            thermal_state: ThermalLevel::Nominal,
            remote_session: RemoteKind::Local,
            health: ProbeHealthMap::all_live(),
            ..HostCapabilitySnapshot::default()
        };
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let slider = MorphSliderState {
            auto: false,
            level_pct: FidelityProfile::Optical.default_level_pct(),
            preferred_profile: Some(FidelityProfile::Optical),
            ..MorphSliderState::default()
        };
        let _ = engine.evaluate(&snap, &slider, &[], 0);
        let _ = engine.evaluate(&snap, &slider, &[], 6_000);
        let _ = engine.evaluate(&snap, &slider, &[], 7_000);
        let intent = engine.evaluate(&snap, &slider, &[], 13_000);
        let pod = SrxMorphEffectIntentPod::from_fields(
            intent.profile as u8,
            intent.effect_mix_bps,
            intent.blur_enabled,
            intent.shadow_enabled,
            intent.motion_horizon_ms,
            match intent.shader_pass {
                ShaderPassId::None => 0,
                ShaderPassId::DualKawaseModalBlurQuarterRes => 1,
            },
        );
        assert_eq!(pod.profile, FidelityProfile::Optical as u8);
        assert_eq!(pod.effect_mix_bps, 10_000);
        assert_eq!(pod.blur_enabled, 0);
        assert_eq!(pod.shadow_enabled, 1);
        assert_eq!(pod.motion_horizon_ms, 300);
        assert_eq!(pod.shader_pass, 0);
    }
}
