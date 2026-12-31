//! Integration contract tests for `crates/pn-widgets`.

use core::error::Error;

use pn_core::{
    A11yNodeSpec, A11yRole, DisplayListError, DisplayOp, NormalizedTileGrid, Rect, RenderBackend,
    RenderBand, SrxDisplayList, TileSlot, validate_node_spec,
};
use pn_layout::ByteOffset;
use pn_render::SoftwareCompositor;
use pn_sbc::{RiskTier, SbcThemeId, theme_swatches};
use pn_widgets::{
    AmbientUsageBadge, CodeEditorWidget, CommandPaletteWidget, DiffFileSection, DiffHunkRisk,
    DiffLine, DiffLineKind, HitMap, MAX_SHAPED_RUNS, PaintContext, PaletteItem,
    PlanChecklistWidget, PlanStepItem, PlanStepKind, RenderContext, SafetyCapsuleCard,
    SurfaceProfile, TileWallboardWidget, UnifiedDiffWidget, UsageSnapshot, VirtualViewport,
    classify_hunk_risk, format_ambient_usage_badge, fuzzy_score, risk_tier_tag,
};

#[test]
fn virtual_viewport_100k_lines_scrolls_clamps_and_emits_scrollbar() -> Result<(), DisplayListError>
{
    let mut vp = VirtualViewport::uniform(100_000, 16, 320);
    assert_eq!(vp.line_count(), 100_000);
    assert_eq!(vp.total_height_px(), 1_600_000);
    assert_eq!(vp.visible_range(), 0..20);

    vp.set_scroll_y(u32::MAX);
    assert_eq!(vp.scroll_y_px(), vp.max_scroll_y_px());

    vp.set_scroll_y(0);
    vp.ensure_line_visible(500);
    assert!(vp.visible_range().contains(&500));

    vp.scroll_by(-16);
    assert!(vp.scroll_y_px() < 500 * 16);

    let mut list = SrxDisplayList::new();
    vp.emit_scrollbar(
        Rect::new(0, 0, 400, 320),
        0xFF10_141C,
        0xFF55_6677,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(list.len(), 2);
    Ok(())
}

#[test]
fn code_editor_50k_lines_paints_only_visible_rows_and_promotes_complex_scripts()
-> Result<(), DisplayListError> {
    let mut lines: Vec<String> = (0..50_000).map(|i| format!("let x = {i};")).collect();
    lines[1] = "日本語テスト".to_owned();
    lines[2] = "👩‍💻 emoji".to_owned();

    let mut editor = CodeEditorWidget::new(10, "Main Editor", lines, 320);
    assert!(validate_node_spec(&editor));
    assert!(!editor.set_caret(1, ByteOffset(1))); // splits UTF-8 CJK char
    assert!(editor.set_caret(1, ByteOffset(3)));
    editor.set_ime_preedit(true);
    editor.set_buffer_rev(7);
    assert_eq!(editor.buffer_rev(), 7);

    let mut list = SrxDisplayList::new();
    let stats = editor.paint(
        Rect::new(0, 0, 640, 320),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;
    list.finalize()?;

    assert_eq!(stats.visible_lines, 20);
    assert_eq!(stats.shaped_run_lines, 2);
    assert_eq!(stats.glyph_slab_lines, 18);
    assert!(stats.ime_underline_emitted);
    assert!(
        list.ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShapedRun { .. }))
    );
    Ok(())
}

