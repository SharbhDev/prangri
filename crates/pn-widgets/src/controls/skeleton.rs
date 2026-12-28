//! Static `0 Hz` [`SkeletonPlaceholder`] loading indicator (`ADR-0010`, `M3B` Batch 9).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetId, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::PaintContext;

/// Hard upper bound on placeholder rows drawn inside one [`SkeletonPlaceholder`].
pub const MAX_SKELETON_ROWS: usize = 12;

/// Hard upper bound on UTF-8 bytes retained for skeleton status labels.
pub const MAX_SKELETON_LABEL_BYTES: usize = 128;

const STAGGERED_BPS: [u16; 6] = [8_500, 6_800, 9_200, 5_500, 7_600, 6_200];

fn sanitize_skeleton_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SKELETON_LABEL_BYTES {
        let mut end = MAX_SKELETON_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Visual layout pattern for [`SkeletonPlaceholder`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonVariant {
    #[default]
    Lines,
    Card,
    TableRows,
    MediaRow,
}

/// Non-animated deterministic loading skeleton (`0` timers, `0 Hz`, `0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonPlaceholder {
    widget_id: WidgetId,
    label: String,
    variant: SkeletonVariant,
    rows: usize,
    active: bool,
}

impl SkeletonPlaceholder {
    /// Creates an active [`SkeletonPlaceholder`] clamped to `1..=MAX_SKELETON_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        variant: SkeletonVariant,
        rows: usize,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_skeleton_label(&label.into()),
            variant,
            rows: rows.clamp(1, MAX_SKELETON_ROWS),
            active: true,
        }
    }

    /// Returns the deterministic staggered bar width in basis points (`0..=10_000`).
    #[must_use]
    pub const fn row_width_bps(idx: usize) -> u16 {
        STAGGERED_BPS[idx % STAGGERED_BPS.len()]
    }

    /// Shows or hides the skeleton output.
    #[must_use]
    pub const fn with_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the layout variant.
    #[must_use]
    pub const fn variant(&self) -> SkeletonVariant {
        self.variant
    }

    /// Returns the row count.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// Reports whether the skeleton emits placeholder geometry and status ARIA.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Toggles whether the skeleton is active.
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// Emits static recessed placeholder bars and `Status` ARIA when active (`0 Hz`).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.active || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: swatches.border,
        })?;

        let inner_w = bounds.width.saturating_sub(8);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut cursor_y = bounds.y.saturating_add(4);

        if inner_w > 0 && cursor_y < bottom {
            let th = cell_h.min(bottom.saturating_sub(cursor_y) as u32);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let text = if self.label.is_empty() {
                "[LOADING]".to_owned()
            } else {
                format!("[LOADING] {}", self.label)
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cursor_y, inner_w, th),
                cols,
                1,
                swatches.fg_muted,
                bg,
                &text,
            )?;
            cursor_y = cursor_y.saturating_add(i32::try_from(th.saturating_add(4)).unwrap_or(0));
        }

        let bar_x = if matches!(self.variant, SkeletonVariant::MediaRow) && inner_w >= 32 {
            let av_dim = 20u32.min(bottom.saturating_sub(cursor_y).max(0) as u32);
            if av_dim >= 4 {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(bounds.x.saturating_add(4), cursor_y, av_dim, av_dim),
                    color_argb: swatches.bg_recessed,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
            bounds
                .x
                .saturating_add(i32::try_from(av_dim.saturating_add(10)).unwrap_or(i32::MAX))
        } else {
            bounds.x.saturating_add(4)
        };
        let bar_zone_w = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
            .saturating_sub(bar_x)
            .saturating_sub(4)
            .max(0) as u32;

        if matches!(self.variant, SkeletonVariant::Card) && bar_zone_w > 0 && cursor_y < bottom {
            let hdr_h = (cell_h.saturating_add(6)).min(bottom.saturating_sub(cursor_y) as u32);
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(bar_x, cursor_y, bar_zone_w, hdr_h),
                color_argb: swatches.bg_recessed,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            })?;
            cursor_y = cursor_y.saturating_add(i32::try_from(hdr_h.saturating_add(6)).unwrap_or(0));
        }

        let bar_h = 8u32;
        let step_h = bar_h.saturating_add(6);
        for idx in 0..self.rows {
            let avail_i32 = bottom.saturating_sub(cursor_y);
            if avail_i32 <= 0 || bar_zone_w == 0 {
                break;
            }
            let h = bar_h.min(avail_i32 as u32);
            if matches!(self.variant, SkeletonVariant::TableRows) && bar_zone_w >= 24 {
                let c1 = bar_zone_w / 3;
                let c2 = bar_zone_w / 3;
                let gap = 4u32;
                let w1 = c1.saturating_sub(gap).max(1);
                let w2 = c2.saturating_sub(gap).max(1);
                let w3 = bar_zone_w.saturating_sub(c1.saturating_add(c2)).max(1);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(bar_x, cursor_y, w1, h),
                    color_argb: swatches.bg_recessed,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(
                        bar_x.saturating_add(i32::try_from(c1).unwrap_or(i32::MAX)),
                        cursor_y,
                        w2,
                        h,
                    ),
                    color_argb: swatches.bg_recessed,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(
                        bar_x.saturating_add(
                            i32::try_from(c1.saturating_add(c2)).unwrap_or(i32::MAX),
                        ),
                        cursor_y,
                        w3,
                        h,
                    ),
                    color_argb: swatches.bg_recessed,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            } else {
                let w = ((u64::from(bar_zone_w) * u64::from(Self::row_width_bps(idx))) / 10_000)
                    .max(1)
                    .min(u64::from(bar_zone_w)) as u32;
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(bar_x, cursor_y, w, h),
                    color_argb: swatches.bg_recessed,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
            cursor_y = cursor_y.saturating_add(i32::try_from(step_h).unwrap_or(0));
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Polite,
                &self.label,
                "Loading",
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for SkeletonPlaceholder {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
