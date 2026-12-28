//! Deterministic `48`-state theme swatch sheet generator for `VER-SURF-66`.

use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};
use pn_render::{RgbaSurface, SoftwareCompositor};
use pn_sbc::{
    ALL_THEMES, RiskTier, SbcThemeId, build_theme_palette, sbc_safety_badge, theme_swatches,
};

/// Canonical width of a rendered Prangri theme swatch sheet.
pub const SWATCH_SHEET_WIDTH: u32 = 384;

/// Canonical height of a rendered Prangri theme swatch sheet.
pub const SWATCH_SHEET_HEIGHT: u32 = 160;

/// Metadata and deterministic digest for one rendered theme swatch sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwatchSheetSummary {
    pub theme: SbcThemeId,
    pub cvd_safe: bool,
    pub width: u32,
    pub height: u32,
    pub fnv1a64: u64,
    pub palette_entries_rendered: usize,
}

/// Renders six core swatches and four sealed `SafetyCapsule` cards for `(theme, cvd_safe)`.
pub fn render_theme_swatch_sheet(
    theme: SbcThemeId,
    cvd_safe: bool,
) -> Result<(RgbaSurface, SwatchSheetSummary), RenderError> {
    let swatches = theme_swatches(theme);
    let palette = build_theme_palette(theme);
    let mut compositor =
        SoftwareCompositor::new(SWATCH_SHEET_WIDTH, SWATCH_SHEET_HEIGHT, swatches.bg_canvas)?;
    let mut list = SrxDisplayList::new();

    // Top band: six core surface/ink swatches framed in border color.
    let core_colors = [
        swatches.bg_canvas,
        swatches.bg_recessed,
        swatches.fg_primary,
        swatches.fg_muted,
        swatches.border,
        swatches.accent,
    ];
    let cell_w = 56u32;
    let gap = 6u32;
    for (i, &color) in core_colors.iter().enumerate() {
        let x = 8i32 + (i as i32) * ((cell_w + gap) as i32);
        let outer = Rect::new(x, 8, cell_w, 64);
        let inner = Rect::new(x + 2, 10, cell_w - 4, 60);
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: outer,
                color_argb: swatches.border,
                radius_px: 4,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: color,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
    }

    // Bottom band: four sealed SafetyCapsule cards resolved from normal or CVD palette banks.
    let tiers = [
        RiskTier::Low,
        RiskTier::Medium,
        RiskTier::High,
        RiskTier::Blocked,
    ];
    let card_w = 86u32;
    let card_gap = 8u32;
    for (i, &tier) in tiers.iter().enumerate() {
        let badge = sbc_safety_badge(tier as u32, cvd_safe);
        let bg = palette.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(badge.border_lut_idx).unwrap_or(0xFFFF_D166);
        let x = 8i32 + (i as i32) * ((card_w + card_gap) as i32);
        let outer = Rect::new(x, 84, card_w, 68);
        let inner = Rect::new(x + 2, 86, card_w - 4, 64);
        let bar = Rect::new(x + 10, 108, card_w - 20, 20);
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: outer,
                color_argb: border,
                radius_px: 4,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: 3,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: bar,
                color_argb: fg,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
    }

    let full = Rect::new(0, 0, SWATCH_SHEET_WIDTH, SWATCH_SHEET_HEIGHT);
    compositor.submit_frame(&list, &[full])?;
    let surface = compositor.surface().clone();
    let summary = SwatchSheetSummary {
        theme,
        cvd_safe,
        width: SWATCH_SHEET_WIDTH,
        height: SWATCH_SHEET_HEIGHT,
        fnv1a64: surface.fnv1a64(),
        palette_entries_rendered: core_colors.len() + tiers.len(),
    };
    Ok((surface, summary))
}

/// Renders and summarizes all `48` `(theme, cvd_safe)` swatch sheets across `ALL_THEMES`.
pub fn audit_all_swatch_sheets() -> Result<Vec<SwatchSheetSummary>, RenderError> {
    let mut out = Vec::with_capacity(ALL_THEMES.len() * 2);
    for &theme in ALL_THEMES.iter() {
        for cvd_safe in [false, true] {
            let (_, summary) = render_theme_swatch_sheet(theme, cvd_safe)?;
            out.push(summary);
        }
    }
    Ok(out)
}
