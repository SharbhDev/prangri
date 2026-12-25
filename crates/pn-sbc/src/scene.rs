//! `W2` four-pane responsive `SbcScene` compositor with sealed `SafetyBadgePod` header bar.

use crate::abi::{
    DamageRect, LayoutMetricsPod, RiskTier, SafetyBadgePod, SbcFormat, WorkspaceKind,
    sbc_blitter_within_1080p_cap, sbc_idle_timer_count, sbc_layout_metrics, sbc_safety_badge,
    sbc_swap_can_write_slot,
};
use crate::blitter::{BlitError, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor, SbcFramebuffer};
use crate::color::{C8Palette, pack_rgb565};
use crate::font::glyph_8x16;
use crate::grid::{Cell, DirtyGrid};

/// Fixed pane slots in the `W2` four-pane layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneId {
    Rail = 0,
    Editor = 1,
    Diff = 2,
    Terminal = 3,
}

/// Per-frame telemetry emitted by [`SbcScene::render_dirty`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameStats {
    pub panes_repainted: u32,
    pub cells_repainted: u32,
    pub damage_rects: usize,
    pub badge_repainted: bool,
    pub idle_timers: u32,
}

/// Responsive multi-pane retained compositor honoring `LayoutMetricsPod` and `SafetyBadgePod`.
#[derive(Clone, Debug)]
pub struct SbcScene {
    width: u32,
    height: u32,
    metrics: LayoutMetricsPod,
    workspace: WorkspaceKind,
    badge: SafetyBadgePod,
    badge_dirty_frames: u8,
    panes: [Option<DirtyGrid>; 4],
}

impl SbcScene {
    /// Builds a non-overlapping responsive scene strictly within `1080p` and `>= 32 x 32`.
    pub fn new(
        width: u32,
        height: u32,
        workspace: WorkspaceKind,
        risk_tier: RiskTier,
        cvd_safe: bool,
        fg: PixelColor,
        bg: PixelColor,
    ) -> Result<Self, BlitError> {
        if !sbc_blitter_within_1080p_cap(width, height) || width < 32 || height < 32 {
            return Err(BlitError::OutOfBounds);
        }
        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let gh = u32::try_from(GLYPH_HEIGHT).map_err(|_| BlitError::SizeOverflow)?;
        let metrics = sbc_layout_metrics(width);
        let badge = sbc_safety_badge(risk_tier as u32, cvd_safe);
        let fill = Cell::new(' ', fg, bg);

        let total_cols = width / gw;
        let body_rows = (height - gh) / gh;
        let mut panes: [Option<DirtyGrid>; 4] = [None, None, None, None];

        if body_rows > 0 && total_cols > 0 {
            if metrics.left_rail_open != 0 && total_cols >= 16 {
                let rail_cols = (total_cols / 5).max(4);
                let right_cols = total_cols - rail_cols;
                let right_x = rail_cols * gw;
                panes[PaneId::Rail as usize] =
                    Some(DirtyGrid::new(0, gh, rail_cols, body_rows, fill)?);

                if body_rows >= 2 {
                    let top_rows = (body_rows * 2) / 3;
                    let top_rows = top_rows.max(1).min(body_rows - 1);
                    let bottom_rows = body_rows - top_rows;
                    let editor_cols = (right_cols / 2).max(1);
                    let diff_cols = right_cols - editor_cols;
                    panes[PaneId::Editor as usize] =
                        Some(DirtyGrid::new(right_x, gh, editor_cols, top_rows, fill)?);
                    if diff_cols > 0 {
                        panes[PaneId::Diff as usize] = Some(DirtyGrid::new(
                            right_x + editor_cols * gw,
                            gh,
                            diff_cols,
                            top_rows,
                            fill,
                        )?);
                    }
                    panes[PaneId::Terminal as usize] = Some(DirtyGrid::new(
                        right_x,
                        gh + top_rows * gh,
                        right_cols,
                        bottom_rows,
                        fill,
                    )?);
                } else {
                    let editor_cols = (right_cols / 2).max(1);
                    let diff_cols = right_cols - editor_cols;
                    panes[PaneId::Editor as usize] =
                        Some(DirtyGrid::new(right_x, gh, editor_cols, 1, fill)?);
                    if diff_cols > 0 {
                        panes[PaneId::Diff as usize] = Some(DirtyGrid::new(
                            right_x + editor_cols * gw,
                            gh,
                            diff_cols,
                            1,
                            fill,
                        )?);
                    }
                }
            } else if body_rows >= 2 {
                let top_rows = (body_rows * 2) / 3;
                let top_rows = top_rows.max(1).min(body_rows - 1);
                let bottom_rows = body_rows - top_rows;
                panes[PaneId::Editor as usize] =
                    Some(DirtyGrid::new(0, gh, total_cols, top_rows, fill)?);
                panes[PaneId::Terminal as usize] = Some(DirtyGrid::new(
                    0,
                    gh + top_rows * gh,
                    total_cols,
                    bottom_rows,
                    fill,
                )?);
            } else {
                panes[PaneId::Editor as usize] = Some(DirtyGrid::new(0, gh, total_cols, 1, fill)?);
            }
        }

        Ok(Self {
            width,
            height,
            metrics,
            workspace,
            badge,
            badge_dirty_frames: 2,
            panes,
        })
    }

