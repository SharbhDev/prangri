//! Five cohesive zero-paint Layer 1 widget primitive modules (`ADR-0010`, Milestone `M1`).

pub mod context;
pub mod focus;
pub mod input;
pub mod text_edit;
pub mod viewport;

pub use context::{
    BAND2_RESERVED_CLIPS, BAND2_RESERVED_OPS, MAX_GLYPH_BUF_BYTES, MAX_HIT_ENTRIES,
    MAX_SHAPED_RUNS, PaintContext, RenderContext, SurfaceMetrics, SurfaceProfile, WidgetAction,
};
pub use focus::{EscOutcome, EscPrecedence, FocusScope, RovingFocus};
pub use input::{
    DRAG_DEADZONE_PX, HitEntry, HitMap, MODAL_COOLDOWN_MS, ModalConfirmInput, PointerCapture,
    widget_key_from_sbc,
};
pub use text_edit::{
    PreeditState, SelectionModel, SplitRatioKernel, TextEditOutcome, TextEditPrimitive,
};
pub use viewport::{MIN_THUMB_HEIGHT_PX, SCROLLBAR_WIDTH_PX, VirtualViewport};
