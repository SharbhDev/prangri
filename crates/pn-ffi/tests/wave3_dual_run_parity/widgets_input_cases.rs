// Test cases, included so that test names do not change.

#[test]
fn pn_widgets_esc_precedence_exhaustive_dual_run_parity() {
    use pn_widgets::{EscOutcome, EscPrecedence};

    assert_eq!(sn_widgets::input_verify(), 1);
    let mut checked = 0usize;
    for mask in 0u8..64u8 {
        let has_safety = (mask & 1) != 0;
        let focus_inside = (mask & 2) != 0;
        let ime_preedit = (mask & 4) != 0;
        let popover = (mask & 8) != 0;
        let filter_or_sel = (mask & 16) != 0;
        let dismissible = (mask & 32) != 0;

        let mut overlays = OverlayDispatcher::new();
        if dismissible {
            let _ = overlays.push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::CommandPalette,
                title: "Palette".to_owned(),
                bounds: Rect::new(0, 0, 200, 100),
                traps_focus: true,
            });
        }
        if has_safety {
            let _ = overlays.push(OverlayEntry {
                id: 2,
                layer: OverlayLayer::SafetyModal,
                title: "Safety".to_owned(),
                bounds: Rect::new(0, 0, 200, 100),
                traps_focus: true,
            });
        }

        let r_code = match EscPrecedence::resolve(
            &mut overlays,
            focus_inside,
            ime_preedit,
            popover,
            filter_or_sel,
        ) {
            EscOutcome::BlockedBySafetyModal { .. } => 0u8,
            EscOutcome::CancelledImePreedit => 1u8,
            EscOutcome::ClosedTransientPopover => 2u8,
            EscOutcome::ClearedFilterOrSelection => 3u8,
            EscOutcome::DismissedOverlay { .. } => 4u8,
            EscOutcome::Unhandled => 5u8,
        };
        let s_code = sn_widgets::esc_precedence_resolve(
            has_safety,
            focus_inside,
            ime_preedit,
            popover,
            filter_or_sel,
            dismissible,
        );
        assert_eq!(s_code, r_code, "esc_precedence mismatch mask={mask}");
        checked += 1;
    }
    assert_eq!(checked, 64);
}

#[test]
fn pn_widgets_pointer_capture_dual_run_matches_rust_oracle() {
    use pn_core::{PointerButton, WidgetId};
    use pn_widgets::{ModalConfirmInput, PointerCapture};

    let mut r_cap = PointerCapture::new();
    let mut s_cap = sn_widgets::pointer_capture_new();

    // Dead-zone boundary check across small offsets and negative deltas.
    for (sx, sy) in [(10, 20), (-5, -5)] {
        r_cap.begin(WidgetId(42), PointerButton::Primary, sx, sy);
        assert!(sn_widgets::pointer_capture_begin(&mut s_cap, 42, 0, sx, sy));
        for dist in 0..=6 {
            let rx = sx + dist;
            let ry = sy;
            assert_eq!(
                sn_widgets::pointer_capture_update_move(&mut s_cap, rx, ry),
                r_cap.update_move(rx, ry),
                "dead-zone mismatch at dist={dist}"
            );
        }
        let r_end = r_cap.end();
        let s_end = sn_widgets::pointer_capture_end(&mut s_cap);
        assert_eq!(s_end.had_owner != 0, r_end.is_some());
        if let Some((owner, dragging)) = r_end {
            assert_eq!(s_end.owner_id, owner.0);
            assert_eq!(s_end.was_dragging != 0, dragging);
        }
    }

    // Extreme i32 coordinates must not overflow or trap.
    r_cap.begin(WidgetId(99), PointerButton::Secondary, i32::MIN, i32::MIN);
    assert!(sn_widgets::pointer_capture_begin(
        &mut s_cap,
        99,
        1,
        i32::MIN,
        i32::MIN
    ));
    assert_eq!(
        sn_widgets::pointer_capture_update_move(&mut s_cap, i32::MAX, i32::MAX),
        r_cap.update_move(i32::MAX, i32::MAX)
    );

    // Cancel clears owner and dragging.
    let r_cancel = r_cap.cancel();
    let s_cancel = sn_widgets::pointer_capture_cancel(&mut s_cap);
    assert_eq!(s_cancel.had_owner != 0, r_cancel.is_some());
    assert_eq!(s_cancel.owner_id, r_cancel.map_or(0, |id| id.0));
    assert_eq!(s_cancel.was_dragging, 0);

    // SafetyModal mount aborts active drag and enforces 300 ms lazy cooldown.
    r_cap.begin(WidgetId(7), PointerButton::Primary, 0, 0);
    assert!(sn_widgets::pointer_capture_begin(&mut s_cap, 7, 0, 0, 0));
    assert!(r_cap.update_move(5, 0));
    assert!(sn_widgets::pointer_capture_update_move(&mut s_cap, 5, 0));

    let r_abort = r_cap.on_safety_modal_mounted(1_000);
    let s_abort = sn_widgets::pointer_capture_on_safety_modal_mounted(&mut s_cap, 1_000);
    assert_eq!(s_abort.had_owner != 0, r_abort.is_some());
    assert_eq!(s_abort.owner_id, r_abort.map_or(0, |id| id.0));
    assert_eq!(s_abort.was_dragging, 0);

    let steps = [
        (ModalConfirmInput::PointerDown, 0u8, 1_299u64),
        (ModalConfirmInput::KeyConfirm, 2u8, 900u64), // clock regression re-anchors
        (ModalConfirmInput::PointerDown, 0u8, 1_199u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_200u64), // no fresh down
        (ModalConfirmInput::PointerDown, 0u8, 1_200u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_201u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_202u64), // flag consumed
        (ModalConfirmInput::KeyConfirm, 2u8, 1_203u64),
    ];
    for (r_in, s_in, now_ms) in steps {
        assert_eq!(
            sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, s_in, now_ms),
            r_cap.allow_modal_confirm(r_in, now_ms),
            "modal confirm mismatch at now_ms={now_ms} input={r_in:?}"
        );
        assert_eq!(s_cap.cooldown_rejections, r_cap.cooldown_rejections());
    }

    // Saturation at u64::MAX - 10.
    let _ = r_cap.on_safety_modal_mounted(u64::MAX - 10);
    let _ = sn_widgets::pointer_capture_on_safety_modal_mounted(&mut s_cap, u64::MAX - 10);
    assert_eq!(
        s_cap.modal_cooldown_until_ms,
        r_cap.modal_cooldown_until_ms().unwrap_or(0)
    );
    assert_eq!(
        sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, 0, u64::MAX - 1),
        r_cap.allow_modal_confirm(ModalConfirmInput::PointerDown, u64::MAX - 1)
    );

    r_cap.on_safety_modal_closed();
    assert!(sn_widgets::pointer_capture_on_safety_modal_closed(
        &mut s_cap
    ));
    assert_eq!(
        sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, 1, 0),
        r_cap.allow_modal_confirm(ModalConfirmInput::PointerUp, 0)
    );
}

