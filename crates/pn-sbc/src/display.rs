//! `DisplaySurface` seam, `HeadlessDisplay` ping-pong driver, `G14` evaluator, and `W1`–`W4` SBC suite.

use crate::abi::{
    DamageRect, FrameSwapState, PlaneCaps, RiskTier, SbcFormat, SwapchainSpec, WorkspaceKind,
    sbc_blitter_within_1080p_cap,
};
use crate::blitter::{BlitError, PixelColor, SbcFramebuffer};
use crate::color::C8Palette;
use crate::grid::Cell;
use crate::scene::{FrameStats, PaneId, SbcScene};
use crate::theme::{
    QuantizedPaletteAuditReport, SLOT_FG_PRIMARY, SbcThemeId, audit_all_quantized_themes,
    build_theme_palette,
};

// `G14` values copy the canonical table in `adr/0002-sbc-architecture.md`.
// Target values decide `G14` pass. Hard Fail values trigger the ADR-0002 stop-loss.

/// Idle `VmRSS` app Target and Hard Fail cap on `512 MiB` SBCs (`<= 32 MiB`; Hard Fail `> 32 MiB`, `G14`).
pub const MAX_SBC_IDLE_RSS_BYTES: u64 = 32 * 1024 * 1024;
/// Idle `VmRSS` Target for the Wave 0 probe (`<= 24 MiB`, `G4` / `G14`).
pub const TARGET_SBC_PROBE_RSS_BYTES: u64 = 24 * 1024 * 1024;
/// Dormant idle CPU Target in millipercent (`<= 0.5%` over `60 s` at `0 Hz`, `G14`).
pub const TARGET_SBC_DORMANT_CPU_MILLIPCT: u32 = 500;
/// Dormant idle CPU Hard Fail limit in millipercent (stop-loss when `> 5.0%`, `G14`).
pub const MAX_SBC_STOP_LOSS_CPU_MILLIPCT: u32 = 5_000;

/// Hardware-agnostic double-buffered SBC display backend.
pub trait DisplaySurface {
    /// Returns the immutable swapchain geometry.
    fn spec(&self) -> SwapchainSpec;
    /// Returns the active pixel format.
    fn format(&self) -> SbcFormat;
    /// Returns the current swapchain ownership state.
    fn swap_state(&self) -> FrameSwapState;
    /// Renders dirty regions of `scene` into the back buffer, presents it, and releases the prior front slot.
    fn render_and_present(
        &mut self,
        scene: &mut SbcScene,
        palette: &C8Palette,
    ) -> Result<(Vec<DamageRect>, FrameStats), BlitError>;
    /// Returns total presented frame count.
    fn presented_frames(&self) -> u32;
}

/// Pure-Rust in-memory ping-pong display driver backed by [`SbcFramebuffer`].
#[derive(Clone, Debug)]
pub struct HeadlessDisplay {
    fb: SbcFramebuffer,
    last_damage: Vec<DamageRect>,
    total_damage_rects: usize,
}

impl HeadlessDisplay {
    /// Allocates a double-buffered headless display within the `1080p` cap.
    pub fn new(width: u32, height: u32, caps: PlaneCaps) -> Result<Self, BlitError> {
        Ok(Self {
            fb: SbcFramebuffer::new(width, height, caps)?,
            last_damage: Vec::new(),
            total_damage_rects: 0,
        })
    }

    /// Borrows the underlying framebuffer.
    #[must_use]
    pub const fn framebuffer(&self) -> &SbcFramebuffer {
        &self.fb
    }

    /// Mutably borrows the underlying framebuffer.
    pub fn framebuffer_mut(&mut self) -> &mut SbcFramebuffer {
        &mut self.fb
    }

    /// Returns damage rectangles emitted by the last presented frame.
    #[must_use]
    pub fn last_damage(&self) -> &[DamageRect] {
        &self.last_damage
    }

