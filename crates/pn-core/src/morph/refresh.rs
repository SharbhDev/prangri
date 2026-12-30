//! Bounded display refresh rate in millihertz.

/// Display refresh rate encoded in millihertz (`[1_000..=1_000_000]`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefreshRate(u32);

impl RefreshRate {
    /// Minimum supported refresh rate (`1 Hz`).
    pub const MIN_MHZ: u32 = 1_000;

    /// Maximum supported refresh rate (`1,000 Hz`).
    pub const MAX_MHZ: u32 = 1_000_000;

    /// Default refresh rate when host reports `0 mHz` (`60 Hz`).
    pub const DEFAULT_MHZ: u32 = 60_000;

    /// Refresh rate threshold above which `FidelityBackdropMode::Auto` latches `Opaque` (`144 Hz`).
    pub const HIGH_RATE_BACKDROP_THRESHOLD_MHZ: u32 = 144_000;

    /// Constructs a bounded refresh rate in millihertz (`0` maps to `60_000 mHz`).
    #[must_use]
    pub const fn from_millihertz(mhz: u32) -> Self {
        if mhz == 0 {
            Self(Self::DEFAULT_MHZ)
        } else if mhz < Self::MIN_MHZ {
            Self(Self::MIN_MHZ)
        } else if mhz > Self::MAX_MHZ {
            Self(Self::MAX_MHZ)
        } else {
            Self(mhz)
        }
    }

    /// Constructs a bounded refresh rate from whole Hertz (`0` maps to `60 Hz`).
    #[must_use]
    pub const fn from_hz(hz: u32) -> Self {
        Self::from_millihertz(hz.saturating_mul(1_000))
    }

    /// Returns the clamped refresh rate in millihertz.
    #[must_use]
    pub const fn millihertz(self) -> u32 {
        self.0
    }

    /// Computes exact integer frame interval in nanoseconds (`1e12 / millihertz`).
    #[must_use]
    pub const fn interval_ns(self) -> u64 {
        let divisor = if self.0 < Self::MIN_MHZ {
            Self::DEFAULT_MHZ as u64
        } else {
            self.0 as u64
        };
        1_000_000_000_000u64 / divisor
    }

    /// Computes integer frame interval in microseconds (`interval_ns / 1_000`).
    #[must_use]
    pub const fn interval_us(self) -> u64 {
        self.interval_ns() / 1_000
    }

    /// Reports whether this rate exceeds `144 Hz` (direct-to-display opaque threshold).
    #[must_use]
    pub const fn is_high_rate_opaque(self) -> bool {
        self.0 > Self::HIGH_RATE_BACKDROP_THRESHOLD_MHZ
    }
}

impl Default for RefreshRate {
    fn default() -> Self {
        Self(Self::DEFAULT_MHZ)
    }
}
