//! Pure-Rust Prangri retained ADE widget primitives: virtual viewport, code editor,
//! unified diff viewer, command palette, sealed `SafetyCapsuleCard`, plan checklist,
//! ambient usage badge, and TV tile wallboard.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod composites;
pub mod controls;
pub mod diff;
pub mod editor;
pub mod fidelity;
pub mod palette;
pub mod plan;
pub mod primitives;
pub mod safety;
pub mod thread;
pub mod usage;

pub use catalog::{ShulniTier, WIDGET_CATALOG, WidgetSpec};
pub use composites::{MAX_SPLIT_TABS, MAX_TAB_LABEL_BYTES, SplitTabLayout, SplitTabStrip, TabItem};
pub use controls::{
    ActionItem, ActionList, ActionListOrientation, ButtonBar, MAX_ACTION_LABEL_BYTES,
    MAX_ACTION_LIST_ITEMS, MAX_TEXT_FIELD_BYTES, MAX_TEXT_FIELD_META_BYTES, TextField,
    TextFieldValidation,
};
pub use diff::{
    DiffFileSection, DiffHunkRisk, DiffLine, DiffLineKind, DiffSummary, UnifiedDiffWidget,
    classify_hunk_risk, diff_row_bg,
};
pub use editor::{CaretPos, CodeEditorWidget, EditorPaintStats};
pub use fidelity::{FidelityControlWidget, fidelity_tier_tag};
pub use palette::{CommandPaletteWidget, PaletteItem, ScoredMatch, fuzzy_score};
pub use plan::{PlanChecklistWidget, PlanStepItem, PlanStepKind};
pub use primitives::viewport;
pub use primitives::{
    BAND2_RESERVED_CLIPS, BAND2_RESERVED_OPS, DRAG_DEADZONE_PX, EscOutcome, EscPrecedence,
    FocusScope, HitEntry, HitMap, MAX_GLYPH_BUF_BYTES, MAX_HIT_ENTRIES, MAX_PREEDIT_CLAUSES,
    MAX_SELECTED_ITEMS, MAX_SHAPED_RUNS, MAX_VIEWPORT_LINES, MIN_THUMB_HEIGHT_PX,
    MODAL_COOLDOWN_MS, ModalConfirmInput, PaintContext, PointerCapture, PreeditState,
    RenderContext, RovingFocus, SCROLLBAR_WIDTH_PX, SelectionModel, SplitRatioKernel,
    SurfaceMetrics, SurfaceProfile, TextEditOutcome, TextEditPrimitive, VirtualViewport,
    WidgetAction, widget_key_from_sbc,
};
pub use safety::{
    APPROVAL_ESC_MICRO_HINT, SafetyCapsuleCard, TV_OVERSCAN_PERCENT, TileWallboardWidget,
    risk_tier_tag,
};
pub use thread::{
    CANONICAL_WIDGET_DEFAULTS, ChangeProvenance, DensityProfile, ThreadCard, ThreadCardKind,
    ThreadTimelineWidget, WidgetDefaults,
};
pub use usage::{AmbientUsageBadge, UsageSnapshot, format_ambient_usage_badge};
