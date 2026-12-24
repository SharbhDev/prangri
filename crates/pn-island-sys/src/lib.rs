//! Minimal `cdylib` C-ABI leaf exporting the 6 `pn-island` WASM studio functions.

use pn_island::StudioEngine;
use std::ptr;
use std::sync::Mutex;

static STUDIO: Mutex<Option<StudioEngine>> = Mutex::new(None);

/// Initialize the singleton studio engine with viewport `width` x `height`.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_init(width: u32, height: u32) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = Some(StudioEngine::new(width, height));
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
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.render_frame(theme_idx, cvd_safe, format_mode, risk_idx, view_mode),
        None => 0,
    }
}

/// Return a const pointer to the rendered RGBA8 framebuffer in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_render` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_rgba_ptr() -> *const u8 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.rgba_ptr(),
        None => ptr::null(),
    }
}

/// Return the byte length of the rendered RGBA8 framebuffer.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_rgba_len() -> u32 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.rgba_len() as u32,
        None => 0,
    }
}

/// Return a const pointer to the UTF-8 status line in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_render` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_ptr() -> *const u8 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.status_ptr(),
        None => ptr::null(),
    }
}

/// Return the byte length of the UTF-8 status line.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_len() -> u32 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.status_len() as u32,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_init_render_and_accessors() {
        assert_eq!(studio_init(640, 360), 1);
        assert_eq!(studio_render(18, 0, 0, 2, 0), 1);
        assert!(!studio_rgba_ptr().is_null());
        assert_eq!(studio_rgba_len(), 640 * 360 * 4);
        assert!(!studio_status_ptr().is_null());
        assert!(studio_status_len() > 0);
    }
}
