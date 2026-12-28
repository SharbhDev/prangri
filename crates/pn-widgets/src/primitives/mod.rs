//! Five cohesive zero-paint Layer 1 widget primitive modules (`ADR-0010`, Milestone `M1`).

pub mod context;
pub mod focus;
pub mod input;
pub mod text_edit;
pub mod viewport;

pub use context::{
    BAND2_RESERVED_CLIPS, BAND2_RESERVED_OPS, MAX_GLYPH_BUF_BYTES, MAX_HIT_ENTRIES,
    MAX_SHAPED_RUNS, PaintContext, RenderContext, SurfaceMetrics, SurfaceProfile, WidgetAction,
    synthetic_aria_child_id,
};
pub use focus::{
    EscOutcome, EscPrecedence, FocusModality, FocusScope, RovingFocus, focus_ring_visible,
};
pub use input::{
    DRAG_DEADZONE_PX, HitEntry, HitMap, MODAL_COOLDOWN_MS, ModalConfirmInput, PointerCapture,
    widget_key_from_sbc,
};
pub use text_edit::{
    MAX_PREEDIT_CLAUSES, MAX_SELECTED_ITEMS, PreeditState, SelectionModel, SplitRatioKernel,
    TextEditOutcome, TextEditPrimitive,
};
pub use viewport::{MAX_VIEWPORT_LINES, MIN_THUMB_HEIGHT_PX, SCROLLBAR_WIDTH_PX, VirtualViewport};
