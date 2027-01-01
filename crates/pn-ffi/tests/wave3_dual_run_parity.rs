//! Live dual-run parity tests comparing linked Wave 3 Shulni packages
//! (`wave3/pn_seam`, `wave3/pn_core`, `wave3/pn_widgets`, `wave3/pn_layout`)
//! against the pure-Rust oracle crates.

#![cfg(feature = "link-wave3")]

use pn_core::{
    DisplayOp, GpuBackend, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBackend, RenderBand, SafetyDecision, SrxDisplayList, TileSlot, UiTelemetryEvent,
    UiTelemetrySink, WebGpuFallbackReason, WebRenderBackend, oled_shift_px,
};
use pn_diff::{
    DiffError, PixelDiffConfig, PpmError, SWATCH_SHEET_HEIGHT, SWATCH_SHEET_WIDTH, decode_ppm,
    diff_surfaces, render_diff_heatmap, render_theme_swatch_sheet,
};
use pn_ffi::wave3::{
    SrxArrU8_16, SrxArrU8_32, SrxArrU8_64, SrxArrU8_128, SrxArrU8_256, SrxArrU32_8,
    SrxDtnSpoolHudPod, SrxG14SamplePod, SrxHostCapsPod, SrxKeyChordPod, SrxOverlayStack32,
    SrxSafetyCardColorsPod, SrxShmFrameHeader, SrxSplitRect, SrxSwatchColorsPod, core as sn_core,
    diff as sn_diff, layout as sn_layout, platform as sn_platform, render as sn_render,
    sbc as sn_sbc, seam as sn_seam, shell as sn_shell, web as sn_web, widgets as sn_widgets,
};
use pn_layout::{
    ByteOffset, CharOffset, FlexDirection, HeightIndex, LineRenderPath, OwnerId, SignalGraph,
    Utf16UnitOffset, byte_to_char_offset, byte_to_utf16_offset, char_to_byte_offset, classify_line,
    display_cell_width, split_pane_rects, utf16_to_byte_offset, wrap_line_cells,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeyAction, KeyChord, KeyContext,
    KeybindingResolver, MAX_SEQLOCK_RETRIES, PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION,
    PackedViewportFrameV1, PackedViewportReader, QuarantineError, RecoveryOutcome,
    SanitizedClipboard, ShmError, quarantine_clipboard, viewport_fnv1a64,
};
use pn_render::{
    CachedTile, FramePacer, MAX_FAILOVER_MS, MAX_REINIT_MS, PacingMode, RgbaSurface,
    SoftwareCompositor, VectorTileCache, WebGpuFailoverMachine,
};
use pn_sbc::{
    ALL_THEMES, C8Palette, Cell, DirtyGrid, FocusRing, G14BudgetSample, GLYPH_HEIGHT, GLYPH_WIDTH,
    KeyEvent, PaneId, PixelColor, PlaneCaps, RiskTier, SbcFramebuffer, SbcScene, SbcThemeId,
    WorkspaceKind, build_theme_palette, decode_ansi_keys, evaluate_g14_budget, pack_rgb565,
    sbc_safety_badge, sbc_swap_acquire_back, sbc_swap_can_write_slot, sbc_swap_init,
    sbc_swap_present, sbc_swap_release, theme_swatches, unpack_rgb565,
};
use pn_seam::{FrameArena, IntentQueue, MAX_INTENT_QUEUE, PaneEpochArena, UiIntent};
use pn_widgets::{
    APPROVAL_ESC_MICRO_HINT, CodeEditorWidget, CommandPaletteWidget, DiffLine, DiffLineKind,
    HitMap, PaintContext, PaletteItem, RenderContext, SCROLLBAR_WIDTH_PX, SafetyCapsuleCard,
    SurfaceProfile, TileWallboardWidget, UnifiedDiffWidget, VirtualViewport, fuzzy_score,
    risk_tier_tag,
};

include!("wave3_dual_run_parity/seam_core_widgets_cases.rs");

include!("wave3_dual_run_parity/theme_cases.rs");

include!("wave3_dual_run_parity/layout_safety_cases.rs");

include!("wave3_dual_run_parity/frame_parity_cases.rs");

include!("wave3_dual_run_parity/render_cases.rs");

include!("wave3_dual_run_parity/optical_cases.rs");

include!("wave3_dual_run_parity/platform_cases.rs");

include!("wave3_dual_run_parity/diff_web_cases.rs");

include!("wave3_dual_run_parity/sbc_cases.rs");

include!("wave3_dual_run_parity/shell_cases.rs");

include!("wave3_dual_run_parity/fidelity_cases.rs");

include!("wave3_dual_run_parity/widgets_input_cases.rs");
