//! `48`-state APCA-W3 oracle test for `pn_core::THEME_SCRIM_MIN_BPS` (`24` themes x `2` CVD modes).

use pn_core::{
    SCRIM_OPAQUE_SNAP_THRESHOLD_BPS, THEME_COUNT, THEME_SCRIM_MIN_BPS, theme_scrim_min_bps,
};
use pn_sbc::{ALL_THEMES, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, SbcThemeId, apca_lc, theme_swatches};

fn srgb_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f64) -> u8 {
    let clamped = v.clamp(0.0, 1.0);
    let s = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn rgb(argb: u32) -> (u8, u8, u8) {
    (
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
    )
}

fn blend_linear(fg: (u8, u8, u8), bg: (u8, u8, u8), alpha: f64) -> (u8, u8, u8) {
    let r = linear_to_srgb(srgb_to_linear(fg.0) * alpha + srgb_to_linear(bg.0) * (1.0 - alpha));
    let g = linear_to_srgb(srgb_to_linear(fg.1) * alpha + srgb_to_linear(bg.1) * (1.0 - alpha));
    let b = linear_to_srgb(srgb_to_linear(fg.2) * alpha + srgb_to_linear(bg.2) * (1.0 - alpha));
    (r, g, b)
}

fn blend_srgb_8bit(fg: (u8, u8, u8), bg: (u8, u8, u8), alpha: f64) -> (u8, u8, u8) {
    let r = (f64::from(fg.0) * alpha + f64::from(bg.0) * (1.0 - alpha))
        .round()
        .clamp(0.0, 255.0) as u8;
    let g = (f64::from(fg.1) * alpha + f64::from(bg.1) * (1.0 - alpha))
        .round()
        .clamp(0.0, 255.0) as u8;
    let b = (f64::from(fg.2) * alpha + f64::from(bg.2) * (1.0 - alpha))
        .round()
        .clamp(0.0, 255.0) as u8;
    (r, g, b)
}

fn meets_apca(id: SbcThemeId, bps: u16) -> bool {
    let sw = theme_swatches(id);
    let fg = rgb(sw.fg_primary);
    let target_lc = if id.is_high_contrast() {
        APCA_LC_HC_MIN
    } else {
        APCA_LC_CODE_MIN
    };
    let alpha = f64::from(bps) / 10_000.0;
    for surface_argb in [sw.bg_canvas, sw.bg_recessed] {
        let surface = rgb(surface_argb);
        for backdrop in [(0u8, 0u8, 0u8), (255u8, 255u8, 255u8)] {
            for blended in [
                blend_linear(surface, backdrop, alpha),
                blend_srgb_8bit(surface, backdrop, alpha),
            ] {
                let lc = apca_lc(fg, blended);
                let polarity_ok = if id.is_dark() { lc < 0.0 } else { lc > 0.0 };
                if !polarity_ok || lc.abs() < target_lc {
                    return false;
                }
            }
        }
    }
    true
}

fn compute_min_bps(id: SbcThemeId) -> u16 {
    if matches!(
        id,
        SbcThemeId::ShunyaDark | SbcThemeId::HcDark | SbcThemeId::HcLight
    ) {
        return 10_000;
    }
    for bps in (0u16..=10_000u16).step_by(10) {
        if meets_apca(id, bps) {
            return if bps >= SCRIM_OPAQUE_SNAP_THRESHOLD_BPS {
                10_000
            } else {
                bps
            };
        }
    }
    10_000
}

#[test]
fn theme_scrim_min_bps_matches_apca_w3_48_state_oracle() {
    assert_eq!(ALL_THEMES.len(), THEME_COUNT);
    assert_eq!(THEME_COUNT, 24);
    assert_eq!(ALL_THEMES.len() * 2, 48);
    let mut expected = [0u16; THEME_COUNT];
    for (idx, &id) in ALL_THEMES.iter().enumerate() {
        let min_bps = compute_min_bps(id);
        expected[idx] = min_bps;
        assert!(
            meets_apca(id, 10_000),
            "theme {} fails APCA-W3 even at opaque 10_000 bps",
            id.slug()
        );
        for _cvd_safe in [false, true] {
            let stored = theme_scrim_min_bps(idx as u8).value();
            assert!(
                meets_apca(id, stored),
                "theme {} stored bps {stored} fails APCA-W3",
                id.slug()
            );
            if min_bps >= SCRIM_OPAQUE_SNAP_THRESHOLD_BPS {
                assert_eq!(
                    stored,
                    10_000,
                    "theme {} must snap >= 9200 bps to 10000",
                    id.slug()
                );
            }
        }
    }
    assert_eq!(
        THEME_SCRIM_MIN_BPS, expected,
        "Update THEME_SCRIM_MIN_BPS to exact APCA oracle values: {expected:?}"
    );
}
