//! Phase-B modal blur controller: policy gates, fault breaker, and pass execution.

use pn_core::{
    EFFECT_MIX_FULL_BPS, EffectIntent, FidelityClampMask, FidelityProfile, MIN_MODAL_BLUR_APCA_LC,
    OffscreenTargetBudget, Rect, ShaderFaultBreaker, ShaderPassId, evaluate_phase_b_shader_pass,
};

use crate::pacer::PacingMode;
use crate::surface::RgbaSurface;

use super::kernel::{clip_rect_to_surface, run_dual_kawase_rgba8};
use super::{
    OPTICAL_DOWNSAMPLE_WGSL, OPTICAL_UPSAMPLE_WGSL, OpticalPassOutcome, OpticalPipelineError,
    OpticalPipelineStats, OpticalScratchTargets, OpticalSkipReason, validate_optical_wgsl_contract,
};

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
