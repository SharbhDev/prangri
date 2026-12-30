use super::*;

fn entry(id: u64, layer: OverlayLayer) -> OverlayEntry {
    OverlayEntry {
        id,
        layer,
        title: format!("overlay-{id}"),
        bounds: Rect::new(0, 0, 120, 40),
        traps_focus: layer >= OverlayLayer::CommandPalette,
    }
}

fn boxed(id: u64, layer: OverlayLayer, bounds: Rect) -> OverlayEntry {
    OverlayEntry {
        id,
        layer,
        title: format!("overlay-{id}"),
        bounds,
        traps_focus: layer >= OverlayLayer::CommandPalette,
    }
}

#[test]
fn inv_gui_08_occlusion_uses_rect_intersection_and_layer_order() {
    let web = Rect::new(0, 0, 400, 300);
    let mut stack = OverlayDispatcher::new();
    assert!(
        stack
            .push(boxed(1, OverlayLayer::EmbeddedWebView, web))
            .is_ok()
    );
    assert!(!stack.is_webview_occluded());

    // Tooltip outside the webview (edge-adjacent) does not occlude it.
    assert!(
        stack
            .push(boxed(2, OverlayLayer::Tooltip, Rect::new(400, 0, 80, 20)))
            .is_ok()
    );
    assert!(!stack.is_webview_occluded());
    assert_eq!(
        stack.hit_test(10, 10),
        OverlayHitTarget::Card {
            id: 1,
            layer: OverlayLayer::EmbeddedWebView,
        }
    );

    // Overlapping context menu occludes it.
    assert!(
        stack
            .push(boxed(
                3,
                OverlayLayer::ContextMenu,
                Rect::new(390, 290, 40, 40)
            ))
            .is_ok()
    );
    assert!(stack.is_webview_occluded());
    assert_eq!(stack.hit_test(10, 10), OverlayHitTarget::PassThrough);
    assert!(stack.dismiss(3).is_some());
    assert!(!stack.is_webview_occluded());

    // A second webview never occludes the first (same layer, not above).
    assert!(
        stack
            .push(boxed(
                4,
                OverlayLayer::EmbeddedWebView,
                Rect::new(10, 10, 50, 50)
            ))
            .is_ok()
    );
    assert!(!stack.is_webview_occluded());

    // SafetyModal occludes unconditionally, even with no overlap and while minimized.
    assert!(
        stack
            .push(boxed(
                5,
                OverlayLayer::SafetyModal,
                Rect::new(1000, 1000, 50, 50)
            ))
            .is_ok()
    );
    assert!(stack.is_webview_occluded());
    assert!(stack.set_minimized(5, true));
    assert!(stack.is_webview_occluded());
    assert!(
        stack
            .resolve_safety_modal(5, SafetyDecision::Deny)
            .is_some()
    );
    assert!(!stack.is_webview_occluded());

    // SafetyModal occludes fail-closed even before any webview mounts.
    let mut lone = OverlayDispatcher::new();
    assert!(
        lone.push(boxed(9, OverlayLayer::CommandPalette, web))
            .is_ok()
    );
    assert!(!lone.is_webview_occluded());
    assert!(lone.push(boxed(10, OverlayLayer::SafetyModal, web)).is_ok());
    assert!(lone.is_webview_occluded());
}

