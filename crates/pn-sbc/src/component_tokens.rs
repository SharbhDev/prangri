//! Extended `ComponentTokens` (`C8Palette` slots `37..=52`), OKLab `Delta E`, and 48-state audit.

use crate::theme::{
    ALL_THEMES, SbcThemeId, THEME_COUNT, build_theme_palette, quantize_rgb565_rgb,
    quantized_contrast_ratio, srgb_channel_to_linear, theme_swatches,
};

/// Normal `C8` component token bank (`37..=44`).
pub const SLOT_FOCUS_RING: u8 = 37;
pub const SLOT_STATUS_PASS: u8 = 38;
pub const SLOT_STATUS_WARN: u8 = 39;
pub const SLOT_STATUS_FAIL: u8 = 40;
pub const SLOT_STATUS_INFO: u8 = 41;
pub const SLOT_DISABLED_FG: u8 = 42;
pub const SLOT_SELECTION_BG: u8 = 43;
pub const SLOT_SELECTION_FG: u8 = 44;

/// CVD-safe `C8` component token bank (`45..=52`).
pub const SLOT_CVD_FOCUS_RING: u8 = 45;
pub const SLOT_CVD_STATUS_PASS: u8 = 46;
pub const SLOT_CVD_STATUS_WARN: u8 = 47;
pub const SLOT_CVD_STATUS_FAIL: u8 = 48;
pub const SLOT_CVD_STATUS_INFO: u8 = 49;
pub const SLOT_CVD_DISABLED_FG: u8 = 50;
pub const SLOT_CVD_SELECTION_BG: u8 = 51;
pub const SLOT_CVD_SELECTION_FG: u8 = 52;

/// Minimum OKLab Euclidean separation (`Delta E OK`) across the four status hues.
pub const MIN_STATUS_DELTA_E_OK: f64 = 0.12;

/// Extended semantic widget tokens stored in `C8Palette` slots `37..=44` (normal) and `45..=52` (CVD).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentTokens {
    pub focus_ring: u32,
    pub status_pass: u32,
    pub status_warn: u32,
    pub status_fail: u32,
    pub status_info: u32,
    pub disabled_fg: u32,
    pub selection_bg: u32,
    pub selection_fg: u32,
}

const fn mix_rgb(a: u32, b: u32, weight_a_pct: u32) -> u32 {
    let wb = 100 - weight_a_pct;
    let ar = (a >> 16) & 0xFF;
    let ag = (a >> 8) & 0xFF;
    let ab = a & 0xFF;
    let br = (b >> 16) & 0xFF;
    let bg = (b >> 8) & 0xFF;
    let bb = b & 0xFF;
    let r = (ar * weight_a_pct + br * wb + 50) / 100;
    let g = (ag * weight_a_pct + bg * wb + 50) / 100;
    let bl = (ab * weight_a_pct + bb * wb + 50) / 100;
    0xFF00_0000 | (r << 16) | (g << 8) | bl
}

