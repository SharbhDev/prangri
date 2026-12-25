//! Pure-data, domain-free adaptive fidelity policy engine ported from `srx-kit::morph`.
//!
//! Zero external dependencies, `#![forbid(unsafe_code)]`, and deterministic fixed-point
//! integer arithmetic (`u16` basis points and microsecond durations) matching all 18
//! canonical YAML golden vectors (`ADR-0009`).

use std::collections::VecDeque;

/// Canonical `F0`-`F4` adaptive fidelity profiles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum FidelityProfile {
    Terminal = 0,
    Embedded = 1,
    #[default]
    Flat = 2,
    Balanced = 3,
    Full = 4,
}

impl FidelityProfile {
    /// Wire slug used in golden conformance vectors and logs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Embedded => "embedded",
            Self::Flat => "flat",
            Self::Balanced => "balanced",
            Self::Full => "full",
        }
    }

    /// Converts a compact `u8` tag (`0..=4`) into a [`FidelityProfile`].
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Terminal),
            1 => Some(Self::Embedded),
            2 => Some(Self::Flat),
            3 => Some(Self::Balanced),
            4 => Some(Self::Full),
            _ => None,
        }
    }
}

/// Default display refresh rate in millihertz (`60 Hz`) used when probing reports `0`.
pub const DEFAULT_REFRESH_MHZ: u32 = 60_000;
/// Maximum refresh rate (Hz) at which `BackdropMode::Auto` enables compositor vibrancy.
pub const BACKDROP_VIBRANCY_MAX_HZ: u32 = 144;
/// Full effect mix in fixed-point basis points (`10_000 bps = 100%`).
pub const EFFECT_MIX_FULL_BPS: u16 = 10_000;
/// Integer EWMA weight (`0.25 = 2_500 bps`) applied to active-render P95 frame times.
pub const EWMA_WEIGHT_BPS: u64 = 2_500;
/// Active-render sliding window duration in milliseconds.
pub const WINDOW_MS: u64 = 750;
/// Sustained active-render frame-miss duration before soft demotion (ms).
pub const SUSTAINED_MISS_MS: u64 = 250;
/// Minimum active-render stability duration before automatic step-up (ms).
pub const STABILITY_STEP_UP_MS: u64 = 5_000;
/// Base step-up cooldown duration after a frame-miss demotion (ms).
pub const BASE_COOLDOWN_MS: u64 = 30_000;
/// Sliding window for counting repeated demotions to escalate backoff (ms).
pub const BACKOFF_WINDOW_MS: u64 = 120_000;
/// Soft cross-fade duration for non-critical fidelity changes (ms, `<= 300 ms`).
pub const SOFT_FADE_MS: u16 = 250;
/// Maximum finite settle horizon for active visual transitions (ms).
pub const MAX_MOTION_HORIZON_MS: u16 = 300;
/// Minimum interval between non-critical visual transitions (`<= 3 Hz`, WCAG 2.3.1).
pub const NON_CRITICAL_RATE_LIMIT_MS: u64 = 350;
/// Maximum RAM pressure threshold (`< 1,536 MiB`) triggering immediate drop.
pub const CRITICAL_AVAILABLE_RAM_BYTES: u64 = 1_536 * 1024 * 1024;
/// Elevated RAM pressure threshold (`< 3,072 MiB`) triggering soft drop.
pub const ELEVATED_AVAILABLE_RAM_BYTES: u64 = 3_072 * 1024 * 1024;
/// Critical Linux PSI threshold (`25% = 2_500 bps`).
pub const CRITICAL_PSI_BPS: u16 = 2_500;
/// Elevated Linux PSI threshold (`5% = 500 bps`).
pub const ELEVATED_PSI_BPS: u16 = 500;
/// Maximum retained `MorphTransitionRecord` entries.
pub const MAX_MORPH_TRANSITION_RECORDS: usize = 10;
/// Minimum APCA contrast (`Lc`) required before enabling quarter-res modal blur.
pub const MIN_MODAL_BLUR_APCA_LC: u8 = 75;

/// Immutable `{ min, max }` [`FidelityProfile`] span declared by a host binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierRange {
    pub min: FidelityProfile,
    pub max: FidelityProfile,
}

impl TierRange {
    /// Creates a bounded range; clamps `max` upward to `min` when inverted.
    pub const fn new(min: FidelityProfile, max: FidelityProfile) -> Self {
        let hi = if (max as u8) < (min as u8) { min } else { max };
        Self { min, max: hi }
    }

