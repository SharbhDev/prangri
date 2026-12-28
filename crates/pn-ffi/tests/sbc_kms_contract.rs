//! Contract tests for the opt-in `sbc-kms` leaf.

use pn_ffi::sbc_kms::{KmsDisplay, KmsError, kms_host_supported, probe_drm};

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
