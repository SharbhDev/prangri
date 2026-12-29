//! Integration tests verifying `e-pn09` Milestone `M1` primitives, tokens, layout, and cell backend.

use core::error::Error;

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DirtyReason, DisplayListError,
    DisplayOp, ImeClauseRange, MAX_CLIP_DEPTH, MAX_DISPLAY_OPS, OverlayDispatcher, OverlayEntry,
    OverlayLayer, OverlayState, PointerButton, Rect, RenderBackend, RenderBand, RingTelemetrySink,
    SafetyModalMeta, SrxDisplayList, WidgetId,
};
use pn_layout::{FlexDirection, LayoutStyle, LayoutTree, SizeSpec};
use pn_sbc::{
    ALL_THEMES, FocusRing, KeyEvent, PaneId, PixelColor, RiskTier, SbcScene, SbcThemeId,
    WorkspaceKind, audit_all_component_tokens, audit_all_quantized_themes, build_theme_palette,
    component_tokens, decode_ansi_keys,
};
use pn_widgets::{
    APPROVAL_ESC_MICRO_HINT, BAND2_RESERVED_CLIPS, BAND2_RESERVED_OPS, DRAG_DEADZONE_PX,
    EscOutcome, EscPrecedence, FocusScope, HitMap, MODAL_COOLDOWN_MS, ModalConfirmInput,
    PaintContext, PointerCapture, RenderContext, RovingFocus, SelectionModel, SplitRatioKernel,
    SurfaceProfile, TextEditOutcome, TextEditPrimitive, WIDGET_CATALOG, widget_key_from_sbc,
};

fn safety_entry(id: u64) -> OverlayEntry {
    OverlayEntry {
        id,
        layer: OverlayLayer::SafetyModal,
        title: "Approve command".to_owned(),
        bounds: Rect::new(40, 40, 240, 120),
        traps_focus: true,
    }
}

fn safety_meta() -> SafetyModalMeta {
    SafetyModalMeta {
        summary: "Run command".to_owned(),
        risk_tier_code: 2,
        cvd_safe: false,
    }
}

