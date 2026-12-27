//! Ambient token, USD spend, and circuit-breaker status badge widget.

use crate::sanitize_inline_text;
use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SbcThemeId, build_theme_palette, sbc_safety_badge,
    theme_swatches,
};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};

/// Input telemetry rendered inside [`AmbientUsageBadge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageSnapshot {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_usd_micros: u64,
    pub task_usd_cap_micros: u64,
    pub breaker_state: String,
}

/// Formats a compact ambient token, USD spend, and circuit-breaker status badge.
///
/// Returns `(label, alert)` where `alert` is `true` when spend reaches `>= 80%`
/// of `task_usd_cap_micros` or `breaker_state` is not `"closed"`, `"ok"`, or `"normal"`.
#[must_use]
pub fn format_ambient_usage_badge(
    prompt_tokens: u64,
    completion_tokens: u64,
    total_usd_micros: u64,
    task_usd_cap_micros: u64,
    breaker_state: &str,
) -> (String, bool) {
    let total_tok = prompt_tokens.saturating_add(completion_tokens);
    let tok_str = if total_tok >= 1_000_000 {
        format!(
            "{}.{}M tok",
            total_tok / 1_000_000,
            (total_tok % 1_000_000) / 100_000
        )
    } else if total_tok >= 1_000 {
        format!("{}.{}k tok", total_tok / 1_000, (total_tok % 1_000) / 100)
    } else {
        format!("{total_tok} tok")
    };
    let spend_cents = total_usd_micros / 10_000;
    let spend_str = format!("${}.{:02}", spend_cents / 100, spend_cents % 100);
    let budget_part = if task_usd_cap_micros > 0 {
        let cap_cents = task_usd_cap_micros / 10_000;
        format!("{spend_str}/${}.{:02}", cap_cents / 100, cap_cents % 100)
    } else {
        spend_str
    };
    let near_cap = task_usd_cap_micros > 0
        && u128::from(total_usd_micros) * 100 >= u128::from(task_usd_cap_micros) * 80;
    let breaker_clean = sanitize_inline_text(breaker_state.trim());
    let breaker_trim = breaker_clean.trim();
    let breaker_ok = breaker_trim.is_empty()
        || breaker_trim.eq_ignore_ascii_case("closed")
        || breaker_trim.eq_ignore_ascii_case("ok")
        || breaker_trim.eq_ignore_ascii_case("normal");
    let alert = near_cap || !breaker_ok;
    let label = if !breaker_ok {
        format!(
            "{tok_str} · {budget_part} [{}]",
            breaker_trim.to_ascii_uppercase()
        )
    } else {
        format!("{tok_str} · {budget_part}")
    };
    (label, alert)
}

/// Retained header badge displaying live token, cost, and circuit-breaker status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmbientUsageBadge {
    a11y_id: u64,
    snapshot: UsageSnapshot,
    label: String,
    alert: bool,
}

impl AmbientUsageBadge {
    /// Creates a usage badge formatted from `snapshot`.
    #[must_use]
    pub fn new(a11y_id: u64, snapshot: UsageSnapshot) -> Self {
        let (label, alert) = format_ambient_usage_badge(
            snapshot.prompt_tokens,
            snapshot.completion_tokens,
            snapshot.total_usd_micros,
            snapshot.task_usd_cap_micros,
            &snapshot.breaker_state,
        );
        Self {
            a11y_id,
            snapshot,
            label,
            alert,
        }
    }

    /// Replaces the snapshot and recomputes the formatted label and alert flag.
    pub fn update(&mut self, snapshot: UsageSnapshot) {
        let (label, alert) = format_ambient_usage_badge(
            snapshot.prompt_tokens,
            snapshot.completion_tokens,
            snapshot.total_usd_micros,
            snapshot.task_usd_cap_micros,
            &snapshot.breaker_state,
        );
        self.snapshot = snapshot;
        self.label = label;
        self.alert = alert;
    }

    /// Returns the formatted badge text.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns `true` when spend or circuit-breaker status triggers an alert.
    #[must_use]
    pub const fn is_alert(&self) -> bool {
        self.alert
    }

    /// Borrows the current usage snapshot.
    #[must_use]
    pub const fn snapshot(&self) -> &UsageSnapshot {
        &self.snapshot
    }

