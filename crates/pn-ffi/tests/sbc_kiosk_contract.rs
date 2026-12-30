//! Host-independent contract tests for the reusable kiosk loop (`#319`).

use std::path::PathBuf;

use pn_ffi::sbc_kiosk::{
    KioskError, KioskFrame, KioskOptions, KioskScreen, KioskSurface, MAX_KIOSK_INPUTS,
    open_with_fallback, run_kiosk,
};
use pn_ffi::sbc_kms::KmsError;
use pn_sbc::{KeyEvent, PlaneCaps, SbcFormat, SbcFormatPreference};

fn drm(op: &'static str) -> KioskError {
    KioskError::Kms(KmsError::Drm {
        op,
        detail: "boom".to_owned(),
    })
}

/// Records the forced format of each attempt and replays `results`.
fn replay(
    preference: SbcFormatPreference,
    mut results: Vec<Result<u8, KioskError>>,
) -> (Vec<Option<SbcFormat>>, Result<u8, KioskError>) {
    let mut forced = Vec::new();
    results.reverse();
    let result = open_with_fallback(preference, |format| {
        forced.push(format);
        match results.pop() {
            Some(next) => next,
            None => panic!("unexpected extra attempt"),
        }
    });
    (forced, result)
}

#[test]
fn auto_retries_in_rgb565_after_a_c8_scanout_failure() {
    for op in [
        "create_dumb",
        "map_dumb",
        "mmap",
        "addfb2",
        "create_blob",
        "set_gamma_lut",
        "setcrtc",
    ] {
        let (forced, result) = replay(SbcFormatPreference::Auto, vec![Err(drm(op)), Ok(7)]);
        assert_eq!(forced, vec![None, Some(SbcFormat::Rgb565)], "{op}");
        assert_eq!(result, Ok(7), "{op}");
    }
}

#[test]
fn auto_reports_the_second_failure() {
    let (forced, result) = replay(
        SbcFormatPreference::Auto,
        vec![Err(drm("addfb2")), Err(drm("setcrtc"))],
    );
    assert_eq!(forced.len(), 2);
    assert_eq!(result, Err(drm("setcrtc")));
}

#[test]
fn auto_does_not_retry_failures_that_a_format_change_cannot_fix() {
    for err in [
        drm("set_master"),
        KioskError::Kms(KmsError::NoConnectedOutput),
        KioskError::Screen("bad scene".to_owned()),
    ] {
        let (forced, result) = replay(SbcFormatPreference::Auto, vec![Err(err.clone())]);
        assert_eq!(forced, vec![None]);
        assert_eq!(result, Err(err));
    }
}

#[test]
fn explicit_formats_get_one_attempt_and_no_fallback() {
    let (forced, result) = replay(SbcFormatPreference::C8, vec![Err(drm("addfb2"))]);
    assert_eq!(forced, vec![Some(SbcFormat::C8)]);
    assert_eq!(result, Err(drm("addfb2")));

    let (forced, result) = replay(SbcFormatPreference::Rgb565, vec![Ok(1)]);
    assert_eq!(forced, vec![Some(SbcFormat::Rgb565)]);
    assert_eq!(result, Ok(1));
}

#[test]
fn surface_plane_caps_select_the_surface_format() {
    let c8 = KioskSurface {
        width: 1280,
        height: 720,
        format: SbcFormat::C8,
        has_gamma_lut: true,
    };
    assert_eq!(c8.plane_caps(), PlaneCaps::new(true, true));
    let forced_rgb = KioskSurface {
        format: SbcFormat::Rgb565,
        ..c8
    };
    assert_eq!(forced_rgb.plane_caps(), PlaneCaps::new(false, true));
}

struct NeverBuilt;

impl KioskScreen for NeverBuilt {
    fn on_keys(&mut self, _keys: &[KeyEvent]) -> Result<usize, String> {
        Ok(0)
    }

    fn frame(&mut self) -> Result<KioskFrame<'_>, String> {
        Err("no frame".to_owned())
    }
}

fn options() -> KioskOptions {
    KioskOptions {
        name: "kiosk-test",
        drm_device: PathBuf::from("/dev/dri/card-missing-319"),
        width: 1280,
        height: 720,
        format: SbcFormatPreference::Auto,
        inputs: Vec::new(),
        require_vt: false,
    }
}

#[test]
fn too_many_inputs_fail_before_any_device_opens() {
    let mut opts = options();
    opts.inputs = (0..=MAX_KIOSK_INPUTS)
        .map(|i| PathBuf::from(format!("/dev/input/event{i}")))
        .collect();
    let result = run_kiosk(&opts, |_surface| Ok(NeverBuilt));
    assert_eq!(result, Err(KioskError::TooManyInputs));
}

#[test]
fn a_missing_drm_device_fails_closed_without_building_a_screen() {
    let mut built = false;
    let result = run_kiosk(&options(), |_surface| {
        built = true;
        Ok(NeverBuilt)
    });
    assert!(result.is_err(), "{result:?}");
    assert!(!built);
}