#[test]
fn cuj1_ime_validation_buffer_rev_freeze_and_esc_precedence() -> Result<(), Box<dyn Error>> {
    let mut edit = TextEditPrimitive::new(128);
    assert_eq!(
        edit.commit_text("hello "),
        TextEditOutcome::Updated { stripped_chars: 0 }
    );
    let rev = edit.buffer_rev();

    // Non-char-boundary cursor or clause fails closed.
    assert_eq!(
        edit.set_preedit("\u{65e5}\u{672c}", &[], 1),
        TextEditOutcome::Ignored
    );
    assert_eq!(
        edit.set_preedit(
            "\u{65e5}\u{672c}",
            &[ImeClauseRange {
                start: 1,
                end: 3,
                selected: true
            }],
            0
        ),
        TextEditOutcome::Ignored
    );
    assert_eq!(edit.buffer_rev(), rev);

    // Valid CJK preedit freezes buffer_rev and suppresses submit/shortcuts.
    assert_eq!(
        edit.set_preedit(
            "\u{65e5}\u{672c}",
            &[ImeClauseRange {
                start: 0,
                end: 3,
                selected: true
            }],
            3
        ),
        TextEditOutcome::PreeditUpdated
    );
    assert_eq!(edit.buffer_rev(), rev);
    assert!(!edit.allow_submit_or_shortcut());

    let mut overlays = OverlayDispatcher::new();
    overlays.push_with_trigger(
        OverlayEntry {
            id: 10,
            layer: OverlayLayer::CommandPalette,
            title: "Palette".to_owned(),
            bounds: Rect::new(20, 20, 200, 100),
            traps_focus: true,
        },
        Some(99),
        Some(1),
    )?;

    assert_eq!(
        EscPrecedence::resolve(&mut overlays, false, true, false, true),
        EscOutcome::CancelledImePreedit
    );
    assert_eq!(edit.cancel_preedit(), TextEditOutcome::PreeditCancelled);
    assert_eq!(edit.buffer_rev(), rev);

    assert_eq!(
        EscPrecedence::resolve(&mut overlays, false, false, true, true),
        EscOutcome::ClosedTransientPopover
    );
    assert_eq!(
        EscPrecedence::resolve(&mut overlays, false, false, false, true),
        EscOutcome::ClearedFilterOrSelection
    );
    match EscPrecedence::resolve(&mut overlays, false, false, false, false) {
        EscOutcome::DismissedOverlay {
            entry,
            restore_focus,
        } => {
            assert_eq!(entry.id, 10);
            assert_eq!(restore_focus, Some(99));
        }
        other => panic!("expected DismissedOverlay, got {other:?}"),
    }

    let mut focus = FocusScope::new();
    let scene = SbcScene::new(
        1280,
        720,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        PixelColor::Indexed(32),
        PixelColor::Indexed(0),
    )?;
    focus.set_landmarks(FocusRing::from_scene(&scene));
    focus.set_widgets(vec![WidgetId(1), WidgetId(99)]);
    assert_eq!(focus.restore(Some(99), Some(1)), Some(WidgetId(99)));
    assert_eq!(focus.cycle_landmark(false), Some(PaneId::Editor));
    assert_eq!(focus.cycle_landmark(true), Some(PaneId::Rail));

    assert_eq!(decode_ansi_keys(b"\x1b[17~"), vec![KeyEvent::F6]);
    assert_eq!(widget_key_from_sbc(KeyEvent::F6), pn_core::WidgetKey::F6);

    // INV-GUI-02 paste strips Unicode Tags, BiDi overrides, and controls.
    assert_eq!(
        edit.paste("ok\u{E0041}\u{202E}\u{200B}!"),
        TextEditOutcome::Updated { stripped_chars: 3 }
    );
    assert_eq!(edit.text(), "hello ok!");
    Ok(())
}

#[test]
fn text_edit_insert_char_is_suppressed_while_composing() {
    let mut edit = TextEditPrimitive::new(16);
    assert_eq!(
        edit.insert_char('a'),
        TextEditOutcome::Updated { stripped_chars: 0 }
    );
    let rev = edit.buffer_rev();
    assert_eq!(
        edit.set_preedit("\u{65e5}\u{672c}", &[], 6),
        TextEditOutcome::PreeditUpdated
    );

    // Composition guard: same outcome as `paste` and `backspace`, state frozen.
    assert_eq!(
        edit.insert_char('b'),
        TextEditOutcome::SuppressedDuringComposition
    );
    assert_eq!(edit.text(), "a");
    assert_eq!(
        edit.preedit().map(|p| p.text.as_str()),
        Some("\u{65e5}\u{672c}")
    );
    assert_eq!(edit.buffer_rev(), rev);

    // `commit_text` keeps its IME semantics: clear preedit, insert once, advance once.
    assert_eq!(
        edit.commit_text("\u{65e5}\u{672c}"),
        TextEditOutcome::Updated { stripped_chars: 0 }
    );
    assert_eq!(edit.text(), "a\u{65e5}\u{672c}");
    assert!(edit.preedit().is_none());
    assert_eq!(edit.buffer_rev(), rev + 1);
}

