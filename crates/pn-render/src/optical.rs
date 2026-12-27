//! Phase-B `F5 Optical` Dual Kawase quarter-resolution modal blur pipeline.
//!
//! Enforces strict static WGSL contracts, `16 MiB` transient scratch caps,
//! opaque root surfaces (`alpha = 255`), `SealedSafety` exclusion,
//! one-strike [`ShaderFaultBreaker`] fallback, and `Dormant0Hz` VRAM purge.

use core::fmt;

use pn_core::{
    EFFECT_MIX_FULL_BPS, EffectIntent, FidelityClampMask, FidelityProfile, MIN_MODAL_BLUR_APCA_LC,
    OffscreenTargetBudget, Rect, ShaderFaultBreaker, ShaderPassId, evaluate_phase_b_shader_pass,
};

use crate::pacer::PacingMode;
use crate::surface::RgbaSurface;

/// Maximum byte length allowed for each static optical blur WGSL shader (`4 KiB`).
pub const MAX_OPTICAL_WGSL_BYTES: usize = 4 * 1024;

/// Maximum transient GPU/CPU scratch budget allocated for quarter-res modal blur (`16 MiB`).
pub const MAX_OPTICAL_SCRATCH_BYTES: u64 = 16 * 1024 * 1024;

/// Static audited Dual Kawase 5-tap downsample WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_DOWNSAMPLE_WGSL: &str = r#"
struct Params {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: Params;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let half_px = params.texel_size * (0.5 * params.offset);
    let c = textureSample(src_tex, src_sampler, clamp_uv(in.uv)) * 4.0;
    let tl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, -half_px.y)));
    let tr = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, -half_px.y)));
    let bl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, half_px.y)));
    let br = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, half_px.y)));
    return (c + tl + tr + bl + br) * (1.0 / 8.0);
}
"#;

/// Static audited Dual Kawase 8-tap upsample + scrim composite WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_UPSAMPLE_WGSL: &str = r#"
struct UpsampleParams {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    scrim_rgba: vec4<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: UpsampleParams;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let h = params.texel_size * (0.5 * params.offset);
    let s1 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x * 2.0, 0.0)));
    let s2 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, h.y))) * 2.0;
    let s3 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, h.y * 2.0)));
    let s4 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, h.y))) * 2.0;
    let s5 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x * 2.0, 0.0)));
    let s6 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, -h.y))) * 2.0;
    let s7 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, -h.y * 2.0)));
    let s8 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, -h.y))) * 2.0;
    let blurred = (s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8) * (1.0 / 12.0);
    let out_rgb = mix(blurred.rgb, params.scrim_rgba.rgb, params.scrim_rgba.a);
    return vec4<f32>(out_rgb, 1.0);
}
"#;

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

fn contains_wgsl_attribute(src: &str, name: &str) -> bool {
    let mut rest = src;
    while let Some(pos) = rest.find('@') {
        let after = rest[pos + 1..].trim_start_matches(|c: char| c.is_ascii_whitespace());
        if let Some(tail) = after.strip_prefix(name) {
            let boundary_ok = tail
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
            if boundary_ok {
                return true;
            }
        }
        rest = &rest[pos + 1..];
    }
    false
}

