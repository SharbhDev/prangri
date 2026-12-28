//! Verification suite for `M3B` Batch 10 controls and composites (`ADR-0010`).

use std::collections::BTreeSet;

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, Rect, RenderBackend,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    CollapsibleSection, CommandBar, CommandBarItem, GaugeZone, HitMap, MAX_COLLAPSIBLE_LINES,
    MAX_TAG_ITEMS, MAX_TIMELINE_EVENTS, MeterGauge, PaintContext, RenderContext, SurfaceMetrics,
    SurfaceProfile, TagInput, TimelineEvent, TimelineFeed, ToastSeverity, WIDGET_CATALOG,
    WidgetAction,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

#[test]
fn meter_gauge_classifies_thresholds_handles_i64_extremes_and_emits_tags()
-> Result<(), Box<dyn std::error::Error>> {
    // Normal low-optimum (e.g., CPU temperature): optimum < low.
    let mut temp = MeterGauge::new(WidgetId(10_001), "CPU", 0, 100, 30)
        .with_unit("C")
        .with_thresholds(50, 80, 20);
    assert_eq!(temp.zone(), GaugeZone::Optimum);
    assert_eq!(temp.zone().tag(), "[OK]");
    temp.set_value(65);
    assert_eq!(temp.zone(), GaugeZone::Suboptimal);
    assert_eq!(temp.zone().tag(), "[WRN]");
    temp.set_value(95);
    assert_eq!(temp.zone(), GaugeZone::Critical);
    assert_eq!(temp.zone().tag(), "[CRIT]");

    // Inverted high-optimum (e.g., free disk): optimum > high.
    let mut disk = MeterGauge::new(WidgetId(10_002), "Disk", 0, 100, 90)
        .with_unit("%")
        .with_thresholds(20, 60, 100);
    assert_eq!(disk.zone(), GaugeZone::Optimum);
    disk.set_value(40);
    assert_eq!(disk.zone(), GaugeZone::Suboptimal);
    disk.set_value(10);
    assert_eq!(disk.zone(), GaugeZone::Critical);

    // Mid-band optimum: low <= optimum <= high.
    let mut pwr = MeterGauge::new(WidgetId(10_003), "Volt", 0, 100, 50).with_thresholds(40, 60, 50);
    assert_eq!(pwr.zone(), GaugeZone::Optimum);
    pwr.set_value(10);
    assert_eq!(pwr.zone(), GaugeZone::Suboptimal);

    // Signed i64::MIN..=i64::MAX must never overflow.
    let extreme = MeterGauge::new(WidgetId(10_004), "Span", i64::MAX, i64::MIN, 0);
    assert_eq!(extreme.min(), i64::MIN);
    assert_eq!(extreme.max(), i64::MAX);
    assert!((4999..=5001).contains(&extreme.ratio_bps()));

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        temp.paint(&mut ctx, Rect::new(0, 0, 220, 38))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[CRIT]") && g.contains("95C"));
    assert_eq!(temp.a11y_role(), A11yRole::Status);
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Status && n.description == "[CRIT]")
    );
    Ok(())
}