    /// Paints border, fill, and glyph slab through [`PaintContext`].
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        ctx: &mut PaintContext<'_>,
    ) -> Result<(), DisplayListError> {
        let theme = ctx.render().theme;
        let cvd_safe = ctx.render().cvd_safe;
        let swatches = theme_swatches(theme);
        let (bg, fg, border) = if self.alert {
            let palette = build_theme_palette(theme);
            let badge = sbc_safety_badge(RiskTier::High as u32, cvd_safe);
            (
                palette
                    .get(badge.bg_lut_idx)
                    .unwrap_or(swatches.bg_recessed),
                palette.get(badge.fg_lut_idx).unwrap_or(swatches.fg_primary),
                palette.get(badge.border_lut_idx).unwrap_or(swatches.border),
            )
        } else {
            (swatches.bg_recessed, swatches.fg_primary, swatches.border)
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: border,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.badge_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner = Rect::new(
            bounds.x.saturating_add(1),
            bounds.y.saturating_add(1),
            bounds.width.saturating_sub(2),
            bounds.height.saturating_sub(2),
        );
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: inner,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS
                .badge_radius_px
                .saturating_sub(1),
            border_width_px: 0,
            border_argb: 0,
        })?;

        if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&self.label) {
            let cols = (inner.width / (GLYPH_WIDTH as u32))
                .max(1)
                .min(u16::MAX as u32) as u16;
            ctx.push_glyph_op(DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(2),
                    inner.y,
                    inner.width.saturating_sub(4),
                    inner.height.min(GLYPH_HEIGHT as u32),
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: inner.height.min(GLYPH_HEIGHT as u32).max(1) as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset,
                glyph_len,
            })?;
        }

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::Chrome, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let live = if self.alert {
                A11yLivePoliteness::Polite
            } else {
                A11yLivePoliteness::Off
            };
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default(),
                live,
                &self.label,
                "",
                "",
            );
        }
        Ok(())
    }

    /// Paints the badge at glyph buffer offset `0`.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, cvd_safe, 0);
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut ctx = PaintContext::new(
            list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        self.paint_with_context(bounds, &mut ctx)
    }

    /// Paints border, fill, and glyph slab using the provided glyph buffer offset.
    pub fn paint_with_offset(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        glyph_offset: u32,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let swatches = theme_swatches(theme);
        let (bg, fg, border) = if self.alert {
            let palette = build_theme_palette(theme);
            let badge = sbc_safety_badge(RiskTier::High as u32, cvd_safe);
            (
                palette
                    .get(badge.bg_lut_idx)
                    .unwrap_or(swatches.bg_recessed),
                palette.get(badge.fg_lut_idx).unwrap_or(swatches.fg_primary),
                palette.get(badge.border_lut_idx).unwrap_or(swatches.border),
            )
        } else {
            (swatches.bg_recessed, swatches.fg_primary, swatches.border)
        };

        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: border,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.badge_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            bounds.x.saturating_add(1),
            bounds.y.saturating_add(1),
            bounds.width.saturating_sub(2),
            bounds.height.saturating_sub(2),
        );
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS
                    .badge_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;
        let char_len = self.label.len().min(u32::MAX as usize) as u32;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(2),
                    inner.y,
                    inner.width.saturating_sub(4),
                    inner.height.min(GLYPH_HEIGHT as u32),
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: inner.height.min(GLYPH_HEIGHT as u32).max(1) as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset,
                glyph_len: char_len,
            },
        )
    }
}

impl A11yNodeSpec for AmbientUsageBadge {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        if self.alert {
            A11yRole::SafetyBanner
        } else {
            A11yRole::Pane
        }
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_cap_avoids_u64_saturation_false_positive_and_sanitizes_breaker() {
        let cap = u64::MAX / 50;
        let spend = u64::MAX / 90;
        let (_label, alert) = format_ambient_usage_badge(10, 5, spend, cap, "closed");
        assert!(
            !alert,
            "55% of large cap must not saturate into false alert"
        );

        let (label, breaker_alert) = format_ambient_usage_badge(
            10,
            5,
            0,
            1_000_000,
            "open\u{202E}\u{2028}\u{E0041}\n\x1Btrip\u{3164}",
        );
        assert!(breaker_alert);
        assert!(label.ends_with("[OPEN  TRIP]"), "got label: {label}");
    }
}
