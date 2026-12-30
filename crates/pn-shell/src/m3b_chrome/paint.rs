//! Deterministic layout and painting of the `M3B` chrome bundle.

use pn_core::{DisplayListError, Rect};
use pn_sbc::GLYPH_HEIGHT;
use pn_widgets::PaintContext;

use super::WorkbenchM3bChrome;

impl WorkbenchM3bChrome {
    /// Paints status/toast bar, `Rail`-scoped `M3B` controls, divider, and unsealed popups (`0` Band 2).
    pub fn paint(
        &mut self,
        ctx: &mut PaintContext<'_>,
        width: u32,
        height: u32,
        hdr_h: u32,
        rail_rect: Option<Rect>,
        safety_modal_active: bool,
    ) -> Result<(), DisplayListError> {
        let cell_h = GLYPH_HEIGHT as u32;
        let max_strip = height.saturating_sub(hdr_h);
        let strip_h = if safety_modal_active {
            cell_h.min(max_strip)
        } else {
            cell_h.saturating_mul(2).saturating_add(4).min(max_strip)
        };
        let hdr_y = i32::try_from(hdr_h).unwrap_or(i32::MAX);
        if strip_h > 0 {
            let strip_y = i32::try_from(height.saturating_sub(strip_h)).unwrap_or(i32::MAX);
            self.status
                .paint(ctx, Rect::new(0, strip_y, width, strip_h))?;
        }

        let vp_h = height.saturating_sub(hdr_h.saturating_add(strip_h));
        self.last_container_rect = Rect::new(0, hdr_y, width, vp_h);
        self.last_search_rect = Rect::new(0, 0, 0, 0);
        self.last_tab_panel_rect = Rect::new(0, 0, 0, 0);
        self.last_drawer_rect = Rect::new(0, 0, 0, 0);
        self.last_terminal_rect = Rect::new(0, 0, 0, 0);
        self.last_notifications_rect = Rect::new(0, 0, 0, 0);
        self.last_markdown_rect = Rect::new(0, 0, 0, 0);
        self.last_timeline_rect = Rect::new(0, 0, 0, 0);
        self.last_json_rect = Rect::new(0, 0, 0, 0);
        let mut divider_right_x = 0i32;

        if let Some(rail) = rail_rect {
            let status_top = i32::try_from(height.saturating_sub(strip_h)).unwrap_or(i32::MAX);
            let rail_bottom = rail
                .y
                .saturating_add(i32::try_from(rail.height).unwrap_or(i32::MAX))
                .min(status_top);
            let avail_h = rail_bottom.saturating_sub(rail.y);
            if avail_h > 16 && rail.width > 0 {
                let avail_u32 = avail_h as u32;
                let mut cursor_y = rail.y;
                let mut rem_h = avail_u32;

                // BreadcrumbTrail header row.
                if rem_h >= cell_h {
                    let crumb_h = cell_h.saturating_add(2).min(rem_h);
                    self.breadcrumb
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, crumb_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(crumb_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(crumb_h);
                }

                // SearchFilterBar row.
                if rem_h >= cell_h {
                    let search_h = cell_h.saturating_add(4).min(rem_h);
                    let search_rect = Rect::new(rail.x, cursor_y, rail.width, search_h);
                    self.last_search_rect = search_rect;
                    self.search_bar.paint(ctx, search_rect)?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(search_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(search_h);
                }

                // Explorer TreeView (~17% of rail height).
                if rem_h >= cell_h {
                    let tree_h = (avail_u32 * 17 / 100).max(cell_h).min(rem_h);
                    self.tree
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, tree_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(tree_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(tree_h);
                }

                // ProgressMeter row.
                if rem_h >= cell_h {
                    let meter_h = cell_h.saturating_add(8).min(rem_h);
                    self.progress
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, meter_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(meter_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(meter_h);
                }

                // Strict-mode ToggleControl.
                if rem_h >= cell_h {
                    let toggle_h = cell_h.saturating_add(2).min(rem_h);
                    self.strict_toggle
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, toggle_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(toggle_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(toggle_h);
                }

                // ThemeCvdPicker.
                if rem_h >= cell_h {
                    let picker_h = cell_h.saturating_mul(2).min(rem_h);
                    self.theme_picker
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, picker_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(picker_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(picker_h);
                }

                // Backend SelectControl.
                if rem_h >= cell_h {
                    let select_h = cell_h.saturating_mul(2).min(rem_h);
                    self.backend_select
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, select_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(select_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(select_h);
                }

                // KpiStatCard summary.
                if rem_h >= cell_h {
                    let kpi_h = cell_h.saturating_mul(2).saturating_add(8).min(rem_h);
                    self.kpi_card
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, kpi_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(kpi_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(kpi_h);
                }

                // Split remaining height between LogStreamViewer and TabPanelContainer.
                if rem_h >= cell_h {
                    let tab_reserve = if rem_h >= cell_h.saturating_mul(2) {
                        rem_h / 2
                    } else {
                        rem_h
                    };
                    let log_h = rem_h.saturating_sub(tab_reserve);
                    if log_h >= cell_h {
                        self.log_stream
                            .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, log_h))?;
                        cursor_y = cursor_y.saturating_add(i32::try_from(log_h).unwrap_or(0));
                        rem_h = rem_h.saturating_sub(log_h);
                    }
                    if rem_h >= cell_h {
                        let tab_rect = Rect::new(rail.x, cursor_y, rail.width, rem_h);
                        self.last_tab_panel_rect = tab_rect;
                        self.tab_panel.paint(ctx, tab_rect)?;
                    }
                }

                let rail_right = rail
                    .x
                    .saturating_add(i32::try_from(rail.width).unwrap_or(i32::MAX));
                let width_i32 = i32::try_from(width).unwrap_or(i32::MAX);
                if rail_right < width_i32 {
                    let div_w = 6u32.min(width_i32.saturating_sub(rail_right) as u32);
                    if div_w > 0 {
                        self.split_divider
                            .paint(ctx, Rect::new(rail_right, rail.y, div_w, avail_u32))?;
                        divider_right_x =
                            rail_right.saturating_add(i32::try_from(div_w).unwrap_or(0));
                    }
                }
            }
        }

        if !safety_modal_active && !ctx.is_safety_sealed() && vp_h > 0 && width > 0 {
            let vp = Rect::new(0, hdr_y, width, vp_h);
            let width_i32 = i32::try_from(width).unwrap_or(i32::MAX);
            let banner_w = width_i32.saturating_sub(divider_right_x).max(0) as u32;
            let banner_h = cell_h.saturating_add(4).min(vp_h);
            if banner_w >= 80 && banner_h > 0 {
                self.alert_banner
                    .paint(ctx, Rect::new(divider_right_x, hdr_y, banner_w, banner_h))?;
            }
            let after_banner_y = hdr_y.saturating_add(i32::try_from(banner_h).unwrap_or(0));
            let rem_after_banner = vp_h.saturating_sub(banner_h);
            let cmd_h = if banner_w >= 80 && rem_after_banner >= cell_h {
                let h = cell_h.saturating_add(4).min(rem_after_banner);
                self.command_bar
                    .paint(ctx, Rect::new(divider_right_x, after_banner_y, banner_w, h))?;
                h
            } else {
                0
            };
            let body_y = after_banner_y.saturating_add(i32::try_from(cmd_h).unwrap_or(0));
            let body_h = rem_after_banner.saturating_sub(cmd_h);
            if banner_w >= 160 && body_h >= cell_h.saturating_mul(3).saturating_add(8) {
                let dock_h = (body_h * 3 / 5).min(156);
                let top_band_h = body_h.saturating_sub(dock_h);
                if top_band_h >= cell_h.saturating_mul(2).saturating_add(6) {
                    let c0 = banner_w / 3;
                    let c1 = banner_w / 3;
                    let c2 = banner_w.saturating_sub(c0.saturating_mul(2));
                    let x0 = divider_right_x;
                    let x1 = x0.saturating_add(i32::try_from(c0).unwrap_or(i32::MAX));
                    let x2 = x1.saturating_add(i32::try_from(c1).unwrap_or(i32::MAX));
                    let row_a_h = cell_h.saturating_add(4).min(top_band_h);
                    self.copy_chip
                        .paint(ctx, Rect::new(x0, body_y, c0, row_a_h))?;
                    self.link_button
                        .paint(ctx, Rect::new(x1, body_y, c1, row_a_h))?;
                    self.gauge_strip
                        .paint(ctx, Rect::new(x2, body_y, c2, row_a_h))?;
                    let row_b_y = body_y
                        .saturating_add(i32::try_from(row_a_h.saturating_add(2)).unwrap_or(0));
                    let row_b_h = top_band_h.saturating_sub(row_a_h.saturating_add(2));
                    if row_b_h >= cell_h {
                        let json_rect = Rect::new(x0, row_b_y, c0, row_b_h);
                        self.last_json_rect = json_rect;
                        self.json_inspector.paint(ctx, json_rect)?;
                        self.compare_matrix
                            .paint(ctx, Rect::new(x1, row_b_y, c1, row_b_h))?;
                        self.pipeline_flow
                            .paint(ctx, Rect::new(x2, row_b_y, c2, row_b_h))?;
                    }
                }
                let dock_y = body_y
                    .saturating_add(i32::try_from(body_h.saturating_sub(dock_h)).unwrap_or(0));
                let top_h = cell_h.saturating_add(8).min(dock_h);
                let hk_w = banner_w / 2;
                let gauge_w = banner_w / 4;
                let avatar_w = banner_w.saturating_sub(hk_w.saturating_add(gauge_w));
                let gauge_x =
                    divider_right_x.saturating_add(i32::try_from(hk_w).unwrap_or(i32::MAX));
                let avatar_x = gauge_x.saturating_add(i32::try_from(gauge_w).unwrap_or(i32::MAX));
                self.hotkey_recorder
                    .paint(ctx, Rect::new(divider_right_x, dock_y, hk_w, top_h))?;
                self.meter_gauge
                    .paint(ctx, Rect::new(gauge_x, dock_y, gauge_w, top_h))?;
                self.avatar_badge
                    .paint(ctx, Rect::new(avatar_x, dock_y, avatar_w, top_h))?;
                let grid_y =
                    dock_y.saturating_add(i32::try_from(top_h.saturating_add(2)).unwrap_or(0));
                let grid_h = dock_h.saturating_sub(top_h.saturating_add(2));
                if grid_h >= cell_h.saturating_mul(4).saturating_add(2) {
                    let row0_h = (grid_h.saturating_sub(2)) / 2;
                    let col_w = banner_w / 4;
                    let col0_x = divider_right_x;
                    let col1_x = col0_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col2_x = col1_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_x = col2_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_w = banner_w.saturating_sub(col_w.saturating_mul(3));
                    let terminal_rect = Rect::new(col0_x, grid_y, col_w, row0_h);
                    let notif_rect = Rect::new(col1_x, grid_y, col_w, row0_h);
                    self.last_terminal_rect = terminal_rect;
                    self.last_notifications_rect = notif_rect;
                    self.terminal_pane.paint(ctx, terminal_rect)?;
                    self.notifications.paint(ctx, notif_rect)?;
                    self.metric_chart
                        .paint(ctx, Rect::new(col2_x, grid_y, col_w, row0_h))?;
                    self.kanban_board
                        .paint(ctx, Rect::new(col3_x, grid_y, col3_w, row0_h))?;

                    let row1_y =
                        grid_y.saturating_add(i32::try_from(row0_h.saturating_add(2)).unwrap_or(0));
                    let row1_h = grid_h.saturating_sub(row0_h.saturating_add(2));
                    let col3_a = banner_w / 3;
                    let col3_b = banner_w / 3;
                    let col3_c = banner_w.saturating_sub(col3_a.saturating_mul(2));
                    let md_x = divider_right_x;
                    let drop_x = md_x.saturating_add(i32::try_from(col3_a).unwrap_or(i32::MAX));
                    let tl_x = drop_x.saturating_add(i32::try_from(col3_b).unwrap_or(i32::MAX));
                    let md_rect = Rect::new(md_x, row1_y, col3_a, row1_h);
                    let tl_rect = Rect::new(tl_x, row1_y, col3_c, row1_h);
                    self.last_markdown_rect = md_rect;
                    self.last_timeline_rect = tl_rect;
                    self.markdown_viewer.paint(ctx, md_rect)?;
                    self.file_drop_zone
                        .paint(ctx, Rect::new(drop_x, row1_y, col3_b, row1_h))?;
                    self.timeline_feed.paint(ctx, tl_rect)?;
                } else if grid_h >= cell_h.saturating_mul(2) {
                    let col_w = banner_w / 4;
                    let col0_x = divider_right_x;
                    let col1_x = col0_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col2_x = col1_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_x = col2_x.saturating_add(i32::try_from(col_w).unwrap_or(i32::MAX));
                    let col3_w = banner_w.saturating_sub(col_w.saturating_mul(3));
                    let terminal_rect = Rect::new(col0_x, grid_y, col_w, grid_h);
                    let notif_rect = Rect::new(col1_x, grid_y, col_w, grid_h);
                    self.last_terminal_rect = terminal_rect;
                    self.last_notifications_rect = notif_rect;
                    self.terminal_pane.paint(ctx, terminal_rect)?;
                    self.notifications.paint(ctx, notif_rect)?;
                    self.metric_chart
                        .paint(ctx, Rect::new(col2_x, grid_y, col_w, grid_h))?;
                    self.kanban_board
                        .paint(ctx, Rect::new(col3_x, grid_y, col3_w, grid_h))?;
                }
            }
            self.last_drawer_rect = vp;
            self.drawer_sheet.paint(ctx, vp)?;
            self.tooltip.paint(ctx, vp)?;
            self.context_menu.paint(ctx, vp)?;
            self.shortcut_sheet.paint(ctx, vp)?;
        }
        Ok(())
    }
}
