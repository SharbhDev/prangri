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

#[test]
fn wayland_ti3_wire_decoder_valid_and_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let mut ti = WaylandTextInputV3::new(true, 1);

    let enter = encode_wl_frame(0, &7u32.to_le_bytes());
    let ev = decode_wayland_ti3_frame(&enter)?;
    assert_eq!(ev, WaylandTi3WireEvent::Enter { surface_id: 7 });
    assert!(!ti.apply_wire_event(&ev));

    let mut pre_payload = encode_wl_str("にほん".as_bytes(), true);
    pre_payload.extend_from_slice(&0i32.to_le_bytes());
    pre_payload.extend_from_slice(&9i32.to_le_bytes());
    let pre = encode_wl_frame(2, &pre_payload);
    let pre_ev = decode_wayland_ti3_frame(&pre)?;
    assert!(!ti.apply_wire_event(&pre_ev));
    assert_eq!(ti.buffer_rev(), 0);

    let done2 = encode_wl_frame(5, &2u32.to_le_bytes());
    assert!(ti.apply_wire_event(&decode_wayland_ti3_frame(&done2)?));
    assert_eq!(ti.preedit(), "にほん");
    assert_eq!(ti.buffer_rev(), 0);

    let commit_payload = encode_wl_str("日本語".as_bytes(), true);
    let commit = encode_wl_frame(3, &commit_payload);
    assert!(!ti.apply_wire_event(&decode_wayland_ti3_frame(&commit)?));
    let done3 = encode_wl_frame(5, &3u32.to_le_bytes());
    assert!(ti.apply_wire_event(&decode_wayland_ti3_frame(&done3)?));
    assert_eq!(ti.committed(), "日本語");
    assert_eq!(ti.buffer_rev(), 1);

    let leave = encode_wl_frame(1, &7u32.to_le_bytes());
    assert!(!ti.apply_wire_event(&decode_wayland_ti3_frame(&leave)?));
    assert_eq!(ti.preedit(), "");

    // Fail-closed malformed frame cases.
    assert_eq!(
        decode_wayland_ti3_frame(&[0u8; 4]),
        Err(OsLeafError::FrameTooShort)
    );
    let mut bad_len = encode_wl_frame(5, &1u32.to_le_bytes());
    bad_len[6] = 20;
    assert_eq!(
        decode_wayland_ti3_frame(&bad_len),
        Err(OsLeafError::DeclaredLengthMismatch)
    );
    assert_eq!(
        decode_wayland_ti3_frame(&encode_wl_frame(9, &0u32.to_le_bytes())),
        Err(OsLeafError::UnknownOpcode(9))
    );
    let missing_nul = encode_wl_frame(3, &encode_wl_str(b"abc", false));
    assert_eq!(
        decode_wayland_ti3_frame(&missing_nul),
        Err(OsLeafError::MissingNulTerminator)
    );
    let invalid_utf8 = encode_wl_frame(3, &encode_wl_str(&[0xFF, 0xFE], true));
    assert_eq!(
        decode_wayland_ti3_frame(&invalid_utf8),
        Err(OsLeafError::InvalidUtf8)
    );
    let mut huge_len = Vec::new();
    huge_len.extend_from_slice(&((MAX_WIRE_STRING_BYTES + 1) as u32).to_le_bytes());
    assert_eq!(
        decode_wayland_ti3_frame(&encode_wl_frame(3, &huge_len)),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    Ok(())
}

#[test]
fn windows_tsf_utf16_composition_and_vim_normal() -> Result<(), Box<dyn std::error::Error>> {
    let mut tsf = WindowsTsfComposition::new(true);
    let units: Vec<u16> = "日本語🚀".encode_utf16().collect();
    assert_eq!(units.len(), 5);

    assert!(tsf.start_composition());
    tsf.update_composition_utf16(&units, 5)?;
    assert_eq!(tsf.preedit(), "日本語🚀");
    assert_eq!(tsf.buffer_rev(), 0);
    assert_eq!(tsf.caret_rect(8, 16).x, 40);

    // Split surrogate inside 🚀 (UTF-16 index 4) must fail closed.
    assert_eq!(
        tsf.update_composition_utf16(&units, 4),
        Err(OsLeafError::SplitSurrogate(4))
    );
    // Unpaired high surrogate must fail closed.
    assert_eq!(
        tsf.update_composition_utf16(&[0xD83D], 0),
        Err(OsLeafError::InvalidUtf8)
    );

    // Cancel clears preedit without mutating buffer_rev.
    tsf.cancel_composition();
    assert!(!tsf.is_composing());
    assert_eq!(tsf.buffer_rev(), 0);

    // Vim Normal mode rejects composition.
    tsf.set_ime_enabled(false);
    assert!(!tsf.start_composition());
    assert!(tsf.update_composition_utf16(&units, 5).is_err());

    // Re-enable and commit once.
    tsf.set_ime_enabled(true);
    assert!(tsf.start_composition());
    tsf.update_composition_utf16(&units, 5)?;
    assert!(tsf.commit_composition());
    assert_eq!(tsf.committed(), "日本語🚀");
    assert_eq!(tsf.buffer_rev(), 1);
    assert!(!tsf.is_composing());
    Ok(())
}

fn read_header(frame: &[u8]) -> Result<(u32, u16, usize), Box<dyn std::error::Error>> {
    let oid = u32::from_le_bytes(frame[0..4].try_into()?);
    let word1 = u32::from_le_bytes(frame[4..8].try_into()?);
    let opcode = (word1 & 0xFFFF) as u16;
    let total_len = (word1 >> 16) as usize;
    assert_eq!(total_len, frame.len());
    assert!(total_len.is_multiple_of(4));
    Ok((oid, opcode, total_len))
}

