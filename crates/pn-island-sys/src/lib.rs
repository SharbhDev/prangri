//! Minimal `cdylib` C-ABI leaf exporting the 10 `pn-island` WASM studio functions.

use pn_island::StudioEngine;
use std::ptr;
use std::sync::Mutex;

static STUDIO: Mutex<Option<StudioEngine>> = Mutex::new(None);

fn with_studio<T>(fallback: T, f: impl FnOnce(&mut StudioEngine) -> T) -> T {
    match STUDIO.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(engine) => f(engine),
            None => fallback,
        },
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            *guard = None;
            fallback
        }
    }
}

/// Initialize the singleton studio engine with viewport `width` x `height`.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_init(width: u32, height: u32) -> u32 {
    let engine = StudioEngine::new(width, height);
    match STUDIO.lock() {
        Ok(mut guard) => {
            *guard = Some(engine);
        }
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            *guard = Some(engine);
            STUDIO.clear_poison();
        }
    }
    1
}

/// Render one studio frame on demand (`0 Hz` idle between user events).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_render(
    theme_idx: u32,
    cvd_safe: u32,
    format_mode: u32,
    risk_idx: u32,
    view_mode: u32,
) -> u32 {
    with_studio(0, |engine| {
        engine.render_frame(theme_idx, cvd_safe, format_mode, risk_idx, view_mode)
    })
}

/// Select the active Phase-S1 studio surface (`0` SBC, `1` Desktop, `2` Web).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_set_surface(surface_idx: u32) -> u32 {
    let idx = u8::try_from(surface_idx).unwrap_or(u8::MAX);
    with_studio(0, |engine| engine.set_surface(idx))
}

/// Return a const pointer to the `DisplayListWireV1` command buffer in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_render` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_cmd_ptr() -> *const u8 {
    with_studio(ptr::null(), |engine| engine.cmd_ptr())
}

/// Return the byte length of the `DisplayListWireV1` command buffer.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_cmd_len() -> usize {
    with_studio(0, |engine| engine.cmd_len())
}

/// Update the Band 2 pointer probe `(x, y)` or fidelity tier when `x == 0xFFFF`.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_probe(x: u32, y: u32) -> u32 {
    with_studio(0, |engine| engine.set_probe(x, y))
}

/// Return a const pointer to the rendered RGBA8 framebuffer in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_render` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_rgba_ptr() -> *const u8 {
    with_studio(ptr::null(), |engine| engine.rgba_ptr())
}

/// Return the byte length of the rendered RGBA8 framebuffer.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_rgba_len() -> u32 {
    with_studio(0, |engine| u32::try_from(engine.rgba_len()).unwrap_or(0))
}

/// Return a const pointer to the UTF-8 status line in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_render` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_ptr() -> *const u8 {
    with_studio(ptr::null(), |engine| engine.status_ptr())
}

/// Return the byte length of the UTF-8 status line.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_len() -> u32 {
    with_studio(0, |engine| u32::try_from(engine.status_len()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_studio() {
        let mut guard = match STUDIO.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        *guard = None;
        STUDIO.clear_poison();
    }

    #[test]
    fn abi_init_render_and_accessors() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_studio();

        assert_eq!(studio_init(640, 360), 1);
        assert_eq!(studio_probe(90, 120), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 3), 1);
        assert_eq!(studio_probe(0xFFFF, 4), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 4), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert!(!studio_rgba_ptr().is_null());
        assert_eq!(studio_rgba_len(), 640 * 360 * 4);
        assert!(!studio_status_ptr().is_null());
        assert!(studio_status_len() > 0);
        assert_eq!(studio_cmd_len(), 0);
        assert_eq!(studio_set_surface(1), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert!(!studio_cmd_ptr().is_null());
        assert!(studio_cmd_len() > 20);
        assert_eq!(studio_set_surface(2), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert!(studio_cmd_len() > 20);
        assert_eq!(studio_set_surface(99), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert_eq!(studio_cmd_len(), 0);

        reset_studio();
    }

    #[test]
    fn poisoned_studio_fails_closed_until_reinit() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_studio();

        assert_eq!(studio_init(640, 360), 1);
        let caught = std::panic::catch_unwind(|| {
            let mut guard = match STUDIO.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            *guard = Some(StudioEngine::new(640, 360));
            panic!("simulated panic while holding STUDIO");
        });
        assert!(caught.is_err());
        assert!(STUDIO.is_poisoned());

        assert_eq!(studio_render(18, 0, 0, 2, 0), 0);
        assert!(studio_rgba_ptr().is_null());
        assert_eq!(studio_rgba_len(), 0);
        assert!(studio_status_ptr().is_null());
        assert_eq!(studio_status_len(), 0);
        assert!(studio_cmd_ptr().is_null());
        assert_eq!(studio_cmd_len(), 0);
        assert_eq!(studio_set_surface(1), 0);

        assert_eq!(studio_init(640, 360), 1);
        assert!(!STUDIO.is_poisoned());
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert_eq!(studio_rgba_len(), 640 * 360 * 4);

        reset_studio();
    }
}
