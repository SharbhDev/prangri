//! Integration tests for M3B Batch 12 website component widgets (`78/78` `WIDGET_CATALOG`).

use pn_core::{
    A11yRole, AriaMirrorBuilder, KeyModifiers, Rect, SrxDisplayList, WidgetEvent, WidgetId,
    WidgetKey,
};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    BentoCard, BentoGrid, ComparisonMatrix, ComparisonMode, ComparisonRow, CtaBadge, GaugeMetric,
    GaugeTone, HitMap, IslandCtaCard, MAX_BENTO_CARDS, MAX_COMPARE_ROWS, MAX_CTA_BADGES,
    MAX_GAUGE_METRICS, MAX_PIPELINE_STAGES, PaintContext, PipelineFlowDiagram, PipelineStage,
    RadialGaugeStrip, RenderContext, SurfaceProfile, WIDGET_CATALOG, WidgetAction,
};

fn key(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    }
}

fn focus(id: WidgetId) -> WidgetEvent {
    WidgetEvent::FocusChanged { focused: Some(id) }
}

#[test]
fn radial_gauge_strip_caps_clamps_and_emits_status_aria() {
    let id = WidgetId(12_001);
    let metrics: Vec<GaugeMetric> = (0..(MAX_GAUGE_METRICS + 3))
        .map(|i| GaugeMetric::new(i as u64, "100%", "Metric", "Pass", 140, GaugeTone::Ok))
        .collect();
    let strip = RadialGaugeStrip::new(id, "Budgets", metrics);
    assert_eq!(strip.metrics().len(), MAX_GAUGE_METRICS);
    assert!(strip.metrics().iter().all(|m| m.pct == 100));

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(strip.paint(&mut ctx, Rect::new(0, 0, 320, 48)).is_ok());
    }
    assert_eq!(list.band_counts()[2], 0);
    let snap = aria.finish();
    assert_eq!(snap.nodes.len(), 1 + MAX_GAUGE_METRICS);
    assert_eq!(snap.nodes[0].role, A11yRole::Region);
    assert!(snap.nodes[1..].iter().all(|n| n.role == A11yRole::Status));
}