#[test]
fn code_editor_shaped_run_ids_resolve_in_paint_context_table_and_rasterize()
-> Result<(), Box<dyn Error>> {
    let bounds = Rect::new(0, 0, 320, 64);
    let complex = ["日本語", "مرحبا"];
    let editor = CodeEditorWidget::new(
        11,
        "Editor",
        vec![
            "ascii".to_owned(),
            complex[0].to_owned(),
            complex[1].to_owned(),
        ],
        bounds.height,
    );
    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let stats = {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        let stats = editor.paint_with_context(bounds, &mut ctx)?;
        ctx.finalize()?;
        stats
    };
    assert_eq!(stats.glyph_slab_lines, 1);
    assert_eq!(stats.shaped_run_lines, 2);

    // Every emitted ShapedRun id joins the PaintContext table entry that holds the row text.
    let emitted: Vec<(Rect, u64)> = list
        .ops()
        .iter()
        .filter_map(|t| match t.op {
            DisplayOp::ShapedRun { rect, run_id, .. } => Some((rect, run_id)),
            _ => None,
        })
        .collect();
    assert_eq!(emitted.len(), 2);
    assert_eq!(shaped_runs.len(), 2);
    for ((_, run_id), expected) in emitted.iter().zip(complex) {
        let text = shaped_runs
            .iter()
            .find(|(id, _)| id == run_id)
            .map(|(_, text)| text.as_str());
        assert_eq!(
            text,
            Some(expected),
            "ShapedRun id {run_id} is missing from the table"
        );
    }

    // The table registered into the compositor paints fg_primary glyph pixels on each row.
    let swatches = theme_swatches(SbcThemeId::SharbhDark);
    let mut comp = SoftwareCompositor::new(bounds.width, bounds.height, swatches.bg_canvas)?;
    comp.set_glyph_buffer_str(&glyph_buf);
    for (run_id, text) in &shaped_runs {
        comp.register_shaped_run(*run_id, text.as_str());
    }
    comp.submit_frame(&list, &[])?;
    let fg = swatches.fg_primary.to_be_bytes();
    let surface = comp.surface();
    let stride = surface.width() as usize * 4;
    for (rect, run_id) in &emitted {
        let fg_pixels = (0..rect.height as usize)
            .flat_map(|dy| (0..rect.width as usize).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| {
                let idx = (rect.y as usize + dy) * stride + (rect.x as usize + dx) * 4;
                surface.pixels().get(idx..idx + 3) == Some(&fg[1..4])
            })
            .count();
        assert!(
            fg_pixels > 0,
            "ShapedRun {run_id} row at y={} is blank",
            rect.y
        );
    }
    Ok(())
}

#[test]
fn code_editor_shaped_run_cap_degrades_row_to_glyph_slab() -> Result<(), DisplayListError> {
    let bounds = Rect::new(0, 0, 320, 64);
    let editor = CodeEditorWidget::new(12, "Editor", vec!["日本語".to_owned()], bounds.height);
    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    // A table that already holds MAX_SHAPED_RUNS entries rejects the next registration.
    let mut shaped_runs: Vec<(u64, String)> = (1..=MAX_SHAPED_RUNS as u64)
        .map(|id| (id, "x".to_owned()))
        .collect();
    let mut hit_map = HitMap::new();
    let (stats, cap_hits) = {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        let stats = editor.paint_with_context(bounds, &mut ctx)?;
        ctx.finalize()?;
        (stats, ctx.shaped_run_cap_hits())
    };
    assert_eq!(cap_hits, 1);
    assert_eq!(stats.visible_lines, 1);
    assert_eq!(stats.shaped_run_lines, 0);
    assert_eq!(stats.glyph_slab_lines, 1);
    assert_eq!(shaped_runs.len(), MAX_SHAPED_RUNS);
    assert!(
        !list
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShapedRun { .. }))
    );
    // The degraded row renders through GlyphSlab from the shared glyph buffer (9 UTF-8 bytes).
    assert!(
        list.ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::GlyphSlab { glyph_len: 9, .. }))
    );
    assert_eq!(glyph_buf, "日本語");
    Ok(())
}

#[test]
fn unified_diff_widget_computes_summary_and_paints_bounded_rows() -> Result<(), DisplayListError> {
    assert_eq!(DiffLineKind::Added.sigil(), '+');
    assert_eq!(DiffLineKind::Removed.sigil(), '-');
    assert_eq!(DiffLineKind::HunkHeader.sigil(), '@');

    let lines = vec![
        DiffLine {
            kind: DiffLineKind::HunkHeader,
            old_line: None,
            new_line: None,
            text: "@@ -1,2 +1,3 @@".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(1),
            new_line: None,
            text: "old()".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "new_a()".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(2),
            text: "new_b()".to_owned(),
        },
    ];
    let diff = UnifiedDiffWidget::new(20, "Diff Viewer", lines, 32);
    assert!(validate_node_spec(&diff));
    let summary = diff.summary();
    assert_eq!(summary.hunks, 1);
    assert_eq!(summary.deletions, 1);
    assert_eq!(summary.additions, 2);

    let mut list = SrxDisplayList::new();
    let painted = diff.paint(
        Rect::new(0, 0, 480, 32),
        SbcThemeId::PrangriDark,
        true,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 2);
    Ok(())
}

