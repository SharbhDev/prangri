//! Deterministic pure-Rust `1200x630` OpenGraph PNG cards for `prangri.dev` routes.

use crate::core::edge::write_atomic_nofollow;
use crate::core::error::SiteError;
use crate::core::og_card::{Canvas, OgCardError, Rgb};
use std::path::Path;

pub use crate::core::og_card::{OG_HEIGHT, OG_WIDTH};

// Sovereign Crest dark palette.
const BG: Rgb = [0x05, 0x19, 0x25];
const BAR: Rgb = [0x08, 0x24, 0x36];
const PANEL: Rgb = [0x0B, 0x2D, 0x42];
const GRID: Rgb = [0x0C, 0x28, 0x3B];
const BORDER: Rgb = [0x1F, 0x52, 0x70];
const INK: Rgb = [0xF0, 0xF9, 0xFF];
const MUTED: Rgb = [0x93, 0xC5, 0xFD];
const ACCENT: Rgb = [0x38, 0xBD, 0xF8];
const OK: Rgb = [0x34, 0xD3, 0x99];
const WARN: Rgb = [0xFB, 0xBF, 0x24];
const DANGER: Rgb = [0xFB, 0x71, 0x85];

fn map_og_err(err: OgCardError) -> SiteError {
    match err {
        OgCardError::ForbiddenToken { .. } => SiteError::SecurityViolation(err.to_string()),
        other => SiteError::InvalidInput(other.to_string()),
    }
}

fn render_card(
    bar: &str,
    title: &str,
    subtitle: &str,
    stages: &[(&str, &str, Rgb); 4],
) -> Result<Vec<u8>, SiteError> {
    let right_margin = (OG_WIDTH as i32) - 48;
    let mut c = Canvas::new(OG_WIDTH, OG_HEIGHT, BG);
    c.draw_grid(40, GRID);
    c.fill_rect(0, 0, OG_WIDTH as i32, 62, BAR);
    c.fill_rect(0, 60, OG_WIDTH as i32, 2, ACCENT);
    c.draw_text_checked(48, 22, bar, 2, 880, INK)
        .map_err(map_og_err)?;
    c.draw_text_checked(900, 22, "PRANGRI.DEV", 2, right_margin, ACCENT)
        .map_err(map_og_err)?;
    c.draw_text_checked(48, 130, title, 5, right_margin, INK)
        .map_err(map_og_err)?;
    c.draw_text_checked(48, 210, subtitle, 3, right_margin, MUTED)
        .map_err(map_og_err)?;

    for (idx, (eye, label, tone)) in stages.iter().enumerate() {
        let x = 48 + (idx as i32) * 284;
        c.fill_rect(x, 336, 248, 136, PANEL);
        c.stroke_rect(x, 336, 248, 136, 2, *tone);
        c.fill_rect(x, 350, 6, 108, *tone);
        c.draw_text_checked(x + 22, 366, eye, 2, x + 236, MUTED)
            .map_err(map_og_err)?;
        c.draw_text_checked(x + 22, 412, label, 3, x + 236, INK)
            .map_err(map_og_err)?;
        if idx < 3 {
            c.fill_rect(x + 252, 402, 28, 3, BORDER);
        }
    }
    c.fill_rect(0, 566, OG_WIDTH as i32, 2, OK);
    c.fill_rect(0, 568, OG_WIDTH as i32, 62, BAR);
    c.draw_text_checked(
        48,
        590,
        "PRANGRI // .SN 44-STATE GUI TOOLKIT",
        2,
        right_margin,
        MUTED,
    )
    .map_err(map_og_err)?;
    c.encode_png().map_err(map_og_err)
}

