//! M3B batch 7 to 10 widgets across six surfaces.

use super::*;

#[test]
fn host_renders_m3b_batch7_to_8_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_sbc::{RiskTier, SbcThemeId};
    use pn_widgets::{
        ChartBar, DrawerEdge, DrawerSheet, HitMap, HotkeyRecorder, KeyBinding, MetricBarChart,
        NotificationCenter, NotificationEntry, PaintContext, RatingControl, RenderContext,
        SafetyCapsuleCard, TerminalLine, TerminalLineKind, TerminalPane, TimeInput, TimeValue,
        ToastSeverity,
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
        "controls.calendar_grid",
        "controls.color_swatch_picker",
        "controls.time_input",
        "controls.rating_control",
        "controls.hotkey_recorder",
        "composites.drawer_sheet",
        "composites.terminal_pane",
        "composites.kanban_board",
        "composites.notification_center",
        "composites.metric_bar_chart",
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
                title: "Seal Batch 7-8".to_owned(),
                bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let time = TimeInput::new(WidgetId(9001), "Time", TimeValue::new(14, 30, 0));
        let rating = RatingControl::new(WidgetId(9002), "Score", 5, 4);
        let hotkey = HotkeyRecorder::new(
            WidgetId(9003),
            "Key",
            Some(KeyBinding::new(true, false, true, false, "P")),
        );
        let mut term = TerminalPane::new(WidgetId(9004), "TTY", 16, 48);
        term.push_line(TerminalLine::new(
            1,
            TerminalLineKind::Command,
            "srx-gui gates",
        ));
        let mut inbox = NotificationCenter::new(WidgetId(9100), "Inbox", 16, 48);
        inbox.push(NotificationEntry::new(
            1,
            ToastSeverity::Pass,
            "Catalog",
            "58/58",
            0,
        ));
        let chart = MetricBarChart::new(
            WidgetId(9200),
            "Ops",
            vec![ChartBar::new(1, "SBC", 12, ToastSeverity::Pass)],
        )
        .with_unit("us");
        let mut drawer = DrawerSheet::new(
            WidgetId(9300),
            DrawerEdge::Right,
            "Sealed",
            vec!["hidden".to_owned()],
            120,
            true,
        );
        let card = SafetyCapsuleCard::new(1, "Safety", "Confirm", RiskTier::High, true);

        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            let inner_w = w.saturating_sub(16);
            time.paint(&mut ctx, Rect::new(8, 60, inner_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            rating
                .paint(&mut ctx, Rect::new(8, 84, inner_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            hotkey
                .paint(&mut ctx, Rect::new(8, 108, inner_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            term.paint(&mut ctx, Rect::new(8, 132, inner_w / 3, 48))
                .map_err(|_| KitError::InvalidSurface)?;
            inbox
                .paint(
                    &mut ctx,
                    Rect::new(
                        8 + i32::try_from(inner_w / 3).unwrap_or(0),
                        132,
                        inner_w / 3,
                        48,
                    ),
                )
                .map_err(|_| KitError::InvalidSurface)?;
            chart
                .paint(
                    &mut ctx,
                    Rect::new(
                        8 + i32::try_from((inner_w / 3).saturating_mul(2)).unwrap_or(0),
                        132,
                        inner_w / 3,
                        48,
                    ),
                )
                .map_err(|_| KitError::InvalidSurface)?;
            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let ops_before_drawer = ctx.op_count();
            drawer
                .paint(&mut ctx, Rect::new(0, 0, w, h))
                .map_err(|_| KitError::InvalidSurface)?;
            assert_eq!(ctx.op_count(), ops_before_drawer);
            let _ = card
                .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
        }
        assert!(!aria.finish().nodes.iter().any(|n| n.id == 9300));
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
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}

#[test]
fn host_renders_m3b_batch9_to_10_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use std::collections::BTreeSet;

    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_sbc::{RiskTier, SbcThemeId};
    use pn_widgets::{
        AvatarBadge, CollapsibleSection, CommandBar, CommandBarItem, FileDropZone, HitMap,
        MarkdownViewer, MeterGauge, PaintContext, PinCodeInput, PresenceStatus, RenderContext,
        SafetyCapsuleCard, SkeletonPlaceholder, SkeletonVariant, TagInput, TimelineEvent,
        TimelineFeed, ToastSeverity,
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
        "controls.pin_code_input",
        "controls.avatar_badge",
        "controls.skeleton_placeholder",
        "composites.markdown_viewer",
        "composites.file_drop_zone",
        "controls.meter_gauge",
        "controls.tag_input",
        "controls.collapsible_section",
        "composites.command_bar",
        "composites.timeline_feed",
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
                title: "Seal Batch 9-10".to_owned(),
                bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let pin = PinCodeInput::new(WidgetId(9401), "PIN", 4);
        let avatar = AvatarBadge::new(WidgetId(9402), "Sarvex Jatasra", PresenceStatus::Online)
            .with_interactive(true);
        let skel = SkeletonPlaceholder::new(WidgetId(9403), "Wait", SkeletonVariant::Lines, 2);
        let mut md = MarkdownViewer::new(WidgetId(9404), "Docs", "# Prangri\n- 68/68", 16, 48);
        let mut drop_zone = FileDropZone::new(WidgetId(9405), "Files");
        let _ = drop_zone.try_add_file(1, "tokens.toml", 2_048);
        let meter = MeterGauge::new(WidgetId(9406), "CPU", 0, 100, 38)
            .with_unit("%")
            .with_thresholds(50, 80, 20);
        let tags = TagInput::new(WidgetId(9407), "Tags", vec!["pn".to_owned()]);
        let sec =
            CollapsibleSection::new(WidgetId(9408), "Info", vec!["68/68 ok".to_owned()], true);
        let bar = CommandBar::new(
            WidgetId(9409),
            "Bar",
            vec![
                CommandBarItem::button(1, "Run").with_shortcut("F5"),
                CommandBarItem::separator(2),
                CommandBarItem::toggle(3, "Pin", true),
            ],
        );
        let mut feed = TimelineFeed::new(
            WidgetId(9410),
            "Feed",
            vec![TimelineEvent::new(
                1,
                ToastSeverity::Pass,
                "12:00",
                "ci",
                "68/68",
            )],
            16,
            48,
        );
        let card = SafetyCapsuleCard::new(1, "Safety", "Confirm", RiskTier::High, true);

        let expected_band2_ops = {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            let inner_w = w.saturating_sub(16);
            let half_w = inner_w / 2;
            let right_x = 8 + i32::try_from(half_w).unwrap_or(0);
            bar.paint(&mut ctx, Rect::new(8, 60, inner_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            pin.paint(&mut ctx, Rect::new(8, 84, half_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            avatar
                .paint(&mut ctx, Rect::new(right_x, 84, half_w, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            meter
                .paint(&mut ctx, Rect::new(8, 108, half_w, 26))
                .map_err(|_| KitError::InvalidSurface)?;
            tags.paint(&mut ctx, Rect::new(right_x, 108, half_w, 26))
                .map_err(|_| KitError::InvalidSurface)?;
            skel.paint(&mut ctx, Rect::new(8, 136, half_w, 28))
                .map_err(|_| KitError::InvalidSurface)?;
            sec.paint(&mut ctx, Rect::new(right_x, 136, half_w, 28))
                .map_err(|_| KitError::InvalidSurface)?;
            let third_w = inner_w / 3;
            md.paint(&mut ctx, Rect::new(8, 166, third_w, 48))
                .map_err(|_| KitError::InvalidSurface)?;
            drop_zone
                .paint(
                    &mut ctx,
                    Rect::new(8 + i32::try_from(third_w).unwrap_or(0), 166, third_w, 48),
                )
                .map_err(|_| KitError::InvalidSurface)?;
            feed.paint(
                &mut ctx,
                Rect::new(
                    8 + i32::try_from(third_w.saturating_mul(2)).unwrap_or(0),
                    166,
                    third_w,
                    48,
                ),
            )
            .map_err(|_| KitError::InvalidSurface)?;
            let ops_before_seal = ctx.op_count();
            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = card
                .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            band2_ops
        };
        assert_eq!(
            list.band_counts()[RenderBand::Overlay as usize],
            expected_band2_ops
        );
        let mut seen = BTreeSet::new();
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0);
            assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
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
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}