#[test]
fn comparison_matrix_cycles_modes_and_toggles_evidence() {
    let id = WidgetId(12_002);
    let rows: Vec<ComparisonRow> = (0..(MAX_COMPARE_ROWS + 2))
        .map(|i| {
            ComparisonRow::new(
                i as u64,
                "RAM",
                "180 MiB",
                25,
                "32 MiB",
                95,
                "-82%",
                GaugeTone::Ok,
            )
        })
        .collect();
    let mut matrix = ComparisonMatrix::new(id, "Compare", "Old", "New", rows)
        .with_evidence("Evidence", "Measured");
    assert_eq!(matrix.rows().len(), MAX_COMPARE_ROWS);
    assert_eq!(matrix.mode(), ComparisonMode::Split);

    assert_eq!(matrix.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(
        matrix.handle_event(&key(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(matrix.mode(), ComparisonMode::Baseline);
    assert_eq!(
        matrix.handle_event(&key(WidgetKey::Char('3'))),
        WidgetAction::Redraw
    );
    assert_eq!(matrix.mode(), ComparisonMode::Native);
    assert_eq!(
        matrix.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: ComparisonMode::Native as usize,
        }
    );
    assert!(matrix.is_evidence_open());

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(matrix.paint(&mut ctx, Rect::new(0, 0, 280, 120)).is_ok());
    }
    assert_eq!(list.band_counts()[2], 0);
    assert!(aria.finish().nodes.iter().any(|n| n.id == id.0));
}

#[test]
fn bento_grid_validates_href_normalizes_span_and_navigates() {
    let id = WidgetId(12_003);
    let mut cards: Vec<BentoCard> = (0..(MAX_BENTO_CARDS + 2))
        .map(|i| {
            BentoCard::new(i as u64 + 10, 5, "UI", "Card", "Body", GaugeTone::Accent).with_href(
                if i == 0 {
                    "https://prangri.dev/docs"
                } else {
                    "javascript:alert(1)"
                },
            )
        })
        .collect();
    cards[1].span = 8;
    let mut grid = BentoGrid::new(id, "Pillars", cards);
    assert_eq!(grid.cards().len(), MAX_BENTO_CARDS);
    assert_eq!(grid.cards()[0].span, 6);
    assert_eq!(
        grid.cards()[0].href.as_deref(),
        Some("https://prangri.dev/docs")
    );
    assert_eq!(grid.cards()[1].href, None);

    assert_eq!(grid.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(
        grid.handle_event(&key(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(grid.active_index(), 1);
    assert_eq!(
        grid.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 11,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(grid.paint(&mut ctx, Rect::new(0, 0, 320, 140)).is_ok());
    }
    assert_eq!(list.band_counts()[2], 0);
    let snap = aria.finish();
    assert_eq!(snap.nodes[0].role, A11yRole::Region);
    assert!(snap.nodes[1..].iter().all(|n| n.role == A11yRole::Button));
}

#[test]
fn pipeline_flow_diagram_caps_stages_and_navigates() {
    let id = WidgetId(12_004);
    let stages: Vec<PipelineStage> = (0..(MAX_PIPELINE_STAGES + 2))
        .map(|i| PipelineStage::new(i as u64 + 1, "01", "Stage", "Sub", GaugeTone::Info))
        .collect();
    let mut flow = PipelineFlowDiagram::new(id, "Flow", stages);
    assert_eq!(flow.stages().len(), MAX_PIPELINE_STAGES);

    assert_eq!(flow.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(
        flow.handle_event(&key(WidgetKey::End)),
        WidgetAction::Redraw
    );
    assert_eq!(flow.active_index(), MAX_PIPELINE_STAGES - 1);
    assert_eq!(
        flow.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: MAX_PIPELINE_STAGES,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(flow.paint(&mut ctx, Rect::new(0, 0, 320, 48)).is_ok());
    }
    assert_eq!(list.band_counts()[2], 0);
    let snap = aria.finish();
    assert_eq!(snap.nodes.len(), 1 + MAX_PIPELINE_STAGES);
    assert!(snap.nodes[1..].iter().all(|n| n.role == A11yRole::Option));
}

#[test]
fn island_cta_card_validates_schemes_switches_actions_and_paints() {
    let id = WidgetId(12_005);
    let mut blocked =
        IslandCtaCard::new(id, "CTA", "Unsafe", "Blocked", "Run", "javascript:alert(1)");
    assert_eq!(blocked.primary_href(), None);
    assert_eq!(blocked.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(
        blocked.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::None
    );

    let mut cta = IslandCtaCard::new(
        id,
        "Launch",
        "Prangri",
        "Pure Rust",
        "Docs",
        "https://prangri.dev/docs",
    )
    .with_secondary("Repo", "/repo")
    .with_badges(
        (0..(MAX_CTA_BADGES + 2))
            .map(|_| CtaBadge::new("Apache-2.0", GaugeTone::Ok))
            .collect(),
    );
    assert_eq!(cta.badges().len(), MAX_CTA_BADGES);
    assert_eq!(cta.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(cta.handle_event(&key(WidgetKey::Tab)), WidgetAction::Redraw);
    assert_eq!(cta.active_action(), 1);
    assert_eq!(
        cta.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(cta.paint(&mut ctx, Rect::new(0, 0, 320, 96)).is_ok());
    }
    assert_eq!(list.band_counts()[2], 0);
    let snap = aria.finish();
    assert_eq!(snap.nodes[0].role, A11yRole::Region);
    assert_eq!(
        snap.nodes
            .iter()
            .filter(|n| n.role == A11yRole::Button)
            .count(),
        2
    );
}

#[test]
fn widget_catalog_reaches_78_including_m3b_batch12() {
    assert_eq!(WIDGET_CATALOG.len(), 78);
    for id in [
        "controls.radial_gauge_strip",
        "composites.comparison_matrix",
        "composites.bento_grid",
        "composites.pipeline_flow_diagram",
        "composites.island_cta_card",
    ] {
        assert!(
            WIDGET_CATALOG.iter().any(|spec| spec.id == id),
            "missing catalog entry {id}"
        );
    }
}

#[test]
fn m21_batch12_island_cta_focuses_valid_secondary_when_primary_blocked_and_rejects_backslash_hrefs()
{
    let card =
        pn_widgets::BentoCard::new(1, 6, "E", "T", "B", GaugeTone::Ok).with_href("/\\evil.example");
    assert_eq!(card.href, None);

    let id = WidgetId(21_010);
    let mut cta = IslandCtaCard::new(id, "CTA", "Title", "Body", "Bad", "/\\evil.example")
        .with_secondary("Docs", "/docs");
    assert_eq!(cta.primary_href(), None);
    assert_eq!(cta.secondary_href(), Some("/docs"));
    assert_eq!(cta.active_action(), 1);
    assert_eq!(cta.handle_event(&focus(id)), WidgetAction::Redraw);
    assert_eq!(cta.handle_event(&key(WidgetKey::Tab)), WidgetAction::None);
    assert_eq!(cta.handle_event(&key(WidgetKey::Left)), WidgetAction::None);
    assert_eq!(cta.handle_event(&key(WidgetKey::Right)), WidgetAction::None);
    assert_eq!(cta.active_action(), 1);
    assert_eq!(
        cta.handle_event(&key(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(cta.paint(&mut ctx, Rect::new(0, 0, 320, 96)).is_ok());
    }
    let snap = aria.finish();
    let buttons: Vec<_> = snap
        .nodes
        .into_iter()
        .filter(|n| n.role == A11yRole::Button)
        .collect();
    assert_eq!(buttons.len(), 2);
    assert!(buttons[0].flags.contains(pn_core::A11yStateFlags::DISABLED));
    assert!(!buttons[0].flags.contains(pn_core::A11yStateFlags::FOCUSED));
    assert!(buttons[1].flags.contains(pn_core::A11yStateFlags::FOCUSED));
    assert!(!buttons[1].flags.contains(pn_core::A11yStateFlags::DISABLED));
}
