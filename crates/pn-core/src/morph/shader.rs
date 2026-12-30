//! Shader pass catalog, fault breaker, and offscreen render-target budget.

use super::{EFFECT_MIX_FULL_BPS, EffectIntent, FidelityProfile, MIN_MODAL_BLUR_APCA_LC};

/// Closed audited shader pass catalog (`None` in Phase A; Phase B adds modal blur).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ShaderPassId {
    #[default]
    None,
    DualKawaseModalBlurQuarterRes,
}

/// Optional display tearing mode for fullscreen high-refresh VRR presentation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum VrrTearingMode {
    #[default]
    Disabled,
    DxgiAllowTearing,
    WaylandTearingControlV1,
}

/// Resolves whether tearing VRR presentation is permitted for the current surface state.
pub const fn resolve_vrr_tearing_mode(
    requested: VrrTearingMode,
    refresh_mhz: u32,
    fullscreen: bool,
    zone0_active: bool,
) -> VrrTearingMode {
    if fullscreen && !zone0_active && refresh_mhz >= 120_000 {
        requested
    } else {
        VrrTearingMode::Disabled
    }
}

/// One-strike circuit breaker disabling Phase-B shaders after the first driver fault.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShaderFaultBreaker {
    tripped: bool,
    faulted_pass: Option<ShaderPassId>,
    tripped_at_ms: Option<u64>,
    fault_count: u32,
}

impl ShaderFaultBreaker {
    pub const fn new() -> Self {
        Self {
            tripped: false,
            faulted_pass: None,
            tripped_at_ms: None,
            fault_count: 0,
        }
    }

    pub const fn is_tripped(&self) -> bool {
        self.tripped
    }

    pub const fn faulted_pass(&self) -> Option<ShaderPassId> {
        self.faulted_pass
    }

    pub const fn fault_count(&self) -> u32 {
        self.fault_count
    }

    pub fn record_fault(&mut self, pass: ShaderPassId, now_ms: u64) {
        self.fault_count = self.fault_count.saturating_add(1);
        if !self.tripped {
            self.tripped = true;
            self.faulted_pass = Some(pass);
            self.tripped_at_ms = Some(now_ms);
        }
    }

    pub const fn allows(&self, pass: ShaderPassId) -> bool {
        match pass {
            ShaderPassId::None => true,
            ShaderPassId::DualKawaseModalBlurQuarterRes => !self.tripped,
        }
    }

    pub fn reset(&mut self) {
        self.tripped = false;
        self.faulted_pass = None;
        self.tripped_at_ms = None;
    }
}

/// Reclaimable GPU offscreen render-target byte budget tracked for `UiEffectsYield`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OffscreenTargetBudget {
    allocated_bytes: u64,
    peak_bytes: u64,
    reclaim_count: u32,
}

impl OffscreenTargetBudget {
    pub const fn new() -> Self {
        Self {
            allocated_bytes: 0,
            peak_bytes: 0,
            reclaim_count: 0,
        }
    }

    pub fn allocate(&mut self, bytes: u64) {
        self.allocated_bytes = self.allocated_bytes.saturating_add(bytes);
        if self.allocated_bytes > self.peak_bytes {
            self.peak_bytes = self.allocated_bytes;
        }
    }

    pub const fn allocated_bytes(&self) -> u64 {
        self.allocated_bytes
    }

    pub const fn peak_bytes(&self) -> u64 {
        self.peak_bytes
    }

    pub const fn reclaim_count(&self) -> u32 {
        self.reclaim_count
    }

    pub fn reclaim_all(&mut self) -> u64 {
        let freed = self.allocated_bytes;
        self.allocated_bytes = 0;
        if freed > 0 {
            self.reclaim_count = self.reclaim_count.saturating_add(1);
        }
        freed
    }

    /// Automatically purges transient effect targets when entering `Dormant0Hz`.
    pub fn on_dormant_0hz(&mut self) -> u64 {
        self.reclaim_all()
    }
}

/// Evaluates whether Phase-B quarter-res Dual Kawase modal blur may execute.
pub const fn evaluate_phase_b_shader_pass(
    intent: &EffectIntent,
    phase_b_enabled: bool,
    backdrop_apca_lc: u8,
    breaker: &ShaderFaultBreaker,
) -> ShaderPassId {
    if phase_b_enabled
        && matches!(intent.profile, FidelityProfile::Optical)
        && intent.effect_mix_bps == EFFECT_MIX_FULL_BPS
        && backdrop_apca_lc >= MIN_MODAL_BLUR_APCA_LC
        && breaker.allows(ShaderPassId::DualKawaseModalBlurQuarterRes)
    {
        ShaderPassId::DualKawaseModalBlurQuarterRes
    } else {
        ShaderPassId::None
    }
}
