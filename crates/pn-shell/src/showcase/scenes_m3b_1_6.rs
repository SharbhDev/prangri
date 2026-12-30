//! `M3B` scenes: controls and batches 2 to 6.

use std::collections::BTreeSet;

use super::{
    ShowcaseSceneResult,
    harness::{SceneFrame, SceneSpec, finish_scene},
};
use pn_core::{AriaMirrorBuilder, Rect, SrxDisplayList, WidgetEvent, WidgetId};
use pn_layout::FlexDirection;
use pn_sbc::SbcThemeId;
use pn_widgets::{
    AccordionGroup, AccordionSection, ActionItem, AlertBanner, BreadcrumbSegment, BreadcrumbTrail,
    ChipGroup, ChipItem, Combobox, ContextMenu, DataTable, DialogSheet, EmptyStateCard, HitMap,
    KpiStatCard, LogEntry, LogLevel, LogStreamViewer, MenuItem, NumericStepper, PaginationBar,
    PaintContext, ProgressMeter, PropertyEntry, PropertyInspector, RadioGroup, RadioOption,
    RadioOrientation, RangeSlider, RenderContext, SearchFilterBar, SegmentItem, SegmentedControl,
    SelectControl, ShortcutEntry, ShortcutHelpSheet, SortOrder, SplitDivider, StatusSegment,
    StatusToastBar, StepperWizard, SurfaceProfile, TabPanelContainer, TabPanelPage, TableColumn,
    TableRow, TextArea, ThemeCvdPicker, ToastItem, ToastSeverity, ToggleControl, TooltipPopover,
    TreeNode, TreeView, WizardOrientation, WizardStep, WizardStepStatus,
};

pub(super) fn scene_desktop_m3b_controls(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut toggle = ToggleControl::checkbox(WidgetId(6001), "Strict mode", true);
    let _ = toggle.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(6001)),
    });
    let mut select = SelectControl::new(
        WidgetId(6002),
        "Backend",
        "Choose...",
        vec![
            ActionItem::new(6003, "Rust"),
            ActionItem::new(6004, "Shulni"),
        ],
    )
    .with_selected(0);
    let _ = select.open();
    let tree = TreeView::new(
        WidgetId(6005),
        "Explorer",
        vec![
            TreeNode::branch(6006, None, 0, "crates", true),
            TreeNode::leaf(6007, Some(0), 1, "pn-widgets"),
        ],
        16,
        36,
    );
    let mut status = StatusToastBar::new(
        WidgetId(6008),
        "Status",
        vec![StatusSegment::new(6009, "GATES 23/23", ToastSeverity::Pass)],
    );
    status.push_toast(ToastItem::new(
        6010,
        "M3B ready",
        ToastSeverity::Info,
        0,
        5_000,
    ));
    let picker = ThemeCvdPicker::new(WidgetId(6011), "Theme", SbcThemeId::PrangriDark, true);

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
        toggle
            .paint(&mut ctx, Rect::new(8, 6, 148, 22))
            .map_err(|e| e.to_string())?;
        select
            .paint(&mut ctx, Rect::new(164, 6, 148, 60))
            .map_err(|e| e.to_string())?;
        tree.paint(&mut ctx, Rect::new(8, 34, 148, 48))
            .map_err(|e| e.to_string())?;
        picker
            .paint(&mut ctx, Rect::new(8, 88, 304, 38))
            .map_err(|e| e.to_string())?;
        status
            .paint(&mut ctx, Rect::new(8, 132, 304, 40))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-controls",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.toggle",
                "controls.select",
                "composites.tree_view",
                "composites.status_toast_bar",
                "composites.theme_cvd_picker",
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

