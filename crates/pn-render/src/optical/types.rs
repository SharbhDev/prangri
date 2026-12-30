//! Errors, skip reasons, pass outcomes, and counters of the optical blur pipeline.

use core::fmt;

use pn_core::{FidelityProfile, Rect, ShaderPassId};

#[cfg(doc)]
use super::{MAX_OPTICAL_SCRATCH_BYTES, OpticalBlurPipeline};

/// Fail-closed error returned by the Phase-B optical blur pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalPipelineError {
    /// Static WGSL contract rejected shader source.
    InvalidWgsl,
    /// Transient quarter-res scratch allocation exceeded [`MAX_OPTICAL_SCRATCH_BYTES`].
    ScratchBudgetExceeded { requested: u64, max: u64 },
    /// GPU shader compilation failed.
    ShaderCompileFault,
    /// GPU execution or presentation fault occurred during the pass.
    DeviceExecutionFault,
}

impl fmt::Display for OpticalPipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWgsl => f.write_str("optical blur WGSL failed static contract check"),
            Self::ScratchBudgetExceeded { requested, max } => {
                write!(
                    f,
                    "optical blur scratch budget exceeded ({requested} > {max} bytes)"
                )
            }
            Self::ShaderCompileFault => f.write_str("optical blur shader compilation failed"),
            Self::DeviceExecutionFault => f.write_str("optical blur GPU execution fault"),
        }
    }
}

impl core::error::Error for OpticalPipelineError {}

/// Explicit reason a modal blur pass was skipped with zero scratch allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalSkipReason {
    /// Display list is inside a one-way `SealedSafety` region.
    SealedSafety,
    /// Phase-B optical shader execution is disabled (or VRAM-yielded).
    PhaseBDisabled,
    /// Active fidelity profile is below `F5 Optical`.
    ProfileBelowOptical,
    /// Effect mix is not `100%` (`EFFECT_MIX_FULL_BPS`).
    EffectMixNotFull,
    /// Backdrop APCA contrast is below `MIN_MODAL_BLUR_APCA_LC` (`75`).
    ApcaBelowFloor { lc: u8, min_lc: u8 },
    /// One-strike `ShaderFaultBreaker` is tripped.
    BreakerTripped,
    /// Clipped modal scissor rectangle has zero area.
    EmptyScissor,
}

/// Deterministic outcome of attempting one Phase-B Dual Kawase modal blur pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalPassOutcome {
    /// Blur and opaque scrim composite executed strictly inside `scissor`.
    Executed {
        pass: ShaderPassId,
        scissor: Rect,
        half_dims: (u32, u32),
        quarter_dims: (u32, u32),
        scratch_bytes: u64,
        pixels_composited: u64,
    },
    /// Pass was skipped before allocation or surface mutation.
    Skipped(OpticalSkipReason),
    /// Fault tripped the one-strike breaker, purged scratch targets, and fell back to `F4`.
    FaultFallback {
        error: OpticalPipelineError,
        fallback_profile: FidelityProfile,
        reclaimed_bytes: u64,
    },
}

/// Telemetry counters recorded by [`OpticalBlurPipeline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalPipelineStats {
    pub passes_executed: u64,
    pub passes_skipped_sealed_safety: u64,
    pub passes_skipped_policy: u64,
    pub passes_skipped_apca: u64,
    pub passes_skipped_breaker: u64,
    pub faults_recorded: u32,
    pub dormant_purges: u32,
    pub vram_yield_purges: u32,
    pub bytes_reclaimed_total: u64,
}
