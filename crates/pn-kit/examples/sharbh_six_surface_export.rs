//! Single-crate Sharbh example exporting themed widgets across all six Prangri surfaces.

use pn_kit::internal::{
    ASSURANCE_CARD_EXT_TAG, AssuranceBannerModel, AssuranceTone, AvatarBadge, BentoCard, BentoGrid,
    ChartBar, CommandBar, CommandBarItem, CopyableCodeChip, DrawerEdge, DrawerSheet,
    EmptyStateCard, FileDropZone, FlexDirection, GaugeMetric, GaugeTone, HitMap, KpiStatCard,
    MarkdownViewer, MeterGauge, MetricBarChart, NX_COMPONENTS_CSS, NotificationCenter,
    NotificationEntry, NxBentoCard, NxTone, OverlayDispatcher, OverlayEntry, OverlayLayer,
    PRANGRI_METRICS, PaintContext, PresenceStatus, RadialGaugeStrip, RenderContext,
    SearchFilterBar, SplitDivider, SurfaceKind, TabPanelContainer, TabPanelPage, TerminalLine,
    TerminalLineKind, TerminalPane, ThemeTrustTier, TimelineEvent, TimelineFeed, ToastSeverity,
    TooltipPopover, TrustLayer, TrustedModalKind, WIDGET_CATALOG,
    clip_untrusted_rect_against_trusted, encode_theme_pack_v1, render_bento, validate_wire_v1,
};
use pn_kit::{DisplayOp, KitError, PRANGRI_LIGHT, PnKitHost, Rect, SrxDisplayList, WidgetId};

