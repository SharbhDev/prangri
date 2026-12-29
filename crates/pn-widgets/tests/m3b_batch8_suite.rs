//! Verification suite for `M3B` Batch 8 controls and composites (`ADR-0010`).

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, Rect, RenderBackend,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    ChartBar, HitMap, HotkeyRecorder, KeyBinding, MAX_CHART_BARS, MAX_NOTIFICATIONS,
    MAX_RATING_STARS, MetricBarChart, NotificationCenter, NotificationEntry, PaintContext,
    RatingControl, RenderContext, SurfaceMetrics, SurfaceProfile, TimeFieldSegment, TimeInput,
    TimeValue, ToastSeverity, WIDGET_CATALOG, WidgetAction,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

fn mod_key_event(key: WidgetKey, ctrl: bool, alt: bool, shift: bool, meta: bool) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers {
            ctrl,
            alt,
            shift,
            meta,
        },
        now_ms: 100,
    }
}

#[test]
fn time_input_wraps_segments_formats_12h_24h_and_scrubs_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let clamped = TimeValue::new(99, 99, 99);
    assert_eq!(clamped, TimeValue::new(23, 59, 59));
    assert_eq!(TimeValue::new(0, 5, 9).format_12h(true), "12:05:09 AM");
    assert_eq!(TimeValue::new(13, 5, 0).format_12h(false), "01:05 PM");

    let id = WidgetId(8001);
    let mut ti = TimeInput::new(id, "Alarm sk-1234567890abcdef", TimeValue::new(0, 0, 59))
        .with_seconds(true);
    assert_eq!(ti.a11y_role(), A11yRole::Slider);
    assert!(!ti.a11y_label().contains("sk-1234567890abcdef"));

    let _ = ti.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    // Down from hour 0 wraps to 23.
    assert_eq!(
        ti.handle_event(&key_event(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(ti.value().hour, 23);
    assert_eq!(ti.active_segment(), TimeFieldSegment::Hour);

    // Move to minute and decrement from 0 -> 59.
    assert_eq!(
        ti.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(ti.active_segment(), TimeFieldSegment::Minute);
    let _ = ti.handle_event(&key_event(WidgetKey::Down));
    assert_eq!(ti.value().minute, 59);

    // Move to second and increment from 59 -> 0.
    let _ = ti.handle_event(&key_event(WidgetKey::Right));
    assert_eq!(ti.active_segment(), TimeFieldSegment::Second);
    let _ = ti.handle_event(&key_event(WidgetKey::Up));
    assert_eq!(ti.value(), TimeValue::new(23, 59, 0));

    assert_eq!(
        ti.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: ti.value().total_seconds() as usize,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        ti.paint(&mut ctx, Rect::new(0, 0, 220, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[*00*]"));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Slider));
    assert!(
        snap.nodes
            .iter()
            .all(|n| !n.label.contains("sk-1234567890abcdef"))
    );
    Ok(())
}

#[test]
fn rating_control_supports_digits_clear_guard_and_read_only()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(8010);
    let mut rc = RatingControl::new(id, "Quality", 25, 12).with_allow_clear(false);
    assert_eq!(rc.max_stars(), MAX_RATING_STARS);
    assert_eq!(rc.value(), MAX_RATING_STARS);

    let _ = rc.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    // Digit '0' clamped to 1 when allow_clear is false.
    assert_eq!(
        rc.handle_event(&key_event(WidgetKey::Char('0'))),
        WidgetAction::Redraw
    );
    assert_eq!(rc.value(), 1);
    let _ = rc.handle_event(&key_event(WidgetKey::Char('4')));
    assert_eq!(rc.value(), 4);

    // Read-only ignores edits but still activates on Enter.
    let mut ro = RatingControl::new(WidgetId(8011), "Score", 5, 3).with_read_only(true);
    let _ = ro.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(8011)),
    });
    assert_eq!(
        ro.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::None
    );
    assert_eq!(ro.value(), 3);
    assert_eq!(
        ro.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(8011),
            item_index: 3,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        ro.paint(&mut ctx, Rect::new(0, 0, 220, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[*][*][*][ ][ ] (3/5)"));
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Slider && n.flags.contains(A11yStateFlags::READ_ONLY))
    );
    Ok(())
}

#[test]
fn hotkey_recorder_captures_cancels_and_clears_chords() -> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(8020);
    let mut hr = HotkeyRecorder::new(
        id,
        "Palette",
        Some(KeyBinding::new(true, false, true, false, "P")),
    );
    assert_eq!(hr.formatted_display(), "Ctrl+Shift+P");

    let _ = hr.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    // Enter begins recording; Escape cancels without overwriting.
    assert_eq!(
        hr.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Redraw
    );
    assert!(hr.is_recording());
    assert_eq!(
        hr.handle_event(&key_event(WidgetKey::Escape)),
        WidgetAction::Redraw
    );
    assert!(!hr.is_recording());
    assert_eq!(hr.formatted_display(), "Ctrl+Shift+P");

    // Re-enter recording and capture Ctrl+Alt+K.
    let _ = hr.handle_event(&key_event(WidgetKey::Char(' ')));
    assert_eq!(
        hr.handle_event(&mod_key_event(
            WidgetKey::Char('k'),
            true,
            true,
            false,
            false
        )),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert_eq!(hr.formatted_display(), "Ctrl+Alt+K");

    // Backspace clears recorded binding while idle.
    assert_eq!(
        hr.handle_event(&key_event(WidgetKey::Backspace)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0,
        }
    );
    assert_eq!(hr.binding(), None);
    assert_eq!(hr.formatted_display(), "[Unbound]");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        hr.paint(&mut ctx, Rect::new(0, 0, 220, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[Unbound]"));
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::TextInput)
    );
    Ok(())
}

#[test]
fn notification_center_tracks_unread_evicts_ring_filters_and_projects_sbc()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(8030);
    let bounds = Rect::new(0, 0, 260, 88);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Sbc512MiB, SbcThemeId::PrangriDark);
    let mut nc = NotificationCenter::new(id, "Inbox", 16, 68);
    for i in 0..(MAX_NOTIFICATIONS + 10) {
        let is_read = i % 2 == 0;
        nc.push(
            NotificationEntry::new(
                i as u64,
                if is_read {
                    ToastSeverity::Info
                } else {
                    ToastSeverity::Warn
                },
                format!("Item {i}"),
                "body",
                1_000 + i as u64,
            )
            .with_read(is_read),
        );
    }
    assert_eq!(nc.entries().len(), MAX_NOTIFICATIONS);
    let actual_unread = nc.entries().iter().filter(|e| !e.read).count();
    assert_eq!(nc.unread_count(), actual_unread);

    let _ = nc.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    // Ctrl+U toggles unread_only filter.
    assert_eq!(
        nc.handle_event(
            &mod_key_event(WidgetKey::Ctrl(b'u'), true, false, false, false),
            bounds,
            metrics
        ),
        WidgetAction::Redraw
    );
    assert!(nc.unread_only());
    assert_eq!(nc.visible_count(), nc.unread_count());

    // Enter marks active unread entry read and decrements unread_count.
    let before = nc.unread_count();
    assert!(matches!(
        nc.handle_event(&key_event(WidgetKey::Enter), bounds, metrics),
        WidgetAction::Activated { widget_id, .. } if widget_id == id
    ));
    assert_eq!(nc.unread_count(), before - 1);

    // Backspace dismisses active unread entry.
    let before_dismiss = nc.unread_count();
    assert_eq!(
        nc.handle_event(&key_event(WidgetKey::Backspace), bounds, metrics),
        WidgetAction::Redraw
    );
    assert_eq!(nc.unread_count(), before_dismiss - 1);

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        nc.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[UNREAD]"));
    let mut cell =
        DisplayListCellBackend::new(36, 12, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[bounds])?;
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn metric_bar_chart_scales_u64_max_without_overflow_and_navigates()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(8040);
    let mut bars: Vec<ChartBar> = (0..(MAX_CHART_BARS + 4))
        .map(|i| {
            let val = if i == 0 {
                u64::MAX
            } else {
                u64::MAX / (i as u64 + 1)
            };
            ChartBar::new(i as u64 + 1, format!("B{i}"), val, ToastSeverity::Pass)
        })
        .collect();
    bars[1].severity = ToastSeverity::Fail;
    let mut chart = MetricBarChart::new(id, "Latency", bars).with_unit("ns");
    assert_eq!(chart.bars().len(), MAX_CHART_BARS);
    assert_eq!(chart.effective_max_value(), u64::MAX);

    let _ = chart.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        chart.handle_event(&key_event(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(chart.active_index(), 1);
    assert_eq!(
        chart.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        chart.paint(&mut ctx, Rect::new(0, 0, 280, 120))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[v]") && g.contains("[X]"));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Region));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn widget_catalog_reaches_58_including_m3b_batch8() {
    assert!(WIDGET_CATALOG.len() >= 58);
    for required in [
        "controls.time_input",
        "controls.rating_control",
        "controls.hotkey_recorder",
        "composites.notification_center",
        "composites.metric_bar_chart",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 8 catalog entry: {required}"
        );
    }
}

#[test]
fn m17_batch8_normalizes_time_value_and_hardens_hotkey_recorder() {
    let id_t = WidgetId(8901);
    let mut time = TimeInput::new(
        id_t,
        "Alarm",
        TimeValue {
            hour: 127,
            minute: 200,
            second: 255,
        },
    );
    assert_eq!(time.value(), TimeValue::new(23, 59, 59));
    let _ = time.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(id_t),
    });
    let _ = time.handle_event(&key_event(WidgetKey::Up));
    assert_eq!(time.value(), TimeValue::new(0, 59, 59));
    time.set_value(TimeValue {
        hour: 250,
        minute: 250,
        second: 250,
    });
    assert_eq!(time.value(), TimeValue::new(23, 59, 59));
    let _ = time.handle_event(&key_event(WidgetKey::Down));
    assert_eq!(time.value(), TimeValue::new(22, 59, 59));

    let id_h = WidgetId(8902);
    let raw_binding = KeyBinding {
        ctrl: true,
        alt: false,
        shift: false,
        meta: false,
        key_label: "sk-1234567890abcdef\u{202E}P".to_owned(),
    };
    let mut rec = HotkeyRecorder::new(id_h, "Bind", Some(raw_binding));
    let sanitized = rec.binding().map(|b| b.key_label.as_str()).unwrap_or("");
    assert!(!sanitized.contains("sk-1234567890abcdef"));
    assert!(!sanitized.contains('\u{202E}'));

    let _ = rec.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(id_h),
    });
    rec.start_recording();
    for hostile in [
        WidgetKey::Char('\x1b'),
        WidgetKey::Char('\u{202E}'),
        WidgetKey::Ctrl(0),
        WidgetKey::Ctrl(0xFF),
    ] {
        assert_eq!(rec.handle_event(&key_event(hostile)), WidgetAction::None);
        assert!(rec.is_recording());
    }
}

