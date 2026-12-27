//! Accessible [`FidelityControlWidget`] slider implementing `A11yRole::Slider`.

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    FidelityControlState, FidelityMode, FidelityProfile, OverlayDispatcher, OverlayPaintToken,
    Rect, RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, theme_swatches};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};
use crate::thread::DensityProfile;
use crate::{clamp_u32_to_i32, sanitize_a11y_label};

/// Returns the non-color textual tier badge (`[F0]`–`[F5]`).
#[must_use]
pub const fn fidelity_tier_tag(tier: FidelityProfile) -> &'static str {
    match tier {
        FidelityProfile::Plain => "[F0]",
        FidelityProfile::Solid => "[F1]",
        FidelityProfile::Flat => "[F2]",
        FidelityProfile::Balanced => "[F3]",
        FidelityProfile::Layered => "[F4]",
        FidelityProfile::Optical => "[F5]",
    }
}

/// Interactive fidelity slider displaying requested tier, effective clamped tier, and mode tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FidelityControlWidget {
    a11y_id: u64,
    label: String,
    state: FidelityControlState,
    density: DensityProfile,
}

impl FidelityControlWidget {
    /// Creates a fidelity slider bound to `state` and `density`.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        state: FidelityControlState,
        density: DensityProfile,
    ) -> Self {
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            state,
            density,
        }
    }

    /// Borrows the current [`FidelityControlState`].
    #[must_use]
    pub const fn state(&self) -> &FidelityControlState {
        &self.state
    }

    /// Updates the displayed [`FidelityControlState`].
    pub const fn set_state(&mut self, state: FidelityControlState) {
        self.state = state;
    }

    /// Returns the active [`DensityProfile`].
    #[must_use]
    pub const fn density(&self) -> DensityProfile {
        self.density
    }

    /// Updates the active [`DensityProfile`].
    pub const fn set_density(&mut self, density: DensityProfile) {
        self.density = density;
    }

    /// Returns the user-requested fidelity tier.
    #[must_use]
    pub const fn requested_tier(&self) -> FidelityProfile {
        self.state.requested
    }

    /// Returns the active clamped fidelity tier.
    #[must_use]
    pub const fn effective_tier(&self) -> FidelityProfile {
        self.state.effective
    }

    /// Reports whether active clamps cap the requested tier.
    #[must_use]
    pub const fn is_clamped(&self) -> bool {
        (self.state.effective as u8) < (self.state.requested as u8)
    }

    /// Formats the non-color accessible status line (`[AUTO]`/`[PIN] [F3]`).
    #[must_use]
    pub fn status_text(&self) -> String {
        let mode_tag = match self.state.mode {
            FidelityMode::Auto => "[AUTO]",
            FidelityMode::Pinned(_) => "[PIN]",
        };
        if self.is_clamped() {
            format!(
                "{mode_tag} {} -> {} [CLAMP]",
                fidelity_tier_tag(self.state.requested),
                fidelity_tier_tag(self.state.effective)
            )
        } else {
            format!("{mode_tag} {}", fidelity_tier_tag(self.state.effective))
        }
    }

    /// Paints the slider track, `F0`–`F5` ticks, active thumb, and status via [`PaintContext`].
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        token: &OverlayPaintToken,
        ctx: &mut PaintContext<'_>,
    ) -> Result<(), DisplayListError> {
        let theme = ctx.render().theme;
        let swatches = theme_swatches(theme);
        let pad = self.density.padding_px();

        if theme.allows_elevation_shadow()
            && self.effective_tier().allows_shadows()
            && !ctx.is_safety_sealed()
        {
            ctx.push_band2_op(
                token,
                DisplayOp::ShadowRect {
                    rect: bounds,
                    spread_px: 1,
                    blur_px: 4,
                    radius_px: 0,
                    color_argb: 0x4400_0000,
                },
            )?;
        }

        // Panel border and inner fill.
        let outer_radius = self.state.effective.control_radius_px();
        let inner_radius = self.state.effective.inner_radius_px();
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: swatches.border,
                radius_px: outer_radius,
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
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: swatches.bg_recessed,
                radius_px: inner_radius,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        // Status glyph row.
        let status = self.status_text();
        let text_w = inner.width.saturating_sub(pad.saturating_mul(2));
        let cols = (text_w / (GLYPH_WIDTH as u32)).max(1).min(u16::MAX as u32) as u16;
        let pad_i32 = clamp_u32_to_i32(pad);
        if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&status) {
            ctx.push_band2_op(
                token,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(pad_i32),
                        inner.y.saturating_add(pad_i32),
                        text_w,
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: swatches.bg_recessed,
                    glyph_offset,
                    glyph_len,
                },
            )?;
        }

        // Track and six discrete tier ticks (F0..=F5).
        let track_x = inner.x.saturating_add(pad_i32);
        let track_y = inner
            .y
            .saturating_add(pad_i32)
            .saturating_add(GLYPH_HEIGHT as i32)
            .saturating_add(pad_i32);
        let track_w = inner.width.saturating_sub(pad.saturating_mul(2)).max(25);
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: Rect::new(track_x, track_y, track_w, 4),
                color_argb: swatches.border,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        let eff_idx = u32::from(self.state.effective.as_u8());
        let step_w = track_w / 5;
        for tick in 0u32..=5 {
            let tx = track_x.saturating_add(clamp_u32_to_i32(tick.saturating_mul(step_w)));
            let tick_color = if tick == eff_idx {
                swatches.accent
            } else if tick <= u32::from(self.state.requested.as_u8()) {
                swatches.fg_muted
            } else {
                swatches.border
            };
            let (tw, th, ty) = if tick == eff_idx {
                (10u32, 12u32, track_y.saturating_sub(4))
            } else {
                (4u32, 8u32, track_y.saturating_sub(2))
            };
            ctx.push_band2_op(
                token,
                DisplayOp::FillRect {
                    rect: Rect::new(tx, ty, tw, th),
                    color_argb: tick_color,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
        }

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::Overlay, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                &status,
                "",
            );
        }

        Ok(())
    }

    /// Paints the slider track, `F0`–`F5` ticks, active thumb, and non-color status text.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, false, 0);
        let overlays = OverlayDispatcher::new();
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
        let token = ctx.begin_band2_pass(&overlays)?;
        self.paint_with_context(bounds, &token, &mut ctx)
    }
}