fn build_frame(
    render: &RenderContext,
    width: u32,
    height: u32,
    bg_canvas: u32,
    bg_elevated: u32,
    border_subtle: u32,
) -> Result<(SrxDisplayList, String), KitError> {
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let safety_rect = Rect::new(16, 16, width.saturating_sub(32), 72);
    let mut overlays = OverlayDispatcher::new();
    overlays
        .push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::SafetyModal,
            title: "Safety Gate".to_owned(),
            bounds: safety_rect,
            traps_focus: true,
        })
        .map_err(|_| KitError::InvalidSurface)?;

    let catalog_total = WIDGET_CATALOG.len();
    let catalog_count = format!("{catalog_total}");
    let catalog_unit = format!("/{catalog_total}");
    let catalog_pass = format!("{catalog_total}/{catalog_total} pass");

    let search = SearchFilterBar::new(WidgetId(7001), "Filter", "Search catalog...")
        .with_query("pn")
        .with_matches(1, 4);
    let mut kpi = KpiStatCard::new(
        WidgetId(7002),
        "Catalog",
        catalog_count,
        ToastSeverity::Pass,
    )
    .with_unit(catalog_unit)
    .with_delta_bps(0);
    for s in [3_300u16, 4_800, 7_500, 10_000] {
        kpi.push_sample(s);
    }
    let divider = SplitDivider::new(WidgetId(7003), "Split", FlexDirection::Row, 5_000, 6);
    let mut tabs = TabPanelContainer::new(
        WidgetId(7004),
        "Panels",
        vec![
            TabPanelPage::new(1, "Surface", vec!["0 Hz idle".to_owned()]),
            TabPanelPage::new(2, "Gates", vec![catalog_pass.clone()]),
        ],
    );
    let empty = EmptyStateCard::new(
        WidgetId(7005),
        ToastSeverity::Info,
        "Ready",
        "No pending warnings",
    )
    .with_action("Inspect");
    let tip = TooltipPopover::new(
        WidgetId(7006),
        "Hint",
        "Suppressed when sealed",
        24,
        24,
        true,
    );
    let mut term = TerminalPane::new(WidgetId(7007), "TTY", 16, 48);
    term.push_line(TerminalLine::new(
        1,
        TerminalLineKind::Command,
        "srx-gui gates",
    ));
    term.push_line(TerminalLine::new(2, TerminalLineKind::Output, catalog_pass));
    let mut inbox = NotificationCenter::new(WidgetId(7008), "Inbox", 16, 48);
    inbox.push(NotificationEntry::new(
        1,
        ToastSeverity::Pass,
        "Build",
        "Ready",
        0,
    ));
    let chart = MetricBarChart::new(
        WidgetId(7009),
        "Frame",
        vec![
            ChartBar::new(1, "SBC", 12, ToastSeverity::Pass),
            ChartBar::new(2, "Desk", 38, ToastSeverity::Info),
        ],
    )
    .with_unit("us");
    let mut drawer = DrawerSheet::new(
        WidgetId(7010),
        DrawerEdge::Right,
        "Sealed Drawer",
        vec!["Suppressed when sealed".to_owned()],
        140,
        true,
    );
    let bar = CommandBar::new(
        WidgetId(7011),
        "Commands",
        vec![
            CommandBarItem::button(1, "Run").with_shortcut("F5"),
            CommandBarItem::separator(2),
            CommandBarItem::toggle(3, "Pin", true),
        ],
    );
    let meter = MeterGauge::new(WidgetId(7012), "CPU", 0, 100, 38)
        .with_unit("%")
        .with_thresholds(50, 80, 20);
    let avatar = AvatarBadge::new(WidgetId(7013), "Sarvex Jatasra", PresenceStatus::Online)
        .with_subtitle("Lead");
    let mut md = MarkdownViewer::new(
        WidgetId(7014),
        "Notes",
        &format!("# Prangri\n- {catalog_total}/{catalog_total} ok"),
        16,
        48,
    );
    let mut drop_zone = FileDropZone::new(WidgetId(7015), "Files");
    let _ = drop_zone.try_add_file(1, "tokens.toml", 2_048);
    let mut feed = TimelineFeed::new(
        WidgetId(7016),
        "Activity",
        vec![TimelineEvent::new(
            1,
            ToastSeverity::Pass,
            "12:00",
            "ci",
            format!("{catalog_total}/{catalog_total}"),
        )],
        16,
        48,
    );
    let chip = CopyableCodeChip::new(WidgetId(7017), "Token", "pn-demo-token").with_masked(true);
    let gauges = RadialGaugeStrip::new(
        WidgetId(7018),
        "Budgets",
        vec![GaugeMetric::new(
            1,
            "0 Hz",
            "Idle",
            "Pass",
            100,
            GaugeTone::Ok,
        )],
    );
    let bento = BentoGrid::new(
        WidgetId(7019),
        "Pillars",
        vec![BentoCard::new(
            1,
            6,
            "Kit",
            "Single Crate",
            "Six Surfaces",
            GaugeTone::Accent,
        )],
    );
    let banner = AssuranceBannerModel::new(
        AssuranceTone::ReviewNeeded,
        "Safety Capsule",
        "Confirm write to local workspace",
        Some("mcp:tool/fs"),
        true,
        true,
    )
    .map_err(|_| KitError::InvalidSurface)?;
    let Some(card) = banner.to_safety_capsule(1) else {
        return Err(KitError::InvalidSurface);
    };
    assert_eq!(card.taint_origin_label(), Some("mcp:tool/fs"));

    let mut ctx = PaintContext::new(
        &mut list,
        &mut glyph_buf,
        &mut shaped_runs,
        &mut hit_map,
        None,
        render,
    );
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: Rect::new(0, 0, width, height),
        color_argb: bg_canvas,
        radius_px: 0,
        border_width_px: 0,
        border_argb: 0,
    })
    .map_err(|_| KitError::InvalidSurface)?;
    let body_w = width.saturating_sub(24);
    let body_h = height.saturating_sub(112);
    let body_rect = Rect::new(12, 100, body_w, body_h);
    assert_eq!(
        clip_untrusted_rect_against_trusted(Rect::new(20, 20, 80, 32), &[safety_rect]),
        None
    );
    assert_eq!(
        clip_untrusted_rect_against_trusted(body_rect, &[safety_rect]),
        Some(body_rect)
    );
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: body_rect,
        color_argb: bg_elevated,
        radius_px: 8,
        border_width_px: 1,
        border_argb: border_subtle,
    })
    .map_err(|_| KitError::InvalidSurface)?;
    if body_w >= 80 && body_h >= 80 {
        search
            .paint(&mut ctx, Rect::new(16, 104, body_w.saturating_sub(8), 22))
            .map_err(|_| KitError::InvalidSurface)?;
        let half_w = body_w.saturating_sub(18) / 2;
        let row_y = 130;
        let row_h = body_h.saturating_sub(34);
        let top_h = (row_h / 2).max(20);
        let bot_y = row_y + i32::try_from(top_h).unwrap_or(0) + 4;
        let bot_h = row_h.saturating_sub(top_h.saturating_add(4));
        kpi.paint(&mut ctx, Rect::new(16, row_y, half_w, top_h))
            .map_err(|_| KitError::InvalidSurface)?;
        divider
            .paint(
                &mut ctx,
                Rect::new(16 + i32::try_from(half_w).unwrap_or(0) + 2, row_y, 6, row_h),
            )
            .map_err(|_| KitError::InvalidSurface)?;
        tabs.paint(
            &mut ctx,
            Rect::new(
                16 + i32::try_from(half_w).unwrap_or(0) + 10,
                row_y,
                half_w,
                top_h,
            ),
        )
        .map_err(|_| KitError::InvalidSurface)?;
        if bot_h >= 20 {
            let third_w = body_w.saturating_sub(16) / 3;
            let right_x = 16 + i32::try_from(third_w).unwrap_or(0) + 4;
            let third_x = right_x + i32::try_from(third_w).unwrap_or(0) + 4;
            let bar_h = bot_h.min(20);
            bar.paint(
                &mut ctx,
                Rect::new(16, bot_y, body_w.saturating_sub(8), bar_h),
            )
            .map_err(|_| KitError::InvalidSurface)?;
            let strip_y = bot_y + i32::try_from(bar_h).unwrap_or(0) + 2;
            let rem_bot_h = bot_h.saturating_sub(bar_h.saturating_add(2));
            let half_row_h = (rem_bot_h / 2).max(1);
            let empty_h = rem_bot_h.min(28);
            empty
                .paint(&mut ctx, Rect::new(16, strip_y, third_w, empty_h))
                .map_err(|_| KitError::InvalidSurface)?;
            if rem_bot_h >= 40 {
                meter
                    .paint(&mut ctx, Rect::new(16, strip_y, third_w, half_row_h))
                    .map_err(|_| KitError::InvalidSurface)?;
                avatar
                    .paint(&mut ctx, Rect::new(right_x, strip_y, third_w, half_row_h))
                    .map_err(|_| KitError::InvalidSurface)?;
                term.paint(&mut ctx, Rect::new(third_x, strip_y, third_w, half_row_h))
                    .map_err(|_| KitError::InvalidSurface)?;
                let sub_y = strip_y + i32::try_from(half_row_h).unwrap_or(0) + 2;
                let sub_h = rem_bot_h.saturating_sub(half_row_h.saturating_add(2));
                if sub_h >= 16 {
                    md.paint(&mut ctx, Rect::new(16, sub_y, third_w, sub_h))
                        .map_err(|_| KitError::InvalidSurface)?;
                    drop_zone
                        .paint(&mut ctx, Rect::new(right_x, sub_y, third_w, sub_h))
                        .map_err(|_| KitError::InvalidSurface)?;
                    feed.paint(&mut ctx, Rect::new(third_x, sub_y, third_w, sub_h))
                        .map_err(|_| KitError::InvalidSurface)?;
                }
                if rem_bot_h >= 84 {
                    let row3_y = sub_y + i32::try_from(sub_h.min(24)).unwrap_or(0) + 2;
                    let row3_h = body_h
                        .saturating_sub(u32::try_from(row3_y.saturating_sub(100)).unwrap_or(0))
                        .min(28);
                    if row3_h >= 16 {
                        chip.paint(&mut ctx, Rect::new(16, row3_y, third_w, row3_h))
                            .map_err(|_| KitError::InvalidSurface)?;
                        gauges
                            .paint(&mut ctx, Rect::new(right_x, row3_y, third_w, row3_h))
                            .map_err(|_| KitError::InvalidSurface)?;
                        bento
                            .paint(&mut ctx, Rect::new(third_x, row3_y, third_w, row3_h))
                            .map_err(|_| KitError::InvalidSurface)?;
                    }
                } else {
                    let _ = (&chip, &gauges, &bento);
                }
            } else {
                term.paint(&mut ctx, Rect::new(16, strip_y, third_w, rem_bot_h))
                    .map_err(|_| KitError::InvalidSurface)?;
                inbox
                    .paint(&mut ctx, Rect::new(right_x, strip_y, third_w, rem_bot_h))
                    .map_err(|_| KitError::InvalidSurface)?;
                chart
                    .paint(&mut ctx, Rect::new(third_x, strip_y, third_w, rem_bot_h))
                    .map_err(|_| KitError::InvalidSurface)?;
            }
            if rem_bot_h < 40 {
                let _ = (
                    &md, &drop_zone, &feed, &meter, &avatar, &chip, &gauges, &bento,
                );
            } else {
                let _ = (&inbox, &chart);
            }
        }
    }
    let token = ctx
        .begin_band2_pass(&overlays)
        .map_err(|_| KitError::InvalidSurface)?;
    // TooltipPopover and DrawerSheet are Band-1 and remain suppressed while Band 2 is sealed.
    tip.paint(&mut ctx, body_rect)
        .map_err(|_| KitError::InvalidSurface)?;
    drawer
        .paint(&mut ctx, body_rect)
        .map_err(|_| KitError::InvalidSurface)?;
    let _ = card
        .paint_with_context(safety_rect, &token, &mut ctx)
        .map_err(|_| KitError::InvalidSurface)?;
    ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
    Ok((list, glyph_buf))
}

