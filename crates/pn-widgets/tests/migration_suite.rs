//! Integration test verifying all 9 M3A-migrated widgets share one `PaintContext` (`ADR-0010`).

use core::error::Error;

use pn_core::{
    AriaMirrorBuilder, DisplayOp, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
    FidelityProfile, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBand, SafetyModalMeta, SrxDisplayList, TileSlot,
};
use pn_layout::ByteOffset;
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
use pn_widgets::composites::{
    AmbientUsageBadge, CodeEditorWidget, CommandPaletteWidget, FidelityControlWidget,
    PlanChecklistWidget, SafetyCapsuleCard, ThreadTimelineWidget, TileWallboardWidget,
    UnifiedDiffWidget,
};
use pn_widgets::{
    DensityProfile, DiffLine, DiffLineKind, HitMap, PaintContext, PaletteItem, PlanStepItem,
    PlanStepKind, RenderContext, SurfaceProfile, ThreadCard, ThreadCardKind, UsageSnapshot,
};

#[test]
fn nine_migrated_widgets_compose_in_one_paint_context_with_sealed_band2()
-> Result<(), Box<dyn Error>> {
    let mut editor = CodeEditorWidget::new(
        10,
        "Editor",
        vec!["fn main() {}".to_owned(), "日本語".to_owned()],
        64,
    );
    let _ = editor.set_caret(0, ByteOffset(3));
    editor.set_ime_preedit(true);

    let diff = UnifiedDiffWidget::new(
        11,
        "Diff",
        vec![DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "added_line".to_owned(),
        }],
        64,
    );
    let plan = PlanChecklistWidget::new(
        12,
        "Plan",
        vec![PlanStepItem {
            id: 1,
            kind: PlanStepKind::Write,
            summary: "Migrate widgets".to_owned(),
            selected: true,
            risk: RiskTier::Low,
        }],
        64,
    );
    let thread = ThreadTimelineWidget::new(
        13,
        "Thread",
        WorkspaceKind::ThreadFirst,
        vec![ThreadCard {
            turn_id: 1,
            kind: ThreadCardKind::Prompt,
            title: "Run M3A".to_owned(),
            body: "Verify parity".to_owned(),
            provenance: None,
        }],
        80,
    );
    let usage = AmbientUsageBadge::new(
        14,
        UsageSnapshot {
            prompt_tokens: 100,
            completion_tokens: 50,
            total_usd_micros: 10_000,
            task_usd_cap_micros: 1_000_000,
            breaker_state: "closed".to_owned(),
        },
    );
    let mut grid = NormalizedTileGrid::new(
        2,
        1,
        vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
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
    )?;
    grid.update_offline_duration(90);
    let wallboard = TileWallboardWidget::new(15, "Wallboard", grid);

    let palette = CommandPaletteWidget::new(
        16,
        "Palette",
        vec![PaletteItem {
            id: 1,
            label: "Open Diff".to_owned(),
            shortcut: "Cmd+D".to_owned(),
            category: "View".to_owned(),
        }],
        4,
    );
    let mut kernel = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 0);
    let fstate = kernel.set_mode(FidelityMode::Pinned(FidelityProfile::Balanced), 10);
    let fidelity = FidelityControlWidget::new(17, "Fidelity", fstate, DensityProfile::Spacious);
    let mut capsule = SafetyCapsuleCard::new(18, "Approve", "Write changes", RiskTier::High, true);
    let _ = capsule.handle_escape_blocked();

    let mut overlays = OverlayDispatcher::new();
    overlays.push_safety_modal(
        OverlayEntry {
            id: 18,
            layer: OverlayLayer::SafetyModal,
            title: "Approve".to_owned(),
            bounds: Rect::new(20, 20, 320, 100),
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Write changes".to_owned(),
            risk_tier_code: RiskTier::High as u8,
            cvd_safe: true,
        },
    )?;

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 10);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    aria.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());

    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let _ = editor.paint_with_context(Rect::new(0, 0, 320, 64), &mut ctx)?;
        let _ = diff.paint_with_context(Rect::new(0, 70, 320, 64), &mut ctx)?;
        let _ = plan.paint_with_context(Rect::new(0, 140, 320, 64), &mut ctx)?;
        let _ = thread.paint_with_context(Rect::new(0, 210, 320, 80), &mut ctx)?;
        usage.paint_with_context(Rect::new(0, 296, 200, 24), &mut ctx)?;
        let _ = wallboard.paint_with_context(Rect::new(330, 0, 320, 180), &mut ctx)?;

        let token = ctx.begin_band2_pass(&overlays)?;
        let _ = palette.paint_with_context(Rect::new(40, 40, 240, 120), &token, &mut ctx)?;
        fidelity.paint_with_context(Rect::new(60, 60, 240, 64), &token, &mut ctx)?;
        let _ = capsule.paint_with_context(Rect::new(20, 20, 320, 100), &token, &mut ctx)?;
        ctx.finalize()?;
    }

    // Caret/ImeUnderline moved into GlyphGrid and STALE moved into Chrome.
    assert!(list.ops().iter().any(|t| {
        t.band == RenderBand::GlyphGrid && matches!(t.op, DisplayOp::ImeUnderline { .. })
    }));
    assert!(!list.ops().iter().any(|t| {
        t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::ImeUnderline { .. })
    }));
    assert!(list.ops().iter().any(|t| {
        t.band == RenderBand::Chrome && matches!(t.op, DisplayOp::GlyphSlab { glyph_len: 5, .. })
    }));
    assert!(!list.ops().iter().any(|t| {
        t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::GlyphSlab { glyph_len: 5, .. })
    }));

    assert!(list.is_safety_sealed());
    // Every GlyphSlab offset/len stays strictly in UTF-8 char-boundary range inside glyph_buf.
    for tagged in list.ops() {
        if let DisplayOp::GlyphSlab {
            glyph_offset,
            glyph_len,
            ..
        } = tagged.op
        {
            let start = glyph_offset as usize;
            let end = start + glyph_len as usize;
            assert!(end <= glyph_buf.len());
            assert!(glyph_buf.is_char_boundary(start));
            assert!(glyph_buf.is_char_boundary(end));
        }
    }
    assert_eq!(glyph_buf.matches("STALE").count(), 1);
    assert!(glyph_buf.contains("fn main() {}"));
    assert!(glyph_buf.contains("+added_line"));
    assert!(glyph_buf.contains("Migrate widgets"));
    assert!(glyph_buf.contains("Run M3A"));
    assert!(glyph_buf.contains("Open Diff"));
    assert!(glyph_buf.contains("[HIGH] Approve"));
    assert_eq!(shaped_runs.len(), 1);
    assert!(hit_map.len() >= 9);

    let snap = aria.finish();
    assert!(snap.nodes.len() >= 9);
    assert!(snap.safety_modal_active);
    Ok(())
}
