//! Fixed-size budget-relative frame histogram.

use super::HISTOGRAM_BINS;

/// Fixed-size `64 B` POD `32`-bin budget-relative frame histogram.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TumblingHistogram {
    bins: [u16; HISTOGRAM_BINS],
}

impl Default for TumblingHistogram {
    fn default() -> Self {
        Self::new()
    }
}

impl TumblingHistogram {
    /// Creates a zeroed `32`-bin histogram.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bins: [0u16; HISTOGRAM_BINS],
        }
    }

    /// Inserts one frame duration in `O(1)` using budget-relative binning (`u128` safe).
    ///
    /// Exact on-budget frames (`frame_us == budget_us`) land in bin `15` (upper bound
    /// `== budget_us`), while any frame strictly over budget (`frame_us > budget_us`)
    /// lands in bin `16+` (upper bound `> budget_us`, fail-closed).
    pub fn record(&mut self, frame_us: u64, budget_us: u64) {
        let safe_budget = if budget_us == 0 { 1 } else { budget_us };
        let scaled = if frame_us == 0 {
            0u128
        } else {
            (u128::from(frame_us).saturating_mul(16)).saturating_sub(1) / u128::from(safe_budget)
        };
        let idx = if scaled >= (HISTOGRAM_BINS as u128) {
            HISTOGRAM_BINS - 1
        } else {
            scaled as usize
        };
        self.bins[idx] = self.bins[idx].saturating_add(1);
    }

    /// Extracts the upper-bound fail-closed `p95` duration in microseconds across `32` bins.
    #[must_use]
    pub fn p95_upper_us(&self, budget_us: u64) -> Option<u64> {
        let safe_budget = if budget_us == 0 { 1 } else { budget_us };
        let mut total = 0u64;
        for &count in &self.bins {
            total = total.saturating_add(u64::from(count));
        }
        if total == 0 {
            return None;
        }
        let target_rank = (total.saturating_mul(95)).div_ceil(100);
        let mut cum = 0u64;
        let mut chosen_bin = HISTOGRAM_BINS - 1;
        for (idx, &count) in self.bins.iter().enumerate() {
            cum = cum.saturating_add(u64::from(count));
            if cum >= target_rank {
                chosen_bin = idx;
                break;
            }
        }
        let upper = (u128::from(chosen_bin as u64 + 1).saturating_mul(u128::from(safe_budget)))
            .div_ceil(16);
        Some(if upper > u128::from(u64::MAX) {
            u64::MAX
        } else {
            upper as u64
        })
    }

    /// Resets all `32` bins to zero.
    pub fn clear(&mut self) {
        self.bins = [0u16; HISTOGRAM_BINS];
    }
}
