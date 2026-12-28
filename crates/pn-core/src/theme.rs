//! Pure-Rust default design system tokens, anti-spoofing floors, and contrast audits.

use core::fmt;

/// Theme polarity matching `brand/themes/prangri.toml`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePolarity {
    Dark = 0,
    Light = 1,
}

/// Trust classification governing anti-spoofing sealing on untrusted themes.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeTrustTier {
    Builtin = 0,
    Untrusted = 1,
}

/// Validation failure returned by [`DesignSystem::try_from_tokens`] and [`DesignSystem::try_apply_tokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeValidationError {
    ContrastBelowFloor,
    CvdDeltaBelowFloor,
    AntiSpoofRejected,
}

impl fmt::Display for ThemeValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContrastBelowFloor => f.write_str("theme contrast ratio below required floor"),
            Self::CvdDeltaBelowFloor => f.write_str("theme CVD status separation below 0.12 OKLab"),
            Self::AntiSpoofRejected => f.write_str("untrusted theme violated anti-spoofing floor"),
        }
    }
}

impl core::error::Error for ThemeValidationError {}

/// Elevation shadow tier specification from `brand/tokens.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevationSpec {
    pub offset_y_px: i16,
    pub spread_px: u16,
    pub blur_px: u16,
    pub alpha_bps: u16,
}

/// Typography, radius, border, and elevation scale metrics from `brand/tokens.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignMetrics {
    pub display_px: u16,
    pub line_height_display_px: u16,
    pub title_px: u16,
    pub line_height_title_px: u16,
    pub heading_px: u16,
    pub line_height_heading_px: u16,
    pub body_px: u16,
    pub line_height_body_px: u16,
    pub caption_px: u16,
    pub line_height_caption_px: u16,
    pub code_px: u16,
    pub line_height_code_px: u16,
    pub radius_none_px: u16,
    pub radius_sm_px: u16,
    pub radius_md_px: u16,
    pub radius_lg_px: u16,
    pub radius_pill_px: u16,
    pub border_hairline_px: u16,
    pub border_default_px: u16,
    pub border_focus_px: u16,
    pub elevation: [ElevationSpec; 4],
}

/// Semantic color and accessibility flags for one runtime theme (`0xFFRRGGBB` sRGB values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeTokens {
    pub polarity: ThemePolarity,
    pub bg_canvas: u32,
    pub bg_recessed: u32,
    pub bg_elevated: u32,
    pub bg_overlay: u32,
    pub bg_hover: u32,
    pub bg_hover_alpha_bps: u16,
    pub bg_active: u32,
    pub bg_active_alpha_bps: u16,
    pub bg_selection: u32,
    pub bg_selection_alpha_bps: u16,
    pub fg_primary: u32,
    pub fg_secondary: u32,
    pub fg_muted: u32,
    pub fg_inverse: u32,
    pub fg_disabled: u32,
    pub border_subtle: u32,
    pub border_default: u32,
    pub border_strong: u32,
    pub focus_ring: u32,
    pub focus_ring_outer: u32,
    pub accent_primary: u32,
    pub accent_hover: u32,
    pub accent_active: u32,
    pub accent_on_primary: u32,
    pub status_pass: u32,
    pub status_warn: u32,
    pub status_fail: u32,
    pub status_info: u32,
    pub cvd_status_pass: u32,
    pub cvd_status_warn: u32,
    pub cvd_status_fail: u32,
    pub cvd_status_info: u32,
    pub reduced_motion: bool,
    pub cvd_safe: bool,
}

/// Minimum contrast and color-vision-deficiency metrics computed during theme admission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeContrastDiagnostic {
    pub min_wcag_text: f64,
    pub min_wcag_ui: f64,
    pub min_apca_lc: f64,
    pub min_cvd_delta_e_ok: f64,
}

/// Validated runtime theme pairing semantic colors, layout metrics, and trust tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignSystem {
    pub tokens: ThemeTokens,
    pub metrics: DesignMetrics,
    pub trust: ThemeTrustTier,
}

