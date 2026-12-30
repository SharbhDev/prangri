//! Pure-Rust low-memory SBC blitter, palette quantizer, and Wave 2 ABI parity crate.

#![forbid(unsafe_code)]

pub mod abi;
pub mod blitter;
pub mod color;
pub mod component_tokens;
pub mod config;
pub mod display;
pub mod font;
pub mod grid;
pub mod input;
pub mod scene;
pub mod seam;
pub mod theme;

pub use abi::{
    Breakpoint, DamageRect, DirtyRowSpan, FrameSwapState, GuiBackend, LayoutMetricsPod,
    MAX_BLITTER_HEIGHT, MAX_BLITTER_PIXELS, MAX_BLITTER_WIDTH, PlaneCaps, RiskTier,
    SRX_ABI_VERSION, SWAP_SLOT_NONE, SafetyBadgePod, SbcFormat, Slice, SwapchainSpec,
    WorkspaceKind, sbc_blitter_within_1080p_cap, sbc_breakpoint_from_width, sbc_coalesce_row_span,
    sbc_compute_swapchain, sbc_flush_row_rect, sbc_frame_budget_us, sbc_idle_timer_count,
    sbc_layout_metrics, sbc_min_touch_target_pt, sbc_pack_rgb565, sbc_pane_visible,
    sbc_safety_badge, sbc_select_format, sbc_select_gui_backend, sbc_swap_acquire_back,
    sbc_swap_can_write_slot, sbc_swap_init, sbc_swap_present, sbc_swap_release,
};
pub use blitter::{BlitError, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor, SbcFramebuffer};
pub use color::{
    BG_CANVAS_SLOT, C8Palette, MAX_PALETTE_ENTRIES, PaletteError, pack_rgb565, unpack_rgb565,
};
pub use config::{
    ConfigError, MAX_CONFIG_BYTES, SbcDeviceConfig, SbcFormatPreference, SbcResolution,
};
pub use display::{
    DisplaySurface, G14BudgetSample, G14BudgetVerdict, HeadlessDisplay, MAX_SBC_IDLE_RSS_BYTES,
    MAX_SBC_STOP_LOSS_CPU_MILLIPCT, SbcWorkloadsReport, TARGET_SBC_DORMANT_CPU_MILLIPCT,
    TARGET_SBC_PROBE_RSS_BYTES, evaluate_g14_budget, run_sbc_workloads,
};
pub use font::{FALLBACK_GLYPH, glyph_8x16, rasterize_8x16_into};
pub use grid::{Cell, DirtyGrid};
pub use input::{
    FocusRing, InputError, KeyEvent, MAX_INPUT_BYTES, decode_ansi_keys, sanitize_paste_bytes,
};
pub use scene::{FrameStats, PaneId, SbcScene};
pub use seam::{SbcHost, SbcHostError, SbcIntent, SbcViewModel};
pub use theme::{
    ALL_THEMES, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, ComponentTokenAuditReport, ComponentTokens,
    MIN_STATUS_DELTA_E_OK, QuantizedApcaAuditReport, QuantizedPaletteAuditReport, SLOT_ACCENT,
    SLOT_BG_RECESSED, SLOT_BORDER, SLOT_CVD_DISABLED_FG, SLOT_CVD_FOCUS_RING,
    SLOT_CVD_SELECTION_BG, SLOT_CVD_SELECTION_FG, SLOT_CVD_STATUS_FAIL, SLOT_CVD_STATUS_INFO,
    SLOT_CVD_STATUS_PASS, SLOT_CVD_STATUS_WARN, SLOT_DISABLED_FG, SLOT_FG_MUTED, SLOT_FG_PRIMARY,
    SLOT_FOCUS_RING, SLOT_SELECTION_BG, SLOT_SELECTION_FG, SLOT_STATUS_FAIL, SLOT_STATUS_INFO,
    SLOT_STATUS_PASS, SLOT_STATUS_WARN, SbcThemeId, THEME_COUNT, ThemeSwatches, apca_lc,
    apca_lc_abs, argb_to_rgb, audit_all_component_tokens, audit_all_quantized_themes,
    audit_all_quantized_themes_apca, build_theme_palette, component_tokens, contrast_ratio,
    delta_e_ok, quantize_rgb565_rgb, quantized_apca_lc, quantized_apca_lc_abs,
    quantized_contrast_ratio, relative_luminance, srgb_to_oklab, theme_swatches,
};
