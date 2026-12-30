//! Basis points and the static APCA scrim table.

use super::{SCRIM_OPAQUE_SNAP_THRESHOLD_BPS, THEME_COUNT};

/// Static APCA-W3 verified minimum scrim opacity in basis points (`0..=10_000`).
///
/// Order matches `pn_sbc::ALL_THEMES`:
/// `0 SharbhDark`, `1 SharbhLight`, `2 PatraDark`, `3 PatraLight`,
/// `4 SandhyaDark`, `5 SandhyaLight`, `6 ShunyaDark`, `7 ShunyaLight`,
/// `8 SutraDark`, `9 SutraLight`, `10 AranyaDark`, `11 AranyaLight`,
/// `12 NalandaDark`, `13 NalandaLight`, `14 YantraDark`, `15 YantraLight`,
/// `16 ShulniDark`, `17 ShulniLight`, `18 PrangriDark`, `19 PrangriLight`,
/// `20 MandrhDark`, `21 MandrhLight`, `22 HcDark`, `23 HcLight`.
///
/// Verified by `crates/pn-render/tests/fidelity_scrim_oracle.rs` against both `#000000`
/// and `#FFFFFF` backdrops in both linear light and `8`-bit sRGB blending.
pub const THEME_SCRIM_MIN_BPS: [u16; THEME_COUNT] = [
    8_340, 8_600, 8_790, 8_740, 8_850, 8_810, 10_000, 8_490, 8_880, 8_730, 8_750, 8_730, 8_350,
    8_250, 8_710, 8_780, 8_840, 8_860, 8_730, 8_750, 8_350, 8_960, 10_000, 10_000,
];

/// Opacity or ratio in basis points (`0..=10_000`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bps(u16);

impl Bps {
    /// Maximum basis-point value (`100.00%`).
    pub const MAX: u16 = 10_000;

    /// Fully opaque basis-point constant.
    pub const OPAQUE: Self = Self(Self::MAX);

    /// Zero basis-point constant.
    pub const ZERO: Self = Self(0);

    /// Constructs a clamped basis-point value in `[0..=10_000]`.
    #[must_use]
    pub const fn new(raw: u16) -> Self {
        if raw > Self::MAX {
            Self(Self::MAX)
        } else {
            Self(raw)
        }
    }

    /// Returns the raw basis-point value (`0..=10_000`).
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }

    /// Reports whether the value represents full opacity (`10_000 bps`).
    #[must_use]
    pub const fn is_opaque(self) -> bool {
        self.0 == Self::MAX
    }
}

/// Returns the static APCA-verified scrim opacity for `theme_index` (`0..24`).
///
/// Out-of-range indices fail closed to [`Bps::OPAQUE`].
#[must_use]
pub const fn theme_scrim_min_bps(theme_index: u8) -> Bps {
    let idx = theme_index as usize;
    if idx >= THEME_COUNT {
        Bps::OPAQUE
    } else {
        let raw = THEME_SCRIM_MIN_BPS[idx];
        if raw >= SCRIM_OPAQUE_SNAP_THRESHOLD_BPS {
            Bps::OPAQUE
        } else {
            Bps::new(raw)
        }
    }
}