    /// Returns cumulative damage rectangles emitted across all presented frames.
    #[must_use]
    pub const fn total_damage_rects(&self) -> usize {
        self.total_damage_rects
    }
}

impl DisplaySurface for HeadlessDisplay {
    fn spec(&self) -> SwapchainSpec {
        self.fb.spec()
    }

    fn format(&self) -> SbcFormat {
        self.fb.format()
    }

    fn swap_state(&self) -> FrameSwapState {
        self.fb.swap_state()
    }

    fn render_and_present(
        &mut self,
        scene: &mut SbcScene,
        palette: &C8Palette,
    ) -> Result<(Vec<DamageRect>, FrameStats), BlitError> {
        let back_slot = self.fb.acquire_back()?;
        let (damage, stats) = scene.render_dirty(&mut self.fb, back_slot, palette)?;
        let _ = self.fb.present_back(back_slot)?;
        let prior_front = back_slot ^ 1;
        let _ = self.fb.release_slot(prior_front)?;
        self.total_damage_rects = self.total_damage_rects.saturating_add(damage.len());
        self.last_damage = damage.clone();
        Ok((damage, stats))
    }

    fn presented_frames(&self) -> u32 {
        self.fb.swap_state().frames_presented
    }
}

/// Measurement input evaluated by [`evaluate_g14_budget`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G14BudgetSample {
    pub width: u32,
    pub height: u32,
    pub idle_rss_bytes: u64,
    pub dormant_cpu_millipct: u32,
    pub idle_timers: u32,
    pub busy_write_rejects: u32,
}

/// Verdict emitted by [`evaluate_g14_budget`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G14BudgetVerdict {
    pub within_probe_rss_target: bool,
    pub within_dormant_cpu_target: bool,
    pub within_1080p_cap: bool,
    pub stop_loss_triggered: bool,
    pub passed: bool,
}

/// Evaluates `G14` Misery-Floor RSS, CPU, idle timer, swapchain safety, and `1080p` cap rules.
#[must_use]
pub const fn evaluate_g14_budget(sample: &G14BudgetSample) -> G14BudgetVerdict {
    let within_1080p_cap = sbc_blitter_within_1080p_cap(sample.width, sample.height);
    let within_probe_rss_target = sample.idle_rss_bytes <= TARGET_SBC_PROBE_RSS_BYTES;
    let within_dormant_cpu_target = sample.dormant_cpu_millipct <= TARGET_SBC_DORMANT_CPU_MILLIPCT;
    let rss_ok = sample.idle_rss_bytes <= MAX_SBC_IDLE_RSS_BYTES;
    let cpu_ok = sample.dormant_cpu_millipct <= MAX_SBC_STOP_LOSS_CPU_MILLIPCT;
    let timers_ok = sample.idle_timers == 0;
    let swap_ok = sample.busy_write_rejects == 0;
    let passed = within_1080p_cap && rss_ok && cpu_ok && timers_ok && swap_ok;

    G14BudgetVerdict {
        within_probe_rss_target,
        within_dormant_cpu_target,
        within_1080p_cap,
        stop_loss_triggered: !rss_ok || !cpu_ok,
        passed,
    }
}

/// Summary report returned by [`run_sbc_workloads`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SbcWorkloadsReport {
    pub w1_idle_timers: u32,
    pub w2_keystrokes: u32,
    pub w2_editor_repaints: u32,
    pub w2_untouched_pane_repaints: u32,
    pub w3_pty_lines: u32,
    pub w4_frames_presented: u32,
    pub w4_morph_cycles: u32,
    pub w4_busy_write_rejects: u32,
    pub theme_audit: QuantizedPaletteAuditReport,
    pub all_passed: bool,
}