fn contains_wgsl_keyword(src: &str, kw: &str) -> bool {
    let bytes = src.as_bytes();
    let kw_bytes = kw.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = src[offset..].find(kw) {
        let start = offset + rel;
        let end = start + kw_bytes.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok =
            end == bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn strip_wgsl_comments(src: &str) -> Result<String, OpticalPipelineError> {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;

    while i < bytes.len() {
        if block_depth == 0 {
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
                out.push(' ');
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                out.push(' ');
                block_depth = 1;
                i += 2;
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            block_depth = block_depth.saturating_add(1);
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            block_depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }

    if block_depth != 0 {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    Ok(out)
}

/// Validates a static optical blur WGSL shader against size, control-byte, `@compute`, and loop bans.
pub fn validate_optical_wgsl_contract(src: &str) -> Result<(), OpticalPipelineError> {
    if src.is_empty() || src.len() > MAX_OPTICAL_WGSL_BYTES || !src.is_ascii() {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    if src
        .chars()
        .any(|c| c.is_ascii_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    let stripped = strip_wgsl_comments(src)?;
    if !contains_wgsl_attribute(&stripped, "vertex")
        || !contains_wgsl_attribute(&stripped, "fragment")
        || contains_wgsl_attribute(src, "compute")
        || contains_wgsl_attribute(&stripped, "compute")
    {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    for kw in ["for", "while", "loop"] {
        if contains_wgsl_keyword(src, kw) || contains_wgsl_keyword(&stripped, kw) {
            return Err(OpticalPipelineError::InvalidWgsl);
        }
    }
    Ok(())
}

/// Half-res and quarter-res dimensions plus total `RGBA8` scratch byte footprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuarterResFootprint {
    pub half_dims: (u32, u32),
    pub quarter_dims: (u32, u32),
    pub total_bytes: u64,
}

/// Computes half-res and quarter-res dimensions and checked `RGBA8` scratch byte footprint.
pub fn compute_quarter_res_footprint(
    scissor: Rect,
) -> Result<QuarterResFootprint, OpticalPipelineError> {
    if scissor.width == 0 || scissor.height == 0 {
        return Ok(QuarterResFootprint {
            half_dims: (0, 0),
            quarter_dims: (0, 0),
            total_bytes: 0,
        });
    }
    let half_w = scissor.width.div_ceil(2).max(1);
    let half_h = scissor.height.div_ceil(2).max(1);
    let quarter_w = half_w.div_ceil(2).max(1);
    let quarter_h = half_h.div_ceil(2).max(1);
    let half_bytes = u64::from(half_w)
        .checked_mul(u64::from(half_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        })?;
    let quarter_bytes = u64::from(quarter_w)
        .checked_mul(u64::from(quarter_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        })?;
    let total_bytes = half_bytes.checked_add(quarter_bytes).ok_or(
        OpticalPipelineError::ScratchBudgetExceeded {
            requested: u64::MAX,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        },
    )?;
    if total_bytes > MAX_OPTICAL_SCRATCH_BYTES {
        return Err(OpticalPipelineError::ScratchBudgetExceeded {
            requested: total_bytes,
            max: MAX_OPTICAL_SCRATCH_BYTES,
        });
    }
    Ok(QuarterResFootprint {
        half_dims: (half_w, half_h),
        quarter_dims: (quarter_w, quarter_h),
        total_bytes,
    })
}

/// Transient quarter-res `RGBA8` scratch pool reclaimed on faults, VRAM yields, and `Dormant0Hz`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalScratchTargets {
    half_res: Vec<u8>,
    half_dims: (u32, u32),
    quarter_res: Vec<u8>,
    quarter_dims: (u32, u32),
}

impl OpticalScratchTargets {
    /// Creates an empty scratch pool with zero allocated bytes.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            half_res: Vec::new(),
            half_dims: (0, 0),
            quarter_res: Vec::new(),
            quarter_dims: (0, 0),
        }
    }

    /// Returns total live heap capacity in bytes across half- and quarter-res buffers.
    #[must_use]
    pub const fn allocated_capacity_bytes(&self) -> usize {
        self.half_res
            .capacity()
            .saturating_add(self.quarter_res.capacity())
    }

    /// Allocates or reuses scratch buffers for `scissor` under [`MAX_OPTICAL_SCRATCH_BYTES`].
    pub fn ensure_for_scissor(
        &mut self,
        scissor: Rect,
        budget: &mut OffscreenTargetBudget,
    ) -> Result<QuarterResFootprint, OpticalPipelineError> {
        let footprint = compute_quarter_res_footprint(scissor)?;
        if footprint.total_bytes == 0 {
            let _ = self.purge(budget);
            return Ok(footprint);
        }
        let (half_w, half_h) = footprint.half_dims;
        let (quarter_w, quarter_h) = footprint.quarter_dims;
        let total_bytes = footprint.total_bytes;
        let half_len = (half_w as usize)
            .checked_mul(half_h as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
                requested: u64::MAX,
                max: MAX_OPTICAL_SCRATCH_BYTES,
            })?;
        let quarter_len = (quarter_w as usize)
            .checked_mul(quarter_h as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(OpticalPipelineError::ScratchBudgetExceeded {
                requested: u64::MAX,
                max: MAX_OPTICAL_SCRATCH_BYTES,
            })?;

        let prev_half_len = self.half_res.len();
        let prev_quarter_len = self.quarter_res.len();
        let resized = prev_half_len != half_len || prev_quarter_len != quarter_len;
        if resized {
            self.half_res.resize(half_len, 0);
            if half_len < prev_half_len {
                self.half_res.shrink_to_fit();
            }
            self.quarter_res.resize(quarter_len, 0);
            if quarter_len < prev_quarter_len {
                self.quarter_res.shrink_to_fit();
            }
        }
        self.half_dims = (half_w, half_h);
        self.quarter_dims = (quarter_w, quarter_h);

        if resized || budget.allocated_bytes() != total_bytes {
            let _ = budget.reclaim_all();
            budget.allocate(total_bytes);
        }

        Ok(footprint)
    }

    /// Releases physical scratch buffers and returns reclaimed budget bytes.
    pub fn purge(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        budget.reclaim_all()
    }

    /// Purges transient scratch buffers on `Dormant0Hz` entry.
    pub fn on_dormant_0hz(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        budget.on_dormant_0hz()
    }
}

/// Phase-B `F5 Optical` Dual Kawase modal blur controller owned by [`crate::SoftwareCompositor`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalBlurPipeline {
    phase_b_enabled: bool,
    breaker: ShaderFaultBreaker,
    budget: OffscreenTargetBudget,
    targets: OpticalScratchTargets,
    vram_yield_active: bool,
    wgsl_verified: bool,
    stats: OpticalPipelineStats,
}

impl OpticalBlurPipeline {
    /// Creates a disabled Phase-B pipeline with zero allocated scratch memory.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            phase_b_enabled: false,
            breaker: ShaderFaultBreaker::new(),
            budget: OffscreenTargetBudget::new(),
            targets: OpticalScratchTargets::new(),
            vram_yield_active: false,
            wgsl_verified: false,
            stats: OpticalPipelineStats {
                passes_executed: 0,
                passes_skipped_sealed_safety: 0,
                passes_skipped_policy: 0,
                passes_skipped_apca: 0,
                passes_skipped_breaker: 0,
                faults_recorded: 0,
                dormant_purges: 0,
                vram_yield_purges: 0,
                bytes_reclaimed_total: 0,
            },
        }
    }

    /// Enables or disables Phase-B optical shader execution.
    pub fn set_phase_b_enabled(&mut self, enabled: bool) {
        self.phase_b_enabled = enabled;
        if !enabled {
            let reclaimed = self.targets.purge(&mut self.budget);
            self.stats.bytes_reclaimed_total =
                self.stats.bytes_reclaimed_total.saturating_add(reclaimed);
        }
    }

    /// Reports whether Phase-B optical shader execution is enabled.
    #[must_use]
    pub const fn is_phase_b_enabled(&self) -> bool {
        self.phase_b_enabled
    }

    /// Borrows the one-strike [`ShaderFaultBreaker`].
    #[must_use]
    pub const fn breaker(&self) -> &ShaderFaultBreaker {
        &self.breaker
    }

    /// Borrows the reclaimable [`OffscreenTargetBudget`] tracker.
    #[must_use]
    pub const fn budget(&self) -> &OffscreenTargetBudget {
        &self.budget
    }

    /// Returns cumulative optical pipeline counters.
    #[must_use]
    pub const fn stats(&self) -> OpticalPipelineStats {
        self.stats
    }

    /// Returns live physical heap capacity of transient scratch targets.
    #[must_use]
    pub const fn scratch_capacity_bytes(&self) -> usize {
        self.targets.allocated_capacity_bytes()
    }

    /// Returns active Phase-B clamp mask bits (`SHADER_BREAKER`, `VRAM_PRESSURE`).
    #[must_use]
    pub fn effective_clamp_mask(&self) -> FidelityClampMask {
        let mut mask = FidelityClampMask::NONE;
        if self.breaker.is_tripped() {
            mask.insert(FidelityClampMask::SHADER_BREAKER);
        }
        if self.vram_yield_active {
            mask.insert(FidelityClampMask::VRAM_PRESSURE);
        }
        mask
    }

    /// Records a GPU/shader fault, trips the one-strike breaker, and purges scratch memory.
    pub fn record_shader_fault(
        &mut self,
        error: OpticalPipelineError,
        now_ms: u64,
    ) -> OpticalPassOutcome {
        self.breaker
            .record_fault(ShaderPassId::DualKawaseModalBlurQuarterRes, now_ms);
        let reclaimed_bytes = self.targets.purge(&mut self.budget);
        self.stats.faults_recorded = self.stats.faults_recorded.saturating_add(1);
        self.stats.bytes_reclaimed_total = self
            .stats
            .bytes_reclaimed_total
            .saturating_add(reclaimed_bytes);
        OpticalPassOutcome::FaultFallback {
            error,
            fallback_profile: FidelityProfile::Layered,
            reclaimed_bytes,
        }
    }

    /// Resets the one-strike breaker and clears any active VRAM yield latch.
    pub fn reset_breaker(&mut self) {
        self.breaker.reset();
        self.vram_yield_active = false;
    }

    /// Purges transient scratch targets when the frame pacer enters [`PacingMode::Dormant0Hz`].
    pub fn on_pacing_mode_change(&mut self, mode: PacingMode) -> u64 {
        if mode != PacingMode::Dormant0Hz {
            return 0;
        }
        let freed = self.targets.on_dormant_0hz(&mut self.budget);
        self.stats.dormant_purges = self.stats.dormant_purges.saturating_add(1);
        self.stats.bytes_reclaimed_total = self.stats.bytes_reclaimed_total.saturating_add(freed);
        freed
    }

    /// Latches VRAM pressure yield and immediately purges transient scratch buffers.
    pub fn on_vram_pressure_yield(&mut self) -> u64 {
        self.vram_yield_active = true;
        let freed = self.targets.purge(&mut self.budget);
        self.stats.vram_yield_purges = self.stats.vram_yield_purges.saturating_add(1);
        self.stats.bytes_reclaimed_total = self.stats.bytes_reclaimed_total.saturating_add(freed);
        freed
    }

    /// Clears the VRAM pressure yield latch after memory headroom recovers.
    pub const fn clear_vram_pressure_yield(&mut self) {
        self.vram_yield_active = false;
    }

    /// Executes a scissor-clipped 2-level Dual Kawase modal blur and opaque scrim pass.
    #[allow(clippy::too_many_arguments)]
    pub fn execute_modal_blur_pass(
        &mut self,
        surface: &mut RgbaSurface,
        intent: &EffectIntent,
        modal_rect: Rect,
        theme_scrim_argb: u32,
        backdrop_apca_lc: u8,
        sealed_safety_active: bool,
        now_ms: u64,
    ) -> OpticalPassOutcome {
        if sealed_safety_active {
            self.stats.passes_skipped_sealed_safety =
                self.stats.passes_skipped_sealed_safety.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::SealedSafety);
        }
        if self.breaker.is_tripped() {
            self.stats.passes_skipped_breaker = self.stats.passes_skipped_breaker.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::BreakerTripped);
        }
        if !self.phase_b_enabled || self.vram_yield_active {
            self.stats.passes_skipped_policy = self.stats.passes_skipped_policy.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::PhaseBDisabled);
        }
        if intent.profile != FidelityProfile::Optical {
            self.stats.passes_skipped_policy = self.stats.passes_skipped_policy.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::ProfileBelowOptical);
        }
        if intent.effect_mix_bps != EFFECT_MIX_FULL_BPS {
            self.stats.passes_skipped_policy = self.stats.passes_skipped_policy.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::EffectMixNotFull);
        }
        if backdrop_apca_lc < MIN_MODAL_BLUR_APCA_LC {
            self.stats.passes_skipped_apca = self.stats.passes_skipped_apca.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::ApcaBelowFloor {
                lc: backdrop_apca_lc,
                min_lc: MIN_MODAL_BLUR_APCA_LC,
            });
        }
        let pass = evaluate_phase_b_shader_pass(
            intent,
            self.phase_b_enabled && !self.vram_yield_active,
            backdrop_apca_lc,
            &self.breaker,
        );
        if pass != ShaderPassId::DualKawaseModalBlurQuarterRes {
            self.stats.passes_skipped_policy = self.stats.passes_skipped_policy.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::PhaseBDisabled);
        }

        let Some(scissor) = clip_rect_to_surface(modal_rect, surface.width(), surface.height())
        else {
            self.stats.passes_skipped_policy = self.stats.passes_skipped_policy.saturating_add(1);
            return OpticalPassOutcome::Skipped(OpticalSkipReason::EmptyScissor);
        };

        if !self.wgsl_verified {
            if let Err(err) = validate_optical_wgsl_contract(OPTICAL_DOWNSAMPLE_WGSL)
                .and_then(|()| validate_optical_wgsl_contract(OPTICAL_UPSAMPLE_WGSL))
            {
                return self.record_shader_fault(err, now_ms);
            }
            self.wgsl_verified = true;
        }

        let footprint = match self.targets.ensure_for_scissor(scissor, &mut self.budget) {
            Ok(fp) => fp,
            Err(err) => return self.record_shader_fault(err, now_ms),
        };
        let half_dims = footprint.half_dims;
        let quarter_dims = footprint.quarter_dims;
        let scratch_bytes = footprint.total_bytes;

        let surf_w = surface.width();
        let surf_h = surface.height();
        let pixels_composited = run_dual_kawase_rgba8(
            surface.pixels_mut(),
            surf_w,
            surf_h,
            scissor,
            &mut self.targets.half_res,
            half_dims,
            &mut self.targets.quarter_res,
            quarter_dims,
            theme_scrim_argb,
        );

        self.stats.passes_executed = self.stats.passes_executed.saturating_add(1);
        OpticalPassOutcome::Executed {
            pass,
            scissor,
            half_dims,
            quarter_dims,
            scratch_bytes,
            pixels_composited,
        }
    }
}

