//! Optional Milestone `M3B` chrome bundle (Batches 1–12) for [`PrangriWorkbench`](crate::PrangriWorkbench).

use pn_core::Rect;
use pn_widgets::{
    AlertBanner, AvatarBadge, BreadcrumbTrail, CommandBar, ComparisonMatrix, ContextMenu,
    CopyableCodeChip, DrawerSheet, FileDropZone, HotkeyRecorder, JsonTreeInspector, KanbanBoard,
    KpiStatCard, LinkButton, LogStreamViewer, MarkdownViewer, MeterGauge, MetricBarChart,
    NotificationCenter, PipelineFlowDiagram, ProgressMeter, RadialGaugeStrip, SearchFilterBar,
    SelectControl, ShortcutHelpSheet, SplitDivider, StatusToastBar, TabPanelContainer,
    TerminalPane, ThemeCvdPicker, TimelineFeed, ToggleControl, TooltipPopover, TreeView,
};

mod demo;
mod events;
mod ids;
mod paint;

pub use ids::*;

/// Retained bundle of `M3B` Batches 1–12 controls rendered inside `Rail`, bottom strip, and viewport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkbenchM3bChrome {
    pub tree: TreeView,
    pub status: StatusToastBar,
    pub theme_picker: ThemeCvdPicker,
    pub backend_select: SelectControl,
    pub strict_toggle: ToggleControl,
    pub breadcrumb: BreadcrumbTrail,
    pub progress: ProgressMeter,
    pub log_stream: LogStreamViewer,
    pub context_menu: ContextMenu,
    pub shortcut_sheet: ShortcutHelpSheet,
    pub alert_banner: AlertBanner,
    pub search_bar: SearchFilterBar,
    pub kpi_card: KpiStatCard,
    pub tooltip: TooltipPopover,
    pub split_divider: SplitDivider,
    pub tab_panel: TabPanelContainer,
    pub drawer_sheet: DrawerSheet,
    pub terminal_pane: TerminalPane,
    pub notifications: NotificationCenter,
    pub metric_chart: MetricBarChart,
    pub hotkey_recorder: HotkeyRecorder,
    pub kanban_board: KanbanBoard,
    pub command_bar: CommandBar,
    pub avatar_badge: AvatarBadge,
    pub meter_gauge: MeterGauge,
    pub markdown_viewer: MarkdownViewer,
    pub file_drop_zone: FileDropZone,
    pub timeline_feed: TimelineFeed,
    pub copy_chip: CopyableCodeChip,
    pub link_button: LinkButton,
    pub json_inspector: JsonTreeInspector,
    pub gauge_strip: RadialGaugeStrip,
    pub compare_matrix: ComparisonMatrix,
    pub pipeline_flow: PipelineFlowDiagram,
    last_search_rect: Rect,
    last_container_rect: Rect,
    last_tab_panel_rect: Rect,
    last_drawer_rect: Rect,
    last_terminal_rect: Rect,
    last_notifications_rect: Rect,
    last_markdown_rect: Rect,
    last_timeline_rect: Rect,
    last_json_rect: Rect,
}

#[cfg(test)]
mod tests;
