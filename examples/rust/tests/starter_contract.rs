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

#[test]
fn starter_cli_help_and_out_work_and_scrub_hostile_flags() {
    use std::fs;
    use std::process::Command;

    const BIN: &str = env!("CARGO_BIN_EXE_pn-example-rust");

    for flag in ["--help", "-h"] {
        let out = Command::new(BIN).arg(flag).output();
        assert!(out.is_ok());
        if let Ok(res) = out {
            assert!(res.status.success(), "flag {flag} failed");
            let stdout = String::from_utf8_lossy(&res.stdout);
            assert!(stdout.contains("Usage: pn-example-rust"));
        }
    }

    let dir = std::env::temp_dir().join(format!("pn-example-rust-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    let ppm_path = dir.join("frame.ppm");
    let run = Command::new(BIN)
        .args(["--theme", "dark", "--out"])
        .arg(&ppm_path)
        .output();
    assert!(run.is_ok());
    if let Ok(res) = run {
        assert!(res.status.success());
        let stdout = String::from_utf8_lossy(&res.stdout);
        assert!(stdout.contains("\"passed\":true"));
        let bytes = fs::read(&ppm_path).unwrap_or_default();
        assert!(bytes.starts_with(b"P6\n"));
    }
    let _ = fs::remove_dir_all(&dir);

    let hostile = "--bad=Bearer sk_live_supersecret1234567890\x1b[31m\u{202E}";
    let bad = Command::new(BIN).arg(hostile).output();
    assert!(bad.is_ok());
    if let Ok(res) = bad {
        assert!(!res.status.success());
        let stderr = String::from_utf8_lossy(&res.stderr);
        assert!(!stderr.contains("sk_live_supersecret1234567890"));
        assert!(!stderr.contains('\x1b'));
        assert!(!stderr.contains('\u{202E}'));
    }

    for args in [["--out", ""], ["--out", "--flag"]] {
        let bad_out = Command::new(BIN).args(args).output();
        assert!(bad_out.is_ok());
        if let Ok(res) = bad_out {
            assert!(!res.status.success(), "expected failure for {args:?}");
        }
    }
}