/// Returns deterministic `0xAARRGGBB` [`ComponentTokens`] for `(id, cvd_safe)`.
///
/// `PrangriDark` and `PrangriLight` source directly from `brand/themes/prangri.toml`.
/// Remaining Trinity themes derive `disabled_fg` and `selection_*` deterministically from
/// their base six swatches while using polarity-matched status anchors audited by `G13`.
#[must_use]
pub const fn component_tokens(id: SbcThemeId, cvd_safe: bool) -> ComponentTokens {
    let sw = theme_swatches(id);
    match (id, cvd_safe) {
        (SbcThemeId::PrangriDark, false) => ComponentTokens {
            focus_ring: 0xFFFD_E68A,
            status_pass: 0xFF4A_DE80,
            status_warn: 0xFFED_9C0A,
            status_fail: 0xFFED_537C,
            status_info: 0xFF38_BDF8,
            disabled_fg: 0xFF6A_767F,
            selection_bg: 0xFF16_4E63,
            selection_fg: 0xFFEB_F3F9,
        },
        (SbcThemeId::PrangriDark, true) => ComponentTokens {
            focus_ring: 0xFFFD_E68A,
            status_pass: 0xFF38_BDF8,
            status_warn: 0xFFFD_E68A,
            status_fail: 0xFFF8_7171,
            status_info: 0xFFC4_B5FD,
            disabled_fg: 0xFF6A_767F,
            selection_bg: 0xFF16_4E63,
            selection_fg: 0xFFEB_F3F9,
        },
        (SbcThemeId::PrangriLight, false) => ComponentTokens {
            focus_ring: 0xFF07_5985,
            status_pass: 0xFF14_532D,
            status_warn: 0xFF7F_5600,
            status_fail: 0xFF98_0447,
            status_info: 0xFF07_5985,
            disabled_fg: 0xFF5F_6B73,
            selection_bg: 0xFFBA_E6FD,
            selection_fg: 0xFF0D_171E,
        },
        (SbcThemeId::PrangriLight, true) => ComponentTokens {
            focus_ring: 0xFF07_5985,
            status_pass: 0xFF07_5985,
            status_warn: 0xFF7F_5600,
            status_fail: 0xFF98_0447,
            status_info: 0xFF5B_21B6,
            disabled_fg: 0xFF5F_6B73,
            selection_bg: 0xFFBA_E6FD,
            selection_fg: 0xFF0D_171E,
        },
        (_, false) if id.is_high_contrast() && id.is_dark() => ComponentTokens {
            focus_ring: 0xFFFF_D400,
            status_pass: 0xFF4A_DE80,
            status_warn: 0xFFFF_D400,
            status_fail: 0xFFFF_5C8A,
            status_info: 0xFF7D_D3FC,
            disabled_fg: 0xFF9E_9E9E,
            selection_bg: 0xFF00_3A70,
            selection_fg: 0xFFFF_FFFF,
        },
        (_, true) if id.is_high_contrast() && id.is_dark() => ComponentTokens {
            focus_ring: 0xFFFF_D400,
            status_pass: 0xFF38_BDF8,
            status_warn: 0xFFFF_E680,
            status_fail: 0xFFFF_6B6B,
            status_info: 0xFFD8_B4FE,
            disabled_fg: 0xFF9E_9E9E,
            selection_bg: 0xFF00_3A70,
            selection_fg: 0xFFFF_FFFF,
        },
        (_, false) if id.is_high_contrast() => ComponentTokens {
            focus_ring: 0xFF00_2B80,
            status_pass: 0xFF00_5A28,
            status_warn: 0xFF6B_3E00,
            status_fail: 0xFF8C_0032,
            status_info: 0xFF00_3F73,
            disabled_fg: 0xFF59_5959,
            selection_bg: 0xFFCC_E5FF,
            selection_fg: 0xFF00_0000,
        },
        (_, true) if id.is_high_contrast() => ComponentTokens {
            focus_ring: 0xFF00_2B80,
            status_pass: 0xFF00_4477,
            status_warn: 0xFF6B_3E00,
            status_fail: 0xFF88_0E4F,
            status_info: 0xFF4C_1D95,
            disabled_fg: 0xFF59_5959,
            selection_bg: 0xFFCC_E5FF,
            selection_fg: 0xFF00_0000,
        },
        (_, false) if id.is_dark() => ComponentTokens {
            focus_ring: mix_rgb(sw.accent, 0xFFFF_FFFF, 50),
            status_pass: 0xFF4A_DE80,
            status_warn: 0xFFED_9C0A,
            status_fail: 0xFFED_537C,
            status_info: 0xFF38_BDF8,
            disabled_fg: mix_rgb(sw.fg_muted, sw.bg_canvas, 76),
            selection_bg: mix_rgb(sw.accent, sw.bg_canvas, 28),
            selection_fg: 0xFFFF_FFFF,
        },
        (_, true) if id.is_dark() => ComponentTokens {
            focus_ring: mix_rgb(sw.accent, 0xFFFF_FFFF, 50),
            status_pass: 0xFF38_BDF8,
            status_warn: 0xFFFD_E68A,
            status_fail: 0xFFF8_7171,
            status_info: 0xFFC4_B5FD,
            disabled_fg: mix_rgb(sw.fg_muted, sw.bg_canvas, 76),
            selection_bg: mix_rgb(sw.accent, sw.bg_canvas, 28),
            selection_fg: 0xFFFF_FFFF,
        },
        (_, false) => ComponentTokens {
            focus_ring: mix_rgb(sw.accent, 0xFF00_0000, 75),
            status_pass: 0xFF14_532D,
            status_warn: 0xFF7F_5600,
            status_fail: 0xFF98_0447,
            status_info: 0xFF07_5985,
            disabled_fg: mix_rgb(sw.fg_muted, sw.bg_canvas, 78),
            selection_bg: mix_rgb(sw.accent, sw.bg_canvas, 22),
            selection_fg: 0xFF0A_0A0A,
        },
        (_, true) => ComponentTokens {
            focus_ring: mix_rgb(sw.accent, 0xFF00_0000, 75),
            status_pass: 0xFF07_5985,
            status_warn: 0xFF7F_5600,
            status_fail: 0xFF98_0447,
            status_info: 0xFF5B_21B6,
            disabled_fg: mix_rgb(sw.fg_muted, sw.bg_canvas, 78),
            selection_bg: mix_rgb(sw.accent, sw.bg_canvas, 22),
            selection_fg: 0xFF0A_0A0A,
        },
    }
}

