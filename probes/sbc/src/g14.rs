//! Headless `G14` SBC workload and `30 Hz` flood harness (`G14-HW-PI-ZERO`).

use std::thread;
use std::time::{Duration, Instant};

use pn_sbc::{
    Cell, DisplaySurface, G14BudgetSample, HeadlessDisplay, PaneId, PixelColor, PlaneCaps,
    RiskTier, SLOT_FG_PRIMARY, SbcScene, SbcThemeId, TARGET_SBC_DORMANT_CPU_MILLIPCT,
    WorkspaceKind, build_theme_palette, evaluate_g14_budget, run_sbc_workloads,
    sbc_blitter_within_1080p_cap,
};

use crate::{
    percentile_us, read_hardware_model, read_linux_clk_tck, read_mem_total_bytes,
    read_proc_cpu_ticks, read_proc_vm_rss_bytes,
};

/// Maximum permitted flood frame count for `pn-sbc-g14-bench`.
pub const MAX_G14_FLOOD_FRAMES: u32 = 10_000;

/// Maximum permitted dormant idle window in seconds.
pub const MAX_G14_IDLE_SECS: u32 = 120;

/// Frame-time ceiling matching `30 Hz` SBC target (`33,333 us`).
pub const SBC_BUDGET_30HZ_US: u64 = 33_333;

/// Physical `G14` dormant idle window.
pub const PHYSICAL_IDLE_SECS: u32 = 60;

/// CPU at `30 Hz` flood in millipercent: Target `<= 5.0%`, Hard Fail (stop-loss) `> 5.0%` (ADR-0002 table).
pub const MAX_G14_FLOOD_CPU_MILLIPCT: u32 = 5_000;

/// Configuration for [`run_g14_bench`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G14BenchConfig {
    pub width: u32,
    pub height: u32,
    pub flood_frames: u32,
    pub idle_secs: u32,
    pub pace_30hz: bool,
    pub require_linux_rss: bool,
    pub require_physical_pi: bool,
}

impl Default for G14BenchConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            flood_frames: 300,
            idle_secs: 0,
            pace_30hz: false,
            require_linux_rss: false,
            require_physical_pi: false,
        }
    }
}

/// Deterministic summary emitted by [`run_g14_bench`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct G14BenchReport {
    pub width: u32,
    pub height: u32,
    pub flood_frames: u32,
    pub idle_secs: u32,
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
    pub cpu_source: &'static str,
    pub dormant_cpu_millipct: u32,
    pub flood_cpu_millipct: u32,
    pub hardware_model: String,
    pub mem_total_bytes: u64,
    pub physical_pi_zero_2w: &'static str,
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
            "{{\"mode\":\"headless-sbc-g14\",\"width\":{},\"height\":{},\"flood_frames\":{},\"idle_secs\":{},\"idle_timers\":{},\"w2_keystrokes\":{},\"w2_editor_repaints\":{},\"w2_untouched_pane_repaints\":{},\"w3_pty_lines\":{},\"w4_frames_presented\":{},\"w4_morph_cycles\":{},\"busy_write_rejects\":{},\"rss_source\":\"{}\",\"idle_rss_bytes\":{},\"within_32mib_cap\":{},\"within_24mib_probe\":{},\"cpu_source\":\"{}\",\"dormant_cpu_millipct\":{},\"flood_cpu_millipct\":{},\"hardware_model\":\"{}\",\"mem_total_bytes\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"budget_us\":{},\"passed\":{},\"physical_pi_zero_2w\":\"{}\"}}",
            self.width,
            self.height,
            self.flood_frames,
            self.idle_secs,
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
            self.cpu_source,
            self.dormant_cpu_millipct,
            self.flood_cpu_millipct,
            json_escape(&self.hardware_model),
            self.mem_total_bytes,
            self.p50_us,
            self.p95_us,
            self.p99_us,
            self.max_us,
            self.budget_us,
            self.passed,
            self.physical_pi_zero_2w,
        )
    }
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn cpu_millipct(start_ticks: u64, end_ticks: u64, elapsed: Duration, clk_tck: u64) -> u32 {
    let delta = end_ticks.saturating_sub(start_ticks);
    let elapsed_ns = elapsed.as_nanos().max(1);
    let cpu_ns = u128::from(delta).saturating_mul(1_000_000_000) / u128::from(clk_tck.max(1));
    let millipct = cpu_ns.saturating_mul(100_000) / elapsed_ns;
    u32::try_from(millipct.min(u128::from(u32::MAX))).unwrap_or(u32::MAX)
}