#[test]
fn wayland_ti3_request_encoder_roundtrips_and_fails_closed()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (0u16, 8usize, WaylandTi3WireRequest::Destroy),
        (1, 8, WaylandTi3WireRequest::Enable),
        (2, 8, WaylandTi3WireRequest::Disable),
        (
            3,
            32, // 8 hdr + 4 len + 12 padded ("日本語\0" = 10 -> 12) + 4 cursor + 4 anchor
            WaylandTi3WireRequest::SetSurroundingText {
                text: "日本語".to_owned(),
                cursor: 3,
                anchor: 0,
            },
        ),
        (
            4,
            12,
            WaylandTi3WireRequest::SetTextChangeCause { cause: 1 },
        ),
        (
            5,
            16,
            WaylandTi3WireRequest::SetContentType {
                hint: 0x1,
                purpose: 0x2,
            },
        ),
        (
            6,
            24,
            WaylandTi3WireRequest::SetCursorRectangle {
                x: 16,
                y: 32,
                width: 8,
                height: 16,
            },
        ),
        (7, 8, WaylandTi3WireRequest::Commit),
    ];

    for (want_op, want_len, req) in cases {
        let frame = encode_wayland_ti3_request(42, &req)?;
        let (oid, opcode, total_len) = read_header(&frame)?;
        assert_eq!(oid, 42);
        assert_eq!(opcode, want_op);
        assert_eq!(total_len, want_len);
    }

    // Fail-closed rejections.
    assert_eq!(
        encode_wayland_ti3_request(0, &WaylandTi3WireRequest::Commit),
        Err(OsLeafError::InvalidObjectId)
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetSurroundingText {
                text: "ab\0cd".to_owned(),
                cursor: 0,
                anchor: 0,
            },
        ),
        Err(OsLeafError::EmbeddedNul)
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetSurroundingText {
                text: "a".repeat(MAX_WIRE_STRING_BYTES),
                cursor: 0,
                anchor: 0,
            },
        ),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetSurroundingText {
                text: "日".to_owned(),
                cursor: 1, // mid UTF-8 char
                anchor: 0,
            },
        ),
        Err(OsLeafError::OutOfBounds { offset: 1, len: 3 })
    );
    assert_eq!(
        encode_wayland_ti3_request(1, &WaylandTi3WireRequest::SetTextChangeCause { cause: 2 }),
        Err(OsLeafError::InvalidEnumValue(2))
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetCursorRectangle {
                x: 0,
                y: 0,
                width: -1,
                height: 16,
            },
        ),
        Err(OsLeafError::InvalidGeometry)
    );
    Ok(())
}

#[test]
fn wayland_socket_path_validator_accepts_clean_and_rejects_traversal() {
    assert_eq!(
        resolve_wayland_socket_path(Some("/run/user/1000"), None),
        Ok("/run/user/1000/wayland-0".to_owned())
    );
    assert_eq!(
        resolve_wayland_socket_path(Some("/run/user/1000/"), Some("wayland-1")),
        Ok("/run/user/1000/wayland-1".to_owned())
    );
    assert_eq!(
        resolve_wayland_socket_path(None, Some("/tmp/wl-test")),
        Ok("/tmp/wl-test".to_owned())
    );

    let too_long = format!("/{}", "a".repeat(MAX_UNIX_SUN_PATH_BYTES));
    let rejected = [
        (None, None),
        (Some("relative/dir"), None),
        (Some("/run/user/1000"), Some("../escape")),
        (Some("/run/user/1000"), Some("sub/wayland-0")),
        (Some("/run/user/1000"), Some(".")),
        (Some("/run/user/../1000"), Some("wayland-0")),
        (Some("/run/user/1000"), Some("wayland\x00bad")),
        (Some("/run/user/1000"), Some("wayland bad")),
        (Some("/run/user/1000"), Some(too_long.as_str())),
    ];
    for (dir, disp) in rejected {
        assert_eq!(
            resolve_wayland_socket_path(dir, disp),
            Err(OsLeafError::InvalidSocketPath),
            "expected rejection for dir={dir:?} disp={disp:?}"
        );
    }
}

fn assert_vim_normal_invariant<L: OsImeLeaf>(leaf: &mut L) {
    assert!(leaf.is_ime_enabled());
    leaf.set_ime_enabled(false);
    assert!(!leaf.is_ime_enabled());
    assert_eq!(leaf.preedit(), "");
    assert_eq!(leaf.buffer_rev(), 0);
    leaf.set_ime_enabled(true);
    assert!(leaf.is_ime_enabled());
}

#[test]
fn os_ime_leaf_trait_parity_and_windows_tsf_events() -> Result<(), Box<dyn std::error::Error>> {
    let mut wl = WaylandTextInputV3::new(true, 1);
    assert_vim_normal_invariant(&mut wl);
    wl.set_commit("A🚀");
    assert!(wl.done(2));
    assert_eq!(wl.caret_rect(8, 16).x, 24);

    let mut tsf = WindowsTsfComposition::new(true);
    assert_vim_normal_invariant(&mut tsf);
    assert!(!tsf.apply_event(&WindowsTsfEvent::StartComposition)?);
    let units: Vec<u16> = "A🚀".encode_utf16().collect();
    assert!(!tsf.apply_event(&WindowsTsfEvent::UpdateCompositionUtf16 {
        units: units.clone(),
        caret_utf16: 3,
    })?);
    assert!(tsf.apply_event(&WindowsTsfEvent::CommitComposition)?);
    assert_eq!(tsf.caret_rect(8, 16).x, 24);
    assert!(!tsf.apply_event(&WindowsTsfEvent::CancelComposition)?);
    assert!(!tsf.apply_event(&WindowsTsfEvent::SetImeEnabled(false))?);
    assert!(!tsf.is_ime_enabled());
    assert_eq!(wl.buffer_rev(), tsf.buffer_rev());
    Ok(())
}

