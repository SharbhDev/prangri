//! Contract tests for the opt-in `sbc-kms` leaf.

use pn_ffi::sbc_kms::{
    KmsDisplay, KmsError, MAX_DRM_DEVICE_PATH_BYTES, kms_host_supported, probe_drm,
    validate_drm_device_path,
};

#[test]
fn kms_probe_fails_closed_without_linux_or_device() {
    let result = probe_drm(None);
    if kms_host_supported() {
        if let Err(err) = result {
            assert!(
                matches!(
                    err,
                    KmsError::DeviceUnavailable { .. }
                        | KmsError::Drm { .. }
                        | KmsError::NoConnectedOutput
                ),
                "unexpected probe error: {err}"
            );
        }
    } else {
        assert_eq!(result, Err(KmsError::UnsupportedHost));
        assert_eq!(
            KmsDisplay::open(1280, 720, None).err(),
            Some(KmsError::UnsupportedHost)
        );
    }
}

#[test]
fn kms_open_fails_closed_without_a_usable_device() {
    if kms_host_supported() {
        let missing = std::path::Path::new("/dev/dri/prangri-missing-card");
        let err = KmsDisplay::open(1280, 720, Some(missing)).err();
        assert!(
            matches!(
                err,
                Some(KmsError::DeviceUnavailable { .. } | KmsError::Drm { .. })
            ),
            "unexpected open error: {err:?}"
        );
    } else {
        assert_eq!(
            KmsDisplay::open(1280, 720, None).err(),
            Some(KmsError::UnsupportedHost)
        );
    }
}

#[test]
fn drm_device_path_validator_rejects_empty_relative_traversal_and_controls() {
    use std::path::Path;

    assert_eq!(
        validate_drm_device_path(Path::new("/dev/dri/card0")),
        Ok(())
    );
    for bad in [
        "",
        "dev/dri/card0",
        "/dev/dri/../etc/passwd",
        "/dev/dri/card0\n",
        "/dev/dri/card0\0",
    ] {
        assert!(
            matches!(
                validate_drm_device_path(Path::new(bad)),
                Err(KmsError::DeviceUnavailable { .. })
            ),
            "expected bad DRM path rejected: {bad:?}"
        );
    }
}

#[test]
fn drm_device_path_validator_rejects_invisibles_bidi_whitespace_oversized_and_scrubs_errors() {
    use std::path::Path;

    let oversized = format!("/dev/dri/{}", "a".repeat(MAX_DRM_DEVICE_PATH_BYTES));
    let forbidden = [
        '\u{202E}',
        '\u{061C}',
        '\u{200B}',
        '\u{FE00}',
        '\u{FFF9}',
        '\u{E0041}',
    ];
    let bad_paths = [
        "/dev/dri/card\u{202E}0".to_owned(),
        "/dev/dri/card\u{061C}0".to_owned(),
        "/dev/dri/card\u{200B}0".to_owned(),
        "/dev/dri/card\u{FE00}0".to_owned(),
        "/dev/dri/card\u{FFF9}0".to_owned(),
        "/dev/dri/card\u{E0041}0".to_owned(),
        "/dev/dri/card 0".to_owned(),
        oversized,
    ];
    for bad in &bad_paths {
        let Err(err) = validate_drm_device_path(Path::new(bad)) else {
            panic!("expected bad DRM path rejected: {bad:?}");
        };
        assert!(
            matches!(err, KmsError::DeviceUnavailable { .. }),
            "unexpected error variant for {bad:?}: {err:?}"
        );
        let msg = err.to_string();
        assert!(
            msg.len() < 512,
            "error message too long: {} bytes",
            msg.len()
        );
        assert!(
            !msg.chars().any(char::is_control),
            "control character leaked into error: {msg:?}"
        );
        for ch in forbidden {
            assert!(
                !msg.contains(ch),
                "forbidden U+{:04X} leaked into error: {msg:?}",
                ch as u32
            );
        }
    }
}

#[test]
fn drm_device_path_validator_strips_ansi_and_scrubs_k_inv_12_secrets() {
    use std::path::Path;

    for (label, raw, leaks) in [
        (
            "ghp ANSI",
            "/dev/dri/\x1b[31mghp_kmsleak123\x1b[0m",
            &["kmsleak123", "[31m"][..],
        ),
        (
            "Bearer space",
            "/dev/dri/Bearer kmsbearer456",
            &["kmsbearer456"][..],
        ),
        (
            "OSC title + SRX-SECRET",
            "/dev/dri/\x1b]0;spoof\x07SRX-SECRET:kmssrx789",
            &["spoof", "kmssrx789"][..],
        ),
        (
            "inner semicolon CSI + CSI tail",
            "/dev/dri/ghp_abc\x1b[31;1mkmssemi \x1b[31;ghp_kmstail",
            &["kmssemi", "kmstail", "[31"][..],
        ),
    ] {
        let Err(KmsError::DeviceUnavailable { path, .. }) =
            validate_drm_device_path(Path::new(raw))
        else {
            panic!("{label}: expected DeviceUnavailable error");
        };
        assert!(!path.contains('\x1b'), "{label}: leaked ESC in {path:?}");
        for leak in leaks {
            assert!(!path.contains(leak), "{label}: leaked {leak} in {path:?}");
        }
        assert!(
            path.contains("[REDACTED:secret]"),
            "{label}: missing redaction marker in {path:?}"
        );
    }
}