#[test]
fn tag_input_commits_deduplicates_removes_and_emits_unique_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(10_010);
    let mut tags = TagInput::new(
        id,
        "Labels sk-1234567890abcdef",
        vec!["rust".to_owned(), "RUST".to_owned()],
    );
    assert_eq!(tags.tags(), &["rust".to_owned()]);
    assert!(!tags.a11y_label().contains("sk-1234567890abcdef"));

    let _ = tags.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    for ch in ['s', 'b', 'c'] {
        assert_eq!(
            tags.handle_event(&key_event(WidgetKey::Char(ch))),
            WidgetAction::Redraw
        );
    }
    assert_eq!(
        tags.handle_event(&key_event(WidgetKey::Char(','))),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 2,
        }
    );
    assert_eq!(tags.tags(), &["rust".to_owned(), "sbc".to_owned()]);

    // Duplicate (case-insensitive) via Enter is ignored without appending.
    for ch in ['S', 'B', 'C'] {
        let _ = tags.handle_event(&key_event(WidgetKey::Char(ch)));
    }
    assert_eq!(
        tags.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Redraw
    );
    assert_eq!(tags.tags().len(), 2);

    // Backspace on empty draft removes last tag.
    assert_eq!(
        tags.handle_event(&key_event(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert_eq!(tags.tags(), &["rust".to_owned()]);

    // Hard cap enforced.
    for i in 0..MAX_TAG_ITEMS + 5 {
        let _ = tags.try_push_tag(&format!("t{i}"));
    }
    assert_eq!(tags.tags().len(), MAX_TAG_ITEMS);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        tags.paint(&mut ctx, Rect::new(0, 0, 260, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn collapsible_section_toggles_expanded_flag_and_bounds_lines()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(10_020);
    let many: Vec<String> = (0..(MAX_COLLAPSIBLE_LINES + 10))
        .map(|i| format!("row {i}"))
        .collect();
    let mut sec = CollapsibleSection::new(id, "Details", many, false);
    assert_eq!(sec.lines().len(), MAX_COLLAPSIBLE_LINES);
    assert!(!sec.is_expanded());

    let _ = sec.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        sec.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert!(sec.is_expanded());
    assert_eq!(
        sec.handle_event(&key_event(WidgetKey::Left)),
        WidgetAction::Redraw
    );
    assert!(!sec.is_expanded());
    assert_eq!(
        sec.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert!(sec.is_expanded());

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        sec.paint(&mut ctx, Rect::new(0, 0, 240, 80))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[v] Details"));
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.id == id.0 && n.flags.contains(A11yStateFlags::EXPANDED))
    );

    let mut disabled =
        CollapsibleSection::new(id, "Locked", vec!["x".to_owned()], false).with_disabled(true);
    let _ = disabled.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        disabled.handle_event(&key_event(WidgetKey::Char(' '))),
        WidgetAction::None
    );
    assert!(!disabled.is_expanded());
    Ok(())
}

#[test]
fn command_bar_skips_separators_toggles_pressed_and_handles_overflow()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(10_030);
    let mut bar = CommandBar::new(
        id,
        "Toolbar",
        vec![
            CommandBarItem::button(1, "Run").with_shortcut("F5"),
            CommandBarItem::separator(2),
            CommandBarItem::button(3, "Skip").with_disabled(true),
            CommandBarItem::toggle(4, "Pin", false),
        ],
    );
    assert_eq!(bar.active_index(), 0);

    let _ = bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    // Skipped separator (1) and disabled item (2).
    assert_eq!(bar.active_index(), 3);
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 3,
        }
    );
    assert!(bar.items()[3].pressed);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        bar.paint(&mut ctx, Rect::new(0, 0, 120, 26))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("(+"), "expected overflow indicator in {g:?}");
    let snap = aria.finish();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.label == "Pin" && n.flags.contains(A11yStateFlags::PRESSED))
    );
    Ok(())
}

#[test]
fn timeline_feed_evicts_ring_virtualizes_scrolls_and_projects_sbc()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(10_040);
    let bounds = Rect::new(0, 0, 260, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Sbc512MiB, SbcThemeId::PrangriDark);
    let initial: Vec<TimelineEvent> = (0..(MAX_TIMELINE_EVENTS + 12))
        .map(|i| {
            TimelineEvent::new(
                i as u64,
                ToastSeverity::Pass,
                "12:00",
                "bot",
                format!("event {i}"),
            )
        })
        .collect();
    let mut feed = TimelineFeed::new(id, "Feed", initial, 16, 62);
    assert_eq!(feed.events().len(), MAX_TIMELINE_EVENTS);
    assert_eq!(feed.events().front().map(|e| e.id), Some(12));

    let _ = feed.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    assert_eq!(
        feed.handle_event(&key_event(WidgetKey::End), bounds, metrics),
        WidgetAction::Redraw
    );
    assert_eq!(feed.active_index(), MAX_TIMELINE_EVENTS - 1);
    assert!(feed.viewport().scroll_y_px() > 0);
    let _ = feed.handle_event(&key_event(WidgetKey::Home), bounds, metrics);
    assert_eq!(feed.active_index(), 0);

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        feed.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let mut cell =
        DisplayListCellBackend::new(36, 12, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[bounds])?;

    let snap = aria.finish();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn widget_catalog_reaches_68_including_m3b_batch10() {
    assert!(WIDGET_CATALOG.len() >= 68);
    for required in [
        "controls.meter_gauge",
        "controls.tag_input",
        "controls.collapsible_section",
        "composites.command_bar",
        "composites.timeline_feed",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 10 catalog entry: {required}"
        );
    }
}

