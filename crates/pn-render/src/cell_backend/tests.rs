use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};

use crate::compositor::MAX_DAMAGE_RECTS;

use super::grid::nearest_c8_color;
use super::*;
use pn_sbc::{SbcThemeId, build_theme_palette};

#[test]
fn draw_rule_handles_extreme_i32_endpoints_without_overflow() -> Result<(), RenderError> {
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let mut backend =
        DisplayListCellBackend::new(10, 4, palette).map_err(|_| RenderError::BackendUnavailable)?;
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: i32::MIN,
            y0: 0,
            x1: i32::MAX,
            y1: 0,
            color_argb: 0xFFFF_FFFF,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: i32::MAX,
            y0: 16,
            x1: i32::MIN,
            y1: 16,
            color_argb: 0xFFFF_FFFF,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: i32::MIN,
            x1: 0,
            y1: i32::MAX,
            color_argb: 0xFFFF_FFFF,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 8,
            y0: i32::MIN,
            x1: 8,
            y1: i32::MAX,
            color_argb: 0x00FF_FFFF,
        },
    )?;
    backend.submit_frame(&list, &[])?;
    assert_eq!(backend.grid().cell(1, 0).map(|c| c.ch), Some('-'));
    assert_eq!(backend.grid().cell(1, 1).map(|c| c.ch), Some('-'));
    assert_eq!(backend.grid().cell(0, 2).map(|c| c.ch), Some('|'));
    assert_eq!(backend.grid().cell(1, 2).map(|c| c.ch), Some(' '));
    Ok(())
}

#[test]
fn glyph_buffer_and_shaped_runs_enforce_utf8_and_capacity_bounds() -> Result<(), BlitError> {
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let mut backend = DisplayListCellBackend::new(8, 2, palette)?;

    let huge_glyphs = "é".repeat(MAX_CELL_GLYPH_BUFFER_BYTES);
    backend.set_glyph_buffer(huge_glyphs);
    assert!(backend.glyph_text.len() <= MAX_CELL_GLYPH_BUFFER_BYTES);
    assert_eq!(backend.glyph_text.len(), MAX_CELL_GLYPH_BUFFER_BYTES);

    let odd_emoji = format!("a{}", "😀".repeat(MAX_CELL_GLYPH_BUFFER_BYTES / 4 + 2));
    backend.set_glyph_buffer(odd_emoji);
    assert!(backend.glyph_text.len() <= MAX_CELL_GLYPH_BUFFER_BYTES);
    assert_eq!(backend.glyph_text.len() % 4, 1);

    let huge_run = format!("z{}", "😀".repeat(MAX_CELL_SHAPED_RUN_BYTES / 4 + 2));
    for id in 0..MAX_CELL_SHAPED_RUNS as u64 {
        backend.register_shaped_run(id, "ok");
    }
    assert_eq!(backend.shaped_runs.len(), MAX_CELL_SHAPED_RUNS);

    // New key beyond capacity is dropped fail-closed.
    backend.register_shaped_run(MAX_CELL_SHAPED_RUNS as u64, "dropped");
    assert!(
        !backend
            .shaped_runs
            .contains_key(&(MAX_CELL_SHAPED_RUNS as u64))
    );
    assert_eq!(backend.shaped_runs.len(), MAX_CELL_SHAPED_RUNS);

    // Existing key update still succeeds and truncates on a UTF-8 boundary.
    backend.register_shaped_run(0, huge_run);
    let updated = backend
        .shaped_runs
        .get(&0)
        .map(String::as_str)
        .unwrap_or("");
    assert!(updated.len() <= MAX_CELL_SHAPED_RUN_BYTES);
    assert_eq!(updated.len() % 4, 1);
    Ok(())
}

