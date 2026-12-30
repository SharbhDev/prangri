use super::*;

fn wl_frame(opcode: u16, payload: &[u8]) -> Vec<u8> {
    let total = 8 + payload.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(((total as u32) << 16) | u32::from(opcode)).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

fn wl_str(raw: &[u8]) -> Vec<u8> {
    let len = raw.len() as u32;
    let padded = (raw.len() + 3) & !3;
    let mut out = Vec::with_capacity(4 + padded);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(raw);
    out.resize(4 + padded, 0);
    out
}

#[test]
fn decode_wayland_rejects_embedded_nul_and_invalid_preedit_cursors() {
    let nul_payload = wl_str(b"ok\0hidden\0");
    assert_eq!(
        decode_wayland_ti3_frame(&wl_frame(3, &nul_payload)),
        Err(OsLeafError::InvalidUtf8)
    );

    // Out-of-bounds cursor
    let mut oob = wl_str(b"hi\0");
    oob.extend_from_slice(&0i32.to_le_bytes());
    oob.extend_from_slice(&99i32.to_le_bytes());
    assert!(matches!(
        decode_wayland_ti3_frame(&wl_frame(2, &oob)),
        Err(OsLeafError::OutOfBounds { .. })
    ));

    // Inverted cursor (begin > end)
    let mut inv = wl_str(b"hi\0");
    inv.extend_from_slice(&2i32.to_le_bytes());
    inv.extend_from_slice(&1i32.to_le_bytes());
    assert!(matches!(
        decode_wayland_ti3_frame(&wl_frame(2, &inv)),
        Err(OsLeafError::OutOfBounds { .. })
    ));

    // Mid-UTF-8 char boundary on 3-byte kanji
    let mut mid = wl_str("日\0".as_bytes());
    mid.extend_from_slice(&1i32.to_le_bytes());
    mid.extend_from_slice(&3i32.to_le_bytes());
    assert_eq!(
        decode_wayland_ti3_frame(&wl_frame(2, &mid)),
        Err(OsLeafError::InvalidUtf8)
    );

    // Hidden cursor (-1, -1) remains valid per Wayland spec
    let mut hidden = wl_str(b"hi\0");
    hidden.extend_from_slice(&(-1i32).to_le_bytes());
    hidden.extend_from_slice(&(-1i32).to_le_bytes());
    assert!(decode_wayland_ti3_frame(&wl_frame(2, &hidden)).is_ok());

    // Non-finite scale factors fail closed
    assert!(!Dpi1xGridHint::should_smooth_fonts(f32::INFINITY));
    assert!(!Dpi1xGridHint::should_smooth_fonts(f32::NAN));
}

#[test]
fn pn_assure_03_invisibles_rejected_in_wayland_path_and_stripped_in_a11y_label() {
    let bad_chars = [
        '\u{034F}', '\u{115F}', '\u{17B4}', '\u{206A}', '\u{3164}', '\u{FE0F}', '\u{FFA0}',
        '\u{FFF9}',
    ];
    for ch in bad_chars {
        let disp = format!("wayland{ch}0");
        assert_eq!(
            resolve_wayland_socket_path(Some("/run/user/1000"), Some(&disp)),
            Err(OsLeafError::InvalidSocketPath),
            "expected U+{:04X} rejected in wayland_display",
            ch as u32
        );
        let dir = format!("/run/user/1000{ch}");
        assert_eq!(
            resolve_wayland_socket_path(Some(&dir), Some("wayland-0")),
            Err(OsLeafError::InvalidSocketPath),
            "expected U+{:04X} rejected in xdg_runtime_dir",
            ch as u32
        );
    }
    let mixed = "o\u{034F}\u{115F}\u{17B4}\u{206A}\u{3164}\u{FE0F}\u{FFA0}\u{FFF9}k";
    let mut mixed_throttle = EditableA11yThrottle::new(1, mixed);
    let mixed_snap = mixed_throttle.build_snapshot(1_000, true, "hi", 1, false);
    assert_eq!(mixed_snap.as_ref().map(|s| s.label.as_str()), Some("ok"));

    let oversized = format!("{}ok", "\u{206A}".repeat(3_000));
    let mut throttle = EditableA11yThrottle::new(2, oversized);
    let snap = throttle.build_snapshot(1_000, true, "hi", 1, false);
    assert!(snap.is_none());
}
