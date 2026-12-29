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
