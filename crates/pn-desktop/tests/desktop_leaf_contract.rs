//! Contract tests for standalone zero-unsafe `crates/pn-desktop` (`t-pn14-pn-desktop-leaf`).

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    A11yRole, DisplayOp, OverlayDispatcher, OverlayEntry, OverlayLayer, PointerButton, Rect,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId,
};
use pn_desktop::{DesktopHost, translate_winit_button};
use pn_platform::{ClipboardPayload, QuarantineError};
use pn_widgets::HitMap;
use winit::event::MouseButton;

#[test]
fn pointer_click_hit_tests_focuses_widget_and_emits_pointer_down() {
    let Ok(mut host) = DesktopHost::new(128, 96, 0xFF12_151C, "click-test") else {
        panic!("host init failed");
    };
    let a = WidgetId(101);
    let b = WidgetId(102);
    let mut hit_map = HitMap::new();
    assert!(hit_map.push(a, RenderBand::Chrome, Rect::new(10, 10, 40, 24)));
    assert!(hit_map.push(b, RenderBand::Chrome, Rect::new(60, 10, 40, 24)));
    let overlays = OverlayDispatcher::new();

    let first = host.route_pointer_click(20, 20, PointerButton::Primary, 50, &hit_map, &overlays);
    assert_eq!(first.target, Some(a));
    assert_eq!(
        first.focus_event,
        Some(WidgetEvent::FocusChanged { focused: Some(a) })
    );
    assert_eq!(
        first.pointer_down,
        WidgetEvent::PointerDown {
            x: 20,
            y: 20,
            button: PointerButton::Primary,
            now_ms: 50,
        }
    );
    assert_eq!(host.focused_widget(), Some(a));

    let repeat = host.route_pointer_click(24, 22, PointerButton::Primary, 80, &hit_map, &overlays);
    assert_eq!(repeat.target, Some(a));
    assert_eq!(repeat.focus_event, None);
    assert_eq!(host.focused_widget(), Some(a));

    let miss = host.route_pointer_click(5, 80, PointerButton::Primary, 120, &hit_map, &overlays);
    assert_eq!(miss.target, None);
    assert_eq!(
        miss.focus_event,
        Some(WidgetEvent::FocusChanged { focused: None })
    );
    assert_eq!(host.focused_widget(), None);
}

#[test]
fn pointer_click_blocked_below_active_safety_modal() {
    let Ok(mut host) = DesktopHost::new(128, 96, 0xFF12_151C, "modal-click-test") else {
        panic!("host init failed");
    };
    let chrome_btn = WidgetId(201);
    let modal_btn = WidgetId(202);
    let mut hit_map = HitMap::new();
    assert!(hit_map.push(chrome_btn, RenderBand::Chrome, Rect::new(10, 10, 80, 30)));
    assert!(hit_map.push(modal_btn, RenderBand::Overlay, Rect::new(20, 50, 80, 30)));

    let mut overlays = OverlayDispatcher::new();
    assert!(
        overlays
            .push(OverlayEntry {
                id: 9,
                layer: OverlayLayer::SafetyModal,
                title: "Safety Gate".to_owned(),
                bounds: Rect::new(16, 46, 92, 40),
                traps_focus: true,
            })
            .is_ok()
    );

    let blocked = host.route_pointer_click(24, 20, PointerButton::Primary, 10, &hit_map, &overlays);
    assert_eq!(blocked.target, None);
    assert_eq!(blocked.focus_event, None);
    assert_eq!(host.focused_widget(), None);

    let allowed = host.route_pointer_click(30, 60, PointerButton::Primary, 20, &hit_map, &overlays);
    assert_eq!(allowed.target, Some(modal_btn));
    assert_eq!(
        allowed.focus_event,
        Some(WidgetEvent::FocusChanged {
            focused: Some(modal_btn),
        })
    );
    assert_eq!(host.focused_widget(), Some(modal_btn));
}

#[test]
fn desktop_host_compositor_dormancy_shaper_a11y_and_clipboard_contracts() {
    let Ok(mut host) = DesktopHost::new(64, 64, 0xFF00_0000, "leaf-contract") else {
        panic!("host init failed");
    };
    assert_eq!(host.dimensions(), (64, 64));
    assert!(host.resize(80, 48).is_ok());
    assert_eq!(host.dimensions(), (80, 48));

    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 80, 48),
                color_argb: 0xFF20_3040,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    let mut target = vec![0u32; 80 * 48];
    let damage = [Rect::new(0, 0, 80, 48)];
    let Ok(stats) = host.submit_and_blit(&list, &damage, &mut target) else {
        panic!("submit_and_blit failed");
    };
    assert_eq!(stats.frames_submitted, 1);
    assert_eq!(target[0], 0x0020_3040);

    assert_eq!(host.next_wait_deadline_us(100, false), None);
    assert_eq!(host.next_wait_deadline_us(500, false), None);
    assert_eq!(host.dormancy().noop_wakes, 1);
    assert_eq!(host.next_wait_deadline_us(900, true), Some(900));
    assert_eq!(host.dormancy().event_loop_wakes, 1);

    let first = host.shape_text_run("Prangri Hello", 14.0);
    let second = host.shape_text_run("Prangri Hello", 14.0);
    assert_eq!(first, second);
    assert_eq!(host.shaper().hits(), 1);
    assert_eq!(host.shaper().misses(), 1);

    let tree = host.build_accesskit_tree(
        "Prangri",
        false,
        &[(2, A11yRole::TextInput, "sk-secret123456")],
    );
    assert_eq!(tree.nodes.len(), 2);
    assert!(
        tree.nodes[1]
            .1
            .label()
            .is_some_and(|l| l.contains("[REDACTED:secret]"))
    );

    let svg = ClipboardPayload::Image {
        mime: "image/svg+xml".to_owned(),
        bytes: b"<svg/>".to_vec(),
    };
    assert_eq!(
        host.ingest_clipboard(svg),
        Err(QuarantineError::BlockedMime)
    );
}

#[test]
fn winit_button_translation_maps_primary_secondary_middle() {
    assert_eq!(
        translate_winit_button(MouseButton::Left),
        Some(PointerButton::Primary)
    );
    assert_eq!(
        translate_winit_button(MouseButton::Right),
        Some(PointerButton::Secondary)
    );
    assert_eq!(
        translate_winit_button(MouseButton::Middle),
        Some(PointerButton::Middle)
    );
    assert_eq!(translate_winit_button(MouseButton::Back), None);
}
