//! Phase-S1 deterministic surface presets and their golden hashes.

use super::SurfacePresetResult;
use pn_core::{
    DisplayOp, Rect, RenderBackend, RenderBand, SrxDisplayList,
    theme::{PRANGRI_DARK, PRANGRI_METRICS},
};
use pn_render::{RgbaSurface, SoftwareCompositor};

/// Phase-S1 deterministic design-system showcase surface presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacePreset {
    Sbc,
    Desktop,
    Web,
}

/// Canonical ordered list of all three Phase-S1 surface showcase presets.
pub const SURFACE_PRESETS: [SurfacePreset; 3] = [
    SurfacePreset::Sbc,
    SurfacePreset::Desktop,
    SurfacePreset::Web,
];

impl SurfacePreset {
    /// Returns the stable preset identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sbc => "sbc",
            Self::Desktop => "desktop",
            Self::Web => "web",
        }
    }

    /// Returns rendered framebuffer `(width, height)` in pixels.
    #[must_use]
    pub const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Sbc => (640, 360),
            Self::Desktop | Self::Web => (1280, 720),
        }
    }

    /// Returns integer display scale factor (`1` for SBC, `2` for Desktop/Web).
    #[must_use]
    pub const fn scale(self) -> u32 {
        match self {
            Self::Sbc => 1,
            Self::Desktop | Self::Web => 2,
        }
    }

    /// Reports whether integer half-pixel SDF anti-aliasing is enabled for this preset.
    #[must_use]
    pub const fn sdf_aa(self) -> bool {
        match self {
            Self::Sbc => false,
            Self::Desktop | Self::Web => true,
        }
    }
}

/// Rust `const` golden FNV-1a 64-bit hashes for the three Phase-S1 surface presets.
pub const SURFACE_PRESET_GOLDEN_HASHES: &[(&str, u64)] = &[
    ("sbc", 0xf21e_26a8_7368_9a47),
    ("desktop", 0x9e37_a13b_9d0f_9744),
    ("web", 0xca48_746d_d088_78c2),
];

fn expected_preset_hash(id: &str) -> Option<u64> {
    SURFACE_PRESET_GOLDEN_HASHES
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, hash)| *hash)
}

fn with_alpha_bps(rgb_argb: u32, alpha_bps: u16) -> u32 {
    let alpha = ((u32::from(alpha_bps) * 255 + 5_000) / 10_000).min(255);
    (alpha << 24) | (rgb_argb & 0x00FF_FFFF)
}