/// Converts an 8-bit sRGB tuple into Bjorn Ottosson's OKLab `(L, a, b)` coordinates.
#[must_use]
pub fn srgb_to_oklab(rgb: (u8, u8, u8)) -> (f64, f64, f64) {
    let r = srgb_channel_to_linear(rgb.0);
    let g = srgb_channel_to_linear(rgb.1);
    let b = srgb_channel_to_linear(rgb.2);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    (
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    )
}

/// Computes Euclidean OKLab separation (`Delta E OK`) after hardware `RGB565` quantization.
#[must_use]
pub fn delta_e_ok(a_argb: u32, b_argb: u32) -> f64 {
    let (l1, a1, b1) = srgb_to_oklab(quantize_rgb565_rgb(a_argb));
    let (l2, a2, b2) = srgb_to_oklab(quantize_rgb565_rgb(b_argb));
    let dl = l1 - l2;
    let da = a1 - a2;
    let db = b1 - b2;
    (dl * dl + da * da + db * db).sqrt()
}

/// Aggregate result of auditing `C8Palette` slots `37..=52` across all `48` theme states.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComponentTokenAuditReport {
    pub states_checked: usize,
    pub min_selection_ratio: f64,
    pub min_focus_ratio: f64,
    pub min_status_ratio: f64,
    pub min_disabled_ratio: f64,
    pub min_status_delta_e: f64,
    pub passed: bool,
}

/// Audits `ComponentTokens` (`C8Palette` slots `37..=52`) across `24` themes x `2` `cvd_safe` states.
#[must_use]
pub fn audit_all_component_tokens() -> ComponentTokenAuditReport {
    let mut states_checked = 0usize;
    let mut min_selection_ratio = 21.0_f64;
    let mut min_focus_ratio = 21.0_f64;
    let mut min_status_ratio = 21.0_f64;
    let mut min_disabled_ratio = 21.0_f64;
    let mut min_status_delta_e = 10.0_f64;
    let mut passed = true;

    for id in ALL_THEMES {
        let sw = theme_swatches(id);
        let pal = build_theme_palette(id);
        let text_floor = if id.is_high_contrast() { 7.0 } else { 4.5 };
        let gfx_floor = if id.is_high_contrast() { 7.0 } else { 3.0 };
        let disabled_floor = if id.is_high_contrast() { 4.5 } else { 3.0 };

        for cvd_safe in [false, true] {
            states_checked = states_checked.saturating_add(1);
            let ct = component_tokens(id, cvd_safe);
            let base = if cvd_safe {
                SLOT_CVD_FOCUS_RING
            } else {
                SLOT_FOCUS_RING
            };
            let expected = [
                ct.focus_ring,
                ct.status_pass,
                ct.status_warn,
                ct.status_fail,
                ct.status_info,
                ct.disabled_fg,
                ct.selection_bg,
                ct.selection_fg,
            ];
            for (off, color) in expected.into_iter().enumerate() {
                if pal.get(base + off as u8) != Some(color) {
                    passed = false;
                }
            }

            let sel_ratio = quantized_contrast_ratio(ct.selection_fg, ct.selection_bg);
            min_selection_ratio = min_selection_ratio.min(sel_ratio);
            if sel_ratio < text_floor {
                passed = false;
            }

            let focus_ratio = quantized_contrast_ratio(ct.focus_ring, sw.bg_canvas);
            min_focus_ratio = min_focus_ratio.min(focus_ratio);
            if focus_ratio < gfx_floor {
                passed = false;
            }

            let disabled_ratio = quantized_contrast_ratio(ct.disabled_fg, sw.bg_canvas);
            min_disabled_ratio = min_disabled_ratio.min(disabled_ratio);
            if disabled_ratio < disabled_floor {
                passed = false;
            }

            let statuses = [
                ct.status_pass,
                ct.status_warn,
                ct.status_fail,
                ct.status_info,
            ];
            for s in statuses {
                let ratio = quantized_contrast_ratio(s, sw.bg_canvas);
                min_status_ratio = min_status_ratio.min(ratio);
                if ratio < gfx_floor {
                    passed = false;
                }
            }
            for i in 0..statuses.len() {
                for j in (i + 1)..statuses.len() {
                    let de = delta_e_ok(statuses[i], statuses[j]);
                    min_status_delta_e = min_status_delta_e.min(de);
                    if de < MIN_STATUS_DELTA_E_OK {
                        passed = false;
                    }
                }
            }
        }
    }

    ComponentTokenAuditReport {
        states_checked,
        min_selection_ratio,
        min_focus_ratio,
        min_status_ratio,
        min_disabled_ratio,
        min_status_delta_e,
        passed: passed && states_checked == THEME_COUNT * 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_component_tokens_clear_quantized_floors() {
        let report = audit_all_component_tokens();
        assert_eq!(report.states_checked, THEME_COUNT * 2);
        assert!(report.passed, "component token audit failed: {report:?}");
    }
}
