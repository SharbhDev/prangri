//! Contract tests for the opt-in `scripted-input` OS event hook (`#301`, `ADR-0016`).

#![forbid(unsafe_code)]
#![cfg(feature = "scripted-input")]

use pn_desktop::inject::{ScreenSpace, window_to_screen};

#[test]
fn window_to_screen_maps_physical_window_pixels_onto_backend_space() {
    assert_eq!(
        window_to_screen((100, 50), 1.0, 24, 40, ScreenSpace::Physical),
        (124, 90)
    );
    assert_eq!(
        window_to_screen((200, 100), 2.0, 48, 80, ScreenSpace::Logical),
        (124, 90)
    );
    assert_eq!(
        window_to_screen((0, 0), f64::NAN, 10, 10, ScreenSpace::Logical),
        (10, 10)
    );
    assert_eq!(
        window_to_screen((i32::MAX, 0), 1.0, 10, 0, ScreenSpace::Physical),
        (i32::MAX, 0)
    );
}

#[test]
fn backend_screen_space_matches_host_os() {
    let expected = if cfg!(target_os = "macos") {
        ScreenSpace::Logical
    } else {
        ScreenSpace::Physical
    };
    assert_eq!(ScreenSpace::host(), expected);
}

#[test]
fn ascii_injection_text_rejects_non_printable_and_non_ascii() {
    use pn_desktop::inject::validate_injection_text;
    assert!(validate_injection_text("hi").is_ok());
    assert!(validate_injection_text("").is_err());
    assert!(validate_injection_text("h\u{1b}").is_err());
    assert!(validate_injection_text("h\u{e9}").is_err());
    assert!(validate_injection_text(&"a".repeat(65)).is_err());
}
