//! Integration tests for M2 core controls and `SplitTabStrip` (`ADR-0010`, `t-pn09-m2-core-controls`).

use core::error::Error;

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, ImeClauseRange,
    KeyModifiers, OverlayDispatcher, PointerButton, Rect, RenderBackend, RenderBand,
    SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_layout::FlexDirection;
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    ActionItem, ActionList, ActionListOrientation, ButtonBar, CommandPaletteWidget, HitMap,
    PaintContext, RenderContext, SplitRatioKernel, SplitTabStrip, SurfaceMetrics, SurfaceProfile,
    TabItem, TextField, TextFieldValidation, WIDGET_CATALOG, WidgetAction,
};

#[test]
fn text_field_supports_generic_validator_ime_and_sanitization() -> Result<(), Box<dyn Error>> {
    let id = WidgetId(101);
    let mut field = TextField::new(id, "Branch", "Enter branch name", 64);
    assert_eq!(field.a11y_role(), A11yRole::TextInput);
    assert_eq!(field.a11y_id(), 101);

    // Focus widget and test IME preedit suppressing Enter submit.
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
        WidgetAction::Redraw
    );
    let clause = ImeClauseRange {
        start: 0,
        end: 3,
        selected: false,
    };
    assert_eq!(
        field.handle_event(&WidgetEvent::ImePreedit {
            text: "abc".to_owned(),
            clauses: vec![clause],
            cursor_byte: 3,
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Enter,
            modifiers: KeyModifiers::none(),
            now_ms: 10,
        }),
        WidgetAction::None
    );

    // Paint with active preedit emits ImeUnderline in GlyphGrid.
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 10);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field.paint(&mut ctx, Rect::new(0, 0, 240, 32))?;
        ctx.finalize()?;
    }
    assert!(list.ops().iter().any(|t| t.band == RenderBand::GlyphGrid
        && matches!(t.op, DisplayOp::ImeUnderline { dashed: true, .. })));

    // Commit sanitized text and verify generic validator hook rejects/accepts arbitrary text.
    assert_eq!(
        field.handle_event(&WidgetEvent::ImeCommit {
            text: "feat\u{202E}/m2\u{200B}".to_owned(),
            now_ms: 20,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "feat/m2");

    let invalid = field.validate_with(|s| {
        if s.contains('/') {
            Err("Slash forbidden".to_owned())
        } else {
            Ok(())
        }
    });
    assert_eq!(
        invalid,
        &TextFieldValidation::Invalid {
            message: "Slash forbidden".to_owned()
        }
    );

    field.set_text("2026-not-a-date");
    assert!(
        field
            .validate_with(|s| {
                if s.len() >= 4 {
                    Ok(())
                } else {
                    Err("Too short".to_owned())
                }
            })
            .is_valid()
    );
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Enter,
            modifiers: KeyModifiers::none(),
            now_ms: 30,
        }),
        WidgetAction::Submitted { widget_id: id }
    );

    // Read-only blocks edits while preserving focus.
    field.set_read_only(true);
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Backspace,
            modifiers: KeyModifiers::none(),
            now_ms: 40,
        }),
        WidgetAction::None
    );
    assert_eq!(field.text(), "2026-not-a-date");
    Ok(())
}

