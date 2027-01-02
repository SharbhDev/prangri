//! Shared menu interaction and presentation contracts.

use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
use pn_widgets::{DropdownMenu, MenuBar, NavigationMenu, SurfaceProfile, WidgetAction};

const ID: WidgetId = WidgetId(18);
const FOCUS: WidgetEvent = WidgetEvent::FocusChanged { focused: Some(ID) };

fn key(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::none(),
        now_ms: 0,
    }
}

macro_rules! check_menu {
    ($test:ident, $menu:ident) => {
        #[test]
        fn $test() {
            for confirm in [WidgetKey::Enter, WidgetKey::Char(' ')] {
                let mut menu = $menu::new(ID, "File", vec!["New".into(), "Save".into()], false);
                let confirm = key(confirm);
                assert_eq!(menu.handle_event(&confirm), WidgetAction::None);
                menu.handle_event(&FOCUS);
                assert_eq!(menu.handle_event(&confirm), WidgetAction::Redraw);
                assert_eq!(
                    menu.handle_event(&key(WidgetKey::Down)),
                    WidgetAction::Redraw
                );
                assert_eq!(
                    menu.handle_event(&confirm),
                    WidgetAction::Activated {
                        widget_id: ID,
                        item_index: 1
                    }
                );
                assert_eq!(menu.format_for_surface(SurfaceProfile::Desktop), "File");
                assert_eq!(menu.handle_event(&confirm), WidgetAction::Redraw);
                assert_eq!(
                    menu.handle_event(&key(WidgetKey::Escape)),
                    WidgetAction::Redraw
                );
                assert_eq!(menu.format_for_surface(SurfaceProfile::Desktop), "File");
            }
        }
    };
}

check_menu!(dropdown_confirms_selection, DropdownMenu);
check_menu!(menubar_confirms_selection, MenuBar);
check_menu!(navigation_confirms_selection, NavigationMenu);

#[test]
fn compact_surfaces_show_the_highlight_before_confirmation() {
    let mut menu = DropdownMenu::new(ID, "File", vec!["New".into(), "Save".into()], true);
    menu.handle_event(&FOCUS);
    menu.handle_event(&key(WidgetKey::Up));
    for profile in [
        SurfaceProfile::MobileTablet,
        SurfaceProfile::Tv10Foot,
        SurfaceProfile::Sbc512MiB,
        SurfaceProfile::WebAria,
    ] {
        assert!(menu.format_for_surface(profile).contains("Save"));
    }
}

#[test]
fn empty_menu_closes_without_activating() {
    let mut menu = DropdownMenu::new(ID, "File", vec![], true);
    menu.handle_event(&FOCUS);
    assert_eq!(
        menu.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Redraw
    );
    assert_eq!(menu.format_for_surface(SurfaceProfile::Desktop), "File");
}
