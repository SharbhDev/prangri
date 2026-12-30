//! Shared scene verification: hashes, dormancy, UTF-8 bounds, and seal checks.

use std::collections::BTreeSet;

use super::{SHOWCASE_GOLDEN_HASHES, SHOWCASE_HEIGHT, SHOWCASE_WIDTH, ShowcaseSceneResult};
use crate::workbench::PrangriWorkbench;
use pn_core::{
    AriaMirrorBuilder, DisplayOp, Rect, RenderBackend, RenderBand, SrxDisplayList, scrub_k_inv_12,
};
use pn_render::SoftwareCompositor;
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
use pn_widgets::{HitMap, RenderContext};

fn expected_hash_for(id: &str) -> Option<u64> {
    SHOWCASE_GOLDEN_HASHES
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, hash)| *hash)
}

pub(super) fn verify_two_tick_dormancy() -> bool {
    let Ok(mut wb) = PrangriWorkbench::new(
        SHOWCASE_WIDTH,
        SHOWCASE_HEIGHT,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return false;
    };
    let Ok(first) = wb.step_frame(0) else {
        return false;
    };
    let Ok(idle_one) = wb.step_frame(16_666) else {
        return false;
    };
    let Ok(idle_two) = wb.step_frame(33_333) else {
        return false;
    };
    first.painted
        && !idle_one.painted
        && idle_one.ops_submitted == 0
        && !idle_two.painted
        && idle_two.ops_submitted == 0
        && wb.pacer().next_deadline_us(33_333, false).is_none()
}

fn verify_glyph_buf_utf8(list: &SrxDisplayList, glyph_buf: &str) -> bool {
    for tagged in list.ops() {
        if let DisplayOp::GlyphSlab {
            glyph_offset,
            glyph_len,
            ..
        } = tagged.op
        {
            let start = glyph_offset as usize;
            let Some(end) = start.checked_add(glyph_len as usize) else {
                return false;
            };
            if end > glyph_buf.len()
                || !glyph_buf.is_char_boundary(start)
                || !glyph_buf.is_char_boundary(end)
            {
                return false;
            }
        }
    }
    true
}

pub(super) struct SceneSpec<'a> {
    pub(super) id: &'static str,
    pub(super) expect_zero_band2: bool,
    pub(super) expect_sealed: bool,
    pub(super) expect_zero_shadows: bool,
    pub(super) capture_ppm: bool,
    pub(super) covered: &'a [&'static str],
}

pub(super) struct SceneFrame<'a> {
    pub(super) render: &'a RenderContext,
    pub(super) list: &'a SrxDisplayList,
    pub(super) glyph_buf: String,
    pub(super) hit_map: &'a HitMap,
    pub(super) aria: AriaMirrorBuilder,
}

pub(super) fn finish_scene(
    spec: SceneSpec<'_>,
    frame: SceneFrame<'_>,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let SceneSpec {
        id,
        expect_zero_band2,
        expect_sealed,
        expect_zero_shadows,
        capture_ppm,
        covered,
    } = spec;
    let SceneFrame {
        render,
        list,
        glyph_buf,
        hit_map,
        aria,
    } = frame;
    list.finalize()
        .map_err(|err| format!("{id}: display list finalize failed: {err}"))?;
    let utf8_ok = verify_glyph_buf_utf8(list, &glyph_buf);
    let band2_ops = list.band_counts()[RenderBand::Overlay as usize];
    let shadow_ops_after_seal = if expect_sealed {
        list.ops()
            .iter()
            .filter(|t| {
                t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::ShadowRect { .. })
            })
            .count()
    } else {
        0
    };
    let total_shadows = list
        .ops()
        .iter()
        .filter(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        .count();
    let snap = aria.finish();
    let aria_clean = snap.nodes.iter().all(|n| {
        n.label == scrub_k_inv_12(&n.label)
            && n.value_text == scrub_k_inv_12(&n.value_text)
            && n.description == scrub_k_inv_12(&n.description)
    });
    let mut aria_ids = BTreeSet::new();
    let aria_unique_ids = snap.nodes.iter().all(|n| aria_ids.insert(n.id));

    let mut comp = SoftwareCompositor::new(SHOWCASE_WIDTH, SHOWCASE_HEIGHT, render.bg_canvas())
        .map_err(|err| format!("{id}: compositor init failed: {err}"))?;
    comp.set_glyph_buffer(glyph_buf);
    comp.submit_frame(list, &[Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT)])
        .map_err(|err| format!("{id}: submit_frame failed: {err}"))?;
    let fnv1a64 = comp.surface().fnv1a64();
    let expected_fnv1a64 = expected_hash_for(id).unwrap_or(0);
    let hash_matched = expected_fnv1a64 != 0 && fnv1a64 == expected_fnv1a64;

    for widget_id in covered {
        let _ = seen.insert(*widget_id);
    }

    let seal_ok = (!expect_zero_band2 || band2_ops == 0)
        && (!expect_sealed || (list.is_safety_sealed() && snap.safety_modal_active))
        && (!expect_zero_shadows || total_shadows == 0);
    let passed = utf8_ok
        && seal_ok
        && aria_clean
        && aria_unique_ids
        && !hit_map.is_empty()
        && !snap.nodes.is_empty()
        && shadow_ops_after_seal == 0
        && hash_matched;
    let detail = if passed {
        format!(
            "ops={} band2={} hits={} aria={}",
            list.len(),
            band2_ops,
            hit_map.len(),
            snap.nodes.len()
        )
    } else {
        format!(
            "utf8={utf8_ok} seal={seal_ok} aria_clean={aria_clean} aria_unique={aria_unique_ids} hash={hash_matched} shadow_after_seal={shadow_ops_after_seal}"
        )
    };
    let ppm_bytes = if capture_ppm {
        Some(comp.surface().encode_ppm())
    } else {
        None
    };

    Ok(ShowcaseSceneResult {
        id,
        fnv1a64,
        expected_fnv1a64,
        hash_matched,
        band2_ops,
        hit_entries: hit_map.len(),
        aria_nodes: snap.nodes.len(),
        shadow_ops_after_seal,
        passed,
        detail,
        ppm_bytes,
    })
}