    /// Clamps `profile` strictly inside `[self.min, self.max]`.
    pub const fn clamp(self, profile: FidelityProfile) -> FidelityProfile {
        if (profile as u8) < (self.min as u8) {
            self.min
        } else if (profile as u8) > (self.max as u8) {
            self.max
        } else {
            profile
        }
    }
}

/// Window-creation-latched backdrop appearance policy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BackdropMode {
    #[default]
    Auto,
    Vibrancy,
    Opaque,
}

impl BackdropMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vibrancy => "vibrancy",
            Self::Opaque => "opaque",
        }
    }
}

/// Per-signal probe health status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ProbeHealth {
    Live,
    Degraded,
    #[default]
    Unsupported,
}

/// Classified GPU adapter kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum GpuAdapterKind {
    Discrete,
    Integrated,
    Unified,
    Virtual,
    Software,
    #[default]
    Unknown,
}

/// Host power delivery state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum PowerSource {
    Ac,
    Battery,
    LowPower,
    #[default]
    Unknown,
}

/// Host thermal throttle level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ThermalLevel {
    Nominal,
    Fair,
    Serious,
    Critical,
    #[default]
    Unknown,
}

/// Classified session locality.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum RemoteKind {
    Local,
    Ssh,
    Rdp,
    VirtualDisplay,
    #[default]
    Unknown,
}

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
}

/// Evaluates whether Phase-B quarter-res Dual Kawase modal blur may execute.
pub const fn evaluate_phase_b_shader_pass(
    intent: &EffectIntent,
    phase_b_enabled: bool,
    backdrop_apca_lc: u8,
    breaker: &ShaderFaultBreaker,
) -> ShaderPassId {
    if phase_b_enabled
        && matches!(intent.profile, FidelityProfile::Full)
        && intent.effect_mix_bps == EFFECT_MIX_FULL_BPS
        && backdrop_apca_lc >= MIN_MODAL_BLUR_APCA_LC
        && breaker.allows(ShaderPassId::DualKawaseModalBlurQuarterRes)
    {
        ShaderPassId::DualKawaseModalBlurQuarterRes
    } else {
        ShaderPassId::None
    }
}

/// Reason a fidelity profile was capped below `TierRange::max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClampReason {
    MemoryCritical,
    ThermalSerious,
    BatterySaver,
    LlmYield,
    FrameDeadlineMiss,
    SoftwareRasterizer,
    RemoteSession,
    ReducedMotion,
    ReducedTransparency,
    HighContrast,
    TrueBlackOled,
    UnverifiedCompositor,
    OrgMdmCap,
    UserPin,
}

/// Per-signal probe health map carried in [`HostCapabilitySnapshot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProbeHealthMap {
    pub display: ProbeHealth,
    pub gpu: ProbeHealth,
    pub memory: ProbeHealth,
    pub power: ProbeHealth,
    pub thermal: ProbeHealth,
    pub remote: ProbeHealth,
    pub accessibility: ProbeHealth,
}

impl ProbeHealthMap {
    pub const fn all_live() -> Self {
        Self {
            display: ProbeHealth::Live,
            gpu: ProbeHealth::Live,
            memory: ProbeHealth::Live,
            power: ProbeHealth::Live,
            thermal: ProbeHealth::Live,
            remote: ProbeHealth::Live,
            accessibility: ProbeHealth::Live,
        }
    }
}

/// Generic pressure event consumed by [`MorphPolicyEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalPressureEvent {
    pub seq: u64,
    pub psi_some_avg10_bps: u16,
    pub available_bytes: u64,
    pub llm_active: bool,
}

/// Generic Phase-B yield signal consumed by reclaimable effect targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YieldSignal {
    pub seq: u64,
    pub deadline_ms: u32,
    pub target_ceiling: FidelityProfile,
}

/// Pure-data host capability snapshot for adaptive fidelity policy evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCapabilitySnapshot {
    pub display_refresh_mhz: u32,
    pub vrr_capable: Option<bool>,
    pub oled_panel_hint: Option<bool>,
    pub gpu_kind: GpuAdapterKind,
    pub supports_verified_backdrop_blur: bool,
    pub total_ram_bytes: Option<u64>,
    pub available_ram_bytes: Option<u64>,
    pub vram_budget_bytes: Option<u64>,
    pub vram_usage_bytes: Option<u64>,
    pub power_source: PowerSource,
    pub thermal_state: ThermalLevel,
    pub psi_some_avg10_bps: u16,
    pub remote_session: RemoteKind,
    pub os_reduced_motion: bool,
    pub os_reduced_transparency: bool,
    pub high_contrast: bool,
    pub true_black_oled: bool,
    pub backdrop_mode: BackdropMode,
    pub max_refresh_hz: Option<u32>,
    pub org_mdm_max_fidelity: Option<FidelityProfile>,
    pub health: ProbeHealthMap,
}

