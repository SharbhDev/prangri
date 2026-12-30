// Test cases, included so that test names do not change.

#[test]
fn rollback_dual_run_soak_across_all_three_wave3_packages() -> Result<(), Box<dyn std::error::Error>>
{
    use pn_ffi::rollback::RuntimeBackend;

    let mode = RuntimeBackend::DualVerify;
    assert_eq!(mode.as_str(), "dual");

    let mut mismatches = 0u64;
    for step in 0..50u32 {
        // pn_seam
        let mut r_epoch = PaneEpochArena::new(WorkspaceKind::ThreadFirst);
        let mut s_epoch = sn_seam::observer_table_new(0);
        let r_h = r_epoch.register_observer(PaneId::Editor);
        let s_h = sn_seam::observer_register(&mut s_epoch, PaneId::Editor as u32)
            .map_err(|e| format!("register err {e}"))?;
        if r_epoch.is_live(r_h) != sn_seam::observer_is_live(&s_epoch, s_h) {
            mismatches += 1;
        }
        let r_rec = r_epoch.morph_workspace(WorkspaceKind::IdeFull);
        let s_rec = sn_seam::observer_morph_workspace(&mut s_epoch, 1) as usize;
        if r_rec != s_rec {
            mismatches += 1;
        }

        // pn_core
        let mut r_ov = OverlayDispatcher::new();
        let mut s_ov = sn_core::overlay_stack_new();
        let b = Rect::new(0, 0, 100, 50);
        r_ov.push(OverlayEntry {
            id: u64::from(step) + 1,
            layer: OverlayLayer::EmbeddedWebView,
            title: "w".into(),
            bounds: b,
            traps_focus: false,
        })?;
        let _ = sn_core::overlay_push(&mut s_ov, u64::from(step) + 1, 0, false);
        r_ov.push(OverlayEntry {
            id: u64::from(step) + 100,
            layer: OverlayLayer::SafetyModal,
            title: "m".into(),
            bounds: b,
            traps_focus: true,
        })?;
        let _ = sn_core::overlay_push(&mut s_ov, u64::from(step) + 100, 4, true);
        if r_ov.is_webview_occluded() != sn_core::overlay_is_webview_occluded(&s_ov) {
            mismatches += 1;
        }

        // pn_widgets
        let mut r_vp = VirtualViewport::from_line_heights(&[20, 10, 20, 10, 20], 40);
        let mut s_vp = sn_widgets::viewport_new(40);
        for h in [20u32, 10, 20, 10, 20] {
            let _ = sn_widgets::viewport_push_line(&mut s_vp, h);
        }
        let delta = ((step % 5) as i32) * 10;
        r_vp.scroll_by(delta);
        if sn_widgets::viewport_scroll_by(&mut s_vp, delta) != r_vp.scroll_y_px() {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0);
    Ok(())
}

#[test]
fn pn_layout_dual_run_matches_rust_oracle() {
    assert_eq!(sn_layout::ver_surf_36_text_verify(), 1);
    assert_eq!(sn_layout::ver_surf_36_heights_verify(), 1);
    assert_eq!(sn_layout::g12_flex_split_verify(), 1);

    let samples = [
        "hello",
        "A🚀日",
        "a\u{0301}b",
        "مرحبا",
        "한글 test",
        "शर्भ",
        "漢\u{0301}a",
    ];
    for sample in &samples {
        let mut s_line = sn_layout::line_new();
        for &b in sample.as_bytes() {
            assert!(sn_layout::line_push_byte(&mut s_line, b));
        }
        let expected_path = match classify_line(sample) {
            LineRenderPath::MonospaceGlyphGrid => 0u32,
            LineRenderPath::ShapedComplex => 1u32,
        };
        assert_eq!(sn_layout::classify_line(&s_line), expected_path);

        for byte_off in 0..=sample.len() {
            let r_ch = byte_to_char_offset(sample, ByteOffset(byte_off));
            let s_ch = sn_layout::byte_to_char_offset(&s_line, byte_off as u32);
            assert_eq!(s_ch.found != 0, r_ch.is_some());
            if let Some(c) = r_ch {
                assert_eq!(s_ch.offset as usize, c.0);
            }

            let r_u16 = byte_to_utf16_offset(sample, ByteOffset(byte_off));
            let s_u16 = sn_layout::byte_to_utf16_offset(&s_line, byte_off as u32);
            assert_eq!(s_u16.found != 0, r_u16.is_some());
            if let Some(u) = r_u16 {
                assert_eq!(s_u16.offset as usize, u.0);
            }
        }

        let max_chars = sample.chars().count();
        for ch_off in 0..=(max_chars + 1) {
            let r_b = char_to_byte_offset(sample, CharOffset(ch_off));
            let s_b = sn_layout::char_to_byte_offset(&s_line, ch_off as u32);
            assert_eq!(s_b.found != 0, r_b.is_some());
            if let Some(b) = r_b {
                assert_eq!(s_b.offset as usize, b.0);
            }
        }

        let max_u16 = sample.encode_utf16().count();
        for u16_off in 0..=(max_u16 + 1) {
            let r_b = utf16_to_byte_offset(sample, Utf16UnitOffset(u16_off));
            let s_b = sn_layout::utf16_to_byte_offset(&s_line, u16_off as u32);
            assert_eq!(s_b.found != 0, r_b.is_some());
            if let Some(b) = r_b {
                assert_eq!(s_b.offset as usize, b.0);
            }
        }

        for ch in sample.chars() {
            assert_eq!(
                sn_layout::display_cell_width(ch as u32),
                display_cell_width(ch)
            );
        }

        for max_cols in [1u32, 3, 4, 8] {
            let r_spans = wrap_line_cells(sample, max_cols);
            let s_spans = sn_layout::wrap_line_cells(&s_line, max_cols);
            assert_eq!(s_spans.count as usize, r_spans.len());
            for (i, &(rs, re)) in r_spans.iter().enumerate() {
                assert_eq!(s_spans.starts.data[i] as usize, rs);
                assert_eq!(s_spans.ends.data[i] as usize, re);
            }
        }
    }

    // HeightIndex parity (including zero-height lines and past-end visible_range)
    let heights = [20u32, 0, 10, 30, 0, 0, 15, 25];
    let r_hi = HeightIndex::from_line_heights(&heights);
    let mut s_hi = sn_layout::height_index_new();
    for &h in &heights {
        assert!(sn_layout::height_index_push(&mut s_hi, h));
    }
    assert_eq!(sn_layout::height_index_total(&s_hi), r_hi.total_height_px());
    for line in 0..=(heights.len() + 1) {
        let r_y = r_hi.y_of_line(line);
        let s_y = sn_layout::height_index_y_of_line(&s_hi, line as u32);
        assert_eq!(s_y.found != 0, r_y.is_some());
        if let Some(y) = r_y {
            assert_eq!(s_y.offset, y);
        }
    }
    for y_px in 0..=105u32 {
        let r_hit = r_hi.line_at_y(y_px);
        let s_hit = sn_layout::height_index_line_at_y(&s_hi, y_px);
        assert_eq!(s_hit.found != 0, r_hit.is_some());
        if let Some((li, off)) = r_hit {
            assert_eq!((s_hit.line_idx as usize, s_hit.offset_in_line), (li, off));
        }
    }
    for (scroll, vh) in [(0u32, 25u32), (15, 20), (20, 0), (100, 50), (0, 200)] {
        let r_vr = r_hi.visible_range(scroll, vh);
        let s_vr = sn_layout::height_index_visible_range(&s_hi, scroll, vh);
        assert_eq!(
            (s_vr.start as usize, s_vr.end as usize),
            (r_vr.start, r_vr.end)
        );
    }

    // Saturated HeightIndex parity across u32::MAX viewport and scroll bounds
    let sat_heights = [u32::MAX / 2, u32::MAX / 2, 1, 100];
    let r_sat = HeightIndex::from_line_heights(&sat_heights);
    let mut s_sat = sn_layout::height_index_new();
    for &h in &sat_heights {
        assert!(sn_layout::height_index_push(&mut s_sat, h));
    }
    assert_eq!(
        sn_layout::height_index_total(&s_sat),
        r_sat.total_height_px()
    );
    for (scroll, vh) in [
        (0u32, u32::MAX),
        (10, u32::MAX),
        (u32::MAX / 2, u32::MAX),
        (u32::MAX - 1, 1),
        (u32::MAX - 1, 2),
        (u32::MAX, 10),
    ] {
        let r_vr = r_sat.visible_range(scroll, vh);
        let s_vr = sn_layout::height_index_visible_range(&s_sat, scroll, vh);
        assert_eq!(
            (s_vr.start as usize, s_vr.end as usize),
            (r_vr.start, r_vr.end)
        );
    }

    // 2-, 3-, and 4-pane integer split parity
    struct SplitCase<'a> {
        iw: &'a [u32],
        fw: &'a [f32],
        dir: FlexDirection,
        is_col: bool,
        gap: u32,
    }
    let cases = [
        SplitCase {
            iw: &[300, 700],
            fw: &[0.3, 0.7],
            dir: FlexDirection::Row,
            is_col: false,
            gap: 8,
        },
        SplitCase {
            iw: &[250, 500, 250],
            fw: &[0.25, 0.5, 0.25],
            dir: FlexDirection::Row,
            is_col: false,
            gap: 4,
        },
        SplitCase {
            iw: &[100, 200, 300, 400],
            fw: &[0.1, 0.2, 0.3, 0.4],
            dir: FlexDirection::Column,
            is_col: true,
            gap: 6,
        },
    ];
    for case in cases {
        let r_rects = split_pane_rects(Rect::new(10, 20, 640, 480), case.dir, case.fw, case.gap);
        let mut w_data = [0u32; 8];
        w_data[..case.iw.len()].copy_from_slice(case.iw);
        let s_out = sn_layout::split_pane_rects_8(
            SrxSplitRect {
                x: 10,
                y: 20,
                width: 640,
                height: 480,
            },
            case.is_col,
            SrxArrU32_8 { data: w_data },
            case.iw.len() as u32,
            case.gap,
        );
        assert_eq!(s_out.count as usize, r_rects.len());
        for (i, rr) in r_rects.iter().enumerate() {
            assert_eq!(s_out.x.data[i], rr.x);
            assert_eq!(s_out.y.data[i], rr.y);
            assert_eq!(s_out.width.data[i], rr.width);
            assert_eq!(s_out.height.data[i], rr.height);
        }
    }

    // Extreme-extent parity against Rust `fit_rect` (P-06).
    let extreme_cases = [
        (
            Rect::new(0, 0, u32::MAX, 100),
            FlexDirection::Row,
            false,
            &[250u32, 250, 500][..],
            &[0.25f32, 0.25, 0.50][..],
            0u32,
        ),
        (
            Rect::new(i32::MAX - 10, 0, 100, 100),
            FlexDirection::Row,
            false,
            &[500u32, 500][..],
            &[0.5f32, 0.5][..],
            0u32,
        ),
        (
            Rect::new(-1_000_000_000, 0, u32::MAX, 100),
            FlexDirection::Row,
            false,
            &[750u32, 250][..],
            &[0.75f32, 0.25][..],
            0u32,
        ),
        (
            Rect::new(0, i32::MAX - 10, u32::MAX, 100),
            FlexDirection::Column,
            true,
            &[500u32, 500][..],
            &[0.5f32, 0.5][..],
            0u32,
        ),
    ];
    for (container, dir, is_col, iw, fw, gap) in extreme_cases {
        let r_rects = split_pane_rects(container, dir, fw, gap);
        let mut w_data = [0u32; 8];
        w_data[..iw.len()].copy_from_slice(iw);
        let s_out = sn_layout::split_pane_rects_8(
            SrxSplitRect {
                x: container.x,
                y: container.y,
                width: container.width,
                height: container.height,
            },
            is_col,
            SrxArrU32_8 { data: w_data },
            iw.len() as u32,
            gap,
        );
        assert_eq!(s_out.count as usize, r_rects.len());
        for (i, rr) in r_rects.iter().enumerate() {
            assert_eq!(s_out.x.data[i], rr.x);
            assert_eq!(s_out.y.data[i], rr.y);
            assert_eq!(s_out.width.data[i], rr.width);
            assert_eq!(s_out.height.data[i], rr.height);
        }
    }
}