#[test]
fn m19_batch8_shifts_notification_center_active_index_on_eviction() {
    let bounds = Rect::new(0, 0, 260, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);

    // 1. Unfiltered eviction keeps focus anchored to id=2 across two evictions, then clamps to 0.
    let id_a = WidgetId(8903);
    let mut nc = NotificationCenter::new(id_a, "Inbox", 16, 48);
    for i in 0..MAX_NOTIFICATIONS {
        nc.push(NotificationEntry::new(
            i as u64,
            ToastSeverity::Info,
            format!("N{i}"),
            "body",
            i as u64,
        ));
    }
    let _ = nc.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(id_a),
        },
        bounds,
        metrics,
    );
    let _ = nc.handle_event(&key_event(WidgetKey::Down), bounds, metrics);
    let _ = nc.handle_event(&key_event(WidgetKey::Down), bounds, metrics);
    nc.push(NotificationEntry::new(
        9000,
        ToastSeverity::Info,
        "new1",
        "b",
        9000,
    ));
    nc.push(NotificationEntry::new(
        9001,
        ToastSeverity::Info,
        "new2",
        "b",
        9001,
    ));
    assert_eq!(
        nc.handle_event(&key_event(WidgetKey::Enter), bounds, metrics),
        WidgetAction::Activated {
            widget_id: id_a,
            item_index: 2,
        }
    );

    // 2. Under unread_only, evicting a read front entry does NOT shift active; evicting unread DOES.
    let id_b = WidgetId(8904);
    let mut nc_u = NotificationCenter::new(id_b, "Unread", 16, 48);
    for i in 0..MAX_NOTIFICATIONS {
        let entry = NotificationEntry::new(
            i as u64,
            ToastSeverity::Info,
            format!("U{i}"),
            "b",
            i as u64,
        )
        .with_read(i == 0);
        nc_u.push(entry);
    }
    nc_u.set_unread_only(true);
    let _ = nc_u.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(id_b),
        },
        bounds,
        metrics,
    );
    // Visible unread sequence starts at id=1 (index 0), id=2 (index 1), id=3 (index 2).
    let _ = nc_u.handle_event(&key_event(WidgetKey::Down), bounds, metrics);
    // Evicts read entry id=0 -> active index stays anchored on id=2.
    nc_u.push(NotificationEntry::new(
        9100,
        ToastSeverity::Warn,
        "u1",
        "b",
        9100,
    ));
    // Evicts unread entry id=1 -> active shifts down 1, STILL anchored on id=2.
    nc_u.push(NotificationEntry::new(
        9101,
        ToastSeverity::Warn,
        "u2",
        "b",
        9101,
    ));
    assert_eq!(
        nc_u.handle_event(&key_event(WidgetKey::Enter), bounds, metrics),
        WidgetAction::Activated {
            widget_id: id_b,
            item_index: 2,
        }
    );
}