#[test]
fn unaligned_damage_and_clip_repaint_every_intersecting_cell() -> Result<(), RenderError> {
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let red = nearest_c8_color(&palette, 0xFFFF_0000);
    let new_backend = || {
        DisplayListCellBackend::new(10, 2, palette.clone())
            .map_err(|_| RenderError::BackendUnavailable)
    };
    let default_bg = new_backend()?.default_bg;
    assert_ne!(red, default_bg);
    let fill = |rect: Rect| -> Result<SrxDisplayList, RenderError> {
        let mut list = SrxDisplayList::new();
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect,
                color_argb: 0xFFFF_0000,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        Ok(list)
    };
    let bg_at = |backend: &DisplayListCellBackend, c: u32, r: u32| {
        backend.grid().cell(c, r).map(|cell| cell.bg)
    };

    // Damage `x = 4..12` covers half of cell `(0, 0)` and half of cell `(1, 0)`.
    let mut backend = new_backend()?;
    backend.submit_frame(&fill(Rect::new(0, 0, 80, 16))?, &[Rect::new(4, 0, 8, 16)])?;
    assert_eq!(bg_at(&backend, 0, 0), Some(red));
    assert_eq!(bg_at(&backend, 1, 0), Some(red));
    assert_eq!(bg_at(&backend, 2, 0), Some(default_bg));
    assert_eq!(backend.stats().cells_written, 2);

    // Workbench IME underline damage `Rect(x + 2, y + 18, 24, 2)` touches row 1 cols 0..=3.
    let mut backend = new_backend()?;
    backend.submit_frame(&fill(Rect::new(0, 0, 80, 32))?, &[Rect::new(2, 18, 24, 2)])?;
    for c in 0..4 {
        assert_eq!(bg_at(&backend, c, 1), Some(red), "row 1 col {c}");
        assert_eq!(bg_at(&backend, c, 0), Some(default_bg), "row 0 col {c}");
    }
    assert_eq!(bg_at(&backend, 4, 1), Some(default_bg));
    assert_eq!(backend.stats().cells_written, 4);

    // Damage fully outside the grid still repaints nothing.
    let mut backend = new_backend()?;
    backend.submit_frame(&fill(Rect::new(0, 0, 80, 32))?, &[Rect::new(0, 32, 80, 16)])?;
    assert_eq!(bg_at(&backend, 0, 0), Some(default_bg));
    assert_eq!(backend.stats().cells_written, 0);

    // A clip that starts mid-cell keeps the partially covered left cell as well.
    let mut backend = new_backend()?;
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: Rect::new(4, 0, 8, 16),
            radius_px: 0,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, 80, 32),
            color_argb: 0xFFFF_0000,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    list.push(RenderBand::Chrome, DisplayOp::ClipPop)?;
    backend.submit_frame(&list, &[])?;
    assert_eq!(bg_at(&backend, 0, 0), Some(red));
    assert_eq!(bg_at(&backend, 1, 0), Some(red));
    assert_eq!(bg_at(&backend, 2, 0), Some(default_bg));
    assert_eq!(bg_at(&backend, 0, 1), Some(default_bg));
    assert_eq!(backend.stats().cells_written, 2);
    Ok(())
}

#[test]
fn glyph_slab_and_shaped_run_sanitize_unsafe_chars_use_floor_div_and_honor_damage()
-> Result<(), RenderError> {
    let Ok(mut backend) =
        DisplayListCellBackend::new(10, 2, build_theme_palette(SbcThemeId::PrangriDark))
    else {
        panic!("cell backend init failed");
    };
    // Negative x = -4 floors to col -1, so 'A' is off-grid and 'B' lands at col 0.
    let slab_text = "A\x1b\u{202E}\u{E0041}B\u{200B}C";
    backend.set_glyph_buffer(slab_text);
    backend.register_shaped_run(1, "X\x1b\u{202E}Y");
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(-4, 0, 32, 16),
            cols: 6,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0,
            glyph_offset: 0,
            glyph_len: slab_text.len() as u32,
        },
    )?;
    // Empty shaped run rect must not paint.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: Rect::new(0, 16, 0, 16),
            fg_argb: 0xFFFF_FFFF,
            run_id: 1,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: Rect::new(0, 16, 24, 16),
            fg_argb: 0xFFFF_FFFF,
            run_id: 1,
        },
    )?;
    // Damage only covers row 0 col 0..2 and row 1 col 0..1.
    let damage = [Rect::new(0, 0, 16, 16), Rect::new(0, 16, 8, 16)];
    backend.submit_frame(&list, &damage)?;
    assert_eq!(backend.grid().cell(0, 0).map(|c| c.ch), Some('B'));
    assert_eq!(backend.grid().cell(1, 0).map(|c| c.ch), Some('C'));
    assert_eq!(backend.grid().cell(0, 1).map(|c| c.ch), Some('X'));
    // Col 1 on row 1 is outside damage, so 'Y' is scissored out.
    assert_eq!(backend.grid().cell(1, 1).map(|c| c.ch), Some(' '));

    let too_many = vec![Rect::new(0, 0, 8, 16); MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        backend.submit_frame(&list, &too_many),
        Err(RenderError::InvalidDisplayList(
            pn_core::DisplayListError::CapacityExceeded {
                max: MAX_DAMAGE_RECTS,
            },
        ))
    );
    Ok(())
}