#[test]
fn editable_a11y_snapshot_guards_surrogates_and_throttles_streams() {
    let mut throttle = EditableA11yThrottle::new(7, "editor");
    // Mid-surrogate caret inside "🚀" (UTF-16 index 2) fails closed without bumping commits.
    assert_eq!(throttle.build_snapshot(0, true, "A🚀日", 2, true), None);
    assert_eq!(throttle.commits(), 0);

    let s1 = throttle.build_snapshot(0, true, "A🚀日", 3, true);
    assert!(s1.is_some());
    assert_eq!(
        s1.as_ref().map(|s| (s.caret_utf8_byte, s.commit_seq)),
        Some((5, 1))
    );

    let s2 = throttle.build_snapshot(10, false, "A🚀日", 4, false);
    assert_eq!(s2.as_ref().map(|s| s.commit_seq), Some(2));
    // Within 67 ms window must be throttled.
    assert_eq!(throttle.build_snapshot(25, false, "A🚀日", 4, false), None);
    let s3 = throttle.build_snapshot(10 + MIN_STREAM_INTERVAL_MS, false, "A🚀日", 4, false);
    assert_eq!(s3.as_ref().map(|s| s.commit_seq), Some(3));
}

fn parse_wire_opcodes(bytes: &[u8]) -> Result<Vec<u16>, Box<dyn std::error::Error>> {
    let mut off = 0usize;
    let mut opcodes = Vec::new();
    while off < bytes.len() {
        let word1 = u32::from_le_bytes(bytes[off + 4..off + 8].try_into()?);
        let opcode = (word1 & 0xFFFF) as u16;
        let len = (word1 >> 16) as usize;
        assert!(len >= 8 && len.is_multiple_of(4));
        assert!(off + len <= bytes.len());
        opcodes.push(opcode);
        off += len;
    }
    Ok(opcodes)
}

#[test]
fn wayland_wire_frame_buffer_handles_partial_coalesced_and_oversized_frames()
-> Result<(), Box<dyn std::error::Error>> {
    let mut buf = WaylandWireFrameBuffer::new();

    // 1-byte trickle feed of a valid frame.
    let f1 = encode_wl_frame(0, &7u32.to_le_bytes());
    for (idx, byte) in f1.iter().enumerate() {
        buf.push_bytes(core::slice::from_ref(byte))?;
        if idx + 1 < f1.len() {
            assert_eq!(buf.next_frame()?, None);
        }
    }
    assert_eq!(buf.next_frame()?, Some(f1.clone()));
    assert_eq!(buf.buffered_len(), 0);

    // Three coalesced frames in one push drain cleanly in FIFO order.
    let f2 = encode_wl_frame(3, &encode_wl_str("日本語".as_bytes(), true));
    let f3 = encode_wl_frame(5, &2u32.to_le_bytes());
    let mut coalesced = Vec::new();
    coalesced.extend_from_slice(&f1);
    coalesced.extend_from_slice(&f2);
    coalesced.extend_from_slice(&f3);
    buf.push_bytes(&coalesced)?;
    assert_eq!(buf.next_frame()?, Some(f1));
    assert_eq!(buf.next_frame()?, Some(f2));
    assert_eq!(buf.next_frame()?, Some(f3));
    assert_eq!(buf.next_frame()?, None);

    // Declared length < 8, unaligned (10), and oversized fail closed and clear the buffer.
    for bad_len in [4u32, 10u32, (MAX_WIRE_FRAME_BYTES as u32) + 4] {
        let mut hdr = Vec::with_capacity(8);
        hdr.extend_from_slice(&1u32.to_le_bytes());
        hdr.extend_from_slice(&(bad_len << 16).to_le_bytes());
        buf.push_bytes(&hdr)?;
        assert_eq!(buf.next_frame(), Err(OsLeafError::DeclaredLengthMismatch));
        assert_eq!(buf.buffered_len(), 0);
    }

    // Overflow past MAX_WIRE_BUFFER_BYTES leaves buffered bytes untouched.
    buf.push_bytes(&[0u8; 16])?;
    let too_big = vec![0u8; MAX_WIRE_BUFFER_BYTES];
    assert_eq!(buf.push_bytes(&too_big), Err(OsLeafError::BufferOverflow));
    assert_eq!(buf.buffered_len(), 16);
    Ok(())
}

#[test]
fn wayland_ti3_client_session_atomic_sync_and_vim_normal() -> Result<(), Box<dyn std::error::Error>>
{
    assert_eq!(
        WaylandTi3ClientSession::new(0, true, 0),
        Err(OsLeafError::InvalidObjectId)
    );

    let mut session = WaylandTi3ClientSession::new(9, true, 1)?;
    assert_eq!(session.object_id(), 9);
    assert_eq!(session.commit_serial(), 0);

    // Invalid geometry and mid-UTF-8 cursor reject atomically without queueing partial frames.
    assert_eq!(
        session.sync_surrounding_and_caret(
            "日本語",
            3,
            0,
            OsCaretRect {
                x: 0,
                y: 0,
                w: -1,
                h: 16,
            },
        ),
        Err(OsLeafError::InvalidGeometry)
    );
    assert_eq!(session.pending_outbound_frames(), 0);

    assert_eq!(
        session.sync_surrounding_and_caret(
            "日本語",
            1,
            0,
            OsCaretRect {
                x: 8,
                y: 16,
                w: 2,
                h: 16,
            },
        ),
        Err(OsLeafError::OutOfBounds { offset: 1, len: 9 })
    );
    assert_eq!(session.pending_outbound_frames(), 0);
    assert_eq!(session.commit_serial(), 0);

    session.enable_and_commit()?;
    session.sync_surrounding_and_caret(
        "日本語",
        3,
        0,
        OsCaretRect {
            x: 8,
            y: 16,
            w: 2,
            h: 16,
        },
    )?;
    session.disable_and_commit()?;
    assert!(!session.is_ime_enabled());
    assert_eq!(session.commit_serial(), 3);
    assert_eq!(session.pending_outbound_frames(), 7);

    let bytes = session.take_outbound_bytes();
    assert_eq!(parse_wire_opcodes(&bytes)?, vec![1, 7, 3, 6, 7, 2, 7]);
    assert_eq!(session.pending_outbound_frames(), 0);

    // Re-enable to satisfy shared OsImeLeaf Vim Normal invariant.
    session.set_ime_enabled(true);
    assert_vim_normal_invariant(&mut session);

    // Queue cap fails closed with BufferOverflow.
    for _ in 0..MAX_OUTBOUND_QUEUE_FRAMES {
        session.queue_request(&WaylandTi3WireRequest::Commit)?;
    }
    assert_eq!(
        session.queue_request(&WaylandTi3WireRequest::Commit),
        Err(OsLeafError::BufferOverflow)
    );
    Ok(())
}

