//! Unit tests for [`ThemeGallery`], [`GalleryPreset`], and [`GalleryLayout`].

use super::*;
use pn_core::KeyModifiers;

#[test]
fn gallery_paints_four_presets_with_distinct_digests_and_band2_seal() -> Result<(), String> {
    let (w, h) = (GALLERY_DEFAULT_WIDTH, GALLERY_DEFAULT_HEIGHT);
    let mut target = vec![0u32; (w as usize) * (h as usize)];
    let damage = [Rect::new(0, 0, w, h)];
    let mut digests = BTreeSet::new();

    for preset in GalleryPreset::ALL {
        let gallery = ThemeGallery::new(preset);
        let frame = gallery.paint(w, h)?;
        assert!(frame.list.is_safety_sealed());
        assert!(
            frame.aria.nodes.len() >= 8,
            "expected >= 8 ARIA nodes, got {}",
            frame.aria.nodes.len()
        );
        let mut host = DesktopHost::new(w, h, preset.tokens().bg_canvas, "gallery-test")
            .map_err(|e| e.to_string())?;
        let _ = host
            .submit_and_blit(&frame.list, &damage, &mut target)
            .map_err(|e| e.to_string())?;
        let digest = host.frame_fnv1a64();
        assert_ne!(digest, 0);
        digests.insert(digest);
    }
    assert_eq!(digests.len(), 4);
    Ok(())
}

#[test]
fn gallery_interactive_events_sync_theme_slider_progress_text_and_safety() {
    let mut gallery = ThemeGallery::new(GalleryPreset::Dark);
    let mods = KeyModifiers::none();

    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('2'),
        modifiers: mods,
        now_ms: 1,
    }));
    assert_eq!(gallery.preset(), GalleryPreset::Light);

    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('c'),
        modifiers: mods,
        now_ms: 2,
    }));
    assert_eq!(gallery.preset(), GalleryPreset::CvdLight);

    assert!(gallery.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(ID_SLIDER),
    }));
    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Right,
        modifiers: mods,
        now_ms: 3,
    }));
    assert_eq!(gallery.slider_value(), 80);
    assert_eq!(gallery.progress_bps(), 8_000);

    assert!(gallery.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(ID_TEXT_FIELD),
    }));
    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('P'),
        modifiers: mods,
        now_ms: 4,
    }));
    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('n'),
        modifiers: mods,
        now_ms: 5,
    }));
    assert_eq!(gallery.filter_text(), "Pn");

    assert!(gallery.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(ID_PLAN_CHECKLIST),
    }));
    let selected_before = gallery.checklist_selected_count();
    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char(' '),
        modifiers: mods,
        now_ms: 6,
    }));
    assert_ne!(gallery.checklist_selected_count(), selected_before);

    assert!(!gallery.safety_esc_hint_visible());
    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: mods,
        now_ms: 7,
    }));
    assert!(gallery.safety_esc_hint_visible());

    assert!(gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('s'),
        modifiers: mods,
        now_ms: 8,
    }));
    assert!(gallery.safety_minimized());
}

#[test]
fn gallery_layout_stays_bounded_at_compact_and_default_sizes() {
    for (w, h) in [
        (640u32, 360u32),
        (GALLERY_DEFAULT_WIDTH, GALLERY_DEFAULT_HEIGHT),
    ] {
        let layout = ThemeGallery::layout(w, h);
        for rect in [
            layout.header_panel,
            layout.preset_tabs,
            layout.cvd_toggle,
            layout.action_bar,
            layout.controls_panel,
            layout.text_field,
            layout.slider,
            layout.progress,
            layout.motion_toggle,
            layout.composites_panel,
            layout.theme_picker,
            layout.plan_checklist,
            layout.safety_capsule,
        ] {
            assert!(
                rect.width > 0 && rect.height > 0,
                "empty rect {rect:?} at {w}x{h}"
            );
            assert!(
                rect.x >= 0 && rect.y >= 0,
                "negative origin {rect:?} at {w}x{h}"
            );
            assert!(
                (rect.x as u32).saturating_add(rect.width) <= w,
                "width overflow {rect:?} at {w}x{h}"
            );
            assert!(
                (rect.y as u32).saturating_add(rect.height) <= h,
                "height overflow {rect:?} at {w}x{h}"
            );
        }
    }
}