impl A11yNodeSpec for FidelityControlWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Slider
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::{FidelityHostSnapshot, FidelityPolicyKernel, TierRange, validate_node_spec};

    fn sample_state(surface_range: TierRange, mode: FidelityMode) -> FidelityControlState {
        let snap = FidelityHostSnapshot {
            surface_range,
            ..FidelityHostSnapshot::default()
        };
        let mut engine = FidelityPolicyKernel::new(snap, 0);
        engine.set_mode(mode, 10)
    }

    #[test]
    fn fidelity_widget_exposes_slider_role_and_clamped_status() {
        let state = sample_state(TierRange::SBC, FidelityMode::Pinned(FidelityProfile::F5));
        let mut widget =
            FidelityControlWidget::new(88, "Visual Fidelity", state, DensityProfile::Spacious);
        assert!(validate_node_spec(&widget));
        assert_eq!(widget.a11y_role(), A11yRole::Slider);
        assert_eq!(widget.requested_tier(), FidelityProfile::F5);
        assert_eq!(widget.effective_tier(), FidelityProfile::F1);
        assert!(widget.is_clamped());
        assert_eq!(widget.status_text(), "[PIN] [F5] -> [F1] [CLAMP]");

        widget.set_density(DensityProfile::Compact);
        assert_eq!(widget.density(), DensityProfile::Compact);

        for theme in [
            SbcThemeId::PrangriDark,
            SbcThemeId::ShunyaDark,
            SbcThemeId::HcDark,
        ] {
            let mut list = SrxDisplayList::new();
            assert!(
                widget
                    .paint(Rect::new(10, 10, 260, 64), theme, &mut list)
                    .is_ok()
            );
            assert!(
                !list
                    .ops()
                    .iter()
                    .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
            );
        }
    }

    #[test]
    fn fidelity_widget_allows_non_safety_shadow_only_on_f3_plus_allowed_themes() {
        let state = sample_state(TierRange::DESKTOP_HW, FidelityMode::Auto);
        let widget =
            FidelityControlWidget::new(89, "Visual Fidelity", state, DensityProfile::Spacious);
        let mut dark = SrxDisplayList::new();
        assert!(
            widget
                .paint(Rect::new(0, 0, 260, 64), SbcThemeId::PrangriDark, &mut dark)
                .is_ok()
        );
        assert!(
            dark.ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        );

        let mut shunya = SrxDisplayList::new();
        assert!(
            widget
                .paint(
                    Rect::new(0, 0, 260, 64),
                    SbcThemeId::ShunyaDark,
                    &mut shunya
                )
                .is_ok()
        );
        assert!(
            !shunya
                .ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        );
    }

    #[test]
    fn fidelity_widget_emits_concentric_radii_and_three_density_modes() {
        let state_f3 = sample_state(
            TierRange::DESKTOP_HW,
            FidelityMode::Pinned(FidelityProfile::Balanced),
        );
        let widget_f3 = FidelityControlWidget::new(
            90,
            "Visual Fidelity",
            state_f3,
            DensityProfile::Comfortable,
        );
        let mut list_f3 = SrxDisplayList::new();
        assert!(
            widget_f3
                .paint(
                    Rect::new(0, 0, 260, 64),
                    SbcThemeId::PrangriDark,
                    &mut list_f3
                )
                .is_ok()
        );
        let radii_f3: Vec<u16> = list_f3
            .ops()
            .iter()
            .filter_map(|t| match t.op {
                DisplayOp::FillRect { radius_px, .. } => Some(radius_px),
                _ => None,
            })
            .take(2)
            .collect();
        assert_eq!(radii_f3, vec![10, 7]);

        let state_f1 = sample_state(TierRange::SBC, FidelityMode::Pinned(FidelityProfile::F1));
        let widget_f1 =
            FidelityControlWidget::new(91, "Visual Fidelity", state_f1, DensityProfile::Compact);
        let mut list_f1 = SrxDisplayList::new();
        assert!(
            widget_f1
                .paint(
                    Rect::new(0, 0, 260, 64),
                    SbcThemeId::PrangriDark,
                    &mut list_f1
                )
                .is_ok()
        );
        let radii_f1: Vec<u16> = list_f1
            .ops()
            .iter()
            .filter_map(|t| match t.op {
                DisplayOp::FillRect { radius_px, .. } => Some(radius_px),
                _ => None,
            })
            .take(2)
            .collect();
        assert_eq!(radii_f1, vec![3, 2]);

        assert_eq!(DensityProfile::Compact.padding_px(), 8);
        assert_eq!(DensityProfile::Spacious.padding_px(), 12);
        assert_eq!(DensityProfile::Comfortable.padding_px(), 20);
        assert_eq!(DensityProfile::Compact.row_height_px(), 48);
        assert_eq!(DensityProfile::Spacious.row_height_px(), 64);
        assert_eq!(DensityProfile::Comfortable.row_height_px(), 76);
        assert_eq!(DensityProfile::Compact.item_gap_px(), 4);
        assert_eq!(DensityProfile::Spacious.item_gap_px(), 8);
        assert_eq!(DensityProfile::Comfortable.item_gap_px(), 16);
        assert_eq!(DensityProfile::Compact.section_gap_px(), 12);
        assert_eq!(DensityProfile::Spacious.section_gap_px(), 24);
        assert_eq!(DensityProfile::Comfortable.section_gap_px(), 36);
        assert_eq!(DensityProfile::Compact.cycle(), DensityProfile::Spacious);
        assert_eq!(
            DensityProfile::Spacious.cycle(),
            DensityProfile::Comfortable
        );
        assert_eq!(DensityProfile::Comfortable.cycle(), DensityProfile::Compact);
    }

    #[test]
    fn fidelity_widget_sanitizes_a11y_label() {
        let state = sample_state(TierRange::SBC, FidelityMode::Auto);
        let widget = FidelityControlWidget::new(
            90,
            "Fidelity\x1b\u{202E}Slider\u{E0041}\u{3164}\u{200B}",
            state,
            DensityProfile::Compact,
        );
        assert_eq!(widget.a11y_label(), "FidelitySlider");

        let mut list = SrxDisplayList::new();
        let bounds = Rect::new(10, 10, u32::MAX, 64);
        assert!(
            widget
                .paint(bounds, SbcThemeId::PrangriDark, &mut list)
                .is_ok()
        );
        for tagged in list.ops() {
            if let DisplayOp::FillRect { rect, .. } = tagged.op {
                assert!(
                    rect.x >= bounds.x,
                    "tick x={} wrapped below bounds.x",
                    rect.x
                );
            }
        }
    }
}