#[cfg(unix)]
struct SocketCleanup(std::path::PathBuf);

#[cfg(unix)]
impl Drop for SocketCleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(unix)]
#[test]
fn wayland_ti3_unix_transport_live_socket_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;

    let sock_name = format!("pn-wl-{}.sock", std::process::id());
    let sock_path = std::path::PathBuf::from("/tmp").join(&sock_name);
    let _ = std::fs::remove_file(&sock_path);
    let listener = UnixListener::bind(&sock_path)?;
    let _cleanup = SocketCleanup(sock_path);

    let server = std::thread::spawn(move || -> Result<Vec<u16>, String> {
        let (mut stream, _) = listener.accept().map_err(|e| e.to_string())?;
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .map_err(|e| e.to_string())?;

        let mut received = Vec::new();
        let mut chunk = [0u8; 512];
        // Client sends enable(8) + commit(8) + surrounding(32) + cursor(24) + commit(8) = 80 bytes.
        while received.len() < 80 {
            let n = stream.read(&mut chunk).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            received.extend_from_slice(&chunk[..n]);
        }

        let mut off = 0usize;
        let mut opcodes = Vec::new();
        while off + 8 <= received.len() {
            let arr: [u8; 4] = received[off + 4..off + 8]
                .try_into()
                .map_err(|_| "header slice error".to_owned())?;
            let word1 = u32::from_le_bytes(arr);
            let op = (word1 & 0xFFFF) as u16;
            let len = (word1 >> 16) as usize;
            if len < 8 || !len.is_multiple_of(4) || off + len > received.len() {
                return Err(format!("invalid client frame len={len}"));
            }
            opcodes.push(op);
            off += len;
        }

        // Write fragmented + coalesced Enter(7), Preedit("にほん"), Done(2), Commit("日本語"), Done(3).
        let enter = encode_wl_frame(0, &7u32.to_le_bytes());
        let mut pre_payload = encode_wl_str("にほん".as_bytes(), true);
        pre_payload.extend_from_slice(&0i32.to_le_bytes());
        pre_payload.extend_from_slice(&9i32.to_le_bytes());
        let pre = encode_wl_frame(2, &pre_payload);
        let done2 = encode_wl_frame(5, &2u32.to_le_bytes());
        let commit = encode_wl_frame(3, &encode_wl_str("日本語".as_bytes(), true));
        let done3 = encode_wl_frame(5, &3u32.to_le_bytes());

        let split = pre.len() / 2;
        let mut first = Vec::new();
        first.extend_from_slice(&enter);
        first.extend_from_slice(&pre[..split]);
        stream.write_all(&first).map_err(|e| e.to_string())?;
        stream.flush().map_err(|e| e.to_string())?;
        std::thread::sleep(std::time::Duration::from_millis(10));

        let mut second = Vec::new();
        second.extend_from_slice(&pre[split..]);
        second.extend_from_slice(&done2);
        second.extend_from_slice(&commit);
        second.extend_from_slice(&done3);
        stream.write_all(&second).map_err(|e| e.to_string())?;
        stream.flush().map_err(|e| e.to_string())?;
        Ok(opcodes)
    });

    let mut transport =
        WaylandTi3UnixTransport::connect_env(Some("/tmp"), Some(&sock_name), 9, true, 1)?;
    transport.session_mut().enable_and_commit()?;
    transport.session_mut().sync_surrounding_and_caret(
        "日本語",
        3,
        0,
        OsCaretRect {
            x: 8,
            y: 16,
            w: 2,
            h: 16,
        },
    )?;
    let flushed = transport.flush_outbound()?;
    assert_eq!(flushed, 80);

    for _ in 0..20 {
        if transport.session().buffer_rev() == 1 {
            break;
        }
        let _ = transport.poll_once()?;
    }
    assert_eq!(transport.session().buffer_rev(), 1);
    assert_eq!(transport.session().committed(), "日本語");
    assert_eq!(transport.session().preedit(), "");

    let server_opcodes = server
        .join()
        .map_err(|_| "mock compositor thread panicked")??;
    assert_eq!(server_opcodes, vec![1, 7, 3, 6, 7]);

    assert_eq!(
        transport.poll_once(),
        Err(OsLeafError::Io(std::io::ErrorKind::UnexpectedEof))
    );
    Ok(())
}

