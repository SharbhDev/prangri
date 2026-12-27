//! Headless CPU `W1`-`W5` graduation benchmark harness (`W1-W4-GPU-GPUI-BEAT`).

use std::time::Instant;

use pn_core::{DisplayOp, Rect, RenderBand, SrxDisplayList, WebRenderBackend};
use pn_platform::KeyChord;
use pn_render::{CachedTile, VectorTileCache};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::AtlasSlab;
use pn_shell::PrangriWorkbench;
use pn_web::{BrowserCapabilities, WebSessionState, WebSurfaceHost};
use pn_widgets::CodeEditorWidget;

use crate::percentile_us;
use crate::tv_soak::BUDGET_120HZ_US;

/// Maximum iteration count accepted by [`run_w1_w5_bench`].
pub const MAX_BENCH_ITERS: u32 = 2_000;

/// Timing and invariant outcome for one `W1`-`W5` workload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkloadBench {
    pub id: &'static str,
    pub iterations: u32,
    pub p50_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
    pub passed: bool,
    pub detail: String,
}

/// Aggregate `W1`-`W5` benchmark report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraduationBenchReport {
    pub all_passed: bool,
    pub budget_us: u64,
    pub workloads: Vec<WorkloadBench>,
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

impl GraduationBenchReport {
    /// Formats the benchmark report as a compact deterministic JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut items = String::new();
        for (i, w) in self.workloads.iter().enumerate() {
            if i > 0 {
                items.push(',');
            }
            let detail = json_escape(&w.detail);
            items.push_str(&format!(
                "{{\"id\":\"{}\",\"iterations\":{},\"p50_us\":{},\"p99_us\":{},\"max_us\":{},\"passed\":{},\"detail\":\"{detail}\"}}",
                w.id, w.iterations, w.p50_us, w.p99_us, w.max_us, w.passed
            ));
        }
        format!(
            "{{\"candidate\":\"prangri-pure-rust\",\"mode\":\"cpu-headless-oracle\",\"budget_us\":{},\"all_passed\":{},\"live_gpu_gpui_comparison\":\"pending\",\"workloads\":[{items}]}}",
            self.budget_us, self.all_passed
        )
    }
}

fn summarize(id: &'static str, mut samples: Vec<u64>, ok: bool, detail: String) -> WorkloadBench {
    let iterations = samples.len() as u32;
    samples.sort_unstable();
    let p50_us = percentile_us(&samples, 50);
    let p99_us = percentile_us(&samples, 99);
    let max_us = samples.last().copied().unwrap_or(0);
    let passed = ok && p99_us < BUDGET_120HZ_US;
    WorkloadBench {
        id,
        iterations,
        p50_us,
        p99_us,
        max_us,
        passed,
        detail,
    }
}

/// Runs headless `W1`-`W5` benchmarks and verifies frame budgets and invariants.
pub fn run_w1_w5_bench(iters: u32) -> Result<GraduationBenchReport, String> {
    if iters == 0 || iters > MAX_BENCH_ITERS {
        return Err(format!(
            "iters must be in 1..={MAX_BENCH_ITERS}, got {iters}"
        ));
    }

    let workloads = vec![
        bench_w1_dormant(iters)?,
        bench_w2_keystroke_isolation()?,
        bench_w3_virtual_editor_50k(iters)?,
        bench_w4_morph_50_zero_leak()?,
        bench_w5_webgpu_failover(iters)?,
    ];
    let all_passed = workloads.iter().all(|w| w.passed);
    Ok(GraduationBenchReport {
        all_passed,
        budget_us: BUDGET_120HZ_US,
        workloads,
    })
}

