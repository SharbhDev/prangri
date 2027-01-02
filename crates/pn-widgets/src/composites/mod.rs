//! Layer 3 composite widgets built from Layer 1 primitives (`ADR-0010`, Milestones `M2`–`M3B`).

pub mod accordion;
pub mod alert_banner;
pub mod assurance;
pub mod bar_chart;
pub mod bento_grid;
pub mod command_bar;
pub mod comparison_matrix;
pub mod context_menu;
pub mod data_table;
pub mod dialog_sheet;
pub mod drawer_sheet;
pub mod empty_state;
pub mod file_drop_zone;
pub mod island_cta;
pub mod json_inspector;
pub mod kanban;
pub mod kit_chat;
pub mod kit_chrome;
pub mod kit_nav;
pub mod log_stream;
pub mod markdown_viewer;
pub mod notification_center;
pub mod pipeline_flow;
pub mod property_inspector;
pub mod search_bar;
pub mod shortcut_sheet;
pub mod split_tab_strip;
pub mod stat_card;
pub mod status_toast;
pub mod tab_panel;
pub mod terminal_pane;
pub mod theme_picker;
pub mod timeline_feed;
pub mod tooltip;
pub mod transfer_list;
pub mod tree_view;
pub mod wizard;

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
pub use alert_banner::{AlertBanner, MAX_ALERT_TEXT_BYTES};
pub use assurance::{
    ASSURANCE_CARD_SCHEMA_VER, ASSURANCE_V1_CAP_BIT, AssuranceBannerColors, AssuranceBannerTone,
    AssuranceBannerViewModel, AssuranceCardError, AssuranceCardExtV1, AssuranceTrustRank,
    EXT_TAG_ASSURANCE_CARD, MAX_ASSURANCE_CARD_EXT_BYTES, MAX_TAINT_ORIGIN_LABEL_BYTES,
    MIN_ASSURANCE_BANNER_APCA_LC_Q16, MIN_ASSURANCE_BODY_APCA_LC_Q16, format_assurance_banner,
};
pub use bar_chart::{ChartBar, MAX_CHART_BARS, MAX_CHART_LABEL_BYTES, MetricBarChart};
pub use bento_grid::{BentoCard, BentoGrid, MAX_BENTO_CARDS, MAX_BENTO_TEXT_BYTES};
pub use command_bar::{
    CommandBar, CommandBarItem, CommandBarItemKind, MAX_COMMAND_BAR_ITEMS, MAX_COMMAND_LABEL_BYTES,
};
pub use comparison_matrix::{
    ComparisonMatrix, ComparisonMode, ComparisonRow, MAX_COMPARE_ROWS, MAX_COMPARE_TEXT_BYTES,
};
pub use context_menu::{ContextMenu, MAX_MENU_ITEMS, MAX_MENU_TEXT_BYTES, MenuItem, MenuItemKind};
pub use data_table::{
    DataTable, MAX_TABLE_CELL_BYTES, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS, SortOrder, TableColumn,
    TableRow,
};
pub use dialog_sheet::{DialogSheet, MAX_DIALOG_TEXT_BYTES};
pub use drawer_sheet::{DrawerEdge, DrawerSheet, MAX_DRAWER_LINES, MAX_DRAWER_TEXT_BYTES};
pub use empty_state::{EmptyStateCard, MAX_EMPTY_STATE_TEXT_BYTES};
pub use file_drop_zone::{
    DropRejectReason, DroppedFile, FileDropZone, MAX_DROP_EXTENSIONS, MAX_DROP_FILES,
    MAX_DROP_NAME_BYTES, format_size_bytes,
};
pub use island_cta::{CtaBadge, IslandCtaCard, MAX_CTA_BADGES, MAX_CTA_TEXT_BYTES};
pub use json_inspector::{
    JsonTreeInspector, JsonTreeNode, JsonValueKind, MAX_JSON_DEPTH, MAX_JSON_NODES,
    MAX_JSON_TEXT_BYTES,
};
pub use kanban::{
    KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, MAX_KANBAN_CARDS, MAX_KANBAN_COLUMNS,
    MAX_KANBAN_TEXT_BYTES,
};
pub use kit_chat::{
    AttachmentCard, ChatBubble, ChatMarker, ChatMessage, CodeBlockPane, MAX_KIT_CHAT_BYTES,
    MAX_KIT_CHAT_ITEMS, MessageScroller, QuestionnaireForm, TracePanel,
};
pub use kit_chrome::{
    AlertDialog, ContentCard, DropdownMenu, HoverCard, MAX_KIT_CHROME_BYTES, MAX_KIT_MENU_ITEMS,
    MenuBar, NavigationMenu, OverlayPopover,
};
pub use kit_nav::{
    AppSidebar, CarouselPager, DatePickerField, ListItemRow, MAX_KIT_NAV_BYTES, MAX_KIT_NAV_ITEMS,
};
pub use log_stream::{LogEntry, LogLevel, LogStreamViewer, MAX_LOG_ENTRIES, MAX_LOG_MESSAGE_BYTES};
pub use markdown_viewer::{
    MAX_MARKDOWN_LINE_BYTES, MAX_MARKDOWN_LINES, MarkdownBlockKind, MarkdownLine, MarkdownViewer,
    parse_markdown_lines,
};
pub use notification_center::{
    MAX_NOTIFICATION_TEXT_BYTES, MAX_NOTIFICATIONS, NotificationCenter, NotificationEntry,
};
pub use pipeline_flow::{
    MAX_PIPELINE_STAGES, MAX_STAGE_TEXT_BYTES, PipelineFlowDiagram, PipelineStage,
};
pub use property_inspector::{
    MAX_INSPECTOR_ROWS, MAX_INSPECTOR_TEXT_BYTES, PropertyEntry, PropertyInspector,
};
pub use search_bar::{MAX_SEARCH_PLACEHOLDER_BYTES, MAX_SEARCH_QUERY_BYTES, SearchFilterBar};
pub use shortcut_sheet::{
    MAX_SHORTCUT_ENTRIES, MAX_SHORTCUT_TEXT_BYTES, ShortcutEntry, ShortcutHelpSheet,
};
pub use split_tab_strip::{
    MAX_SPLIT_TABS, MAX_TAB_LABEL_BYTES, SplitTabLayout, SplitTabStrip, TabItem,
};
pub use stat_card::{KpiStatCard, MAX_STAT_SAMPLES, MAX_STAT_TEXT_BYTES};
pub use status_toast::{
    MAX_STATUS_SEGMENTS, MAX_TOAST_BYTES, MAX_TOASTS, StatusSegment, StatusToastBar, ToastItem,
    ToastSeverity,
};
pub use tab_panel::{
    MAX_PANEL_LINE_BYTES, MAX_PANEL_LINES, MAX_TAB_PANELS, TabPanelContainer, TabPanelPage,
};
pub use terminal_pane::{
    MAX_TERMINAL_LINE_BYTES, MAX_TERMINAL_LINES, TerminalLine, TerminalLineKind, TerminalPane,
};
pub use theme_picker::ThemeCvdPicker;
pub use timeline_feed::{
    MAX_TIMELINE_EVENTS, MAX_TIMELINE_TEXT_BYTES, TimelineEvent, TimelineFeed,
};
pub use tooltip::{MAX_TOOLTIP_BYTES, TooltipPopover};
pub use transfer_list::{
    MAX_TRANSFER_ITEMS, MAX_TRANSFER_LABEL_BYTES, TransferItem, TransferList, TransferSide,
};
pub use tree_view::{MAX_TREE_DEPTH, MAX_TREE_LABEL_BYTES, MAX_TREE_NODES, TreeNode, TreeView};
pub use wizard::{
    MAX_WIZARD_STEPS, MAX_WIZARD_TEXT_BYTES, StepperWizard, WizardOrientation, WizardStep,
    WizardStepStatus,
};
