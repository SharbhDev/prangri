//! Pure-Rust Prangri display list IR, overlay occlusion stack, TV tile focus grid,
//! `AccessKit` coalescer, and `K-INV-12` telemetry sink.

#![forbid(unsafe_code)]

pub mod a11y;
pub mod chrome;
pub mod display_list;
pub mod event;
pub mod glyph;
pub mod graphics;
pub mod morph;
pub mod overlay;
pub mod sanitize;
pub mod sentinel;
pub mod shader_pack;
pub mod telemetry;
pub mod text_fold;
pub mod theme;
pub mod theme_lut;
pub mod theme_pack;
pub mod tv;

pub use a11y::{
    A11yCoalescer, A11yCommit, A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags,
    AriaMirrorBuilder, AriaMirrorNode, AriaMirrorSnapshot, LocalEditGuard, MAX_A11Y_LABEL_BYTES,
    MAX_A11Y_TEXT_BYTES, MAX_ARIA_NODES, MAX_LOCAL_A11Y_EDIT_BYTES, MIN_STREAM_INTERVAL_MS,
    validate_node_spec,
};
pub use chrome::{
    CHROME_DISMISS_GRACE_MS, CHROME_REVEAL_DWELL_MS, CHROME_ZONE0_DWELL_MS, ChromePolicyInput,
    ChromePolicyOverride, ChromePolicySurface, ChromePosture, ChromeRevealTrigger,
    EphemeralSurfaceMask, ResolvedChromePolicy, Zone0PinReason,
    canonical_minimal_chrome_vectors_yaml, resolve_chrome_policy,
};
pub use display_list::{
    DisplayListError, DisplayOp, MAX_CLIP_DEPTH, MAX_DISPLAY_OPS, Rect, RenderBackend, RenderBand,
    RenderError, SrxDisplayList, TaggedOp,
};
pub use event::{
    FocusModality, ImeClauseRange, KeyModifiers, PointerButton, WidgetEvent, WidgetId, WidgetKey,
};
pub use glyph::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};
pub use morph::{
    BackdropMode, Bps, COOLDOWN_L1_MS, COOLDOWN_L2_MS, COOLDOWN_L3_MS, CRITICAL_VRAM_FREE_BYTES,
    CRITICAL_VRAM_USAGE_BPS, ClampReason, DEFAULT_REFRESH_MHZ, DisplayColorSpace,
    EFFECT_MIX_FULL_BPS, ELEVATED_VRAM_FREE_BYTES, ELEVATED_VRAM_USAGE_BPS, EffectIntent,
    EffectiveBackdropPresentation, ExternalPressureEvent, FidelityAdapterKind,
    FidelityBackdropMode, FidelityClampMask, FidelityControlState, FidelityEffectIntent,
    FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityPowerSource,
    FidelityPressureEvent, FidelityProbeHealth, FidelityProbeHealthMap, FidelityProfile,
    FidelityRemoteKind, FidelityShaderPass, FidelityStartupVerdict, FidelityThermalLevel,
    FidelityTier, FidelityTransitionRecord, GpuAdapterKind, HISTOGRAM_BINS,
    HOST_POLICY_COOLDOWN_MS, HostCapabilitySnapshot, HostPolicyCeiling, LatchedBackdropCap,
    MIN_MODAL_BLUR_APCA_LC, MorphPolicyEngine, MorphSliderState, MorphTransitionRecord,
    OffscreenTargetBudget, PowerSource, ProbeHealth, ProbeHealthMap, RATE_LIMIT_MS, RefreshRate,
    RemoteKind, SCRIM_OPAQUE_SNAP_THRESHOLD_BPS, STEP_UP_CLEAN_ACTIVE_FRAMES,
    STEP_UP_CLEAN_ACTIVE_MS, ShaderFaultBreaker, ShaderPassId, SurfaceFidelityBounds, THEME_COUNT,
    THEME_SCRIM_MIN_BPS, TRANSITION_RING_CAP, ThermalLevel, TierCapabilities, TierRange,
    TumblingHistogram, VramPressureLevel, VrrTearingMode, WINDOW_DURATION_MS, YieldSignal,
    apply_vram_pressure_to_control_state, canonical_golden_vectors_yaml, classify_vram_pressure,
    evaluate_phase_b_shader_pass, format_golden_vectors_yaml, latch_backdrop_cap,
    resolve_backdrop_vibrancy, resolve_vrr_tearing_mode, target_budget_us, theme_scrim_min_bps,
    tier_capabilities,
};
// `uncapped_interval_us` is deprecated. Keep its crate-root path stable for external callers
// until a later `pn-core` API removal pass; `-D warnings` rejects the re-export without this.
#[allow(deprecated)]
pub use morph::uncapped_interval_us;
pub use overlay::{
    MAX_OVERLAYS, MAX_SAFETY_SUMMARY_BYTES, OverlayClickOutcome, OverlayDispatcher, OverlayEntry,
    OverlayError, OverlayHitTarget, OverlayLayer, OverlayPaintToken, OverlayState, SafetyDecision,
    SafetyModalMeta, TrustLayer, TrustedModalKind, clip_untrusted_rect_against_trusted,
    rects_intersect,
};
pub use sanitize::{
    MAX_TAINT_ORIGIN_LABEL_BYTES, UnicodeTextMode, is_unsafe_ui_char, is_unsafe_ui_char_for_mode,
    sanitize_bounded_ui_text, sanitize_ui_text_for_mode, strip_unsafe_ui_chars,
    strip_unsafe_ui_chars_with_count, validate_taint_origin_label,
};
pub use telemetry::{
    DEFAULT_RING_MAX_BYTES, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, DirtyReason,
    GpuBackend, RingTelemetrySink, SecurityCounters, UiTelemetryEvent, UiTelemetrySink,
    WebGpuFallbackReason, WebRenderBackend, scrub_k_inv_12,
};
pub use text_fold::{fold_char, folded_contains};
pub use theme::{
    DesignMetrics, DesignSystem, ElevationSpec, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS,
    ThemeContrastDiagnostic, ThemePolarity, ThemeTokens, ThemeTrustTier, ThemeValidationError,
    audit_builtin_themes, composite_srgb_bps,
};
pub use theme_lut::{
    APCA_BLK_CLAMP_Q22, APCA_POW_Q16, APCA_TRC_Q24, CBRT_SEED_Q16, CvdKind, SRGB_TO_LIN_Q24,
    THEME_LUT_ROM_BYTES, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
};
pub use theme_pack::{
    MAX_THEME_PACK_BYTES, THEME_PACK_HEADER_BYTES, THEME_PACK_MAGIC, THEME_PACK_PAYLOAD_BYTES,
    THEME_PACK_VERSION, ThemePackError, ThemePackHeaderV1, decode_theme_pack_v1,
    encode_theme_pack_v1, parse_theme_pack_header_v1, theme_pack_fnv1a64,
};
pub use tv::{
    Direction, MAX_OLED_SHIFT_PX, NormalizedTileGrid, STALE_OFFLINE_SECS, TileId, TileSlot,
    TvGridError, oled_shift_px,
};
