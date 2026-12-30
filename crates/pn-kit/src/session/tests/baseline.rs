//! M2 and M3A baseline widgets across six surfaces.

use super::*;

#[test]
fn host_renders_m2_and_m3a_baseline_widgets_across_six_surfaces_with_seal() -> Result<(), KitError>
{
    use pn_core::{
        AriaMirrorBuilder, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
        FidelityProfile, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer,
        SafetyModalMeta, TileSlot, WidgetId,
    };
    use pn_layout::{ByteOffset, FlexDirection};
    use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
    use pn_widgets::composites::{
        AmbientUsageBadge, CodeEditorWidget, CommandPaletteWidget, FidelityControlWidget,
        PlanChecklistWidget, SafetyCapsuleCard, ThreadTimelineWidget, TileWallboardWidget,
        UnifiedDiffWidget,
    };
    use pn_widgets::{
        ActionItem, ActionList, ActionListOrientation, ButtonBar, DensityProfile, DiffLine,
        DiffLineKind, HitMap, PaintContext, PaletteItem, PlanStepItem, PlanStepKind, RenderContext,
        SplitTabStrip, TabItem, TextField, ThreadCard, ThreadCardKind, UsageSnapshot,
    };

    let mut host = PnKitHost::new()?;
    let specs = [
        (SurfaceKind::Desktop, 640u32, 360u32),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];
    let catalog_ids = [
        "controls.text_field",
        "controls.action_list",
        "controls.button_bar",
        "composites.split_tab_strip",
        "composites.code_editor",
        "composites.unified_diff",
        "composites.command_palette",
        "composites.safety_capsule_card",
        "composites.tile_wallboard",
        "composites.plan_checklist",
        "composites.thread_timeline",
        "composites.ambient_usage_badge",
        "composites.fidelity_control",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 10);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut overlays = OverlayDispatcher::new();
        overlays
            .push_safety_modal(
                OverlayEntry {
                    id: 6018,
                    layer: OverlayLayer::SafetyModal,
                    title: "Approve".to_owned(),
                    bounds: Rect::new(20, 20, w.saturating_sub(40).max(1), 96),
                    traps_focus: true,
                },
                SafetyModalMeta {
                    summary: "Verify baseline seal".to_owned(),
                    risk_tier_code: RiskTier::High as u8,
                    cvd_safe: true,
                },
            )
            .map_err(|_| KitError::InvalidSurface)?;
        aria.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());

        let text_field = TextField::new(WidgetId(6001), "Prompt", "Type...", 64);
        let action_list = ActionList::new(
            WidgetId(6002),
            "Actions",
            vec![ActionItem::new(1, "Run"), ActionItem::new(2, "Check")],
            ActionListOrientation::Vertical,
        );
        let button_bar = ButtonBar::new(
            WidgetId(6003),
            "Bar",
            vec![ActionItem::new(1, "Save"), ActionItem::new(2, "Cancel")],
            ActionListOrientation::Horizontal,
        );
        let split_tabs = SplitTabStrip::new(
            WidgetId(6004),
            "Tabs",
            vec![TabItem::new(1, "Main"), TabItem::new(2, "Diff")],
            FlexDirection::Row,
            5_000,
            6,
        );
        let mut editor = CodeEditorWidget::new(
            6010,
            "Editor",
            vec!["fn main() {}".to_owned(), "日本語".to_owned()],
            64,
        );
        let _ = editor.set_caret(0, ByteOffset(3));
        editor.set_ime_preedit(true);

        let diff = UnifiedDiffWidget::new(
            6011,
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
            6012,
            "Plan",
            vec![PlanStepItem {
                id: 1,
                kind: PlanStepKind::Write,
                summary: "Verify baseline".to_owned(),
                selected: true,
                risk: RiskTier::Low,
            }],
            64,
        );
        let thread = ThreadTimelineWidget::new(
            6013,
            "Thread",
            WorkspaceKind::ThreadFirst,
            vec![ThreadCard {
                turn_id: 1,
                kind: ThreadCardKind::Prompt,
                title: "Run M3A".to_owned(),
                body: "Six surfaces".to_owned(),
                provenance: None,
            }],
            80,
        );
        let usage = AmbientUsageBadge::new(
            6014,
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
        )
        .map_err(|_| KitError::InvalidSurface)?;
        grid.update_offline_duration(90);
        let wallboard = TileWallboardWidget::new(6015, "Wallboard", grid);

        let palette = CommandPaletteWidget::new(
            6016,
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
        let fidelity =
            FidelityControlWidget::new(6017, "Fidelity", fstate, DensityProfile::Spacious);
        let mut capsule = SafetyCapsuleCard::new(
            6018,
            "Approve",
            "Verify baseline seal",
            RiskTier::High,
            true,
        );
        let _ = capsule.handle_escape_blocked();

        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            text_field
                .paint(&mut ctx, Rect::new(8, 8, 140, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            action_list
                .paint(&mut ctx, Rect::new(152, 8, 140, 36))
                .map_err(|_| KitError::InvalidSurface)?;
            button_bar
                .paint(&mut ctx, Rect::new(8, 32, 140, 22))
                .map_err(|_| KitError::InvalidSurface)?;
            split_tabs
                .paint(&mut ctx, Rect::new(8, 56, 284, 24))
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = editor
                .paint_with_context(Rect::new(8, 82, 284, 48), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = diff
                .paint_with_context(Rect::new(8, 132, 284, 36), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = plan
                .paint_with_context(Rect::new(8, 170, 140, 36), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = thread
                .paint_with_context(Rect::new(152, 170, 140, 44), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            usage
                .paint_with_context(Rect::new(8, 208, 140, 22), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = wallboard
                .paint_with_context(Rect::new(8, 232, 284, 48), &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;

            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = palette
                .paint_with_context(Rect::new(24, 24, 240, 100), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            fidelity
                .paint_with_context(Rect::new(24, 128, 240, 56), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = capsule
                .paint_with_context(
                    Rect::new(20, 20, w.saturating_sub(40).max(1), 96),
                    &token,
                    &mut ctx,
                )
                .map_err(|_| KitError::InvalidSurface)?;
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
        }
        assert!(list.is_safety_sealed());
        let snap = aria.finish();
        assert!(
            snap.nodes.len() >= catalog_ids.len(),
            "expected >= {} ARIA nodes on {kind:?}, got {}",
            catalog_ids.len(),
            snap.nodes.len()
        );
        assert!(snap.safety_modal_active);
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
        } else {
            assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
            let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
        }
    }
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}