/// Canonical `prangri-dark` tokens matching `brand/themes/prangri.toml`.
pub const PRANGRI_DARK: ThemeTokens = ThemeTokens {
    polarity: ThemePolarity::Dark,
    bg_canvas: 0xFF05_1925,
    bg_recessed: 0xFF03_0F17,
    bg_elevated: 0xFF0B_2435,
    bg_overlay: 0xFF12_3247,
    bg_hover: 0xFF1B_445E,
    bg_hover_alpha_bps: 3_500,
    bg_active: 0xFF23_5777,
    bg_active_alpha_bps: 5_000,
    bg_selection: 0xFF16_4E63,
    bg_selection_alpha_bps: 4_500,
    fg_primary: 0xFFEB_F3F9,
    fg_secondary: 0xFFCB_D6DE,
    fg_muted: 0xFF9E_ADB7,
    fg_inverse: 0xFF05_1925,
    fg_disabled: 0xFF6A_767F,
    border_subtle: 0xFF68_777F,
    border_default: 0xFF6C_7F8A,
    border_strong: 0xFF8F_A4B2,
    focus_ring: 0xFFFD_E68A,
    focus_ring_outer: 0xFF05_1925,
    accent_primary: 0xFFED_9C0A,
    accent_hover: 0xFFF6_B32E,
    accent_active: 0xFFD6_8908,
    accent_on_primary: 0xFF05_1925,
    status_pass: 0xFF4A_DE80,
    status_warn: 0xFFED_9C0A,
    status_fail: 0xFFED_537C,
    status_info: 0xFF38_BDF8,
    cvd_status_pass: 0xFF38_E8FF,
    cvd_status_warn: 0xFFFE_F08A,
    cvd_status_fail: 0xFFFB_7185,
    cvd_status_info: 0xFFA7_8BFA,
    reduced_motion: false,
    cvd_safe: false,
};

/// Canonical `prangri-light` tokens matching `brand/themes/prangri.toml`.
pub const PRANGRI_LIGHT: ThemeTokens = ThemeTokens {
    polarity: ThemePolarity::Light,
    bg_canvas: 0xFFE4_F4FF,
    bg_recessed: 0xFFD5_ECFC,
    bg_elevated: 0xFFC9_E3F5,
    bg_overlay: 0xFFB8_D7ED,
    bg_hover: 0xFFA2_C9E5,
    bg_hover_alpha_bps: 3_500,
    bg_active: 0xFF8B_BCE0,
    bg_active_alpha_bps: 5_000,
    bg_selection: 0xFFBA_E6FD,
    bg_selection_alpha_bps: 4_500,
    fg_primary: 0xFF0D_171E,
    fg_secondary: 0xFF25_2F37,
    fg_muted: 0xFF47_555D,
    fg_inverse: 0xFFE4_F4FF,
    fg_disabled: 0xFF5F_6B73,
    border_subtle: 0xFF5F_6B73,
    border_default: 0xFF4B_5961,
    border_strong: 0xFF31_3F47,
    focus_ring: 0xFF07_5985,
    focus_ring_outer: 0xFFE4_F4FF,
    accent_primary: 0xFF7F_5600,
    accent_hover: 0xFF69_4600,
    accent_active: 0xFF54_3800,
    accent_on_primary: 0xFFFF_FFFF,
    status_pass: 0xFF14_532D,
    status_warn: 0xFF7F_5600,
    status_fail: 0xFF98_0447,
    status_info: 0xFF07_5985,
    cvd_status_pass: 0xFF03_69A1,
    cvd_status_warn: 0xFF92_5E00,
    cvd_status_fail: 0xFF88_1337,
    cvd_status_info: 0xFF3B_0764,
    reduced_motion: false,
    cvd_safe: false,
};

/// Canonical scale metrics matching `brand/tokens.toml`.
pub const PRANGRI_METRICS: DesignMetrics = DesignMetrics {
    display_px: 28,
    line_height_display_px: 36,
    title_px: 20,
    line_height_title_px: 28,
    heading_px: 16,
    line_height_heading_px: 24,
    body_px: 14,
    line_height_body_px: 20,
    caption_px: 12,
    line_height_caption_px: 16,
    code_px: 13,
    line_height_code_px: 20,
    radius_none_px: 0,
    radius_sm_px: 4,
    radius_md_px: 8,
    radius_lg_px: 12,
    radius_pill_px: 9999,
    border_hairline_px: 1,
    border_default_px: 1,
    border_focus_px: 2,
    elevation: [
        ElevationSpec {
            offset_y_px: 0,
            spread_px: 0,
            blur_px: 0,
            alpha_bps: 0,
        },
        ElevationSpec {
            offset_y_px: 2,
            spread_px: 0,
            blur_px: 6,
            alpha_bps: 1_800,
        },
        ElevationSpec {
            offset_y_px: 6,
            spread_px: 0,
            blur_px: 14,
            alpha_bps: 2_800,
        },
        ElevationSpec {
            offset_y_px: 12,
            spread_px: 2,
            blur_px: 24,
            alpha_bps: 3_800,
        },
    ],
};

