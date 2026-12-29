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

/// Read-only `10-foot` TV wallboard widget enforcing `5%` overscan inset and OLED pixel shift.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileWallboardWidget {
    a11y_id: u64,
    label: String,
    grid: NormalizedTileGrid,
    oled_tick: u64,
}

impl TileWallboardWidget {
    /// Creates a TV wallboard wrapping a validated [`NormalizedTileGrid`].
    #[must_use]
    pub fn new(a11y_id: u64, label: impl Into<String>, grid: NormalizedTileGrid) -> Self {
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            grid,
            oled_tick: 0,
        }
    }

    /// Advances the OLED anti-burn-in tick counter by `1`.
    pub fn advance_oled_tick(&mut self) {
        self.oled_tick = self.oled_tick.saturating_add(1);
    }

    /// Returns the current OLED shift tick counter.
    #[must_use]
    pub const fn oled_tick(&self) -> u64 {
        self.oled_tick
    }

    /// Borrows the underlying [`NormalizedTileGrid`].
    #[must_use]
    pub const fn grid(&self) -> &NormalizedTileGrid {
        &self.grid
    }

    /// Mutably borrows the underlying [`NormalizedTileGrid`].
    pub fn grid_mut(&mut self) -> &mut NormalizedTileGrid {
        &mut self.grid
    }

    /// Computes the `5%` overscan-safe bounding rectangle inside `viewport`.
    #[must_use]
    pub fn safe_inset_rect(viewport: Rect) -> Rect {
        let inset_x = ((u64::from(viewport.width) * u64::from(TV_OVERSCAN_PERCENT)) / 100) as u32;
        let inset_y = ((u64::from(viewport.height) * u64::from(TV_OVERSCAN_PERCENT)) / 100) as u32;
        let dx = clamp_u32_to_i32(inset_x);
        let dy = clamp_u32_to_i32(inset_y);
        Rect::new(
            viewport.x.saturating_add(dx),
            viewport.y.saturating_add(dy),
            viewport.width.saturating_sub(inset_x.saturating_mul(2)),
            viewport.height.saturating_sub(inset_y.saturating_mul(2)),
        )
    }

    /// Computes pixel rects for every tile inside the `5%` inset, offset by OLED shift.
    #[must_use]
    pub fn tile_rects(&self, viewport: Rect) -> Vec<(TileSlot, Rect)> {
        let safe = Self::safe_inset_rect(viewport);
        let (dx, dy) = oled_shift_px(self.oled_tick, viewport.width, viewport.height);
        let cols = u32::from(self.grid.cols()).max(1);
        let rows = u32::from(self.grid.rows()).max(1);
        let cell_w = safe.width / cols;
        let cell_h = safe.height / rows;

        self.grid
            .tiles()
            .iter()
            .copied()
            .map(|tile| {
                let x_off = clamp_u32_to_i32(u32::from(tile.col).saturating_mul(cell_w));
                let y_off = clamp_u32_to_i32(u32::from(tile.row).saturating_mul(cell_h));
                let x = safe.x.saturating_add(dx).saturating_add(x_off);
                let y = safe.y.saturating_add(dy).saturating_add(y_off);
                let w = u32::from(tile.col_span).saturating_mul(cell_w);
                let h = u32::from(tile.row_span).saturating_mul(cell_h);
                (tile, Rect::new(x, y, w, h))
            })
            .collect()
    }

    /// Paints every tile with focus borders and `STALE` badges in `Chrome` via [`PaintContext`].
    pub fn paint_with_context(
        &self,
        viewport: Rect,
        ctx: &mut PaintContext<'_>,
    ) -> Result<usize, DisplayListError> {
        let theme = ctx.render().theme;
        let swatches = theme_swatches(theme);
        let focused = self.grid.focused();
        let rects = self.tile_rects(viewport);
        let stale_span = if rects.iter().any(|(tile, _)| tile.stale) {
            ctx.push_glyph_text("STALE")
        } else {
            None
        };
        let mut painted = 0usize;

        for (tile, rect) in &rects {
            let is_focused = focused == Some(tile.id);
            let border_color = if is_focused {
                swatches.accent
            } else {
                swatches.border
            };
            let bg_color = if tile.stale {
                swatches.fg_muted
            } else {
                swatches.bg_recessed
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: *rect,
                color_argb: border_color,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let inner = Rect::new(
                rect.x.saturating_add(2),
                rect.y.saturating_add(2),
                rect.width.saturating_sub(4),
                rect.height.saturating_sub(4),
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: inner,
                color_argb: bg_color,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            })?;
            if tile.stale
                && let Some((glyph_offset, glyph_len)) = stale_span
            {
                ctx.push_chrome_op(DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols: 5,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.bg_canvas,
                    bg_argb: bg_color,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            painted = painted.saturating_add(1);
        }

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::Chrome, viewport);
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                viewport,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (tile, rect) in &rects {
                let flags = if focused == Some(tile.id) {
                    A11yStateFlags::default().with(A11yStateFlags::FOCUSED)
                } else {
                    A11yStateFlags::default()
                };
                let value = if tile.stale { "STALE" } else { "" };
                let _ = aria.push_node(
                    self.a11y_id
                        .saturating_add(u64::from(tile.id))
                        .saturating_add(1),
                    Some(self.a11y_id),
                    A11yRole::Tile,
                    *rect,
                    flags,
                    A11yLivePoliteness::Off,
                    &format!("Tile {}", tile.id),
                    value,
                    "",
                );
            }
        }

        Ok(painted)
    }

    /// Paints every tile with focus borders and `STALE` badges, returning painted tile count.
    pub fn paint(
        &self,
        viewport: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Tv10Foot, false, 0);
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
        self.paint_with_context(viewport, &mut ctx)
    }
}

