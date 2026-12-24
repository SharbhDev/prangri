//! Contract tests verifying deterministic rendering and bit-exact PPM roundtrip.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_example_rust::{FRAME_HEIGHT, FRAME_WIDTH, parse_theme, render_starter_frame};
use pn_sbc::SbcThemeId;

#[test]
fn starter_frame_roundtrips_bit_exact_across_all_themes_and_cvd_modes() -> Result<(), String> {
    let themes = [
        SbcThemeId::SharbhDark,
        SbcThemeId::SharbhLight,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ];
    let mut dark_digest = 0u64;
    let mut light_digest = 0u64;

    for theme in themes {
        for cvd_safe in [false, true] {
            let (rep1, ppm1) = render_starter_frame(theme, cvd_safe)?;
            let (rep2, ppm2) = render_starter_frame(theme, cvd_safe)?;
            assert!(rep1.passed);
            assert_eq!(rep1.width, FRAME_WIDTH);
            assert_eq!(rep1.height, FRAME_HEIGHT);
            assert!(rep1.display_ops > 0);
            assert_eq!(rep1.fnv1a64, rep2.fnv1a64);
            assert_eq!(ppm1, ppm2);
            if theme == SbcThemeId::SharbhDark && !cvd_safe {
                dark_digest = rep1.fnv1a64;
            }
            if theme == SbcThemeId::SharbhLight && !cvd_safe {
                light_digest = rep1.fnv1a64;
            }
        }
    }
    assert_ne!(dark_digest, light_digest);
    Ok(())
}

#[test]
fn parse_theme_accepts_known_slugs_and_fails_closed() -> Result<(), String> {
    assert_eq!(parse_theme("dark")?, SbcThemeId::SharbhDark);
    assert_eq!(parse_theme("light")?, SbcThemeId::SharbhLight);
    assert_eq!(parse_theme("hc-dark")?, SbcThemeId::HcDark);
    assert_eq!(parse_theme("hc-light")?, SbcThemeId::HcLight);
    assert!(parse_theme("unknown").is_err());
    Ok(())
}