fn clip_rect_to_surface(rect: Rect, width: u32, height: u32) -> Option<Rect> {
    if rect.width == 0 || rect.height == 0 || width == 0 || height == 0 {
        return None;
    }
    let x0 = i64::from(rect.x).max(0);
    let y0 = i64::from(rect.y).max(0);
    let x1 = (i64::from(rect.x) + i64::from(rect.width)).min(i64::from(width));
    let y1 = (i64::from(rect.y) + i64::from(rect.height)).min(i64::from(height));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Rect::new(
        x0 as i32,
        y0 as i32,
        (x1 - x0) as u32,
        (y1 - y0) as u32,
    ))
}

#[inline]
fn sample_rgb(buf: &[u8], w: u32, h: u32, x: i32, y: i32) -> [u32; 3] {
    let cx = x.clamp(0, w.saturating_sub(1) as i32) as usize;
    let cy = y.clamp(0, h.saturating_sub(1) as i32) as usize;
    let idx = (cy * (w as usize) + cx) * 4;
    if idx + 2 >= buf.len() {
        return [0, 0, 0];
    }
    [
        u32::from(buf[idx]),
        u32::from(buf[idx + 1]),
        u32::from(buf[idx + 2]),
    ]
}

#[inline]
fn sample_surface_scissor_rgb(
    surface: &[u8],
    surf_w: u32,
    scissor: Rect,
    local_x: i32,
    local_y: i32,
) -> [u32; 3] {
    let lx = local_x.clamp(0, scissor.width.saturating_sub(1) as i32);
    let ly = local_y.clamp(0, scissor.height.saturating_sub(1) as i32);
    let sx = (scissor.x + lx).max(0) as usize;
    let sy = (scissor.y + ly).max(0) as usize;
    let idx = (sy * (surf_w as usize) + sx) * 4;
    if idx + 2 >= surface.len() {
        return [0, 0, 0];
    }
    [
        u32::from(surface[idx]),
        u32::from(surface[idx + 1]),
        u32::from(surface[idx + 2]),
    ]
}

