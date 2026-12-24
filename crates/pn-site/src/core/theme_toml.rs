use crate::core::error::SiteError;
use std::collections::BTreeMap;

/// Deterministic 256-entry sRGB-to-linear lookup table (zero `f64::powf` libm drift).
const SRGB_LINEAR_LUT: [f64; 256] = build_srgb_lut();

const fn build_srgb_lut() -> [f64; 256] {
    let mut lut = [0.0f64; 256];
    let mut i = 0usize;
    while i < 256 {
        let s = (i as f64) / 255.0;
        // Exact IEC 61966-2-1 linearization approximated with deterministic const polynomial
        // for > 0.04045 so builds stay bit-identical across macOS libSystem and Linux glibc.
        let lin = if s <= 0.04045 {
            s / 12.92
        } else {
            let x = (s + 0.055) / 1.055;
            // x^2.4 = x^2 * x^0.4 using 6-iteration Newton-free fixed ln/exp series
            pow_2_4_const(x)
        };
        lut[i] = lin;
        i += 1;
    }
    lut
}

const fn pow_2_4_const(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    // Natural log via atanh series: ln(x) = 2 * sum_{k=0}^{N} t^(2k+1)/(2k+1), t = (x-1)/(x+1).
    let t = (x - 1.0) / (x + 1.0);
    let t2 = t * t;
    let mut term = t;
    let mut ln_x = 0.0;
    let mut k = 0usize;
    while k < 32 {
        ln_x += term / ((2 * k + 1) as f64);
        term *= t2;
        k += 1;
    }
    ln_x *= 2.0;

    // exp(2.4 * ln_x) via Taylor series.
    let y = 2.4 * ln_x;
    let mut sum = 1.0;
    let mut p = 1.0;
    let mut n = 1usize;
    while n < 40 {
        p *= y / (n as f64);
        sum += p;
        n += 1;
    }
    sum
}

pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let raw = hex.trim().strip_prefix('#')?;
    if raw.len() != 6 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&raw[0..2], 16).ok()?;
    let g = u8::from_str_radix(&raw[2..4], 16).ok()?;
    let b = u8::from_str_radix(&raw[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn relative_luminance_rgb(r: u8, g: u8, b: u8) -> f64 {
    0.2126 * SRGB_LINEAR_LUT[r as usize]
        + 0.7152 * SRGB_LINEAR_LUT[g as usize]
        + 0.0722 * SRGB_LINEAR_LUT[b as usize]
}

pub fn contrast_ratio_hex(a: &str, b: &str) -> Option<f64> {
    let (ar, ag, ab) = parse_hex_rgb(a)?;
    let (br, bg, bb) = parse_hex_rgb(b)?;
    let la = relative_luminance_rgb(ar, ag, ab);
    let lb = relative_luminance_rgb(br, bg, bb);
    let hi = if la > lb { la } else { lb };
    let lo = if la > lb { lb } else { la };
    Some((hi + 0.05) / (lo + 0.05))
}

#[derive(Debug, Clone, Default)]
pub struct ParsedTheme {
    pub polarity: String,
    pub contrast_floor: f64,
    pub graphics_floor: f64,
    pub focus_ring_floor: f64,
    pub chrome: BTreeMap<String, String>,
    pub diff: BTreeMap<String, String>,
    pub ansi: BTreeMap<String, String>,
    pub syntax: BTreeMap<String, String>,
    pub cvd_overlay: BTreeMap<String, String>,
}

/// Zero-dependency parser for strict flat TOML v2 theme files (`brand/themes/*.toml`).
pub fn parse_theme_toml(input: &str) -> Result<BTreeMap<String, ParsedTheme>, SiteError> {
    let mut themes: BTreeMap<String, ParsedTheme> = BTreeMap::new();
    let mut current_section = String::new();

    for (line_no, raw_line) in input.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            current_section = sec.trim().to_owned();
            continue;
        }
        let Some((key_raw, val_raw)) = line.split_once('=') else {
            return Err(SiteError::InvalidInput(format!(
                "theme TOML line {}: expected key = value",
                line_no + 1
            )));
        };
        let key = key_raw.trim().to_owned();
        let val = val_raw.trim().trim_matches('"').to_owned();

        if let Some(slug) = current_section.strip_prefix("cvd_overlay.") {
            themes
                .entry(slug.to_owned())
                .or_default()
                .cvd_overlay
                .insert(key, val);
            continue;
        }
        if let Some(rest) = current_section.strip_prefix("themes.") {
            if let Some((slug, group)) = rest.split_once('.') {
                let entry = themes.entry(slug.to_owned()).or_default();
                match group {
                    "chrome" => {
                        entry.chrome.insert(key, val);
                    }
                    "diff" => {
                        entry.diff.insert(key, val);
                    }
                    "ansi" => {
                        entry.ansi.insert(key, val);
                    }
                    "syntax" => {
                        entry.syntax.insert(key, val);
                    }
                    _ => {}
                }
            } else {
                let entry = themes.entry(rest.to_owned()).or_default();
                match key.as_str() {
                    "polarity" => entry.polarity = val,
                    "contrast_floor" => entry.contrast_floor = val.parse().unwrap_or(4.5),
                    "graphics_floor" => entry.graphics_floor = val.parse().unwrap_or(3.0),
                    "focus_ring_floor" => entry.focus_ring_floor = val.parse().unwrap_or(3.0),
                    _ => {}
                }
            }
        }
    }

    if themes.is_empty() {
        return Err(SiteError::InvalidInput(
            "No [themes.*] entries found in theme TOML".to_owned(),
        ));
    }
    Ok(themes)
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (i, ch) in line.char_indices() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..i];
        }
    }
    line
}

#[cfg(test)]
mod hex_utf8_tests {
    use super::parse_hex_rgb;

    #[test]
    fn parse_hex_rgb_rejects_non_ascii_without_utf8_panic() {
        assert_eq!(parse_hex_rgb("#\u{1f600}aa"), None);
        assert_eq!(parse_hex_rgb("#\u{00e9}\u{00e9}\u{00e9}"), None);
        assert_eq!(parse_hex_rgb("#0f172a"), Some((0x0f, 0x17, 0x2a)));
    }
}
