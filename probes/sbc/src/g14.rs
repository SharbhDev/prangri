//! Headless `G14` SBC workload and `30 Hz` flood harness (`G14-HW-PI-ZERO`).

use std::time::Instant;

use pn_sbc::{
    Cell, DisplaySurface, G14BudgetSample, HeadlessDisplay, PaneId, PixelColor, PlaneCaps,
    RiskTier, SLOT_FG_PRIMARY, SbcScene, SbcThemeId, WorkspaceKind, build_theme_palette,
    evaluate_g14_budget, run_sbc_workloads, sbc_blitter_within_1080p_cap,
};

use crate::{percentile_us, read_proc_vm_rss_bytes};

/// Maximum permitted flood frame count for `pn-sbc-g14-bench`.
pub const MAX_G14_FLOOD_FRAMES: u32 = 10_000;

/// Frame-time ceiling matching `30 Hz` SBC target (`33,333 us`).
pub const SBC_BUDGET_30HZ_US: u64 = 33_333;

/// Configuration for [`run_g14_bench`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G14BenchConfig {
    pub width: u32,
    pub height: u32,
    pub flood_frames: u32,
    pub require_linux_rss: bool,
}

impl Default for G14BenchConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            flood_frames: 300,
            require_linux_rss: false,
        }
    }
}

/// Deterministic summary emitted by [`run_g14_bench`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct G14BenchReport {
    pub width: u32,
    pub height: u32,
    pub flood_frames: u32,
    pub w1_idle_timers: u32,
    pub w2_keystrokes: u32,
    pub w2_editor_repaints: u32,
    pub w2_untouched_pane_repaints: u32,
    pub w3_pty_lines: u32,
    pub w4_frames_presented: u32,
    pub w4_morph_cycles: u32,
    pub busy_write_rejects: u32,
    pub rss_source: &'static str,
    pub idle_rss_bytes: u64,
    pub within_32mib_cap: bool,
    pub within_24mib_probe: bool,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
    pub budget_us: u64,
    pub passed: bool,
}

impl G14BenchReport {
    /// Formats the `G14` benchmark summary as a compact deterministic JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"mode\":\"headless-sbc-g14\",\"width\":{},\"height\":{},\"flood_frames\":{},\"idle_timers\":{},\"w2_keystrokes\":{},\"w2_editor_repaints\":{},\"w2_untouched_pane_repaints\":{},\"w3_pty_lines\":{},\"w4_frames_presented\":{},\"w4_morph_cycles\":{},\"busy_write_rejects\":{},\"rss_source\":\"{}\",\"idle_rss_bytes\":{},\"within_32mib_cap\":{},\"within_24mib_probe\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"budget_us\":{},\"passed\":{},\"physical_pi_zero_2w\":\"pending\"}}",
            self.width,
            self.height,
            self.flood_frames,
            self.w1_idle_timers,
            self.w2_keystrokes,
            self.w2_editor_repaints,
            self.w2_untouched_pane_repaints,
            self.w3_pty_lines,
            self.w4_frames_presented,
            self.w4_morph_cycles,
            self.busy_write_rejects,
            self.rss_source,
            self.idle_rss_bytes,
            self.within_32mib_cap,
            self.within_24mib_probe,
            self.p50_us,
            self.p95_us,
            self.p99_us,
            self.max_us,
            self.budget_us,
            self.passed,
        )
    }
}