impl Default for HostCapabilitySnapshot {
    fn default() -> Self {
        Self {
            display_refresh_mhz: DEFAULT_REFRESH_MHZ,
            vrr_capable: None,
            oled_panel_hint: None,
            gpu_kind: GpuAdapterKind::Unknown,
            supports_verified_backdrop_blur: false,
            total_ram_bytes: None,
            available_ram_bytes: None,
            vram_budget_bytes: None,
            vram_usage_bytes: None,
            power_source: PowerSource::Unknown,
            thermal_state: ThermalLevel::Unknown,
            psi_some_avg10_bps: 0,
            remote_session: RemoteKind::Unknown,
            os_reduced_motion: false,
            os_reduced_transparency: false,
            high_contrast: false,
            true_black_oled: false,
            backdrop_mode: BackdropMode::Auto,
            max_refresh_hz: None,
            org_mdm_max_fidelity: None,
            health: ProbeHealthMap::default(),
        }
    }
}

/// Pure-data slider model shared across desktop, TUI, and website controls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorphSliderState {
    pub auto: bool,
    pub level_pct: u8,
    pub preferred_profile: Option<FidelityProfile>,
    pub active_profile: FidelityProfile,
    pub clamped_ceiling: Option<FidelityProfile>,
    pub clamp_reason: Option<ClampReason>,
}

impl Default for MorphSliderState {
    fn default() -> Self {
        Self {
            auto: true,
            level_pct: 100,
            preferred_profile: None,
            active_profile: FidelityProfile::Balanced,
            clamped_ceiling: None,
            clamp_reason: None,
        }
    }
}

impl MorphSliderState {
    /// Resolves the user soft ceiling from `preferred_profile` or desktop `level_pct` detents.
    pub const fn user_ceiling(&self) -> Option<FidelityProfile> {
        if self.auto {
            return None;
        }
        if let Some(p) = self.preferred_profile {
            return Some(p);
        }
        if self.level_pct < 25 {
            Some(FidelityProfile::Flat)
        } else if self.level_pct < 75 {
            Some(FidelityProfile::Balanced)
        } else {
            Some(FidelityProfile::Full)
        }
    }
}

/// Output intent computed by [`MorphPolicyEngine::evaluate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectIntent {
    pub profile: FidelityProfile,
    pub effect_mix_bps: u16,
    pub blur_enabled: bool,
    pub shadow_enabled: bool,
    pub motion_horizon_ms: u16,
    pub shader_pass: ShaderPassId,
}

/// Bounded transition record retained without rate-limit loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MorphTransitionRecord {
    pub from: FidelityProfile,
    pub to: FidelityProfile,
    pub reason: Option<ClampReason>,
    pub cooldown_ms: u64,
    pub reported_display_hz: u32,
    pub active_pacing_hz: u32,
    pub p99_frame_us: u64,
    pub frames_missed_deadline: u32,
    pub timestamp_ms: u64,
}

/// Computes the VRR smoothness-floor target frame budget in microseconds.
pub fn target_budget_us(refresh_mhz: u32) -> u64 {
    let effective = if refresh_mhz == 0 {
        DEFAULT_REFRESH_MHZ
    } else {
        refresh_mhz
    };
    (1_000_000_000u64 / u64::from(effective)).clamp(4_170, 16_670)
}

/// Computes the uncapped native frame interval in microseconds for `FramePacer`.
pub fn uncapped_interval_us(refresh_mhz: u32) -> u64 {
    let effective = if refresh_mhz == 0 {
        DEFAULT_REFRESH_MHZ
    } else {
        refresh_mhz
    };
    1_000_000_000u64 / u64::from(effective)
}

