//! Paints the dirty bands and panes of one frame.

use pn_core::{DisplayOp, OverlayLayer, Rect, RenderBackend, RenderBand, WidgetId};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, PaneId, RiskTier, build_theme_palette, sbc_safety_badge,
    theme_swatches,
};
use pn_seam::sanitize_lane_b_text;
use pn_widgets::{
    DensityProfile, FidelityControlWidget, PaintContext, RenderContext, SafetyCapsuleCard,
    SurfaceProfile,
};

use super::{
    FIDELITY_POPOVER_OVERLAY_ID, HEADER_HEIGHT_PX, PrangriWorkbench, WorkbenchError,
    WorkbenchFrameReport,
};

impl PrangriWorkbench {
    const fn risk_tier_from_code(code: u8) -> RiskTier {
        match code {
            0 => RiskTier::Low,
            1 => RiskTier::Medium,
            2 => RiskTier::High,
            _ => RiskTier::Blocked,
        }
    }

    pub(super) fn paint_dirty_frame(
        &mut self,
        now_us: u64,
    ) -> Result<WorkbenchFrameReport, WorkbenchError> {
        let swatches = theme_swatches(self.theme);
        let palette = build_theme_palette(self.theme);
        let badge = sbc_safety_badge(self.risk_tier as u32, self.cvd_safe);

        let chrome_policy = self.resolved_chrome_policy();
        let canvas_chrome_hidden = chrome_policy.mask.hide_top_bar
            && !chrome_policy.zone0_pierced
            && !self.status_bar_peek_open;
        let turn0_hint_rect = if self.chrome_dirty {
            self.canvas_turn0_hint_rect()
        } else {
            None
        };

        if self.chrome_dirty {
            let mut badge_buf = core::mem::take(&mut self.header_badge_buf);
            self.write_header_badge_text_into(&mut badge_buf);
            self.header_badge_buf = badge_buf;
        }
        let pane_rects = [
            self.pane_rect(PaneId::Rail),
            self.pane_rect(PaneId::Editor),
            self.pane_rect(PaneId::Diff),
            self.pane_rect(PaneId::Terminal),
        ];

        let Self {
            compositor,
            pacer,
            overlays,
            pane_epochs,
            render_guard,
            width,
            height,
            theme,
            cvd_safe,
            risk_tier,
            workspace,
            proximity_view,
            pane_text,
            dirty_panes,
            chrome_dirty,
            overlay_dirty,
            safety_esc_hint_visible,
            last_display_ops,
            usage_badge,
            m3b_chrome,
            fidelity_kernel,
            hit_map,
            last_aria_snapshot,
            display_list,
            glyph_buf,
            shaped_runs,
            damage_buf,
            aria_builder,
            header_badge_buf,
            overlay_order_indices,
            ..
        } = self;

        hit_map.clear();
        display_list.clear();
        glyph_buf.clear();
        shaped_runs.clear();
        aria_builder.clear();
        aria_builder.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());
        let render = RenderContext::new(*theme, SurfaceProfile::Desktop, *cvd_safe, now_us / 1_000);
        damage_buf.clear();
        let mut visible_count = 0u32;
        let mut repainted_panes = 0u32;

        let hdr_h = HEADER_HEIGHT_PX.min(*height);
        let badge_chars = if *chrome_dirty {
            header_badge_buf.chars().count() as u32
        } else {
            0
        };
        let badge_text_w = badge_chars.saturating_mul(GLYPH_WIDTH as u32);
        let pill_w = badge_text_w.saturating_add(4);
        let pill_h = (GLYPH_HEIGHT as u32).saturating_add(2);
        let badge_pill = if *chrome_dirty
            && (!canvas_chrome_hidden || proximity_view.radio_active)
            && !header_badge_buf.is_empty()
            && pill_w.saturating_add(4) <= *width
            && hdr_h >= pill_h
        {
            let pill_x = width.saturating_sub(pill_w.saturating_add(2)) as i32;
            let pill_y = hdr_h.saturating_sub(pill_h) / 2;
            let pill_bg = if proximity_view.radio_active {
                swatches.accent
            } else {
                palette.get(badge.border_lut_idx).unwrap_or(swatches.border)
            };
            Some((
                Rect::new(pill_x, pill_y as i32, pill_w, pill_h),
                Rect::new(
                    pill_x.saturating_add(2),
                    (pill_y as i32).saturating_add(1),
                    badge_text_w,
                    GLYPH_HEIGHT as u32,
                ),
                pill_bg,
            ))
        } else {
            None
        };

