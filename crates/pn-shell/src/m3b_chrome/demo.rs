//! Deterministic demo construction of the `M3B` chrome bundle.

use pn_core::Rect;
use pn_layout::FlexDirection;
use pn_sbc::{GLYPH_HEIGHT, SbcThemeId};
use pn_widgets::{
    ActionItem, AlertBanner, AvatarBadge, BreadcrumbSegment, BreadcrumbTrail, ChartBar, CommandBar,
    CommandBarItem, ComparisonMatrix, ComparisonRow, ContextMenu, CopyableCodeChip, DrawerEdge,
    DrawerSheet, FileDropZone, GaugeMetric, GaugeTone, HotkeyRecorder, JsonTreeInspector,
    JsonTreeNode, JsonValueKind, KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, KeyBinding,
    KpiStatCard, LinkButton, LinkTargetKind, LogEntry, LogLevel, LogStreamViewer, MarkdownViewer,
    MenuItem, MeterGauge, MetricBarChart, NotificationCenter, NotificationEntry,
    PipelineFlowDiagram, PipelineStage, PresenceStatus, ProgressMeter, RadialGaugeStrip,
    SearchFilterBar, SelectControl, ShortcutEntry, ShortcutHelpSheet, SplitDivider, StatusSegment,
    StatusToastBar, TabPanelContainer, TabPanelPage, TerminalLine, TerminalLineKind, TerminalPane,
    ThemeCvdPicker, TimelineEvent, TimelineFeed, ToastItem, ToastSeverity, ToggleControl,
    TooltipPopover, TreeNode, TreeView,
};

use super::WorkbenchM3bChrome;
use super::ids::*;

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
}
