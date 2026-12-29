//! Bit-exact conformance tests against the 12 canonical `srx-kit` minimal-chrome YAML vectors.

#![forbid(unsafe_code)]

use pn_core::{
    CHROME_DISMISS_GRACE_MS, CHROME_REVEAL_DWELL_MS, CHROME_ZONE0_DWELL_MS, ChromePolicyInput,
    ChromePolicyOverride, ChromePolicySurface, ChromePosture, EphemeralSurfaceMask, Zone0PinReason,
    canonical_minimal_chrome_vectors_yaml, resolve_chrome_policy,
};

#[test]
fn canonical_12_minimal_chrome_vectors_match_sharbh_fixture() {
    let actual = canonical_minimal_chrome_vectors_yaml();
    let expected = include_str!("fixtures/minimal_chrome_vectors.yaml");
    assert_eq!(actual, expected);
    assert_eq!(CHROME_REVEAL_DWELL_MS, 150);
    assert_eq!(CHROME_DISMISS_GRACE_MS, 300);
    assert_eq!(CHROME_ZONE0_DWELL_MS, 500);
}

#[test]
fn all_six_surfaces_default_to_canvas_and_reject_repo_overrides() {
    for surface in ChromePolicySurface::ALL {
        let default_policy = resolve_chrome_policy(ChromePolicyInput {
            surface,
            ..ChromePolicyInput::default()
        });
        assert_eq!(default_policy.effective_posture, ChromePosture::Canvas);
        assert_eq!(default_policy.mask, EphemeralSurfaceMask::CANVAS);
        assert!(default_policy.mask.has_any_hidden());
        assert!(default_policy.tabs_auto_hide);
        assert!(default_policy.status_bar_auto_hide);
        if surface == ChromePolicySurface::TvKiosk {
            assert_eq!(
                default_policy.override_reason,
                ChromePolicyOverride::TvKioskLock
            );
            assert_eq!(default_policy.reveal_duration_ms, 0);
        } else {
            assert_eq!(
                default_policy.override_reason,
                ChromePolicyOverride::Default
            );
            assert_eq!(default_policy.reveal_duration_ms, CHROME_REVEAL_DWELL_MS);
        }

        // INV-SURF-02: repo-level chrome overrides are always rejected.
        let repo_policy = resolve_chrome_policy(ChromePolicyInput {
            surface,
            requested_posture: Some(ChromePosture::Pinned),
            from_repo_config: true,
            tabs_auto_hide: Some(false),
            status_bar_auto_hide: Some(false),
            ..ChromePolicyInput::default()
        });
        assert!(repo_policy.repo_override_rejected);
        assert_eq!(repo_policy.effective_posture, ChromePosture::Canvas);
        assert_eq!(repo_policy.mask, EphemeralSurfaceMask::CANVAS);
        assert!(repo_policy.tabs_auto_hide);
        assert!(repo_policy.status_bar_auto_hide);
    }
}

#[test]
fn zone0_pierce_accessibility_floor_and_tv_kiosk_lock_invariants() {
    // VER-SURF-27: every Zone-0 pin reason pierces Canvas on every surface.
    for surface in ChromePolicySurface::ALL {
        for reason in Zone0PinReason::ALL {
            let p = resolve_chrome_policy(ChromePolicyInput {
                surface,
                requested_posture: Some(ChromePosture::Canvas),
                pin_reasons: reason.bit(),
                ..ChromePolicyInput::default()
            });
            assert!(p.zone0_pierced);
            assert_eq!(p.pin_reasons, reason.bit());
            let expected_override = if surface == ChromePolicySurface::TvKiosk {
                ChromePolicyOverride::TvKioskLock
            } else {
                ChromePolicyOverride::Zone0SafetyPierce
            };
            assert_eq!(p.override_reason, expected_override);
        }
    }

    // P-14: accessibility floor restores hairlines, removes reveal motion, and keeps landmarks.
    for surface in ChromePolicySurface::ALL {
        let p = resolve_chrome_policy(ChromePolicyInput {
            surface,
            auto_hc: true,
            reduced_motion: true,
            accesskit_active: true,
            ..ChromePolicyInput::default()
        });
        assert!(p.restore_hc_hairlines);
        assert!(!p.mask.hide_outer_borders);
        assert_eq!(p.reveal_duration_ms, 0);
        assert!(p.accesskit_landmarks_always_reachable);
    }

    // INV-SURF-10: TvKiosk locks against user-pinned and repo overrides.
    let tv_locked = resolve_chrome_policy(ChromePolicyInput {
        surface: ChromePolicySurface::TvKiosk,
        requested_posture: Some(ChromePosture::Pinned),
        from_repo_config: true,
        pin_reasons: Zone0PinReason::OfflineError.bit(),
        tabs_auto_hide: Some(false),
        status_bar_auto_hide: Some(false),
        ..ChromePolicyInput::default()
    });
    assert_eq!(tv_locked.effective_posture, ChromePosture::Canvas);
    assert_eq!(tv_locked.override_reason, ChromePolicyOverride::TvKioskLock);
    assert_eq!(tv_locked.reveal_duration_ms, 0);
    assert!(tv_locked.repo_override_rejected);
    assert!(tv_locked.zone0_pierced);
}

#[test]
fn chrome_posture_parse_and_cycle_reject_unsafe_chars() {
    assert_eq!(ChromePosture::Canvas.cycle(), ChromePosture::Quiet);
    assert_eq!(ChromePosture::Quiet.cycle(), ChromePosture::Pinned);
    assert_eq!(ChromePosture::Pinned.cycle(), ChromePosture::Canvas);
    assert_eq!(
        ChromePosture::parse_str("QUIET"),
        Some(ChromePosture::Quiet)
    );
    assert_eq!(ChromePosture::parse_str("pinned\u{202E}"), None);
    assert_eq!(ChromePosture::parse_str("canvas\x07"), None);
    assert!(!EphemeralSurfaceMask::PINNED.has_any_hidden());
}
