//! Pure-data, domain-free adaptive fidelity policy engine (`ADR-0009`, `ADR-0011`).
//!
//! Zero external dependencies, `#![forbid(unsafe_code)]`, zero heap-allocated ring buffers
//! or per-frame allocations, and deterministic fixed-point integer arithmetic (`u16` basis points
//! and microsecond durations) matching all 20 canonical YAML golden vectors and all 30
//! curated `FidelityPolicyKernel` conformance vectors.

mod engine;
mod golden;
mod histogram;
mod host;
mod intent;
mod kernel;
mod kernel_types;
mod limits;
mod profile;
mod refresh;
mod scrim;
mod shader;
mod vram;

pub use engine::MorphPolicyEngine;
pub use golden::{canonical_golden_vectors_yaml, format_golden_vectors_yaml};
pub use histogram::TumblingHistogram;
pub use host::{
    BackdropMode, DisplayColorSpace, ExternalPressureEvent, GpuAdapterKind, HostCapabilitySnapshot,
    PowerSource, ProbeHealth, ProbeHealthMap, RemoteKind, ThermalLevel, YieldSignal,
};
#[allow(deprecated)]
pub use intent::uncapped_interval_us;
pub use intent::{
    ClampReason, EffectIntent, MorphSliderState, MorphTransitionRecord, resolve_backdrop_vibrancy,
    target_budget_us,
};
pub use kernel::{FidelityPolicyKernel, latch_backdrop_cap};
pub use kernel_types::{
    EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode, FidelityClampMask,
    FidelityControlState, FidelityEffectIntent, FidelityHostSnapshot, FidelityMode,
    FidelityPowerSource, FidelityPressureEvent, FidelityProbeHealth, FidelityProbeHealthMap,
    FidelityRemoteKind, FidelityShaderPass, FidelityStartupVerdict, FidelityThermalLevel,
    FidelityTransitionRecord, HostPolicyCeiling, LatchedBackdropCap,
};
pub use limits::*;
pub use profile::{
    FidelityProfile, FidelityTier, SurfaceFidelityBounds, TierCapabilities, TierRange,
    tier_capabilities,
};
pub use refresh::RefreshRate;
pub use scrim::{Bps, THEME_SCRIM_MIN_BPS, theme_scrim_min_bps};
pub use shader::{
    OffscreenTargetBudget, ShaderFaultBreaker, ShaderPassId, VrrTearingMode,
    evaluate_phase_b_shader_pass, resolve_vrr_tearing_mode,
};
pub use vram::{VramPressureLevel, apply_vram_pressure_to_control_state, classify_vram_pressure};

#[cfg(test)]
mod fidelity_kernel_tests;
