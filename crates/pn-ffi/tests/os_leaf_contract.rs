//! Verification tests for the zero-dependency `ADR-0006` OS leaf contract in `pn_ffi::os_leaf`.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

#[cfg(unix)]
use pn_ffi::os_leaf::WaylandTi3UnixTransport;
use pn_ffi::os_leaf::{
    Dpi1xGridHint, EditableA11yThrottle, MAX_A11Y_LABEL_BYTES, MAX_OUTBOUND_QUEUE_FRAMES,
    MAX_UNIX_SUN_PATH_BYTES, MAX_WIRE_BUFFER_BYTES, MAX_WIRE_FRAME_BYTES, MAX_WIRE_STRING_BYTES,
    MIN_1X_STEM_PEAK, MIN_STREAM_INTERVAL_MS, MacOsTextInputClient, MacOsTextInputEvent, NsRange,
    OsCaretRect, OsImeLeaf, OsLeafBridge, OsLeafError, WaylandTextInputV3, WaylandTi3ClientSession,
    WaylandTi3WireEvent, WaylandTi3WireRequest, WaylandWireFrameBuffer, WindowsTsfComposition,
    WindowsTsfEvent, decode_wayland_ti3_frame, encode_wayland_ti3_request, nstext_first_rect,
    resolve_wayland_socket_path, utf16_to_utf8_offset,
};

#[test]
fn wayland_text_input_v3_preedit_vim_normal_and_commit() {
    let mut ti = WaylandTextInputV3::new(true, 1);

    // Preedit updates on monotonic done(serial) without mutating buffer_rev.
    ti.set_preedit("にほん");
    assert!(ti.done(2));
    assert_eq!(ti.preedit(), "にほん");
    assert_eq!(ti.buffer_rev(), 0);
    assert_eq!(ti.committed(), "");

    // Stale serial is rejected fail-closed.
    ti.set_commit("stale");
    assert!(!ti.done(1));
    assert_eq!(ti.buffer_rev(), 0);
    assert_eq!(ti.committed(), "");

    // Disabled IME (Vim Normal mode) rejects preedit and clears pending state.
    ti.set_enabled(false);
    assert_eq!(ti.preedit(), "");
    ti.set_preedit("あ");
    assert!(!ti.done(3));
    assert_eq!(ti.preedit(), "");
    assert_eq!(ti.buffer_rev(), 0);

    // Re-enabled IME commits 9 UTF-8 bytes ("日本語") and increments buffer_rev once.
    ti.set_enabled(true);
    ti.set_commit("日本語");
    assert!(ti.done(4));
    assert_eq!(ti.committed(), "日本語");
    assert_eq!(ti.committed().len(), 9);
    assert_eq!(ti.preedit(), "");
    assert_eq!(ti.buffer_rev(), 1);
    assert_eq!(ti.active_serial(), 4);
}

#[test]
fn utf16_surrogate_guard_and_nstext_first_rect() {
    // "A" (1 UTF-16 unit, 1 UTF-8 byte) + "🚀" (2 UTF-16 units, 4 UTF-8 bytes) + "日" (1 unit, 3 bytes)
    let sample = "A🚀日";
    assert_eq!(utf16_to_utf8_offset(sample, 0), Some(0));
    assert_eq!(utf16_to_utf8_offset(sample, 1), Some(1));
    // Mid-surrogate offset 2 must fail closed.
    assert_eq!(utf16_to_utf8_offset(sample, 2), None);
    assert_eq!(utf16_to_utf8_offset(sample, 3), Some(5));
    assert_eq!(utf16_to_utf8_offset(sample, 4), Some(8));
    assert_eq!(utf16_to_utf8_offset(sample, 5), None);

    let bad = nstext_first_rect(sample, 2, 1, 8, 16);
    assert_eq!(bad, OsCaretRect::empty());

    let bad_end = nstext_first_rect(sample, 1, 1, 8, 16);
    assert_eq!(bad_end, OsCaretRect::empty());

    let ok = nstext_first_rect(sample, 3, 1, 8, 16);
    assert_eq!(
        ok,
        OsCaretRect {
            x: 24,
            y: 0,
            w: 8,
            h: 16,
        }
    );

    let caret = nstext_first_rect(sample, 3, 0, 8, 16);
    assert_eq!(caret.w, 2);
    assert_eq!(caret.h, 16);
}

#[test]
fn dpi_1x_grid_hint_and_a11y_throttle_match_adr_0006() {
    assert!(!Dpi1xGridHint::should_smooth_fonts(1.0));
    assert!(Dpi1xGridHint::should_smooth_fonts(2.0));
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(12.4), 12);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(12.6), 13);
    assert!(!Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK - 1));
    assert!(Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK));
    assert!(Dpi1xGridHint::validate_stem_peak(240));

    let mut invalid = EditableA11yThrottle::new(0, "editor");
    assert!(!invalid.push_interactive_input(0));
    let mut unnamed = EditableA11yThrottle::new(1, "");
    assert!(!unnamed.push_interactive_input(0));

    let mut a11y = EditableA11yThrottle::new(1, "editor");
    assert!(a11y.push_interactive_input(0));
    assert!(a11y.push_stream_update(10));
    assert!(!a11y.push_stream_update(20));
    assert!(!a11y.push_stream_update(10 + MIN_STREAM_INTERVAL_MS - 1));
    assert!(a11y.push_stream_update(10 + MIN_STREAM_INTERVAL_MS));
    assert_eq!(a11y.commits(), 3);
}

fn encode_wl_frame(opcode: u16, payload: &[u8]) -> Vec<u8> {
    let total_len = (8 + payload.len()) as u16;
    let word1 = u32::from(opcode) | (u32::from(total_len) << 16);
    let mut buf = Vec::with_capacity(total_len as usize);
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&word1.to_le_bytes());
    buf.extend_from_slice(payload);
    buf
}

fn encode_wl_str(text: &[u8], nul_terminated: bool) -> Vec<u8> {
    let mut raw = text.to_vec();
    if nul_terminated {
        raw.push(0);
    }
    let len = raw.len() as u32;
    let padded = (raw.len() + 3) & !3;
    let mut out = Vec::with_capacity(4 + padded);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&raw);
    out.resize(4 + padded, 0);
    out
}

include!("os_leaf_contract/wire_cases.rs");

include!("os_leaf_contract/macos_cases.rs");