#[test]
fn pn_widgets_safety_wallboard_and_editor_match_rust_oracle()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_widgets::safety_wallboard_verify(), 1);
    assert_eq!(sn_widgets::editor_verify(), 1);

    // SafetyCapsuleCard across all 4 RiskTiers x cvd_safe modes.
    for tier in [
        RiskTier::Low,
        RiskTier::Medium,
        RiskTier::High,
        RiskTier::Blocked,
    ] {
        assert_eq!(
            sn_widgets::safety_risk_tag_len(tier as u32) as usize,
            risk_tier_tag(tier).len()
        );
        for cvd_safe in [false, true] {
            let mut r_card = SafetyCapsuleCard::new(1, "Action", "Summary", tier, cvd_safe);
            let mut s_card = sn_widgets::safety_card_new(tier as u32, cvd_safe);
            let badge = r_card.badge();
            assert_eq!(s_card.bg_lut_idx, badge.bg_lut_idx);
            assert_eq!(s_card.fg_lut_idx, badge.fg_lut_idx);
            assert_eq!(s_card.border_lut_idx, badge.border_lut_idx);
            assert_eq!(s_card.sealed, badge.sealed);

            let _ = r_card.handle_escape_blocked();
            assert!(sn_widgets::safety_handle_escape_blocked(&mut s_card));
            assert_eq!(r_card.is_esc_hint_visible(), s_card.esc_hint_visible != 0);

            assert_eq!(
                r_card.toggle_minimize(),
                sn_widgets::safety_toggle_minimize(&mut s_card)
            );
            assert_eq!(r_card.is_minimized(), s_card.minimized != 0);
            assert_eq!(r_card.is_esc_hint_visible(), s_card.esc_hint_visible != 0);
            assert!(!sn_widgets::safety_handle_escape_blocked(&mut s_card));
        }
    }

    // TileWallboardWidget 5% overscan inset and OLED shift on 1920x1080.
    let viewport = Rect::new(0, 0, 1920, 1080);
    let r_safe = TileWallboardWidget::safe_inset_rect(viewport);
    let s_safe = sn_widgets::tv_safe_inset(viewport.x, viewport.y, viewport.width, viewport.height);
    assert_eq!(
        (s_safe.x, s_safe.y, s_safe.w, s_safe.h),
        (r_safe.x, r_safe.y, r_safe.width, r_safe.height)
    );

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
    let grid = NormalizedTileGrid::new(2, 2, tiles)?;
    let mut r_wall = TileWallboardWidget::new(2, "Wallboard", grid);
    r_wall.advance_oled_tick();
    let (dx, dy) = oled_shift_px(r_wall.oled_tick(), viewport.width, viewport.height);
    for (tile, r_rect) in r_wall.tile_rects(viewport) {
        let s_rect = sn_widgets::tv_tile_rect(
            s_safe,
            2,
            2,
            u32::from(tile.col),
            u32::from(tile.row),
            u32::from(tile.col_span),
            u32::from(tile.row_span),
            dx,
            dy,
        );
        assert_eq!(
            (s_rect.x, s_rect.y, s_rect.w, s_rect.h),
            (r_rect.x, r_rect.y, r_rect.width, r_rect.height)
        );
    }

    // CodeEditorWidget vs CodeEditor128 (paint stats, caret scroll, IME buffer_rev freeze).
    let lines = vec![
        "fn main() {}".to_owned(),
        "let x = 1;".to_owned(),
        "नमस्ते".to_owned(),
        "let y = 2;".to_owned(),
        "مرحبا".to_owned(),
        "end".to_owned(),
    ];
    let viewport_h = 48u32;
    let mut r_ed = CodeEditorWidget::new(3, "Editor", lines.clone(), viewport_h);
    let mut s_ed = sn_widgets::editor_new(viewport_h, GLYPH_HEIGHT as u32);
    for line in &lines {
        let complex = matches!(classify_line(line), LineRenderPath::ShapedComplex);
        assert!(sn_widgets::editor_push_line(
            &mut s_ed,
            line.len() as u32,
            complex
        ));
    }
    assert_eq!(
        sn_widgets::editor_total_height(&s_ed),
        r_ed.viewport().total_height_px()
    );
    assert_eq!(
        sn_widgets::editor_max_scroll(&s_ed),
        r_ed.viewport().max_scroll_y_px()
    );

    assert!(r_ed.set_caret(2, ByteOffset(0)));
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 2, 0));
    assert!(sn_widgets::editor_set_selection(&mut s_ed, true, 1, 2));
    assert_eq!(s_ed.has_selection, 1);

    // Edit outside IME advances buffer_rev; edit during IME freezes buffer_rev.
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 1);
    r_ed.set_ime_preedit(true);
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 1);

    // Editor buffer_rev saturation and forged line_count clamp
    let prev_rev = s_ed.buffer_rev;
    let prev_lc = s_ed.line_count;
    assert!(!sn_widgets::editor_set_ime_preedit(&mut s_ed, false));
    s_ed.buffer_rev = u64::MAX;
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), u64::MAX);
    s_ed.line_count = 999;
    assert!(!sn_widgets::editor_set_selection(&mut s_ed, true, 128, 0));
    s_ed.buffer_rev = prev_rev;
    s_ed.line_count = prev_lc;
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));

    let mut list = SrxDisplayList::new();
    let r_stats = r_ed.paint(
        Rect::new(0, 0, 320, viewport_h),
        SbcThemeId::SharbhDark,
        &mut list,
    )?;
    let s_stats = sn_widgets::editor_paint_stats(&s_ed);
    assert_eq!(s_stats.visible_lines as usize, r_stats.visible_lines);
    assert_eq!(s_stats.glyph_slab_lines as usize, r_stats.glyph_slab_lines);
    assert_eq!(s_stats.shaped_run_lines as usize, r_stats.shaped_run_lines);
    assert_eq!(
        s_stats.ime_underline_emitted != 0,
        r_stats.ime_underline_emitted
    );

    // Clear IME and verify caret scrolling stays aligned.
    r_ed.set_ime_preedit(false);
    assert!(!sn_widgets::editor_set_ime_preedit(&mut s_ed, false));
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 2);
    assert!(r_ed.set_caret(5, ByteOffset(1)));
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 5, 1));
    assert_eq!(s_ed.scroll_y_px, r_ed.viewport().scroll_y_px());
    Ok(())
}

fn assert_frames_bit_exact(
    label: &str,
    rust_comp: &SoftwareCompositor,
    shulni_comp: &SoftwareCompositor,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = diff_surfaces(
        rust_comp.surface(),
        shulni_comp.surface(),
        PixelDiffConfig {
            max_channel_delta: 0,
            max_diff_ratio_ppm: 0,
        },
    )?;
    assert!(
        report.passed && report.diff_pixels == 0 && report.left_fnv1a64 == report.right_fnv1a64,
        "{label}: pixel diff mismatch: {}",
        report.to_json()
    );
    Ok(())
}
