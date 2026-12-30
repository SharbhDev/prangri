//! `M3B` scenes: batches 7 to 12.

use std::collections::BTreeSet;

use super::{
    ShowcaseSceneResult,
    harness::{SceneFrame, SceneSpec, finish_scene},
};
use pn_core::{AriaMirrorBuilder, Rect, SrxDisplayList, WidgetId};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    AvatarBadge, CalendarDate, CalendarGrid, ChartBar, ColorSwatch, ColorSwatchPicker, DrawerEdge,
    DrawerSheet, FileDropZone, HitMap, HotkeyRecorder, KanbanBoard, KanbanCard, KanbanColumn,
    KanbanPriority, KeyBinding, MarkdownViewer, MetricBarChart, NotificationCenter,
    NotificationEntry, PaintContext, PinCodeInput, PresenceStatus, RatingControl, RenderContext,
    SkeletonPlaceholder, SkeletonVariant, SurfaceProfile, TerminalLine, TerminalLineKind,
    TerminalPane, TimeInput, TimeValue, ToastSeverity,
};

pub(super) fn scene_desktop_m3b_batch7(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let cal = CalendarGrid::new(WidgetId(12001), "Cal", CalendarDate::new(2026, 12, 28));
    let picker = ColorSwatchPicker::new(
        WidgetId(12002),
        "Swatches",
        vec![
            ColorSwatch::new(1, "Cyan", 0xFF38_BDF8),
            ColorSwatch::new(2, "Green", 0xFF4A_DE80),
            ColorSwatch::new(3, "Amber", 0xFFFB_BF24),
            ColorSwatch::new(4, "Rose", 0xFFFB_7185),
        ],
        2,
    )
    .with_selected(0);
    let mut drawer = DrawerSheet::new(
        WidgetId(12003),
        DrawerEdge::Right,
        "Drawer",
        vec!["line 1".to_owned(), "line 2".to_owned()],
        92,
        true,
    )
    .with_action("Done");
    let mut term = TerminalPane::new(WidgetId(12004), "TTY", 16, 48);
    term.push_line(TerminalLine::new(
        1,
        TerminalLineKind::Command,
        "cargo test",
    ));
    term.push_line(TerminalLine::new(2, TerminalLineKind::Output, "ok 53/53"));
    let board = KanbanBoard::new(
        WidgetId(12005),
        "Board",
        vec![
            KanbanColumn::new(
                1,
                "Todo",
                vec![KanbanCard::new(1, "Verify", KanbanPriority::P1)],
            ),
            KanbanColumn::new(
                2,
                "Done",
                vec![KanbanCard::new(2, "Ship", KanbanPriority::P2)],
            ),
        ],
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        cal.paint(&mut ctx, Rect::new(4, 4, 152, 86))
            .map_err(|e| e.to_string())?;
        picker
            .paint(&mut ctx, Rect::new(160, 4, 156, 46))
            .map_err(|e| e.to_string())?;
        term.paint(&mut ctx, Rect::new(4, 94, 152, 82))
            .map_err(|e| e.to_string())?;
        board
            .paint(&mut ctx, Rect::new(160, 54, 156, 122))
            .map_err(|e| e.to_string())?;
        drawer
            .paint(&mut ctx, Rect::new(212, 54, 104, 122))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch7",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.calendar_grid",
                "controls.color_swatch_picker",
                "composites.drawer_sheet",
                "composites.terminal_pane",
                "composites.kanban_board",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_m3b_batch8(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let time = TimeInput::new(WidgetId(13001), "Time", TimeValue::new(14, 30, 0));
    let rating = RatingControl::new(WidgetId(13002), "Score", 5, 4);
    let hotkey = HotkeyRecorder::new(
        WidgetId(13003),
        "Key",
        Some(KeyBinding::new(true, false, true, false, "P")),
    );
    let mut inbox = NotificationCenter::new(WidgetId(13004), "Inbox", 16, 48);
    inbox.push(NotificationEntry::new(
        1,
        ToastSeverity::Pass,
        "Build",
        "58/58 ok",
        100,
    ));
    inbox.push(NotificationEntry::new(
        2,
        ToastSeverity::Warn,
        "Gate",
        "Check",
        200,
    ));
    let chart = MetricBarChart::new(
        WidgetId(13005),
        "Ops",
        vec![
            ChartBar::new(1, "SBC", 12, ToastSeverity::Pass),
            ChartBar::new(2, "Desk", 38, ToastSeverity::Info),
            ChartBar::new(3, "Web", 24, ToastSeverity::Warn),
        ],
    )
    .with_unit("us");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        time.paint(&mut ctx, Rect::new(4, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        rating
            .paint(&mut ctx, Rect::new(162, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        hotkey
            .paint(&mut ctx, Rect::new(4, 32, 312, 24))
            .map_err(|e| e.to_string())?;
        inbox
            .paint(&mut ctx, Rect::new(4, 60, 154, 116))
            .map_err(|e| e.to_string())?;
        chart
            .paint(&mut ctx, Rect::new(162, 60, 154, 116))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch8",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.time_input",
                "controls.rating_control",
                "controls.hotkey_recorder",
                "composites.notification_center",
                "composites.metric_bar_chart",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_m3b_batch9(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let pin = PinCodeInput::new(WidgetId(14001), "PIN", 4);
    let avatar = AvatarBadge::new(WidgetId(14002), "Sarvex", PresenceStatus::Online)
        .with_subtitle("Lead")
        .with_interactive(true);
    let skel = SkeletonPlaceholder::new(WidgetId(14003), "Load", SkeletonVariant::Lines, 3);
    let mut md = MarkdownViewer::new(
        WidgetId(14004),
        "Docs",
        "# Prangri\n- 63/63 widgets\n> 0 Hz idle",
        16,
        56,
    );
    let mut drop_zone = FileDropZone::new(WidgetId(14005), "Files");
    let _ = drop_zone.try_add_file(1, "tokens.toml", 2_048);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        pin.paint(&mut ctx, Rect::new(4, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        avatar
            .paint(&mut ctx, Rect::new(162, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        skel.paint(&mut ctx, Rect::new(4, 32, 312, 54))
            .map_err(|e| e.to_string())?;
        md.paint(&mut ctx, Rect::new(4, 90, 154, 86))
            .map_err(|e| e.to_string())?;
        drop_zone
            .paint(&mut ctx, Rect::new(162, 90, 154, 86))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch9",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.pin_code_input",
                "controls.avatar_badge",
                "controls.skeleton_placeholder",
                "composites.markdown_viewer",
                "composites.file_drop_zone",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_m3b_batch10(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        CollapsibleSection, CommandBar, CommandBarItem, MeterGauge, TagInput, TimelineEvent,
        TimelineFeed,
    };

    let meter = MeterGauge::new(WidgetId(15001), "CPU", 0, 100, 62)
        .with_unit("%")
        .with_thresholds(50, 85, 20);
    let tags = TagInput::new(
        WidgetId(15002),
        "Tags",
        vec!["pn".to_owned(), "sbc".to_owned()],
    );
    let sec = CollapsibleSection::new(
        WidgetId(15003),
        "Info",
        vec!["68/68 ok".to_owned(), "0 Hz idle".to_owned()],
        true,
    );
    let bar = CommandBar::new(
        WidgetId(15004),
        "Bar",
        vec![
            CommandBarItem::button(1, "Run").with_shortcut("F5"),
            CommandBarItem::separator(2),
            CommandBarItem::toggle(3, "Pin", true),
        ],
    );
    let mut feed = TimelineFeed::new(
        WidgetId(15005),
        "Feed",
        vec![
            TimelineEvent::new(1, ToastSeverity::Pass, "12:00", "ci", "68/68 ok"),
            TimelineEvent::new(2, ToastSeverity::Info, "12:01", "pn", "0 Hz"),
        ],
        16,
        56,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        bar.paint(&mut ctx, Rect::new(4, 4, 312, 24))
            .map_err(|e| e.to_string())?;
        meter
            .paint(&mut ctx, Rect::new(4, 32, 154, 38))
            .map_err(|e| e.to_string())?;
        tags.paint(&mut ctx, Rect::new(162, 32, 154, 38))
            .map_err(|e| e.to_string())?;
        sec.paint(&mut ctx, Rect::new(4, 74, 154, 102))
            .map_err(|e| e.to_string())?;
        feed.paint(&mut ctx, Rect::new(162, 74, 154, 102))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch10",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.meter_gauge",
                "controls.tag_input",
                "controls.collapsible_section",
                "composites.command_bar",
                "composites.timeline_feed",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_m3b_batch11(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        CopyableCodeChip, DualRangeSlider, JsonTreeInspector, JsonTreeNode, JsonValueKind,
        LinkButton, LinkTargetKind, TransferItem, TransferList,
    };

    let slider =
        DualRangeSlider::new(WidgetId(16001), "Latency", 0, 100, 15, 65, 5).with_unit("ms");
    let chip =
        CopyableCodeChip::new(WidgetId(16002), "Token", "sk-1234567890abcdef").with_masked(true);
    let link = LinkButton::new(
        WidgetId(16003),
        "Docs",
        "https://prangri.dev/docs",
        LinkTargetKind::Docs,
    );
    let tl = TransferList::new(
        WidgetId(16004),
        "Flags",
        vec![TransferItem::new(1, "SBC"), TransferItem::new(2, "Web")],
        vec![TransferItem::new(3, "TV")],
    );
    let mut json = JsonTreeInspector::new(
        WidgetId(16005),
        "Config",
        vec![
            JsonTreeNode::container(1, None, 0, "prangri", JsonValueKind::Object, true),
            JsonTreeNode::leaf(2, Some(0), 1, "catalog", JsonValueKind::Number, "73"),
            JsonTreeNode::leaf(3, Some(0), 1, "idle", JsonValueKind::String, "0Hz"),
        ],
        16,
        56,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        slider
            .paint(&mut ctx, Rect::new(4, 4, 312, 34))
            .map_err(|e| e.to_string())?;
        chip.paint(&mut ctx, Rect::new(4, 42, 180, 24))
            .map_err(|e| e.to_string())?;
        link.paint(&mut ctx, Rect::new(188, 42, 128, 24))
            .map_err(|e| e.to_string())?;
        tl.paint(&mut ctx, Rect::new(4, 70, 154, 106))
            .map_err(|e| e.to_string())?;
        json.paint(&mut ctx, Rect::new(162, 70, 154, 106))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch11",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.dual_range_slider",
                "controls.copyable_code_chip",
                "controls.link_button",
                "composites.transfer_list",
                "composites.json_tree_inspector",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_m3b_batch12(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric, GaugeTone,
        IslandCtaCard, PipelineFlowDiagram, PipelineStage, RadialGaugeStrip,
    };

    let gauges = RadialGaugeStrip::new(
        WidgetId(17001),
        "Budgets",
        vec![
            GaugeMetric::new(1, "0 Hz", "Idle", "Dormant", 100, GaugeTone::Ok),
            GaugeMetric::new(2, "0 B", "JS", "Pure", 100, GaugeTone::Accent),
        ],
    );
    let matrix = ComparisonMatrix::new(
        WidgetId(17002),
        "Compare",
        "Legacy",
        "Prangri",
        vec![ComparisonRow::new(
            1,
            "Memory",
            "180 MiB",
            22,
            "32 MiB",
            94,
            "-82%",
            GaugeTone::Ok,
        )],
    )
    .with_evidence("Source", "78/78 verified");
    let bento = BentoGrid::new(
        WidgetId(17003),
        "Pillars",
        vec![
            BentoCard::new(1, 6, "UI", "Zero Deps", "10 crates", GaugeTone::Info)
                .with_href("/docs"),
            BentoCard::new(2, 6, "Web", "Zero JS", "pn-web", GaugeTone::Ok).with_foot("Apache-2.0"),
        ],
    );
    let flow = PipelineFlowDiagram::new(
        WidgetId(17004),
        "Pipeline",
        vec![
            PipelineStage::new(1, "01", "Spec", "ADR-0010", GaugeTone::Info),
            PipelineStage::new(2, "02", "Build", "pn-web", GaugeTone::Accent),
            PipelineStage::new(3, "03", "Ship", "78/78", GaugeTone::Ok),
        ],
    );
    let cta = IslandCtaCard::new(
        WidgetId(17005),
        "Launch",
        "Prangri UI",
        "Canonical widgets",
        "Docs",
        "https://prangri.dev/docs",
    )
    .with_secondary("Repo", "/repo")
    .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        gauges
            .paint(&mut ctx, Rect::new(4, 4, 312, 34))
            .map_err(|e| e.to_string())?;
        matrix
            .paint(&mut ctx, Rect::new(4, 42, 154, 54))
            .map_err(|e| e.to_string())?;
        bento
            .paint(&mut ctx, Rect::new(162, 42, 154, 54))
            .map_err(|e| e.to_string())?;
        flow.paint(&mut ctx, Rect::new(4, 100, 312, 34))
            .map_err(|e| e.to_string())?;
        cta.paint(&mut ctx, Rect::new(4, 138, 312, 38))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch12",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.radial_gauge_strip",
                "composites.comparison_matrix",
                "composites.bento_grid",
                "composites.pipeline_flow_diagram",
                "composites.island_cta_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}
