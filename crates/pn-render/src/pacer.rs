//! Adaptive demand-driven [`FramePacer`] honoring `0 Hz` dormant idle.

/// Target frame pacing modes from `design/renderer.md` and `ADR-0009`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacingMode {
    /// Interactive editing and scrolling (`120 Hz`, `8,333 us`).
    Interactive120Hz,
    /// Uncapped display-native VRR pacing in millihertz (`0 mHz -> 60_000 mHz`).
    InteractiveNative { refresh_mhz: u32 },
    /// Background PTY or telemetry stream (`15 Hz`, `66,667 us`).
    Stream15Hz,
    /// Read-only `10-foot` TV wallboard (`2 Hz`, `500,000 us`).
    TvWallboard2Hz,
    /// Dormant or minimized surface (`0 Hz`, zero periodic timers).
    Dormant0Hz,
}

/// Event-driven frame scheduler that emits no wakeup deadlines when idle or dormant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePacer {
    mode: PacingMode,
    last_present_us: Option<u64>,
}

impl FramePacer {
    /// Creates a frame pacer starting in `mode` with zero prior presents.
    #[must_use]
    pub const fn new(mode: PacingMode) -> Self {
        Self {
            mode,
            last_present_us: None,
        }
    }

    /// Returns the active pacing mode.
    #[must_use]
    pub const fn mode(&self) -> PacingMode {
        self.mode
    }

    /// Updates the active pacing mode.
    pub const fn set_mode(&mut self, mode: PacingMode) {
        self.mode = mode;
    }

    /// Returns the target frame interval in microseconds, or `None` in `Dormant0Hz`.
    #[must_use]
    pub fn interval_us(&self) -> Option<u64> {
        match self.mode {
            PacingMode::Interactive120Hz => Some(8_333),
            PacingMode::InteractiveNative { refresh_mhz } => {
                Some(pn_core::morph::uncapped_interval_us(refresh_mhz))
            }
            PacingMode::Stream15Hz => Some(66_667),
            PacingMode::TvWallboard2Hz => Some(500_000),
            PacingMode::Dormant0Hz => None,
        }
    }

    /// Returns the next frame deadline in microseconds, or `None` when clean or dormant.
    #[must_use]
    pub fn next_deadline_us(&self, now_us: u64, dirty: bool) -> Option<u64> {
        if !dirty {
            return None;
        }
        let interval = self.interval_us()?;
        let Some(last) = self.last_present_us else {
            return Some(now_us);
        };
        if now_us < last {
            return Some(now_us);
        }
        let earliest = last.saturating_add(interval);
        if now_us >= earliest {
            Some(now_us)
        } else {
            Some(earliest)
        }
    }

    /// Records the timestamp of a completed frame presentation.
    pub const fn record_present(&mut self, now_us: u64) {
        self.last_present_us = Some(now_us);
    }

    /// Always returns `0` to enforce tickless dormant idle.
    #[must_use]
    pub const fn idle_timers(&self) -> u32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_deadline_does_not_stall_on_clock_regression() {
        let mut pacer = FramePacer::new(PacingMode::Interactive120Hz);
        pacer.record_present(1_000_000);
        // Forward within interval waits until earliest.
        assert_eq!(pacer.next_deadline_us(1_002_000, true), Some(1_008_333));
        // Clock regression returns immediately instead of stalling to 1_008_333.
        assert_eq!(pacer.next_deadline_us(500, true), Some(500));
        // Clean frame still returns None even on clock regression.
        assert_eq!(pacer.next_deadline_us(500, false), None);
    }

    #[test]
    fn interactive_native_supports_uncapped_high_hz_and_zero_fallback() {
        let cases = [
            (0, 16_666),
            (60_000, 16_666),
            (120_000, 8_333),
            (144_000, 6_944),
            (240_000, 4_166),
            (360_000, 2_777),
            (480_000, 2_083),
            (540_000, 1_851),
        ];
        for (mhz, expected_us) in cases {
            let pacer = FramePacer::new(PacingMode::InteractiveNative { refresh_mhz: mhz });
            assert_eq!(pacer.interval_us(), Some(expected_us));
            assert_eq!(pacer.idle_timers(), 0);
        }
        let dormant = FramePacer::new(PacingMode::Dormant0Hz);
        assert_eq!(dormant.interval_us(), None);
        assert_eq!(dormant.idle_timers(), 0);
    }
}