    /// Returns the responsive layout metrics computed at creation time.
    #[must_use]
    pub const fn metrics(&self) -> LayoutMetricsPod {
        self.metrics
    }

    /// Returns the workspace layout mode.
    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    /// Returns the active sealed Safety Capsule badge descriptor.
    #[must_use]
    pub const fn safety_badge(&self) -> SafetyBadgePod {
        self.badge
    }

    /// Borrows a pane grid if present at the active breakpoint.
    #[must_use]
    pub fn pane(&self, id: PaneId) -> Option<&DirtyGrid> {
        self.panes[id as usize].as_ref()
    }

    /// Mutably borrows a pane grid if present at the active breakpoint.
    #[must_use]
    pub fn pane_mut(&mut self, id: PaneId) -> Option<&mut DirtyGrid> {
        self.panes[id as usize].as_mut()
    }

    /// Updates the sealed Safety Capsule badge and schedules two swapchain-sync repaints on change.
    pub fn set_safety_badge(&mut self, risk_tier: RiskTier, cvd_safe: bool) {
        let next = sbc_safety_badge(risk_tier as u32, cvd_safe);
        if next != self.badge {
            self.badge = next;
            self.badge_dirty_frames = 2;
        }
    }

    /// Renders only dirty header and pane regions into a writable swapchain `slot`.
    pub fn render_dirty(
        &mut self,
        fb: &mut SbcFramebuffer,
        slot: u8,
        palette: &C8Palette,
    ) -> Result<(Vec<DamageRect>, FrameStats), BlitError> {
        if fb.spec().width != self.width || fb.spec().height != self.height {
            return Err(BlitError::OutOfBounds);
        }
        let swap = fb.swap_state();
        if slot > 1 || slot == swap.front_slot || !sbc_swap_can_write_slot(swap, slot) {
            let _ = fb.fill_rect(slot, 0, 0, 0, 0, PixelColor::Indexed(0))?;
            return Err(if slot > 1 {
                BlitError::InvalidSlot { slot }
            } else {
                BlitError::SlotBusyOrFront { slot }
            });
        }

        let mut damage = Vec::new();
        let mut badge_repainted = false;
        let mut panes_repainted = 0u32;
        let mut cells_repainted = 0u32;

        if self.badge_dirty_frames > 0 {
            let header_rect = self.paint_safety_header(fb, slot, palette)?;
            damage.push(header_rect);
            badge_repainted = true;
        }

        for grid in self.panes.iter_mut().flatten() {
            let (pane_damage, painted) = grid.flush_into(fb, slot)?;
            if painted > 0 {
                panes_repainted = panes_repainted.saturating_add(1);
                cells_repainted = cells_repainted.saturating_add(painted);
                damage.extend(pane_damage);
            }
        }

        if badge_repainted {
            self.badge_dirty_frames = self.badge_dirty_frames.saturating_sub(1);
        }

        let stats = FrameStats {
            panes_repainted,
            cells_repainted,
            damage_rects: damage.len(),
            badge_repainted,
            idle_timers: sbc_idle_timer_count(),
        };
        Ok((damage, stats))
    }

