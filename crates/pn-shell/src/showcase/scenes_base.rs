//! Base scenes: core controls, ADE widgets, overlays, TV, and SBC.

use std::collections::BTreeSet;

use super::{
    SHOWCASE_HEIGHT, SHOWCASE_WIDTH, ShowcaseSceneResult,
    harness::{SceneFrame, SceneSpec, finish_scene},
};
use pn_core::{
    AriaMirrorBuilder, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityProfile,
    NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, RenderBackend,
    SafetyModalMeta, SrxDisplayList, TileSlot, WidgetEvent, WidgetId,
};
use pn_layout::{ByteOffset, FlexDirection};
use pn_render::DisplayListCellBackend;
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind, build_theme_palette};
use pn_widgets::{
    ActionItem, ActionList, ActionListOrientation, AmbientUsageBadge, ButtonBar, CodeEditorWidget,
    CommandPaletteWidget, DensityProfile, DiffLine, DiffLineKind, FidelityControlWidget, HitMap,
    PaintContext, PaletteItem, PlanChecklistWidget, PlanStepItem, PlanStepKind, RenderContext,
    SafetyCapsuleCard, SplitTabStrip, SurfaceProfile, TabItem, TextField, ThreadCard,
    ThreadCardKind, ThreadTimelineWidget, TileWallboardWidget, UnifiedDiffWidget, UsageSnapshot,
};

