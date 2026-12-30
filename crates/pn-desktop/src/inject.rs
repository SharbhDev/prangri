//! Opt-in `scripted-input` hook that posts real OS pointer and key events (`#301`, `ADR-0016`).
//!
//! The hook uses `enigo` to post events through the platform input stack
//! (`CGEventPost` on macOS, `SendInput` on Windows, `XTest` on X11). The OS then
//! delivers the events to the live `winit` window like real user input.

use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use winit::window::Window;

use crate::DesktopHostError;

/// Maximum ASCII characters accepted by one [`OsInputInjector::type_ascii`] call.
pub const MAX_INJECTION_TEXT_CHARS: usize = 64;

/// Coordinate space that the host input backend expects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenSpace {
    /// Physical device pixels (X11 and Windows with per-monitor DPI awareness).
    Physical,
    /// Logical points (macOS global display coordinates).
    Logical,
}

impl ScreenSpace {
    /// Returns the screen space of the input backend on this host OS.
    #[must_use]
    pub const fn host() -> Self {
        if cfg!(target_os = "macos") {
            Self::Logical
        } else {
            Self::Physical
        }
    }
}

fn to_i32(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let rounded = value.round();
    if rounded <= f64::from(i32::MIN) {
        i32::MIN
    } else if rounded >= f64::from(i32::MAX) {
        i32::MAX
    } else {
        rounded as i32
    }
}

/// Maps physical window pixel `(x, y)` onto the input backend screen space.
#[must_use]
pub fn window_to_screen(
    inner_pos_physical: (i32, i32),
    scale_factor: f64,
    x: i32,
    y: i32,
    space: ScreenSpace,
) -> (i32, i32) {
    let px = inner_pos_physical.0.saturating_add(x);
    let py = inner_pos_physical.1.saturating_add(y);
    match space {
        ScreenSpace::Physical => (px, py),
        ScreenSpace::Logical => {
            if !scale_factor.is_finite() || scale_factor <= 0.0 {
                return (px, py);
            }
            (
                to_i32(f64::from(px) / scale_factor),
                to_i32(f64::from(py) / scale_factor),
            )
        }
    }
}

/// Returns the non-zero X11 window identifier of an `Xlib` or `Xcb` handle.
#[must_use]
pub fn x11_window_id(handle: RawWindowHandle) -> Option<u32> {
    match handle {
        // `c_ulong` is 32 or 64 bits wide per target, so the conversion is not always fallible.
        #[allow(clippy::useless_conversion, clippy::unnecessary_fallible_conversions)]
        RawWindowHandle::Xlib(h) => u32::try_from(h.window).ok().filter(|&id| id != 0),
        RawWindowHandle::Xcb(h) => Some(h.window.get()),
        _ => None,
    }
}

/// Gives an unfocused X11 window the keyboard input focus.
///
/// A window manager normally does this on click. Headless X servers such as
/// `Xvfb` run without one, so the focus stays `PointerRoot` and `winit` drops
/// key events. Other platforms and Wayland return `Ok(())` without change.
pub fn ensure_keyboard_focus(window: &Window) -> Result<(), DesktopHostError> {
    if window.has_focus() {
        return Ok(());
    }
    let handle = window
        .window_handle()
        .map_err(|err| DesktopHostError::Window(format!("scripted focus handle: {err}")))?
        .as_raw();
    match x11_window_id(handle) {
        Some(id) => set_x11_input_focus(id),
        None => Ok(()),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn set_x11_input_focus(id: u32) -> Result<(), DesktopHostError> {
    use x11rb::CURRENT_TIME;
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{ConnectionExt as _, InputFocus};

    let err = |what: &str, detail: String| {
        DesktopHostError::Window(format!("scripted X11 focus {what}: {detail}"))
    };
    let (conn, _) = x11rb::connect(None).map_err(|e| err("connect", e.to_string()))?;
    conn.set_input_focus(InputFocus::PARENT, id, CURRENT_TIME)
        .map_err(|e| err("request", e.to_string()))?
        .check()
        .map_err(|e| err("reply", e.to_string()))?;
    conn.flush().map_err(|e| err("flush", e.to_string()))
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn set_x11_input_focus(_id: u32) -> Result<(), DesktopHostError> {
    Ok(())
}

/// Rejects empty, oversized, non-ASCII, or control text before OS injection.
pub fn validate_injection_text(text: &str) -> Result<(), DesktopHostError> {
    if text.is_empty() || text.chars().count() > MAX_INJECTION_TEXT_CHARS {
        return Err(DesktopHostError::Window(
            "scripted input text must hold 1..=64 characters".to_owned(),
        ));
    }
    if text.chars().any(|c| !c.is_ascii() || c.is_ascii_control()) {
        return Err(DesktopHostError::Window(
            "scripted input text must be printable ASCII".to_owned(),
        ));
    }
    Ok(())
}

/// Posts real OS pointer and key events through the host input stack.
pub struct OsInputInjector {
    enigo: Enigo,
}

impl OsInputInjector {
    /// Connects to the host input backend without opening a permission prompt.
    pub fn new() -> Result<Self, DesktopHostError> {
        let settings = Settings {
            open_prompt_to_get_permissions: false,
            ..Settings::default()
        };
        let enigo = Enigo::new(&settings).map_err(|err| {
            DesktopHostError::Window(format!("scripted input backend unavailable: {err}"))
        })?;
        Ok(Self { enigo })
    }

    /// Moves the OS pointer to screen point `(x, y)` in [`ScreenSpace::host`] space.
    pub fn move_to(&mut self, x: i32, y: i32) -> Result<(), DesktopHostError> {
        self.enigo
            .move_mouse(x, y, Coordinate::Abs)
            .map_err(|err| DesktopHostError::Window(format!("scripted pointer move: {err}")))
    }

    /// Posts one primary-button press and release at the current pointer location.
    pub fn click_primary(&mut self) -> Result<(), DesktopHostError> {
        self.enigo
            .button(Button::Left, Direction::Click)
            .map_err(|err| DesktopHostError::Window(format!("scripted pointer click: {err}")))
    }

    /// Posts one key press and release for each printable ASCII character in `text`.
    pub fn type_ascii(&mut self, text: &str) -> Result<(), DesktopHostError> {
        validate_injection_text(text)?;
        for ch in text.chars() {
            self.enigo
                .key(Key::Unicode(ch), Direction::Click)
                .map_err(|err| DesktopHostError::Window(format!("scripted key: {err}")))?;
        }
        Ok(())
    }
}