pub(super) fn scene_desktop_m3b_batch2(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut meter = ProgressMeter::new(WidgetId(7001), "Build", 6_500);
    for s in [2_000u16, 4_500, 3_200, 7_800, 6_500] {
        meter.push_sample(s);
    }
    let crumbs = BreadcrumbTrail::new(
        WidgetId(7002),
        "Path",
        vec![
            BreadcrumbSegment::new(7003, "prangri"),
            BreadcrumbSegment::new(7004, "crates"),
            BreadcrumbSegment::new(7005, "pn-widgets"),
        ],
    );
    let accordion = AccordionGroup::new(
        WidgetId(7006),
        "Panels",
        vec![
            AccordionSection::new(7007, "Theme", "PrangriDark", true),
            AccordionSection::new(7008, "Pacing", "0 Hz idle", false),
        ],
        false,
    );
    let mut table = DataTable::new(
        WidgetId(7009),
        "Gates",
        vec![
            TableColumn::new(7010, "ID", 10),
            TableColumn::new(7011, "Status", 8),
        ],
        vec![
            TableRow::new(7012, vec!["G13".to_owned(), "PASS".to_owned()]),
            TableRow::new(7013, vec!["G17".to_owned(), "PASS".to_owned()]),
        ],
        16,
        52,
    );
    table.sort_by_column(0, SortOrder::Ascending);
    let dialog = DialogSheet::new(
        WidgetId(7014),
        "Confirm",
        "Apply view?",
        vec![ActionItem::new(7015, "OK"), ActionItem::new(7016, "Cancel")],
        true,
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
        crumbs
            .paint(&mut ctx, Rect::new(8, 4, 304, 20))
            .map_err(|e| e.to_string())?;
        meter
            .paint(&mut ctx, Rect::new(8, 28, 148, 44))
            .map_err(|e| e.to_string())?;
        accordion
            .paint(&mut ctx, Rect::new(164, 28, 148, 48))
            .map_err(|e| e.to_string())?;
        table
            .paint(&mut ctx, Rect::new(8, 78, 148, 94))
            .map_err(|e| e.to_string())?;
        dialog
            .paint(&mut ctx, Rect::new(164, 82, 148, 90))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch2",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.progress_meter",
                "controls.breadcrumb_trail",
                "composites.accordion_group",
                "composites.data_table",
                "composites.dialog_sheet",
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

pub(super) fn scene_desktop_m3b_batch3(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let stepper = NumericStepper::new(WidgetId(8001), "Retries", 0, 10, 1, 3).with_unit("x");
    let chips = ChipGroup::new(
        WidgetId(8002),
        "Scope",
        vec![
            ChipItem::new(8003, "SBC").with_selected(true),
            ChipItem::new(8004, "Web").with_removable(true),
        ],
        true,
    );
    let menu = ContextMenu::new(
        WidgetId(8005),
        "Menu",
        vec![
            MenuItem::action(8006, "Run").with_shortcut("Enter"),
            MenuItem::separator(8007),
            MenuItem::action(8008, "Stop").with_shortcut("Esc"),
        ],
        12,
        56,
        true,
    );
    let mut logs = LogStreamViewer::new(WidgetId(8009), "Logs", 16, 48);
    logs.push_entry(LogEntry::new(8010, 10, LogLevel::Info, "pn", "ready"));
    logs.push_entry(LogEntry::new(8011, 20, LogLevel::Warn, "pn", "0 Hz idle"));
    let sheet = ShortcutHelpSheet::new(
        WidgetId(8012),
        "Keys",
        vec![
            ShortcutEntry::new(8013, "Nav", "Ctrl+P", "Palette"),
            ShortcutEntry::new(8014, "Logs", "End", "Tail"),
        ],
        16,
        52,
        true,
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
        stepper
            .paint(&mut ctx, Rect::new(8, 4, 148, 22))
            .map_err(|e| e.to_string())?;
        chips
            .paint(&mut ctx, Rect::new(164, 4, 148, 22))
            .map_err(|e| e.to_string())?;
        menu.paint(&mut ctx, Rect::new(8, 32, 148, 72))
            .map_err(|e| e.to_string())?;
        logs.paint(&mut ctx, Rect::new(164, 32, 148, 72))
            .map_err(|e| e.to_string())?;
        sheet
            .paint(&mut ctx, Rect::new(8, 108, 304, 68))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch3",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.numeric_stepper",
                "controls.chip_group",
                "composites.context_menu",
                "composites.log_stream_viewer",
                "composites.shortcut_help_sheet",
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

pub(super) fn scene_desktop_m3b_batch4(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let slider = RangeSlider::range(WidgetId(9001), "Threshold", 0, 100, 5, 20, 80).with_unit("%");
    let radio = RadioGroup::new(
        WidgetId(9002),
        "Mode",
        vec![
            RadioOption::new(9003, "Auto"),
            RadioOption::new(9004, "Manual"),
        ],
        RadioOrientation::Horizontal,
    )
    .with_selected(0);
    let pager = PaginationBar::new(WidgetId(9005), "Pages", 2, 12);
    let inspector = PropertyInspector::new(
        WidgetId(9006),
        "Inspector",
        vec![
            PropertyEntry::new(9007, "Theme", "id", "PrangriDark").with_read_only(true),
            PropertyEntry::new(9008, "Pacer", "idle", "0 Hz"),
        ],
        16,
        64,
    );
    let banner = AlertBanner::new(WidgetId(9009), ToastSeverity::Pass, "Gates", "23/23 pass")
        .with_action_label("Log")
        .with_dismissible(true);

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
        banner
            .paint(&mut ctx, Rect::new(8, 4, 304, 24))
            .map_err(|e| e.to_string())?;
        slider
            .paint(&mut ctx, Rect::new(8, 32, 148, 34))
            .map_err(|e| e.to_string())?;
        radio
            .paint(&mut ctx, Rect::new(164, 32, 148, 34))
            .map_err(|e| e.to_string())?;
        inspector
            .paint(&mut ctx, Rect::new(8, 72, 304, 72))
            .map_err(|e| e.to_string())?;
        pager
            .paint(&mut ctx, Rect::new(8, 148, 304, 24))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch4",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.range_slider",
                "controls.radio_group",
                "controls.pagination_bar",
                "composites.property_inspector",
                "composites.alert_banner",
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

pub(super) fn scene_desktop_m3b_batch5(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let area = TextArea::new(WidgetId(10001), "Notes", "Draft", 16, 52).with_text("line 1\nline 2");
    let mut combo = Combobox::new(
        WidgetId(10002),
        "Preset",
        "Search",
        vec![
            ActionItem::new(10003, "PrangriDark"),
            ActionItem::new(10004, "HcDark"),
        ],
    )
    .with_selected(0);
    combo.open();
    let seg = SegmentedControl::new(
        WidgetId(10005),
        "Mode",
        vec![
            SegmentItem::new(10006, "Edit"),
            SegmentItem::new(10007, "Diff"),
        ],
    )
    .with_selected(0);
    let tip = TooltipPopover::new(WidgetId(10008), "Hint", "0 Hz idle", 16, 128, true);
    let mut card = KpiStatCard::new(WidgetId(10009), "p99", "28", ToastSeverity::Pass)
        .with_unit("us")
        .with_delta_bps(-50);
    for s in [2_000u16, 4_000, 6_000, 3_500, 7_500] {
        card.push_sample(s);
    }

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
        seg.paint(&mut ctx, Rect::new(8, 4, 304, 22))
            .map_err(|e| e.to_string())?;
        area.paint(&mut ctx, Rect::new(8, 30, 148, 84))
            .map_err(|e| e.to_string())?;
        combo
            .paint(&mut ctx, Rect::new(164, 30, 148, 84))
            .map_err(|e| e.to_string())?;
        card.paint(&mut ctx, Rect::new(164, 118, 148, 56))
            .map_err(|e| e.to_string())?;
        tip.paint(&mut ctx, Rect::new(8, 118, 148, 56))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch5",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.text_area",
                "controls.combobox",
                "controls.segmented_control",
                "composites.tooltip_popover",
                "composites.kpi_stat_card",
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

pub(super) fn scene_desktop_m3b_batch6(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let div = SplitDivider::new(WidgetId(11001), "Split", FlexDirection::Row, 5_000, 6);
    let mut tabs = TabPanelContainer::new(
        WidgetId(11002),
        "Panels",
        vec![
            TabPanelPage::new(
                1,
                "Logs",
                vec!["ok boot".to_owned(), "0 Hz idle".to_owned()],
            ),
            TabPanelPage::new(2, "Audit", vec!["DCO ok".to_owned()]),
        ],
    );
    let wiz = StepperWizard::new(
        WidgetId(11003),
        "Setup",
        vec![
            WizardStep::new(1, "Key", "SSH ready").with_status(WizardStepStatus::Completed),
            WizardStep::new(2, "Gate", "Check DAG").with_status(WizardStepStatus::Active),
            WizardStep::new(3, "Ship", "Push main").with_status(WizardStepStatus::Pending),
        ],
    )
    .with_orientation(WizardOrientation::Horizontal);
    let search = SearchFilterBar::new(WidgetId(11004), "Find", "Filter...")
        .with_query("pn")
        .with_case_sensitive(true)
        .with_matches(2, 5);
    let empty = EmptyStateCard::new(
        WidgetId(11005),
        ToastSeverity::Info,
        "No Alerts",
        "All checks green",
    )
    .with_action("Refresh");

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
        search
            .paint(&mut ctx, Rect::new(8, 4, 304, 24))
            .map_err(|e| e.to_string())?;
        wiz.paint(&mut ctx, Rect::new(8, 32, 304, 44))
            .map_err(|e| e.to_string())?;
        tabs.paint(&mut ctx, Rect::new(8, 80, 146, 92))
            .map_err(|e| e.to_string())?;
        div.paint(&mut ctx, Rect::new(156, 80, 8, 92))
            .map_err(|e| e.to_string())?;
        empty
            .paint(&mut ctx, Rect::new(166, 80, 146, 92))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch6",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.split_divider",
                "composites.tab_panel",
                "composites.stepper_wizard",
                "composites.search_filter_bar",
                "composites.empty_state_card",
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