#[test]
fn macos_text_input_client_mirrors_adr_0006_spike() -> Result<(), Box<dyn std::error::Error>> {
    let mut mac = MacOsTextInputClient::new(true);
    mac.set_marked_text(
        "にほんご",
        NsRange {
            location: 4,
            length: 0,
        },
    )?;
    assert!(mac.has_marked_text());
    assert_eq!(
        mac.marked_range(),
        Some(NsRange {
            location: 0,
            length: 4,
        })
    );
    assert_eq!(mac.buffer_rev(), 0);

    // Split surrogate in marked text fails closed without mutating existing marked text.
    assert_eq!(
        mac.set_marked_text(
            "A🚀",
            NsRange {
                location: 2,
                length: 0,
            },
        ),
        Err(OsLeafError::SplitSurrogate(2))
    );
    assert_eq!(mac.preedit(), "にほんご");

    // Vim Normal mode rejects marked and inserted text.
    mac.set_ime_enabled(false);
    assert!(!mac.has_marked_text());
    mac.set_marked_text(
        "あ",
        NsRange {
            location: 1,
            length: 0,
        },
    )?;
    assert!(!mac.has_marked_text());
    assert!(!mac.insert_text("blocked"));
    assert_eq!(mac.buffer_rev(), 0);

    // Re-enable and commit CJK + emoji.
    mac.set_ime_enabled(true);
    assert!(mac.insert_text("日本語"));
    assert_eq!(mac.buffer_rev(), 1);
    assert_eq!(mac.committed().len(), 9);
    assert!(mac.insert_text("🚀"));
    assert_eq!(mac.buffer_rev(), 2);
    assert_eq!(mac.selected_range().location, 5);

    // Surrogate-guarded geometry and attributed substring lookup.
    assert_eq!(
        mac.first_rect_for_character_range(
            NsRange {
                location: 4,
                length: 1,
            },
            8,
            16,
        ),
        OsCaretRect::empty()
    );
    let good = mac.first_rect_for_character_range(
        NsRange {
            location: 0,
            length: 1,
        },
        8,
        16,
    );
    assert!(good.w > 0 && good.h > 0);
    assert_eq!(
        mac.attributed_substring_for_proposed_range(NsRange {
            location: 0,
            length: 3,
        }),
        Some("日本語")
    );
    assert_eq!(
        mac.attributed_substring_for_proposed_range(NsRange {
            location: 4,
            length: 1,
        }),
        None
    );

    // Event dispatch covers all variants.
    assert!(!mac.apply_event(&MacOsTextInputEvent::SetMarkedText {
        text: "あ".to_owned(),
        selected_range: NsRange {
            location: 1,
            length: 0,
        },
    })?);
    assert!(!mac.apply_event(&MacOsTextInputEvent::UnmarkText)?);
    assert!(!mac.has_marked_text());
    assert!(mac.apply_event(&MacOsTextInputEvent::InsertText {
        text: "!".to_owned(),
    })?);
    assert!(!mac.apply_event(&MacOsTextInputEvent::SetImeEnabled(false))?);
    assert!(!mac.is_ime_enabled());
    Ok(())
}

#[test]
fn os_leaf_bridge_enforces_three_os_parity_across_macos_wayland_and_windows()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mac_bridge = OsLeafBridge::new(MacOsTextInputClient::new(true), 11, "editor", 1.0);
    let mut wl_bridge =
        OsLeafBridge::new(WaylandTi3ClientSession::new(7, true, 1)?, 11, "editor", 1.0);
    let mut win_bridge = OsLeafBridge::new(WindowsTsfComposition::new(true), 11, "editor", 1.0);

    // Identical CJK preedit ("にほん").
    mac_bridge.leaf_mut().set_marked_text(
        "にほん",
        NsRange {
            location: 3,
            length: 0,
        },
    )?;
    let mut pre_payload = encode_wl_str("にほん".as_bytes(), true);
    pre_payload.extend_from_slice(&0i32.to_le_bytes());
    pre_payload.extend_from_slice(&9i32.to_le_bytes());
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(2, &pre_payload))?;
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(5, &2u32.to_le_bytes()))?;
    let pre_u16: Vec<u16> = "にほん".encode_utf16().collect();
    assert!(win_bridge.leaf_mut().start_composition());
    win_bridge
        .leaf_mut()
        .update_composition_utf16(&pre_u16, pre_u16.len())?;

    assert_eq!(mac_bridge.leaf().preedit(), "にほん");
    assert_eq!(wl_bridge.leaf().preedit(), "にほん");
    assert_eq!(win_bridge.leaf().preedit(), "にほん");
    assert_eq!(mac_bridge.caret_rect(8, 16), wl_bridge.caret_rect(8, 16));
    assert_eq!(wl_bridge.caret_rect(8, 16), win_bridge.caret_rect(8, 16));

    // Vim Normal mode disable and re-enable invariant across all three backends.
    assert_vim_normal_invariant(mac_bridge.leaf_mut());
    assert_vim_normal_invariant(wl_bridge.leaf_mut());
    assert_vim_normal_invariant(win_bridge.leaf_mut());

    // Commit identical text ("A🚀日") across all three backends.
    assert!(mac_bridge.leaf_mut().insert_text("A🚀日"));
    wl_bridge.leaf_mut().ingest_wire_bytes(&encode_wl_frame(
        3,
        &encode_wl_str("A🚀日".as_bytes(), true),
    ))?;
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(5, &3u32.to_le_bytes()))?;
    let commit_u16: Vec<u16> = "A🚀日".encode_utf16().collect();
    assert!(win_bridge.leaf_mut().start_composition());
    win_bridge
        .leaf_mut()
        .update_composition_utf16(&commit_u16, commit_u16.len())?;
    assert!(win_bridge.leaf_mut().commit_composition());

    assert_eq!(mac_bridge.leaf().committed(), "A🚀日");
    assert_eq!(wl_bridge.leaf().committed(), "A🚀日");
    assert_eq!(win_bridge.leaf().committed(), "A🚀日");
    assert_eq!(mac_bridge.leaf().preedit(), "");
    assert_eq!(wl_bridge.leaf().preedit(), "");
    assert_eq!(win_bridge.leaf().preedit(), "");
    assert_eq!(mac_bridge.leaf().buffer_rev(), 1);
    assert_eq!(wl_bridge.leaf().buffer_rev(), 1);
    assert_eq!(win_bridge.leaf().buffer_rev(), 1);
    assert_eq!(mac_bridge.caret_rect(8, 16), wl_bridge.caret_rect(8, 16));
    assert_eq!(wl_bridge.caret_rect(8, 16), win_bridge.caret_rect(8, 16));

    // 1x-DPI policy and AccessKit throttle parity across all three bridges.
    assert!(!mac_bridge.should_smooth_fonts());
    assert!(!wl_bridge.should_smooth_fonts());
    assert!(!win_bridge.should_smooth_fonts());
    assert_eq!(mac_bridge.snap_baseline(12.6), 13);
    assert_eq!(wl_bridge.snap_baseline(f32::NAN), 0);

    let m0 = mac_bridge.emit_a11y_snapshot(0, true);
    let w0 = wl_bridge.emit_a11y_snapshot(0, true);
    let t0 = win_bridge.emit_a11y_snapshot(0, true);
    assert_eq!(m0, w0);
    assert_eq!(w0, t0);
    assert!(m0.is_some());

    let m10 = mac_bridge.emit_a11y_snapshot(10, false);
    assert_eq!(m10, wl_bridge.emit_a11y_snapshot(10, false));
    assert_eq!(m10, win_bridge.emit_a11y_snapshot(10, false));
    assert!(m10.is_some());

    assert_eq!(mac_bridge.emit_a11y_snapshot(20, false), None);
    assert_eq!(wl_bridge.emit_a11y_snapshot(20, false), None);
    assert_eq!(win_bridge.emit_a11y_snapshot(20, false), None);

    let m77 = mac_bridge.emit_a11y_snapshot(77, false);
    assert_eq!(m77, wl_bridge.emit_a11y_snapshot(77, false));
    assert_eq!(m77, win_bridge.emit_a11y_snapshot(77, false));
    assert_eq!(m77.as_ref().map(|s| s.commit_seq), Some(3));
    Ok(())
}