/// Renders one deterministic Phase-S1 `PRANGRI_DARK` showcase surface preset.
pub fn render_surface_preset(preset: SurfacePreset) -> Result<RgbaSurface, String> {
    let (w, h) = preset.dimensions();
    let s = preset.scale();
    let si = s as i32;
    let su = s as u16;
    let t = PRANGRI_DARK;
    let m = PRANGRI_METRICS;

    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::with_capacity(256);

    let push_glyph = |list: &mut SrxDisplayList,
                      buf: &mut String,
                      x: i32,
                      y: i32,
                      text: &str,
                      fg: u32,
                      bg: u32|
     -> Result<(), String> {
        let off = buf.len() as u32;
        buf.push_str(text);
        let len = text.len() as u32;
        let chars = text.chars().count() as u16;
        let cell_w = 8u16.saturating_mul(su);
        let cell_h = 16u16.saturating_mul(su);
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    x,
                    y,
                    u32::from(chars) * u32::from(cell_w),
                    u32::from(cell_h),
                ),
                cols: chars,
                rows: 1,
                cell_w,
                cell_h,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: off,
                glyph_len: len,
            },
        )
        .map_err(|e| format!("{}: glyph push failed: {e}", preset.id()))
    };

    // Header chrome bar.
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, w, 40 * s),
            color_argb: t.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 40 * si,
            x1: w as i32,
            y1: 40 * si,
            color_argb: t.border_subtle,
        },
    )
    .map_err(|e| e.to_string())?;

    let header_label = match preset {
        SurfacePreset::Sbc => "PRANGRI · SBC 1x · 0 HZ IDLE",
        SurfacePreset::Desktop => "PRANGRI · DESKTOP 2x · 0 HZ IDLE",
        SurfacePreset::Web => "PRANGRI · WEB 2x · 0 HZ IDLE",
    };
    push_glyph(
        &mut list,
        &mut glyph_buf,
        24 * si,
        12 * si,
        header_label,
        t.fg_primary,
        0,
    )?;

    // Elevated card shadow + bordered card fill.
    let card = Rect::new(32 * si, 64 * si, 576 * s, 260 * s);
    let elev = m.elevation[2];
    let shadow_alpha = ((u32::from(elev.alpha_bps) * 255 + 5_000) / 10_000).min(255);
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(
                card.x,
                card.y + i32::from(elev.offset_y_px) * si,
                card.width,
                card.height,
            ),
            spread_px: elev.spread_px.saturating_mul(su),
            blur_px: elev.blur_px.saturating_mul(su),
            radius_px: m.radius_md_px.saturating_mul(su),
            color_argb: shadow_alpha << 24,
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: card,
            color_argb: t.bg_elevated,
            radius_px: m.radius_md_px.saturating_mul(su),
            border_width_px: m.border_default_px.saturating_mul(su),
            border_argb: t.border_default,
        },
    )
    .map_err(|e| e.to_string())?;

    // Surface accent badge bar differentiates SBC / Desktop / Web deterministically.
    let badge_color = match preset {
        SurfacePreset::Sbc => t.status_warn,
        SurfacePreset::Desktop => t.accent_primary,
        SurfacePreset::Web => t.status_info,
    };
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(56 * si, 86 * si, 140 * s, 24 * s),
            color_argb: badge_color,
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    let badge_label = match preset {
        SurfacePreset::Sbc => "SBC PIXEL",
        SurfacePreset::Desktop => "DESKTOP SDF",
        SurfacePreset::Web => "WEB WIRE",
    };
    push_glyph(
        &mut list,
        &mut glyph_buf,
        68 * si,
        90 * si,
        badge_label,
        t.accent_on_primary,
        0,
    )?;

    push_glyph(
        &mut list,
        &mut glyph_buf,
        56 * si,
        124 * si,
        "DESIGN SYSTEM · TOKENS · SDF AA",
        t.fg_secondary,
        0,
    )?;

    // Translucent hover and active FillRect controls with opaque borders (zero double-blend).
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(56 * si, 158 * si, 248 * s, 44 * s),
            color_argb: with_alpha_bps(t.bg_hover, t.bg_hover_alpha_bps),
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_default_px.saturating_mul(su),
            border_argb: t.border_strong,
        },
    )
    .map_err(|e| e.to_string())?;
    push_glyph(
        &mut list,
        &mut glyph_buf,
        74 * si,
        172 * si,
        "HOVER · 35% ALPHA",
        t.fg_primary,
        0,
    )?;

    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(324 * si, 158 * si, 248 * s, 44 * s),
            color_argb: with_alpha_bps(t.bg_active, t.bg_active_alpha_bps),
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_focus_px.saturating_mul(su),
            border_argb: t.accent_primary,
        },
    )
    .map_err(|e| e.to_string())?;
    push_glyph(
        &mut list,
        &mut glyph_buf,
        342 * si,
        172 * si,
        "ACTIVE · 50% ALPHA",
        t.fg_primary,
        0,
    )?;

    // Rounded ClipPush container with clipped status swatches.
    let clip_rect = Rect::new(56 * si, 224 * si, 516 * s, 68 * s);
    list.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: clip_rect,
            radius_px: m.radius_sm_px.saturating_mul(su),
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: clip_rect,
            color_argb: t.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    let chips = [
        t.status_pass,
        t.status_warn,
        t.status_info,
        t.accent_primary,
    ];
    for (idx, color) in chips.iter().enumerate() {
        let cx = clip_rect.x + (idx as i32) * 130 * si;
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(cx, clip_rect.y, 126 * s, clip_rect.height),
                color_argb: *color,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .map_err(|e| e.to_string())?;
    }
    list.push(RenderBand::Chrome, DisplayOp::ClipPop)
        .map_err(|e| e.to_string())?;

    // Outer subtle border on clipped strip.
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: clip_rect,
            color_argb: 0,
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_hairline_px.saturating_mul(su),
            border_argb: t.border_subtle,
        },
    )
    .map_err(|e| e.to_string())?;

    list.finalize().map_err(|e| e.to_string())?;

    let mut comp =
        SoftwareCompositor::new_with_tile_budget(w, h, t.bg_canvas, 0, 0, preset.sdf_aa())
            .map_err(|e| format!("{}: compositor init failed: {e}", preset.id()))?;
    comp.set_glyph_buffer(glyph_buf);
    comp.submit_frame(&list, &[Rect::new(0, 0, w, h)])
        .map_err(|e| format!("{}: submit_frame failed: {e}", preset.id()))?;
    Ok(comp.surface().clone())
}

/// Runs all three Phase-S1 showcase surface presets and verifies FNV-1a 64-bit golden hashes.
pub fn run_surface_presets(capture_ppm: bool) -> Result<Vec<SurfacePresetResult>, String> {
    let mut results = Vec::with_capacity(SURFACE_PRESETS.len());
    for preset in SURFACE_PRESETS {
        let surf = render_surface_preset(preset)?;
        let (width, height) = preset.dimensions();
        let fnv1a64 = surf.fnv1a64();
        let expected_fnv1a64 = expected_preset_hash(preset.id()).unwrap_or(0);
        let passed = expected_fnv1a64 != 0 && fnv1a64 == expected_fnv1a64;
        let ppm_bytes = if capture_ppm {
            Some(surf.encode_ppm())
        } else {
            None
        };
        results.push(SurfacePresetResult {
            preset: preset.id(),
            width,
            height,
            fnv1a64,
            expected_fnv1a64,
            passed,
            ppm_bytes,
        });
    }
    Ok(results)
}