    fn paint_safety_header(
        &self,
        fb: &mut SbcFramebuffer,
        slot: u8,
        palette: &C8Palette,
    ) -> Result<DamageRect, BlitError> {
        let gh = u32::try_from(GLYPH_HEIGHT).map_err(|_| BlitError::SizeOverflow)?;
        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let bg = pixel_for_lut(fb.format(), self.badge.bg_lut_idx, palette);
        let fg = pixel_for_lut(fb.format(), self.badge.fg_lut_idx, palette);
        let border = pixel_for_lut(fb.format(), self.badge.border_lut_idx, palette);

        let rect = fb.fill_rect(slot, 0, 0, self.width, gh, bg)?;
        let _ = fb.fill_rect(slot, 0, gh - 1, self.width, 1, border)?;

        let label = match self.badge.risk_tier {
            0 => "SEALED LOW",
            1 => "SEALED MEDIUM",
            2 => "SEALED HIGH",
            _ => "SEALED BLOCKED",
        };
        let max_cols = self.width / gw;
        for (idx, ch) in label.chars().enumerate() {
            let col = u32::try_from(idx).map_err(|_| BlitError::SizeOverflow)?;
            if col >= max_cols {
                break;
            }
            let bitmap = glyph_8x16(ch);
            let _ = fb.blit_glyph_8x16(slot, col * gw, 0, &bitmap, fg, None)?;
        }
        Ok(rect)
    }
}

fn pixel_for_lut(format: SbcFormat, lut_idx: u8, palette: &C8Palette) -> PixelColor {
    match format {
        SbcFormat::C8 => PixelColor::Indexed(lut_idx),
        SbcFormat::Rgb565 | SbcFormat::Unknown => {
            let argb = palette.get(lut_idx).unwrap_or(0xFF20_2428);
            let r = ((argb >> 16) & 0xFF) as u8;
            let g = ((argb >> 8) & 0xFF) as u8;
            let b = (argb & 0xFF) as u8;
            PixelColor::Rgb565(pack_rgb565(r, g, b))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::PlaneCaps;
    use crate::theme::{SbcThemeId, build_theme_palette};

    #[test]
    fn badge_dirty_frames_preserved_on_pane_format_mismatch_error() -> Result<(), BlitError> {
        let palette = build_theme_palette(SbcThemeId::PrangriDark);
        // Scene panes carry RGB565 cells, while the framebuffer uses C8 format:
        // paint_safety_header uses C8 (succeeds), then pane flush_into fails with FormatMismatch.
        let fg = PixelColor::Rgb565(0xFFFF);
        let bg = PixelColor::Rgb565(0x0000);
        let mut scene = SbcScene::new(
            320,
            160,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            false,
            fg,
            bg,
        )?;
        let mut c8_fb = SbcFramebuffer::new(320, 160, PlaneCaps::new(true, true))?;
        let slot = c8_fb.acquire_back()?;
        assert_eq!(
            scene.render_dirty(&mut c8_fb, slot, &palette),
            Err(BlitError::FormatMismatch)
        );

        // Switching to a matching RGB565 framebuffer must still repaint both swapchain slots.
        let mut rgb_fb = SbcFramebuffer::new(320, 160, PlaneCaps::new(false, false))?;
        let s1 = rgb_fb.acquire_back()?;
        let (_, st1) = scene.render_dirty(&mut rgb_fb, s1, &palette)?;
        assert!(st1.badge_repainted);
        rgb_fb.present_back(s1)?;
        rgb_fb.release_slot(s1 ^ 1)?;

        let s2 = rgb_fb.acquire_back()?;
        let (_, st2) = scene.render_dirty(&mut rgb_fb, s2, &palette)?;
        assert!(st2.badge_repainted);
        Ok(())
    }
}
