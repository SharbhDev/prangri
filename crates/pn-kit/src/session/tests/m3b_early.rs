//! M3B batch 1 to 6 widgets across six surfaces.

use super::*;

#[test]
fn host_renders_m3b_batch1_to_3_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AccordionGroup, AccordionSection, ActionItem, BreadcrumbSegment, BreadcrumbTrail,
        ChipGroup, ChipItem, ContextMenu, DataTable, DialogSheet, HitMap, LogEntry, LogLevel,
        LogStreamViewer, MenuItem, NumericStepper, PaintContext, ProgressMeter, RenderContext,
        SelectControl, ShortcutEntry, ShortcutHelpSheet, StatusSegment, StatusToastBar,
        TableColumn, TableRow, ThemeCvdPicker, ToastItem, ToastSeverity, ToggleControl, TreeNode,
        TreeView,
    };

    let mut host = PnKitHost::new()?;
    let specs = [
        (SurfaceKind::Desktop, 640u32, 360u32),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];
    let catalog_ids = [
        "controls.toggle",
        "controls.select",
        "composites.tree_view",
        "composites.status_toast_bar",
        "composites.theme_cvd_picker",
        "controls.progress_meter",
        "controls.breadcrumb_trail",
        "composites.accordion_group",
        "composites.data_table",
        "composites.dialog_sheet",
        "controls.numeric_stepper",
        "controls.chip_group",
        "composites.context_menu",
        "composites.log_stream_viewer",
        "composites.shortcut_help_sheet",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut overlays = OverlayDispatcher::new();
        overlays
            .push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::SafetyModal,
                title: "Seal".to_owned(),
                bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let toggle = ToggleControl::checkbox(WidgetId(7001), "Enable", true);
        let select = SelectControl::new(
            WidgetId(7002),
            "Theme",
            "Dark",
            vec![ActionItem::new(1, "Dark"), ActionItem::new(2, "Light")],
        );
        let tree = TreeView::new(
            WidgetId(7003),
            "Files",
            vec![
                TreeNode::branch(1, None, 0, "src", true),
                TreeNode::leaf(2, Some(1), 1, "lib.rs"),
            ],
            16,
            48,
        );
        let mut status = StatusToastBar::new(
            WidgetId(7004),
            "Status",
            vec![StatusSegment::new(1, "OK", ToastSeverity::Pass)],
        );
        status.push_toast(ToastItem::new(10, "Note", ToastSeverity::Info, 0, 500));
        let picker = ThemeCvdPicker::new(WidgetId(7005), "Theme", SbcThemeId::PrangriDark, true);
        let meter = ProgressMeter::new(WidgetId(7006), "Build", 6_500);
        let trail = BreadcrumbTrail::new(
            WidgetId(7007),
            "Path",
            vec![
                BreadcrumbSegment::new(1, "prangri"),
                BreadcrumbSegment::new(2, "pn-kit"),
            ],
        );
        let accordion = AccordionGroup::new(
            WidgetId(7008),
            "Sections",
            vec![AccordionSection::new(1, "One", "Ready", true)],
            false,
        );
        let table = DataTable::new(
            WidgetId(7009),
            "Gates",
            vec![
                TableColumn::new(1, "Gate", 8),
                TableColumn::new(2, "Status", 6),
            ],
            vec![TableRow::new(10, vec!["G13".to_owned(), "PASS".to_owned()])],
            16,
            48,
        );
        let stepper = NumericStepper::new(WidgetId(7011), "Step", 100, 0, 5, 25);
        let chips = ChipGroup::new(
            WidgetId(7012),
            "Filters",
            vec![ChipItem::new(1, "All").with_selected(true)],
            false,
        );
        let mut logs = LogStreamViewer::new(WidgetId(7014), "Logs", 16, 48);
        logs.push_entry(LogEntry::new(1, 10, LogLevel::Info, "pn-kit", "ready"));

        let dialog = DialogSheet::new(
            WidgetId(7010),
            "Dialog",
            "Sealed",
            vec![ActionItem::new(1, "OK")],
            true,
        );
        let menu = ContextMenu::new(
            WidgetId(7013),
            "Menu",
            vec![MenuItem::action(1, "Open")],
            12,
            12,
            true,
        );
        let shortcuts = ShortcutHelpSheet::new(
            WidgetId(7015),
            "Shortcuts",
            vec![ShortcutEntry::new(1, "Nav", "Esc", "Close")],
            16,
            48,
            true,
        );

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
                .paint(&mut ctx, Rect::new(8, 60, 140, 20))
                .map_err(|_| KitError::InvalidSurface)?;
            select
                .paint(&mut ctx, Rect::new(152, 60, 140, 20))
                .map_err(|_| KitError::InvalidSurface)?;
            tree.paint(&mut ctx, Rect::new(8, 82, 140, 48))
                .map_err(|_| KitError::InvalidSurface)?;
            table
                .paint(&mut ctx, Rect::new(152, 82, 140, 48))
                .map_err(|_| KitError::InvalidSurface)?;
            status
                .paint(&mut ctx, Rect::new(8, 132, w.saturating_sub(16), 20))
                .map_err(|_| KitError::InvalidSurface)?;
            picker
                .paint(&mut ctx, Rect::new(8, 154, 140, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            meter
                .paint(&mut ctx, Rect::new(152, 154, 140, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            trail
                .paint(&mut ctx, Rect::new(8, 178, w.saturating_sub(16), 18))
                .map_err(|_| KitError::InvalidSurface)?;
            accordion
                .paint(&mut ctx, Rect::new(8, 198, 140, 32))
                .map_err(|_| KitError::InvalidSurface)?;
            stepper
                .paint(&mut ctx, Rect::new(152, 198, 70, 18))
                .map_err(|_| KitError::InvalidSurface)?;
            chips
                .paint(&mut ctx, Rect::new(226, 198, 70, 18))
                .map_err(|_| KitError::InvalidSurface)?;
            logs.paint(&mut ctx, Rect::new(152, 218, 140, 18))
                .map_err(|_| KitError::InvalidSurface)?;
            let _token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            // Popover/sheet composites must be suppressed while Band 2 is sealed.
            dialog
                .paint(&mut ctx, Rect::new(0, 0, w, h))
                .map_err(|_| KitError::InvalidSurface)?;
            menu.paint(&mut ctx, Rect::new(0, 0, w, h))
                .map_err(|_| KitError::InvalidSurface)?;
            shortcuts
                .paint(&mut ctx, Rect::new(0, 0, w, h))
                .map_err(|_| KitError::InvalidSurface)?;
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
        }
        let snap = aria.finish();
        for sealed_id in [7010u64, 7013, 7015] {
            assert!(
                !snap.nodes.iter().any(|n| n.id == sealed_id),
                "sealed widget {sealed_id} leaked ARIA node on {kind:?}"
            );
        }
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
        } else {
            assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
            let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
        }
    }
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}

#[test]
fn host_renders_m3b_batch4_to_6_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_layout::FlexDirection;
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AlertBanner, EmptyStateCard, HitMap, KpiStatCard, PaintContext, RenderContext,
        SearchFilterBar, SplitDivider, TabPanelContainer, TabPanelPage, ToastSeverity,
        TooltipPopover,
    };

    let mut host = PnKitHost::new()?;
    let specs = [
        (SurfaceKind::Desktop, 640u32, 360u32),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];
    let catalog_ids = [
        "composites.alert_banner",
        "composites.kpi_stat_card",
        "composites.tooltip_popover",
        "controls.split_divider",
        "composites.search_filter_bar",
        "composites.tab_panel",
        "composites.empty_state_card",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut overlays = OverlayDispatcher::new();
        overlays
            .push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::SafetyModal,
                title: "Seal".to_owned(),
                bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let alert = AlertBanner::new(WidgetId(8001), ToastSeverity::Info, "Info", "Ready");
        let kpi = KpiStatCard::new(WidgetId(8002), "Catalog", "48", ToastSeverity::Pass);
        let tip = TooltipPopover::new(WidgetId(8003), "Hint", "Sealed", 12, 12, true);
        let div = SplitDivider::new(WidgetId(8004), "Split", FlexDirection::Row, 5_000, 6);
        let search = SearchFilterBar::new(WidgetId(8005), "Find", "Filter...");
        let mut tabs = TabPanelContainer::new(
            WidgetId(8006),
            "Tabs",
            vec![TabPanelPage::new(1, "One", vec!["ok".to_owned()])],
        );
        let empty = EmptyStateCard::new(WidgetId(8007), ToastSeverity::Info, "Empty", "None");

        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            alert
                .paint(&mut ctx, Rect::new(8, 60, w.saturating_sub(16), 22))
                .map_err(|_| KitError::InvalidSurface)?;
            search
                .paint(&mut ctx, Rect::new(8, 84, w.saturating_sub(16), 22))
                .map_err(|_| KitError::InvalidSurface)?;
            kpi.paint(&mut ctx, Rect::new(8, 108, 140, 44))
                .map_err(|_| KitError::InvalidSurface)?;
            div.paint(&mut ctx, Rect::new(150, 108, 6, 80))
                .map_err(|_| KitError::InvalidSurface)?;
            tabs.paint(&mut ctx, Rect::new(158, 108, 140, 80))
                .map_err(|_| KitError::InvalidSurface)?;
            empty
                .paint(&mut ctx, Rect::new(8, 154, 140, 44))
                .map_err(|_| KitError::InvalidSurface)?;
            let _token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            // TooltipPopover is suppressed while Band 2 is sealed.
            tip.paint(&mut ctx, Rect::new(0, 0, w, h))
                .map_err(|_| KitError::InvalidSurface)?;
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
        }
        assert!(!aria.finish().nodes.iter().any(|n| n.id == 8003));
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
        } else {
            assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
            let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
        }
    }
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}