#[test]
fn m18_batch10_scrubs_draft_clamps_thresholds_shifts_eviction_and_guards_disabled_aria()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. TagInput scrubs uncommitted draft secret before glyph and ARIA emission.
    let tag_id = WidgetId(10_801);
    let mut tags = TagInput::new(tag_id, "Tags", Vec::new());
    let _ = tags.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(tag_id),
    });
    for ch in "sk-1234567890abcdef".chars() {
        let _ = tags.handle_event(&key_event(WidgetKey::Char(ch)));
    }
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        tags.paint(&mut ctx, Rect::new(0, 0, 260, 32))?;
    }
    assert!(!g.contains("sk-1234567890abcdef"));
    for node in aria.finish().nodes {
        assert!(!node.description.contains("sk-1234567890abcdef"));
    }

    // 2. MeterGauge clamps out-of-range thresholds into [min, max].
    let g_clamped =
        MeterGauge::new(WidgetId(10_802), "Load", 0, 100, 50).with_thresholds(-500, 80, -1000);
    assert_eq!(g_clamped.zone(), GaugeZone::Optimum);
    let g_high =
        MeterGauge::new(WidgetId(10_803), "Disk", 0, 100, 100).with_thresholds(10, 50, 999);
    assert_eq!(g_high.zone(), GaugeZone::Optimum);
    let g_low = MeterGauge::new(WidgetId(10_804), "Temp", 0, 100, 0).with_thresholds(10, 50, 999);
    assert_eq!(g_low.zone(), GaugeZone::Critical);
    let g_sub =
        MeterGauge::new(WidgetId(10_807), "Edge", 0, 100, 25).with_thresholds(-500, 50, 999);
    assert_eq!(g_sub.zone(), GaugeZone::Suboptimal);

    // 3. TimelineFeed initializes viewport in new() and shifts active_index on eviction.
    let feed_id = WidgetId(10_805);
    let bounds = Rect::new(0, 0, 260, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let initial: Vec<TimelineEvent> = (0..MAX_TIMELINE_EVENTS)
        .map(|i| {
            TimelineEvent::new(
                i as u64,
                ToastSeverity::Info,
                "12:00",
                "bot",
                format!("e{i}"),
            )
        })
        .collect();
    let mut feed = TimelineFeed::new(feed_id, "Feed", initial, 16, 62);
    assert!(!feed.viewport().visible_range().is_empty());
    let _ = feed.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(feed_id),
        },
        bounds,
        metrics,
    );
    let _ = feed.handle_event(&key_event(WidgetKey::Down), bounds, metrics);
    let _ = feed.handle_event(&key_event(WidgetKey::Down), bounds, metrics);
    assert_eq!(feed.active_index(), 2);
    assert_eq!(
        feed.events().get(feed.active_index()).map(|e| e.id),
        Some(2)
    );
    feed.push_event(TimelineEvent::new(
        9000,
        ToastSeverity::Info,
        "12:01",
        "bot",
        "new1",
    ));
    assert_eq!(feed.active_index(), 1);
    assert_eq!(
        feed.events().get(feed.active_index()).map(|e| e.id),
        Some(2)
    );
    feed.push_event(TimelineEvent::new(
        9001,
        ToastSeverity::Info,
        "12:02",
        "bot",
        "new2",
    ));
    assert_eq!(feed.active_index(), 0);
    assert_eq!(
        feed.events().get(feed.active_index()).map(|e| e.id),
        Some(2)
    );
    feed.push_event(TimelineEvent::new(
        9002,
        ToastSeverity::Info,
        "12:03",
        "bot",
        "new3",
    ));
    assert_eq!(feed.active_index(), 0);
    assert_eq!(
        feed.events().get(feed.active_index()).map(|e| e.id),
        Some(3)
    );

    // 4. All-disabled CommandBar emits zero FOCUSED child ARIA nodes.
    let bar_id = WidgetId(10_806);
    let mut bar = CommandBar::new(
        bar_id,
        "Disabled Bar",
        vec![
            CommandBarItem::button(1, "No1").with_disabled(true),
            CommandBarItem::separator(2),
            CommandBarItem::button(3, "No2").with_disabled(true),
        ],
    );
    let _ = bar.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(bar_id),
    });
    let mut blist = SrxDisplayList::new();
    let mut bg = String::new();
    let mut bs = Vec::new();
    let mut bh = HitMap::new();
    let mut baria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut blist,
            &mut bg,
            &mut bs,
            &mut bh,
            Some(&mut baria),
            &render,
        );
        bar.paint(&mut ctx, Rect::new(0, 0, 220, 26))?;
    }
    for node in baria.finish().nodes {
        if node.parent_id == Some(bar_id.0) {
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
        }
    }
    Ok(())
}