#[test]
fn paste_of_only_unsafe_chars_reports_stripped_and_keeps_buffer_rev() {
    let mut edit = TextEditPrimitive::new(128);
    assert_eq!(
        edit.paste("ab"),
        TextEditOutcome::Updated { stripped_chars: 0 }
    );
    let rev = edit.buffer_rev();
    assert_eq!(rev, 1);

    // Every char stripped: distinct outcome, count observable, buffer and rev frozen.
    assert_eq!(
        edit.paste("\u{202E}\u{200B}"),
        TextEditOutcome::Stripped { stripped_chars: 2 }
    );
    assert_eq!(edit.text(), "ab");
    assert_eq!(edit.cursor_byte(), 2);
    assert_eq!(edit.buffer_rev(), rev);

    // Partially stripped paste still inserts and advances rev once.
    assert_eq!(
        edit.paste("c\u{E0041}"),
        TextEditOutcome::Updated { stripped_chars: 1 }
    );
    assert_eq!(edit.text(), "abc");
    assert_eq!(edit.buffer_rev(), rev + 1);

    // Empty paste stays Ignored; zero-capacity truncation with a clean char stays Ignored.
    assert_eq!(edit.paste(""), TextEditOutcome::Ignored);
    let mut full = TextEditPrimitive::new(0);
    assert_eq!(full.paste("x"), TextEditOutcome::Ignored);
    assert_eq!(
        full.paste("\u{202E}"),
        TextEditOutcome::Stripped { stripped_chars: 1 }
    );
    assert_eq!(full.buffer_rev(), 0);
}

#[test]
fn cuj2_mid_drag_safety_modal_cooldown_alt_a_and_clock_regression() -> Result<(), Box<dyn Error>> {
    let mut overlays = OverlayDispatcher::new();
    let mut hit_map = HitMap::new();
    assert!(hit_map.push(WidgetId(10), RenderBand::Chrome, Rect::new(0, 0, 100, 100)));
    assert!(hit_map.push(
        WidgetId(20),
        RenderBand::Overlay,
        Rect::new(40, 40, 240, 120)
    ));

    let mut capture = PointerCapture::new();
    let mut split = SplitRatioKernel::new(FlexDirection::Row, 5_000, 2);
    capture.begin(WidgetId(10), PointerButton::Primary, 50, 50);
    assert!(!capture.update_move(52, 51));
    assert!(capture.update_move(50 + DRAG_DEADZONE_PX, 50));
    split.set_preview_bp(7_500);

    overlays.push_safety_modal_with_trigger(safety_entry(7), safety_meta(), Some(10), Some(1))?;
    let aborted = capture.on_safety_modal_mounted(1_000);
    assert_eq!(aborted, Some(WidgetId(10)));
    assert!(!capture.is_dragging());
    split.revert_preview();
    assert_eq!(split.effective_ratio_bp(), 5_000);

    // HitMap blocks Band 0/1 while SafetyModal is unminimized.
    assert_eq!(hit_map.hit_test(10, 10, &overlays), None);
    assert_eq!(
        hit_map.hit_test(60, 60, &overlays).map(|h| h.widget_id),
        Some(WidgetId(20))
    );

    // Esc step 1 blocks Escape on active SafetyModal.
    assert_eq!(
        EscPrecedence::resolve(&mut overlays, false, false, true, true),
        EscOutcome::BlockedBySafetyModal {
            hint: APPROVAL_ESC_MICRO_HINT
        }
    );

    // Lazy 300 ms cooldown rejects premature PointerDown, down-before+up-after, and KeyConfirm.
    assert!(!capture.allow_modal_confirm(ModalConfirmInput::PointerDown, 1_020));
    assert!(
        !capture.allow_modal_confirm(ModalConfirmInput::PointerUp, 1_000 + MODAL_COOLDOWN_MS + 5)
    );
    assert!(!capture.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 1_200));

    // Clock regression re-anchors deadline instead of bypassing cooldown.
    assert!(!capture.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 500));
    assert!(!capture.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 799));
    assert!(capture.allow_modal_confirm(ModalConfirmInput::PointerDown, 800));
    assert!(capture.allow_modal_confirm(ModalConfirmInput::PointerUp, 801));

    // Alt+A minimize unblocks HitMap without resolving the modal.
    assert_eq!(
        overlays.toggle_minimize_top_safety_modal(),
        Some((7, OverlayState::Minimized))
    );
    assert_eq!(
        hit_map.hit_test(10, 10, &overlays).map(|h| h.widget_id),
        Some(WidgetId(10))
    );
    assert!(overlays.contains_layer(OverlayLayer::SafetyModal));
    Ok(())
}