        let webview_occluded = overlays.is_webview_occluded();
        {
            let mut ctx = PaintContext::new(
                display_list,
                glyph_buf,
                shaped_runs,
                hit_map,
                Some(aria_builder),
                &render,
            );
            if *chrome_dirty {
                let full = Rect::new(0, 0, *width, *height);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: full,
                    color_argb: swatches.bg_canvas,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let hdr_bg = if canvas_chrome_hidden {
                    swatches.bg_canvas
                } else {
                    palette
                        .get(badge.bg_lut_idx)
                        .unwrap_or(swatches.bg_recessed)
                };
                let hdr_border = palette.get(badge.border_lut_idx).unwrap_or(swatches.border);
                let hdr_rect = Rect::new(0, 0, *width, hdr_h);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: hdr_rect,
                    color_argb: hdr_bg,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                if !canvas_chrome_hidden || chrome_policy.restore_hc_hairlines {
                    ctx.push_chrome_op(DisplayOp::HairlineRule {
                        x0: 0,
                        y0: hdr_rect.height.saturating_sub(1) as i32,
                        x1: width.saturating_sub(1) as i32,
                        y1: hdr_rect.height.saturating_sub(1) as i32,
                        color_argb: hdr_border,
                    })?;
                }
                if let Some((pill_rect, _text_rect, pill_bg)) = badge_pill {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: pill_rect,
                        color_argb: pill_bg,
                        radius_px: 2,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
                if let Some(chip_rect) = turn0_hint_rect {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: chip_rect,
                        color_argb: swatches.bg_recessed,
                        radius_px: 2,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    let _ = ctx.register_hit(
                        WidgetId(super::CANVAS_TURN0_HINT_WIDGET_ID),
                        RenderBand::Chrome,
                        chip_rect,
                    );
                }
                damage_buf.push(full);
            }

            if let Some((_pill_rect, text_rect, pill_bg)) = badge_pill
                && let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(header_badge_buf)
            {
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: text_rect,
                    cols: badge_chars as u16,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: pill_bg,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            if let Some(chip_rect) = turn0_hint_rect
                && let Some((glyph_offset, glyph_len)) =
                    ctx.push_glyph_text(super::CANVAS_TURN0_HINT_TEXT)
            {
                let text_rect = Rect::new(
                    chip_rect.x.saturating_add(4),
                    chip_rect.y,
                    chip_rect.width.saturating_sub(8),
                    chip_rect.height,
                );
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: text_rect,
                    cols: super::CANVAS_TURN0_HINT_TEXT.len() as u16,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_muted,
                    bg_argb: swatches.bg_recessed,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            if *chrome_dirty
                && let Some(usage) = usage_badge
                && (!canvas_chrome_hidden || usage.is_alert())
            {
                let char_len = usage.label().chars().count().min(u32::MAX as usize) as u32;
                let right_edge = badge_pill
                    .map(|(pill_rect, _, _)| (pill_rect.x as u32).saturating_sub(4))
                    .unwrap_or(*width);
                let badge_w = char_len
                    .saturating_mul(GLYPH_WIDTH as u32)
                    .saturating_add(8)
                    .min(right_edge);
                if badge_w >= 8 {
                    let badge_x = right_edge.saturating_sub(badge_w) as i32;
                    let badge_rect = Rect::new(badge_x, 0, badge_w, hdr_h);
                    usage.paint_with_context(badge_rect, &mut ctx)?;
                }
            }
            for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
                let Some(rect) = pane_rects[pane as usize] else {
                    continue;
                };
                visible_count = visible_count.saturating_add(1);
                let _ = ctx.register_hit(WidgetId(pane as u64 + 1), RenderBand::GlyphGrid, rect);
                if !dirty_panes[pane as usize] {
                    continue;
                }
                let text = &pane_text[pane as usize];
                if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(text) {
                    let cols = (rect.width / (GLYPH_WIDTH as u32)).max(1) as u16;
                    let rows = (rect.height / (GLYPH_HEIGHT as u32)).max(1) as u16;
                    let bg = if pane == PaneId::Rail {
                        swatches.bg_recessed
                    } else {
                        swatches.bg_canvas
                    };
                    ctx.push_glyph_op(DisplayOp::GlyphSlab {
                        rect,
                        cols,
                        rows,
                        cell_w: GLYPH_WIDTH as u16,
                        cell_h: GLYPH_HEIGHT as u16,
                        fg_argb: swatches.fg_primary,
                        bg_argb: bg,
                        glyph_offset,
                        glyph_len,
                    })?;
                }
                damage_buf.push(rect);
                repainted_panes = repainted_panes.saturating_add(1);
                render_guard.record_pane_repaint(pane);
            }

            if render_guard.ime_preedit_active()
                && let Some(editor_rect) = pane_rects[PaneId::Editor as usize]
            {
                let u_rect = Rect::new(editor_rect.x + 2, editor_rect.y + 18, 24, 2);
                ctx.push_glyph_op(DisplayOp::ImeUnderline {
                    x: u_rect.x,
                    y: u_rect.y,
                    width: u_rect.width,
                    color_argb: swatches.accent,
                    dashed: true,
                })?;
                damage_buf.push(u_rect);
            }

            if *chrome_dirty && let Some(chrome) = m3b_chrome {
                let safety_active = overlays.has_active_unminimized_safety_modal();
                chrome.paint(
                    &mut ctx,
                    *width,
                    *height,
                    hdr_h,
                    pane_rects[PaneId::Rail as usize],
                    safety_active,
                )?;
            }

            if *overlay_dirty || !overlays.is_empty() {
                overlays.write_render_order_indices(overlay_order_indices);
                let token = ctx.begin_band2_pass(overlays)?;
                for &idx in overlay_order_indices.iter() {
                    let Some(entry) = overlays.entry_at(idx) else {
                        continue;
                    };
                    if entry.layer == OverlayLayer::SafetyModal {
                        continue;
                    }
                    if entry.layer == OverlayLayer::EmbeddedWebView && webview_occluded {
                        continue;
                    }
                    if entry.layer == OverlayLayer::ContextMenu
                        && entry.id == FIDELITY_POPOVER_OVERLAY_ID
                    {
                        let widget = FidelityControlWidget::new(
                            FIDELITY_POPOVER_OVERLAY_ID,
                            "Visual Fidelity",
                            fidelity_kernel.state(),
                            DensityProfile::for_workspace(*workspace),
                        );
                        widget.paint_with_context(entry.bounds, &token, &mut ctx)?;
                        damage_buf.push(entry.bounds);
                        continue;
                    }
                    let fill = match entry.layer {
                        OverlayLayer::CommandPalette => swatches.bg_recessed,
                        OverlayLayer::EmbeddedWebView => 0xFF18_2028,
                        _ => swatches.border,
                    };
                    if theme.allows_elevation_shadow() && !ctx.is_safety_sealed() {
                        ctx.push_band2_op(
                            &token,
                            DisplayOp::ShadowRect {
                                rect: entry.bounds,
                                spread_px: 2,
                                blur_px: 4,
                                radius_px: 0,
                                color_argb: 0x6600_0000,
                            },
                        )?;
                    }
                    ctx.push_band2_op(
                        &token,
                        DisplayOp::FillRect {
                            rect: entry.bounds,
                            color_argb: fill,
                            radius_px: 4,
                            border_width_px: 0,
                            border_argb: 0,
                        },
                    )?;
                    let _ = ctx.register_hit(WidgetId(entry.id), RenderBand::Overlay, entry.bounds);
                    damage_buf.push(entry.bounds);
                }
                for &idx in overlay_order_indices.iter() {
                    let Some(entry) = overlays.entry_at(idx) else {
                        continue;
                    };
                    if entry.layer != OverlayLayer::SafetyModal {
                        continue;
                    }
                    let (summary, tier, meta_cvd_safe) = match overlays.safety_meta(entry.id) {
                        Some(meta) => (
                            meta.summary.as_str(),
                            Self::risk_tier_from_code(meta.risk_tier_code),
                            meta.cvd_safe,
                        ),
                        None => ("", *risk_tier, *cvd_safe),
                    };
                    let mut card = SafetyCapsuleCard::new(
                        entry.id,
                        sanitize_lane_b_text(&entry.title),
                        sanitize_lane_b_text(summary),
                        tier,
                        meta_cvd_safe,
                    );
                    if *safety_esc_hint_visible {
                        let _ = card.handle_escape_blocked();
                    }
                    let _ = card.paint_with_context(entry.bounds, &token, &mut ctx)?;
                    damage_buf.push(entry.bounds);
                }
            }
            ctx.finalize()?;
        }
        aria_builder.take_into(last_aria_snapshot);
        compositor.set_glyph_buffer_str(glyph_buf);
        let ops_submitted = display_list.len();
        compositor.submit_frame(display_list, damage_buf)?;
        last_display_ops.clear();
        last_display_ops.extend_from_slice(display_list.ops());
        pacer.record_present(now_us);
        render_guard.record_frame(repainted_panes);
        *chrome_dirty = false;
        *overlay_dirty = false;
        *dirty_panes = [false, false, false, false];

        Ok(WorkbenchFrameReport {
            painted: true,
            ops_submitted,
            dirty_panes: repainted_panes,
            untouched_panes: visible_count.saturating_sub(repainted_panes),
            buffer_rev: render_guard.buffer_rev(),
            active_observers: pane_epochs.active_observer_count(),
            frame_arena_used_after_reset: 0,
            idle_timers: pacer.idle_timers(),
            webview_occluded,
        })
    }
}
