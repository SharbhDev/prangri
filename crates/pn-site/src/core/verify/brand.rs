//! Theme token and brand parity checks.

use super::*;

pub(super) fn parse_hex_argb(hex: &str) -> Option<u32> {
    let (r, g, b) = crate::core::theme_toml::parse_hex_rgb(hex)?;
    Some(0xFF00_0000 | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
}

pub(super) fn check_theme_color(
    slug: &str,
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected_argb: u32,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml missing {slug}.{section}.{key}."
        )));
    };
    let Some(got) = parse_hex_argb(raw) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml invalid hex {slug}.{section}.{key}: '{raw}'."
        )));
    };
    if got != expected_argb {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme drift for {slug}.{section}.{key}: toml={raw} (0x{got:08X}), const=0x{expected_argb:08X}."
        )));
    }
    Ok(())
}

pub(super) fn check_theme_alpha_bps(
    slug: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected_bps: u16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml missing {slug}.chrome.{key}."
        )));
    };
    let val = raw.parse::<f64>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml invalid alpha {slug}.chrome.{key}: '{raw}'."
        ))
    })?;
    if !val.is_finite() || !(0.0..=1.0).contains(&val) {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml out-of-range alpha {slug}.chrome.{key}: '{raw}'."
        )));
    }
    let got_bps = (val * 10_000.0).round() as u16;
    if got_bps != expected_bps {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme drift for {slug}.chrome.{key}: toml={got_bps} bps, const={expected_bps} bps."
        )));
    }
    Ok(())
}

pub(super) fn verify_theme_tokens_struct(
    slug: &str,
    parsed: &crate::core::theme_toml::ParsedTheme,
    tokens: &pn_core::theme::ThemeTokens,
) -> Result<usize, SiteError> {
    let expected_pol = match tokens.polarity {
        pn_core::theme::ThemePolarity::Dark => "dark",
        pn_core::theme::ThemePolarity::Light => "light",
    };
    if parsed.polarity != expected_pol {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme polarity drift for {slug}: toml='{}', const='{expected_pol}'.",
            parsed.polarity
        )));
    }
    let colors = [
        ("bg_canvas", tokens.bg_canvas),
        ("bg_recessed", tokens.bg_recessed),
        ("bg_elevated", tokens.bg_elevated),
        ("bg_overlay", tokens.bg_overlay),
        ("bg_hover", tokens.bg_hover),
        ("bg_active", tokens.bg_active),
        ("bg_selection", tokens.bg_selection),
        ("fg_primary", tokens.fg_primary),
        ("fg_secondary", tokens.fg_secondary),
        ("fg_muted", tokens.fg_muted),
        ("fg_inverse", tokens.fg_inverse),
        ("fg_disabled", tokens.fg_disabled),
        ("border_subtle", tokens.border_subtle),
        ("border_default", tokens.border_default),
        ("border_strong", tokens.border_strong),
        ("focus_ring", tokens.focus_ring),
        ("focus_ring_outer", tokens.focus_ring_outer),
        ("accent_primary", tokens.accent_primary),
        ("accent_hover", tokens.accent_hover),
        ("accent_active", tokens.accent_active),
        ("accent_on_primary", tokens.accent_on_primary),
        ("status_pass", tokens.status_pass),
        ("status_warn", tokens.status_warn),
        ("status_fail", tokens.status_fail),
        ("status_info", tokens.status_info),
    ];
    for (k, exp) in colors {
        check_theme_color(slug, "chrome", &parsed.chrome, k, exp)?;
    }
    let alphas = [
        ("bg_hover_alpha", tokens.bg_hover_alpha_bps),
        ("bg_active_alpha", tokens.bg_active_alpha_bps),
        ("bg_selection_alpha", tokens.bg_selection_alpha_bps),
    ];
    for (k, exp) in alphas {
        check_theme_alpha_bps(slug, &parsed.chrome, k, exp)?;
    }
    let cvd = [
        ("status_pass", tokens.cvd_status_pass),
        ("status_warn", tokens.cvd_status_warn),
        ("status_fail", tokens.cvd_status_fail),
        ("status_info", tokens.cvd_status_info),
    ];
    for (k, exp) in cvd {
        check_theme_color(slug, "cvd_overlay", &parsed.cvd_overlay, k, exp)?;
    }
    Ok(1 + colors.len() + alphas.len() + cvd.len())
}

pub(super) fn check_metric_u16(
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected: u16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml missing [{section}].{key}."
        )));
    };
    let got = raw.parse::<u16>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/tokens.toml invalid u16 [{section}].{key}: '{raw}'."
        ))
    })?;
    if got != expected {
        return Err(SiteError::InvalidInput(format!(
            "PRANGRI_METRICS drift for [{section}].{key}: toml={got}, const={expected}."
        )));
    }
    Ok(())
}