#[test]
fn text_field_suppresses_raw_char_during_ime_composition() {
    let id = WidgetId(102);
    let mut field = TextField::new(id, "Name", "Enter name", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
        WidgetAction::Redraw
    );
    let rev = field.editor().buffer_rev();

    // CJK preedit is active: a raw `Char` must not commit, replace the preedit, or bump the rev.
    assert_eq!(
        field.handle_event(&WidgetEvent::ImePreedit {
            text: "\u{65e5}\u{672c}".to_owned(),
            clauses: Vec::new(),
            cursor_byte: 6,
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char('a'),
            modifiers: KeyModifiers::none(),
            now_ms: 10,
        }),
        WidgetAction::None
    );
    assert_eq!(field.text(), "");
    assert_eq!(
        field
            .editor()
            .preedit()
            .map(|p| (p.text.as_str(), p.cursor_byte)),
        Some(("\u{65e5}\u{672c}", 6))
    );
    assert_eq!(field.editor().buffer_rev(), rev);

    // The host commit lands alone, without the suppressed scalar.
    assert_eq!(
        field.handle_event(&WidgetEvent::ImeCommit {
            text: "\u{65e5}\u{672c}".to_owned(),
            now_ms: 20,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "\u{65e5}\u{672c}");
    assert!(field.editor().preedit().is_none());
    assert_eq!(field.editor().buffer_rev(), rev + 1);

    // Without a preedit a raw `Char` still inserts and advances the rev.
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char('a'),
            modifiers: KeyModifiers::none(),
            now_ms: 30,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "\u{65e5}\u{672c}a");
    assert_eq!(field.editor().buffer_rev(), rev + 2);
}

#[test]
fn text_field_paste_of_only_unsafe_chars_emits_no_text_changed() {
    let id = WidgetId(102);
    let mut field = TextField::new(id, "Filter", "Type filter text", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
        WidgetAction::Redraw
    );
    let rev = field.editor().buffer_rev();

    // Every pasted char is stripped: no TextChanged, text and rev unchanged.
    assert_eq!(
        field.handle_event(&WidgetEvent::Paste {
            text: "\u{202E}\u{200B}".to_owned(),
            now_ms: 10,
        }),
        WidgetAction::None
    );
    assert_eq!(field.text(), "");
    assert_eq!(field.editor().buffer_rev(), rev);

    // Normal paste still reports TextChanged and advances rev.
    assert_eq!(
        field.handle_event(&WidgetEvent::Paste {
            text: "abc".to_owned(),
            now_ms: 20,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "abc");
    assert_eq!(field.editor().buffer_rev(), rev + 1);

    // Partially stripped paste reports TextChanged and advances rev once.
    assert_eq!(
        field.handle_event(&WidgetEvent::Paste {
            text: "d\u{E0041}".to_owned(),
            now_ms: 30,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "abcd");
    assert_eq!(field.editor().buffer_rev(), rev + 2);
}

#[test]
fn text_field_all_stripped_ime_commit_clears_preedit_and_requests_redraw() {
    let id = WidgetId(103);
    let mut field = TextField::new(id, "Name", "Type a name", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
        WidgetAction::Redraw
    );
    let rev = field.editor().buffer_rev();
    assert_eq!(
        field.handle_event(&WidgetEvent::ImePreedit {
            text: "\u{304B}".to_owned(),
            clauses: Vec::new(),
            cursor_byte: 3,
        }),
        WidgetAction::Redraw
    );
    assert!(field.editor().is_composing());

    // The commit clears the painted preedit, so the field asks for a repaint without TextChanged.
    assert_eq!(
        field.handle_event(&WidgetEvent::ImeCommit {
            text: "\u{200B}".to_owned(),
            now_ms: 10,
        }),
        WidgetAction::Redraw
    );
    assert_eq!(field.text(), "");
    assert_eq!(field.editor().buffer_rev(), rev);
    assert!(field.editor().preedit().is_none());

    // Without an active preedit, the same commit stays silent.
    assert_eq!(
        field.handle_event(&WidgetEvent::ImeCommit {
            text: "\u{200B}".to_owned(),
            now_ms: 20,
        }),
        WidgetAction::None
    );
    assert_eq!(field.editor().buffer_rev(), rev);
}

#[test]
fn action_list_and_button_bar_skip_disabled_and_honor_min_target_pt() -> Result<(), Box<dyn Error>>
{
    let items = vec![
        ActionItem::new(11, "Disabled first").with_disabled(true),
        ActionItem::new(12, "Approve"),
        ActionItem::new(13, "Skip me").with_disabled(true),
        ActionItem::new(14, "Deny"),
    ];
    let mut list = ActionList::new(
        WidgetId(201),
        "Actions",
        items.clone(),
        ActionListOrientation::Vertical,
    );
    assert_eq!(list.active_index(), Some(1));
    assert_eq!(
        list.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(201)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        list.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Down,
            modifiers: KeyModifiers::none(),
            now_ms: 1,
        }),
        WidgetAction::Redraw
    );
    assert_eq!(list.active_index(), Some(3));
    assert_eq!(list.activate_index(2), WidgetAction::None);
    assert_eq!(
        list.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Enter,
            modifiers: KeyModifiers::none(),
            now_ms: 2,
        }),
        WidgetAction::Activated {
            widget_id: WidgetId(201),
            item_index: 3,
        }
    );

    // ButtonBar alias honors MobileTablet min_target_pt (44 pt) and emits Button ARIA role.
    let bar = ButtonBar::new(
        WidgetId(202),
        "Toolbar",
        items,
        ActionListOrientation::Horizontal,
    );
    let mobile = RenderContext::new(
        SbcThemeId::PrangriDark,
        SurfaceProfile::MobileTablet,
        false,
        0,
    );
    let rects = bar.item_rects(Rect::new(0, 0, 100, 20), &mobile.metrics);
    assert!(rects.iter().all(|r| r.height >= 44 && r.width >= 44));
    assert_eq!(
        bar.item_at(55, 10, Rect::new(0, 0, 200, 44), &mobile.metrics),
        Some(1)
    );
    assert_eq!(
        bar.item_at(5, 10, Rect::new(0, 0, 200, 44), &mobile.metrics),
        None
    );

    let mut dlist = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut dlist,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &mobile,
        );
        bar.paint(&mut ctx, Rect::new(0, 0, 200, 44))?;
        ctx.finalize()?;
    }
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Button));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.id == 11 && n.flags.contains(A11yStateFlags::DISABLED))
    );
    Ok(())
}

