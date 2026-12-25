//! Deterministic pure-Rust `1200x630` OpenGraph PNG cards for `prangri.dev` routes.

use crate::core::edge::write_atomic_nofollow;
use crate::core::error::SiteError;
use crate::core::png::encode_rgb8;
use std::fs;
use std::path::Path;

pub const OG_WIDTH: u32 = 1200;
pub const OG_HEIGHT: u32 = 630;

// Sovereign Crest dark palette.
const BG: [u8; 3] = [0x05, 0x19, 0x25];
const BAR: [u8; 3] = [0x08, 0x24, 0x36];
const PANEL: [u8; 3] = [0x0B, 0x2D, 0x42];
const GRID: [u8; 3] = [0x0C, 0x28, 0x3B];
const BORDER: [u8; 3] = [0x1F, 0x52, 0x70];
const INK: [u8; 3] = [0xF0, 0xF9, 0xFF];
const MUTED: [u8; 3] = [0x93, 0xC5, 0xFD];
const ACCENT: [u8; 3] = [0x38, 0xBD, 0xF8];
const OK: [u8; 3] = [0x34, 0xD3, 0x99];
const WARN: [u8; 3] = [0xFB, 0xBF, 0x24];
const DANGER: [u8; 3] = [0xFB, 0x71, 0x85];

fn fill(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32, c: [u8; 3]) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(OG_WIDTH as i32);
    let y1 = (y + h).min(OG_HEIGHT as i32);
    for py in y0..y1 {
        let row = (py as usize) * (OG_WIDTH as usize) * 3;
        for px in x0..x1 {
            let i = row + (px as usize) * 3;
            buf[i..i + 3].copy_from_slice(&c);
        }
    }
}

fn stroke(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32, t: i32, c: [u8; 3]) {
    fill(buf, x, y, w, t, c);
    fill(buf, x, y + h - t, w, t, c);
    fill(buf, x, y, t, h, c);
    fill(buf, x + w - t, y, t, h, c);
}

const FORBIDDEN_OG_TOKENS: &[&str] = &["PURE-RUST", "PN-SBC", "SRX-SN"];

fn transliterate_og_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '·' => out.push('|'),
            '—' | '–' => out.push('-'),
            '…' => out.push_str("..."),
            '‘' | '’' => out.push('\''),
            '“' | '”' => out.push('"'),
            other => out.push(other),
        }
    }
    out
}

fn validate_og_text(raw: &str) -> Result<String, SiteError> {
    let text = transliterate_og_text(raw);
    let upper = text.to_ascii_uppercase();
    for forbidden in FORBIDDEN_OG_TOKENS {
        if upper.contains(forbidden) {
            return Err(SiteError::SecurityViolation(format!(
                "OG card text contains forbidden token '{forbidden}': '{raw}'."
            )));
        }
    }
    for ch in text.chars() {
        if !ch.is_ascii() || glyph(ch).is_none() {
            return Err(SiteError::InvalidInput(format!(
                "OG card text contains unsupported glyph '{ch}' in '{raw}'."
            )));
        }
    }
    Ok(text)
}

fn glyph(ch: char) -> Option<[u8; 7]> {
    let bits = match ch.to_ascii_uppercase() {
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x0E, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x1C],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        '/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        '|' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        _ => return None,
    };
    Some(bits)
}

fn draw_text(
    buf: &mut [u8],
    mut x: i32,
    y: i32,
    raw: &str,
    scale: i32,
    max_x: i32,
    c: [u8; 3],
) -> Result<(), SiteError> {
    let text = validate_og_text(raw)?;
    let width = (text.chars().count() as i32) * 6 * scale;
    if x + width > max_x {
        return Err(SiteError::InvalidInput(format!(
            "OG card text overflow: '{raw}' ends at x={} (limit {max_x}).",
            x + width
        )));
    }
    for ch in text.chars() {
        let Some(rows) = glyph(ch) else {
            return Err(SiteError::InvalidInput(format!(
                "OG card text contains unsupported glyph '{ch}' in '{raw}'."
            )));
        };
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (bits >> (4 - rx)) & 1 == 1 {
                    fill(
                        buf,
                        x + rx * scale,
                        y + (ry as i32) * scale,
                        scale,
                        scale,
                        c,
                    );
                }
            }
        }
        x += 6 * scale;
    }
    Ok(())
}