fn drm_event(kind: u32, len: u32) -> Vec<u8> {
    let mut ev = Vec::new();
    ev.extend_from_slice(&kind.to_ne_bytes());
    ev.extend_from_slice(&len.to_ne_bytes());
    ev.resize(len.max(8) as usize, 0);
    ev
}

#[test]
fn drm_event_parser_counts_flip_completes_and_skips_other_events() {
    use pn_ffi::sbc_kms::{DRM_EVENT_FLIP_COMPLETE, DRM_EVENT_VBLANK, parse_drm_events};

    // `struct drm_event_vblank` is 32 bytes.
    let mut buf = drm_event(DRM_EVENT_FLIP_COMPLETE, 32);
    buf.extend(drm_event(DRM_EVENT_VBLANK, 32));
    buf.extend(drm_event(DRM_EVENT_FLIP_COMPLETE, 32));
    buf.extend(drm_event(0x8000_0000, 16));
    assert_eq!(parse_drm_events(&buf), Ok(2));
    assert_eq!(parse_drm_events(&[]), Ok(0));
}

#[test]
fn drm_event_parser_fails_closed_on_truncated_or_bad_lengths() {
    use pn_ffi::sbc_kms::{DRM_EVENT_FLIP_COMPLETE, MAX_DRM_EVENT_READ_BYTES, parse_drm_events};

    let full = drm_event(DRM_EVENT_FLIP_COMPLETE, 32);
    for bad in [
        full[..4].to_vec(),
        full[..20].to_vec(),
        drm_event(DRM_EVENT_FLIP_COMPLETE, 4)[..8].to_vec(),
        drm_event(DRM_EVENT_FLIP_COMPLETE, 0)[..8].to_vec(),
        full.repeat(MAX_DRM_EVENT_READ_BYTES / 32 + 1),
    ] {
        assert!(
            matches!(parse_drm_events(&bad), Err(KmsError::Drm { .. })),
            "expected rejection for {} bytes",
            bad.len()
        );
    }
}

fn flip_event(sequence: u32) -> Vec<u8> {
    let mut ev = drm_event(pn_ffi::sbc_kms::DRM_EVENT_FLIP_COMPLETE, 32);
    ev[24..28].copy_from_slice(&sequence.to_ne_bytes());
    ev
}

#[test]
fn flip_sequence_parser_reads_the_vblank_counter_of_each_flip() {
    use pn_ffi::sbc_kms::{DRM_EVENT_VBLANK, parse_drm_flip_sequences};

    let mut buf = flip_event(41);
    buf.extend(drm_event(DRM_EVENT_VBLANK, 32));
    buf.extend(flip_event(42));
    assert_eq!(parse_drm_flip_sequences(&buf), Ok(vec![41, 42]));
    // A flip-complete record shorter than `struct drm_event_vblank` fails closed.
    let short = drm_event(pn_ffi::sbc_kms::DRM_EVENT_FLIP_COMPLETE, 16);
    assert!(matches!(
        parse_drm_flip_sequences(&short),
        Err(KmsError::Drm { .. })
    ));
}

#[test]
fn missed_vblanks_count_vblanks_between_submit_and_flip() {
    use pn_ffi::sbc_kms::missed_vblanks;

    assert_eq!(missed_vblanks(100, 101), 0, "flip on the next vblank");
    assert_eq!(missed_vblanks(100, 100), 0, "flip on the same vblank");
    assert_eq!(missed_vblanks(100, 103), 2);
    assert_eq!(missed_vblanks(u32::MAX, 0), 0, "counter wrap");
    assert_eq!(missed_vblanks(u32::MAX, 2), 2, "counter wrap");
    // A flip counter behind the submit counter is a driver error: count it as missed.
    assert_eq!(missed_vblanks(100, 99), 1);
}

#[test]
fn flip_stats_accumulate_pending_submits() {
    use pn_ffi::sbc_kms::FlipStats;

    let mut stats = FlipStats::default();
    stats.record(Some(10), &[11]);
    stats.record(Some(11), &[14]);
    stats.record(None, &[20]);
    assert_eq!(stats.flip_complete_events, 3);
    assert_eq!(stats.missed_vblanks, 2);
}

#[test]
fn vblank_request_selects_the_crtc_by_index() {
    use pn_ffi::sbc_kms::vblank_crtc_bits;

    assert_eq!(vblank_crtc_bits(0), Some(0));
    assert_eq!(vblank_crtc_bits(1), Some(0x2));
    assert_eq!(vblank_crtc_bits(3), Some(0x6));
    assert_eq!(vblank_crtc_bits(31), Some(0x3e));
    assert_eq!(vblank_crtc_bits(32), None);
}

#[test]
fn gamma_lut_blob_parser_reads_drm_color_lut_entries() {
    use pn_ffi::sbc_kms::parse_gamma_lut_blob;

    let mut blob = Vec::new();
    for (r, g, b) in [(0xffffu16, 0x0000u16, 0x8080u16), (0x0101, 0x0202, 0x0303)] {
        for v in [r, g, b, 0] {
            blob.extend_from_slice(&v.to_ne_bytes());
        }
    }
    assert_eq!(
        parse_gamma_lut_blob(&blob),
        Ok(vec![[0xff, 0x00, 0x80], [0x01, 0x02, 0x03]])
    );
    assert!(parse_gamma_lut_blob(&blob[..12]).is_err());
    assert!(parse_gamma_lut_blob(&[]).is_err());
}