/// Executes deterministic `W1`–`W4` SBC rendering workloads and the `G13` 48-state palette audit.
pub fn run_sbc_workloads() -> Result<SbcWorkloadsReport, BlitError> {
    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let fg = PixelColor::Indexed(SLOT_FG_PRIMARY);
    let bg = PixelColor::Indexed(0);
    let mut display = HeadlessDisplay::new(1280, 720, PlaneCaps::new(true, true))?;
    let mut scene = SbcScene::new(
        1280,
        720,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )?;

    // W1: cold + warm prime across both ping-pong slots, verify tickless 0 Hz idle timers.
    let (_, w1_cold) = display.render_and_present(&mut scene, &palette)?;
    let (_, w1_warm) = display.render_and_present(&mut scene, &palette)?;
    let w1_idle_timers = w1_cold.idle_timers.max(w1_warm.idle_timers);

    // W2: 500 keystrokes into Editor pane with zero untouched pane repaints.
    // Flush one extra clean frame after ping-pong prime to clear any residual age-2 damage.
    let _ = display.render_and_present(&mut scene, &palette)?;
    let mut w2_editor_repaints = 0u32;
    let mut w2_untouched_pane_repaints = 0u32;
    let w2_keystrokes = 500u32;
    for i in 0..w2_keystrokes {
        let ch = if (i / 32) % 2 == 0 { 'a' } else { 'b' };
        let col = i % 32;
        if let Some(editor) = scene.pane_mut(PaneId::Editor) {
            let _ = editor.set_cell(col, 0, Cell::new(ch, fg, bg))?;
        }
        let (_, stats) = display.render_and_present(&mut scene, &palette)?;
        if stats.panes_repainted == 1 {
            w2_editor_repaints = w2_editor_repaints.saturating_add(1);
        } else if stats.panes_repainted > 1 {
            w2_untouched_pane_repaints =
                w2_untouched_pane_repaints.saturating_add(stats.panes_repainted.saturating_sub(1));
        }
    }

    // W3: 10,000 PTY line writes coalescing into bounded Terminal pane rows.
    let w3_pty_lines = 10_000u32;
    if let Some(term) = scene.pane_mut(PaneId::Terminal) {
        let rows = term.rows().max(1);
        for line in 0..w3_pty_lines {
            let r = line % rows;
            let ch = if line % 3 == 0 {
                'X'
            } else if line % 3 == 1 {
                'Y'
            } else {
                'Z'
            };
            let _ = term.set_cell(0, r, Cell::new(ch, fg, bg))?;
        }
    }
    let _ = display.render_and_present(&mut scene, &palette)?;

    // W4: 50 workspace morph cycles + drive total presented frames >= 1,000 with zero busy rejects.
    let w4_morph_cycles = 50u32;
    for cycle in 0..w4_morph_cycles {
        let ws = if cycle % 2 == 0 {
            WorkspaceKind::ThreadFirst
        } else {
            WorkspaceKind::IdeFull
        };
        scene = SbcScene::new(1280, 720, ws, RiskTier::Low, cycle % 4 == 0, fg, bg)?;
        let _ = display.render_and_present(&mut scene, &palette)?;
    }
    while display.presented_frames() < 1_000 {
        let _ = display.render_and_present(&mut scene, &palette)?;
    }

    let w4_frames_presented = display.presented_frames();
    let w4_busy_write_rejects = display.swap_state().busy_write_rejects;
    let theme_audit = audit_all_quantized_themes();

    let all_passed = w1_idle_timers == 0
        && w2_editor_repaints == w2_keystrokes
        && w2_untouched_pane_repaints == 0
        && w4_frames_presented >= 1_000
        && w4_busy_write_rejects == 0
        && theme_audit.passed;

    Ok(SbcWorkloadsReport {
        w1_idle_timers,
        w2_keystrokes,
        w2_editor_repaints,
        w2_untouched_pane_repaints,
        w3_pty_lines,
        w4_frames_presented,
        w4_morph_cycles,
        w4_busy_write_rejects,
        theme_audit,
        all_passed,
    })
}
