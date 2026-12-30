// Test cases, included so that test names do not change.

#[test]
fn wave3_widgets_pn_diff_frame_parity() -> Result<(), Box<dyn std::error::Error>> {
    let zero_damage: [Rect; 0] = [];
    let exact_bg = theme_swatches(SbcThemeId::SharbhDark).bg_canvas;

    // Scene 1: TileWallboardWidget vs wave3/pn_widgets tv_safe_inset/tv_tile_rect + pn_core offline.
    let tv_vp = Rect::new(0, 0, 320, 180);
    let tiles = vec![
        TileSlot {
            id: 1,
            col: 0,
            row: 0,
            col_span: 2,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 2,
            col: 0,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 3,
            col: 1,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
    ];
    let mut r_grid = NormalizedTileGrid::new(2, 2, tiles.clone())?;
    r_grid.update_offline_duration(90);
    let mut r_wall = TileWallboardWidget::new(1, "Wallboard", r_grid);
    r_wall.advance_oled_tick();
    let mut r_tv_list = SrxDisplayList::new();
    let _ = r_wall.paint(tv_vp, SbcThemeId::SharbhDark, &mut r_tv_list)?;
    let mut r_tv_comp = SoftwareCompositor::new(tv_vp.width, tv_vp.height, exact_bg)?;
    r_tv_comp.set_glyph_buffer("STALE");
    r_tv_comp.submit_frame(&r_tv_list, &zero_damage)?;

    let mut s_grid = sn_core::tv_grid_new(2, 2).map_err(|e| format!("tv_grid_new err {e}"))?;
    for t in &tiles {
        sn_core::tv_grid_add_tile(&mut s_grid, t.id, t.col, t.row, t.col_span, t.row_span)
            .map_err(|e| format!("tv_grid_add_tile err {e}"))?;
    }
    assert_eq!(sn_core::tv_grid_update_offline(&mut s_grid, 90), 3);
    let s_safe = sn_widgets::tv_safe_inset(tv_vp.x, tv_vp.y, tv_vp.width, tv_vp.height);
    let (dx, dy) = oled_shift_px(1, tv_vp.width, tv_vp.height);
    let swatches = theme_swatches(SbcThemeId::SharbhDark);
    let mut s_tv_list = SrxDisplayList::new();
    for i in 0..s_grid.count as usize {
        let tid = s_grid.ids.data[i];
        let s_rect = sn_widgets::tv_tile_rect(
            s_safe,
            u32::from(s_grid.cols),
            u32::from(s_grid.rows),
            u32::from(s_grid.tx.data[i]),
            u32::from(s_grid.ty.data[i]),
            u32::from(s_grid.cw.data[i]),
            u32::from(s_grid.ch.data[i]),
            dx,
            dy,
        );
        let rect = Rect::new(s_rect.x, s_rect.y, s_rect.w, s_rect.h);
        let is_focused = s_grid.has_focus != 0 && s_grid.focused_id == tid;
        let is_stale = s_grid.stale.data[i] != 0;
        let border_color = if is_focused {
            swatches.accent
        } else {
            swatches.border
        };
        let bg_color = if is_stale {
            swatches.fg_muted
        } else {
            swatches.bg_recessed
        };
        s_tv_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect,
                color_argb: border_color,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            rect.x.saturating_add(2),
            rect.y.saturating_add(2),
            rect.width.saturating_sub(4),
            rect.height.saturating_sub(4),
        );
        s_tv_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg_color,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        if is_stale {
            s_tv_list.push(
                RenderBand::Chrome,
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
    }
    let mut s_tv_comp = SoftwareCompositor::new(tv_vp.width, tv_vp.height, exact_bg)?;
    s_tv_comp.set_glyph_buffer("STALE");
    s_tv_comp.submit_frame(&s_tv_list, &zero_damage)?;
    assert_frames_bit_exact("TileWallboardWidget", &r_tv_comp, &s_tv_comp)?;

    // Scene 2: SafetyCapsuleCard across SharbhDark (shadow) and HcDark (no shadow).
    let cap_bounds = Rect::new(16, 16, 288, 88);
    let cap_title = "Deploy Prod";
    let cap_summary = "Confirm";
    let cap_glyphs = format!(
        "{} {cap_title}{cap_summary}{APPROVAL_ESC_MICRO_HINT}",
        risk_tier_tag(RiskTier::High)
    );
    for theme in [SbcThemeId::SharbhDark, SbcThemeId::HcDark] {
        let clear = theme_swatches(theme).bg_canvas;
        let mut r_card = SafetyCapsuleCard::new(2, cap_title, cap_summary, RiskTier::High, true);
        let _ = r_card.handle_escape_blocked();
        let mut r_cap_list = SrxDisplayList::new();
        r_card.paint(cap_bounds, theme, &mut r_cap_list)?;
        let mut r_cap_comp = SoftwareCompositor::new(320, 120, clear)?;
        r_cap_comp.set_glyph_buffer(&cap_glyphs);
        r_cap_comp.submit_frame(&r_cap_list, &zero_damage)?;

        let mut s_card = sn_widgets::safety_card_new(RiskTier::High as u32, true);
        assert!(sn_widgets::safety_handle_escape_blocked(&mut s_card));
        let palette = build_theme_palette(theme);
        let bg = palette.get(s_card.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(s_card.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(s_card.border_lut_idx).unwrap_or(0xFFFF_D166);
        let mut s_cap_list = SrxDisplayList::new();
        s_cap_list.begin_sealed_safety();
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: cap_bounds,
                color_argb: border,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            cap_bounds.x.saturating_add(2),
            cap_bounds.y.saturating_add(2),
            cap_bounds.width.saturating_sub(4),
            cap_bounds.height.saturating_sub(4),
        );
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;
        let tag_len = sn_widgets::safety_risk_tag_len(s_card.risk_tier);
        let header_len = tag_len
            .saturating_add(1)
            .saturating_add(cap_title.len() as u32);
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(4),
                    inner.y.saturating_add(4),
                    inner.width.saturating_sub(8),
                    GLYPH_HEIGHT as u32,
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: 0,
                glyph_len: header_len,
            },
        )?;
        let summary_len = cap_summary.len() as u32;
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(4),
                    inner.y.saturating_add(4 + GLYPH_HEIGHT as i32),
                    inner.width.saturating_sub(8),
                    GLYPH_HEIGHT as u32,
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: header_len,
                glyph_len: summary_len,
            },
        )?;
        if s_card.esc_hint_visible != 0 {
            let hint_len = APPROVAL_ESC_MICRO_HINT.len() as u32;
            s_cap_list.push(
                RenderBand::Overlay,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + 2 * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset: header_len.saturating_add(summary_len),
                    glyph_len: hint_len,
                },
            )?;
        }
        let mut s_cap_comp = SoftwareCompositor::new(320, 120, clear)?;
        s_cap_comp.set_glyph_buffer(&cap_glyphs);
        s_cap_comp.submit_frame(&s_cap_list, &zero_damage)?;
        assert_frames_bit_exact("SafetyCapsuleCard", &r_cap_comp, &s_cap_comp)?;
    }

    // Scene 3: CodeEditorWidget vs wave3/pn_widgets CodeEditor128 + VirtualViewport128.
    let ed_bounds = Rect::new(0, 0, 320, 64);
    let lines = vec![
        "fn main() {}".to_owned(),
        "let x = 1;".to_owned(),
        "नमस्ते".to_owned(),
        "let y = 2;".to_owned(),
        "مرحبا".to_owned(),
        "end".to_owned(),
    ];
    let mut r_ed = CodeEditorWidget::new(3, "Editor", lines.clone(), ed_bounds.height);
    assert!(r_ed.set_caret(2, ByteOffset(0)));
    r_ed.set_ime_preedit(true);
    let mut r_ed_list = SrxDisplayList::new();
    let r_render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 0);
    let mut r_glyph_buf = String::new();
    let mut r_shaped_runs: Vec<(u64, String)> = Vec::new();
    let mut r_hit_map = HitMap::new();
    let r_stats = {
        let mut ctx = PaintContext::new(
            &mut r_ed_list,
            &mut r_glyph_buf,
            &mut r_shaped_runs,
            &mut r_hit_map,
            None,
            &r_render,
        );
        r_ed.paint_with_context(ed_bounds, &mut ctx)?
    };
    let mut r_ed_comp = SoftwareCompositor::new(ed_bounds.width, ed_bounds.height, exact_bg)?;
    // The Rust side renders from the PaintContext glyph buffer; the hand-built `glyph_buf`
    // below feeds the Shulni-side op list and must start with the same visible bytes.
    let mut glyph_buf = String::new();
    for line in &lines {
        if matches!(classify_line(line), LineRenderPath::MonospaceGlyphGrid) {
            glyph_buf.push_str(line);
        }
    }
    assert!(glyph_buf.starts_with(r_glyph_buf.as_str()));
    r_ed_comp.set_glyph_buffer(&r_glyph_buf);
    // Register the PaintContext shaped-run table; the ShapedRun ops carry these table ids.
    for (run_id, text) in &r_shaped_runs {
        r_ed_comp.register_shaped_run(*run_id, text.as_str());
    }
    r_ed_comp.submit_frame(&r_ed_list, &zero_damage)?;

    let mut s_ed = sn_widgets::editor_new(ed_bounds.height, GLYPH_HEIGHT as u32);
    let mut s_vp = sn_widgets::viewport_new(ed_bounds.height);
    for line in &lines {
        let complex = matches!(classify_line(line), LineRenderPath::ShapedComplex);
        assert!(sn_widgets::editor_push_line(
            &mut s_ed,
            line.len() as u32,
            complex
        ));
        assert!(sn_widgets::viewport_push_line(
            &mut s_vp,
            GLYPH_HEIGHT as u32
        ));
    }
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 2, 0));
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));
    let _ = sn_widgets::viewport_ensure_line_visible(&mut s_vp, 2);
    let s_range = sn_widgets::viewport_visible_range(&s_vp);
    let s_stats = sn_widgets::editor_paint_stats(&s_ed);
    assert_eq!(s_stats.visible_lines as usize, r_stats.visible_lines);
    assert_eq!(s_stats.glyph_slab_lines as usize, r_stats.glyph_slab_lines);
    assert_eq!(s_stats.shaped_run_lines as usize, r_stats.shaped_run_lines);
    assert_eq!(
        s_stats.ime_underline_emitted != 0,
        r_stats.ime_underline_emitted
    );

    let gutter_w = 40u32.min(ed_bounds.width / 4);
    let text_x = ed_bounds.x.saturating_add(gutter_w as i32);
    let text_w = ed_bounds
        .width
        .saturating_sub(gutter_w)
        .saturating_sub(SCROLLBAR_WIDTH_PX);
    let mut s_ed_list = SrxDisplayList::new();
    s_ed_list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: ed_bounds,
            color_argb: swatches.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    s_ed_list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: text_x,
            y0: ed_bounds.y,
            x1: text_x,
            y1: ed_bounds.y.saturating_add(ed_bounds.height as i32),
            color_argb: swatches.border,
        },
    )?;
    s_ed_list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ClipPush {
            rect: ed_bounds,
            radius_px: 0,
        },
    )?;
    let mut glyph_cursor = 0u32;
    // Mirror the PaintContext table: sequential ids from 1 in visible paint order.
    let mut s_shaped_runs: Vec<(u64, String)> = Vec::new();
    for line_idx in s_range.start_line..s_range.end_line {
        let i = line_idx as usize;
        let line = &lines[i];
        let y_rel =
            i64::from(line_idx.saturating_mul(s_ed.line_height_px)) - i64::from(s_ed.scroll_y_px);
        let y = ed_bounds.y.saturating_add(y_rel as i32);
        let row_rect = Rect::new(text_x, y, text_w, s_ed.line_height_px);
        let is_caret = line_idx == s_ed.caret_line;
        let row_bg = if is_caret {
            swatches.bg_recessed
        } else {
            swatches.bg_canvas
        };
        if is_caret {
            s_ed_list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: swatches.bg_recessed,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
        }
        if s_ed.is_complex.data[i] == 0 {
            let cols = (text_w / (GLYPH_WIDTH as u32)).max(1).min(u16::MAX as u32) as u16;
            let char_len = line.len() as u32;
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: s_ed.line_height_px as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: row_bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: char_len,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(char_len);
        } else {
            let run_id = (s_shaped_runs.len() as u64).saturating_add(1);
            s_shaped_runs.push((run_id, line.clone()));
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::ShapedRun {
                    rect: row_rect,
                    fg_argb: swatches.fg_primary,
                    run_id,
                },
            )?;
        }
        if is_caret {
            let cx =
                text_x.saturating_add((s_ed.caret_col as i32).saturating_mul(GLYPH_WIDTH as i32));
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::FillRect {
                    rect: Rect::new(cx, y, 2, s_ed.line_height_px),
                    color_argb: swatches.accent,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
            if s_ed.ime_preedit_active != 0 {
                s_ed_list.push(
                    RenderBand::GlyphGrid,
                    DisplayOp::ImeUnderline {
                        x: cx,
                        y: y.saturating_add(s_ed.line_height_px.saturating_sub(2) as i32),
                        width: (GLYPH_WIDTH as u32).saturating_mul(2),
                        color_argb: swatches.accent,
                        dashed: true,
                    },
                )?;
            }
        }
    }
    s_ed_list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
    let thumb = sn_widgets::viewport_scrollbar_thumb(
        &s_vp,
        ed_bounds.x,
        ed_bounds.y,
        ed_bounds.width,
        ed_bounds.height,
    );
    if thumb.visible != 0 {
        s_ed_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(
                    thumb.bar_x,
                    ed_bounds.y,
                    SCROLLBAR_WIDTH_PX,
                    ed_bounds.height,
                ),
                color_argb: swatches.bg_recessed,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        s_ed_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(
                    thumb.bar_x,
                    thumb.thumb_y,
                    SCROLLBAR_WIDTH_PX,
                    thumb.thumb_h,
                ),
                color_argb: swatches.border,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
    }
    let mut s_ed_comp = SoftwareCompositor::new(ed_bounds.width, ed_bounds.height, exact_bg)?;
    s_ed_comp.set_glyph_buffer(&glyph_buf);
    for (run_id, text) in &s_shaped_runs {
        s_ed_comp.register_shaped_run(*run_id, text.as_str());
    }
    s_ed_comp.submit_frame(&s_ed_list, &zero_damage)?;
    assert_frames_bit_exact("CodeEditorWidget", &r_ed_comp, &s_ed_comp)?;
    Ok(())
}

struct NoopTelemetrySink;

impl UiTelemetrySink for NoopTelemetrySink {
    fn record(&mut self, _event: UiTelemetryEvent) {}
}
