//! Verification suite for `M3B` Batch 9 controls and composites (`ADR-0010`).

use std::collections::BTreeSet;

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, Rect, RenderBackend,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    AvatarBadge, DropRejectReason, FileDropZone, HitMap, MAX_DROP_FILES, MAX_DROP_NAME_BYTES,
    MAX_PIN_CELLS, MAX_SKELETON_ROWS, MIN_PIN_CELLS, MarkdownBlockKind, MarkdownViewer,
    PaintContext, PinCodeInput, PresenceStatus, RenderContext, SkeletonPlaceholder,
    SkeletonVariant, SurfaceMetrics, SurfaceProfile, WIDGET_CATALOG, WidgetAction,
    format_size_bytes, parse_markdown_lines,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

#[test]
fn pin_code_input_masks_secrets_advances_cursor_and_submits_complete()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        PinCodeInput::new(WidgetId(1), "Min", 1).length(),
        MIN_PIN_CELLS
    );
    assert_eq!(
        PinCodeInput::new(WidgetId(2), "Max", 20).length(),
        MAX_PIN_CELLS
    );

    let id = WidgetId(9001);
    let mut pin = PinCodeInput::new(id, "OTP sk-1234567890abcdef", 4).with_invalid(true);
    assert_eq!(pin.a11y_role(), A11yRole::TextInput);
    assert!(!pin.a11y_label().contains("sk-1234567890abcdef"));

    let _ = pin.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    for ch in ['4', '2', '7', '9'] {
        assert_eq!(
            pin.handle_event(&key_event(WidgetKey::Char(ch))),
            WidgetAction::Redraw
        );
    }
    assert!(pin.is_complete());
    assert_eq!(pin.value_string(), "4279");
    assert_eq!(
        pin.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 4,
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
        pin.paint(&mut ctx, Rect::new(0, 0, 220, 28))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[*]") && !g.contains("4279"));
    let snap = aria.finish();
    let node = snap
        .nodes
        .iter()
        .find(|n| n.id == id.0)
        .ok_or("missing PinCodeInput ARIA node")?;
    assert_eq!(node.value_text, "4/4 masked");
    assert!(node.flags.contains(A11yStateFlags::INVALID));
    assert!(!node.value_text.contains("4279"));

    assert_eq!(
        pin.handle_event(&key_event(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert!(!pin.is_complete());
    assert_eq!(
        pin.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::None
    );
    Ok(())
}

#[test]
fn avatar_badge_derives_initials_activates_and_scrubs_aria()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(PresenceStatus::Online.tag(), "[ON]");
    assert_eq!(PresenceStatus::Busy.tag(), "[BY]");
    assert_eq!(PresenceStatus::Away.tag(), "[AW]");
    assert_eq!(PresenceStatus::Offline.tag(), "[OF]");

    let id = WidgetId(9010);
    let mut badge = AvatarBadge::new(id, "Sarvex Jatasra", PresenceStatus::Online)
        .with_subtitle("Maintainer sk-1234567890abcdef")
        .with_interactive(true);
    assert_eq!(badge.initials(), "SJ");
    assert_eq!(badge.a11y_role(), A11yRole::Button);

    let static_badge = AvatarBadge::new(WidgetId(9011), "Bot", PresenceStatus::Away);
    assert_eq!(static_badge.a11y_role(), A11yRole::Status);
    assert_eq!(static_badge.initials(), "B");

    let _ = badge.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        badge.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: PresenceStatus::Online as usize,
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
        badge.paint(&mut ctx, Rect::new(0, 0, 240, 34))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("SJ") && g.contains("[ON]"));
    let snap = aria.finish();
    assert!(
        snap.nodes
            .iter()
            .all(|n| !n.description.contains("sk-1234567890abcdef"))
    );
    Ok(())
}

#[test]
fn skeleton_placeholder_emits_deterministic_0hz_bars_and_hides_when_inactive()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        SkeletonPlaceholder::row_width_bps(0),
        SkeletonPlaceholder::row_width_bps(6)
    );
    let mut skel = SkeletonPlaceholder::new(
        WidgetId(9020),
        "Panel",
        SkeletonVariant::TableRows,
        MAX_SKELETON_ROWS + 5,
    );
    assert_eq!(skel.rows(), MAX_SKELETON_ROWS);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    for variant in [
        SkeletonVariant::Lines,
        SkeletonVariant::Card,
        SkeletonVariant::TableRows,
        SkeletonVariant::MediaRow,
    ] {
        let s_var = SkeletonPlaceholder::new(WidgetId(9021), "Wait", variant, 3);
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            s_var.paint(&mut ctx, Rect::new(0, 0, 220, 96))?;
        }
        assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
        assert!(g.contains("[LOADING]"));
        assert!(
            aria.finish()
                .nodes
                .iter()
                .any(|n| n.role == A11yRole::Status && n.value_text == "Loading")
        );
    }

    skel.set_active(false);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        skel.paint(&mut ctx, Rect::new(0, 0, 220, 96))?;
    }
    assert!(list.ops().is_empty());
    assert!(aria.finish().nodes.is_empty());
    Ok(())
}