/// Resolves whether compositor vibrancy should be latched at window creation.
pub fn resolve_backdrop_vibrancy(
    mode: BackdropMode,
    display_refresh_mhz: u32,
    max_refresh_hz: Option<u32>,
    profile: FidelityProfile,
    supports_verified_backdrop_blur: bool,
) -> bool {
    if profile != FidelityProfile::Full || !supports_verified_backdrop_blur {
        return false;
    }
    match mode {
        BackdropMode::Opaque => false,
        BackdropMode::Vibrancy => true,
        BackdropMode::Auto => {
            let eff_mhz = if display_refresh_mhz == 0 {
                DEFAULT_REFRESH_MHZ
            } else {
                display_refresh_mhz
            };
            let display_hz = (eff_mhz / 1_000).max(1);
            let capped_hz = max_refresh_hz.map_or(display_hz, |cap| display_hz.min(cap.max(1)));
            capped_hz <= BACKDROP_VIBRANCY_MAX_HZ
        }
    }
}

/// Deterministic, integer-only adaptive fidelity state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorphPolicyEngine {
    tier_range: TierRange,
    current_profile: FidelityProfile,
    samples: VecDeque<(u64, u64)>,
    ewma_p95_us: u64,
    miss_started_ms: Option<u64>,
    stable_started_ms: Option<u64>,
    demotion_timestamps_ms: VecDeque<u64>,
    backoff_step: u8,
    cooldown_until_ms: u64,
    session_latched: bool,
    last_transition_ms: Option<u64>,
    frames_missed_deadline: u32,
    active_yield: Option<YieldSignal>,
    pending_transitions: Vec<MorphTransitionRecord>,
}

impl MorphPolicyEngine {
    pub fn new(tier_range: TierRange) -> Self {
        let initial = tier_range.clamp(FidelityProfile::Balanced);
        Self {
            tier_range,
            current_profile: initial,
            samples: VecDeque::new(),
            ewma_p95_us: 0,
            miss_started_ms: None,
            stable_started_ms: None,
            demotion_timestamps_ms: VecDeque::new(),
            backoff_step: 0,
            cooldown_until_ms: 0,
            session_latched: false,
            last_transition_ms: None,
            frames_missed_deadline: 0,
            active_yield: None,
            pending_transitions: Vec::new(),
        }
    }

    pub fn apply_yield_signal(&mut self, signal: YieldSignal) {
        self.active_yield = Some(signal);
    }

    pub fn clear_yield_signal(&mut self) {
        self.active_yield = None;
    }

    pub const fn active_profile(&self) -> FidelityProfile {
        self.current_profile
    }

    pub const fn ewma_p95_us(&self) -> u64 {
        self.ewma_p95_us
    }

    pub const fn is_session_latched(&self) -> bool {
        self.session_latched
    }

    pub fn reset_backoff(&mut self) {
        self.session_latched = false;
        self.backoff_step = 0;
        self.cooldown_until_ms = 0;
        self.demotion_timestamps_ms.clear();
        self.miss_started_ms = None;
        self.stable_started_ms = None;
        self.frames_missed_deadline = 0;
        self.active_yield = None;
    }

    pub fn drain_transitions(&mut self) -> Vec<MorphTransitionRecord> {
        core::mem::take(&mut self.pending_transitions)
    }

    pub fn record_frame_time_us(&mut self, frame_us: u64, now_ms: u64) {
        self.samples.push_back((now_ms, frame_us));
        let cutoff = now_ms.saturating_sub(WINDOW_MS);
        while self.samples.front().is_some_and(|(t, _)| *t < cutoff) {
            self.samples.pop_front();
        }
        let p95 = self.compute_percentile(95);
        if self.ewma_p95_us == 0 {
            self.ewma_p95_us = (EWMA_WEIGHT_BPS * p95) / 10_000;
        } else {
            self.ewma_p95_us =
                (EWMA_WEIGHT_BPS * p95 + (10_000 - EWMA_WEIGHT_BPS) * self.ewma_p95_us) / 10_000;
        }
    }

    fn compute_percentile(&self, pct: usize) -> u64 {
        if self.samples.is_empty() {
            return 0;
        }
        let mut vals: Vec<u64> = self.samples.iter().map(|(_, v)| *v).collect();
        vals.sort_unstable();
        let idx = ((vals.len().saturating_sub(1)) * pct) / 100;
        vals[idx]
    }

    const fn cooldown_for_step(step: u8) -> (u64, bool) {
        match step {
            0 => (BASE_COOLDOWN_MS, false),
            1 => (120_000, false),
            2 => (600_000, false),
            _ => (u64::MAX, true),
        }
    }