fn is_pi_zero_2w(model: &str, mem_total_bytes: u64) -> bool {
    let model_ok = model.contains("Raspberry Pi Zero 2");
    let mem_ok = mem_total_bytes == 0 || mem_total_bytes <= 512 * 1024 * 1024;
    model_ok && mem_ok
}

/// Runs the `W1`-`W4` SBC workload suite plus a `30 Hz` dirty-cell flood loop.
pub fn run_g14_bench(cfg: G14BenchConfig) -> Result<G14BenchReport, String> {
    if cfg.flood_frames == 0 || cfg.flood_frames > MAX_G14_FLOOD_FRAMES {
        return Err(format!(
            "flood_frames must be in 1..={MAX_G14_FLOOD_FRAMES}, got {}",
            cfg.flood_frames
        ));
    }
    if cfg.idle_secs > MAX_G14_IDLE_SECS {
        return Err(format!(
            "idle_secs must be in 0..={MAX_G14_IDLE_SECS}, got {}",
            cfg.idle_secs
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

    let clk_tck = read_linux_clk_tck();
    let (cpu_source, mut dormant_cpu_millipct) = match read_proc_cpu_ticks() {
        Some(_) => ("proc-self-stat", 0u32),
        None => ("host-unavailable", 0u32),
    };
    if cfg.idle_secs > 0 {
        let start_ticks = read_proc_cpu_ticks().unwrap_or(0);
        let idle_start = Instant::now();
        thread::sleep(Duration::from_secs(u64::from(cfg.idle_secs)));
        let elapsed = idle_start.elapsed();
        if let Some(end_ticks) = read_proc_cpu_ticks() {
            dormant_cpu_millipct = cpu_millipct(start_ticks, end_ticks, elapsed, clk_tck);
        }
    }

    let flood_cpu_start = read_proc_cpu_ticks();
    let flood_wall_start = Instant::now();
    let mut samples_us = Vec::with_capacity(cfg.flood_frames as usize);
    let frame_budget = Duration::from_micros(SBC_BUDGET_30HZ_US);
    for frame in 0..cfg.flood_frames {
        let frame_start = Instant::now();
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
        if cfg.pace_30hz {
            let spent = frame_start.elapsed();
            if spent < frame_budget {
                thread::sleep(frame_budget - spent);
            }
        }
    }
    let flood_cpu_millipct = match (flood_cpu_start, read_proc_cpu_ticks()) {
        (Some(start_ticks), Some(end_ticks)) => {
            cpu_millipct(start_ticks, end_ticks, flood_wall_start.elapsed(), clk_tck)
        }
        _ => 0,
    };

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
        dormant_cpu_millipct,
        idle_timers: w.w1_idle_timers,
        busy_write_rejects: total_rejects,
    });

    let hardware_model = read_hardware_model().unwrap_or_default();
    let mem_total_bytes = read_mem_total_bytes().unwrap_or(0);
    let on_pi = is_pi_zero_2w(&hardware_model, mem_total_bytes);
    let physical_ready = on_pi
        && rss_source == "proc-self-status"
        && cpu_source == "proc-self-stat"
        && cfg.idle_secs >= PHYSICAL_IDLE_SECS
        && cfg.pace_30hz;
    let physical_pi_zero_2w = if physical_ready {
        "measured"
    } else {
        "pending"
    };

    let rss_ok = !cfg.require_linux_rss
        || (rss_source == "proc-self-status" && idle_rss_bytes > 0 && !verdict.stop_loss_triggered);
    let cpu_ok = !cfg.require_physical_pi
        || (cpu_source == "proc-self-stat"
            && dormant_cpu_millipct <= TARGET_SBC_DORMANT_CPU_MILLIPCT
            && flood_cpu_millipct <= MAX_G14_FLOOD_CPU_MILLIPCT);
    let physical_ok = !cfg.require_physical_pi || physical_ready;
    let passed = w.all_passed
        && verdict.passed
        && total_rejects == 0
        && p99_us <= SBC_BUDGET_30HZ_US
        && rss_ok
        && cpu_ok
        && physical_ok;

    Ok(G14BenchReport {
        width: cfg.width,
        height: cfg.height,
        flood_frames: cfg.flood_frames,
        idle_secs: cfg.idle_secs,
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
        cpu_source,
        dormant_cpu_millipct,
        flood_cpu_millipct,
        hardware_model,
        mem_total_bytes,
        physical_pi_zero_2w,
        p50_us,
        p95_us,
        p99_us,
        max_us,
        budget_us: SBC_BUDGET_30HZ_US,
        passed,
    })
}