#[test]
fn markdown_viewer_parses_blocks_virtualizes_scrolls_and_projects_sbc()
-> Result<(), Box<dyn std::error::Error>> {
    let src = "# Title\n## Sub\n- bullet\n> quote\n---\n```rust\nlet x = 1;\n```\nplain sk-1234567890abcdef";
    let parsed = parse_markdown_lines(src);
    assert_eq!(parsed[0].kind, MarkdownBlockKind::Heading1);
    assert_eq!(parsed[1].kind, MarkdownBlockKind::Heading2);
    assert_eq!(parsed[2].kind, MarkdownBlockKind::Bullet);
    assert_eq!(parsed[3].kind, MarkdownBlockKind::Quote);
    assert_eq!(parsed[4].kind, MarkdownBlockKind::Rule);
    assert_eq!(parsed[5].kind, MarkdownBlockKind::Code);
    assert_eq!(parsed[6].kind, MarkdownBlockKind::Paragraph);
    assert!(!parsed[6].text.contains("sk-1234567890abcdef"));

    let id = WidgetId(9030);
    let bounds = Rect::new(0, 0, 240, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Sbc512MiB, SbcThemeId::PrangriDark);
    let mut doc = String::from(src);
    for i in 0..30 {
        doc.push_str(&format!("\nline {i}"));
    }
    let mut mv = MarkdownViewer::new(id, "Docs", &doc, 16, 62);
    let _ = mv.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    assert_eq!(
        mv.handle_event(&key_event(WidgetKey::PageDown), bounds, metrics),
        WidgetAction::Redraw
    );
    assert!(mv.viewport().scroll_y_px() > 0);
    let _ = mv.handle_event(&key_event(WidgetKey::Home), bounds, metrics);
    assert_eq!(mv.viewport().scroll_y_px(), 0);

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        mv.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("# Title"));
    let mut cell =
        DisplayListCellBackend::new(36, 12, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[bounds])?;
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Region && n.flags.contains(A11yStateFlags::READ_ONLY))
    );
    Ok(())
}

#[test]
fn file_drop_zone_validates_extensions_blocks_traversal_and_emits_unique_aria()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(format_size_bytes(512), "512 B");
    assert_eq!(format_size_bytes(2_048), "2 KB");
    assert_eq!(format_size_bytes(5 * 1_024 * 1_024), "5 MB");

    let id = WidgetId(9040);
    let mut dz = FileDropZone::new(id, "Upload").with_allowed_extensions([".TOML", "json"]);
    assert_eq!(
        dz.try_add_file(1, "../etc/passwd", 10),
        Err(DropRejectReason::UnsafeName)
    );
    assert_eq!(
        dz.try_add_file(2, "dir/file.toml", 10),
        Err(DropRejectReason::UnsafeName)
    );
    assert_eq!(
        dz.try_add_file(3, "bad\x1b.toml", 10),
        Err(DropRejectReason::UnsafeName)
    );
    assert_eq!(
        dz.try_add_file(4, "malware.exe", 10),
        Err(DropRejectReason::DisallowedExtension)
    );
    assert!(dz.try_add_file(5, "config.toml", 2_048).is_ok());
    assert!(dz.try_add_file(6, "state.JSON", 1_024).is_ok());
    assert_eq!(dz.files().len(), 2);

    for i in 0..(MAX_DROP_FILES - 2) {
        assert!(dz.try_add_file(100 + i as u64, "ok.toml", 8).is_ok());
    }
    assert_eq!(
        dz.try_add_file(999, "overflow.toml", 8),
        Err(DropRejectReason::CapacityFull)
    );

    let _ = dz.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        dz.handle_event(&key_event(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert_eq!(dz.files().len(), MAX_DROP_FILES - 1);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        dz.paint(&mut ctx, Rect::new(0, 0, 260, 120))?;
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
fn file_drop_zone_blocks_truncation_allowlist_bypass_dots_colons_and_untrimmed_names() {
    let mut dz = FileDropZone::new(WidgetId(9041), "Hardened")
        .with_allowed_extensions(["../exe", "rs/sh", "bad:ext", ".toml"]);
    let oversized = format!("{}.toml.exe", "a".repeat(MAX_DROP_NAME_BYTES - 5));
    assert_eq!(
        dz.try_add_file(1, &oversized, 128),
        Err(DropRejectReason::UnsafeName)
    );
    for bad in [
        ".",
        "report.",
        "C:config.toml",
        "config.toml:Zone.Identifier",
        " config.toml",
        "config.toml ",
    ] {
        assert_eq!(
            dz.try_add_file(2, bad, 128),
            Err(DropRejectReason::UnsafeName),
            "expected unsafe rejection for {bad:?}"
        );
    }
    assert_eq!(
        dz.try_add_file(3, ".toml", 128),
        Err(DropRejectReason::DisallowedExtension)
    );
    assert!(dz.try_add_file(4, "ok.toml", 128).is_ok());
    assert_eq!(
        dz.try_add_file(5, "ok.exe", 128),
        Err(DropRejectReason::DisallowedExtension)
    );
}

#[test]
fn markdown_viewer_sanitizes_controls_and_bidi_before_block_and_fence_classification() {
    let src = "\u{200B}# Hidden\n\x1b```rust\nlet a = 1;\n\u{202E}```\n---   \nplain";
    let parsed = parse_markdown_lines(src);
    let summary: Vec<(MarkdownBlockKind, &str)> =
        parsed.iter().map(|l| (l.kind, l.text.as_str())).collect();
    assert_eq!(
        summary,
        vec![
            (MarkdownBlockKind::Heading1, "Hidden"),
            (MarkdownBlockKind::Code, "let a = 1;"),
            (MarkdownBlockKind::Rule, ""),
            (MarkdownBlockKind::Paragraph, "plain"),
        ]
    );
}

#[test]
fn widget_catalog_reaches_63_including_m3b_batch9() {
    assert!(WIDGET_CATALOG.len() >= 63);
    for required in [
        "controls.pin_code_input",
        "controls.avatar_badge",
        "controls.skeleton_placeholder",
        "composites.markdown_viewer",
        "composites.file_drop_zone",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 9 catalog entry: {required}"
        );
    }
}