#[test]
fn pop_dismiss_and_pop_protected_guard_safety_modal_without_priority_inversion() {
    let mut stack = OverlayDispatcher::new();
    assert!(stack.push(entry(1, OverlayLayer::ContextMenu)).is_ok());
    assert!(stack.push(entry(2, OverlayLayer::CommandPalette)).is_ok());
    assert!(stack.contains_layer(OverlayLayer::CommandPalette));

    assert_eq!(stack.pop_protected().map(|e| e.id), Some(2));
    assert!(!stack.contains_layer(OverlayLayer::CommandPalette));

    assert!(stack.push(entry(3, OverlayLayer::SafetyModal)).is_ok());
    assert!(stack.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(stack.pop_protected(), None);
    assert_eq!(stack.pop(), None);
    assert_eq!(stack.dismiss(3), None);
    assert_eq!(stack.len(), 2);

    // Lower-layer overlay pushed after SafetyModal cannot invert priority on Escape.
    assert!(stack.push(entry(4, OverlayLayer::Tooltip)).is_ok());
    assert_eq!(stack.top().map(|e| e.id), Some(3));
    assert_eq!(stack.pop_protected(), None);
    assert_eq!(stack.len(), 3);

    // Minimize yields focus/paint while keeping SafetyModal occlusion active.
    assert_eq!(
        stack.toggle_minimize_top_safety_modal(),
        Some((3, OverlayState::Minimized))
    );
    assert!(stack.has_minimized_safety_modal());
    assert!(stack.contains_layer(OverlayLayer::SafetyModal));
    assert!(stack.is_webview_occluded());
    assert_eq!(stack.top().map(|e| e.id), Some(1));

    // Restore brings SafetyModal back to top focus.
    assert_eq!(
        stack.toggle_minimize_top_safety_modal(),
        Some((3, OverlayState::Active))
    );
    assert_eq!(stack.top().map(|e| e.id), Some(3));

    // Only resolve_safety_modal removes SafetyModal.
    assert_eq!(
        stack
            .resolve_safety_modal(3, SafetyDecision::Allow)
            .map(|(e, d)| (e.id, d)),
        Some((3, SafetyDecision::Allow))
    );
    assert!(!stack.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(stack.pop_protected().map(|e| e.id), Some(1));
    assert_eq!(stack.pop_protected().map(|e| e.id), Some(4));
}

#[test]
fn push_rejects_unsafe_titles_and_zero_area_bounds() {
    let mut stack = OverlayDispatcher::new();
    for bad_title in [
        String::new(),
        " leading".to_owned(),
        "trailing ".to_owned(),
        "bidi\u{202E}spoof".to_owned(),
        "zwsp\u{200B}hidden".to_owned(),
        "tag\u{E0001}hidden".to_owned(),
        "ctrl\nline".to_owned(),
        "x".repeat(MAX_OVERLAY_TITLE_BYTES + 1),
    ] {
        let mut e = entry(10, OverlayLayer::SafetyModal);
        e.title = bad_title;
        assert_eq!(stack.push(e), Err(OverlayError::InvalidTitle));
    }

    let mut zero_w = entry(11, OverlayLayer::SafetyModal);
    zero_w.bounds = Rect::new(0, 0, 0, 40);
    assert_eq!(stack.push(zero_w), Err(OverlayError::InvalidBounds));

    let mut zero_h = entry(12, OverlayLayer::SafetyModal);
    zero_h.bounds = Rect::new(0, 0, 120, 0);
    assert_eq!(stack.push(zero_h), Err(OverlayError::InvalidBounds));
    assert!(stack.is_empty());
}

#[test]
fn safety_modal_enforces_layer_focus_trap_and_safe_summary() {
    let mut stack = OverlayDispatcher::new();
    let mut no_trap = entry(20, OverlayLayer::SafetyModal);
    no_trap.traps_focus = false;
    assert_eq!(stack.push(no_trap), Err(OverlayError::InvalidSafetyModal));

    let valid_meta = SafetyModalMeta {
        summary: "Approve workspace export".to_owned(),
        risk_tier_code: 2,
        cvd_safe: false,
    };
    assert_eq!(
        stack.push_safety_modal(entry(21, OverlayLayer::Tooltip), valid_meta.clone()),
        Err(OverlayError::InvalidSafetyModal)
    );

    for bad_summary in [
        String::new(),
        " leading".to_owned(),
        "bidi\u{202E}spoof".to_owned(),
        "ctrl\nline".to_owned(),
        "x".repeat(MAX_SAFETY_SUMMARY_BYTES + 1),
    ] {
        let meta = SafetyModalMeta {
            summary: bad_summary,
            risk_tier_code: 2,
            cvd_safe: false,
        };
        assert_eq!(
            stack.push_safety_modal(entry(22, OverlayLayer::SafetyModal), meta),
            Err(OverlayError::InvalidSafetyModal)
        );
    }

    assert!(
        stack
            .push_safety_modal(entry(23, OverlayLayer::SafetyModal), valid_meta)
            .is_ok()
    );
    assert_eq!(stack.len(), 1);
}

#[test]
fn rect_contains_handles_edges_negatives_max_bounds_and_zero_area() {
    let r = Rect::new(-10, 5, 20, 10);
    assert!(r.contains(-10, 5));
    assert!(r.contains(9, 14));
    assert!(!r.contains(-11, 5));
    assert!(!r.contains(10, 5));
    assert!(!r.contains(0, 4));
    assert!(!r.contains(0, 15));

    let edge_max = Rect::new(i32::MAX - 2, i32::MAX - 2, 10, 10);
    assert!(edge_max.contains(i32::MAX - 2, i32::MAX - 2));
    assert!(edge_max.contains(i32::MAX, i32::MAX));
    assert!(!edge_max.contains(i32::MAX - 3, i32::MAX));

    assert!(!Rect::new(0, 0, 0, 10).contains(0, 0));
    assert!(!Rect::new(0, 0, 10, 0).contains(0, 0));
}

#[test]
fn mount_generation_starts_at_one_increments_on_remount_and_checks_overflow() {
    let mut stack = OverlayDispatcher::new();
    assert!(stack.push(entry(42, OverlayLayer::CommandPalette)).is_ok());
    let gen1 = stack.mount_generation(42);
    assert_eq!(gen1, Some(1));
    assert!(stack.dismiss(42).is_some());
    assert_eq!(stack.mount_generation(42), None);

    assert!(stack.push(entry(42, OverlayLayer::CommandPalette)).is_ok());
    let gen2 = stack.mount_generation(42);
    assert_eq!(gen2, Some(2));
    assert!(gen2 > gen1);

    stack.next_order = u64::MAX;
    assert_eq!(
        stack.push(entry(99, OverlayLayer::ContextMenu)),
        Err(OverlayError::GenerationOverflow)
    );
}

#[test]
fn write_render_order_indices_matches_render_order_and_entry_at() {
    let mut stack = OverlayDispatcher::new();
    assert!(stack.push(entry(1, OverlayLayer::CommandPalette)).is_ok());
    assert!(stack.push(entry(2, OverlayLayer::ContextMenu)).is_ok());
    assert!(stack.push(entry(3, OverlayLayer::SafetyModal)).is_ok());
    stack.set_minimized(3, true);

    let mut indices = Vec::with_capacity(4);
    stack.write_render_order_indices(&mut indices);
    let expected: Vec<u64> = stack.render_order().into_iter().map(|e| e.id).collect();
    let actual: Vec<u64> = indices
        .iter()
        .filter_map(|&i| stack.entry_at(i).map(|e| e.id))
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(stack.entry_at(99), None);
}

#[test]
fn hit_test_and_click_absorb_scrim_and_block_priority_inversion() {
    let mut stack = OverlayDispatcher::new();
    assert!(
        stack
            .push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::CommandPalette,
                title: "Palette".to_owned(),
                bounds: Rect::new(100, 50, 200, 100),
                traps_focus: true,
            })
            .is_ok()
    );
    // Click inside card does not dismiss.
    assert_eq!(
        stack.dispatch_pointer_click(150, 80),
        OverlayClickOutcome::CardClicked {
            id: 1,
            layer: OverlayLayer::CommandPalette,
        }
    );
    assert_eq!(stack.len(), 1);
    // Click outside card dismisses CommandPalette via scrim.
    assert_eq!(
        stack.dispatch_pointer_click(10, 10),
        OverlayClickOutcome::ScrimDismissed {
            id: 1,
            layer: OverlayLayer::CommandPalette,
        }
    );
    assert!(stack.is_empty());

    assert!(
        stack
            .push(OverlayEntry {
                id: 10,
                layer: OverlayLayer::EmbeddedWebView,
                title: "WebView".to_owned(),
                bounds: Rect::new(20, 20, 180, 120),
                traps_focus: false,
            })
            .is_ok()
    );
    assert!(
        stack
            .push(OverlayEntry {
                id: 20,
                layer: OverlayLayer::SafetyModal,
                title: "Safety".to_owned(),
                bounds: Rect::new(200, 80, 160, 100),
                traps_focus: true,
            })
            .is_ok()
    );
    // Lower-layer overlay pushed after SafetyModal must not steal hit-testing.
    assert!(
        stack
            .push(OverlayEntry {
                id: 30,
                layer: OverlayLayer::Tooltip,
                title: "Tip".to_owned(),
                bounds: Rect::new(400, 40, 100, 50),
                traps_focus: false,
            })
            .is_ok()
    );

    assert_eq!(
        stack.dispatch_pointer_click(250, 100),
        OverlayClickOutcome::CardClicked {
            id: 20,
            layer: OverlayLayer::SafetyModal,
        }
    );
    assert_eq!(
        stack.dispatch_pointer_click(420, 60),
        OverlayClickOutcome::ScrimBlockedSafetyModal { id: 20 }
    );
    assert_eq!(
        stack.dispatch_pointer_click(50, 50),
        OverlayClickOutcome::ScrimBlockedSafetyModal { id: 20 }
    );
    assert!(stack.contains_layer(OverlayLayer::SafetyModal));

    // Minimize lets Tooltip receive clicks while keeping EmbeddedWebView occluded.
    assert_eq!(
        stack.toggle_minimize_top_safety_modal(),
        Some((20, OverlayState::Minimized))
    );
    assert!(stack.is_webview_occluded());
    assert_eq!(stack.hit_test(50, 50), OverlayHitTarget::PassThrough);
    assert_eq!(
        stack.hit_test(420, 60),
        OverlayHitTarget::Card {
            id: 30,
            layer: OverlayLayer::Tooltip,
        }
    );
}