/// Minimum WCAG 2.1 contrast floor for standard body text.
const WCAG_TEXT_FLOOR: f64 = 4.5;
/// Minimum WCAG 2.1 contrast floor for UI graphics, borders, and focus rings.
const WCAG_UI_FLOOR: f64 = 3.0;
/// Minimum APCA-W3 `|Lc|` floor for primary and secondary text.
const APCA_PRIMARY_FLOOR: f64 = 60.0;
/// Minimum APCA-W3 `|Lc|` floor for muted text.
const APCA_MUTED_FLOOR: f64 = 45.0;
/// Minimum OKLab Euclidean separation under Machado (2009) `s = 1.0` simulation.
const MIN_CVD_DELTA_E_OK: f64 = 0.12;

/// Deterministic 256-entry sRGB-to-linear lookup table (zero `f64::powf` libm drift).
const SRGB_LINEAR_LUT: [f64; 256] = build_srgb_lut();

const fn build_srgb_lut() -> [f64; 256] {
    let mut lut = [0.0f64; 256];
    let mut i = 0usize;
    while i < 256 {
        let s = (i as f64) / 255.0;
        let lin = if s <= 0.04045 {
            s / 12.92
        } else {
            pow_2_4_const((s + 0.055) / 1.055)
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

const APCA_MAIN_TRC: f64 = 2.4;
const APCA_S_RCO: f64 = 0.2126729;
const APCA_S_GCO: f64 = 0.7151522;
const APCA_S_BCO: f64 = 0.0721750;
const APCA_BLK_THRS: f64 = 0.022;
const APCA_BLK_CLMP: f64 = 1.414;
const APCA_DELTA_Y_MIN: f64 = 0.0005;
const APCA_NORM_BG: f64 = 0.56;
const APCA_NORM_TXT: f64 = 0.57;
const APCA_REV_BG: f64 = 0.65;
const APCA_REV_TXT: f64 = 0.62;
const APCA_SCALE_BOW: f64 = 1.14;
const APCA_SCALE_WOB: f64 = 1.14;
const APCA_LO_BOW_OFFSET: f64 = 0.027;
const APCA_LO_WOB_OFFSET: f64 = 0.027;
const APCA_LO_CLIP: f64 = 0.1;

/// Machado (2009) severity `1.0` linear-RGB simulation matrices.
pub(crate) const MACHADO_PROTAN: [[f64; 3]; 3] = [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
];
pub(crate) const MACHADO_DEUTAN: [[f64; 3]; 3] = [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.011820, 0.042940, 0.968881],
];
pub(crate) const MACHADO_TRITAN: [[f64; 3]; 3] = [
    [1.255528, -0.076749, -0.178779],
    [-0.078411, 0.930809, 0.147602],
    [0.004733, 0.691367, 0.303900],
];

const fn argb_rgb(argb: u32) -> (u8, u8, u8) {
    (
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
    )
}

/// Pre-composites `fg_argb` over `bg_argb` in integer sRGB using basis points (`0..=10_000`).
#[must_use]
pub const fn composite_srgb_bps(fg_argb: u32, bg_argb: u32, alpha_bps: u16) -> u32 {
    let bps = if alpha_bps > 10_000 {
        10_000u32
    } else {
        alpha_bps as u32
    };
    let inv = 10_000u32 - bps;
    let (fr, fg, fb) = argb_rgb(fg_argb);
    let (br, bg, bb) = argb_rgb(bg_argb);
    let r = (fr as u32 * bps + br as u32 * inv + 5_000) / 10_000;
    let g = (fg as u32 * bps + bg as u32 * inv + 5_000) / 10_000;
    let b = (fb as u32 * bps + bb as u32 * inv + 5_000) / 10_000;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

fn relative_luminance(argb: u32) -> f64 {
    let (r, g, b) = argb_rgb(argb);
    0.2126 * SRGB_LINEAR_LUT[r as usize]
        + 0.7152 * SRGB_LINEAR_LUT[g as usize]
        + 0.0722 * SRGB_LINEAR_LUT[b as usize]
}

fn wcag_contrast(fg_argb: u32, bg_argb: u32) -> f64 {
    let la = relative_luminance(fg_argb);
    let lb = relative_luminance(bg_argb);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn apca_luminance(argb: u32) -> f64 {
    let (r, g, b) = argb_rgb(argb);
    let y = APCA_S_RCO * (f64::from(r) / 255.0).powf(APCA_MAIN_TRC)
        + APCA_S_GCO * (f64::from(g) / 255.0).powf(APCA_MAIN_TRC)
        + APCA_S_BCO * (f64::from(b) / 255.0).powf(APCA_MAIN_TRC);
    if y > APCA_BLK_THRS {
        y
    } else {
        y + (APCA_BLK_THRS - y).powf(APCA_BLK_CLMP)
    }
}

pub(crate) fn apca_lc_abs(text_argb: u32, bg_argb: u32) -> f64 {
    let y_txt = apca_luminance(text_argb);
    let y_bg = apca_luminance(bg_argb);
    if (y_bg - y_txt).abs() < APCA_DELTA_Y_MIN {
        return 0.0;
    }
    let lc = if y_bg > y_txt {
        let sapc = (y_bg.powf(APCA_NORM_BG) - y_txt.powf(APCA_NORM_TXT)) * APCA_SCALE_BOW;
        if sapc < APCA_LO_CLIP {
            0.0
        } else {
            (sapc - APCA_LO_BOW_OFFSET) * 100.0
        }
    } else {
        let sapc = (y_bg.powf(APCA_REV_BG) - y_txt.powf(APCA_REV_TXT)) * APCA_SCALE_WOB;
        if sapc > -APCA_LO_CLIP {
            0.0
        } else {
            (sapc + APCA_LO_WOB_OFFSET) * 100.0
        }
    };
    lc.abs()
}

fn linear_to_oklab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let l = 0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b;
    let m = 0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b;
    let s = 0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    let ok_l = 0.210_454_255_3 * l_ + 0.793_617_785_0 * m_ - 0.004_072_046_8 * s_;
    let ok_a = 1.977_998_495_1 * l_ - 2.428_592_205_0 * m_ + 0.450_593_709_9 * s_;
    let ok_b = 0.025_904_037_1 * l_ + 0.782_771_766_2 * m_ - 0.808_675_766_0 * s_;
    (ok_l, ok_a, ok_b)
}

pub(crate) fn simulate_machado_oklab(argb: u32, mat: &[[f64; 3]; 3]) -> (f64, f64, f64) {
    let (r8, g8, b8) = argb_rgb(argb);
    let r = SRGB_LINEAR_LUT[r8 as usize];
    let g = SRGB_LINEAR_LUT[g8 as usize];
    let b = SRGB_LINEAR_LUT[b8 as usize];
    let sr = (mat[0][0] * r + mat[0][1] * g + mat[0][2] * b).clamp(0.0, 1.0);
    let sg = (mat[1][0] * r + mat[1][1] * g + mat[1][2] * b).clamp(0.0, 1.0);
    let sb = (mat[2][0] * r + mat[2][1] * g + mat[2][2] * b).clamp(0.0, 1.0);
    linear_to_oklab(sr, sg, sb)
}

pub(crate) fn oklab_delta_e(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    let dl = a.0 - b.0;
    let da = a.1 - b.1;
    let db = a.2 - b.2;
    (dl * dl + da * da + db * db).sqrt()
}

fn all_theme_colors_opaque(tokens: &ThemeTokens) -> bool {
    [
        tokens.bg_canvas,
        tokens.bg_recessed,
        tokens.bg_elevated,
        tokens.bg_overlay,
        tokens.bg_hover,
        tokens.bg_active,
        tokens.bg_selection,
        tokens.fg_primary,
        tokens.fg_secondary,
        tokens.fg_muted,
        tokens.fg_inverse,
        tokens.fg_disabled,
        tokens.border_subtle,
        tokens.border_default,
        tokens.border_strong,
        tokens.focus_ring,
        tokens.focus_ring_outer,
        tokens.accent_primary,
        tokens.accent_hover,
        tokens.accent_active,
        tokens.accent_on_primary,
        tokens.status_pass,
        tokens.status_warn,
        tokens.status_fail,
        tokens.status_info,
        tokens.cvd_status_pass,
        tokens.cvd_status_warn,
        tokens.cvd_status_fail,
        tokens.cvd_status_info,
    ]
    .into_iter()
    .all(|argb| (argb >> 24) == 0xFF)
}

fn check_anti_spoof(
    tokens: &ThemeTokens,
    metrics: &DesignMetrics,
    trust: ThemeTrustTier,
) -> Result<(), ThemeValidationError> {
    if !all_theme_colors_opaque(tokens) {
        return Err(ThemeValidationError::AntiSpoofRejected);
    }
    if trust != ThemeTrustTier::Untrusted {
        return Ok(());
    }
    let baseline = match tokens.polarity {
        ThemePolarity::Dark => &PRANGRI_DARK,
        ThemePolarity::Light => &PRANGRI_LIGHT,
    };
    if tokens.focus_ring != baseline.focus_ring
        || tokens.focus_ring_outer != baseline.focus_ring_outer
        || tokens.reduced_motion != baseline.reduced_motion
        || tokens.cvd_safe != baseline.cvd_safe
    {
        return Err(ThemeValidationError::AntiSpoofRejected);
    }
    let alpha_bps_ok = tokens.bg_hover_alpha_bps <= 10_000
        && tokens.bg_active_alpha_bps <= 10_000
        && tokens.bg_selection_alpha_bps <= 10_000;
    let line_heights_ok = metrics.line_height_display_px >= metrics.display_px
        && metrics.line_height_title_px >= metrics.title_px
        && metrics.line_height_heading_px >= metrics.heading_px
        && metrics.line_height_body_px >= metrics.body_px
        && metrics.line_height_caption_px >= metrics.caption_px
        && metrics.line_height_code_px >= metrics.code_px;
    let elevation_ok = metrics
        .elevation
        .iter()
        .all(|e| e.blur_px <= 48 && e.spread_px <= 16 && e.alpha_bps <= 10_000);
    if !alpha_bps_ok
        || metrics.border_focus_px < 2
        || metrics.body_px < 12
        || !line_heights_ok
        || !elevation_ok
    {
        return Err(ThemeValidationError::AntiSpoofRejected);
    }
    Ok(())
}

fn validate_theme(
    tokens: &ThemeTokens,
    metrics: &DesignMetrics,
    trust: ThemeTrustTier,
) -> Result<ThemeContrastDiagnostic, ThemeValidationError> {
    check_anti_spoof(tokens, metrics, trust)?;

    let mut min_wcag_text = 21.0_f64;
    let mut min_wcag_ui = 21.0_f64;
    let mut min_apca_lc = 108.0_f64;

    let mut check_text = |fg: u32, bg: u32, apca_floor: f64| -> Result<(), ThemeValidationError> {
        let ratio = wcag_contrast(fg, bg);
        let lc = apca_lc_abs(fg, bg);
        if ratio < min_wcag_text {
            min_wcag_text = ratio;
        }
        if lc < min_apca_lc {
            min_apca_lc = lc;
        }
        if ratio < WCAG_TEXT_FLOOR || lc < apca_floor {
            return Err(ThemeValidationError::ContrastBelowFloor);
        }
        Ok(())
    };

    let mut check_ui = |fg: u32, bg: u32, floor: f64| -> Result<(), ThemeValidationError> {
        let ratio = wcag_contrast(fg, bg);
        if ratio < min_wcag_ui {
            min_wcag_ui = ratio;
        }
        if ratio < floor {
            return Err(ThemeValidationError::ContrastBelowFloor);
        }
        Ok(())
    };

    let surfaces = [tokens.bg_canvas, tokens.bg_elevated];
    for bg in surfaces {
        check_text(tokens.fg_primary, bg, APCA_PRIMARY_FLOOR)?;
        check_text(tokens.fg_secondary, bg, APCA_PRIMARY_FLOOR)?;
        check_text(tokens.fg_muted, bg, APCA_MUTED_FLOOR)?;

        for fg in [
            tokens.fg_disabled,
            tokens.border_default,
            tokens.border_strong,
            tokens.focus_ring,
        ] {
            check_ui(fg, bg, WCAG_UI_FLOOR)?;
        }

        for (tint, bps) in [
            (tokens.bg_hover, tokens.bg_hover_alpha_bps),
            (tokens.bg_active, tokens.bg_active_alpha_bps),
            (tokens.bg_selection, tokens.bg_selection_alpha_bps),
        ] {
            let composited = composite_srgb_bps(tint, bg, bps);
            check_text(tokens.fg_primary, composited, APCA_PRIMARY_FLOOR)?;
            check_text(tokens.fg_secondary, composited, APCA_PRIMARY_FLOOR)?;
        }
    }

    for accent in [
        tokens.accent_primary,
        tokens.accent_hover,
        tokens.accent_active,
    ] {
        check_ui(tokens.accent_on_primary, accent, WCAG_TEXT_FLOOR)?;
        check_ui(accent, tokens.bg_canvas, WCAG_UI_FLOOR)?;
    }

    let cvd_colors = [
        tokens.cvd_status_pass,
        tokens.cvd_status_warn,
        tokens.cvd_status_fail,
        tokens.cvd_status_info,
    ];
    for c in cvd_colors {
        check_ui(c, tokens.bg_canvas, WCAG_TEXT_FLOOR)?;
        check_ui(c, tokens.bg_elevated, WCAG_UI_FLOOR)?;
    }

    let mut min_cvd_delta_e_ok = f64::INFINITY;
    for mat in [&MACHADO_PROTAN, &MACHADO_DEUTAN, &MACHADO_TRITAN] {
        let labs = [
            simulate_machado_oklab(cvd_colors[0], mat),
            simulate_machado_oklab(cvd_colors[1], mat),
            simulate_machado_oklab(cvd_colors[2], mat),
            simulate_machado_oklab(cvd_colors[3], mat),
        ];
        for i in 0..labs.len() {
            for j in (i + 1)..labs.len() {
                let d = oklab_delta_e(labs[i], labs[j]);
                if d < min_cvd_delta_e_ok {
                    min_cvd_delta_e_ok = d;
                }
            }
        }
    }
    if min_cvd_delta_e_ok < MIN_CVD_DELTA_E_OK {
        return Err(ThemeValidationError::CvdDeltaBelowFloor);
    }

    Ok(ThemeContrastDiagnostic {
        min_wcag_text,
        min_wcag_ui,
        min_apca_lc,
        min_cvd_delta_e_ok,
    })
}

impl DesignSystem {
    /// Validates `tokens` and `metrics` under `trust` before constructing a [`DesignSystem`].
    pub fn try_from_tokens(
        tokens: ThemeTokens,
        metrics: DesignMetrics,
        trust: ThemeTrustTier,
    ) -> Result<Self, ThemeValidationError> {
        let _ = validate_theme(&tokens, &metrics, trust)?;
        Ok(Self {
            tokens,
            metrics,
            trust,
        })
    }

    /// Validates and replaces the active theme, retaining the previous state on any error.
    pub fn try_apply_tokens(
        &mut self,
        tokens: ThemeTokens,
        metrics: DesignMetrics,
        trust: ThemeTrustTier,
    ) -> Result<ThemeContrastDiagnostic, ThemeValidationError> {
        let diagnostic = validate_theme(&tokens, &metrics, trust)?;
        self.tokens = tokens;
        self.metrics = metrics;
        self.trust = trust;
        Ok(diagnostic)
    }
}

/// Audits the built-in `PRANGRI_DARK` and `PRANGRI_LIGHT` themes against all admission rules.
pub fn audit_builtin_themes() -> Result<[ThemeContrastDiagnostic; 2], ThemeValidationError> {
    let dark = validate_theme(&PRANGRI_DARK, &PRANGRI_METRICS, ThemeTrustTier::Builtin)?;
    let light = validate_theme(&PRANGRI_LIGHT, &PRANGRI_METRICS, ThemeTrustTier::Builtin)?;
    Ok([dark, light])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anti_spoof_rejects_focus_ring_override() {
        let mut tampered = PRANGRI_DARK;
        tampered.focus_ring = 0xFF00_FF00;
        assert_eq!(
            DesignSystem::try_from_tokens(tampered, PRANGRI_METRICS, ThemeTrustTier::Untrusted),
            Err(ThemeValidationError::AntiSpoofRejected)
        );
    }

    #[test]
    fn anti_spoof_rejects_focus_px_zero() {
        let mut tampered = PRANGRI_METRICS;
        tampered.border_focus_px = 0;
        assert_eq!(
            DesignSystem::try_from_tokens(PRANGRI_DARK, tampered, ThemeTrustTier::Untrusted),
            Err(ThemeValidationError::AntiSpoofRejected)
        );
    }

    #[test]
    fn anti_spoof_rejects_translucent_argb_and_out_of_range_alpha_bps() {
        let mut invisible_fg = PRANGRI_DARK;
        invisible_fg.fg_primary &= 0x00FF_FFFF;
        assert_eq!(
            DesignSystem::try_from_tokens(invisible_fg, PRANGRI_METRICS, ThemeTrustTier::Untrusted),
            Err(ThemeValidationError::AntiSpoofRejected)
        );
        assert_eq!(
            DesignSystem::try_from_tokens(invisible_fg, PRANGRI_METRICS, ThemeTrustTier::Builtin),
            Err(ThemeValidationError::AntiSpoofRejected)
        );

        let mut bad_hover_bps = PRANGRI_DARK;
        bad_hover_bps.bg_hover_alpha_bps = 10_001;
        assert_eq!(
            DesignSystem::try_from_tokens(
                bad_hover_bps,
                PRANGRI_METRICS,
                ThemeTrustTier::Untrusted
            ),
            Err(ThemeValidationError::AntiSpoofRejected)
        );

        let mut bad_elev_bps = PRANGRI_METRICS;
        bad_elev_bps.elevation[1].alpha_bps = 10_001;
        assert_eq!(
            DesignSystem::try_from_tokens(PRANGRI_DARK, bad_elev_bps, ThemeTrustTier::Untrusted),
            Err(ThemeValidationError::AntiSpoofRejected)
        );
    }

    #[test]
    fn try_apply_tokens_retains_previous_on_error() -> Result<(), ThemeValidationError> {
        let mut ds =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)?;
        let mut bad = PRANGRI_LIGHT;
        bad.focus_ring_outer = 0xFF12_3456;
        assert_eq!(
            ds.try_apply_tokens(bad, PRANGRI_METRICS, ThemeTrustTier::Untrusted),
            Err(ThemeValidationError::AntiSpoofRejected)
        );
        assert_eq!(ds.tokens, PRANGRI_DARK);
        assert_eq!(ds.trust, ThemeTrustTier::Builtin);
        Ok(())
    }

    #[test]
    fn prangri_dark_light_pass_wcag_apca_machado() -> Result<(), ThemeValidationError> {
        let [dark, light] = audit_builtin_themes()?;
        assert!(dark.min_wcag_text >= WCAG_TEXT_FLOOR);
        assert!(dark.min_wcag_ui >= WCAG_UI_FLOOR);
        assert!(dark.min_apca_lc >= APCA_MUTED_FLOOR);
        assert!(dark.min_cvd_delta_e_ok >= MIN_CVD_DELTA_E_OK);
        assert!(light.min_wcag_text >= WCAG_TEXT_FLOOR);
        assert!(light.min_wcag_ui >= WCAG_UI_FLOOR);
        assert!(light.min_apca_lc >= APCA_MUTED_FLOOR);
        assert!(light.min_cvd_delta_e_ok >= MIN_CVD_DELTA_E_OK);
        Ok(())
    }

    #[test]
    fn alpha_precomposited_interactive_states_pass() {
        for tokens in [&PRANGRI_DARK, &PRANGRI_LIGHT] {
            for bg in [tokens.bg_canvas, tokens.bg_elevated] {
                for (tint, bps) in [
                    (tokens.bg_hover, tokens.bg_hover_alpha_bps),
                    (tokens.bg_active, tokens.bg_active_alpha_bps),
                    (tokens.bg_selection, tokens.bg_selection_alpha_bps),
                ] {
                    let composited = composite_srgb_bps(tint, bg, bps);
                    assert!(wcag_contrast(tokens.fg_primary, composited) >= WCAG_TEXT_FLOOR);
                    assert!(apca_lc_abs(tokens.fg_primary, composited) >= APCA_PRIMARY_FLOOR);
                    assert!(wcag_contrast(tokens.fg_secondary, composited) >= WCAG_TEXT_FLOOR);
                    assert!(apca_lc_abs(tokens.fg_secondary, composited) >= APCA_PRIMARY_FLOOR);
                }
            }
        }
    }
}