#[test]
fn command_palette_fuzzy_ranking_roving_wrap_and_overlay_paint() -> Result<(), DisplayListError> {
    assert_eq!(fuzzy_score("", "Anything"), Some(0));
    assert!(
        fuzzy_score("op", "Open Project").unwrap_or(0)
            > fuzzy_score("op", "Foo Bar Plan").unwrap_or(0)
    );
    assert_eq!(fuzzy_score("zzz", "Open Project"), None);

    let items = vec![
        PaletteItem {
            id: 1,
            label: "Show Logs".to_owned(),
            shortcut: "Ctrl+L".to_owned(),
            category: "View".to_owned(),
        },
        PaletteItem {
            id: 2,
            label: "Save File".to_owned(),
            shortcut: "Ctrl+S".to_owned(),
            category: "File".to_owned(),
        },
        PaletteItem {
            id: 3,
            label: "Open File".to_owned(),
            shortcut: "Ctrl+O".to_owned(),
            category: "File".to_owned(),
        },
    ];
    let mut palette = CommandPaletteWidget::new(30, "Command Palette", items, 2);
    assert!(validate_node_spec(&palette));
    palette.set_query("sf");
    assert_eq!(palette.matches().len(), 1);
    assert_eq!(palette.selected_item().map(|i| i.id), Some(2));

    palette.set_query("");
    assert_eq!(palette.selected_item().map(|i| i.id), Some(1));
    palette.move_up();
    assert_eq!(palette.selected_item().map(|i| i.id), Some(3));
    palette.move_down();
    assert_eq!(palette.selected_item().map(|i| i.id), Some(1));

    let mut list = SrxDisplayList::new();
    let painted = palette.paint(
        Rect::new(40, 40, 320, 120),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 2);
    assert!(list.band_counts()[RenderBand::Overlay as usize] >= 4);
    Ok(())
}

#[test]
fn safety_capsule_and_tv_tile_wallboard_enforce_sealed_badge_and_overscan()
-> Result<(), Box<dyn core::error::Error>> {
    assert_eq!(risk_tier_tag(RiskTier::Blocked), "[BLKD]");
    let card = SafetyCapsuleCard::new(
        40,
        "Cedar Approval",
        "Non-reversible command",
        RiskTier::Blocked,
        true,
    );
    assert!(validate_node_spec(&card));
    assert_eq!(card.badge().sealed, 1);

    let mut list = SrxDisplayList::new();
    card.paint(
        Rect::new(100, 100, 360, 120),
        SbcThemeId::PrangriDark,
        &mut list,
    )?;

    let grid = NormalizedTileGrid::new(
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
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
            TileSlot {
                id: 3,
                col: 0,
                row: 1,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
        ],
    )?;
    let mut board = TileWallboardWidget::new(50, "TV Wallboard", grid);
    assert!(validate_node_spec(&board));
    board.advance_oled_tick();
    assert_eq!(board.oled_tick(), 1);

    let viewport = Rect::new(0, 0, 1920, 1080);
    let safe = TileWallboardWidget::safe_inset_rect(viewport);
    assert_eq!(safe, Rect::new(96, 54, 1728, 972));

    let rects = board.tile_rects(viewport);
    assert_eq!(rects.len(), 3);
    for (_, r) in &rects {
        assert!(r.x >= safe.x - 6 && r.y >= safe.y - 6);
        assert!(r.x + r.width as i32 <= safe.x + safe.width as i32 + 6);
        assert!(r.y + r.height as i32 <= safe.y + safe.height as i32 + 6);
    }

    let painted = board.paint(viewport, SbcThemeId::PrangriDark, &mut list)?;
    list.finalize()?;
    assert_eq!(painted, 3);
    Ok(())
}

#[test]
fn unified_diff_risk_sorting_auto_folds_boilerplate_and_toggles_expand()
-> Result<(), DisplayListError> {
    assert_eq!(
        classify_hunk_risk("Cargo.lock", "+checksum = 1"),
        DiffHunkRisk::Boilerplate
    );
    assert_eq!(
        classify_hunk_risk("src/lib.rs", "+pub fn add() {}"),
        DiffHunkRisk::Normal
    );
    assert_eq!(
        classify_hunk_risk("policies/main.cedar", "+permit(principal);"),
        DiffHunkRisk::High
    );
    assert_eq!(
        classify_hunk_risk("src/net.rs", "+unsafe { ptr::read(p) }"),
        DiffHunkRisk::High
    );

    let sections = vec![
        DiffFileSection::new(
            "Cargo.lock",
            vec![DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(1),
                text: "version = \"2\"".to_owned(),
            }],
        ),
        DiffFileSection::new(
            "src/lib.rs",
            vec![DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(1),
                text: "pub fn ok() {}".to_owned(),
            }],
        ),
        DiffFileSection::new(
            "policies/main.cedar",
            vec![DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(1),
                text: "permit(principal);".to_owned(),
            }],
        ),
    ];

    let mut diff = UnifiedDiffWidget::from_sections(60, "Risk Diff", sections, 160);
    assert!(validate_node_spec(&diff));
    assert_eq!(diff.risk_counts(), (1, 1, 1));
    assert_eq!(diff.sections()[0].path, "policies/main.cedar");
    assert_eq!(diff.sections()[1].path, "src/lib.rs");
    assert_eq!(diff.sections()[2].path, "Cargo.lock");
    assert!(!diff.sections()[0].folded);
    assert!(!diff.sections()[1].folded);
    assert!(diff.sections()[2].folded);
    assert_eq!(diff.lines().len(), 5);
    assert!(
        diff.lines()[0]
            .text
            .starts_with("[HIGH] policies/main.cedar")
    );
    assert!(diff.lines()[4].text.contains("[folded]"));

    assert!(!diff.toggle_section_fold(2));
    assert_eq!(diff.lines().len(), 6);
    assert!(!diff.toggle_section_fold(99));

    let mut list = SrxDisplayList::new();
    let painted = diff.paint(
        Rect::new(0, 0, 640, 160),
        SbcThemeId::PrangriDark,
        true,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 6);
    Ok(())
}