fn pod_to_host_snapshot(
    pod: &pn_ffi::wave3::SrxFidelitySnapshotPod,
) -> Result<pn_core::FidelityHostSnapshot, &'static str> {
    use pn_core::{
        FidelityAdapterKind, FidelityBackdropMode, FidelityHostSnapshot, FidelityPowerSource,
        FidelityProbeHealthMap, FidelityProfile, FidelityRemoteKind, FidelityThermalLevel,
        RefreshRate, TierRange,
    };

    let min_tier = FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?;
    let max_tier = FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?;
    let adapter_kind = match pod.adapter_kind {
        0 => FidelityAdapterKind::HardwareDiscrete,
        1 => FidelityAdapterKind::HardwareIntegrated,
        2 => FidelityAdapterKind::Software,
        3 => FidelityAdapterKind::Headless,
        _ => return Err("bad adapter_kind"),
    };
    let power_source = match pod.power_source {
        0 => FidelityPowerSource::Ac,
        1 => FidelityPowerSource::Battery,
        2 => FidelityPowerSource::LowPowerBattery,
        _ => FidelityPowerSource::Unknown,
    };
    let thermal_level = match pod.thermal_level {
        0 => FidelityThermalLevel::Nominal,
        1 => FidelityThermalLevel::Fair,
        2 => FidelityThermalLevel::Serious,
        _ => FidelityThermalLevel::Critical,
    };
    let remote_kind = match pod.remote_kind {
        0 => FidelityRemoteKind::Local,
        1 => FidelityRemoteKind::Rdp,
        2 => FidelityRemoteKind::Vnc,
        3 => FidelityRemoteKind::Ssh,
        _ => FidelityRemoteKind::Headless,
    };
    let backdrop_mode = match pod.backdrop_mode {
        0 => FidelityBackdropMode::Auto,
        1 => FidelityBackdropMode::Opaque,
        2 => FidelityBackdropMode::ScrimOnly,
        _ => FidelityBackdropMode::Vibrancy,
    };

    Ok(FidelityHostSnapshot {
        surface_range: TierRange::new(min_tier, max_tier),
        refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
        adapter_kind,
        power_source,
        thermal_level,
        remote_kind,
        probe_health: if pod.probe_ok != 0 {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        },
        backdrop_mode,
        theme_index: pod.theme_index,
        reduced_motion: pod.reduced_motion != 0,
        reduced_transparency: pod.reduced_transparency != 0,
        high_contrast: pod.high_contrast != 0,
        true_black_oled: pod.true_black_oled != 0,
        memory_pressure: pod.memory_pressure != 0,
        software_fallback: pod.software_fallback != 0,
    })
}

#[test]
fn os_fidelity_parsers_and_software_denylist_cover_valid_and_invalid_inputs() {
    use pn_ffi::os_leaf::{
        is_software_or_vdd_adapter, parse_linux_drm_mode_hz, parse_linux_psi_some_avg10_bps,
        parse_linux_thermal_milli_c, parse_macos_bool_default, parse_macos_pmset_power,
        parse_macos_pmset_thermal,
    };

    for bad in [
        "llvmpipe (LLVM 18.1.8)",
        "Mesa Lavapipe",
        "lvp",
        "softpipe",
        "Google SwiftShader",
        "Microsoft Basic Render Driver",
        "WARP",
        "Parsec Virtual Display",
        "IddSampleDriver",
    ] {
        assert!(
            is_software_or_vdd_adapter(bad),
            "expected denylist hit for {bad}"
        );
    }
    assert!(!is_software_or_vdd_adapter("Apple M3 Max"));
    assert!(!is_software_or_vdd_adapter("AMD Radeon RX 7900 XTX"));

    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=25.50 avg60=10.00 avg300=1.00 total=9\n"),
        Some(2_550)
    );
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=120.99 avg60=0.00\n"),
        Some(10_000)
    );
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=7.5 avg60=0.00\n"),
        Some(750)
    );
    assert_eq!(parse_linux_psi_some_avg10_bps("full avg10=5.00\n"), None);
    assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=abc\n"), None);

    assert_eq!(parse_linux_thermal_milli_c("72500\n"), Some(72_500));
    assert_eq!(parse_linux_thermal_milli_c("-10000"), Some(-10_000));
    assert_eq!(parse_linux_thermal_milli_c("250000"), None);
    assert_eq!(parse_linux_thermal_milli_c("nan"), None);

    assert_eq!(
        parse_linux_drm_mode_hz("1920x1080p60\n2560x1440p144\n3840x2160@240\n"),
        Some(240)
    );
    assert_eq!(parse_linux_drm_mode_hz("1920x1080\nbad-mode\n"), None);
    assert_eq!(parse_linux_drm_mode_hz("3840x2160@9999\n"), None);

    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'AC Power'\n"),
        Some(true)
    );
    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'Battery Power'\n"),
        Some(false)
    );
    assert_eq!(parse_macos_pmset_power("Unknown state"), None);

    assert_eq!(
        parse_macos_pmset_thermal("CPU_Speed_Limit = 100\n"),
        Some(0)
    );
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 80\n"), Some(1));
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 60\n"), Some(2));
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 35\n"), Some(3));
    assert_eq!(parse_macos_pmset_thermal("no limit reported"), None);

    assert_eq!(parse_macos_bool_default("1\n"), Some(true));
    assert_eq!(parse_macos_bool_default("YES"), Some(true));
    assert_eq!(parse_macos_bool_default("0\n"), Some(false));
    assert_eq!(parse_macos_bool_default("no"), Some(false));
    assert_eq!(parse_macos_bool_default("maybe"), None);
}