/// Runs the `W1`-`W4` SBC workload suite plus a `30 Hz` dirty-cell flood loop.
pub fn run_g14_bench(cfg: G14BenchConfig) -> Result<G14BenchReport, String> {
    if cfg.flood_frames == 0 || cfg.flood_frames > MAX_G14_FLOOD_FRAMES {
        return Err(format!(
            "flood_frames must be in 1..={MAX_G14_FLOOD_FRAMES}, got {}",
            cfg.flood_frames
        ));
    }
    if cfg.width == 0 || cfg.height == 0 || !sbc_blitter_within_1080p_cap(cfg.width, cfg.height) {
        return Err(format!(
            "dimensions {}x{} exceed G13 1080p cap or are zero",
            cfg.width, cfg.height
        ));
    }

    let w = run_sbc_workloads().map_err(|e| format!("run_sbc_workloads failed: {e}"))?;

    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let fg = PixelColor::Indexed(SLOT_FG_PRIMARY);
    let bg = PixelColor::Indexed(0);
    let mut display = HeadlessDisplay::new(cfg.width, cfg.height, PlaneCaps::new(true, true))
        .map_err(|e| format!("HeadlessDisplay::new failed: {e}"))?;
    let mut scene = SbcScene::new(
        cfg.width,
        cfg.height,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )
    .map_err(|e| format!("SbcScene::new failed: {e}"))?;

    let _ = display
        .render_and_present(&mut scene, &palette)
        .map_err(|e| format!("prime frame 1 failed: {e}"))?;
    let _ = display
        .render_and_present(&mut scene, &palette)
        .map_err(|e| format!("prime frame 2 failed: {e}"))?;

    let mut samples_us = Vec::with_capacity(cfg.flood_frames as usize);
    for frame in 0..cfg.flood_frames {
        let ch = if (frame / 32) % 2 == 0 { '0' } else { '1' };
        if let Some(editor) = scene.pane_mut(PaneId::Editor) {
            let cols = editor.cols().max(1);
            let rows = editor.rows().max(1);
            let col = frame % cols;
            let row = (frame / cols) % rows;
            let _ = editor
                .set_cell(col, row, Cell::new(ch, fg, bg))
                .map_err(|e| format!("editor set_cell failed: {e}"))?;
        }
        let start = Instant::now();
        let _ = display
            .render_and_present(&mut scene, &palette)
            .map_err(|e| format!("flood frame {frame} failed: {e}"))?;
        let us = start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        samples_us.push(us);
    }

    samples_us.sort_unstable();
    let p50_us = percentile_us(&samples_us, 50);
    let p95_us = percentile_us(&samples_us, 95);
    let p99_us = percentile_us(&samples_us, 99);
    let max_us = samples_us.last().copied().unwrap_or(0);

    let total_rejects = w
        .w4_busy_write_rejects
        .saturating_add(display.swap_state().busy_write_rejects);

    let (rss_source, idle_rss_bytes) = match read_proc_vm_rss_bytes() {
        Some(rss) => ("proc-self-status", rss),
        None => ("host-unavailable", 0),
    };
    let verdict = evaluate_g14_budget(&G14BudgetSample {
        width: cfg.width,
        height: cfg.height,
        idle_rss_bytes,
        dormant_cpu_millipct: 0,
        idle_timers: w.w1_idle_timers,
        busy_write_rejects: total_rejects,
    });

    let rss_ok = !cfg.require_linux_rss
        || (rss_source == "proc-self-status" && idle_rss_bytes > 0 && !verdict.stop_loss_triggered);
    let passed = w.all_passed
        && verdict.passed
        && total_rejects == 0
        && p99_us <= SBC_BUDGET_30HZ_US
        && rss_ok;

    Ok(G14BenchReport {
        width: cfg.width,
        height: cfg.height,
        flood_frames: cfg.flood_frames,
        w1_idle_timers: w.w1_idle_timers,
        w2_keystrokes: w.w2_keystrokes,
        w2_editor_repaints: w.w2_editor_repaints,
        w2_untouched_pane_repaints: w.w2_untouched_pane_repaints,
        w3_pty_lines: w.w3_pty_lines,
        w4_frames_presented: w.w4_frames_presented,
        w4_morph_cycles: w.w4_morph_cycles,
        busy_write_rejects: total_rejects,
        rss_source,
        idle_rss_bytes,
        within_32mib_cap: !verdict.stop_loss_triggered,
        within_24mib_probe: verdict.within_probe_rss_target,
        p50_us,
        p95_us,
        p99_us,
        max_us,
        budget_us: SBC_BUDGET_30HZ_US,
        passed,
    })
}