fn bench_w1_dormant(iters: u32) -> Result<WorkloadBench, String> {
    let mut wb = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|e| format!("W1 init: {e}"))?;
    let _ = wb.step_frame(0).map_err(|e| format!("W1 frame0: {e}"))?;

    let mut samples = Vec::with_capacity(iters as usize);
    let mut bad = 0u32;
    for i in 1..=iters {
        let start = Instant::now();
        match wb.step_frame(u64::from(i).saturating_mul(16_667)) {
            Ok(rep) if !rep.painted && rep.ops_submitted == 0 && rep.idle_timers == 0 => {}
            _ => bad = bad.saturating_add(1),
        }
        samples.push(start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
    }
    Ok(summarize(
        "W1-dormant-0hz",
        samples,
        bad == 0,
        format!("bad_idle_frames={bad}"),
    ))
}

fn snapshot_pane(wb: &PrangriWorkbench, pane: PaneId) -> Vec<u8> {
    let Some(rect) = wb.pane_rect(pane) else {
        return Vec::new();
    };
    let (Ok(x0), Ok(y0)) = (u32::try_from(rect.x), u32::try_from(rect.y)) else {
        return Vec::new();
    };
    let y1 = y0.saturating_add(rect.height);
    let x1 = x0.saturating_add(rect.width);
    let surf = wb.compositor().surface();
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            if let Some(px) = surf.get_pixel(x, y) {
                out.extend_from_slice(&px);
            }
        }
    }
    out
}

fn bench_w2_keystroke_isolation() -> Result<WorkloadBench, String> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|e| format!("W2 init: {e}"))?;
    wb.set_pane_text(PaneId::Rail, "RAIL");
    wb.set_pane_text(PaneId::Diff, "DIFF");
    wb.set_pane_text(PaneId::Terminal, "TERM");
    let _ = wb.step_frame(0).map_err(|e| format!("W2 frame0: {e}"))?;

    let rail_before = snapshot_pane(&wb, PaneId::Rail);
    let diff_before = snapshot_pane(&wb, PaneId::Diff);
    let term_before = snapshot_pane(&wb, PaneId::Terminal);

    let mut samples = Vec::with_capacity(500);
    let mut bad = 0u32;
    for k in 0u64..500 {
        let ch = char::from(b'a' + (k % 26) as u8);
        let start = Instant::now();
        let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(ch)), k * 10);
        match wb.step_frame((k + 1) * 10_000) {
            Ok(rep) if rep.dirty_panes == 1 && rep.frame_arena_used_after_reset == 0 => {}
            _ => bad = bad.saturating_add(1),
        }
        samples.push(start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
    }
    let unchanged = snapshot_pane(&wb, PaneId::Rail) == rail_before
        && snapshot_pane(&wb, PaneId::Diff) == diff_before
        && snapshot_pane(&wb, PaneId::Terminal) == term_before;
    Ok(summarize(
        "W2-keystroke-isolation",
        samples,
        bad == 0 && unchanged,
        format!("bad_frames={bad} untouched_identical={unchanged}"),
    ))
}