#[test]
fn pn_assure_01_trusted_chrome_clips_untrusted_slot_and_blocks_hijack() {
    let mut stack = OverlayDispatcher::new();
    assert!(stack.allows_untrusted_focus_change());
    assert!(stack.allows_untrusted_pointer_event());
    let modal_rect = Rect::new(100, 100, 200, 120);
    let res = stack.push_trusted_modal(
        TrustedModalKind::ApprovalCard,
        OverlayEntry {
            id: 1,
            layer: OverlayLayer::SafetyModal,
            title: "Approve write".to_owned(),
            bounds: modal_rect,
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Confirm action".to_owned(),
            risk_tier_code: 2,
            cvd_safe: true,
        },
    );
    assert!(res.is_ok());
    assert!(!stack.allows_untrusted_focus_change());
    assert!(!stack.allows_untrusted_pointer_event());
    let trusted = stack.active_trusted_bounds();
    assert_eq!(trusted, vec![modal_rect]);
    assert_eq!(
        clip_untrusted_rect_against_trusted(Rect::new(150, 150, 80, 40), &trusted),
        None
    );
    assert_eq!(
        clip_untrusted_rect_against_trusted(Rect::new(320, 100, 80, 40), &trusted),
        Some(Rect::new(320, 100, 80, 40))
    );
}

