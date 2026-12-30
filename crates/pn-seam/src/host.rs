//! `RenderGuard` and `SeamHost` driver uniting `UiIntent`, arenas, `AtlasSlab`, and `SbcScene`.

use pn_sbc::{
    BlitError, C8Palette, Cell, FrameStats, PaneId, PixelColor, RiskTier, SbcFramebuffer, SbcScene,
    WorkspaceKind, sbc_idle_timer_count,
};

use crate::arena::{AtlasSlab, FrameArena, PaneEpochArena};
use crate::intent::{IntentQueue, SeamError, UiIntent};

/// Tracks `BufferRev`, IME preedit freeze, per-pane repaint counts, and dormant frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderGuard {
    pane_repaints: [u64; 4],
    buffer_rev: u64,
    ime_preedit_active: bool,
    dormant_frames: u64,
}

impl Default for RenderGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderGuard {
    /// Creates a new guard starting at `buffer_rev = 0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            pane_repaints: [0u64; 4],
            buffer_rev: 0,
            ime_preedit_active: false,
            dormant_frames: 0,
        }
    }

    /// Returns the monotone committed edit revision.
    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Reports whether IME preedit composition currently freezes `buffer_rev`.
    #[must_use]
    pub const fn ime_preedit_active(&self) -> bool {
        self.ime_preedit_active
    }

    /// Returns the cumulative repaint count recorded for `pane`.
    #[must_use]
    pub const fn pane_repaints(&self, pane: PaneId) -> u64 {
        self.pane_repaints[pane as usize]
    }

    /// Returns the count of zero-repaint dormant frames.
    #[must_use]
    pub const fn dormant_frames(&self) -> u64 {
        self.dormant_frames
    }

    /// Always returns `0` to enforce tickless dormant idle.
    #[must_use]
    pub const fn idle_timers(&self) -> u32 {
        sbc_idle_timer_count()
    }

    /// Starts IME preedit composition (freezes `buffer_rev` until commit).
    pub const fn begin_ime_preedit(&mut self) {
        self.ime_preedit_active = true;
    }

    /// Ends IME preedit composition and advances `buffer_rev`.
    pub const fn commit_ime_preedit(&mut self) {
        self.ime_preedit_active = false;
        self.buffer_rev = self.buffer_rev.saturating_add(1);
    }

    /// Advances `buffer_rev` only when IME preedit is inactive.
    pub const fn record_edit(&mut self) {
        if !self.ime_preedit_active {
            self.buffer_rev = self.buffer_rev.saturating_add(1);
        }
    }

    /// Records per-pane repaint attribution.
    pub const fn record_pane_repaint(&mut self, pane: PaneId) {
        let idx = pane as usize;
        self.pane_repaints[idx] = self.pane_repaints[idx].saturating_add(1);
    }

    /// Increments `dormant_frames` when a frame repainted zero panes.
    pub const fn record_frame(&mut self, panes_repainted: u32) {
        if panes_repainted == 0 {
            self.dormant_frames = self.dormant_frames.saturating_add(1);
        }
    }
}

/// Telemetry emitted after one [`SeamHost::step_frame`] cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepReport {
    pub intents_applied: usize,
    pub frame_stats: FrameStats,
    pub buffer_rev: u64,
    pub active_observers: usize,
    pub frame_arena_used_after_reset: usize,
    pub atlas_len: usize,
    pub idle_timers: u32,
}

/// Headless `StranglerSeam` host coordinating queue, arenas, atlas, guard, and `SbcScene`.
///
/// `SeamHost` is the reference host for the cell seam contract and `wave3/pn_seam` parity
/// (`ADR-0017`). It is not a product host. Only the `pn-seam` tests use it.
#[derive(Clone, Debug)]
pub struct SeamHost {
    width: u32,
    height: u32,
    risk_tier: RiskTier,
    cvd_safe: bool,
    scene: SbcScene,
    queue: IntentQueue,
    frame_arena: FrameArena,
    epoch_arena: PaneEpochArena,
    atlas: AtlasSlab,
    guard: RenderGuard,
    focused: PaneId,
    fg: PixelColor,
    bg: PixelColor,
}