#[allow(clippy::too_many_arguments)]
fn run_dual_kawase_rgba8(
    surface: &mut [u8],
    surf_w: u32,
    _surf_h: u32,
    scissor: Rect,
    half_buf: &mut [u8],
    half_dims: (u32, u32),
    quarter_buf: &mut [u8],
    quarter_dims: (u32, u32),
    theme_scrim_argb: u32,
) -> u64 {
    let (hw, hh) = half_dims;
    let (qw, qh) = quarter_dims;

    // Pass 1: 5-tap Dual Kawase downsample surface[scissor] -> half_res.
    for dy in 0..hh {
        let sy = (dy as i32) * 2;
        for dx in 0..hw {
            let sx = (dx as i32) * 2;
            let c = sample_surface_scissor_rgb(surface, surf_w, scissor, sx, sy);
            let tl = sample_surface_scissor_rgb(surface, surf_w, scissor, sx - 1, sy - 1);
            let tr = sample_surface_scissor_rgb(surface, surf_w, scissor, sx + 1, sy - 1);
            let bl = sample_surface_scissor_rgb(surface, surf_w, scissor, sx - 1, sy + 1);
            let br = sample_surface_scissor_rgb(surface, surf_w, scissor, sx + 1, sy + 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                half_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                half_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 2: 5-tap Dual Kawase downsample half_res -> quarter_res.
    for dy in 0..qh {
        let sy = (dy as i32) * 2;
        for dx in 0..qw {
            let sx = (dx as i32) * 2;
            let c = sample_rgb(half_buf, hw, hh, sx, sy);
            let tl = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let tr = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let bl = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let br = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let idx = ((dy as usize) * (qw as usize) + (dx as usize)) * 4;
            if idx + 3 < quarter_buf.len() {
                quarter_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                quarter_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                quarter_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                quarter_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 3: 8-tap Dual Kawase upsample quarter_res -> half_res.
    for dy in 0..hh {
        let sy = (dy / 2) as i32;
        for dx in 0..hw {
            let sx = (dx / 2) as i32;
            let s1 = sample_rgb(quarter_buf, qw, qh, sx - 2, sy);
            let s2 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy + 1);
            let s3 = sample_rgb(quarter_buf, qw, qh, sx, sy + 2);
            let s4 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy + 1);
            let s5 = sample_rgb(quarter_buf, qw, qh, sx + 2, sy);
            let s6 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy - 1);
            let s7 = sample_rgb(quarter_buf, qw, qh, sx, sy - 2);
            let s8 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy - 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((s1[0]
                    + s2[0] * 2
                    + s3[0]
                    + s4[0] * 2
                    + s5[0]
                    + s6[0] * 2
                    + s7[0]
                    + s8[0] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 1] = ((s1[1]
                    + s2[1] * 2
                    + s3[1]
                    + s4[1] * 2
                    + s5[1]
                    + s6[1] * 2
                    + s7[1]
                    + s8[1] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 2] = ((s1[2]
                    + s2[2] * 2
                    + s3[2]
                    + s4[2] * 2
                    + s5[2]
                    + s6[2] * 2
                    + s7[2]
                    + s8[2] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 4: 8-tap Dual Kawase upsample half_res -> surface[scissor] + opaque scrim composite.
    let sa = (theme_scrim_argb >> 24) & 0xFF;
    let sr = (theme_scrim_argb >> 16) & 0xFF;
    let sg = (theme_scrim_argb >> 8) & 0xFF;
    let sb = theme_scrim_argb & 0xFF;
    let inv = 255 - sa;
    let mut composited = 0u64;

    for ly in 0..scissor.height {
        let sy = (ly / 2) as i32;
        let py = (scissor.y + ly as i32) as usize;
        for lx in 0..scissor.width {
            let sx = (lx / 2) as i32;
            let px = (scissor.x + lx as i32) as usize;
            let s1 = sample_rgb(half_buf, hw, hh, sx - 2, sy);
            let s2 = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let s3 = sample_rgb(half_buf, hw, hh, sx, sy + 2);
            let s4 = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let s5 = sample_rgb(half_buf, hw, hh, sx + 2, sy);
            let s6 = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let s7 = sample_rgb(half_buf, hw, hh, sx, sy - 2);
            let s8 = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let br =
                (s1[0] + s2[0] * 2 + s3[0] + s4[0] * 2 + s5[0] + s6[0] * 2 + s7[0] + s8[0] * 2 + 6)
                    / 12;
            let bg =
                (s1[1] + s2[1] * 2 + s3[1] + s4[1] * 2 + s5[1] + s6[1] * 2 + s7[1] + s8[1] * 2 + 6)
                    / 12;
            let bb =
                (s1[2] + s2[2] * 2 + s3[2] + s4[2] * 2 + s5[2] + s6[2] * 2 + s7[2] + s8[2] * 2 + 6)
                    / 12;
            let out_r = ((sr * sa + br * inv + 127) / 255) as u8;
            let out_g = ((sg * sa + bg * inv + 127) / 255) as u8;
            let out_b = ((sb * sa + bb * inv + 127) / 255) as u8;
            let idx = (py * (surf_w as usize) + px) * 4;
            if idx + 3 < surface.len() {
                surface[idx] = out_r;
                surface[idx + 1] = out_g;
                surface[idx + 2] = out_b;
                // Root swapchains remain opaque even during F5 modal blur (`ADR-0021`).
                surface[idx + 3] = 255;
                composited = composited.saturating_add(1);
            }
        }
    }

    composited
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_contract_blocks_comment_smuggled_compute_unterminated_and_spoofed_entry_points() {
        let comment_split_compute =
            format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@/*bypass*/compute fn cs() {{}}");
        assert_eq!(
            validate_optical_wgsl_contract(&comment_split_compute),
            Err(OpticalPipelineError::InvalidWgsl)
        );

        let nested_comment_compute =
            format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@/* outer /* inner */ */compute fn cs() {{}}");
        assert_eq!(
            validate_optical_wgsl_contract(&nested_comment_compute),
            Err(OpticalPipelineError::InvalidWgsl)
        );

        let unterminated = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n/* unterminated comment");
        assert_eq!(
            validate_optical_wgsl_contract(&unterminated),
            Err(OpticalPipelineError::InvalidWgsl)
        );

        let spoofed_vertex = "// @vertex\n@fragment fn fs_main() {}";
        assert_eq!(
            validate_optical_wgsl_contract(spoofed_vertex),
            Err(OpticalPipelineError::InvalidWgsl)
        );

        let spoofed_fragment = "/* @fragment */\n@vertex fn vs_main() {}";
        assert_eq!(
            validate_optical_wgsl_contract(spoofed_fragment),
            Err(OpticalPipelineError::InvalidWgsl)
        );
    }
}
