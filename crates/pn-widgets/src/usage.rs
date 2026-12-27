//! Ambient token, USD spend, and circuit-breaker status badge widget.

use pn_core::{
    A11yNodeSpec, A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList,
};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SbcThemeId, build_theme_palette, sbc_safety_badge,
    theme_swatches,
};

/// Input telemetry rendered inside [`AmbientUsageBadge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageSnapshot {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_usd_micros: u64,
    pub task_usd_cap_micros: u64,
    pub breaker_state: String,
}

const fn is_bidi_or_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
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
    let breaker_clean: String = breaker_state
        .trim()
        .chars()
        .filter_map(|ch| {
            if is_bidi_or_invisible(ch) {
                None
            } else if ch.is_control() {
                Some(' ')
            } else {
                Some(ch)
            }
        })
        .collect();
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

    /// Paints the badge at glyph buffer offset `0`.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        self.paint_with_offset(bounds, theme, cvd_safe, 0, list)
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
            "open\u{202E}\u{2028}\u{E0041}\n\x1Btrip",
        );
        assert!(breaker_alert);
        assert!(label.ends_with("[OPEN  TRIP]"), "got label: {label}");
    }
}
