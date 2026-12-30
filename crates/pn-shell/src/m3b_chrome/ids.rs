//! Stable widget IDs for the workbench `M3B` controls.

use pn_core::WidgetId;
#[cfg(doc)]
use pn_widgets::{
    AlertBanner, AvatarBadge, BreadcrumbTrail, CommandBar, ComparisonMatrix, ContextMenu,
    CopyableCodeChip, DrawerSheet, FileDropZone, HotkeyRecorder, JsonTreeInspector, KanbanBoard,
    KpiStatCard, LinkButton, LogStreamViewer, MarkdownViewer, MeterGauge, MetricBarChart,
    NotificationCenter, PipelineFlowDiagram, ProgressMeter, RadialGaugeStrip, SearchFilterBar,
    SelectControl, ShortcutHelpSheet, SplitDivider, StatusToastBar, TabPanelContainer,
    TerminalPane, ThemeCvdPicker, TimelineFeed, ToggleControl, TooltipPopover, TreeView,
};

/// Stable widget ID for the workbench `M3B` explorer [`TreeView`].
pub const M3B_TREE_ID: WidgetId = WidgetId(5101);
/// Stable widget ID for the workbench `M3B` [`StatusToastBar`].
pub const M3B_STATUS_ID: WidgetId = WidgetId(5102);
/// Stable widget ID for the workbench `M3B` [`ThemeCvdPicker`].
pub const M3B_THEME_PICKER_ID: WidgetId = WidgetId(5103);
/// Stable widget ID for the workbench `M3B` backend [`SelectControl`].
pub const M3B_SELECT_ID: WidgetId = WidgetId(5104);
/// Stable widget ID for the workbench `M3B` strict-mode [`ToggleControl`].
pub const M3B_TOGGLE_ID: WidgetId = WidgetId(5105);
/// Stable widget ID for the workbench `M3B` [`BreadcrumbTrail`].
pub const M3B_BREADCRUMB_ID: WidgetId = WidgetId(5106);
/// Stable widget ID for the workbench `M3B` [`ProgressMeter`].
pub const M3B_PROGRESS_ID: WidgetId = WidgetId(5107);
/// Stable widget ID for the workbench `M3B` [`LogStreamViewer`].
pub const M3B_LOG_STREAM_ID: WidgetId = WidgetId(5108);
/// Stable widget ID for the workbench `M3B` [`ContextMenu`].
pub const M3B_CONTEXT_MENU_ID: WidgetId = WidgetId(5109);
/// Stable widget ID for the workbench `M3B` [`ShortcutHelpSheet`].
pub const M3B_SHORTCUT_SHEET_ID: WidgetId = WidgetId(5110);
/// Stable widget ID for the workbench `M3B` [`AlertBanner`].
pub const M3B_ALERT_BANNER_ID: WidgetId = WidgetId(5111);
/// Stable widget ID for the workbench `M3B` [`SearchFilterBar`].
pub const M3B_SEARCH_BAR_ID: WidgetId = WidgetId(5112);
/// Stable widget ID for the workbench `M3B` [`KpiStatCard`].
pub const M3B_KPI_CARD_ID: WidgetId = WidgetId(5113);
/// Stable widget ID for the workbench `M3B` [`TooltipPopover`].
pub const M3B_TOOLTIP_ID: WidgetId = WidgetId(5114);
/// Stable widget ID for the workbench `M3B` [`SplitDivider`].
pub const M3B_SPLIT_DIVIDER_ID: WidgetId = WidgetId(5115);
/// Stable widget ID for the workbench `M3B` [`TabPanelContainer`].
pub const M3B_TAB_PANEL_ID: WidgetId = WidgetId(5116);
/// Stable widget ID for the workbench `M3B` [`DrawerSheet`].
pub const M3B_DRAWER_SHEET_ID: WidgetId = WidgetId(5400);
/// Stable widget ID for the workbench `M3B` [`TerminalPane`].
pub const M3B_TERMINAL_PANE_ID: WidgetId = WidgetId(5500);
/// Stable widget ID for the workbench `M3B` [`NotificationCenter`].
pub const M3B_NOTIFICATIONS_ID: WidgetId = WidgetId(5600);
/// Stable widget ID for the workbench `M3B` [`MetricBarChart`].
pub const M3B_METRIC_CHART_ID: WidgetId = WidgetId(5800);
/// Stable widget ID for the workbench `M3B` [`HotkeyRecorder`].
pub const M3B_HOTKEY_RECORDER_ID: WidgetId = WidgetId(5900);
/// Stable widget ID for the workbench `M3B` [`KanbanBoard`].
pub const M3B_KANBAN_BOARD_ID: WidgetId = WidgetId(7000);
/// Stable widget ID for the workbench `M3B` [`CommandBar`].
pub const M3B_COMMAND_BAR_ID: WidgetId = WidgetId(7100);
/// Stable widget ID for the workbench `M3B` [`AvatarBadge`].
pub const M3B_AVATAR_BADGE_ID: WidgetId = WidgetId(7200);
/// Stable widget ID for the workbench `M3B` [`MeterGauge`].
pub const M3B_METER_GAUGE_ID: WidgetId = WidgetId(7300);
/// Stable widget ID for the workbench `M3B` [`MarkdownViewer`].
pub const M3B_MARKDOWN_VIEWER_ID: WidgetId = WidgetId(7400);
/// Stable widget ID for the workbench `M3B` [`FileDropZone`].
pub const M3B_FILE_DROP_ZONE_ID: WidgetId = WidgetId(7500);
/// Stable widget ID for the workbench `M3B` [`TimelineFeed`].
pub const M3B_TIMELINE_FEED_ID: WidgetId = WidgetId(7600);
/// Stable widget ID for the workbench `M3B` [`CopyableCodeChip`].
pub const M3B_COPY_CHIP_ID: WidgetId = WidgetId(7700);
/// Stable widget ID for the workbench `M3B` [`LinkButton`].
pub const M3B_LINK_BUTTON_ID: WidgetId = WidgetId(7800);
/// Stable widget ID for the workbench `M3B` [`JsonTreeInspector`].
pub const M3B_JSON_INSPECTOR_ID: WidgetId = WidgetId(7900);
/// Stable widget ID for the workbench `M3B` [`RadialGaugeStrip`].
pub const M3B_GAUGE_STRIP_ID: WidgetId = WidgetId(8000);
/// Stable widget ID for the workbench `M3B` [`ComparisonMatrix`].
pub const M3B_COMPARE_MATRIX_ID: WidgetId = WidgetId(8100);
/// Stable widget ID for the workbench `M3B` [`PipelineFlowDiagram`].
pub const M3B_PIPELINE_FLOW_ID: WidgetId = WidgetId(8200);