#[test]
fn paint_context_seals_band2_and_reserves_ops_and_clips() -> Result<(), Box<dyn Error>> {
    const { assert!(BAND2_RESERVED_OPS < MAX_DISPLAY_OPS) };
    let mut overlays = OverlayDispatcher::new();
    overlays.push_safety_modal(safety_entry(1), safety_meta())?;
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    aria.set_safety_modal_active(true);
    let render = RenderContext::new(
        SbcThemeId::ShunyaDark,
        SurfaceProfile::Sbc512MiB,
        false,
        100,
    );

    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        // DEG-SHADOW-FLAT skips ShadowRect on ShunyaDark / SBC.
        ctx.push_chrome_op(DisplayOp::ShadowRect {
            rect: Rect::new(0, 0, 10, 10),
            spread_px: 1,
            blur_px: 4,
            radius_px: 0,
            color_argb: 0x8000_0000,
        })?;
        assert_eq!(ctx.op_count(), 0);

        // Leave lingering Band 0 clips open up to the reserved Band 2 ceiling.
        for _ in 0..(MAX_CLIP_DEPTH - BAND2_RESERVED_CLIPS) {
            ctx.push_chrome_op(DisplayOp::ClipPush {
                rect: Rect::new(0, 0, 100, 100),
                radius_px: 0,
            })?;
        }
        assert_eq!(
            ctx.push_chrome_op(DisplayOp::ClipPush {
                rect: Rect::new(0, 0, 10, 10),
                radius_px: 0,
            }),
            Err(DisplayListError::ClipStackOverflow {
                max: MAX_CLIP_DEPTH - BAND2_RESERVED_CLIPS
            })
        );

        ctx.push_glyph_slab_text(
            Rect::new(0, 0, 64, 16),
            8,
            1,
            0xFFFF_FFFF,
            0xFF00_0000,
            "OK\u{65e5}",
        )?;
        let token = ctx.begin_band2_pass(&overlays)?;
        assert_eq!(
            ctx.push_band2_op(
                &token,
                DisplayOp::FillRect {
                    rect: Rect::new(10, 10, 50, 20),
                    color_argb: 0x80FF_0000,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                }
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        ctx.push_band2_op(
            &token,
            DisplayOp::FillRect {
                rect: Rect::new(10, 10, 50, 20),
                color_argb: 0xFF10_2030,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        assert_eq!(
            ctx.push_glyph_slab_text(
                Rect::new(0, 0, 64, 16),
                8,
                1,
                0xFFFF_FFFF,
                0xFF00_0000,
                "blocked",
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        let Some(aria_builder) = ctx.aria_mut() else {
            panic!("aria builder must be attached");
        };
        assert!(aria_builder.push_node(
            5,
            None,
            A11yRole::Button,
            Rect::new(0, 0, 40, 20),
            A11yStateFlags::default(),
            A11yLivePoliteness::Polite,
            "Bearer sk-secret123456\u{E0041}",
            "",
            "",
        ));
        ctx.finalize()?;
    }

    assert!(list.is_safety_sealed());
    assert_eq!(glyph_buf, "OK\u{65e5}");
    let snap = aria.finish();
    assert!(snap.nodes[0].flags.contains(A11yStateFlags::INERT));
    assert!(!snap.nodes[0].label.contains("sk-secret123456"));
    assert!(!snap.nodes[0].label.contains('\u{E0041}'));
    Ok(())
}

#[test]
fn tokens_48_state_audit_layout_reuse_and_sbc_cell_backend() -> Result<(), Box<dyn Error>> {
    let ct_report = audit_all_component_tokens();
    assert_eq!(ct_report.states_checked, ALL_THEMES.len() * 2);
    assert_eq!(ct_report.states_checked, 48);
    assert!(
        ct_report.passed,
        "component token audit failed: {ct_report:?}"
    );
    let pal_report = audit_all_quantized_themes();
    assert_eq!(pal_report.states_checked, 48);
    assert!(pal_report.passed, "palette audit failed: {pal_report:?}");
    let ct = component_tokens(SbcThemeId::PrangriDark, false);
    assert_eq!(
        build_theme_palette(SbcThemeId::PrangriDark).get(37),
        Some(ct.focus_ring)
    );

    // LayoutTree clear + compute_into parity and capacity retention.
    let mut tree = LayoutTree::new();
    let mut out = Vec::new();
    let vp = Rect::new(0, 0, 320, 200);
    let mut saved_cap = 0usize;
    for pass in 0..3 {
        tree.clear();
        let root = tree.add_root(LayoutStyle::default())?;
        let _ = tree.add_child(
            root,
            LayoutStyle {
                width: SizeSpec::Fixed(80),
                ..LayoutStyle::default()
            },
        )?;
        let _ = tree.add_child(
            root,
            LayoutStyle {
                width: SizeSpec::Fill(1),
                ..LayoutStyle::default()
            },
        )?;
        let expected = tree.compute(vp)?;
        tree.compute_into(vp, &mut out)?;
        assert_eq!(out, expected);
        if pass == 0 {
            saved_cap = out.capacity();
        } else {
            assert_eq!(out.capacity(), saved_cap);
        }
    }

    // Telemetry dirty source tracking.
    let mut sink = RingTelemetrySink::default();
    sink.record_dirty_source(DirtyReason::Input, 42);
    assert_eq!(sink.last_dirty_reason(), DirtyReason::Input);
    assert_eq!(sink.dirty_source_widget_id(), 42);

    // RovingFocus and SelectionModel smoke checks.
    let mut rf = RovingFocus::new(3);
    assert_eq!(rf.move_prev(), 2);
    assert_eq!(rf.move_next(), 0);
    let mut sel = SelectionModel::new();
    sel.select_single(2);
    sel.select_range_to(4);
    assert_eq!(sel.contiguous_range(), Some(2..5));

    // Catalog completeness.
    assert!(!WIDGET_CATALOG.is_empty());

    // DisplayListCellBackend via pn_render keeps 0 B vector tiles and skips ShadowRect.
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(0, 0, 80, 32),
            spread_px: 1,
            blur_px: 2,
            radius_px: 0,
            color_argb: 0xFF00_0000,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 32, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFEB_F3F9,
            bg_argb: 0xFF05_1925,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )?;
    let mut backend = pn_render::DisplayListCellBackend::new(
        40,
        12,
        build_theme_palette(SbcThemeId::PrangriDark),
    )?;
    backend.set_glyph_buffer("TEST");
    backend.submit_frame(&list, &[])?;
    assert_eq!(backend.vector_tile_bytes(), 0);
    assert_eq!(backend.stats().shadow_ops_skipped, 1);
    assert_eq!(backend.grid().cell(0, 0).map(|c| c.ch), Some('T'));
    assert_eq!(backend.grid().cell(3, 0).map(|c| c.ch), Some('T'));
    Ok(())
}

#[test]
fn synthetic_aria_child_id_is_disjoint_injective_and_handles_extremes() {
    use pn_widgets::synthetic_aria_child_id;
    use std::collections::BTreeSet;

    let mut seen = BTreeSet::new();
    for parent in 0u64..256 {
        for slot in 0u16..32 {
            let id = synthetic_aria_child_id(parent, slot);
            assert!(id >= 10_000, "synthetic id {id} overlaps sequential ids");
            assert_ne!(id, parent);
            assert!(
                seen.insert(id),
                "duplicate synthetic id for ({parent}, {slot})"
            );
        }
    }
    assert_eq!(seen.len(), 256 * 32);

    let mut max_seen = BTreeSet::new();
    for slot in [0u16, 1, 2, 10, 100, u16::MAX] {
        let id = synthetic_aria_child_id(u64::MAX, slot);
        assert_ne!(id, 0);
        assert_ne!(id, u64::MAX);
        assert!(max_seen.insert(id), "collision for (u64::MAX, {slot})");
    }
}