#[test]
fn pn_widgets_split_ratio_dual_run_matches_rust_oracle() {
    use pn_core::WidgetId;
    use pn_widgets::{SplitRatioKernel, SplitTabStrip, WidgetAction};

    assert_eq!(sn_widgets::split_ratio_verify(), 1);
    for init in [0u16, 499, 500, 5_000, 9_500, 9_501, u16::MAX] {
        let r_k = SplitRatioKernel::new(FlexDirection::Row, init, 4);
        let s_k = sn_widgets::split_ratio_new(0, u32::from(init), 4);
        assert_eq!(s_k.ratio_bp, u32::from(r_k.ratio_bp()));
        assert_eq!(
            sn_widgets::split_clamp_ratio_bp(u32::from(init)),
            u32::from(r_k.ratio_bp())
        );
    }

    let mut r_k = SplitRatioKernel::new(FlexDirection::Row, 5_000, 4);
    let mut s_k = sn_widgets::split_ratio_new(0, 5_000, 4);
    for preview in [0u16, 499, 7_250, 9_501, u16::MAX] {
        r_k.set_preview_bp(preview);
        let s_p = sn_widgets::split_ratio_set_preview(&mut s_k, u32::from(preview));
        assert_eq!(s_p, u32::from(r_k.effective_ratio_bp()));
        assert_eq!(
            sn_widgets::split_ratio_effective_bp(&s_k),
            u32::from(r_k.effective_ratio_bp())
        );
    }
    r_k.revert_preview();
    assert_eq!(
        sn_widgets::split_ratio_revert_preview(&mut s_k),
        u32::from(r_k.ratio_bp())
    );
    r_k.set_preview_bp(8_000);
    let _ = sn_widgets::split_ratio_set_preview(&mut s_k, 8_000);
    assert_eq!(
        sn_widgets::split_ratio_commit_preview(&mut s_k),
        u32::from(r_k.commit_preview())
    );

    let mut r_strip = SplitTabStrip::new(
        WidgetId(1),
        "split",
        Vec::new(),
        FlexDirection::Row,
        8_000,
        4,
    );
    for delta in [i32::MIN, -10_000, -500, 0, 500, 10_000, i32::MAX] {
        let r_next = match r_strip.nudge_split(delta) {
            WidgetAction::SplitChanged { ratio_bp, .. } => u32::from(ratio_bp),
            other => panic!("unexpected action: {other:?}"),
        };
        let s_next = sn_widgets::split_ratio_nudge_bp(&mut s_k, delta);
        assert_eq!(s_next, r_next, "nudge mismatch delta={delta}");
    }
}
