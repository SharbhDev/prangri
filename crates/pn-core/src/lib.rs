//! Pure-Rust Prangri display list IR, overlay occlusion stack, TV tile focus grid,
//! `AccessKit` coalescer, and `K-INV-12` telemetry sink.

#![forbid(unsafe_code)]

pub mod a11y;
pub mod display_list;
pub mod morph;
pub mod overlay;
pub mod telemetry;
pub mod tv;

pub use a11y::{
    A11yCoalescer, A11yCommit, A11yNodeSpec, A11yRole, MIN_STREAM_INTERVAL_MS, validate_node_spec,
};
pub use display_list::{
    DisplayListError, DisplayOp, MAX_CLIP_DEPTH, MAX_DISPLAY_OPS, Rect, RenderBackend, RenderBand,
    RenderError, SrxDisplayList, TaggedOp,
};
pub use morph::{
    BackdropMode, ClampReason, DEFAULT_REFRESH_MHZ, EFFECT_MIX_FULL_BPS, EffectIntent,
    ExternalPressureEvent, FidelityProfile, GpuAdapterKind, HostCapabilitySnapshot,
    MIN_MODAL_BLUR_APCA_LC, MorphPolicyEngine, MorphSliderState, MorphTransitionRecord,
    OffscreenTargetBudget, PowerSource, ProbeHealth, ProbeHealthMap, RemoteKind,
    ShaderFaultBreaker, ShaderPassId, ThermalLevel, TierRange, VrrTearingMode, YieldSignal,
    canonical_golden_vectors_yaml, evaluate_phase_b_shader_pass, format_golden_vectors_yaml,
    resolve_backdrop_vibrancy, resolve_vrr_tearing_mode, target_budget_us, uncapped_interval_us,
};
pub use overlay::{
    MAX_OVERLAYS, OverlayDispatcher, OverlayEntry, OverlayError, OverlayLayer, OverlayState,
    SafetyDecision, SafetyModalMeta,
};
pub use telemetry::{
    DEFAULT_RING_MAX_BYTES, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, GpuBackend,
    RingTelemetrySink, SecurityCounters, UiTelemetryEvent, UiTelemetrySink, WebGpuFallbackReason,
    WebRenderBackend, scrub_k_inv_12,
};
pub use tv::{
    Direction, MAX_OLED_SHIFT_PX, NormalizedTileGrid, STALE_OFFLINE_SECS, TileId, TileSlot,
    TvGridError, oled_shift_px,
};
