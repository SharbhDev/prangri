//! Widget gates: stream accessibility, text offsets, virtual editor, and catalog.

use pn_core::{
    A11yCoalescer, A11yRole, NormalizedTileGrid, Rect, SrxDisplayList, TileSlot, validate_node_spec,
};
use pn_layout::{
    ByteOffset, HeightIndex, LineRenderPath, Utf16UnitOffset, byte_to_utf16_offset, classify_line,
    utf16_to_byte_offset,
};
use pn_sbc::{RiskTier, SbcThemeId};
use pn_widgets::{
    CodeEditorWidget, CommandPaletteWidget, DiffLine, DiffLineKind, PaletteItem, SafetyCapsuleCard,
    TileWallboardWidget, UnifiedDiffWidget,
};

use super::GateResult;

pub(super) fn gate_w3_pty_a11y_throttle() -> GateResult {
    let mut coalescer = A11yCoalescer::new();
    let inp = coalescer.push_input_update(
        1,
        A11yRole::TextInput,
        "Editor".to_owned(),
        "x".to_owned(),
        1,
    );
    let s1 =
        coalescer.push_stream_update(2, A11yRole::Terminal, "PTY".to_owned(), "1".to_owned(), 100);
    let s2 =
        coalescer.push_stream_update(2, A11yRole::Terminal, "PTY".to_owned(), "2".to_owned(), 120);
    let s3 = coalescer.poll_stream(167);
    let passed = inp.immediate && s1.is_some() && s2.is_none() && s3.is_some();
    GateResult {
        id: "W3-pty-a11y-throttle",
        passed,
        detail: "0ms input flush and <=15Hz stream coalesce verified".to_owned(),
    }
}

pub(super) fn gate_ver_surf_36_text_offsets() -> GateResult {
    let sample = "a😀中";
    let roundtrip = byte_to_utf16_offset(sample, ByteOffset(5)) == Some(Utf16UnitOffset(3))
        && utf16_to_byte_offset(sample, Utf16UnitOffset(3)) == Some(ByteOffset(5))
        && utf16_to_byte_offset(sample, Utf16UnitOffset(2)).is_none();
    let classify_ok = classify_line("ascii") == LineRenderPath::MonospaceGlyphGrid
        && classify_line("日本語") == LineRenderPath::ShapedComplex
        && classify_line("👩‍💻") == LineRenderPath::ShapedComplex;
    let hi = HeightIndex::from_line_heights(&[16, 32, 16]);
    let hi_ok = hi.line_at_y(20) == Some((1, 4)) && hi.total_height_px() == 64;

    GateResult {
        id: "VER-SURF-36-text-offsets",
        passed: roundtrip && classify_ok && hi_ok,
        detail: "UTF-16 surrogate guard, complex promotion, and HeightIndex verified".to_owned(),
    }
}

pub(super) fn gate_w3_virtual_editor_50k() -> GateResult {
    let mut lines: Vec<String> = (0..50_000).map(|i| format!("let v = {i};")).collect();
    lines[1] = "日本語".to_owned();
    lines[2] = "👩‍💻 ok".to_owned();
    let editor = CodeEditorWidget::new(1, "Editor", lines, 320);
    let mut list = SrxDisplayList::new();
    let painted = editor.paint(
        Rect::new(0, 0, 640, 320),
        SbcThemeId::PrangriDark,
        &mut list,
    );
    let ok = validate_node_spec(&editor)
        && list.finalize().is_ok()
        && matches!(
            painted,
            Ok(s) if s.visible_lines <= 25 && s.glyph_slab_lines > 0 && s.shaped_run_lines > 0
        );
    GateResult {
        id: "W3-virtual-editor-50k",
        passed: ok,
        detail: "50k-line pull viewport paints <=25 rows with shaped promotion".to_owned(),
    }
}

pub(super) fn gate_ver_surf_06_widgets_a11y_palette_tv() -> GateResult {
    let diff = UnifiedDiffWidget::new(
        2,
        "Diff",
        vec![
            DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(1),
                text: "ok".to_owned(),
            },
            DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(1),
                new_line: None,
                text: "old".to_owned(),
            },
        ],
        64,
    );
    let mut palette = CommandPaletteWidget::new(
        3,
        "Palette",
        vec![
            PaletteItem {
                id: 1,
                label: "Save File".to_owned(),
                shortcut: "Ctrl+S".to_owned(),
                category: "File".to_owned(),
            },
            PaletteItem {
                id: 2,
                label: "Open File".to_owned(),
                shortcut: "Ctrl+O".to_owned(),
                category: "File".to_owned(),
            },
        ],
        4,
    );
    palette.set_query("sf");
    let pal_ok = palette.selected_item().map(|i| i.id) == Some(1);
    palette.set_query("");
    palette.move_up();
    let wrap_ok = palette.selected_item().map(|i| i.id) == Some(2);

    let card = SafetyCapsuleCard::new(
        4,
        "Cedar Approval",
        "Blocked action",
        RiskTier::Blocked,
        true,
    );
    let grid_res = NormalizedTileGrid::new(
        2,
        1,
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
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
        ],
    );
    let Ok(grid) = grid_res else {
        return GateResult {
            id: "VER-SURF-06-widgets-a11y-palette-tv",
            passed: false,
            detail: "TV grid init failed".to_owned(),
        };
    };
    let mut board = TileWallboardWidget::new(5, "Wallboard", grid);
    board.advance_oled_tick();
    let vp = Rect::new(0, 0, 1920, 1080);
    let safe = TileWallboardWidget::safe_inset_rect(vp);

    let mut list = SrxDisplayList::new();
    let painted_ok = diff
        .paint(
            Rect::new(0, 0, 320, 64),
            SbcThemeId::PrangriDark,
            true,
            &mut list,
        )
        .is_ok()
        && palette
            .paint(
                Rect::new(0, 0, 320, 120),
                SbcThemeId::PrangriDark,
                &mut list,
            )
            .is_ok()
        && card
            .paint(Rect::new(0, 0, 320, 96), SbcThemeId::PrangriDark, &mut list)
            .is_ok()
        && board.paint(vp, SbcThemeId::PrangriDark, &mut list).is_ok()
        && list.finalize().is_ok();
    let a11y_ok = validate_node_spec(&diff)
        && validate_node_spec(&palette)
        && validate_node_spec(&card)
        && validate_node_spec(&board);
    let passed = painted_ok
        && a11y_ok
        && pal_ok
        && wrap_ok
        && card.badge().sealed == 1
        && safe == Rect::new(96, 54, 1728, 972);
    GateResult {
        id: "VER-SURF-06-widgets-a11y-palette-tv",
        passed,
        detail: "diff, palette wrap, sealed SafetyCapsule, and 5% TV overscan verified".to_owned(),
    }
}

pub(super) fn gate_ver_surf_68_component_catalog_showcase() -> GateResult {
    match crate::showcase::run_showcase(false) {
        Ok(report) => GateResult {
            id: "VER-SURF-68-component-catalog-showcase",
            passed: report.all_passed,
            detail: format!(
                "tier1={} ({}) tier2={}/{} dormancy={} tier3={} scenes={}",
                report.tier1_passed,
                report.tier1_states_checked,
                report.tier2_catalog_covered,
                report.tier2_catalog_total,
                report.tier2_dormancy_passed,
                report.tier3_passed,
                report.scenes.len()
            ),
        },
        Err(err) => GateResult {
            id: "VER-SURF-68-component-catalog-showcase",
            passed: false,
            detail: err,
        },
    }
}