impl A11yNodeSpec for TileWallboardWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Tile
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_capsule_paints_summary_hint_and_gates_shadows() {
        let mut card = SafetyCapsuleCard::new(
            42,
            "Quarantine",
            "Bundle hazards stripped",
            RiskTier::High,
            true,
        );
        let _ = card.handle_escape_blocked();

        for theme in [
            SbcThemeId::SharbhDark,
            SbcThemeId::PrangriDark,
            SbcThemeId::ShunyaDark,
            SbcThemeId::HcDark,
            SbcThemeId::HcLight,
        ] {
            let mut list = SrxDisplayList::new();
            list.begin_sealed_safety();
            let text = card
                .paint_with_offset(Rect::new(0, 0, 480, 120), theme, 4, &mut list)
                .unwrap_or_else(|e| panic!("paint failed: {e}"));
            assert!(text.contains("[HIGH] Quarantine"));
            assert!(text.contains("Bundle hazards stripped"));
            assert!(text.contains(APPROVAL_ESC_MICRO_HINT));
            assert!(
                !list
                    .ops()
                    .iter()
                    .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
            );
            let slabs = list
                .ops()
                .iter()
                .filter(|t| matches!(t.op, DisplayOp::GlyphSlab { .. }))
                .count();
            assert_eq!(slabs, 3);
        }
    }

    #[test]
    fn safety_capsule_strips_control_and_bidi_chars_and_overscan_uses_u64() {
        let card = SafetyCapsuleCard::new(
            1,
            "Allow\x1b[31m\u{202E}Exec",
            "Run\u{200B}cmd\u{E0041}",
            RiskTier::High,
            false,
        );
        assert_eq!(card.a11y_label(), "Allow[31mExec");
        assert_eq!(card.summary(), "Runcmd");

        let huge = Rect::new(0, 0, 1_000_000_000, 1_000_000_000);
        let inset = TileWallboardWidget::safe_inset_rect(huge);
        assert_eq!(inset.x, 50_000_000);
        assert_eq!(inset.y, 50_000_000);
        assert_eq!(inset.width, 900_000_000);
        assert_eq!(inset.height, 900_000_000);

        let Ok(grid) = NormalizedTileGrid::new(1, 1, vec![]) else {
            panic!("empty 1x1 grid must succeed");
        };
        let wallboard =
            TileWallboardWidget::new(2, "Wall\x1b[31m\u{202E}Board\u{E0041}\u{3164}", grid);
        assert_eq!(wallboard.a11y_label(), "Wall[31mBoard");

        let Ok(two_col) = NormalizedTileGrid::new(
            2,
            2,
            vec![
                TileSlot {
                    id: 1,
                    col: 0,
                    row: 0,
                    col_span: 1,
                    row_span: 1,
                    stale: false,
                },
                TileSlot {
                    id: 2,
                    col: 1,
                    row: 1,
                    col_span: 1,
                    row_span: 1,
                    stale: false,
                },
            ],
        ) else {
            panic!("2x2 grid must succeed");
        };
        let huge_board = TileWallboardWidget::new(3, "Wallboard", two_col);
        let rects = huge_board.tile_rects(Rect::new(0, 0, u32::MAX, u32::MAX));
        assert_eq!(rects.len(), 2);
        assert!(rects[1].1.x >= rects[0].1.x);
        assert!(rects[1].1.y >= rects[0].1.y);
    }

    #[test]
    fn pn_assure_03_safety_capsule_validates_taint_origin_label_and_strips_vs() {
        let card = SafetyCapsuleCard::new(
            7,
            "Approve\u{FE00}Write\u{E0100}",
            "Target\u{FE0F}file\u{FFF9}x",
            RiskTier::High,
            true,
        );
        assert_eq!(card.a11y_label(), "ApproveWrite");
        assert_eq!(card.summary(), "Targetfilex");
        assert_eq!(card.taint_origin_label(), None);

        let labeled = card.clone().with_taint_origin_label("mcp:github/pr-42");
        assert!(labeled.is_ok());
        assert_eq!(
            labeled
                .ok()
                .and_then(|c| c.taint_origin_label().map(str::to_owned)),
            Some("mcp:github/pr-42".to_owned())
        );

        assert!(card.clone().with_taint_origin_label("").is_err());
        assert!(
            card.clone()
                .with_taint_origin_label("bad\u{202E}src")
                .is_err()
        );
        assert!(card.with_taint_origin_label(&"x".repeat(129)).is_err());
    }

    #[test]
    fn pn_assure_02_assurance_banner_tones_apca_and_six_surface_degradation() {
        let omitted = AssuranceBannerModel::new(
            AssuranceTone::Passed,
            "Verified",
            "All checks passed",
            None,
            true,
            false,
        )
        .ok();
        assert!(omitted.is_some());
        if let Some(m) = omitted {
            assert!(!m.should_render());
            assert!(m.to_safety_capsule(1).is_none());
            assert!(m.to_alert_banner(WidgetId(1)).is_none());
            assert!(m.format_for_surface(SurfaceProfile::Desktop).is_none());
        }

        let surfaces = [
            SurfaceProfile::Desktop,
            SurfaceProfile::WebCanvas,
            SurfaceProfile::WebAria,
            SurfaceProfile::MobileTablet,
            SurfaceProfile::Tv10Foot,
            SurfaceProfile::Sbc512MiB,
        ];
        for tone in [
            AssuranceTone::Passed,
            AssuranceTone::ReviewNeeded,
            AssuranceTone::Blocked,
        ] {
            let Ok(model) = AssuranceBannerModel::new(
                tone,
                "Gate",
                "Checked policy",
                Some("mcp:github/pr-7"),
                true,
                true,
            ) else {
                panic!("valid model must succeed");
            };
            assert!(model.to_safety_capsule(9).is_some());
            assert!(model.to_alert_banner(WidgetId(9)).is_some());
            for surface in surfaces {
                let text = model.format_for_surface(surface).unwrap_or_default();
                assert!(text.contains(tone.tag()), "missing tag on {surface:?}");
            }
            for theme in [SbcThemeId::SharbhDark, SbcThemeId::SharbhLight] {
                let lc = model.safety_banner_apca_lc(theme);
                assert!(
                    lc >= APCA_BODY_FLOOR_LC,
                    "tone {tone:?} theme {theme:?} APCA {lc:.1} < {APCA_BODY_FLOOR_LC}"
                );
                if tone == AssuranceTone::Blocked {
                    assert!(
                        lc >= APCA_SAFETY_BANNER_FLOOR_LC,
                        "blocked banner theme {theme:?} APCA {lc:.1} < {APCA_SAFETY_BANNER_FLOOR_LC}"
                    );
                }
            }
        }
    }
}