pub(super) fn check_metric_i16(
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected: i16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml missing [{section}].{key}."
        )));
    };
    let got = raw.parse::<i16>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/tokens.toml invalid i16 [{section}].{key}: '{raw}'."
        ))
    })?;
    if got != expected {
        return Err(SiteError::InvalidInput(format!(
            "PRANGRI_METRICS drift for [{section}].{key}: toml={got}, const={expected}."
        )));
    }
    Ok(())
}

pub fn verify_brand_token_parity(
    repo_root: &Path,
    themes: &std::collections::BTreeMap<String, crate::core::theme_toml::ParsedTheme>,
) -> Result<(), SiteError> {
    let tokens_path = repo_root.join("brand/tokens.toml");
    let raw = read_verify_utf8_capped(&tokens_path, MAX_VERIFY_TEXT_BYTES).map_err(|_| {
        SiteError::InvalidInput("Missing canonical brand/tokens.toml manifest.".to_owned())
    })?;

    let mut current_section = String::new();
    let mut typo_scale = std::collections::BTreeMap::new();
    let mut radii = std::collections::BTreeMap::new();
    let mut borders = std::collections::BTreeMap::new();
    let mut elevation = std::collections::BTreeMap::new();
    let mut checked = 0usize;
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(sec) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            current_section = sec.trim().to_owned();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim().trim_matches('"');
        match current_section.as_str() {
            "anchors.prangri-dark" | "anchors.prangri-light" => {
                let theme_key = if current_section == "anchors.prangri-dark" {
                    "prangri-dark"
                } else {
                    "prangri-light"
                };
                let expected = themes
                    .get(theme_key)
                    .and_then(|th| th.chrome.get(key))
                    .map(String::as_str);
                match expected {
                    Some(exp) if exp.eq_ignore_ascii_case(val) => {
                        checked += 1;
                    }
                    Some(exp) => {
                        return Err(SiteError::InvalidInput(format!(
                            "brand/tokens.toml drift for {theme_key}.{key}: got '{val}', expected '{exp}' (brand/themes/prangri.toml)."
                        )));
                    }
                    None => {
                        return Err(SiteError::InvalidInput(format!(
                            "brand/tokens.toml references unknown key {theme_key}.{key}."
                        )));
                    }
                }
            }
            "typography.scale" => {
                typo_scale.insert(key.to_owned(), val.to_owned());
            }
            "radii" => {
                radii.insert(key.to_owned(), val.to_owned());
            }
            "borders" => {
                borders.insert(key.to_owned(), val.to_owned());
            }
            "elevation" => {
                elevation.insert(key.to_owned(), val.to_owned());
            }
            _ => {}
        }
    }

    let dark_parsed = themes.get("prangri-dark").ok_or_else(|| {
        SiteError::InvalidInput("brand/themes/prangri.toml missing prangri-dark.".to_owned())
    })?;
    let light_parsed = themes.get("prangri-light").ok_or_else(|| {
        SiteError::InvalidInput("brand/themes/prangri.toml missing prangri-light.".to_owned())
    })?;
    checked +=
        verify_theme_tokens_struct("prangri-dark", dark_parsed, &pn_core::theme::PRANGRI_DARK)?;
    checked += verify_theme_tokens_struct(
        "prangri-light",
        light_parsed,
        &pn_core::theme::PRANGRI_LIGHT,
    )?;

    let m = pn_core::theme::PRANGRI_METRICS;
    for (k, exp) in [
        ("display_px", m.display_px),
        ("line_height_display_px", m.line_height_display_px),
        ("title_px", m.title_px),
        ("line_height_title_px", m.line_height_title_px),
        ("heading_px", m.heading_px),
        ("line_height_heading_px", m.line_height_heading_px),
        ("body_px", m.body_px),
        ("line_height_body_px", m.line_height_body_px),
        ("caption_px", m.caption_px),
        ("line_height_caption_px", m.line_height_caption_px),
        ("code_px", m.code_px),
        ("line_height_code_px", m.line_height_code_px),
    ] {
        check_metric_u16("typography.scale", &typo_scale, k, exp)?;
        checked += 1;
    }
    for (k, exp) in [
        ("none_px", m.radius_none_px),
        ("sm_px", m.radius_sm_px),
        ("md_px", m.radius_md_px),
        ("lg_px", m.radius_lg_px),
        ("pill_px", m.radius_pill_px),
    ] {
        check_metric_u16("radii", &radii, k, exp)?;
        checked += 1;
    }
    for (k, exp) in [
        ("hairline_px", m.border_hairline_px),
        ("default_px", m.border_default_px),
        ("focus_px", m.border_focus_px),
    ] {
        check_metric_u16("borders", &borders, k, exp)?;
        checked += 1;
    }
    for (lvl, spec) in m.elevation.iter().enumerate() {
        check_metric_i16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_offset_y_px"),
            spec.offset_y_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_spread_px"),
            spec.spread_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_blur_px"),
            spec.blur_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_alpha_bps"),
            spec.alpha_bps,
        )?;
        checked += 4;
    }

    if checked < 118 {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml parity check verified only {checked} tokens; expected at least 118."
        )));
    }
    Ok(())
}
