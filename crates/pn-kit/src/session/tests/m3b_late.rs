//! M3B batch 11 and 12 widgets across six surfaces.

use super::*;

#[test]
fn host_renders_m3b_batch11_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use std::collections::BTreeSet;

    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_sbc::{RiskTier, SbcThemeId};
    use pn_widgets::{
        CopyableCodeChip, DualRangeSlider, HitMap, JsonTreeInspector, JsonTreeNode, JsonValueKind,
        LinkButton, LinkTargetKind, PaintContext, RenderContext, SafetyCapsuleCard, TransferItem,
        TransferList,
    };

    let mut host = PnKitHost::new()?;
    let specs = [
        (SurfaceKind::Desktop, 320u32, 240u32),
        (SurfaceKind::Web, 320, 240),
        (SurfaceKind::Mobile, 320, 240),
        (SurfaceKind::Tablet, 320, 240),
        (SurfaceKind::Tv10ft, 640, 360),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];
    let catalog_ids = [
        "controls.dual_range_slider",
        "controls.copyable_code_chip",
        "controls.link_button",
        "composites.transfer_list",
        "composites.json_tree_inspector",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());

        let slider =
            DualRangeSlider::new(WidgetId(16001), "Latency", 0, 100, 15, 65, 5).with_unit("ms");
        let chip = CopyableCodeChip::new(WidgetId(16002), "Token", "sk-1234567890abcdef")
            .with_masked(true);
        let link = LinkButton::new(
            WidgetId(16003),
            "Docs",
            "https://prangri.dev/docs",
            LinkTargetKind::Docs,
        );
        let transfer = TransferList::new(
            WidgetId(16004),
            "Flags",
            vec![TransferItem::new(1, "SBC"), TransferItem::new(2, "Web")],
            vec![TransferItem::new(3, "TV")],
        );
        let mut inspector = JsonTreeInspector::new(
            WidgetId(16005),
            "Config",
            vec![
                JsonTreeNode::container(1, None, 0, "prangri", JsonValueKind::Object, true),
                JsonTreeNode::leaf(2, Some(0), 1, "catalog", JsonValueKind::Number, "73"),
                JsonTreeNode::leaf(3, Some(0), 1, "idle", JsonValueKind::String, "0Hz"),
            ],
            16,
            48,
        );
        let card =
            SafetyCapsuleCard::new(16099, "Batch11 Gate", "Sealed 73/73", RiskTier::High, true);
        let mut overlays = OverlayDispatcher::new();
        overlays
            .push(OverlayEntry {
                id: 16099,
                layer: OverlayLayer::SafetyModal,
                title: "Batch11 Gate".to_owned(),
                bounds: Rect::new(8, 8, 220, 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let expected_band2_ops = {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            slider
                .paint(&mut ctx, Rect::new(8, 8, 220, 32))
                .map_err(|_| KitError::InvalidSurface)?;
            chip.paint(&mut ctx, Rect::new(8, 44, 220, 28))
                .map_err(|_| KitError::InvalidSurface)?;
            link.paint(&mut ctx, Rect::new(8, 76, 160, 24))
                .map_err(|_| KitError::InvalidSurface)?;
            transfer
                .paint(&mut ctx, Rect::new(8, 104, 280, 64))
                .map_err(|_| KitError::InvalidSurface)?;
            inspector
                .paint(&mut ctx, Rect::new(8, 172, 280, 56))
                .map_err(|_| KitError::InvalidSurface)?;
            let ops_before_seal = ctx.op_count();
            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = card
                .paint_with_context(Rect::new(8, 8, 220, 48), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            band2_ops
        };

        assert!(expected_band2_ops > 0);
        assert_eq!(
            list.band_counts()[RenderBand::Overlay as usize],
            expected_band2_ops
        );
        let mut seen = BTreeSet::new();
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0);
            assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
        }

        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        assert_eq!(out.ops_executed, list.len());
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
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}

#[test]
fn host_renders_m3b_batch12_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
    use std::collections::BTreeSet;

    use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
    use pn_sbc::{RiskTier, SbcThemeId};
    use pn_widgets::{
        BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric, GaugeTone,
        HitMap, IslandCtaCard, PaintContext, PipelineFlowDiagram, PipelineStage, RadialGaugeStrip,
        RenderContext, SafetyCapsuleCard,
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
        "controls.radial_gauge_strip",
        "composites.comparison_matrix",
        "composites.bento_grid",
        "composites.pipeline_flow_diagram",
        "composites.island_cta_card",
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        for id in catalog_ids {
            assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
            let _ = host.mount_catalog_widget(handle, id)?;
        }
        assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());

        let inner_w = w.saturating_sub(16);
        let gauges = RadialGaugeStrip::new(
            WidgetId(18001),
            "Budgets",
            vec![
                GaugeMetric::new(1, "100%", "Zero JS", "Pass", 100, GaugeTone::Ok),
                GaugeMetric::new(2, "0 Hz", "Idle", "Pass", 100, GaugeTone::Accent),
            ],
        );
        let compare = ComparisonMatrix::new(
            WidgetId(18002),
            "Compare",
            "Legacy",
            "Prangri",
            vec![ComparisonRow::new(
                1,
                "RAM",
                "180 MiB",
                25,
                "32 MiB",
                95,
                "-82%",
                GaugeTone::Ok,
            )],
        )
        .with_evidence("Evidence", "Measured");
        let bento = BentoGrid::new(
            WidgetId(18003),
            "Pillars",
            vec![
                BentoCard::new(1, 6, "Core", "Zero Deps", "Pure Rust", GaugeTone::Accent)
                    .with_href("https://prangri.dev/docs"),
                BentoCard::new(2, 6, "Safety", "Band 2", "Sealed", GaugeTone::Ok)
                    .with_foot("PN-ASSURE"),
            ],
        );
        let flow = PipelineFlowDiagram::new(
            WidgetId(18004),
            "Pipeline",
            vec![
                PipelineStage::new(1, "01", "Layout", "Flex", GaugeTone::Info),
                PipelineStage::new(2, "02", "Paint", "Band 2", GaugeTone::Ok),
            ],
        );
        let cta = IslandCtaCard::new(
            WidgetId(18005),
            "Launch",
            "Prangri",
            "Six Surfaces",
            "Docs",
            "https://prangri.dev/docs",
        )
        .with_secondary("Repo", "/repo")
        .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);

        let card =
            SafetyCapsuleCard::new(18099, "Batch12 Gate", "Sealed 78/78", RiskTier::High, true);
        let mut overlays = OverlayDispatcher::new();
        overlays
            .push(OverlayEntry {
                id: 18099,
                layer: OverlayLayer::SafetyModal,
                title: "Batch12 Gate".to_owned(),
                bounds: Rect::new(8, 8, inner_w, 48),
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let expected_band2_ops = {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            gauges
                .paint(&mut ctx, Rect::new(8, 8, inner_w, 40))
                .map_err(|_| KitError::InvalidSurface)?;
            compare
                .paint(&mut ctx, Rect::new(8, 52, inner_w, 56))
                .map_err(|_| KitError::InvalidSurface)?;
            bento
                .paint(&mut ctx, Rect::new(8, 112, inner_w, 44))
                .map_err(|_| KitError::InvalidSurface)?;
            flow.paint(&mut ctx, Rect::new(8, 160, inner_w, 32))
                .map_err(|_| KitError::InvalidSurface)?;
            cta.paint(&mut ctx, Rect::new(8, 196, inner_w, 36))
                .map_err(|_| KitError::InvalidSurface)?;
            let ops_before_seal = ctx.op_count();
            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = card
                .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            band2_ops
        };

        assert!(expected_band2_ops > 0);
        assert_eq!(
            list.band_counts()[RenderBand::Overlay as usize],
            expected_band2_ops
        );
        let mut seen = BTreeSet::new();
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0);
            assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
        }

        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        assert_eq!(out.ops_executed, list.len());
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
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}
