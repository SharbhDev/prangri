//! Layer 3 composite widgets built from Layer 1 primitives (`ADR-0010`, Milestones `M2`–`M3B`).

pub mod accordion;
pub mod data_table;
pub mod dialog_sheet;
pub mod split_tab_strip;
pub mod status_toast;
pub mod theme_picker;
pub mod tree_view;

pub use crate::diff::UnifiedDiffWidget;
pub use crate::editor::CodeEditorWidget;
pub use crate::fidelity::FidelityControlWidget;
pub use crate::palette::CommandPaletteWidget;
pub use crate::plan::PlanChecklistWidget;
pub use crate::safety::{SafetyCapsuleCard, TileWallboardWidget};
pub use crate::thread::ThreadTimelineWidget;
pub use crate::usage::AmbientUsageBadge;
pub use accordion::{
    AccordionGroup, AccordionSection, MAX_ACCORDION_SECTIONS, MAX_ACCORDION_TEXT_BYTES,
};
pub use data_table::{
    DataTable, MAX_TABLE_CELL_BYTES, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS, SortOrder, TableColumn,
    TableRow,
};
pub use dialog_sheet::{DialogSheet, MAX_DIALOG_TEXT_BYTES};
pub use split_tab_strip::{
    MAX_SPLIT_TABS, MAX_TAB_LABEL_BYTES, SplitTabLayout, SplitTabStrip, TabItem,
};
pub use status_toast::{
    MAX_STATUS_SEGMENTS, MAX_TOAST_BYTES, MAX_TOASTS, StatusSegment, StatusToastBar, ToastItem,
    ToastSeverity,
};
pub use theme_picker::ThemeCvdPicker;
pub use tree_view::{MAX_TREE_DEPTH, MAX_TREE_LABEL_BYTES, MAX_TREE_NODES, TreeNode, TreeView};