#[test]
fn plan_checklist_widget_navigation_sanitization_toggle_and_paint() -> Result<(), DisplayListError>
{
    let items = vec![
        PlanStepItem {
            id: 1,
            kind: PlanStepKind::Read,
            summary: "Read\nconfig\x1b[31m".to_owned(),
            selected: true,
            risk: RiskTier::Low,
        },
        PlanStepItem {
            id: 2,
            kind: PlanStepKind::Write,
            summary: "Edit handler".to_owned(),
            selected: true,
            risk: RiskTier::High,
        },
        PlanStepItem {
            id: 3,
            kind: PlanStepKind::Delete,
            summary: "Drop temp".to_owned(),
            selected: false,
            risk: RiskTier::Blocked,
        },
    ];
    let mut checklist = PlanChecklistWidget::new(70, "Plan", items, 48);
    assert!(validate_node_spec(&checklist));
    assert_eq!(checklist.total_count(), 3);
    assert_eq!(checklist.selected_count(), 2);
    assert_eq!(checklist.selected_ids(), vec![1, 2]);

    let row0 = checklist.format_row(0).unwrap_or_default();
    assert!(row0.starts_with("> [x] [READ] [LOW] Read config"));
    assert!(!row0.contains("[31m"));
    assert!(!row0.contains('\n') && !row0.contains('\x1b'));

    checklist.move_up();
    assert_eq!(checklist.cursor(), 2);
    assert_eq!(checklist.toggle_cursor(), Some(true));
    assert_eq!(checklist.selected_ids(), vec![1, 2, 3]);

    checklist.clear_all();
    assert_eq!(checklist.selected_count(), 0);
    checklist.select_all();
    assert_eq!(checklist.selected_count(), 3);
    checklist.move_down();
    assert_eq!(checklist.cursor(), 0);

    let mut list = SrxDisplayList::new();
    let painted = checklist.paint(
        Rect::new(0, 0, 480, 48),
        SbcThemeId::PrangriDark,
        true,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(painted, 2);
    Ok(())
}

#[test]
fn ambient_usage_badge_formats_alerts_and_uses_sealed_palette() -> Result<(), DisplayListError> {
    let (ok_lbl, ok_alert) = format_ambient_usage_badge(800, 100, 100_000, 500_000, "closed");
    assert_eq!(ok_lbl, "900 tok · $0.10/$0.50");
    assert!(!ok_alert);

    let (cap_lbl, cap_alert) = format_ambient_usage_badge(10_000, 2_500, 420_000, 500_000, "ok");
    assert_eq!(cap_lbl, "12.5k tok · $0.42/$0.50");
    assert!(cap_alert);

    let (brk_lbl, brk_alert) = format_ambient_usage_badge(1_500_000, 0, 1_230_000, 0, "open");
    assert_eq!(brk_lbl, "1.5M tok · $1.23 [OPEN]");
    assert!(brk_alert);

    let mut badge = AmbientUsageBadge::new(
        80,
        UsageSnapshot {
            prompt_tokens: 500,
            completion_tokens: 200,
            total_usd_micros: 50_000,
            task_usd_cap_micros: 500_000,
            breaker_state: "closed".to_owned(),
        },
    );
    assert!(validate_node_spec(&badge));
    assert_eq!(badge.a11y_role(), A11yRole::Pane);
    assert!(!badge.is_alert());

    badge.update(UsageSnapshot {
        prompt_tokens: 10_000,
        completion_tokens: 2_500,
        total_usd_micros: 450_000,
        task_usd_cap_micros: 500_000,
        breaker_state: "open".to_owned(),
    });
    assert_eq!(badge.a11y_role(), A11yRole::SafetyBanner);
    assert!(badge.is_alert());

    let mut list = SrxDisplayList::new();
    badge.paint(
        Rect::new(0, 0, 240, 16),
        SbcThemeId::PrangriDark,
        true,
        &mut list,
    )?;
    list.finalize()?;
    assert_eq!(list.len(), 3);
    Ok(())
}