#[test]
fn overlay_restore_targets_filter_invalid_zero_node_ids() {
    let mut stack = OverlayDispatcher::new();
    let res = stack.push_with_trigger(
        OverlayEntry {
            id: 10,
            layer: OverlayLayer::CommandPalette,
            title: "Palette".to_owned(),
            bounds: Rect::new(0, 0, 120, 80),
            traps_focus: true,
        },
        Some(0),
        Some(42),
    );
    assert!(res.is_ok());
    assert_eq!(stack.restore_target_for(10), Some(42));
    assert_eq!(
        stack.dismiss_with_restore(10).map(|(_, restore)| restore),
        Some(Some(42))
    );

    let modal_res = stack.push_safety_modal_with_trigger(
        OverlayEntry {
            id: 11,
            layer: OverlayLayer::SafetyModal,
            title: "Confirm".to_owned(),
            bounds: Rect::new(0, 0, 120, 80),
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Check action".to_owned(),
            risk_tier_code: 1,
            cvd_safe: false,
        },
        Some(0),
        Some(0),
    );
    assert!(modal_res.is_ok());
    assert_eq!(stack.restore_target_for(11), None);
    assert_eq!(
        stack
            .resolve_safety_modal_with_restore(11, SafetyDecision::Deny)
            .map(|(_, _, restore)| restore),
        Some(None)
    );
}
