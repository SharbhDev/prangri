//! Layer 3 composite widgets built from Layer 1 primitives (`ADR-0010`, Milestones `M2`–`M3A`).

pub mod split_tab_strip;

pub use crate::diff::UnifiedDiffWidget;
pub use crate::editor::CodeEditorWidget;
pub use crate::fidelity::FidelityControlWidget;
pub use crate::palette::CommandPaletteWidget;
pub use crate::plan::PlanChecklistWidget;
pub use crate::safety::{SafetyCapsuleCard, TileWallboardWidget};
pub use crate::thread::ThreadTimelineWidget;
pub use crate::usage::AmbientUsageBadge;
pub use split_tab_strip::{
    MAX_SPLIT_TABS, MAX_TAB_LABEL_BYTES, SplitTabLayout, SplitTabStrip, TabItem,
};