fn bench_w3_virtual_editor_50k(iters: u32) -> Result<WorkloadBench, String> {
    let mut lines = Vec::with_capacity(50_000);
    for i in 0..50_000usize {
        if i % 100 == 0 {
            lines.push("नमस्ते".to_owned());
        } else if i % 101 == 0 {
            lines.push("مرحبا".to_owned());
        } else {
            lines.push("let value = 42;".to_owned());
        }
    }
    let mut editor = CodeEditorWidget::new(1, "Editor50k", lines, 360);
    let bounds = Rect::new(0, 0, 640, 360);

    let mut samples = Vec::with_capacity(iters as usize);
    let mut max_visible = 0usize;
    let mut shaped_total = 0usize;
    let mut errs = 0u32;
    for i in 0..iters {
        let start = Instant::now();
        let delta = if i % 2 == 0 { 160 } else { 320 };
        editor.viewport_mut().scroll_by(delta);
        let mut list = SrxDisplayList::new();
        match editor.paint(bounds, SbcThemeId::PrangriDark, &mut list) {
            Ok(st) => {
                max_visible = max_visible.max(st.visible_lines);
                shaped_total = shaped_total.saturating_add(st.shaped_run_lines);
            }
            Err(_) => errs = errs.saturating_add(1),
        }
        samples.push(start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
    }
    let ok = errs == 0 && max_visible <= 25 && shaped_total > 0;
    Ok(summarize(
        "W3-virtual-editor-50k",
        samples,
        ok,
        format!("max_visible={max_visible} shaped_runs={shaped_total} errs={errs}"),
    ))
}

fn bench_w4_morph_50_zero_leak() -> Result<WorkloadBench, String> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|e| format!("W4 init: {e}"))?;
    let mut samples = Vec::with_capacity(50);
    for i in 0..50u32 {
        let start = Instant::now();
        let next = if i % 2 == 0 {
            WorkspaceKind::ThreadFirst
        } else {
            WorkspaceKind::IdeFull
        };
        wb.morph_workspace(next);
        samples.push(start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
    }
    let mut atlas = AtlasSlab::new(32).map_err(|e| format!("W4 atlas: {e}"))?;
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
    let atlas_len = atlas.stats().len;
    let cache_len = cache.len();
    let ok = obs == 4 && atlas_len <= 32 && cache_len <= 8;
    Ok(summarize(
        "W4-morph-50-zero-leak",
        samples,
        ok,
        format!("observers={obs} atlas_len={atlas_len} cache_len={cache_len}"),
    ))
}

fn bench_w5_webgpu_failover(iters: u32) -> Result<WorkloadBench, String> {
    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let full = Rect::new(0, 0, 640, 360);
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: full,
            color_argb: 0xFF05_1925,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| format!("W5 chrome: {e}"))?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(8, 8, 160, GLYPH_HEIGHT as u32),
            cols: 20,
            rows: 1,
            cell_w: GLYPH_WIDTH as u16,
            cell_h: GLYPH_HEIGHT as u16,
            fg_argb: 0xFFEB_F3F9,
            bg_argb: 0xFF05_1925,
            glyph_offset: 0,
            glyph_len: 10,
        },
    )
    .map_err(|e| format!("W5 glyph: {e}"))?;

    let mut samples = Vec::with_capacity(iters as usize);
    let mut bad = 0u32;
    for i in 0..iters {
        let start = Instant::now();
        let session = WebSessionState {
            auth_token_hash: 0xCAFE_0000u64.saturating_add(u64::from(i)),
            manifest_id: 1,
            tv_mode: false,
        };
        let mut host =
            WebSurfaceHost::init(&caps, 640, 360, session, 0).map_err(|e| format!("W5: {e}"))?;
        let gpu_ok = host.submit_display_list(&list, &[full]).is_ok();
        let b1 = host.inject_gpu_loss(100, 400);
        let b2 = host.inject_gpu_loss(600, 900);
        let c2d_ok = matches!(
            host.submit_display_list(&list, &[full]),
            Ok(out) if out.backend == WebRenderBackend::Canvas2dFallback && out.canvas_ops_emitted > 0
        );
        if !gpu_ok
            || b1 != WebRenderBackend::WebGpu
            || b2 != WebRenderBackend::Canvas2dFallback
            || !host.failover().session_intact()
            || !c2d_ok
        {
            bad = bad.saturating_add(1);
        }
        samples.push(start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64);
    }
    Ok(summarize(
        "W5-webgpu-failover",
        samples,
        bad == 0,
        format!("bad_cycles={bad}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_json_escapes_control_characters_in_detail() {
        let report = GraduationBenchReport {
            all_passed: true,
            budget_us: BUDGET_120HZ_US,
            workloads: vec![WorkloadBench {
                id: "W1",
                iterations: 1,
                p50_us: 1,
                p99_us: 1,
                max_us: 1,
                passed: true,
                detail: "line1\nline2\t\"q\"\\\u{0007}".to_owned(),
            }],
        };
        let json = report.to_json();
        assert!(json.contains("line1\\nline2\\t\\\"q\\\"\\\\\\u0007"));
        assert!(!json.contains('\n'));
    }
}
