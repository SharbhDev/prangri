//! Sealed `SafetyCapsuleCard` banner and `10-foot` TV `TileWallboardWidget`.

use pn_core::{
    A11yNodeSpec, A11yRole, DisplayListError, DisplayOp, NormalizedTileGrid, Rect, RenderBand,
    SrxDisplayList, TileSlot, oled_shift_px,
};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SafetyBadgePod, SbcThemeId, build_theme_palette,
    sbc_safety_badge, theme_swatches,
};

fn sanitize_safety_text(input: &str) -> String {
    input
        .chars()
        .filter(|&c| {
            !c.is_control()
                && !matches!(
                    c,
                    '\u{00AD}'
                        | '\u{034F}'
                        | '\u{061C}'
                        | '\u{115F}'..='\u{1160}'
                        | '\u{17B4}'..='\u{17B5}'
                        | '\u{180E}'
                        | '\u{200B}'..='\u{200F}'
                        | '\u{202A}'..='\u{202E}'
                        | '\u{2060}'..='\u{206F}'
                        | '\u{3164}'
                        | '\u{FEFF}'
                        | '\u{FFA0}'
                        | '\u{E0000}'..='\u{E007F}'
                )
        })
        .collect()
}

/// Mandatory overscan safe margin along all four TV edges (`5%`).
pub const TV_OVERSCAN_PERCENT: u32 = 5;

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
            title: sanitize_safety_text(&title_str),
            summary: sanitize_safety_text(&summary_str),
            risk_tier,
            cvd_safe,
            minimized: false,
            esc_hint_visible: false,
        }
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

    /// Emits shadow (when permitted by theme), sealed border, fill, header, summary, and optional `Esc` hint.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let _ = self.paint_with_offset(bounds, theme, 0, list)?;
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
        if self.minimized {
            return Ok(String::new());
        }
        let palette = build_theme_palette(theme);
        let badge = self.badge();
        let bg = palette.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(badge.border_lut_idx).unwrap_or(0xFFFF_D166);

        if theme.allows_elevation_shadow() {
            list.push(
                RenderBand::Overlay,
                DisplayOp::ShadowRect {
                    rect: bounds,
                    spread_px: 2,
                    blur_px: 6,
                    color_argb: 0x8800_0000,
                },
            )?;
        }
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: border,
                radius_px: 4,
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
                radius_px: 3,
            },
        )?;

        let mut glyph_text = String::new();
        let mut cursor = glyph_offset;
        let mut row_idx = 0i32;

        let header = format!("{} {}", risk_tier_tag(self.risk_tier), self.title);
        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;
        let header_len = header.chars().count().min(u32::MAX as usize) as u32;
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
            let summary_len = self.summary.chars().count().min(u32::MAX as usize) as u32;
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
            let hint_len = APPROVAL_ESC_MICRO_HINT
                .chars()
                .count()
                .min(u32::MAX as usize) as u32;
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
        Self {
            a11y_id,
            label: label.into(),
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
        let dx = i32::try_from(inset_x).unwrap_or(i32::MAX);
        let dy = i32::try_from(inset_y).unwrap_or(i32::MAX);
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
                let x = safe
                    .x
                    .saturating_add(dx)
                    .saturating_add((u32::from(tile.col).saturating_mul(cell_w)) as i32);
                let y = safe
                    .y
                    .saturating_add(dy)
                    .saturating_add((u32::from(tile.row).saturating_mul(cell_h)) as i32);
                let w = u32::from(tile.col_span).saturating_mul(cell_w);
                let h = u32::from(tile.row_span).saturating_mul(cell_h);
                (tile, Rect::new(x, y, w, h))
            })
            .collect()
    }

    /// Paints every tile with focus borders and `STALE` badges, returning painted tile count.
    pub fn paint(
        &self,
        viewport: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let swatches = theme_swatches(theme);
        let focused = self.grid.focused();
        let rects = self.tile_rects(viewport);
        let mut painted = 0usize;

        for (tile, rect) in rects {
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
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect,
                    color_argb: border_color,
                    radius_px: 4,
                },
            )?;
            let inner = Rect::new(
                rect.x.saturating_add(2),
                rect.y.saturating_add(2),
                rect.width.saturating_sub(4),
                rect.height.saturating_sub(4),
            );
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: inner,
                    color_argb: bg_color,
                    radius_px: 3,
                },
            )?;
            if tile.stale {
                list.push(
                    RenderBand::Overlay,
                    DisplayOp::GlyphSlab {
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
                        glyph_offset: 0,
                        glyph_len: 5,
                    },
                )?;
            }
            painted = painted.saturating_add(1);
        }

        Ok(painted)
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
            SbcThemeId::ShunyaDark,
            SbcThemeId::HcDark,
            SbcThemeId::HcLight,
        ] {
            let mut list = SrxDisplayList::new();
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
    }
}
