//! Sealed `SafetyCapsuleCard` banner and `10-foot` TV `TileWallboardWidget`.

use crate::{clamp_u32_to_i32, sanitize_a11y_label};
use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    NormalizedTileGrid, OverlayDispatcher, OverlayPaintToken, Rect, RenderBand, SrxDisplayList,
    TileSlot, WidgetId, oled_shift_px,
};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SafetyBadgePod, SbcThemeId, build_theme_palette,
    sbc_safety_badge, theme_swatches,
};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};

mod wallboard;

pub use wallboard::TileWallboardWidget;

/// Mandatory overscan safe margin along all four TV edges (`5%`).
pub const TV_OVERSCAN_PERCENT: u32 = 5;

/// Sharbh wire extension tag for provenance assurance cards (`PN-ASSURE-02`).
pub const ASSURANCE_CARD_EXT_TAG: u16 = 0x0008;

/// APCA-W3 `|Lc|` floor for body text (`PN-ASSURE-02`).
pub const APCA_BODY_FLOOR_LC: f64 = 60.0;

/// APCA-W3 `|Lc|` floor for sealed safety banners (`PN-ASSURE-02`).
pub const APCA_SAFETY_BANNER_FLOOR_LC: f64 = 75.0;

/// CVD-safe tone for `EXT_TAG_ASSURANCE_CARD` (`0x0008`) banners.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssuranceTone {
    Passed,
    ReviewNeeded,
    Blocked,
}

impl AssuranceTone {
    /// Returns the non-color textual prefix for this tone.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Passed => "[PASS]",
            Self::ReviewNeeded => "[REVIEW]",
            Self::Blocked => "[BLOCKED]",
        }
    }

    /// Maps this tone to its sealed `pn-sbc` [`RiskTier`].
    #[must_use]
    pub const fn risk_tier(self) -> RiskTier {
        match self {
            Self::Passed => RiskTier::Low,
            Self::ReviewNeeded => RiskTier::Medium,
            Self::Blocked => RiskTier::Blocked,
        }
    }

    /// Maps this tone to inline [`crate::composites::ToastSeverity`].
    #[must_use]
    pub const fn toast_severity(self) -> crate::composites::ToastSeverity {
        match self {
            Self::Passed => crate::composites::ToastSeverity::Pass,
            Self::ReviewNeeded => crate::composites::ToastSeverity::Warn,
            Self::Blocked => crate::composites::ToastSeverity::Fail,
        }
    }
}

/// Six-surface provenance banner model mapped from Sharbh `0x0008` (`PN-ASSURE-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuranceBannerModel {
    pub tone: AssuranceTone,
    pub title: String,
    pub summary: String,
    pub taint_origin_label: Option<String>,
    pub cvd_safe: bool,
    pub peer_supports_assurance_v1: bool,
}

impl AssuranceBannerModel {
    /// Builds a sanitized assurance banner model, validating any taint-origin label.
    pub fn new(
        tone: AssuranceTone,
        title: impl Into<String>,
        summary: impl Into<String>,
        taint_origin_label: Option<&str>,
        cvd_safe: bool,
        peer_supports_assurance_v1: bool,
    ) -> Result<Self, &'static str> {
        let origin = match taint_origin_label {
            Some(raw) => Some(pn_core::validate_taint_origin_label(raw)?.to_owned()),
            None => None,
        };
        Ok(Self {
            tone,
            title: sanitize_a11y_label(&title.into()),
            summary: sanitize_a11y_label(&summary.into()),
            taint_origin_label: origin,
            cvd_safe,
            peer_supports_assurance_v1,
        })
    }

    /// Reports whether the banner should render (omitted only for `N-1`/`N-4` peers).
    #[must_use]
    pub const fn should_render(&self) -> bool {
        self.peer_supports_assurance_v1
    }

    /// Converts this model into a sealed [`SafetyCapsuleCard`] when negotiated.
    #[must_use]
    pub fn to_safety_capsule(&self, a11y_id: u64) -> Option<SafetyCapsuleCard> {
        if !self.should_render() {
            return None;
        }
        let mut card = SafetyCapsuleCard::new(
            a11y_id,
            format!("{} {}", self.tone.tag(), self.title),
            self.summary.clone(),
            self.tone.risk_tier(),
            self.cvd_safe,
        );
        if let Some(ref origin) = self.taint_origin_label {
            card.taint_origin_label = Some(origin.clone());
        }
        Some(card)
    }

    /// Converts this model into an inline [`crate::composites::AlertBanner`] when negotiated.
    #[must_use]
    pub fn to_alert_banner(&self, widget_id: WidgetId) -> Option<crate::composites::AlertBanner> {
        if !self.should_render() {
            return None;
        }
        let msg = match &self.taint_origin_label {
            Some(origin) => format!("{} [origin: {origin}]", self.summary),
            None => self.summary.clone(),
        };
        Some(crate::composites::AlertBanner::new(
            widget_id,
            self.tone.toast_severity(),
            format!("{} {}", self.tone.tag(), self.title),
            msg,
        ))
    }

    /// Formats a surface-adapted text representation across all six `SurfaceProfile` targets.
    #[must_use]
    pub fn format_for_surface(&self, surface: SurfaceProfile) -> Option<String> {
        if !self.should_render() {
            return None;
        }
        let origin = self
            .taint_origin_label
            .as_deref()
            .map(|o| format!(" ({o})"))
            .unwrap_or_default();
        let out = match surface {
            SurfaceProfile::Desktop | SurfaceProfile::WebCanvas => {
                format!(
                    "{} {} — {}{origin}",
                    self.tone.tag(),
                    self.title,
                    self.summary
                )
            }
            SurfaceProfile::WebAria => {
                format!(
                    "Assurance {} {}: {}{origin}",
                    self.tone.tag(),
                    self.title,
                    self.summary
                )
            }
            SurfaceProfile::MobileTablet | SurfaceProfile::Sbc512MiB => {
                format!("{} {}{origin}", self.tone.tag(), self.title)
            }
            SurfaceProfile::Tv10Foot => format!("{} {}", self.tone.tag(), self.title),
        };
        Some(out)
    }

    /// Measures APCA-W3 `|Lc|` for the sealed `pn-sbc` badge colors on `theme`.
    #[must_use]
    pub fn safety_banner_apca_lc(&self, theme: SbcThemeId) -> f64 {
        let palette = build_theme_palette(theme);
        let badge = sbc_safety_badge(self.tone.risk_tier() as u32, self.cvd_safe);
        let bg = palette.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        f64::from(pn_core::apca_lc_abs_q16(fg, bg)) / 65_536.0
    }
}

