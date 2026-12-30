//! Live Rust-vs-Shulni dual-run differential parity tests across all nine Wave 2 modules.
//!
//! Runs only when `--features link-wave2` compiles and statically links `libprangri_wave2.a`
//! emitted by `srx-sn` from `wave2/*/*.sn`.

#![cfg(feature = "link-wave2")]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    A11yCoalescer, A11yRole, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, DisplayOp,
    GpuBackend, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBand, RingTelemetrySink, SrxDisplayList, TileSlot, UiTelemetryEvent, UiTelemetrySink,
    WebGpuFallbackReason, WebRenderBackend, oled_shift_px,
};
use pn_diff::{PixelDiffConfig, diff_surfaces};
use pn_ffi::wave2;
use pn_ffi::{
    SrxBrowserCapsPod, SrxDirtyRowSpan, SrxInsetsPod, SrxKeyChordPod, SrxPackedViewportHeaderPod,
    SrxPlaneCaps, SrxRectPod, SrxWebBundleMetricsPod,
};
use pn_layout::{
    ByteOffset, FlexDirection, HeightIndex, LineRenderPath, classify_line, display_cell_width,
    split_pane_rects, wrap_line_cells,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeyAction, KeyChord, KeyContext,
    KeybindingResolver, MAX_CLIPBOARD_TEXT_BYTES, PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION,
    UI_STATE_SCHEMA_VERSION, UiStateRecord, decode_ui_state_json, encode_ui_state_json,
    quarantine_clipboard, viewport_fnv1a64,
};
use pn_render::{FramePacer, PacingMode, RgbaSurface, WebGpuFailoverMachine};
use pn_sbc::{KeyEvent, PaneId, PlaneCaps, RiskTier, WorkspaceKind, abi as sbc_abi, pack_rgb565};
use pn_seam::{FrameArena, IntentQueue, MAX_INTENT_QUEUE, PaneEpochArena, UiIntent};
use pn_web::{
    BrowserCapabilities, CameraGuard, CaretOverlayRect, WebBundleMetrics, WebDomBridge,
    WebErrorCode, check_tv_soak_slope, check_w5_bundle_budget, validate_origin_isolation,
    validate_pairing_ticket, validate_relay_dial,
};
use pn_widgets::{
    DiffLine, DiffLineKind, PaletteItem, TileWallboardWidget, UnifiedDiffWidget, VirtualViewport,
    fuzzy_score, risk_tier_tag,
};

include!("dual_run_parity/core_cases.rs");

include!("dual_run_parity/platform_cases.rs");
