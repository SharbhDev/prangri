//! Contract tests for the host-independent SBC kiosk session state machine.
//!
//! The machine decides when the KMS leaf takes or drops DRM master, acknowledges
//! VT switches, and restores the prior CRTC and console state.

use pn_ffi::sbc_session::{
    KioskSession, SIGINT, SIGTERM, SIGUSR1, SIGUSR2, SessionAction, SessionSignal, classify_signal,
};

use SessionAction::{
    AckVtAcquire, AckVtRelease, DropMaster, Exit, Modeset, RestoreCrtc, RestoreVt, SetMaster,
};

#[test]
fn signals_map_to_session_signals() {
    assert_eq!(classify_signal(SIGTERM), Some(SessionSignal::Terminate));
    assert_eq!(classify_signal(SIGINT), Some(SessionSignal::Terminate));
    assert_eq!(classify_signal(SIGUSR1), Some(SessionSignal::VtRelease));
    assert_eq!(classify_signal(SIGUSR2), Some(SessionSignal::VtAcquire));
    for other in [0, 1, 9, 11, 17, 64, u32::MAX] {
        assert_eq!(classify_signal(other), None, "signal {other}");
    }
    assert_eq!((SIGINT, SIGUSR1, SIGUSR2, SIGTERM), (2, 10, 12, 15));
}

#[test]
fn start_modesets_an_active_session() {
    let mut s = KioskSession::new();
    assert!(s.is_active());
    assert_eq!(s.start(), vec![Modeset]);
}

#[test]
fn vt_switch_away_drops_master_then_acknowledges() {
    let mut s = KioskSession::new();
    let _ = s.start();
    assert_eq!(
        s.on_signal(SessionSignal::VtRelease),
        vec![DropMaster, AckVtRelease]
    );
    assert!(!s.is_active());
    // A repeated release must still be acknowledged, or the kernel switch stalls.
    assert_eq!(s.on_signal(SessionSignal::VtRelease), vec![AckVtRelease]);
}

#[test]
fn vt_switch_back_acknowledges_retakes_master_and_modesets() {
    let mut s = KioskSession::new();
    let _ = s.start();
    let _ = s.on_signal(SessionSignal::VtRelease);
    assert_eq!(
        s.on_signal(SessionSignal::VtAcquire),
        vec![AckVtAcquire, SetMaster, Modeset]
    );
    assert!(s.is_active());
    assert_eq!(s.on_signal(SessionSignal::VtAcquire), vec![AckVtAcquire]);
}

#[test]
fn terminate_restores_crtc_before_dropping_master_and_console() {
    let mut s = KioskSession::new();
    let _ = s.start();
    assert_eq!(
        s.on_signal(SessionSignal::Terminate),
        vec![RestoreCrtc, DropMaster, RestoreVt, Exit]
    );
    assert!(s.is_exiting());
    assert!(s.on_signal(SessionSignal::Terminate).is_empty());
    assert!(s.on_signal(SessionSignal::VtAcquire).is_empty());
    assert!(s.on_signal(SessionSignal::VtRelease).is_empty());
}

#[test]
fn terminate_while_switched_away_restores_only_the_console() {
    let mut s = KioskSession::new();
    let _ = s.start();
    let _ = s.on_signal(SessionSignal::VtRelease);
    assert_eq!(s.on_signal(SessionSignal::Terminate), vec![RestoreVt, Exit]);
}

#[test]
fn shutdown_matches_terminate_for_panic_and_error_paths() {
    let mut s = KioskSession::new();
    let _ = s.start();
    assert_eq!(s.shutdown(), vec![RestoreCrtc, DropMaster, RestoreVt, Exit]);
    assert!(s.shutdown().is_empty());
}

#[test]
fn vt_path_validator_accepts_only_tty_nodes() {
    use pn_ffi::sbc_kms::KmsError;
    use pn_ffi::sbc_runtime::validate_vt_device_path;
    use std::path::Path;

    for good in ["/dev/tty", "/dev/tty0", "/dev/tty1", "/dev/tty63"] {
        assert_eq!(validate_vt_device_path(Path::new(good)), Ok(()), "{good}");
    }
    for bad in [
        "",
        "dev/tty1",
        "/dev/tty64",
        "/dev/tty100",
        "/dev/tty1a",
        "/dev/ttyS0",
        "/dev/ttyUSB0",
        "/dev/pts/0",
        "/dev/console",
        "/dev/../dev/tty1",
        "/dev/tty1\n",
        "/dev/tty\u{202E}1",
    ] {
        let Err(err) = validate_vt_device_path(Path::new(bad)) else {
            panic!("expected bad VT path rejected: {bad:?}");
        };
        assert!(matches!(err, KmsError::Vt { .. }), "{bad:?}: {err:?}");
        assert!(
            !err.to_string()
                .chars()
                .any(|c| c.is_control() || c == '\u{202E}'),
            "unsafe char leaked: {err}"
        );
    }
}

#[test]
fn runtime_guards_fail_closed_off_linux() {
    use pn_ffi::sbc_kms::{KmsError, kms_host_supported};
    use pn_ffi::sbc_runtime::{SignalFd, VtGuard};
    use std::path::Path;

    // Never open a real VT here: a CI runner console must stay untouched.
    if !kms_host_supported() {
        assert_eq!(
            VtGuard::open(Path::new("/dev/tty1")).err(),
            Some(KmsError::UnsupportedHost)
        );
        assert_eq!(
            SignalFd::block_session_signals().err(),
            Some(KmsError::UnsupportedHost)
        );
    }
    assert!(matches!(
        VtGuard::open(Path::new("/dev/ttyS0")).err(),
        Some(KmsError::Vt { .. })
    ));
}
