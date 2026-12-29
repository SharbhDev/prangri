//! Verification suite for `M3B` Batch 11 controls and composites (`ADR-0010`).

use std::collections::BTreeSet;

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, Rect, RenderBackend,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    CopyableCodeChip, DualRangeSlider, HitMap, JsonTreeInspector, JsonTreeNode, JsonValueKind,
    LinkButton, LinkTargetKind, MAX_JSON_DEPTH, MAX_TRANSFER_ITEMS, PaintContext, RangeThumb,
    RenderContext, SurfaceMetrics, SurfaceProfile, TransferItem, TransferList, TransferSide,
    WIDGET_CATALOG, WidgetAction, validate_safe_href,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

#[test]
fn dual_range_slider_clamps_thumbs_handles_i64_extremes_and_emits_unique_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(11_001);
    let mut slider = DualRangeSlider::new(id, "Window", 0, 100, 70, 30, 5).with_unit("ms");
    assert_eq!(slider.low(), 30);
    assert_eq!(slider.high(), 70);
    assert_eq!(slider.active_thumb(), RangeThumb::Low);

    let _ = slider.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        slider.handle_event(&key_event(WidgetKey::End)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0,
        }
    );
    assert_eq!(slider.low(), 70);
    assert_eq!(
        slider.handle_event(&key_event(WidgetKey::Tab)),
        WidgetAction::Redraw
    );
    assert_eq!(slider.active_thumb(), RangeThumb::High);
    assert_eq!(
        slider.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert_eq!(slider.high(), 75);

    // Signed i64 extremes never overflow.
    let extreme =
        DualRangeSlider::new(WidgetId(11_002), "Full", i64::MAX, i64::MIN, i64::MIN, 0, 1);
    assert_eq!(extreme.low_ratio_bps(), 0);
    assert!((4999..=5001).contains(&extreme.high_ratio_bps()));

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        slider.paint(&mut ctx, Rect::new(0, 0, 240, 38))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[70ms..75ms]"));
    let snap = aria.finish();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    assert_eq!(
        snap.nodes
            .iter()
            .filter(|n| n.role == A11yRole::Slider)
            .count(),
        3
    );
    Ok(())
}

#[test]
fn copyable_code_chip_masks_secrets_toggles_copy_and_scrubs_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(11_010);
    let mut chip = CopyableCodeChip::new(id, "API Key", "sk-1234567890abcdef").with_masked(true);
    assert_eq!(chip.display_value(), "********");
    assert_eq!(chip.a11y_role(), A11yRole::Button);

    let _ = chip.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        chip.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert!(chip.is_copied());
    assert_eq!(
        chip.handle_event(&key_event(WidgetKey::Char('r'))),
        WidgetAction::Redraw
    );
    assert!(chip.is_revealed());
    assert_eq!(chip.display_value(), "sk-1234567890abcdef");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        chip.paint(&mut ctx, Rect::new(0, 0, 260, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[COPIED]"));
    let snap = aria.finish();
    let node = snap
        .nodes
        .iter()
        .find(|n| n.id == id.0)
        .ok_or("missing CopyableCodeChip ARIA node")?;
    assert_eq!(node.value_text, "masked");
    assert!(node.flags.contains(A11yStateFlags::PRESSED));
    assert!(!node.value_text.contains("sk-1234567890abcdef"));
    Ok(())
}

#[test]
fn link_button_validates_safe_schemes_blocks_xss_and_activates()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(validate_safe_href("https://prangri.dev/docs").is_some());
    assert!(validate_safe_href("/guide/").is_some());
    assert!(validate_safe_href("#overview").is_some());
    assert!(validate_safe_href("javascript:alert(1)").is_none());
    assert!(validate_safe_href("data:text/html,<script>").is_none());
    assert!(validate_safe_href("file:///etc/passwd").is_none());
    assert!(validate_safe_href("//evil.example/x").is_none());
    assert!(validate_safe_href("https://ok.dev/\x1b").is_none());

    let id = WidgetId(11_020);
    let mut link = LinkButton::new(id, "Docs", "https://prangri.dev/docs", LinkTargetKind::Docs);
    let _ = link.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        link.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: LinkTargetKind::Docs as usize,
        }
    );
    assert!(link.is_visited());

    let mut blocked = LinkButton::new(
        WidgetId(11_021),
        "Bad",
        "JavaScript:alert(1)",
        LinkTargetKind::External,
    );
    assert!(!blocked.is_valid());
    assert!(blocked.is_disabled());
    let _ = blocked.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(11_021)),
    });
    assert_eq!(
        blocked.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::None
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
        link.paint(&mut ctx, Rect::new(0, 0, 200, 24))?;
        blocked.paint(&mut ctx, Rect::new(0, 28, 200, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[DOC] Docs") && g.contains("[BLOCKED] Bad"));
    Ok(())
}

#[test]
fn transfer_list_shuttles_items_caps_capacity_and_emits_unique_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(11_030);
    let mut tl = TransferList::new(
        id,
        "Features",
        vec![TransferItem::new(1, "Alpha"), TransferItem::new(2, "Beta")],
        vec![TransferItem::new(3, "Gamma"), TransferItem::new(1, "Dup")],
    );
    assert_eq!(tl.available().len(), 2);
    assert_eq!(tl.selected().len(), 1);

    let _ = tl.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        tl.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert_eq!(tl.available().len(), 1);
    assert_eq!(tl.selected().len(), 2);
    assert_eq!(
        tl.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(tl.active_side(), TransferSide::Selected);
    assert_eq!(
        tl.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Left,
            modifiers: KeyModifiers {
                ctrl: true,
                ..KeyModifiers::default()
            },
            now_ms: 101,
        }),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert_eq!(tl.available().len(), 2);

    let many: Vec<TransferItem> = (0..(MAX_TRANSFER_ITEMS + 10))
        .map(|i| TransferItem::new(i as u64, format!("i{i}")))
        .collect();
    let capped = TransferList::new(
        WidgetId(11_031),
        "Cap",
        many,
        vec![TransferItem::new(999, "X")],
    );
    assert_eq!(
        capped.available().len() + capped.selected().len(),
        MAX_TRANSFER_ITEMS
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
        tl.paint(&mut ctx, Rect::new(0, 0, 260, 80))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.flags.contains(A11yStateFlags::SELECTED))
    );
    Ok(())
}