impl SeamHost {
    /// Creates a new `StranglerSeam` host wrapping an initial [`SbcScene`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        width: u32,
        height: u32,
        workspace: WorkspaceKind,
        risk_tier: RiskTier,
        cvd_safe: bool,
        fg: PixelColor,
        bg: PixelColor,
        frame_arena_bytes: usize,
        atlas_capacity: usize,
    ) -> Result<Self, SeamError> {
        let scene = SbcScene::new(width, height, workspace, risk_tier, cvd_safe, fg, bg)?;
        let frame_arena = FrameArena::try_new(frame_arena_bytes)?;
        let atlas = AtlasSlab::new(atlas_capacity)?;
        Ok(Self {
            width,
            height,
            risk_tier,
            cvd_safe,
            scene,
            queue: IntentQueue::new(),
            frame_arena,
            epoch_arena: PaneEpochArena::new(workspace),
            atlas,
            guard: RenderGuard::new(),
            focused: PaneId::Editor,
            fg,
            bg,
        })
    }

    #[must_use]
    pub const fn scene(&self) -> &SbcScene {
        &self.scene
    }

    #[must_use]
    pub const fn scene_mut(&mut self) -> &mut SbcScene {
        &mut self.scene
    }

    #[must_use]
    pub const fn queue(&self) -> &IntentQueue {
        &self.queue
    }

    #[must_use]
    pub const fn queue_mut(&mut self) -> &mut IntentQueue {
        &mut self.queue
    }

    #[must_use]
    pub const fn epoch_arena(&self) -> &PaneEpochArena {
        &self.epoch_arena
    }

    #[must_use]
    pub const fn epoch_arena_mut(&mut self) -> &mut PaneEpochArena {
        &mut self.epoch_arena
    }

    #[must_use]
    pub const fn atlas(&self) -> &AtlasSlab {
        &self.atlas
    }

    #[must_use]
    pub const fn atlas_mut(&mut self) -> &mut AtlasSlab {
        &mut self.atlas
    }

    #[must_use]
    pub const fn guard(&self) -> &RenderGuard {
        &self.guard
    }

    #[must_use]
    pub const fn guard_mut(&mut self) -> &mut RenderGuard {
        &mut self.guard
    }

    #[must_use]
    pub const fn focused_pane(&self) -> PaneId {
        self.focused
    }

    /// Enqueues a [`UiIntent`] onto the non-reentrant queue.
    pub fn enqueue(&mut self, intent: UiIntent) -> Result<(), SeamError> {
        self.queue.push(intent)
    }

    /// Begins IME preedit composition so subsequent edits freeze `buffer_rev`.
    pub const fn begin_ime_preedit(&mut self) {
        self.guard.begin_ime_preedit();
    }

    /// Commits IME text into `pane` and advances `buffer_rev`.
    pub fn commit_ime_text(
        &mut self,
        pane: PaneId,
        col: u32,
        row: u32,
        text: &str,
    ) -> Result<u32, SeamError> {
        let Some(grid) = self.scene.pane_mut(pane) else {
            return Err(SeamError::Blit(BlitError::OutOfBounds));
        };
        let changed = grid.write_str(col, row, text, self.fg, self.bg)?;
        self.guard.commit_ime_preedit();
        if changed > 0 {
            self.guard.record_pane_repaint(pane);
        }
        Ok(changed)
    }

    /// Drains queued intents, paints only dirty regions into a swapchain back slot,
    /// presents it, releases the prior front slot, and resets `FrameArena`.
    pub fn step_frame(
        &mut self,
        fb: &mut SbcFramebuffer,
        palette: &C8Palette,
    ) -> Result<StepReport, SeamError> {
        if self.frame_arena.capacity() < core::mem::size_of::<u32>() {
            return Err(SeamError::OutOfMemory);
        }
        let width = self.width;
        let height = self.height;
        let fg = self.fg;
        let bg = self.bg;
        let risk_tier = &mut self.risk_tier;
        let cvd_safe = &mut self.cvd_safe;
        let scene = &mut self.scene;
        let epoch_arena = &mut self.epoch_arena;
        let atlas = &mut self.atlas;
        let guard = &mut self.guard;
        let focused = &mut self.focused;

        let intents_applied = self.queue.drain_with(|intent| {
            apply_intent(
                intent,
                width,
                height,
                risk_tier,
                cvd_safe,
                scene,
                epoch_arena,
                atlas,
                guard,
                focused,
                fg,
                bg,
            )
        })?;

        self.frame_arena.reset();
        let summary_bytes = (intents_applied as u32).to_le_bytes();
        let _ = self.frame_arena.alloc_bytes(&summary_bytes)?;

        let render_res = (|| -> Result<FrameStats, SeamError> {
            let prev_front = fb.swap_state().front_slot;
            let back = fb.acquire_back()?;
            let (_, frame_stats) = self.scene.render_dirty(fb, back, palette)?;
            fb.present_back(back)?;
            fb.release_slot(prev_front)?;
            Ok(frame_stats)
        })();
        self.frame_arena.reset();
        let frame_stats = render_res?;
        self.guard.record_frame(frame_stats.panes_repainted);

        Ok(StepReport {
            intents_applied,
            frame_stats,
            buffer_rev: self.guard.buffer_rev(),
            active_observers: self.epoch_arena.active_observer_count(),
            frame_arena_used_after_reset: self.frame_arena.used(),
            atlas_len: self.atlas.stats().len,
            idle_timers: self.guard.idle_timers(),
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_intent(
    intent: UiIntent,
    width: u32,
    height: u32,
    risk_tier: &mut RiskTier,
    cvd_safe: &mut bool,
    scene: &mut SbcScene,
    epoch_arena: &mut PaneEpochArena,
    atlas: &mut AtlasSlab,
    guard: &mut RenderGuard,
    focused: &mut PaneId,
    fg: PixelColor,
    bg: PixelColor,
) -> Result<(), SeamError> {
    match intent {
        UiIntent::FocusPane(pane) => {
            *focused = pane;
        }
        UiIntent::InsertChar { pane, col, row, ch } => {
            if let Some(grid) = scene.pane_mut(pane) {
                let changed = grid.set_cell(col, row, Cell::new(ch, fg, bg))?;
                let _ = atlas.get_or_rasterize(ch, 1);
                if changed {
                    guard.record_edit();
                    guard.record_pane_repaint(pane);
                }
            }
        }
        UiIntent::ScrollUp { pane, lines } => {
            if lines > 0
                && let Some(grid) = scene.pane_mut(pane)
            {
                grid.scroll_up_lines(lines, Cell::new(' ', fg, bg));
                guard.record_pane_repaint(pane);
            }
        }
        UiIntent::MorphWorkspace(next) => {
            let next_scene = SbcScene::new(width, height, next, *risk_tier, *cvd_safe, fg, bg)?;
            let _ = epoch_arena.morph_workspace(next);
            *scene = next_scene;
        }
        UiIntent::SetSafetyTier {
            tier,
            cvd_safe: cvd,
        } => {
            *risk_tier = tier;
            *cvd_safe = cvd;
            scene.set_safety_badge(tier, cvd);
        }
        UiIntent::SetMorphLevel { .. } => {
            guard.record_edit();
        }
        UiIntent::InvalidatePane(pane) => {
            let _ = epoch_arena.invalidate_pane(pane);
            if let Some(grid) = scene.pane_mut(pane) {
                grid.mark_all_dirty();
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_sbc::PlaneCaps;

    #[test]
    fn commit_ime_text_preserves_preedit_and_rev_on_oob_error() -> Result<(), SeamError> {
        let fg = PixelColor::Indexed(15);
        let bg = PixelColor::Indexed(0);
        let mut host = SeamHost::new(
            800,
            240,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
            64,
            16,
        )?;
        host.begin_ime_preedit();
        let rev_before = host.guard().buffer_rev();

        let err = host.commit_ime_text(PaneId::Editor, 0, u32::MAX, "hi");
        assert_eq!(err, Err(SeamError::Blit(BlitError::OutOfBounds)));
        assert!(host.guard().ime_preedit_active());
        assert_eq!(host.guard().buffer_rev(), rev_before);
        Ok(())
    }

    #[test]
    fn step_frame_resets_frame_arena_on_render_failure_and_ignores_zero_scroll()
    -> Result<(), SeamError> {
        let palette = C8Palette::new(0xFF0A_0B0Eu32);
        let fg = PixelColor::Indexed(15);
        let bg = PixelColor::Indexed(0);
        let mut host = SeamHost::new(
            800,
            240,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
            4,
            16,
        )?;
        let mut bad_fb = SbcFramebuffer::new(64, 64, PlaneCaps::new(true, true))?;

        host.enqueue(UiIntent::ScrollUp {
            pane: PaneId::Editor,
            lines: 0,
        })?;
        assert!(host.step_frame(&mut bad_fb, &palette).is_err());
        assert_eq!(host.guard().pane_repaints(PaneId::Editor), 0);

        let mut ok_fb = SbcFramebuffer::new(800, 240, PlaneCaps::new(true, true))?;
        let rep = host.step_frame(&mut ok_fb, &palette)?;
        assert_eq!(rep.frame_arena_used_after_reset, 0);
        Ok(())
    }

    #[test]
    fn seam_host_new_rejects_oversized_frame_arena_fail_closed() {
        let fg = PixelColor::Indexed(15);
        let bg = PixelColor::Indexed(0);
        let res = SeamHost::new(
            800,
            240,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
            crate::MAX_FRAME_ARENA_BYTES + 1,
            16,
        );
        assert!(matches!(res, Err(SeamError::OutOfMemory)));
    }

    #[test]
    fn commit_ime_text_rejects_absent_pane_and_insert_char_avoids_atlas_pollution()
    -> Result<(), SeamError> {
        let palette = C8Palette::new(0xFF0A_0B0Eu32);
        let fg = PixelColor::Indexed(15);
        let bg = PixelColor::Indexed(0);
        let mut host = SeamHost::new(
            64,
            64,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
            64,
            16,
        )?;
        let mut fb = SbcFramebuffer::new(64, 64, PlaneCaps::new(true, true))?;
        assert!(host.scene().pane(PaneId::Diff).is_none());
        assert!(host.scene().pane(PaneId::Editor).is_some());

        host.begin_ime_preedit();
        let rev_before = host.guard().buffer_rev();
        assert_eq!(
            host.commit_ime_text(PaneId::Diff, 0, 0, "abc"),
            Err(SeamError::Blit(BlitError::OutOfBounds))
        );
        assert!(host.guard().ime_preedit_active());
        assert_eq!(host.guard().buffer_rev(), rev_before);

        host.enqueue(UiIntent::InsertChar {
            pane: PaneId::Diff,
            col: 0,
            row: 0,
            ch: 'Z',
        })?;
        let _ = host.step_frame(&mut fb, &palette)?;
        assert_eq!(host.atlas().stats().len, 0);

        host.enqueue(UiIntent::InsertChar {
            pane: PaneId::Editor,
            col: u32::MAX,
            row: u32::MAX,
            ch: 'Q',
        })?;
        assert_eq!(
            host.step_frame(&mut fb, &palette),
            Err(SeamError::Blit(BlitError::OutOfBounds))
        );
        assert_eq!(host.atlas().stats().len, 0);
        Ok(())
    }

    #[test]
    fn step_frame_rejects_undersized_frame_arena_before_draining_queue() -> Result<(), SeamError> {
        let palette = C8Palette::new(0xFF0A_0B0Eu32);
        let fg = PixelColor::Indexed(15);
        let bg = PixelColor::Indexed(0);
        let mut host = SeamHost::new(
            800,
            240,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
            2,
            16,
        )?;
        let mut fb = SbcFramebuffer::new(800, 240, PlaneCaps::new(true, true))?;

        host.enqueue(UiIntent::FocusPane(PaneId::Terminal))?;
        assert_eq!(
            host.step_frame(&mut fb, &palette),
            Err(SeamError::OutOfMemory)
        );
        assert_eq!(host.queue().len(), 1);
        assert_eq!(host.focused_pane(), PaneId::Editor);
        Ok(())
    }
}
