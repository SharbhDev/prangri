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
pub use composites::{
    AccordionGroup, AccordionSection, ContextMenu, DataTable, DialogSheet, LogEntry, LogLevel,
    LogStreamViewer, MAX_ACCORDION_SECTIONS, MAX_ACCORDION_TEXT_BYTES, MAX_DIALOG_TEXT_BYTES,
    MAX_LOG_ENTRIES, MAX_LOG_MESSAGE_BYTES, MAX_MENU_ITEMS, MAX_MENU_TEXT_BYTES,
    MAX_SHORTCUT_ENTRIES, MAX_SHORTCUT_TEXT_BYTES, MAX_SPLIT_TABS, MAX_STATUS_SEGMENTS,
    MAX_TAB_LABEL_BYTES, MAX_TABLE_CELL_BYTES, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS, MAX_TOAST_BYTES,
    MAX_TOASTS, MAX_TREE_DEPTH, MAX_TREE_LABEL_BYTES, MAX_TREE_NODES, MenuItem, MenuItemKind,
    ShortcutEntry, ShortcutHelpSheet, SortOrder, SplitTabLayout, SplitTabStrip, StatusSegment,
    StatusToastBar, TabItem, TableColumn, TableRow, ThemeCvdPicker, ToastItem, ToastSeverity,
    TreeNode, TreeView,
};
pub use controls::{
    ActionItem, ActionList, ActionListOrientation, BreadcrumbSegment, BreadcrumbTrail, ButtonBar,
    ChipGroup, ChipItem, MAX_ACTION_LABEL_BYTES, MAX_ACTION_LIST_ITEMS, MAX_BREADCRUMB_LABEL_BYTES,
    MAX_BREADCRUMB_SEGMENTS, MAX_CHIP_LABEL_BYTES, MAX_CHIPS, MAX_PROGRESS_BPS,
    MAX_PROGRESS_LABEL_BYTES, MAX_SELECT_LABEL_BYTES, MAX_SELECT_OPTIONS, MAX_SPARKLINE_SAMPLES,
    MAX_STEPPER_LABEL_BYTES, MAX_STEPPER_UNIT_BYTES, MAX_TEXT_FIELD_BYTES,
    MAX_TEXT_FIELD_META_BYTES, MAX_TOGGLE_LABEL_BYTES, NumericStepper, ProgressMeter,
    SelectControl, TextField, TextFieldValidation, ToggleControl, ToggleKind,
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
    FocusModality, FocusScope, HitEntry, HitMap, MAX_GLYPH_BUF_BYTES, MAX_HIT_ENTRIES,
    MAX_PREEDIT_CLAUSES, MAX_SELECTED_ITEMS, MAX_SHAPED_RUNS, MAX_VIEWPORT_LINES,
    MIN_THUMB_HEIGHT_PX, MODAL_COOLDOWN_MS, ModalConfirmInput, PaintContext, PointerCapture,
    PreeditState, RenderContext, RovingFocus, SCROLLBAR_WIDTH_PX, SelectionModel, SplitRatioKernel,
    SurfaceMetrics, SurfaceProfile, TextEditOutcome, TextEditPrimitive, VirtualViewport,
    WidgetAction, focus_ring_visible, widget_key_from_sbc,
};
pub use safety::{
    APPROVAL_ESC_MICRO_HINT, SafetyCapsuleCard, TV_OVERSCAN_PERCENT, TileWallboardWidget,
    risk_tier_tag,
};
pub use thread::{
    CANONICAL_WIDGET_DEFAULTS, ChangeProvenance, DensityProfile, PillPaddingMetrics,
    ThemePolarityMode, ThreadCard, ThreadCardKind, ThreadTimelineWidget, WidgetDefaults,
};
pub use usage::{AmbientUsageBadge, UsageSnapshot, format_ambient_usage_badge};

pub(crate) const fn is_disallowed_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

pub(crate) fn sanitize_a11y_label(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !c.is_control() && !is_disallowed_invisible(c))
        .collect()
}

pub(crate) fn sanitize_inline_text(raw: &str) -> String {
    raw.chars()
        .filter_map(|ch| {
            if is_disallowed_invisible(ch) {
                None
            } else if ch.is_control() {
                Some(' ')
            } else {
                Some(ch)
            }
        })
        .collect()
}

pub(crate) fn clamp_i64_to_i32(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub(crate) fn clamp_u32_to_i32(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}