#[test]
fn json_tree_inspector_collapses_guards_cycles_virtualizes_and_projects_sbc()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(11_040);
    let bounds = Rect::new(0, 0, 260, 84);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Sbc512MiB, SbcThemeId::PrangriDark);
    let nodes = vec![
        JsonTreeNode::container(1, None, 0, "root", JsonValueKind::Object, true),
        JsonTreeNode::leaf(2, Some(0), 1, "version", JsonValueKind::Number, "1"),
        JsonTreeNode::leaf(
            3,
            Some(0),
            99,
            "tok",
            JsonValueKind::String,
            "sk-1234567890abcdef",
        ),
        JsonTreeNode::leaf(4, Some(3), 1, "cycle_self", JsonValueKind::Null, "null"),
    ];
    let mut tree = JsonTreeInspector::new(id, "Config", nodes, 16, 66);
    assert_eq!(tree.nodes()[2].depth, MAX_JSON_DEPTH);
    assert!(!tree.nodes()[2].value.contains("sk-1234567890abcdef"));
    assert_eq!(tree.visible_indices(), vec![0, 1, 2]);

    let _ = tree.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    assert_eq!(
        tree.handle_event(&key_event(WidgetKey::Left), bounds, metrics),
        WidgetAction::Redraw
    );
    assert_eq!(tree.visible_indices(), vec![0]);
    assert_eq!(
        tree.handle_event(&key_event(WidgetKey::Right), bounds, metrics),
        WidgetAction::Redraw
    );
    assert_eq!(tree.visible_indices(), vec![0, 1, 2]);

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        tree.paint(&mut ctx, bounds)?;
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
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::ListBox && n.flags.contains(A11yStateFlags::READ_ONLY))
    );
    Ok(())
}

#[test]
fn widget_catalog_reaches_73_including_m3b_batch11() {
    assert!(WIDGET_CATALOG.len() >= 73);
    for required in [
        "controls.dual_range_slider",
        "controls.copyable_code_chip",
        "controls.link_button",
        "composites.transfer_list",
        "composites.json_tree_inspector",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 11 catalog entry: {required}"
        );
    }
}

#[test]
fn m21_batch11_blocks_backslash_and_empty_host_hrefs_and_guards_disabled_focus_aria()
-> Result<(), Box<dyn std::error::Error>> {
    for bad in [
        "/\\evil.example/x",
        "https://",
        "http://",
        "https:///evil",
        "http://\\evil",
        "https://?q=1",
    ] {
        assert_eq!(validate_safe_href(bad), None, "expected None for {bad:?}");
    }

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let bounds = Rect::new(0, 0, 260, 40);

    let link_dis_id = WidgetId(21_001);
    let mut link_dis = LinkButton::new(
        link_dis_id,
        "Disabled",
        "https://prangri.dev/",
        LinkTargetKind::Docs,
    )
    .with_disabled(true);
    let _ = link_dis.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(link_dis_id),
    });

    let link_bad_id = WidgetId(21_002);
    let mut link_bad = LinkButton::new(
        link_bad_id,
        "Blocked",
        "/\\evil.example/x",
        LinkTargetKind::External,
    );
    let _ = link_bad.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(link_bad_id),
    });

    let chip_id = WidgetId(21_003);
    let mut chip = CopyableCodeChip::new(chip_id, "Token", "abc").with_disabled(true);
    let _ = chip.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(chip_id),
    });

    let slider_id = WidgetId(21_004);
    let mut slider =
        DualRangeSlider::new(slider_id, "Bounds", 0, 100, 10, 90, 5).with_disabled(true);
    let _ = slider.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(slider_id),
    });

    for (name, case) in [
        ("LinkButton(disabled)", 0u8),
        ("LinkButton(blocked)", 1u8),
        ("CopyableCodeChip(disabled)", 2u8),
        ("DualRangeSlider(disabled)", 3u8),
    ] {
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            match case {
                0 => link_dis.paint(&mut ctx, bounds)?,
                1 => link_bad.paint(&mut ctx, bounds)?,
                2 => chip.paint(&mut ctx, bounds)?,
                _ => slider.paint(&mut ctx, bounds)?,
            }
        }
        let snap = aria.finish();
        assert!(!snap.nodes.is_empty(), "{name} emitted no ARIA nodes");
        for node in snap.nodes {
            assert!(
                node.flags.contains(A11yStateFlags::DISABLED),
                "{name} node {} missing DISABLED",
                node.id
            );
            assert!(
                !node.flags.contains(A11yStateFlags::FOCUSED),
                "{name} node {} unexpectedly FOCUSED",
                node.id
            );
        }
    }
    Ok(())
}
