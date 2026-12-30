//! VRAM headroom classification and clamping.

use super::{
    CRITICAL_VRAM_FREE_BYTES, CRITICAL_VRAM_USAGE_BPS, ELEVATED_VRAM_FREE_BYTES,
    ELEVATED_VRAM_USAGE_BPS, EffectiveBackdropPresentation, FidelityClampMask,
    FidelityControlState, FidelityProfile,
};

/// Three-level VRAM pressure classification shared across `pn-core`, `pn-ffi`, and Wave 3 `.sn`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VramPressureLevel {
    #[default]
    None = 0,
    Elevated = 1,
    Critical = 2,
}

impl VramPressureLevel {
    /// Returns the ABI integer encoding (`0 = None`, `1 = Elevated`, `2 = Critical`).
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Decodes an ABI integer fail-closed (`0 => None`, `1 => Elevated`, `_ => Critical`).
    #[must_use]
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Elevated,
            _ => Self::Critical,
        }
    }
}

/// Classifies VRAM headroom using exact `CRITICAL_VRAM_*` and `ELEVATED_VRAM_*` thresholds.
///
/// Missing budget (`None` or `0`) or missing usage (`None`) returns [`VramPressureLevel::None`].
#[must_use]
pub const fn classify_vram_pressure(
    budget_bytes: Option<u64>,
    usage_bytes: Option<u64>,
) -> VramPressureLevel {
    let budget = match budget_bytes {
        Some(b) if b > 0 => b,
        _ => return VramPressureLevel::None,
    };
    let usage = match usage_bytes {
        Some(u) => u,
        None => return VramPressureLevel::None,
    };
    let free = budget.saturating_sub(usage);
    let clamped_usage = if usage < budget { usage } else { budget };
    let used_bps = ((clamped_usage as u128 * 10_000) / (budget as u128)) as u16;
    if free < CRITICAL_VRAM_FREE_BYTES || used_bps >= CRITICAL_VRAM_USAGE_BPS {
        VramPressureLevel::Critical
    } else if free < ELEVATED_VRAM_FREE_BYTES || used_bps >= ELEVATED_VRAM_USAGE_BPS {
        VramPressureLevel::Elevated
    } else {
        VramPressureLevel::None
    }
}

pub(super) fn vram_pressure_cap(
    budget_bytes: Option<u64>,
    usage_bytes: Option<u64>,
) -> Option<(FidelityProfile, bool)> {
    match classify_vram_pressure(budget_bytes, usage_bytes) {
        VramPressureLevel::Critical => Some((FidelityProfile::Flat, true)),
        VramPressureLevel::Elevated => Some((FidelityProfile::Balanced, false)),
        VramPressureLevel::None => None,
    }
}

/// Applies additive VRAM headroom clamping onto an evaluated [`FidelityControlState`].
#[must_use]
pub const fn apply_vram_pressure_to_control_state(
    mut state: FidelityControlState,
    budget_bytes: Option<u64>,
    usage_bytes: Option<u64>,
) -> FidelityControlState {
    match classify_vram_pressure(budget_bytes, usage_bytes) {
        VramPressureLevel::None => state,
        VramPressureLevel::Elevated => {
            state.clamp_mask = FidelityClampMask::from_bits(
                state.clamp_mask.bits() | FidelityClampMask::VRAM_PRESSURE.bits(),
            );
            if (FidelityProfile::Balanced as u8) < (state.effective as u8) {
                state.effective = FidelityProfile::Balanced;
            }
            state
        }
        VramPressureLevel::Critical => {
            state.clamp_mask = FidelityClampMask::from_bits(
                state.clamp_mask.bits() | FidelityClampMask::VRAM_PRESSURE.bits(),
            );
            if (FidelityProfile::Flat as u8) < (state.effective as u8) {
                state.effective = FidelityProfile::Flat;
            }
            state.backdrop = EffectiveBackdropPresentation::OpaqueOccluded;
            state
        }
    }
}
