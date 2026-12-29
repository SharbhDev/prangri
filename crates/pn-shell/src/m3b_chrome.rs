//! Optional Milestone `M3B` chrome bundle (Batches 1–12) for [`PrangriWorkbench`](crate::PrangriWorkbench).

use pn_core::{DisplayListError, Rect, WidgetEvent, WidgetId};
use pn_layout::FlexDirection;
use pn_sbc::{GLYPH_HEIGHT, SbcThemeId};
use pn_widgets::{
    ActionItem, AlertBanner, AvatarBadge, BreadcrumbSegment, BreadcrumbTrail, ChartBar, CommandBar,
    CommandBarItem, ComparisonMatrix, ComparisonRow, ContextMenu, CopyableCodeChip, DrawerEdge,
    DrawerSheet, FileDropZone, GaugeMetric, GaugeTone, HotkeyRecorder, JsonTreeInspector,
    JsonTreeNode, JsonValueKind, KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, KeyBinding,
    KpiStatCard, LinkButton, LinkTargetKind, LogEntry, LogLevel, LogStreamViewer, MarkdownViewer,
    MenuItem, MeterGauge, MetricBarChart, NotificationCenter, NotificationEntry, PaintContext,
    PipelineFlowDiagram, PipelineStage, PresenceStatus, ProgressMeter, RadialGaugeStrip,
    SearchFilterBar, SelectControl, ShortcutEntry, ShortcutHelpSheet, SplitDivider, StatusSegment,
    StatusToastBar, SurfaceMetrics, SurfaceProfile, TabPanelContainer, TabPanelPage, TerminalLine,
    TerminalLineKind, TerminalPane, ThemeCvdPicker, TimelineEvent, TimelineFeed, ToastItem,
    ToastSeverity, ToggleControl, TooltipPopover, TreeNode, TreeView, WidgetAction,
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

impl WorkbenchM3bChrome {
    /// Builds deterministic demo chrome seeded with the active `(theme, cvd_safe)` state.
    #[must_use]
    pub fn demo(theme: SbcThemeId, cvd_safe: bool) -> Self {
        let tree = TreeView::new(
            M3B_TREE_ID,
            "Explorer",
            vec![
                TreeNode::branch(5201, None, 0, "prangri", true),
                TreeNode::leaf(5202, Some(0), 1, "pn-core"),
                TreeNode::leaf(5203, Some(0), 1, "pn-widgets"),
                TreeNode::leaf(5204, Some(0), 1, "pn-shell"),
            ],
            GLYPH_HEIGHT as u32,
            96,
        );
        let mut status = StatusToastBar::new(
            M3B_STATUS_ID,
            "Status",
            vec![
                StatusSegment::new(5211, "GATES 23/23", ToastSeverity::Pass),
                StatusSegment::new(5212, "0 Hz", ToastSeverity::Info),
            ],
        );
        status.push_toast(ToastItem::new(
            5213,
            "M3B chrome active",
            ToastSeverity::Info,
            0,
            5_000,
        ));
        let theme_picker = ThemeCvdPicker::new(M3B_THEME_PICKER_ID, "Theme", theme, cvd_safe);
        let backend_select = SelectControl::new(
            M3B_SELECT_ID,
            "Backend",
            "Select backend",
            vec![
                ActionItem::new(5221, "Rust"),
                ActionItem::new(5222, "Shulni"),
            ],
        )
        .with_selected(0);
        let strict_toggle = ToggleControl::checkbox(M3B_TOGGLE_ID, "Strict", true);
        let breadcrumb = BreadcrumbTrail::new(
            M3B_BREADCRUMB_ID,
            "Path",
            vec![
                BreadcrumbSegment::new(5231, "prangri"),
                BreadcrumbSegment::new(5232, "crates"),
                BreadcrumbSegment::new(5233, "pn-widgets"),
            ],
        );
        let mut progress = ProgressMeter::new(M3B_PROGRESS_ID, "Gates", 10_000);
        for sample in [5_000u16, 7_500, 9_000, 10_000] {
            progress.push_sample(sample);
        }
        let mut log_stream =
            LogStreamViewer::new(M3B_LOG_STREAM_ID, "Logs", GLYPH_HEIGHT as u32, 48);
        log_stream.push_entry(LogEntry::new(5241, 0, LogLevel::Info, "pn-shell", "ready"));
        log_stream.push_entry(LogEntry::new(
            5242,
            10,
            LogLevel::Info,
            "pn-core",
            "0 Hz idle",
        ));
        let context_menu = ContextMenu::new(
            M3B_CONTEXT_MENU_ID,
            "Actions",
            vec![
                MenuItem::action(5251, "Run Gates").with_shortcut("Ctrl+G"),
                MenuItem::separator(5252),
                MenuItem::action(5253, "Shortcuts").with_shortcut("?"),
            ],
            16,
            24,
            false,
        );
        let shortcut_sheet = ShortcutHelpSheet::new(
            M3B_SHORTCUT_SHEET_ID,
            "Shortcuts",
            vec![
                ShortcutEntry::new(5261, "Nav", "Ctrl+P", "Open Palette"),
                ShortcutEntry::new(5262, "Safety", "Esc", "Close Modal"),
                ShortcutEntry::new(5263, "Logs", "End", "Follow Tail"),
            ],
            GLYPH_HEIGHT as u32,
            96,
            false,
        );
        let alert_banner = AlertBanner::new(
            M3B_ALERT_BANNER_ID,
            ToastSeverity::Info,
            "Catalog",
            "Catalog 78/78 ready",
        )
        .with_dismissible(true);
        let search_bar = SearchFilterBar::new(M3B_SEARCH_BAR_ID, "Filter", "Filter crates...")
            .with_matches(1, 4);
        let mut kpi_card = KpiStatCard::new(M3B_KPI_CARD_ID, "Catalog", "78", ToastSeverity::Pass)
            .with_unit("/78")
            .with_delta_bps(0);
        for sample in [3_300u16, 4_800, 7_500, 10_000] {
            kpi_card.push_sample(sample);
        }
        let tooltip =
            TooltipPopover::new(M3B_TOOLTIP_ID, "Hint", "0 Hz idle dormancy", 24, 48, false);
        let split_divider = SplitDivider::new(
            M3B_SPLIT_DIVIDER_ID,
            "Rail Split",
            FlexDirection::Row,
            2_800,
            6,
        );
        let tab_panel = TabPanelContainer::new(
            M3B_TAB_PANEL_ID,
            "Inspector",
            vec![
                TabPanelPage::new(
                    5271,
                    "Gates",
                    vec!["23/23 pass".to_owned(), "0 Hz idle".to_owned()],
                ),
                TabPanelPage::new(
                    5272,
                    "Surface",
                    vec!["6 surfaces".to_owned(), "78/78 catalog".to_owned()],
                ),
            ],
        );
        let drawer_sheet = DrawerSheet::new(
            M3B_DRAWER_SHEET_ID,
            DrawerEdge::Right,
            "Details",
            vec!["78/78 catalog".to_owned(), "0 Hz idle".to_owned()],
            180,
            false,
        )
        .with_action("Close");
        let mut terminal_pane =
            TerminalPane::new(M3B_TERMINAL_PANE_ID, "Console", GLYPH_HEIGHT as u32, 64);
        terminal_pane.push_line(TerminalLine::new(
            5281,
            TerminalLineKind::Command,
            "srx-gui gates",
        ));
        terminal_pane.push_line(TerminalLine::new(
            5282,
            TerminalLineKind::Output,
            "23/23 pass",
        ));
        let mut notifications =
            NotificationCenter::new(M3B_NOTIFICATIONS_ID, "Inbox", GLYPH_HEIGHT as u32, 64);
        notifications.push(NotificationEntry::new(
            5291,
            ToastSeverity::Pass,
            "Catalog",
            "78/78 verified",
            0,
        ));
        notifications.push(
            NotificationEntry::new(5292, ToastSeverity::Info, "Idle", "0 Hz dormant", 1)
                .with_read(true),
        );
        let metric_chart = MetricBarChart::new(
            M3B_METRIC_CHART_ID,
            "Frame",
            vec![
                ChartBar::new(5301, "SBC", 12, ToastSeverity::Pass),
                ChartBar::new(5302, "Desk", 38, ToastSeverity::Info),
            ],
        )
        .with_unit("us");
        let hotkey_recorder = HotkeyRecorder::new(
            M3B_HOTKEY_RECORDER_ID,
            "Palette",
            Some(KeyBinding::new(true, false, true, false, "P")),
        );
        let kanban_board = KanbanBoard::new(
            M3B_KANBAN_BOARD_ID,
            "Tasks",
            vec![
                KanbanColumn::new(
                    5311,
                    "Next",
                    vec![KanbanCard::new(5312, "Verify", KanbanPriority::P1)],
                ),
                KanbanColumn::new(
                    5313,
                    "Done",
                    vec![KanbanCard::new(5314, "Ship", KanbanPriority::P2)],
                ),
            ],
        );
        let command_bar = CommandBar::new(
            M3B_COMMAND_BAR_ID,
            "Commands",
            vec![
                CommandBarItem::button(5321, "Run").with_shortcut("F5"),
                CommandBarItem::separator(5322),
                CommandBarItem::toggle(5323, "Pin", false),
            ],
        );
        let avatar_badge = AvatarBadge::new(
            M3B_AVATAR_BADGE_ID,
            "Sarvex Jatasra",
            PresenceStatus::Online,
        )
        .with_subtitle("Lead")
        .with_interactive(true);
        let meter_gauge = MeterGauge::new(M3B_METER_GAUGE_ID, "CPU", 0, 100, 38)
            .with_unit("%")
            .with_thresholds(50, 80, 20);
        let md_source = concat!(
            "# Prangri\n",
            "- 78/78 catalog\n",
            "- 0 Hz idle\n",
            "> Band 2 sealed\n",
            "- 6 surfaces\n",
            "- Desktop\n",
            "- Web\n",
            "- Mobile\n",
            "- Tablet\n",
            "- TV 10ft\n",
            "- SBC 512 MiB\n",
            "- Zero third-party deps\n",
            "- Pure Rust"
        );
        let markdown_viewer = MarkdownViewer::new(
            M3B_MARKDOWN_VIEWER_ID,
            "Notes",
            md_source,
            GLYPH_HEIGHT as u32,
            64,
        );
        let mut file_drop_zone = FileDropZone::new(M3B_FILE_DROP_ZONE_ID, "Uploads")
            .with_allowed_extensions(["toml", "md", "rs"]);
        let _ = file_drop_zone.try_add_file(5331, "tokens.toml", 2_048);
        let timeline_feed = TimelineFeed::new(
            M3B_TIMELINE_FEED_ID,
            "Activity",
            vec![
                TimelineEvent::new(5341, ToastSeverity::Pass, "12:00", "ci", "78/78 verified"),
                TimelineEvent::new(5342, ToastSeverity::Info, "12:01", "pn", "0 Hz idle"),
                TimelineEvent::new(5343, ToastSeverity::Warn, "12:02", "gate", "audit ready"),
            ],
            GLYPH_HEIGHT as u32,
            64,
        );
        let copy_chip = CopyableCodeChip::new(M3B_COPY_CHIP_ID, "API Key", "sk-demo-1234567890")
            .with_masked(true);
        let link_button = LinkButton::new(
            M3B_LINK_BUTTON_ID,
            "Docs",
            "https://prangri.dev/docs",
            LinkTargetKind::Docs,
        );
        let json_inspector = JsonTreeInspector::new(
            M3B_JSON_INSPECTOR_ID,
            "Config",
            vec![
                JsonTreeNode::container(5351, None, 0, "prangri", JsonValueKind::Object, true),
                JsonTreeNode::leaf(5352, Some(0), 1, "catalog", JsonValueKind::Number, "78"),
                JsonTreeNode::leaf(5353, Some(0), 1, "idle", JsonValueKind::String, "0Hz"),
            ],
            GLYPH_HEIGHT as u32,
            48,
        );
        let gauge_strip = RadialGaugeStrip::new(
            M3B_GAUGE_STRIP_ID,
            "Budgets",
            vec![
                GaugeMetric::new(5361, "0 Hz", "Idle", "Dormant", 100, GaugeTone::Ok),
                GaugeMetric::new(5362, "0 B", "JS", "Pure", 100, GaugeTone::Accent),
            ],
        );
        let compare_matrix = ComparisonMatrix::new(
            M3B_COMPARE_MATRIX_ID,
            "Compare",
            "Legacy",
            "Prangri",
            vec![ComparisonRow::new(
                5371,
                "RAM",
                "180 MiB",
                22,
                "32 MiB",
                94,
                "-82%",
                GaugeTone::Ok,
            )],
        )
        .with_evidence("Source", "78/78 verified");
        let pipeline_flow = PipelineFlowDiagram::new(
            M3B_PIPELINE_FLOW_ID,
            "Flow",
            vec![
                PipelineStage::new(5381, "01", "Spec", "ADR-0010", GaugeTone::Info),
                PipelineStage::new(5382, "02", "Build", "pn-web", GaugeTone::Accent),
                PipelineStage::new(5383, "03", "Ship", "78/78", GaugeTone::Ok),
            ],
        );
        Self {
            tree,
            status,
            theme_picker,
            backend_select,
            strict_toggle,
            breadcrumb,
            progress,
            log_stream,
            context_menu,
            shortcut_sheet,
            alert_banner,
            search_bar,
            kpi_card,
            tooltip,
            split_divider,
            tab_panel,
            drawer_sheet,
            terminal_pane,
            notifications,
            metric_chart,
            hotkey_recorder,
            kanban_board,
            command_bar,
            avatar_badge,
            meter_gauge,
            markdown_viewer,
            file_drop_zone,
            timeline_feed,
            copy_chip,
            link_button,
            json_inspector,
            gauge_strip,
            compare_matrix,
            pipeline_flow,
            last_search_rect: Rect::new(0, 0, 180, 20),
            last_container_rect: Rect::new(0, 0, 640, 360),
            last_tab_panel_rect: Rect::new(0, 0, 180, 48),
            last_drawer_rect: Rect::new(0, 0, 640, 360),
            last_terminal_rect: Rect::new(0, 0, 120, 80),
            last_notifications_rect: Rect::new(0, 0, 120, 80),
            last_markdown_rect: Rect::new(0, 0, 140, 64),
            last_timeline_rect: Rect::new(0, 0, 140, 64),
            last_json_rect: Rect::new(0, 0, 140, 54),
        }
    }

    /// Closes all transient Band-1 popups and reverts uncommitted drags inside this chrome bundle.
    pub fn close_popups(&mut self) {
        let _ = self.backend_select.close();
        self.context_menu.set_open(false);
        self.shortcut_sheet.set_open(false);
        self.tooltip.set_open(false);
        self.drawer_sheet.set_open(false);
        self.hotkey_recorder.cancel_recording();
        self.split_divider.revert_drag();
    }

    /// Dispatches a normalized [`WidgetEvent`] across the thirty-four `M3B` controls.
    ///
    /// Use [`Self::handle_event_guarded`] when an active `TrustedChrome` safety modal owns focus.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        let metrics = SurfaceMetrics::for_profile(
            SurfaceProfile::Desktop,
            self.theme_picker.selected_theme(),
        );
        if matches!(event, WidgetEvent::FocusChanged { .. }) {
            let results = [
                self.tooltip.handle_event(event),
                self.shortcut_sheet.handle_event(event),
                self.context_menu.handle_event(event),
                self.drawer_sheet
                    .handle_event(event, self.last_drawer_rect, metrics),
                self.alert_banner.handle_event(event),
                self.command_bar.handle_event(event),
                self.avatar_badge.handle_event(event),
                self.markdown_viewer
                    .handle_event(event, self.last_markdown_rect, metrics),
                self.file_drop_zone.handle_event(event),
                self.timeline_feed
                    .handle_event(event, self.last_timeline_rect, metrics),
                self.copy_chip.handle_event(event),
                self.link_button.handle_event(event),
                self.json_inspector
                    .handle_event(event, self.last_json_rect, metrics),
                self.compare_matrix.handle_event(event),
                self.pipeline_flow.handle_event(event),
                self.search_bar.handle_event(event, self.last_search_rect),
                self.split_divider
                    .handle_event(event, self.last_container_rect),
                self.tab_panel
                    .handle_event(event, self.last_tab_panel_rect, metrics),
                self.hotkey_recorder.handle_event(event),
                self.terminal_pane
                    .handle_event(event, self.last_terminal_rect, metrics),
                self.notifications
                    .handle_event(event, self.last_notifications_rect, metrics),
                self.metric_chart.handle_event(event),
                self.kanban_board.handle_event(event),
                self.kpi_card.handle_event(event),
                self.strict_toggle.handle_event(event),
                self.backend_select.handle_event(event),
                self.breadcrumb.handle_event(event),
                self.tree.handle_event(event),
                self.theme_picker.handle_event(event),
                self.log_stream.handle_event(event),
                self.status.handle_event(event),
            ];
            return if results.into_iter().any(|a| a != WidgetAction::None) {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        macro_rules! dispatch_first {
            ($($expr:expr),+ $(,)?) => {{
                $(
                    let action = $expr;
                    if action != WidgetAction::None {
                        return action;
                    }
                )+
                WidgetAction::None
            }};
        }
        dispatch_first!(
            self.tooltip.handle_event(event),
            self.shortcut_sheet.handle_event(event),
            self.context_menu.handle_event(event),
            self.drawer_sheet
                .handle_event(event, self.last_drawer_rect, metrics),
            self.alert_banner.handle_event(event),
            self.command_bar.handle_event(event),
            self.avatar_badge.handle_event(event),
            self.markdown_viewer
                .handle_event(event, self.last_markdown_rect, metrics),
            self.file_drop_zone.handle_event(event),
            self.timeline_feed
                .handle_event(event, self.last_timeline_rect, metrics),
            self.copy_chip.handle_event(event),
            self.link_button.handle_event(event),
            self.json_inspector
                .handle_event(event, self.last_json_rect, metrics),
            self.compare_matrix.handle_event(event),
            self.pipeline_flow.handle_event(event),
            self.search_bar.handle_event(event, self.last_search_rect),
            self.split_divider
                .handle_event(event, self.last_container_rect),
            self.tab_panel
                .handle_event(event, self.last_tab_panel_rect, metrics),
            self.hotkey_recorder.handle_event(event),
            self.terminal_pane
                .handle_event(event, self.last_terminal_rect, metrics),
            self.notifications
                .handle_event(event, self.last_notifications_rect, metrics),
            self.metric_chart.handle_event(event),
            self.kanban_board.handle_event(event),
            self.kpi_card.handle_event(event),
            self.strict_toggle.handle_event(event),
            self.backend_select.handle_event(event),
            self.breadcrumb.handle_event(event),
            self.tree.handle_event(event),
            self.theme_picker.handle_event(event),
            self.log_stream.handle_event(event),
            self.status.handle_event(event),
        )
    }

    /// Returns the earliest toast expiry deadline in milliseconds, or `None` when idle (`0 Hz`).
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        self.status.next_deadline_ms()
    }

    /// Drops expired toasts at monotonic `now_ms`, returning `true` if state changed.
    pub fn prune_expired(&mut self, now_ms: u64) -> bool {
        self.status.prune_expired(now_ms)
    }

    /// Paints status/toast bar, `Rail`-scoped `M3B` controls, divider, and unsealed popups (`0` Band 2).
    pub fn paint(
        &mut self,
        ctx: &mut PaintContext<'_>,
        width: u32,
        height: u32,
        hdr_h: u32,
        rail_rect: Option<Rect>,
        safety_modal_active: bool,
    ) -> Result<(), DisplayListError> {
        let cell_h = GLYPH_HEIGHT as u32;
        let max_strip = height.saturating_sub(hdr_h);
        let strip_h = if safety_modal_active {
            cell_h.min(max_strip)
        } else {
            cell_h.saturating_mul(2).saturating_add(4).min(max_strip)
        };
        let hdr_y = i32::try_from(hdr_h).unwrap_or(i32::MAX);
        if strip_h > 0 {
            let strip_y = i32::try_from(height.saturating_sub(strip_h)).unwrap_or(i32::MAX);
            self.status
                .paint(ctx, Rect::new(0, strip_y, width, strip_h))?;
        }

        let vp_h = height.saturating_sub(hdr_h.saturating_add(strip_h));
        self.last_container_rect = Rect::new(0, hdr_y, width, vp_h);
        self.last_search_rect = Rect::new(0, 0, 0, 0);
        self.last_tab_panel_rect = Rect::new(0, 0, 0, 0);
        self.last_drawer_rect = Rect::new(0, 0, 0, 0);
        self.last_terminal_rect = Rect::new(0, 0, 0, 0);
        self.last_notifications_rect = Rect::new(0, 0, 0, 0);
        self.last_markdown_rect = Rect::new(0, 0, 0, 0);
        self.last_timeline_rect = Rect::new(0, 0, 0, 0);
        self.last_json_rect = Rect::new(0, 0, 0, 0);
        let mut divider_right_x = 0i32;

        if let Some(rail) = rail_rect {
            let status_top = i32::try_from(height.saturating_sub(strip_h)).unwrap_or(i32::MAX);
            let rail_bottom = rail
                .y
                .saturating_add(i32::try_from(rail.height).unwrap_or(i32::MAX))
                .min(status_top);
            let avail_h = rail_bottom.saturating_sub(rail.y);
            if avail_h > 16 && rail.width > 0 {
                let avail_u32 = avail_h as u32;
                let mut cursor_y = rail.y;
                let mut rem_h = avail_u32;

                // BreadcrumbTrail header row.
                if rem_h >= cell_h {
                    let crumb_h = cell_h.saturating_add(2).min(rem_h);
                    self.breadcrumb
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, crumb_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(crumb_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(crumb_h);
                }

                // SearchFilterBar row.
                if rem_h >= cell_h {
                    let search_h = cell_h.saturating_add(4).min(rem_h);
                    let search_rect = Rect::new(rail.x, cursor_y, rail.width, search_h);
                    self.last_search_rect = search_rect;
                    self.search_bar.paint(ctx, search_rect)?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(search_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(search_h);
                }

                // Explorer TreeView (~17% of rail height).
                if rem_h >= cell_h {
                    let tree_h = (avail_u32 * 17 / 100).max(cell_h).min(rem_h);
                    self.tree
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, tree_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(tree_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(tree_h);
                }

                // ProgressMeter row.
                if rem_h >= cell_h {
                    let meter_h = cell_h.saturating_add(8).min(rem_h);
                    self.progress
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, meter_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(meter_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(meter_h);
                }

                // Strict-mode ToggleControl.
                if rem_h >= cell_h {
                    let toggle_h = cell_h.saturating_add(2).min(rem_h);
                    self.strict_toggle
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, toggle_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(toggle_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(toggle_h);
                }

                // ThemeCvdPicker.
                if rem_h >= cell_h {
                    let picker_h = cell_h.saturating_mul(2).min(rem_h);
                    self.theme_picker
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, picker_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(picker_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(picker_h);
                }

                // Backend SelectControl.
                if rem_h >= cell_h {
                    let select_h = cell_h.saturating_mul(2).min(rem_h);
                    self.backend_select
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, select_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(select_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(select_h);
                }

                // KpiStatCard summary.
                if rem_h >= cell_h {
                    let kpi_h = cell_h.saturating_mul(2).saturating_add(8).min(rem_h);
                    self.kpi_card
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, kpi_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(kpi_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(kpi_h);
                }

                // Split remaining height between LogStreamViewer and TabPanelContainer.
                if rem_h >= cell_h {
                    let tab_reserve = if rem_h >= cell_h.saturating_mul(2) {
                        rem_h / 2
                    } else {
                        rem_h
                    };
                    let log_h = rem_h.saturating_sub(tab_reserve);
                    if log_h >= cell_h {
                        self.log_stream
                            .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, log_h))?;
                        cursor_y = cursor_y.saturating_add(i32::try_from(log_h).unwrap_or(0));
                        rem_h = rem_h.saturating_sub(log_h);
                    }
                    if rem_h >= cell_h {
                        let tab_rect = Rect::new(rail.x, cursor_y, rail.width, rem_h);
                        self.last_tab_panel_rect = tab_rect;
                        self.tab_panel.paint(ctx, tab_rect)?;
                    }
                }

                let rail_right = rail
                    .x
                    .saturating_add(i32::try_from(rail.width).unwrap_or(i32::MAX));
                let width_i32 = i32::try_from(width).unwrap_or(i32::MAX);
                if rail_right < width_i32 {
                    let div_w = 6u32.min(width_i32.saturating_sub(rail_right) as u32);
                    if div_w > 0 {
                        self.split_divider
                            .paint(ctx, Rect::new(rail_right, rail.y, div_w, avail_u32))?;
                        divider_right_x =
                            rail_right.saturating_add(i32::try_from(div_w).unwrap_or(0));
                    }
                }
            }
        }

        if !safety_modal_active && !ctx.is_safety_sealed() && vp_h > 0 && width > 0 {
            let vp = Rect::new(0, hdr_y, width, vp_h);
            let width_i32 = i32::try_from(width).unwrap_or(i32::MAX);
            let banner_w = width_i32.saturating_sub(divider_right_x).max(0) as u32;
            let banner_h = cell_h.saturating_add(4).min(vp_h);
            if banner_w >= 80 && banner_h > 0 {
                self.alert_banner
                    .paint(ctx, Rect::new(divider_right_x, hdr_y, banner_w, banner_h))?;
            }
            let after_banner_y = hdr_y.saturating_add(i32::try_from(banner_h).unwrap_or(0));
            let rem_after_banner = vp_h.saturating_sub(banner_h);
            let cmd_h = if banner_w >= 80 && rem_after_banner >= cell_h {
                let h = cell_h.saturating_add(4).min(rem_after_banner);
                self.command_bar
                    .paint(ctx, Rect::new(divider_right_x, after_banner_y, banner_w, h))?;
                h
            } else {
                0
            };
            let body_y = after_banner_y.saturating_add(i32::try_from(cmd_h).unwrap_or(0));
            let body_h = rem_after_banner.saturating_sub(cmd_h);
            if banner_w >= 160 && body_h >= cell_h.saturating_mul(3).saturating_add(8) {
                let dock_h = (body_h * 3 / 5).min(156);
                let top_band_h = body_h.saturating_sub(dock_h);
                if top_band_h >= cell_h.saturating_mul(2).saturating_add(6) {
                    let c0 = banner_w / 3;
                    let c1 = banner_w / 3;
                    let c2 = banner_w.saturating_sub(c0.saturating_mul(2));
                    let x0 = divider_right_x;
                    let x1 = x0.saturating_add(i32::try_from(c0).unwrap_or(i32::MAX));
                    let x2 = x1.saturating_add(i32::try_from(c1).unwrap_or(i32::MAX));
                    let row_a_h = cell_h.saturating_add(4).min(top_band_h);
                    self.copy_chip
                        .paint(ctx, Rect::new(x0, body_y, c0, row_a_h))?;
                    self.link_button
                        .paint(ctx, Rect::new(x1, body_y, c1, row_a_h))?;
                    self.gauge_strip
                        .paint(ctx, Rect::new(x2, body_y, c2, row_a_h))?;
                    let row_b_y = body_y
                        .saturating_add(i32::try_from(row_a_h.saturating_add(2)).unwrap_or(0));
                    let row_b_h = top_band_h.saturating_sub(row_a_h.saturating_add(2));
                    if row_b_h >= cell_h {
                        let json_rect = Rect::new(x0, row_b_y, c0, row_b_h);
                        self.last_json_rect = json_rect;
                        self.json_inspector.paint(ctx, json_rect)?;
                        self.compare_matrix
                            .paint(ctx, Rect::new(x1, row_b_y, c1, row_b_h))?;
                        self.pipeline_flow
                            .paint(ctx, Rect::new(x2, row_b_y, c2, row_b_h))?;
                    }
                }
                let dock_y = body_y
                    .saturating_add(i32::try_from(body_h.saturating_sub(dock_h)).unwrap_or(0));
                let top_h = cell_h.saturating_add(8).min(dock_h);
                let hk_w = banner_w / 2;
                let gauge_w = banner_w / 4;
                let avatar_w = banner_w.saturating_sub(hk_w.saturating_add(gauge_w));
                let gauge_x =
                    divider_right_x.saturating_add(i32::try_from(hk_w).unwrap_or(i32::MAX));
                let avatar_x = gauge_x.saturating_add(i32::try_from(gauge_w).unwrap_or(i32::MAX));
                self.hotkey_recorder
                    .paint(ctx, Rect::new(divider_right_x, dock_y, hk_w, top_h))?;
                self.meter_gauge
                    .paint(ctx, Rect::new(gauge_x, dock_y, gauge_w, top_h))?;
                self.avatar_badge
                    .paint(ctx, Rect::new(avatar_x, dock_y, avatar_w, top_h))?;
                let grid_y =
                    dock_y.saturating_add(i32::try_from(top_h.saturating_add(2)).unwrap_or(0));
                let grid_h = dock_h.saturating_sub(top_h.saturating_add(2));
                if grid_h >= cell_h.saturating_mul(4).saturating_add(2) {
                    let row0_h = (grid_h.saturating_sub(2)) / 2;
                    let col_w = banner_w / 4;
                    let col0_x = divider_right_x;
                    let col1_x = col0_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col2_x = col1_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_x = col2_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_w = banner_w.saturating_sub(col_w.saturating_mul(3));
                    let terminal_rect = Rect::new(col0_x, grid_y, col_w, row0_h);
                    let notif_rect = Rect::new(col1_x, grid_y, col_w, row0_h);
                    self.last_terminal_rect = terminal_rect;
                    self.last_notifications_rect = notif_rect;
                    self.terminal_pane.paint(ctx, terminal_rect)?;
                    self.notifications.paint(ctx, notif_rect)?;
                    self.metric_chart
                        .paint(ctx, Rect::new(col2_x, grid_y, col_w, row0_h))?;
                    self.kanban_board
                        .paint(ctx, Rect::new(col3_x, grid_y, col3_w, row0_h))?;

                    let row1_y =
                        grid_y.saturating_add(i32::try_from(row0_h.saturating_add(2)).unwrap_or(0));
                    let row1_h = grid_h.saturating_sub(row0_h.saturating_add(2));
                    let col3_a = banner_w / 3;
                    let col3_b = banner_w / 3;
                    let col3_c = banner_w.saturating_sub(col3_a.saturating_mul(2));
                    let md_x = divider_right_x;
                    let drop_x = md_x.saturating_add(i32::try_from(col3_a).unwrap_or(i32::MAX));
                    let tl_x = drop_x.saturating_add(i32::try_from(col3_b).unwrap_or(i32::MAX));
                    let md_rect = Rect::new(md_x, row1_y, col3_a, row1_h);
                    let tl_rect = Rect::new(tl_x, row1_y, col3_c, row1_h);
                    self.last_markdown_rect = md_rect;
                    self.last_timeline_rect = tl_rect;
                    self.markdown_viewer.paint(ctx, md_rect)?;
                    self.file_drop_zone
                        .paint(ctx, Rect::new(drop_x, row1_y, col3_b, row1_h))?;
                    self.timeline_feed.paint(ctx, tl_rect)?;
                } else if grid_h >= cell_h.saturating_mul(2) {
                    let col_w = banner_w / 4;
                    let col0_x = divider_right_x;
                    let col1_x = col0_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col2_x = col1_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_x = col2_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_w = banner_w.saturating_sub(col_w.saturating_mul(3));
                    let terminal_rect = Rect::new(col0_x, grid_y, col_w, grid_h);
                    let notif_rect = Rect::new(col1_x, grid_y, col_w, grid_h);
                    self.last_terminal_rect = terminal_rect;
                    self.last_notifications_rect = notif_rect;
                    self.terminal_pane.paint(ctx, terminal_rect)?;
                    self.notifications.paint(ctx, notif_rect)?;
                    self.metric_chart
                        .paint(ctx, Rect::new(col2_x, grid_y, col_w, grid_h))?;
                    self.kanban_board
                        .paint(ctx, Rect::new(col3_x, grid_y, col3_w, grid_h))?;
                }
            }
            self.last_drawer_rect = vp;
            self.drawer_sheet.paint(ctx, vp)?;
            self.tooltip.paint(ctx, vp)?;
            self.context_menu.paint(ctx, vp)?;
            self.shortcut_sheet.paint(ctx, vp)?;
        }
        Ok(())
    }

    /// Clips an untrusted slot rectangle against active `TrustedChrome` modal bounds (`PN-ASSURE-01`).
    #[must_use]
    pub fn clip_untrusted_slot(slot: Rect, trusted_bounds: &[Rect]) -> Option<Rect> {
        pn_core::clip_untrusted_rect_against_trusted(slot, trusted_bounds)
    }

    /// Drops untrusted chrome events while a `TrustedChrome` safety modal is active (`PN-ASSURE-01`).
    pub fn handle_event_guarded(
        &mut self,
        event: &WidgetEvent,
        safety_modal_active: bool,
    ) -> WidgetAction {
        if safety_modal_active {
            return WidgetAction::None;
        }
        self.handle_event(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pn_assure_01_m3b_chrome_blocks_untrusted_events_when_safety_modal_active() {
        let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::SharbhDark, true);
        let focus_ev = WidgetEvent::FocusChanged {
            focused: Some(WidgetId(1)),
        };
        assert_eq!(
            chrome.handle_event_guarded(&focus_ev, true),
            WidgetAction::None
        );
        let modal = Rect::new(10, 10, 200, 100);
        assert_eq!(
            WorkbenchM3bChrome::clip_untrusted_slot(Rect::new(20, 20, 50, 50), &[modal]),
            None
        );
        assert_eq!(
            WorkbenchM3bChrome::clip_untrusted_slot(Rect::new(250, 10, 50, 50), &[modal]),
            Some(Rect::new(250, 10, 50, 50))
        );
    }
}
