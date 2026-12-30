//! Ten-foot tile wallboard widget.

use super::*;

/// Read-only `10-foot` TV wallboard widget enforcing `5%` overscan inset and OLED pixel shift.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TileWallboardWidget {
    pub(super) a11y_id: u64,
    pub(super) label: String,
    pub(super) grid: NormalizedTileGrid,
    pub(super) oled_tick: u64,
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