fn render_card(
    bar: &str,
    title: &str,
    subtitle: &str,
    stages: &[(&str, &str, [u8; 3]); 4],
) -> Result<Vec<u8>, SiteError> {
    let right_margin = (OG_WIDTH as i32) - 48;
    let mut rgb = vec![0u8; (OG_WIDTH as usize) * (OG_HEIGHT as usize) * 3];
    fill(&mut rgb, 0, 0, OG_WIDTH as i32, OG_HEIGHT as i32, BG);
    for gx in (0..OG_WIDTH as i32).step_by(40) {
        fill(&mut rgb, gx, 0, 1, OG_HEIGHT as i32, GRID);
    }
    for gy in (0..OG_HEIGHT as i32).step_by(40) {
        fill(&mut rgb, 0, gy, OG_WIDTH as i32, 1, GRID);
    }
    fill(&mut rgb, 0, 0, OG_WIDTH as i32, 62, BAR);
    fill(&mut rgb, 0, 60, OG_WIDTH as i32, 2, ACCENT);
    draw_text(&mut rgb, 48, 22, bar, 2, 880, INK)?;
    draw_text(&mut rgb, 900, 22, "PRANGRI.DEV", 2, right_margin, ACCENT)?;
    draw_text(&mut rgb, 48, 130, title, 5, right_margin, INK)?;
    draw_text(&mut rgb, 48, 210, subtitle, 3, right_margin, MUTED)?;

    for (idx, (eye, label, tone)) in stages.iter().enumerate() {
        let x = 48 + (idx as i32) * 284;
        fill(&mut rgb, x, 336, 248, 136, PANEL);
        stroke(&mut rgb, x, 336, 248, 136, 2, *tone);
        fill(&mut rgb, x, 350, 6, 108, *tone);
        draw_text(&mut rgb, x + 22, 366, eye, 2, x + 236, MUTED)?;
        draw_text(&mut rgb, x + 22, 412, label, 3, x + 236, INK)?;
        if idx < 3 {
            fill(&mut rgb, x + 252, 402, 28, 3, BORDER);
        }
    }
    fill(&mut rgb, 0, 566, OG_WIDTH as i32, 2, OK);
    fill(&mut rgb, 0, 568, OG_WIDTH as i32, 62, BAR);
    draw_text(
        &mut rgb,
        48,
        590,
        "PRANGRI // .SN 44-STATE GUI TOOLKIT",
        2,
        right_margin,
        MUTED,
    )?;
    encode_rgb8(OG_WIDTH, OG_HEIGHT, &rgb)
}

/// Writes deterministic `1200x630` OpenGraph PNG cards under `assets/og/`.
pub fn write_route_og_cards(out_dir: &Path) -> Result<(), SiteError> {
    let dir = out_dir.join("assets/og");
    fs::create_dir_all(&dir)?;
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
        let ok = validate_og_text("v0.0.1 · Pre—GA J K Q Z 7 9").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ok, "v0.0.1 | Pre-GA J K Q Z 7 9");
        assert!(validate_og_text("BAD \u{2620} TEXT").is_err());
        assert!(validate_og_text("PURE-RUST TOOLKIT").is_err());
        assert!(validate_og_text("PN-SBC STUDIO").is_err());
        assert!(validate_og_text("SRX-SN STUDIO").is_err());
        let mut rgb = vec![0u8; (OG_WIDTH as usize) * (OG_HEIGHT as usize) * 3];
        assert!(draw_text(&mut rgb, 48, 22, "OVERFLOW", 5, 100, INK).is_err());
    }
}