#[test]
fn split_tab_strip_collapses_on_mobile_and_reverts_drag_preview() {
    let tabs = vec![
        TabItem::new(31, "Editor"),
        TabItem::new(32, "Disabled").with_disabled(true),
        TabItem::new(33, "Diff"),
    ];
    let mut strip = SplitTabStrip::new(
        WidgetId(301),
        "Workbench",
        tabs,
        FlexDirection::Row,
        5_000,
        6,
    );
    let desktop_metrics =
        SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let mobile_metrics =
        SurfaceMetrics::for_profile(SurfaceProfile::MobileTablet, SbcThemeId::PrangriDark);
    let bounds = Rect::new(0, 0, 640, 360);

    let desktop_layout = strip.compute_layout(bounds, &desktop_metrics);
    assert!(!desktop_layout.collapsed);
    assert!(desktop_layout.secondary_pane.width > 0);
    assert!(desktop_layout.splitter.width > 0);

    let mobile_layout = strip.compute_layout(bounds, &mobile_metrics);
    assert!(mobile_layout.collapsed);
    assert_eq!(mobile_layout.secondary_pane.width, 0);
    assert_eq!(mobile_layout.splitter.width, 0);

    strip.preview_splitter_ratio(9_999);
    assert_eq!(strip.split().effective_ratio_bp(), 9_500);
    assert_eq!(strip.split().ratio_bp(), 5_000);
    strip.revert_splitter_drag();
    assert_eq!(strip.split().effective_ratio_bp(), 5_000);

    assert_eq!(strip.select_tab(1), WidgetAction::None);
    assert_eq!(
        strip.select_tab(2),
        WidgetAction::Activated {
            widget_id: WidgetId(301),
            item_index: 2,
        }
    );
    assert_eq!(strip.active_tab(), 2);
}

#[test]
fn split_tab_strip_nudge_saturates_delta_before_ratio_clamp() {
    let id = WidgetId(302);
    let mut strip = SplitTabStrip::new(
        id,
        "Workbench",
        vec![TabItem::new(1, "Editor")],
        FlexDirection::Row,
        5_000,
        6,
    );

    // A normal nudge moves the committed ratio by the delta.
    assert_eq!(
        strip.nudge_split(250),
        WidgetAction::SplitChanged {
            widget_id: id,
            ratio_bp: 5_250,
        }
    );
    assert_eq!(strip.split().ratio_bp(), 5_250);

    // `5_250 + i32::MAX` overflows `i32`; the sum saturates and clamps to the upper edge.
    assert_eq!(
        strip.nudge_split(i32::MAX),
        WidgetAction::SplitChanged {
            widget_id: id,
            ratio_bp: SplitRatioKernel::MAX_RATIO_BP,
        }
    );
    assert_eq!(strip.split().ratio_bp(), SplitRatioKernel::MAX_RATIO_BP);

    // The symmetric extreme clamps to the lower edge.
    assert_eq!(
        strip.nudge_split(i32::MIN),
        WidgetAction::SplitChanged {
            widget_id: id,
            ratio_bp: SplitRatioKernel::MIN_RATIO_BP,
        }
    );
    assert_eq!(strip.split().ratio_bp(), SplitRatioKernel::MIN_RATIO_BP);
    assert_eq!(
        strip.split().effective_ratio_bp(),
        SplitRatioKernel::MIN_RATIO_BP
    );
}

