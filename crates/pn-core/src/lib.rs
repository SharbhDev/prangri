//! Pure-Rust Prangri display list IR, overlay occlusion stack, TV tile focus grid,
//! `AccessKit` coalescer, and `K-INV-12` telemetry sink.

#![forbid(unsafe_code)]

pub mod a11y;
pub mod display_list;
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
