//! Pure-Rust Prangri retained ADE widget primitives: virtual viewport, code editor,
//! unified diff viewer, command palette, sealed `SafetyCapsuleCard`, plan checklist,
//! ambient usage badge, and TV tile wallboard.

#![forbid(unsafe_code)]

pub mod diff;
pub mod editor;
pub mod fidelity;
pub mod palette;
pub mod plan;
pub mod safety;
pub mod thread;
pub mod usage;
pub mod viewport;

pub use diff::{
    DiffFileSection, DiffHunkRisk, DiffLine, DiffLineKind, DiffSummary, UnifiedDiffWidget,
    classify_hunk_risk, diff_row_bg,
};
pub use editor::{CaretPos, CodeEditorWidget, EditorPaintStats};
pub use fidelity::{FidelityControlWidget, fidelity_tier_tag};
pub use palette::{CommandPaletteWidget, PaletteItem, ScoredMatch, fuzzy_score};
pub use plan::{PlanChecklistWidget, PlanStepItem, PlanStepKind};
pub use safety::{
    APPROVAL_ESC_MICRO_HINT, SafetyCapsuleCard, TV_OVERSCAN_PERCENT, TileWallboardWidget,
    risk_tier_tag,
};
pub use thread::{
    CANONICAL_WIDGET_DEFAULTS, ChangeProvenance, DensityProfile, ThreadCard, ThreadCardKind,
    ThreadTimelineWidget, WidgetDefaults,
};
pub use usage::{AmbientUsageBadge, UsageSnapshot, format_ambient_usage_badge};
pub use viewport::{MIN_THUMB_HEIGHT_PX, SCROLLBAR_WIDTH_PX, VirtualViewport};
