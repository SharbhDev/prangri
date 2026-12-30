use super::*;

fn new_canvas_wb() -> PrangriWorkbench {
    PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"))
}

#[test]
fn canvas_turn0_hint_renders_in_header_and_retires_via_esc_click_alt_s_and_palette() {
    use pn_core::ChromePosture;

    // 1. Fresh Canvas workbench shows turn-0 hint inside y: 0..16 with zero HairlineRule ops.
    let mut wb = new_canvas_wb();
    assert!(!wb.canvas_hint_dismissed());
    assert!(wb.should_show_canvas_turn0_hint());
    let chip_rect = wb
        .canvas_turn0_hint_rect()
        .unwrap_or_else(|| panic!("expected turn-0 hint rect on fresh Canvas"));
    assert!(chip_rect.y >= 0 && chip_rect.y as u32 + chip_rect.height <= HEADER_HEIGHT_PX);
    assert_eq!(
        chip_rect.width,
        (CANVAS_TURN0_HINT_TEXT.len() as u32) * 8 + 8
    );

    let rep0 = wb
        .step_frame(0)
        .unwrap_or_else(|e| panic!("step_frame 0 failed: {e}"));
    assert!(rep0.painted);
    assert!(
        !wb.last_display_ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::HairlineRule { .. })),
        "Canvas resting header must omit decorative HairlineRule"
    );
    assert!(
        wb.last_display_ops().iter().any(|t| matches!(
            t.op,
            DisplayOp::GlyphSlab { rect, cols, .. }
                if rect.y >= 0
                    && (rect.y as u32) < HEADER_HEIGHT_PX
                    && usize::from(cols) == CANVAS_TURN0_HINT_TEXT.len()
        )),
        "expected GlyphSlab for CANVAS_TURN0_HINT_TEXT in header"
    );
    let hash_with_hint = wb.fnv1a64();

    // 2. Pinned posture hides the turn-0 hint; returning to Canvas restores it before dismissal.
    let _ = wb.set_chrome_posture(ChromePosture::Pinned, false);
    assert!(!wb.should_show_canvas_turn0_hint());
    assert!(wb.canvas_turn0_hint_rect().is_none());
    let _ = wb.set_chrome_posture(ChromePosture::Canvas, false);
    assert!(wb.should_show_canvas_turn0_hint());

    // 3. Esc retires the hint permanently without dirtying panes, then settles to 0 Hz idle.
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 10);
    assert!(wb.canvas_hint_dismissed());
    assert!(!wb.should_show_canvas_turn0_hint());
    let rep_esc = wb
        .step_frame(20_000)
        .unwrap_or_else(|e| panic!("step_frame after esc failed: {e}"));
    assert!(rep_esc.painted);
    assert_eq!(rep_esc.dirty_panes, 0);
    assert_ne!(wb.fnv1a64(), hash_with_hint);
    let idle = wb
        .step_frame(30_000)
        .unwrap_or_else(|e| panic!("idle frame failed: {e}"));
    assert!(!idle.painted);
    assert_eq!(idle.idle_timers, 0);

    // 4. Clicking the hint chip center returns ChromeOrOutside and retires the hint.
    let mut click_wb = new_canvas_wb();
    let click_rect = click_wb
        .canvas_turn0_hint_rect()
        .unwrap_or_else(|| panic!("expected chip rect"));
    let cx = click_rect.x + (click_rect.width / 2) as i32;
    let cy = click_rect.y + (click_rect.height / 2) as i32;
    assert_eq!(
        click_wb.handle_pointer_click(cx, cy),
        WorkbenchClickResult::ChromeOrOutside
    );
    assert!(click_wb.canvas_hint_dismissed());

    // 5. Alt+S peeks chrome and retires the turn-0 hint; Esc closes peek and keeps it retired.
    let mut alt_s_wb = new_canvas_wb();
    let alt_s = KeyChord::alt(KeyEvent::Char('s'));
    assert_eq!(alt_s_wb.handle_key_chord(alt_s, 10), None);
    assert!(alt_s_wb.status_bar_peek_open());
    assert!(alt_s_wb.canvas_hint_dismissed());
    let _ = alt_s_wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 20);
    assert!(!alt_s_wb.status_bar_peek_open());
    assert!(alt_s_wb.canvas_hint_dismissed());

    // 6. OpenCommandPalette (Ctrl+P) and ToggleRail (Ctrl+B) retire the turn-0 hint.
    let mut palette_wb = new_canvas_wb();
    assert_eq!(
        palette_wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('p')), 10),
        Some(KeyAction::OpenCommandPalette)
    );
    assert!(palette_wb.canvas_hint_dismissed());

    let mut rail_wb = new_canvas_wb();
    assert_eq!(
        rail_wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), 10),
        Some(KeyAction::ToggleRail)
    );
    assert!(rail_wb.canvas_hint_dismissed());

    // 7. Open SafetyModal hides the turn-0 hint and preserves VER-SURF-27 Esc immunity.
    let mut modal_wb = new_canvas_wb();
    let modal = OverlayEntry {
        id: 7777,
        layer: OverlayLayer::SafetyModal,
        title: "Approval".to_owned(),
        bounds: Rect::new(100, 80, 200, 120),
        traps_focus: true,
    };
    assert!(modal_wb.open_overlay(modal).is_ok());
    assert!(!modal_wb.should_show_canvas_turn0_hint());
    let _ = modal_wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 30);
    assert!(
        modal_wb
            .overlays()
            .contains_layer(OverlayLayer::SafetyModal)
    );
    assert!(modal_wb.is_safety_esc_hint_visible());
    assert!(!modal_wb.canvas_hint_dismissed());
}