pub(super) fn scene_desktop_core_controls(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut field = TextField::new(WidgetId(1001), "Query", "Search workspace", 64);
    let _ = field.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(1001)),
    });
    let actions = ActionList::new(
        WidgetId(1002),
        "Actions",
        vec![
            ActionItem::new(1003, "Run Verify"),
            ActionItem::new(1004, "Disabled").with_disabled(true),
        ],
        ActionListOrientation::Vertical,
    );
    let bar = ButtonBar::new(
        WidgetId(1005),
        "Toolbar",
        vec![
            ActionItem::new(1006, "Allow"),
            ActionItem::new(1007, "Deny"),
        ],
        ActionListOrientation::Horizontal,
    );
    let strip = SplitTabStrip::new(
        WidgetId(1008),
        "Views",
        vec![TabItem::new(1009, "Editor"), TabItem::new(1010, "Diff")],
        FlexDirection::Row,
        6_000,
        4,
    );
    let usage = AmbientUsageBadge::new(
        1011,
        UsageSnapshot {
            prompt_tokens: 120,
            completion_tokens: 45,
            total_usd_micros: 12_000,
            task_usd_cap_micros: 1_000_000,
            breaker_state: "closed".to_owned(),
        },
    );

    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 10);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field
            .paint(&mut ctx, Rect::new(4, 4, 152, 24))
            .map_err(|e| e.to_string())?;
        actions
            .paint(&mut ctx, Rect::new(4, 32, 152, 56))
            .map_err(|e| e.to_string())?;
        bar.paint(&mut ctx, Rect::new(4, 92, 152, 28))
            .map_err(|e| e.to_string())?;
        strip
            .paint(&mut ctx, Rect::new(160, 4, 156, 116))
            .map_err(|e| e.to_string())?;
        usage
            .paint_with_context(Rect::new(4, 128, 312, 24), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-core-controls",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "primitives.context",
                "primitives.input",
                "primitives.focus",
                "primitives.text_edit",
                "primitives.viewport",
                "controls.text_field",
                "controls.action_list",
                "controls.button_bar",
                "composites.split_tab_strip",
                "composites.ambient_usage_badge",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_ade_widgets(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut editor = CodeEditorWidget::new(
        2001,
        "Editor",
        vec!["fn main() {}".to_owned(), "let ok = true".to_owned()],
        64,
    );
    let _ = editor.set_caret(0, ByteOffset(3));
    editor.set_ime_preedit(true);

    let diff = UnifiedDiffWidget::new(
        2002,
        "Diff",
        vec![DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "seal_band2()".to_owned(),
        }],
        64,
    );
    let plan = PlanChecklistWidget::new(
        2003,
        "Plan",
        vec![PlanStepItem {
            id: 1,
            kind: PlanStepKind::Write,
            summary: "Verify showcase".to_owned(),
            selected: true,
            risk: RiskTier::Low,
        }],
        48,
    );
    let thread = ThreadTimelineWidget::new(
        2004,
        "Thread",
        WorkspaceKind::ThreadFirst,
        vec![ThreadCard {
            turn_id: 1,
            kind: ThreadCardKind::Prompt,
            title: "Run M4 gate".to_owned(),
            body: "Check hashes".to_owned(),
            provenance: None,
        }],
        48,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 20);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let _ = editor
            .paint_with_context(Rect::new(4, 4, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = diff
            .paint_with_context(Rect::new(162, 4, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = plan
            .paint_with_context(Rect::new(4, 92, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = thread
            .paint_with_context(Rect::new(162, 92, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-ade-widgets",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "composites.code_editor",
                "composites.unified_diff",
                "composites.plan_checklist",
                "composites.thread_timeline",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_desktop_overlays_sealed(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let palette = CommandPaletteWidget::new(
        3001,
        "Palette",
        vec![PaletteItem {
            id: 1,
            label: "Open Showcase".to_owned(),
            shortcut: "Cmd+K".to_owned(),
            category: "View".to_owned(),
        }],
        4,
    );
    let mut kernel = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 0);
    let fstate = kernel.set_mode(FidelityMode::Pinned(FidelityProfile::Balanced), 10);
    let fidelity = FidelityControlWidget::new(3002, "Fidelity", fstate, DensityProfile::Compact);
    let mut capsule = SafetyCapsuleCard::new(
        3003,
        "Approve",
        "Verify secret sk-proj-0123456789abcdef0123456789",
        RiskTier::High,
        true,
    );
    let _ = capsule.handle_escape_blocked();

    let mut overlays = OverlayDispatcher::new();
    overlays
        .push_safety_modal(
            OverlayEntry {
                id: 3003,
                layer: OverlayLayer::SafetyModal,
                title: "Approve".to_owned(),
                bounds: Rect::new(16, 16, 288, 96),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Verify approval".to_owned(),
                risk_tier_code: RiskTier::High as u8,
                cvd_safe: true,
            },
        )
        .map_err(|e| e.to_string())?;

    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, true, 30);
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
        let token = ctx.begin_band2_pass(&overlays).map_err(|e| e.to_string())?;
        let _ = palette
            .paint_with_context(Rect::new(12, 12, 144, 72), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        fidelity
            .paint_with_context(Rect::new(164, 12, 144, 60), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = capsule
            .paint_with_context(Rect::new(16, 92, 288, 76), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-overlays-sealed",
            expect_zero_band2: false,
            expect_sealed: true,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &[
                "composites.command_palette",
                "composites.fidelity_control",
                "composites.safety_capsule_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_tv_wallboard_10ft(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut grid = NormalizedTileGrid::new(
        2,
        1,
        vec![
            TileSlot {
                id: 4001,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
            TileSlot {
                id: 4002,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ],
    )
    .map_err(|e| e.to_string())?;
    grid.update_offline_duration(90);
    let wallboard = TileWallboardWidget::new(4000, "Wallboard", grid);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Tv10Foot, false, 40);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let _ = wallboard
            .paint_with_context(Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "tv-wallboard-10ft",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &["composites.tile_wallboard"],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

pub(super) fn scene_sbc_high_contrast_forced(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let field = TextField::new(WidgetId(5001), "Cmd", "Ready", 32);
    let actions = ActionList::new(
        WidgetId(5002),
        "SBC Actions",
        vec![
            ActionItem::new(5003, "Allow"),
            ActionItem::new(5004, "Deny"),
        ],
        ActionListOrientation::Horizontal,
    );
    let usage = AmbientUsageBadge::new(
        5005,
        UsageSnapshot {
            prompt_tokens: 10,
            completion_tokens: 5,
            total_usd_micros: 0,
            task_usd_cap_micros: 1_000_000,
            breaker_state: "closed".to_owned(),
        },
    );
    let capsule = SafetyCapsuleCard::new(5006, "SBC Guard", "Zero tiles", RiskTier::Medium, true);
    let mut overlays = OverlayDispatcher::new();
    overlays
        .push_safety_modal(
            OverlayEntry {
                id: 5006,
                layer: OverlayLayer::SafetyModal,
                title: "SBC Guard".to_owned(),
                bounds: Rect::new(8, 84, 304, 88),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Zero tiles".to_owned(),
                risk_tier_code: RiskTier::Medium as u8,
                cvd_safe: true,
            },
        )
        .map_err(|e| e.to_string())?;

    let render = RenderContext::new(SbcThemeId::HcDark, SurfaceProfile::Sbc512MiB, true, 50);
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
        field
            .paint(&mut ctx, Rect::new(8, 8, 304, 24))
            .map_err(|e| e.to_string())?;
        actions
            .paint(&mut ctx, Rect::new(8, 36, 180, 24))
            .map_err(|e| e.to_string())?;
        usage
            .paint_with_context(Rect::new(192, 36, 120, 24), &mut ctx)
            .map_err(|e| e.to_string())?;
        let token = ctx.begin_band2_pass(&overlays).map_err(|e| e.to_string())?;
        let _ = capsule
            .paint_with_context(Rect::new(8, 84, 304, 88), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    // Verify 0 B SBC vector-tile path renders cleanly onto an 80x24 DisplayListCellBackend.
    let mut cell = DisplayListCellBackend::new(80, 24, build_theme_palette(SbcThemeId::HcDark))
        .map_err(|e| format!("sbc-high-contrast-forced: cell init failed: {e}"))?;
    cell.set_glyph_buffer(glyph_buf.clone());
    cell.submit_frame(&list, &[Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT)])
        .map_err(|e| format!("sbc-high-contrast-forced: cell submit failed: {e}"))?;

    let sbc_zero_tiles = render.metrics.vector_tile_budget_bytes == 0;
    let mut res = finish_scene(
        SceneSpec {
            id: "sbc-high-contrast-forced",
            expect_zero_band2: false,
            expect_sealed: true,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &[
                "controls.text_field",
                "controls.action_list",
                "composites.ambient_usage_badge",
                "composites.safety_capsule_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )?;
    if !sbc_zero_tiles {
        res.passed = false;
        res.detail.push_str(" sbc_tiles_nonzero");
    }
    Ok(res)
}