#[test]
fn os_fidelity_reports_feed_pn_core_kernel_and_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityClampMask, FidelityPolicyKernel, FidelityProfile,
    };
    use pn_ffi::os_leaf::{
        OsFidelityProbeInput, OsProbeHealth, build_os_fidelity_probe_report, probe_live_os_fidelity,
    };

    // 1. All-live 240 Hz discrete AC desktop -> F5 Optical, opaque Auto backdrop.
    let full_report = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
            gpu_is_discrete: Some(true),
            refresh_hz: Some(240),
            on_ac_power: Some(true),
            thermal_temp_milli_c: Some(55_000),
            psi_some_avg10_bps: Some(100),
            reduced_motion: Some(false),
            ..OsFidelityProbeInput::default()
        },
        "test-full-240hz",
    );
    assert_eq!(full_report.snapshot.probe_ok, 1);
    assert!(full_report.health.is_all_live());
    let full_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&full_report.snapshot)?, 0);
    assert_eq!(full_kernel.state().effective, FidelityProfile::Optical);
    assert_eq!(
        full_kernel.state().backdrop,
        EffectiveBackdropPresentation::OpaqueOccluded
    );

    // 2. Missing GPU or display probe -> probe_ok == 0 -> fail closed <= Balanced (F3).
    let unprobed = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            on_ac_power: Some(true),
            thermal_temp_milli_c: Some(55_000),
            psi_some_avg10_bps: Some(0),
            reduced_motion: Some(false),
            ..OsFidelityProbeInput::default()
        },
        "test-unprobed",
    );
    assert_eq!(unprobed.snapshot.probe_ok, 0);
    assert_eq!(unprobed.health.gpu, OsProbeHealth::Unsupported);
    assert_eq!(unprobed.health.display, OsProbeHealth::Unsupported);
    let unprobed_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&unprobed.snapshot)?, 0);
    assert!((unprobed_kernel.state().effective as u8) <= (FidelityProfile::Balanced as u8));
    assert!(
        unprobed_kernel
            .state()
            .clamp_mask
            .contains(FidelityClampMask::PROBE_UNSUPPORTED)
    );

    // 3. Software adapter -> adapter_kind 2, software_fallback 1, SOFTWARE_BACKEND clamp.
    for sw_name in ["llvmpipe", "Microsoft Basic Render Driver"] {
        let sw = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some(sw_name),
                refresh_hz: Some(60),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(50_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "test-sw",
        );
        assert_eq!(sw.snapshot.adapter_kind, 2);
        assert_eq!(sw.snapshot.software_fallback, 1);
        let sw_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&sw.snapshot)?, 0);
        assert!((sw_kernel.state().effective as u8) <= (FidelityProfile::Solid as u8));
        assert!(
            sw_kernel
                .state()
                .clamp_mask
                .contains(FidelityClampMask::SOFTWARE_BACKEND)
        );
    }

    // 4. SSH / TERM=dumb -> remote_kind 3, F0 Plain.
    let ssh = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            ssh_connection: true,
            ..OsFidelityProbeInput::default()
        },
        "test-ssh",
    );
    assert_eq!(ssh.snapshot.remote_kind, 3);
    let ssh_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&ssh.snapshot)?, 0);
    assert_eq!(ssh_kernel.state().effective, FidelityProfile::Plain);

    // 5. RDP and VNC -> remote_kind 1/2, F2 Flat.
    for (rdp, vnc, expected_remote) in [(true, false, 1u8), (false, true, 2u8)] {
        let rem = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                rdp_session: rdp,
                vnc_session: vnc,
                ..OsFidelityProbeInput::default()
            },
            "test-remote",
        );
        assert_eq!(rem.snapshot.remote_kind, expected_remote);
        let rem_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&rem.snapshot)?, 0);
        assert_eq!(rem_kernel.state().effective, FidelityProfile::Flat);
    }

    // 6. JSON escaping and schema fields.
    let json = full_report.to_json();
    for needle in [
        "\"source\":\"test-full-240hz\"",
        "\"min_tier\":2",
        "\"max_tier\":5",
        "\"refresh_mhz\":240000",
        "\"probe_ok\":1",
        "\"health\":{\"display\":\"live\",\"gpu\":\"live\",\"memory\":\"live\",\"power\":\"live\",\"thermal\":\"live\",\"remote\":\"live\",\"accessibility\":\"live\"}",
    ] {
        assert!(json.contains(needle), "missing {needle} in {json}");
    }
    assert!(!json.chars().any(char::is_control));

    // Live host probe runs cleanly without panicking and feeds FidelityPolicyKernel.
    let live = probe_live_os_fidelity(0, 0);
    let live_json = live.to_json();
    assert!(live_json.contains("\"health\":{"));
    assert!(!live_json.chars().any(char::is_control));
    let live_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&live.snapshot)?, 0);
    assert!((live_kernel.state().effective as u8) <= (FidelityProfile::Optical as u8));
    Ok(())
}

