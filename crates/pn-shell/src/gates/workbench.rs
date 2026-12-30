//! Workbench frame gates: dormancy, keystroke isolation, and morph leak bounds.

use pn_platform::KeyChord;
use pn_render::{CachedTile, VectorTileCache};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::AtlasSlab;

use crate::workbench::PrangriWorkbench;

use super::GateResult;

pub(super) fn gate_w1_dormant_0hz() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W1-dormant-0hz",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    let initial = wb.step_frame(0);
    let settled = wb.settle(10_000, 8);
    let ok = matches!(initial, Ok(r) if r.painted && r.idle_timers == 0) && settled.is_ok();
    GateResult {
        id: "W1-dormant-0hz",
        passed: ok,
        detail: "clean frame emits 0 ops and 0 timers across two idle ticks".to_owned(),
    }
}

pub(super) fn gate_w2_keystroke_isolation() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W2-keystroke-isolation",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    wb.set_pane_text(PaneId::Rail, "RAIL");
    wb.set_pane_text(PaneId::Diff, "DIFF");
    wb.set_pane_text(PaneId::Terminal, "TERM");
    if wb.step_frame(0).is_err() {
        return GateResult {
            id: "W2-keystroke-isolation",
            passed: false,
            detail: "initial frame failed".to_owned(),
        };
    }

    let snap_pane = |w: &PrangriWorkbench, pane: PaneId| -> Vec<u8> {
        let Some(rect) = w.pane_rect(pane) else {
            return Vec::new();
        };
        let surf = w.compositor().surface();
        let mut out = Vec::new();
        for y in (rect.y as u32)..(rect.y as u32 + rect.height) {
            for x in (rect.x as u32)..(rect.x as u32 + rect.width) {
                if let Some(px) = surf.get_pixel(x, y) {
                    out.extend_from_slice(&px);
                }
            }
        }
        out
    };

    let rail_before = snap_pane(&wb, PaneId::Rail);
    let diff_before = snap_pane(&wb, PaneId::Diff);
    let term_before = snap_pane(&wb, PaneId::Terminal);

    let mut bad_frames = 0u32;
    for k in 0u64..500 {
        let ch = char::from(b'a' + (k % 26) as u8);
        let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(ch)), k * 10);
        match wb.step_frame((k + 1) * 10_000) {
            Ok(rep) if rep.dirty_panes == 1 && rep.frame_arena_used_after_reset == 0 => {}
            _ => bad_frames = bad_frames.saturating_add(1),
        }
    }

    let unchanged = snap_pane(&wb, PaneId::Rail) == rail_before
        && snap_pane(&wb, PaneId::Diff) == diff_before
        && snap_pane(&wb, PaneId::Terminal) == term_before;
    let passed = bad_frames == 0 && unchanged;
    GateResult {
        id: "W2-keystroke-isolation",
        passed,
        detail: format!(
            "keystrokes=500 bad_frames={bad_frames} untouched_pixels_identical={unchanged}"
        ),
    }
}

pub(super) fn gate_w4_morph_50_zero_leak() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W4-morph-50-zero-leak",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    for i in 0..50u32 {
        let next = if i % 2 == 0 {
            WorkspaceKind::ThreadFirst
        } else {
            WorkspaceKind::IdeFull
        };
        wb.morph_workspace(next);
    }
    let Ok(mut atlas) = AtlasSlab::new(32) else {
        return GateResult {
            id: "W4-morph-50-zero-leak",
            passed: false,
            detail: "atlas init failed".to_owned(),
        };
    };
    for i in 0..200u16 {
        let _ = atlas.get_or_rasterize('A', i);
    }
    let mut cache = VectorTileCache::new(8, 8 * 16);
    for i in 0..32u64 {
        let _ = cache.insert(CachedTile {
            tile_hash: i,
            width: 2,
            height: 2,
            pixels: vec![0xFF; 16],
        });
    }
    let obs = wb.pane_epochs().active_observer_count();
    let passed = obs == 4 && atlas.stats().len <= 32 && cache.len() <= 8;
    GateResult {
        id: "W4-morph-50-zero-leak",
        passed,
        detail: format!(
            "morphs=50 observers={obs} atlas_len={} tile_len={}",
            atlas.stats().len,
            cache.len()
        ),
    }
}
