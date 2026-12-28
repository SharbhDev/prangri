//! Contract tests for the opt-in `sbc-kms` leaf.

use pn_ffi::sbc_kms::{
    KmsDisplay, KmsError, kms_host_supported, probe_drm, validate_drm_device_path,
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
