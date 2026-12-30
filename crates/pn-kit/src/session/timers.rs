//! Bounded wake timers on [`PnKitHost`].

use super::PnKitHost;
use crate::handles::{KitError, KitHandle};

impl PnKitHost {
    /// Registers a timer deadline handle (used for bounded wake scheduling).
    pub fn schedule_timer(&mut self, deadline_us: u64) -> Result<KitHandle<u64>, KitError> {
        self.timers.insert(deadline_us)
    }

    /// Cancels a live timer handle.
    pub fn cancel_timer(&mut self, handle: KitHandle<u64>) -> Result<u64, KitError> {
        self.timers.remove(handle)
    }

    /// Returns the earliest scheduled timer deadline in microseconds (`None` for `0 Hz` dormant idle).
    #[must_use]
    pub fn next_timer_deadline_us(&self) -> Option<u64> {
        self.timers.iter().map(|(_, &deadline)| deadline).min()
    }

    /// Drains and returns all timers due at or before `now_us`, sorted by `(deadline, index)`.
    pub fn poll_due_timers(&mut self, now_us: u64) -> Vec<KitHandle<u64>> {
        let mut due = self.timers.drain_where(|&deadline| deadline <= now_us);
        due.sort_by_key(|(handle, deadline)| (*deadline, handle.index));
        due.into_iter().map(|(handle, _)| handle).collect()
    }

    /// Returns the number of live scheduled timer handles.
    #[must_use]
    pub const fn live_timer_count(&self) -> usize {
        self.timers.len()
    }
}