fn paint_single_op(band: RenderBand, op: DisplayOp) -> Result<DisplayListCellBackend, RenderError> {
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let mut backend =
        DisplayListCellBackend::new(10, 2, palette).map_err(|_| RenderError::BackendUnavailable)?;
    let mut list = SrxDisplayList::new();
    list.push(band, op)?;
    backend.submit_frame(&list, &[])?;
    Ok(backend)
}

fn cell_char(backend: &DisplayListCellBackend, col: u32, row: u32) -> Option<char> {
    backend.grid().cell(col, row).map(|c| c.ch)
}

#[test]
fn rules_and_ime_underline_cover_only_the_cells_they_occupy() -> Result<(), RenderError> {
    // `CodeEditorWidget` emits the IME underline at `row_y + line_height - 2`, so the
    // 2 px underline at `y = 14` lies inside row 0 and must not touch row 1.
    let ime = paint_single_op(
        RenderBand::Overlay,
        DisplayOp::ImeUnderline {
            x: 0,
            y: 14,
            width: 16,
            color_argb: 0xFFFF_FFFF,
            dashed: true,
        },
    )?;
    assert_eq!(cell_char(&ime, 0, 0), Some('_'));
    assert_eq!(cell_char(&ime, 1, 0), Some('_'));
    assert_eq!(cell_char(&ime, 2, 0), Some(' '));
    assert_eq!(cell_char(&ime, 0, 1), Some(' '));
    assert_eq!(cell_char(&ime, 1, 1), Some(' '));
    assert_eq!(ime.stats().cells_written, 2);

    // A 1 px horizontal rule at `y = 8` lies inside row 0 only.
    let horizontal = paint_single_op(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 8,
            x1: 16,
            y1: 8,
            color_argb: 0xFFFF_FFFF,
        },
    )?;
    assert_eq!(cell_char(&horizontal, 0, 0), Some('-'));
    assert_eq!(cell_char(&horizontal, 1, 0), Some('-'));
    assert_eq!(cell_char(&horizontal, 0, 1), Some(' '));
    assert_eq!(cell_char(&horizontal, 1, 1), Some(' '));
    assert_eq!(horizontal.stats().cells_written, 2);

    // A 1 px vertical rule at `x = 4` lies inside column 0 only.
    let vertical = paint_single_op(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 4,
            y0: 0,
            x1: 4,
            y1: 32,
            color_argb: 0xFFFF_FFFF,
        },
    )?;
    assert_eq!(cell_char(&vertical, 0, 0), Some('|'));
    assert_eq!(cell_char(&vertical, 0, 1), Some('|'));
    assert_eq!(cell_char(&vertical, 1, 0), Some(' '));
    assert_eq!(cell_char(&vertical, 1, 1), Some(' '));
    assert_eq!(vertical.stats().cells_written, 2);
    Ok(())
}

#[test]
fn transparent_fg_and_zero_area_glyph_slab_skip_glyph_writes() -> Result<(), RenderError> {
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let red = nearest_c8_color(&palette, 0xFFFF_0000);
    let mut backend =
        DisplayListCellBackend::new(8, 2, palette).map_err(|_| RenderError::BackendUnavailable)?;
    backend.set_glyph_buffer("ABCD");
    backend.register_shaped_run(1, "WXYZ");

    let mut list = SrxDisplayList::new();
    // Zero-area GlyphSlab writes neither background nor foreground cells.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 0, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0xFFFF_0000,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )?;
    // Transparent foreground still paints opaque bg_argb, but leaves cell characters blank.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 16, 16),
            cols: 2,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0x00FF_FFFF,
            bg_argb: 0xFFFF_0000,
            glyph_offset: 0,
            glyph_len: 2,
        },
    )?;
    // Transparent ShapedRun writes nothing.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: Rect::new(0, 16, 32, 16),
            fg_argb: 0x00FF_FFFF,
            run_id: 1,
        },
    )?;
    backend.submit_frame(&list, &[])?;
    assert_eq!(cell_char(&backend, 0, 0), Some(' '));
    assert_eq!(cell_char(&backend, 1, 0), Some(' '));
    assert_eq!(backend.grid().cell(0, 0).map(|c| c.bg), Some(red));
    assert_eq!(backend.grid().cell(1, 0).map(|c| c.bg), Some(red));
    assert_eq!(cell_char(&backend, 0, 1), Some(' '));
    assert_eq!(backend.stats().cells_written, 2);
    Ok(())
}