#[test]
fn multi_widget_single_frame_composes_glyph_buf_and_catalog() -> Result<(), Box<dyn Error>> {
    for expected in [
        "controls.text_field",
        "controls.action_list",
        "controls.button_bar",
        "composites.split_tab_strip",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|w| w.id == expected && w.milestone == "M2"),
            "missing M2 catalog id: {expected}"
        );
    }

    let mut field = TextField::new(WidgetId(401), "Query", "Search", 64);
    field.set_text("prangri");
    let bar = ButtonBar::new(
        WidgetId(402),
        "Controls",
        vec![ActionItem::new(41, "Run"), ActionItem::new(42, "Reset")],
        ActionListOrientation::Horizontal,
    );
    let strip = SplitTabStrip::new(
        WidgetId(403),
        "Views",
        vec![TabItem::new(51, "Code"), TabItem::new(52, "Logs")],
        FlexDirection::Row,
        6_000,
        4,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    let overlays = OverlayDispatcher::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field.paint(&mut ctx, Rect::new(0, 0, 200, 32))?;
        bar.paint(&mut ctx, Rect::new(210, 0, 200, 32))?;
        strip.paint(&mut ctx, Rect::new(0, 40, 410, 200))?;
        ctx.finalize()?;
    }

    assert!(glyph_buf.contains("prangri"));
    assert!(glyph_buf.contains("Run"));
    assert!(glyph_buf.contains("Code"));
    assert!(hit_map.hit_test(10, 10, &overlays).is_some());
    assert!(hit_map.hit_test(220, 10, &overlays).is_some());
    assert!(hit_map.hit_test(10, 50, &overlays).is_some());

    let mut cell =
        DisplayListCellBackend::new(80, 24, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(&glyph_buf);
    cell.submit_frame(&list, &[Rect::new(0, 0, 410, 240)])?;
    assert_eq!(cell.stats().frames_submitted, 1);
    assert_eq!(cell.vector_tile_bytes(), 0);
    assert!(cell.stats().cells_written > 0);

    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TextInput));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Button));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TabList));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Tab));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Splitter));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TabPanel));
    Ok(())
}

#[test]
fn m2_controls_emit_canonical_concentric_radii() -> Result<(), Box<dyn std::error::Error>> {
    use pn_core::DisplayOp;
    use pn_widgets::CANONICAL_WIDGET_DEFAULTS;

    assert_eq!(
        CANONICAL_WIDGET_DEFAULTS.inner_radius_px + CANONICAL_WIDGET_DEFAULTS.segmented_inset_px,
        CANONICAL_WIDGET_DEFAULTS.control_radius_px
    );

    let field = TextField::new(WidgetId(501), "Query", "Search", 64);
    let list_widget = ActionList::new(
        WidgetId(502),
        "Actions",
        vec![ActionItem::new(1, "Open"), ActionItem::new(2, "Close")],
        ActionListOrientation::Vertical,
    );
    let strip = SplitTabStrip::new(
        WidgetId(503),
        "Views",
        vec![TabItem::new(10, "Code"), TabItem::new(11, "Logs")],
        FlexDirection::Row,
        6_000,
        4,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        field.paint(&mut ctx, Rect::new(0, 0, 200, 32))?;
        list_widget.paint(&mut ctx, Rect::new(0, 40, 200, 80))?;
        strip.paint(&mut ctx, Rect::new(0, 130, 300, 120))?;
        ctx.finalize()?;
    }

    let radii: Vec<u16> = list
        .ops()
        .iter()
        .filter_map(|op| match op.op {
            DisplayOp::FillRect { radius_px, .. } => Some(radius_px),
            _ => None,
        })
        .collect();
    assert!(radii.contains(&CANONICAL_WIDGET_DEFAULTS.card_radius_px));
    assert!(radii.contains(&CANONICAL_WIDGET_DEFAULTS.control_radius_px));
    assert!(radii.contains(&CANONICAL_WIDGET_DEFAULTS.inner_radius_px));
    Ok(())
}