    fn push_transition(
        &mut self,
        from: FidelityProfile,
        to: FidelityProfile,
        reason: Option<ClampReason>,
        cooldown_ms: u64,
        snapshot: &HostCapabilitySnapshot,
        now_ms: u64,
    ) {
        if from == to {
            return;
        }
        let eff_mhz = if snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            snapshot.display_refresh_mhz
        };
        let display_hz = (eff_mhz / 1_000).max(1);
        let active_hz = snapshot
            .max_refresh_hz
            .map_or(display_hz, |cap| display_hz.min(cap.max(1)));
        let rec = MorphTransitionRecord {
            from,
            to,
            reason,
            cooldown_ms,
            reported_display_hz: display_hz,
            active_pacing_hz: active_hz,
            p99_frame_us: self.compute_percentile(99),
            frames_missed_deadline: self.frames_missed_deadline,
            timestamp_ms: now_ms,
        };
        if self.pending_transitions.len() >= MAX_MORPH_TRANSITION_RECORDS {
            self.pending_transitions.remove(0);
        }
        self.pending_transitions.push(rec);
        self.last_transition_ms = Some(now_ms);
    }

    /// Evaluates the next [`EffectIntent`] deterministically from host state and pressure events.
    pub fn evaluate(
        &mut self,
        snapshot: &HostCapabilitySnapshot,
        slider: &MorphSliderState,
        pressure: &[ExternalPressureEvent],
        now_ms: u64,
    ) -> EffectIntent {
        let latest_pressure = pressure.last().copied();
        let avail_bytes = latest_pressure
            .map(|p| p.available_bytes)
            .or(snapshot.available_ram_bytes);
        let psi_bps = latest_pressure
            .map(|p| p.psi_some_avg10_bps)
            .unwrap_or(snapshot.psi_some_avg10_bps);
        let llm_active = latest_pressure.is_some_and(|p| p.llm_active);

        let mut ceiling = self.tier_range.max;
        let mut reason: Option<ClampReason> = None;
        let mut immediate = false;

        let mut apply_cap = |cap: FidelityProfile, r: ClampReason, is_imm: bool| {
            let clamped = self.tier_range.clamp(cap);
            if (clamped as u8) < (ceiling as u8)
                || (clamped == ceiling
                    && reason.is_none()
                    && (clamped as u8) < (self.tier_range.max as u8))
            {
                ceiling = clamped;
                reason = Some(r);
                immediate = immediate || is_imm;
            }
        };

        if !matches!(snapshot.health.gpu, ProbeHealth::Live)
            || !matches!(snapshot.health.memory, ProbeHealth::Live)
            || snapshot.gpu_kind == GpuAdapterKind::Unknown
        {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::UnverifiedCompositor,
                false,
            );
        }

        if snapshot.gpu_kind == GpuAdapterKind::Software {
            apply_cap(FidelityProfile::Flat, ClampReason::SoftwareRasterizer, true);
        } else if snapshot.gpu_kind == GpuAdapterKind::Virtual {
            apply_cap(FidelityProfile::Flat, ClampReason::RemoteSession, false);
        }

        if matches!(
            snapshot.remote_session,
            RemoteKind::Ssh | RemoteKind::Rdp | RemoteKind::VirtualDisplay
        ) {
            apply_cap(FidelityProfile::Flat, ClampReason::RemoteSession, true);
        }

        if avail_bytes.is_some_and(|b| b < CRITICAL_AVAILABLE_RAM_BYTES)
            || psi_bps >= CRITICAL_PSI_BPS
        {
            apply_cap(FidelityProfile::Flat, ClampReason::MemoryCritical, true);
        } else if avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
            || psi_bps >= ELEVATED_PSI_BPS
        {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::MemoryCritical,
                false,
            );
        }

        if matches!(
            snapshot.thermal_state,
            ThermalLevel::Serious | ThermalLevel::Critical
        ) {
            apply_cap(FidelityProfile::Flat, ClampReason::ThermalSerious, true);
        }

        if matches!(
            snapshot.power_source,
            PowerSource::Battery | PowerSource::LowPower
        ) {
            apply_cap(FidelityProfile::Balanced, ClampReason::BatterySaver, false);
        }

        if llm_active {
            apply_cap(FidelityProfile::Balanced, ClampReason::LlmYield, false);
        }
        if let Some(yield_sig) = self.active_yield {
            apply_cap(yield_sig.target_ceiling, ClampReason::LlmYield, true);
        }

        if snapshot.os_reduced_motion {
            apply_cap(FidelityProfile::Balanced, ClampReason::ReducedMotion, true);
        }
        if snapshot.os_reduced_transparency {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::ReducedTransparency,
                true,
            );
        }
        if snapshot.high_contrast {
            apply_cap(FidelityProfile::Flat, ClampReason::HighContrast, true);
        }
        if snapshot.true_black_oled {
            apply_cap(FidelityProfile::Balanced, ClampReason::TrueBlackOled, true);
        }
        if let Some(mdm) = snapshot.org_mdm_max_fidelity {
            apply_cap(mdm, ClampReason::OrgMdmCap, true);
        }
        if let Some(user_cap) = slider.user_ceiling() {
            apply_cap(user_cap, ClampReason::UserPin, false);
        }

        let budget_us = target_budget_us(snapshot.display_refresh_mhz);
        let miss_threshold = (9_000 * budget_us) / 10_000;
        let step_up_threshold = (5_500 * budget_us) / 10_000;
        let has_samples = !self.samples.is_empty();

        let prev = self.current_profile;
        let mut next = prev;
        let mut next_reason = reason;
        let mut transition_cooldown_ms = 0;

        if (ceiling as u8) < (prev as u8) {
            let rate_ok = immediate
                || self
                    .last_transition_ms
                    .is_none_or(|t| now_ms.saturating_sub(t) >= NON_CRITICAL_RATE_LIMIT_MS);
            if rate_ok {
                next = ceiling;
                self.stable_started_ms = None;
                self.miss_started_ms = None;
            }
        } else if has_samples && self.ewma_p95_us > miss_threshold {
            self.stable_started_ms = None;
            let start = *self.miss_started_ms.get_or_insert(now_ms);
            if now_ms.saturating_sub(start) >= SUSTAINED_MISS_MS
                && (prev as u8) > (self.tier_range.min as u8)
            {
                next = match prev {
                    FidelityProfile::Full => FidelityProfile::Balanced,
                    FidelityProfile::Balanced => FidelityProfile::Flat,
                    other => other,
                };
                next = self.tier_range.clamp(next);
                next_reason = Some(ClampReason::FrameDeadlineMiss);
                self.frames_missed_deadline = self.frames_missed_deadline.saturating_add(1);
                self.miss_started_ms = None;

                let cutoff = now_ms.saturating_sub(BACKOFF_WINDOW_MS);
                while self
                    .demotion_timestamps_ms
                    .front()
                    .is_some_and(|t| *t < cutoff)
                {
                    self.demotion_timestamps_ms.pop_front();
                }
                self.demotion_timestamps_ms.push_back(now_ms);
                if self.demotion_timestamps_ms.len() >= 2 {
                    self.backoff_step = self.backoff_step.saturating_add(1);
                    self.demotion_timestamps_ms.clear();
                }
                let (cd, latched) = Self::cooldown_for_step(self.backoff_step);
                self.session_latched = latched;
                self.cooldown_until_ms = if latched {
                    u64::MAX
                } else {
                    now_ms.saturating_add(cd)
                };
                transition_cooldown_ms = cd;
            }
        } else {
            self.miss_started_ms = None;
            let eligible_target = ceiling;
            let power_ok_for_full = snapshot.power_source == PowerSource::Ac
                || (eligible_target as u8) < (FidelityProfile::Full as u8);
            let env_ok = !llm_active
                && snapshot.thermal_state == ThermalLevel::Nominal
                && !avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
                && psi_bps < ELEVATED_PSI_BPS
                && power_ok_for_full;
            let perf_ok = !has_samples || self.ewma_p95_us < step_up_threshold;

            if (eligible_target as u8) > (prev as u8)
                && !self.session_latched
                && now_ms >= self.cooldown_until_ms
                && env_ok
                && perf_ok
            {
                let start = *self.stable_started_ms.get_or_insert(now_ms);
                if now_ms.saturating_sub(start) >= STABILITY_STEP_UP_MS
                    && self
                        .last_transition_ms
                        .is_none_or(|t| now_ms.saturating_sub(t) >= NON_CRITICAL_RATE_LIMIT_MS)
                {
                    next = match prev {
                        FidelityProfile::Flat => FidelityProfile::Balanced,
                        FidelityProfile::Balanced => FidelityProfile::Full,
                        other => other,
                    };
                    next = self.tier_range.clamp(next.min(eligible_target));
                    self.stable_started_ms = None;
                }
            } else {
                self.stable_started_ms = None;
            }
        }

        if next != prev {
            self.current_profile = next;
            self.push_transition(
                prev,
                next,
                next_reason,
                transition_cooldown_ms,
                snapshot,
                now_ms,
            );
        }

        let effect_mix_bps = match self.current_profile {
            FidelityProfile::Full => EFFECT_MIX_FULL_BPS,
            FidelityProfile::Balanced => 5_000,
            FidelityProfile::Terminal | FidelityProfile::Embedded | FidelityProfile::Flat => 0,
        };
        let blur_enabled = resolve_backdrop_vibrancy(
            snapshot.backdrop_mode,
            snapshot.display_refresh_mhz,
            snapshot.max_refresh_hz,
            self.current_profile,
            snapshot.supports_verified_backdrop_blur,
        ) && !snapshot.os_reduced_transparency
            && !snapshot.high_contrast
            && !snapshot.true_black_oled;
        let shadow_enabled = matches!(
            self.current_profile,
            FidelityProfile::Balanced | FidelityProfile::Full
        ) && !snapshot.high_contrast
            && !snapshot.true_black_oled;
        let motion_horizon_ms = if snapshot.os_reduced_motion
            || matches!(
                self.current_profile,
                FidelityProfile::Terminal | FidelityProfile::Embedded | FidelityProfile::Flat
            ) {
            0
        } else {
            SOFT_FADE_MS.min(MAX_MOTION_HORIZON_MS)
        };

        EffectIntent {
            profile: self.current_profile,
            effect_mix_bps,
            blur_enabled,
            shadow_enabled,
            motion_horizon_ms,
            shader_pass: ShaderPassId::None,
        }
    }
}