#[test]
fn os_leaf_hardening_guards_wire_ids_enums_bounds_and_clock_regression() {
    // 1. Wayland decoder rejects object_id == 0.
    let mut zero_id_frame = Vec::with_capacity(12);
    zero_id_frame.extend_from_slice(&0u32.to_le_bytes());
    zero_id_frame.extend_from_slice(&(((12u32) << 16) | 5u32).to_le_bytes());
    zero_id_frame.extend_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        decode_wayland_ti3_frame(&zero_id_frame),
        Err(OsLeafError::InvalidObjectId)
    );

    // 2. Wayland SetContentType enforces hint bitmask and purpose bounds.
    assert!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0x03FF,
                purpose: 13,
            },
        )
        .is_ok()
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0x0400,
                purpose: 0,
            },
        ),
        Err(OsLeafError::InvalidEnumValue(0x0400))
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0,
                purpose: 14,
            },
        ),
        Err(OsLeafError::InvalidEnumValue(14))
    );

    // 3. Socket path rejects root-only XDG_RUNTIME_DIR and BiDi/invisible chars.
    assert_eq!(
        resolve_wayland_socket_path(Some("/"), Some("wayland-0")),
        Err(OsLeafError::InvalidSocketPath)
    );
    assert_eq!(
        resolve_wayland_socket_path(Some("///"), Some("wayland-0")),
        Err(OsLeafError::InvalidSocketPath)
    );
    for bad_disp in ["wl\u{202E}0", "wl\u{200B}0", "wl\u{E0041}0"] {
        assert_eq!(
            resolve_wayland_socket_path(Some("/run/user/1000"), Some(bad_disp)),
            Err(OsLeafError::InvalidSocketPath)
        );
    }

    // 4. Windows TSF and macOS IME bound composition strings fail-closed.
    let mut tsf = WindowsTsfComposition::new(true);
    let _ = tsf.update_composition_utf16(&[u16::from(b'a')], 1);
    let oversized_u16 = vec![u16::from(b'x'); MAX_WIRE_STRING_BYTES + 1];
    assert_eq!(
        tsf.update_composition_utf16(&oversized_u16, 0),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    assert_eq!(tsf.preedit(), "a");

    let mut mac = MacOsTextInputClient::new(true);
    assert!(
        mac.set_marked_text(
            "ok",
            NsRange {
                location: 2,
                length: 0,
            },
        )
        .is_ok()
    );
    let oversized_utf8 = "x".repeat(MAX_WIRE_STRING_BYTES + 1);
    assert_eq!(
        mac.set_marked_text(
            oversized_utf8,
            NsRange {
                location: 0,
                length: 0,
            },
        ),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    assert_eq!(mac.preedit(), "ok");

    // 5. snap_baseline_1x handles non-finite and extreme finite floats safely.
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::NAN), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::INFINITY), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::NEG_INFINITY), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(1e20), i32::MAX);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(-1e20), i32::MIN);

    // 6. EditableA11yThrottle sanitizes/caps labels, fails closed when empty, and re-anchors clock.
    let mut empty_after_strip = EditableA11yThrottle::new(1, "\x1b\u{202E}\u{E0041}");
    assert!(!empty_after_strip.push_interactive_input(0));

    let long_label = "é".repeat(MAX_A11Y_LABEL_BYTES);
    let mut throttle = EditableA11yThrottle::new(7, format!("ed\x1b\u{202E}\n{long_label}"));
    let s0 = throttle.build_snapshot(1_000, false, "ok", 2, false);
    assert!(s0.as_ref().is_some_and(|s| {
        s.label.starts_with("ed ")
            && !s.label.contains('\x1b')
            && !s.label.contains('\u{202E}')
            && s.label.len() <= MAX_A11Y_LABEL_BYTES
    }));
    // Backward clock jump must re-anchor rather than stalling forever.
    assert!(throttle.push_stream_update(100));
    assert!(!throttle.push_stream_update(120));
    assert!(throttle.push_stream_update(100 + MIN_STREAM_INTERVAL_MS));
}

#[test]
fn os_fidelity_vram_pod_layout_and_parsers_contract() {
    use core::mem::{offset_of, size_of};
    use pn_ffi::os_leaf::{
        OsFidelityProbeInput, OsProbeHealth, build_os_fidelity_probe_report, parse_linux_sysfs_u64,
        parse_macos_ioreg_vram,
    };
    use pn_ffi::wave3::SrxVramHeadroomPod;

    assert_eq!(size_of::<SrxVramHeadroomPod>(), 24);
    assert_eq!(offset_of!(SrxVramHeadroomPod, has_budget), 0);
    assert_eq!(offset_of!(SrxVramHeadroomPod, has_usage), 1);
    assert_eq!(offset_of!(SrxVramHeadroomPod, budget_bytes), 8);
    assert_eq!(offset_of!(SrxVramHeadroomPod, usage_bytes), 16);

    assert_eq!(parse_linux_sysfs_u64("8589934592\n"), Some(8_589_934_592));
    assert_eq!(parse_linux_sysfs_u64("bad"), None);

    let ioreg = r#""PerformanceStatistics" = {"In use system memory (driver)"=0,"In use system memory"=4096}"#;
    assert_eq!(
        parse_macos_ioreg_vram(ioreg, Some(16_384)),
        Some((12_288, 4_096))
    );

    let r = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            vram_budget_bytes: Some(12_288),
            vram_usage_bytes: Some(4_096),
            ..OsFidelityProbeInput::default()
        },
        "contract-vram",
    );
    assert_eq!(r.vram_health, OsProbeHealth::Live);
    assert_eq!(r.vram_pressure_level, 2); // < 512 MiB free triggers Critical
}