#[test]
fn text_field_action_item_and_tab_labels_strip_deprecated_format_controls() {
    // `U+206A..=U+206F` are deprecated invisible format controls. `INV-GUI-02` requires one
    // shared sanitizer, so labels routed through `pn-core` must match the palette path.
    let raw = "A\u{206A}B\u{206B}\u{206C}\u{206D}\u{206E}\u{206F}C";
    let palette = CommandPaletteWidget::new(1, raw, Vec::new(), 4);
    assert_eq!(palette.a11y_label(), "ABC");

    let id = WidgetId(110);
    let mut field = TextField::new(id, raw, raw, 64);
    assert_eq!(field.a11y_label(), palette.a11y_label());
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
        WidgetAction::Redraw
    );
    assert_eq!(
        field.handle_event(&WidgetEvent::Paste {
            text: raw.to_owned(),
            now_ms: 10,
        }),
        WidgetAction::TextChanged { widget_id: id }
    );
    assert_eq!(field.text(), "ABC");

    let list = ActionList::new(
        WidgetId(111),
        raw,
        vec![ActionItem::new(1, raw)],
        ActionListOrientation::Vertical,
    );
    assert_eq!(list.a11y_label(), "ABC");
    assert_eq!(
        list.items().first().map(|item| item.label.as_str()),
        Some("ABC")
    );

    let strip = SplitTabStrip::new(
        WidgetId(112),
        raw,
        vec![TabItem::new(1, raw)],
        FlexDirection::Row,
        5_000,
        4,
    );
    assert_eq!(strip.a11y_label(), "ABC");
    assert_eq!(
        strip.tabs().first().map(|tab| tab.label.as_str()),
        Some("ABC")
    );
}

#[test]
fn button_bar_focus_then_pointer_down_and_text_field_ascii_input_floor() {
    let bar_id = WidgetId(201);
    let mut bar = ButtonBar::new(
        bar_id,
        "Hello",
        vec![ActionItem::new(1, "Hello")],
        ActionListOrientation::Horizontal,
    );
    assert_eq!(
        bar.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(bar_id),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        bar.handle_event(&WidgetEvent::PointerDown {
            x: 16,
            y: 16,
            button: PointerButton::Primary,
            now_ms: 100,
        }),
        WidgetAction::Activated {
            widget_id: bar_id,
            item_index: 0,
        }
    );

    let field_id = WidgetId(202);
    let mut field = TextField::new(field_id, "Name", "Type name", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(field_id),
        }),
        WidgetAction::Redraw
    );
    for (idx, ch) in "Hi!".chars().enumerate() {
        assert_eq!(
            field.handle_event(&WidgetEvent::Key {
                key: WidgetKey::Char(ch),
                modifiers: KeyModifiers::none(),
                now_ms: 110 + idx as u64,
            }),
            WidgetAction::TextChanged {
                widget_id: field_id,
            }
        );
    }
    assert_eq!(field.text(), "Hi!");
}

#[test]
fn m22_text_field_scrubs_live_typed_and_preedit_secrets_and_guards_disabled_focus_aria()
-> Result<(), Box<dyn Error>> {
    let secret = "sk-1234567890abcdef";
    let id = WidgetId(22_001);
    let mut field = TextField::new(id, "Token", "Type token", 128);
    let _ = field.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    for ch in secret.chars() {
        let _ = field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char(ch),
            modifiers: KeyModifiers::none(),
            now_ms: 10,
        });
    }
    let _ = field.handle_event(&WidgetEvent::ImePreedit {
        text: format!(" {secret}"),
        clauses: vec![ImeClauseRange {
            start: 0,
            end: secret.len() + 1,
            selected: true,
        }],
        cursor_byte: secret.len() + 1,
    });

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 10);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field.paint(&mut ctx, Rect::new(0, 0, 260, 40))?;
    }
    assert!(!glyph_buf.contains(secret));
    let snap = aria.finish();
    for node in &snap.nodes {
        assert!(!node.value_text.contains(secret));
    }

    // Focused + disabled emits DISABLED and NOT FOCUSED via pn-core invariant.
    let dis_id = WidgetId(22_002);
    let mut disabled = TextField::new(dis_id, "Locked", "Type", 64);
    disabled.set_disabled(true);
    let _ = disabled.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(dis_id),
    });
    let mut dlist = SrxDisplayList::new();
    let mut dg = String::new();
    let mut ds = Vec::new();
    let mut dh = HitMap::new();
    let mut daria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut dlist,
            &mut dg,
            &mut ds,
            &mut dh,
            Some(&mut daria),
            &render,
        );
        disabled.paint(&mut ctx, Rect::new(0, 0, 260, 40))?;
    }
    let dsnap = daria.finish();
    let node = dsnap
        .nodes
        .iter()
        .find(|n| n.id == dis_id.0)
        .ok_or("missing disabled TextField node")?;
    assert!(node.flags.contains(A11yStateFlags::DISABLED));
    assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
    Ok(())
}