fn append_vector_yaml(
    out: &mut String,
    name: &str,
    snapshot: &HostCapabilitySnapshot,
    intent: EffectIntent,
) {
    let pacing_us = target_budget_us(snapshot.display_refresh_mhz);
    out.push_str(&format!(
        "  - name: {name}\n\
         \x20   profile: {}\n\
         \x20   effect_mix_bps: {}\n\
         \x20   blur_enabled: {}\n\
         \x20   shadow_enabled: {}\n\
         \x20   motion_horizon_ms: {}\n\
         \x20   pacing_us: {pacing_us}\n",
        intent.profile.as_str(),
        intent.effect_mix_bps,
        intent.blur_enabled,
        intent.shadow_enabled,
        intent.motion_horizon_ms
    ));
}

/// Formats deterministic YAML conformance vectors matching `srx-kit::morph`.
pub fn format_golden_vectors_yaml(
    cases: &[(
        &str,
        &HostCapabilitySnapshot,
        &MorphSliderState,
        &[ExternalPressureEvent],
        u64,
    )],
) -> String {
    let mut out = String::from("vectors:\n");
    for (name, snapshot, slider, pressure, now_ms) in cases {
        let mut engine =
            MorphPolicyEngine::new(TierRange::new(FidelityProfile::Flat, FidelityProfile::Full));
        let intent = engine.evaluate(snapshot, slider, pressure, *now_ms);
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}

/// Emits the canonical 18-scenario conformance fixture covering `F0`-`F4` constraints.
pub fn canonical_golden_vectors_yaml() -> String {
    let base = HostCapabilitySnapshot {
        display_refresh_mhz: 144_000,
        vrr_capable: Some(true),
        oled_panel_hint: Some(true),
        gpu_kind: GpuAdapterKind::Discrete,
        supports_verified_backdrop_blur: true,
        total_ram_bytes: Some(32 * 1024 * 1024 * 1024),
        available_ram_bytes: Some(24 * 1024 * 1024 * 1024),
        vram_budget_bytes: Some(12 * 1024 * 1024 * 1024),
        vram_usage_bytes: Some(1024 * 1024 * 1024),
        power_source: PowerSource::Ac,
        thermal_state: ThermalLevel::Nominal,
        psi_some_avg10_bps: 0,
        remote_session: RemoteKind::Local,
        os_reduced_motion: false,
        os_reduced_transparency: false,
        high_contrast: false,
        true_black_oled: false,
        backdrop_mode: BackdropMode::Auto,
        max_refresh_hz: None,
        org_mdm_max_fidelity: None,
        health: ProbeHealthMap::all_live(),
    };
    let manual_full = MorphSliderState {
        auto: false,
        level_pct: 100,
        preferred_profile: Some(FidelityProfile::Full),
        ..MorphSliderState::default()
    };
    let auto_slider = MorphSliderState::default();
    let llm_pressure = [ExternalPressureEvent {
        seq: 1,
        psi_some_avg10_bps: 0,
        available_bytes: 24 * 1024 * 1024 * 1024,
        llm_active: true,
    }];

    let mut hz480 = base.clone();
    hz480.display_refresh_mhz = 480_000;

    let mut sw = base.clone();
    sw.gpu_kind = GpuAdapterKind::Software;
    sw.supports_verified_backdrop_blur = false;

    let mut battery = base.clone();
    battery.power_source = PowerSource::Battery;

    let mut hc = base.clone();
    hc.high_contrast = true;

    let mut oled = base.clone();
    oled.true_black_oled = true;

    let mut unknown_gpu = base.clone();
    unknown_gpu.health.gpu = ProbeHealth::Unsupported;

    let mut ssh = base.clone();
    ssh.remote_session = RemoteKind::Ssh;

    let mut hz240 = base.clone();
    hz240.display_refresh_mhz = 240_000;

    let mut hz240_vibrancy = hz240.clone();
    hz240_vibrancy.backdrop_mode = BackdropMode::Vibrancy;

    let mut hz360 = base.clone();
    hz360.display_refresh_mhz = 360_000;

    let mut hz540 = base.clone();
    hz540.display_refresh_mhz = 540_000;

    let mut hz0 = base.clone();
    hz0.display_refresh_mhz = 0;

    let mut mdm_flat = base.clone();
    mdm_flat.org_mdm_max_fidelity = Some(FidelityProfile::Flat);

    let mut thermal_critical = base.clone();
    thermal_critical.thermal_state = ThermalLevel::Critical;

    let mut reduced_a11y = base.clone();
    reduced_a11y.os_reduced_motion = true;
    reduced_a11y.os_reduced_transparency = true;

    let cases: [(
        &str,
        &HostCapabilitySnapshot,
        &MorphSliderState,
        &[ExternalPressureEvent],
        bool,
    ); 18] = [
        (
            "auto_live_144hz_starts_balanced",
            &base,
            &auto_slider,
            &[],
            false,
        ),
        ("manual_144hz_full_vibrancy", &base, &manual_full, &[], true),
        ("manual_480hz_full_opaque", &hz480, &manual_full, &[], true),
        ("sw_raster_flat", &sw, &manual_full, &[], true),
        (
            "laptop_battery_saver_balanced",
            &battery,
            &manual_full,
            &[],
            true,
        ),
        ("llm_active_yield", &base, &manual_full, &llm_pressure, true),
        ("high_contrast_flat", &hc, &manual_full, &[], true),
        ("true_black_oled_balanced", &oled, &manual_full, &[], true),
        (
            "unknown_gpu_probe_fail_closed",
            &unknown_gpu,
            &manual_full,
            &[],
            true,
        ),
        ("remote_ssh_terminal_flat", &ssh, &manual_full, &[], true),
        ("manual_240hz_full_opaque", &hz240, &manual_full, &[], true),
        (
            "manual_240hz_explicit_vibrancy",
            &hz240_vibrancy,
            &manual_full,
            &[],
            true,
        ),
        ("manual_360hz_full_opaque", &hz360, &manual_full, &[], true),
        ("manual_540hz_full_opaque", &hz540, &manual_full, &[], true),
        ("zero_refresh_fallback_60hz", &hz0, &manual_full, &[], true),
        (
            "org_mdm_tighten_only_flat",
            &mdm_flat,
            &manual_full,
            &[],
            true,
        ),
        (
            "thermal_critical_clamp",
            &thermal_critical,
            &manual_full,
            &[],
            true,
        ),
        (
            "os_reduced_motion_and_transparency",
            &reduced_a11y,
            &manual_full,
            &[],
            true,
        ),
    ];

    let mut out = String::from("vectors:\n");
    for (name, snapshot, slider, pressure, settle) in cases {
        let mut engine =
            MorphPolicyEngine::new(TierRange::new(FidelityProfile::Flat, FidelityProfile::Full));
        let intent = if settle {
            let _ = engine.evaluate(snapshot, slider, pressure, 0);
            engine.evaluate(snapshot, slider, pressure, STABILITY_STEP_UP_MS + 1_000)
        } else {
            engine.evaluate(snapshot, slider, pressure, 1_000)
        };
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}
