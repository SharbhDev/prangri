//! Adaptive demand-driven [`FramePacer`] honoring `0 Hz` dormant idle.

/// Target frame pacing modes from `design/renderer.md` and `ADR-0009`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacingMode {
    /// Interactive editing and scrolling (`120 Hz`, `8,333 us`).
    Interactive120Hz,
    /// Display-native VRR pacing in millihertz, clamped to `1..=1_000 Hz` (`0 -> 60_000 mHz`).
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
    last_present_ns: Option<u64>,
}

impl FramePacer {
    /// Creates a frame pacer starting in `mode` with zero prior presents.
    #[must_use]
    pub const fn new(mode: PacingMode) -> Self {
        Self {
            mode,
            last_present_us: None,
            last_present_ns: None,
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

    /// Returns the frame interval in microseconds (`1..=1_000 Hz`), or `None` in `Dormant0Hz`.
    #[must_use]
    pub fn interval_us(&self) -> Option<u64> {
        match self.mode {
            PacingMode::Interactive120Hz => Some(8_333),
            PacingMode::InteractiveNative { refresh_mhz } => {
                Some(pn_core::RefreshRate::from_millihertz(refresh_mhz).interval_us())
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

    /// Returns the exact nanosecond frame interval (`1..=1_000 Hz`), or `None` in `Dormant0Hz`.
    #[must_use]
    pub const fn interval_ns(&self) -> Option<u64> {
        match self.mode {
            PacingMode::Interactive120Hz => Some(8_333_333),
            PacingMode::InteractiveNative { refresh_mhz } => {
                Some(pn_core::RefreshRate::from_millihertz(refresh_mhz).interval_ns())
            }
            PacingMode::Stream15Hz => Some(66_666_667),
            PacingMode::TvWallboard2Hz => Some(500_000_000),
            PacingMode::Dormant0Hz => None,
        }
    }

    /// Returns the next frame deadline in nanoseconds, or `None` when clean or dormant.
    #[must_use]
    pub const fn next_deadline_ns(&self, now_ns: u64, dirty: bool) -> Option<u64> {
        if !dirty {
            return None;
        }
        let Some(interval) = self.interval_ns() else {
            return None;
        };
        let Some(last) = self.last_present_ns else {
            return Some(now_ns);
        };
        if now_ns < last {
            return Some(now_ns);
        }
        let earliest = last.saturating_add(interval);
        if now_ns >= earliest {
            Some(now_ns)
        } else {
            Some(earliest)
        }
    }

    /// Records the nanosecond timestamp of a completed frame presentation.
    pub const fn record_present_ns(&mut self, now_ns: u64) {
        self.last_present_ns = Some(now_ns);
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
    fn interactive_native_in_range_hz_vectors_and_zero_fallback() {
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

    #[test]
    fn interactive_native_ns_helpers_and_clock_regression_guard() {
        let mut pacer = FramePacer::new(PacingMode::InteractiveNative {
            refresh_mhz: 480_000,
        });
        assert_eq!(pacer.interval_ns(), Some(2_083_333));
        pacer.record_present_ns(10_000_000);
        assert_eq!(pacer.next_deadline_ns(11_000_000, true), Some(12_083_333));
        // Clock regression returns immediately instead of stalling.
        assert_eq!(pacer.next_deadline_ns(500, true), Some(500));
        assert_eq!(pacer.next_deadline_ns(500, false), None);

        let clamped_hi = FramePacer::new(PacingMode::InteractiveNative {
            refresh_mhz: 2_000_000,
        });
        assert_eq!(clamped_hi.interval_ns(), Some(1_000_000));
        let dormant = FramePacer::new(PacingMode::Dormant0Hz);
        assert_eq!(dormant.interval_ns(), None);
        assert_eq!(dormant.next_deadline_ns(100, true), None);
    }

    #[test]
    fn interactive_native_us_path_clamps_like_ns_path() {
        // Out-of-range millihertz clamp to `1..=1_000 Hz` on both unit paths.
        let cases = [
            (1, 1_000_000),
            (999, 1_000_000),
            (2_000_000, 1_000),
            (u32::MAX, 1_000),
        ];
        for (mhz, expected_us) in cases {
            let pacer = FramePacer::new(PacingMode::InteractiveNative { refresh_mhz: mhz });
            assert_eq!(pacer.interval_us(), Some(expected_us), "mhz={mhz}");
            assert_eq!(pacer.interval_ns(), Some(expected_us * 1_000), "mhz={mhz}");
        }
    }

    #[test]
    fn interval_us_agrees_with_interval_ns_for_every_mode() {
        let modes = [
            PacingMode::Interactive120Hz,
            PacingMode::InteractiveNative { refresh_mhz: 0 },
            PacingMode::InteractiveNative { refresh_mhz: 1 },
            PacingMode::InteractiveNative {
                refresh_mhz: 540_000,
            },
            PacingMode::InteractiveNative {
                refresh_mhz: 2_000_000,
            },
            PacingMode::Stream15Hz,
            PacingMode::TvWallboard2Hz,
            PacingMode::Dormant0Hz,
        ];
        for mode in modes {
            let pacer = FramePacer::new(mode);
            let us = pacer.interval_us();
            let ns = pacer.interval_ns();
            assert_eq!(us.is_none(), mode == PacingMode::Dormant0Hz, "{mode:?}");
            assert_eq!(ns.is_none(), mode == PacingMode::Dormant0Hz, "{mode:?}");
            if let (Some(us), Some(ns)) = (us, ns) {
                // The microsecond path floors `ns / 1_000`, so the gap stays below `1_000 ns`.
                assert!(
                    us.saturating_mul(1_000).abs_diff(ns) < 1_000,
                    "{mode:?}: {us} us versus {ns} ns"
                );
            }
        }
    }
}
