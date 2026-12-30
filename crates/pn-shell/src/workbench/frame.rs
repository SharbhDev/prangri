//! Frame pacing, settle loop, and frame stepping.

use pn_render::PacingMode;

use super::{PrangriWorkbench, SettleReport, WorkbenchError, WorkbenchFrameReport};

impl PrangriWorkbench {
    /// Updates the frame pacer mode and purges optical scratch buffers and QR state on `Dormant0Hz`.
    pub fn set_pacing_mode(&mut self, mode: PacingMode) -> u64 {
        self.pacer.set_mode(mode);
        if mode == PacingMode::Dormant0Hz {
            let _ = self.dismiss_optical_frontier_modal();
        }
        self.compositor.on_pacing_mode_change(mode)
    }

    /// Reports whether a queued intent or a dirty flag currently requests a frame.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        !self.intents.is_empty()
            || self.chrome_dirty
            || self.overlay_dirty
            || self.dirty_panes.iter().any(|&d| d)
    }

    /// Advances hostless frames with `on_tick` until two consecutive clean `0 Hz` idle ticks occur.
    pub fn settle_with<F>(
        &mut self,
        start_us: u64,
        max_ticks: u32,
        mut on_tick: F,
    ) -> Result<SettleReport, WorkbenchError>
    where
        F: FnMut(&mut Self, u32),
    {
        if max_ticks == 0 {
            return Err(WorkbenchError::FailedToSettle { max_ticks });
        }
        let mut now_us = start_us;
        let mut clean_streak = 0u32;
        for tick in 0..max_ticks {
            let report = self.step_frame(now_us)?;
            on_tick(self, tick);
            let any_dirty = self.is_dirty();
            let clean = !report.painted
                && report.ops_submitted == 0
                && !any_dirty
                && self.pacer.next_deadline_us(now_us, any_dirty).is_none();
            if clean {
                clean_streak = clean_streak.saturating_add(1);
                if clean_streak >= 2 {
                    return Ok(SettleReport {
                        ticks_executed: tick.saturating_add(1),
                        final_now_us: now_us,
                    });
                }
            } else {
                clean_streak = 0;
            }
            now_us = now_us.saturating_add(self.pacer.interval_us().unwrap_or(8_333));
        }
        Err(WorkbenchError::FailedToSettle { max_ticks })
    }

    /// Advances hostless frames until two consecutive clean `0 Hz` idle ticks occur.
    pub fn settle(
        &mut self,
        start_us: u64,
        max_ticks: u32,
    ) -> Result<SettleReport, WorkbenchError> {
        self.settle_with(start_us, max_ticks, |_, _| {})
    }

    /// Applies queued intents, then renders only dirty bands and panes through
    /// `SrxDisplayList`, resetting `FrameArena` to `0`.
    pub fn step_frame(&mut self, now_us: u64) -> Result<WorkbenchFrameReport, WorkbenchError> {
        self.apply_pending_intents();
        let any_dirty = self.is_dirty();
        if self.pacer.next_deadline_us(now_us, any_dirty).is_none() {
            self.render_guard.record_frame(0);
            self.frame_arena.reset();
            return Ok(WorkbenchFrameReport {
                painted: false,
                ops_submitted: 0,
                dirty_panes: 0,
                untouched_panes: 0,
                buffer_rev: self.render_guard.buffer_rev(),
                active_observers: self.pane_epochs.active_observer_count(),
                frame_arena_used_after_reset: self.frame_arena.used(),
                idle_timers: self.pacer.idle_timers(),
                webview_occluded: self.overlays.is_webview_occluded(),
            });
        }

        let _ = self.frame_arena.alloc_bytes(&now_us.to_le_bytes())?;
        let frame_res = self.paint_dirty_frame(now_us);
        self.frame_arena.reset();
        let mut report = frame_res?;
        report.frame_arena_used_after_reset = self.frame_arena.used();
        Ok(report)
    }
}
