//! Phase-B `F5 Optical` Dual Kawase quarter-resolution modal blur pipeline.
//!
//! Enforces strict static WGSL contracts, `16 MiB` transient scratch caps,
//! opaque root surfaces (`alpha = 255`), `SealedSafety` exclusion,
//! one-strike [`ShaderFaultBreaker`] fallback, and `Dormant0Hz` VRAM purge.

#[cfg(doc)]
use pn_core::ShaderFaultBreaker;

mod graph;
mod kernel;
mod pipeline;
mod scratch;
mod types;
mod wgsl;

pub use graph::{
    DEFAULT_IDLE_RETENTION_FRAMES, DIRECT_SCANOUT_BLUR_MAX_HZ, MAX_OFFSCREEN_HANDLES,
    MAX_OFFSCREEN_POOL_BYTES, OffscreenHandle, OffscreenPool, OffscreenPoolError, RenderGraphPlan,
    RenderPassId, RenderPassSpec, VramAccounting,
};
pub use pipeline::OpticalBlurPipeline;
pub use scratch::{
    MAX_OPTICAL_SCRATCH_BYTES, OpticalScratchTargets, QuarterResFootprint,
    compute_quarter_res_footprint,
};
pub use types::{
    OpticalPassOutcome, OpticalPipelineError, OpticalPipelineStats, OpticalSkipReason,
};
pub use wgsl::{
    MAX_OPTICAL_WGSL_BYTES, OPTICAL_DOWNSAMPLE_WGSL, OPTICAL_UPSAMPLE_WGSL,
    validate_optical_wgsl_contract,
};

#[cfg(test)]
mod tests;