/// Writes deterministic `1200x630` OpenGraph PNG cards under `assets/og/`.
pub fn write_route_og_cards(out_dir: &Path) -> Result<(), SiteError> {
    let dir = out_dir.join("assets/og");
    let studio = render_card(
        "PRANGRI // LIVE SBC STUDIO",
        "PRANGRI .SN WASM STUDIO",
        "44 CVD STATES | C8 PLTE | RGB565 | DIFF",
        &[
            ("01 PALETTE", "22 THEMES", ACCENT),
            ("02 FORMAT", "C8 / 565", OK),
            ("03 CAPSULE", "RISK TIER", WARN),
            ("04 AUDIT", "APCA DIFF", DANGER),
        ],
    )?;
    write_atomic_nofollow(&dir.join("studio.png"), &studio)?;
    let proofs = render_card(
        "PRANGRI // VISUAL PROOFS",
        "DETERMINISTIC PROOFS",
        "BUILD-TIME FRAMEBUFFER PNGS AND G13 AUDIT",
        &[
            ("G13", "44 STATES", OK),
            ("PLTE", "INDEXED", ACCENT),
            ("CVD", "SAFE BANK", WARN),
            ("JS", "0 B ZERO", OK),
        ],
    )?;
    write_atomic_nofollow(&dir.join("proofs.png"), &proofs)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::og_card::validate_og_text;
    use std::fs;

    #[test]
    fn route_og_cards_are_deterministic_and_under_64k() {
        let a = std::env::temp_dir().join(format!("pn-og-a-{}", std::process::id()));
        let b = std::env::temp_dir().join(format!("pn-og-b-{}", std::process::id()));
        let _ = fs::remove_dir_all(&a);
        let _ = fs::remove_dir_all(&b);
        write_route_og_cards(&a).unwrap_or_else(|e| panic!("og a: {e}"));
        write_route_og_cards(&b).unwrap_or_else(|e| panic!("og b: {e}"));
        for name in ["studio.png", "proofs.png"] {
            let p1 = fs::read(a.join("assets/og").join(name)).unwrap_or_else(|e| panic!("{e}"));
            let p2 = fs::read(b.join("assets/og").join(name)).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(p1, p2);
            assert_eq!(&p1[..8], b"\x89PNG\r\n\x1a\n");
            assert!(p1.len() < 65_536, "{name} too large: {}", p1.len());
        }
        let _ = fs::remove_dir_all(&a);
        let _ = fs::remove_dir_all(&b);
    }

    #[test]
    fn og_text_transliterates_and_validates_glyphs_overflow_and_tokens() {
        let ok = validate_og_text("v0.0.1 · Pre—GA J K Q Z 7 9", None, 2)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ok, "v0.0.1 | Pre-GA J K Q Z 7 9");
        assert!(validate_og_text("BAD \u{2620} TEXT", None, 2).is_err());
        assert!(validate_og_text("PURE-RUST TOOLKIT", None, 2).is_err());
        assert!(validate_og_text("PN-SBC STUDIO", None, 2).is_err());
        assert!(validate_og_text("SRX-SN STUDIO", None, 2).is_err());
        let mut c = Canvas::new(OG_WIDTH, OG_HEIGHT, BG);
        assert!(
            c.draw_text_checked(48, 22, "OVERFLOW", 5, 100, INK)
                .is_err()
        );
    }

    #[test]
    fn register_a_social_kit_assets_exist_and_have_valid_signatures() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let avatar = fs::read(root.join("brand/social/avatar-mark-512.png"))
            .unwrap_or_else(|e| panic!("missing Register A avatar: {e}"));
        assert!(avatar.starts_with(b"\x89PNG\r\n\x1a\n"));
        let og = fs::read(root.join("brand/social/og-foundry-1200x630.jpg"))
            .unwrap_or_else(|e| panic!("missing Register A foundry OG: {e}"));
        assert!(og.starts_with(b"\xFF\xD8\xFF"));
    }

    #[cfg(unix)]
    #[test]
    fn route_og_cards_rejects_symlink_ancestor_output_dir() {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!("pn-og-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        let link = base.join("link");
        let _ = fs::create_dir_all(&real);
        let _ = symlink(&real, &link);

        assert!(write_route_og_cards(&link.join("nested")).is_err());
        assert!(!real.join("nested").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