fn run() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
        .map_err(KitError::ThemePackInvalid)?;
    let external_light = host.register_theme_pack(&pack)?;
    assert_eq!(host.theme(external_light)?.trust, ThemeTrustTier::Untrusted);
    assert_eq!(host.catalog_entries().len(), WIDGET_CATALOG.len());

    let surfaces = [
        (SurfaceKind::Desktop, 640u32, 360u32),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];

    assert_eq!(ASSURANCE_CARD_EXT_TAG, 0x0008);
    assert_ne!(TrustLayer::TrustedChrome, TrustLayer::UntrustedSlot);
    assert_ne!(
        TrustedModalKind::ApprovalCard,
        TrustedModalKind::AirgapReceipt
    );
    let web_bento = render_bento(&[NxBentoCard {
        span: 6,
        eyebrow: "Kit",
        title: "Prangri",
        body: "Zero JS",
        foot: Some("108 widgets"),
        href: Some("https://prangri.dev"),
        tone: Some(NxTone::Ok),
    }]);
    assert!(web_bento.contains("nx-bento"));
    assert!(!NX_COMPONENTS_CSS.is_empty());

    let featured_ids = [
        "controls.split_divider",
        "composites.tab_panel",
        "composites.search_filter_bar",
        "composites.kpi_stat_card",
        "composites.empty_state_card",
        "composites.terminal_pane",
        "composites.notification_center",
        "composites.metric_bar_chart",
        "composites.drawer_sheet",
        "controls.avatar_badge",
        "controls.meter_gauge",
        "controls.copyable_code_chip",
        "controls.radial_gauge_strip",
        "composites.command_bar",
        "composites.markdown_viewer",
        "composites.file_drop_zone",
        "composites.timeline_feed",
        "composites.bento_grid",
        "composites.island_cta_card",
        "composites.safety_capsule_card",
    ];
    let mut surface_handles = Vec::with_capacity(surfaces.len());
    for (kind, w, h) in surfaces {
        let handle = host.create_surface(kind, w, h)?;
        surface_handles.push(handle);
        host.apply_theme(handle, external_light)?;
        for widget_id in featured_ids {
            assert!(host.catalog_spec(widget_id).is_some());
            let _ = host.mount_catalog_widget(handle, widget_id)?;
        }
        let render = host.render_context(handle, true, 0)?;
        let tokens = host.surface_theme(handle)?.tokens;
        let (list, glyph_buf) = build_frame(
            &render,
            w,
            h,
            tokens.bg_canvas,
            tokens.bg_elevated,
            tokens.border_subtle,
        )?;
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        let caps = host.surface_capabilities(handle)?;
        if matches!(kind, SurfaceKind::Tv10ft) {
            assert_eq!(caps.safe_insets_px, [36, 64, 36, 64]);
        }
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
            println!(
                "surface={kind:?} mode={:?} ops={} wire_bytes={} insets={:?} idle_hz=0",
                kind.degradation_mode(),
                out.ops_executed,
                wire.len(),
                caps.safe_insets_px
            );
        } else {
            let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            let digest = host.surface_rgba_fnv1a64(handle)?.unwrap_or(0);
            println!(
                "surface={kind:?} mode={:?} ops={} fnv1a64=0x{digest:016x} insets={:?} idle_hz=0",
                kind.degradation_mode(),
                out.ops_executed,
                caps.safe_insets_px
            );
        }
    }
    let wake = host.schedule_timer(16_667)?;
    assert_eq!(host.next_timer_deadline_us(), Some(16_667));
    assert_eq!(host.poll_due_timers(16_667), vec![wake]);
    assert_eq!(host.next_timer_deadline_us(), None);
    let surface_count = host.live_surface_count();
    let _ = host.unregister_theme(external_light)?;
    assert_eq!(host.live_theme_count(), 2);
    for handle in surface_handles {
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_surface_count(), 0);
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    println!(
        "OK: exported {} catalog widgets across {surface_count} surfaces (atlas={} B, idle_deadline={:?}, nx_css={} B).",
        WIDGET_CATALOG.len(),
        host.glyph_atlas().allocated_bytes(),
        host.next_timer_deadline_us(),
        NX_COMPONENTS_CSS.len()
    );
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ERROR: {err}");
        std::process::exit(1);
    }
}