/// Micro-hint shown when `Esc` is blocked inside an open sealed approval card (`VER-SURF-27`).
pub const APPROVAL_ESC_MICRO_HINT: &str =
    "Approval pending. Press Alt+A to minimize, or choose Allow or Deny.";

/// Non-color textual risk prefix rendered inside safety capsules.
#[must_use]
pub const fn risk_tier_tag(tier: RiskTier) -> &'static str {
    match tier {
        RiskTier::Low => "[LOW]",
        RiskTier::Medium => "[MED]",
        RiskTier::High => "[HIGH]",
        RiskTier::Blocked => "[BLKD]",
    }
}

/// Sealed high-contrast approval/warning banner locked against untrusted theme overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafetyCapsuleCard {
    a11y_id: u64,
    title: String,
    summary: String,
    risk_tier: RiskTier,
    cvd_safe: bool,
    minimized: bool,
    esc_hint_visible: bool,
    taint_origin_label: Option<String>,
}

impl SafetyCapsuleCard {
    /// Creates a new safety capsule card for the specified risk tier and CVD mode.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        title: impl Into<String>,
        summary: impl Into<String>,
        risk_tier: RiskTier,
        cvd_safe: bool,
    ) -> Self {
        let title_str = title.into();
        let summary_str = summary.into();
        Self {
            a11y_id,
            title: sanitize_a11y_label(&title_str),
            summary: sanitize_a11y_label(&summary_str),
            risk_tier,
            cvd_safe,
            minimized: false,
            esc_hint_visible: false,
            taint_origin_label: None,
        }
    }

    /// Attaches a validated printable-ASCII taint-origin label (`PN-ASSURE-03`).
    pub fn with_taint_origin_label(mut self, label: &str) -> Result<Self, &'static str> {
        let validated = pn_core::validate_taint_origin_label(label)?;
        self.taint_origin_label = Some(validated.to_owned());
        Ok(self)
    }

    /// Returns the validated taint-origin label, if attached.
    #[must_use]
    pub fn taint_origin_label(&self) -> Option<&str> {
        self.taint_origin_label.as_deref()
    }

    /// Reports whether the card is minimized to the non-stealing titlebar beacon (`Alt+A`).
    #[must_use]
    pub const fn is_minimized(&self) -> bool {
        self.minimized
    }

    /// Reports whether the `Esc`-blocked micro-hint line is currently visible.
    #[must_use]
    pub const fn is_esc_hint_visible(&self) -> bool {
        self.esc_hint_visible
    }

    /// Toggles minimized beacon state without approving or denying the pending action.
    pub fn toggle_minimize(&mut self) -> bool {
        self.minimized = !self.minimized;
        if self.minimized {
            self.esc_hint_visible = false;
        }
        self.minimized
    }

    /// Marks the `Esc`-blocked micro-hint visible and returns its ASD-STE100 text.
    pub fn handle_escape_blocked(&mut self) -> &'static str {
        self.esc_hint_visible = true;
        APPROVAL_ESC_MICRO_HINT
    }

    /// Resolves the sealed palette bank indices from `pn-sbc`.
    #[must_use]
    pub fn badge(&self) -> SafetyBadgePod {
        sbc_safety_badge(self.risk_tier as u32, self.cvd_safe)
    }

    /// Returns the card summary text.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Emits sealed border, fill, header, summary, and optional `Esc` hint via [`PaintContext`].
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        token: &OverlayPaintToken,
        ctx: &mut PaintContext<'_>,
    ) -> Result<String, DisplayListError> {
        if self.minimized {
            return Ok(String::new());
        }
        let theme = ctx.render().theme;
        let palette = build_theme_palette(theme);
        let badge = self.badge();
        let bg = palette.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(badge.border_lut_idx).unwrap_or(0xFFFF_D166);

        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: border,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            bounds.x.saturating_add(2),
            bounds.y.saturating_add(2),
            bounds.width.saturating_sub(4),
            bounds.height.saturating_sub(4),
        );
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        let mut glyph_text = String::new();
        let mut row_idx = 0i32;
        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;

        let header = format!("{} {}", risk_tier_tag(self.risk_tier), self.title);
        if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&header) {
            glyph_text.push_str(&header);
            ctx.push_band2_op(
                token,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset,
                    glyph_len,
                },
            )?;
            row_idx += 1;
        }

        if !self.summary.is_empty()
            && let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&self.summary)
        {
            glyph_text.push_str(&self.summary);
            ctx.push_band2_op(
                token,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset,
                    glyph_len,
                },
            )?;
            row_idx += 1;
        }

        if self.esc_hint_visible
            && let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(APPROVAL_ESC_MICRO_HINT)
        {
            glyph_text.push_str(APPROVAL_ESC_MICRO_HINT);
            ctx.push_band2_op(
                token,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset,
                    glyph_len,
                },
            )?;
        }

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::Overlay, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let desc = if self.esc_hint_visible {
                APPROVAL_ESC_MICRO_HINT
            } else {
                ""
            };
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default().with(A11yStateFlags::MODAL),
                A11yLivePoliteness::Assertive,
                &self.title,
                &self.summary,
                desc,
            );
        }
        Ok(glyph_text)
    }

    /// Emits sealed border, fill, header, summary, and optional `Esc` hint (zero blur/shadows).
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, self.cvd_safe, 0);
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
        let _ = self.paint_with_context(bounds, &token, &mut ctx)?;
        Ok(())
    }

    /// Paints the capsule starting glyph offsets at `glyph_offset` and returns concatenated glyph text.
    pub fn paint_with_offset(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        glyph_offset: u32,
        list: &mut SrxDisplayList,
    ) -> Result<String, DisplayListError> {
        if glyph_offset == 0 {
            let render = RenderContext::new(theme, SurfaceProfile::Desktop, self.cvd_safe, 0);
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
            return self.paint_with_context(bounds, &token, &mut ctx);
        }
        if self.minimized {
            return Ok(String::new());
        }
        let palette = build_theme_palette(theme);
        let badge = self.badge();
        let bg = palette.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(badge.border_lut_idx).unwrap_or(0xFFFF_D166);

        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: border,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            bounds.x.saturating_add(2),
            bounds.y.saturating_add(2),
            bounds.width.saturating_sub(4),
            bounds.height.saturating_sub(4),
        );
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        let mut glyph_text = String::new();
        let mut cursor = glyph_offset;
        let mut row_idx = 0i32;

        let header = format!("{} {}", risk_tier_tag(self.risk_tier), self.title);
        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;
        let header_len = header.len().min(u32::MAX as usize) as u32;
        glyph_text.push_str(&header);
        list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(4),
                    inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                    inner.width.saturating_sub(8),
                    GLYPH_HEIGHT as u32,
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: cursor,
                glyph_len: header_len,
            },
        )?;
        cursor = cursor.saturating_add(header_len);
        row_idx += 1;

        if !self.summary.is_empty() {
            let summary_len = self.summary.len().min(u32::MAX as usize) as u32;
            glyph_text.push_str(&self.summary);
            list.push(
                RenderBand::Overlay,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset: cursor,
                    glyph_len: summary_len,
                },
            )?;
            cursor = cursor.saturating_add(summary_len);
            row_idx += 1;
        }

        if self.esc_hint_visible {
            let hint_len = APPROVAL_ESC_MICRO_HINT.len().min(u32::MAX as usize) as u32;
            glyph_text.push_str(APPROVAL_ESC_MICRO_HINT);
            list.push(
                RenderBand::Overlay,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + row_idx * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset: cursor,
                    glyph_len: hint_len,
                },
            )?;
        }
        Ok(glyph_text)
    }
}

impl A11yNodeSpec for SafetyCapsuleCard {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::SafetyBanner
    }

    fn a11y_label(&self) -> &str {
        &self.title
    }
}

#[cfg(test)]
mod tests;
