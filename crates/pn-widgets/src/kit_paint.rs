//! Shared paint, sanitizer, and six-surface helpers for kit widgets (`ADR-0020`).

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect, RenderBand,
    WidgetId, sanitize_bounded_ui_text,
};

use crate::primitives::{PaintContext, SurfaceProfile};

/// Sanitizes and bounds kit widget text.
#[must_use]
pub(crate) fn sanitize_kit_text(raw: &str, max_bytes: usize) -> String {
    sanitize_bounded_ui_text(raw, max_bytes)
}

/// Formats a compact or full surface string.
#[must_use]
pub(crate) fn format_kit_surface(profile: SurfaceProfile, full: &str, compact: &str) -> String {
    match profile {
        SurfaceProfile::Desktop | SurfaceProfile::WebCanvas => full.to_owned(),
        SurfaceProfile::WebAria
        | SurfaceProfile::MobileTablet
        | SurfaceProfile::Tv10Foot
        | SurfaceProfile::Sbc512MiB => compact.to_owned(),
    }
}

/// Paints a chrome fill, optional focus hairline, and one text slab.
pub(crate) fn paint_kit_chrome(
    ctx: &mut PaintContext<'_>,
    widget_id: WidgetId,
    bounds: Rect,
    text: &str,
    focused: bool,
    disabled: bool,
    fg: u32,
) -> Result<(), DisplayListError> {
    if bounds.width == 0 || bounds.height == 0 {
        return Ok(());
    }
    let render = *ctx.render();
    let bg = render.bg_canvas();
    let swatches = pn_sbc::theme_swatches(render.theme);
    let cell_w = u32::from(render.metrics.cell_w.max(1));
    let cell_h = u32::from(render.metrics.cell_h.max(1));
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: bounds,
        color_argb: bg,
        radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
        border_width_px: 1,
        border_argb: swatches.border,
    })?;
    if focused && !disabled {
        let y1 = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let x1 = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
        ctx.push_chrome_op(DisplayOp::HairlineRule {
            x0: bounds.x,
            y0: y1,
            x1,
            y1,
            color_argb: render.tokens.focus_ring,
        })?;
    }
    let inner_w = bounds.width.saturating_sub(4);
    let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
    let pad_y = bounds.height.saturating_sub(cell_h) / 2;
    let text_rect = Rect::new(
        bounds.x.saturating_add(2),
        bounds
            .y
            .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
        inner_w,
        cell_h.min(bounds.height),
    );
    let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, fg, bg, text)?;
    let _ = ctx.register_hit(widget_id, RenderBand::GlyphGrid, bounds);
    Ok(())
}

/// Pushes one ARIA node when a mirror builder is present.
pub(crate) fn push_kit_aria(
    ctx: &mut PaintContext<'_>,
    widget_id: WidgetId,
    role: A11yRole,
    bounds: Rect,
    flags: A11yStateFlags,
    label: &str,
    value: &str,
) {
    if let Some(aria) = ctx.aria_mut() {
        let _ = aria.push_node(
            widget_id.0,
            None,
            role,
            bounds,
            flags,
            A11yLivePoliteness::Off,
            label,
            value,
            "",
        );
    }
}

/// Returns the primary foreground swatch for the active theme.
#[must_use]
pub(crate) fn kit_fg(ctx: &PaintContext<'_>) -> u32 {
    pn_sbc::theme_swatches(ctx.render().theme).fg_primary
}

/// Returns the muted foreground swatch for the active theme.
#[must_use]
pub(crate) fn kit_muted(ctx: &PaintContext<'_>) -> u32 {
    pn_sbc::theme_swatches(ctx.render().theme).fg_muted
}

/// Builds common focused/disabled ARIA flags.
#[must_use]
pub(crate) fn kit_flags(focused: bool, disabled: bool, extra: u16) -> A11yStateFlags {
    let mut flags = A11yStateFlags::default();
    if focused {
        flags = flags.with(A11yStateFlags::FOCUSED);
    }
    if disabled {
        flags = flags.with(A11yStateFlags::DISABLED);
    }
    if extra != 0 {
        flags = flags.with(extra);
    }
    flags
}
