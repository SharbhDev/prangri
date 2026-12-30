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
