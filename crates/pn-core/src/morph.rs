//! Pure-data, domain-free adaptive fidelity policy engine (`ADR-0009`, `ADR-0011`).
//!
//! Zero external dependencies, `#![forbid(unsafe_code)]`, zero heap-allocated ring buffers
//! or per-frame allocations, and deterministic fixed-point integer arithmetic (`u16` basis points
//! and microsecond durations) matching all 20 canonical YAML golden vectors and all 30
//! curated `FidelityPolicyKernel` conformance vectors.

/// Canonical `F0`-`F5` adaptive fidelity profiles shared across all six Prangri surfaces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum FidelityProfile {
    Plain = 0,
    Solid = 1,
    #[default]
    Flat = 2,
    Balanced = 3,
    Layered = 4,
    Optical = 5,
}

/// Alias matching Wave 3 and `specs/morph.md` terminology for [`FidelityProfile`].
pub type FidelityTier = FidelityProfile;

impl FidelityProfile {
    /// Wire/spec alias for [`Self::Plain`] (`F0`).
    pub const F0: Self = Self::Plain;
    /// Wire/spec alias for [`Self::Solid`] (`F1`).
    pub const F1: Self = Self::Solid;
    /// Wire/spec alias for [`Self::Flat`] (`F2`).
    pub const F2: Self = Self::Flat;
    /// Wire/spec alias for [`Self::Balanced`] (`F3`).
    pub const F3: Self = Self::Balanced;
    /// Wire/spec alias for [`Self::Layered`] (`F4`).
    pub const F4: Self = Self::Layered;
    /// Wire/spec alias for [`Self::Optical`] (`F5`).
    pub const F5: Self = Self::Optical;

    /// Parses a tier slug, accepting canonical names, `f0`-`f5`, and legacy `v0.0.1` aliases.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "f0" | "plain" | "terminal" => Some(Self::Plain),
            "f1" | "solid" | "embedded" => Some(Self::Solid),
            "f2" | "flat" => Some(Self::Flat),
            "f3" | "balanced" => Some(Self::Balanced),
            "f4" | "layered" | "full" => Some(Self::Layered),
            "f5" | "optical" => Some(Self::Optical),
            _ => None,
        }
    }

    /// Wire slug used in golden conformance vectors and logs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Solid => "solid",
            Self::Flat => "flat",
            Self::Balanced => "balanced",
            Self::Layered => "layered",
            Self::Optical => "optical",
        }
    }

    /// Returns the numeric tier index (`0..=5`).
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Returns the canonical display tier name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plain => "Plain",
            Self::Solid => "Solid",
            Self::Flat => "Flat",
            Self::Balanced => "Balanced",
            Self::Layered => "Layered",
            Self::Optical => "Optical",
        }
    }

    /// Returns the canonical `0..=100` slider percentage detent for this tier.
    #[must_use]
    pub const fn default_level_pct(self) -> u8 {
        match self {
            Self::Plain => 0,
            Self::Solid => 20,
            Self::Flat => 40,
            Self::Balanced => 60,
            Self::Layered => 80,
            Self::Optical => 100,
        }
    }

    /// Returns the canonical fixed-point effect mix (`0..=10_000 bps`) for this tier.
    #[must_use]
    pub const fn default_effect_mix_bps(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 2_000,
            Self::Flat => 4_000,
            Self::Balanced => 6_000,
            Self::Layered => 8_000,
            Self::Optical => EFFECT_MIX_FULL_BPS,
        }
    }

    /// Reports whether non-safety elevation shadows are allowed at this tier.
    #[must_use]
    pub const fn allows_shadows(self) -> bool {
        (self as u8) >= (Self::Balanced as u8)
    }

    /// Reports whether APCA-verified contrast scrims are allowed at this tier.
    #[must_use]
    pub const fn allows_scrim(self) -> bool {
        (self as u8) >= (Self::Balanced as u8)
    }

    /// Reports whether host OS vibrancy is allowed at this tier (`F4` or `F5`).
    #[must_use]
    pub const fn allows_vibrancy(self) -> bool {
        (self as u8) >= (Self::Layered as u8)
    }

    /// Reports whether audited Phase-B multi-pass optical shaders are allowed (`F5` only).
    #[must_use]
    pub const fn allows_optical_shaders(self) -> bool {
        (self as u8) == (Self::Optical as u8)
    }

    /// Reports whether finite transitions are allowed at this tier.
    #[must_use]
    pub const fn allows_motion(self) -> bool {
        (self as u8) >= (Self::Balanced as u8)
    }

    /// Returns the concentric card corner radius in logical pixels for this tier.
    #[must_use]
    pub const fn card_radius_px(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 4,
            Self::Flat => 8,
            Self::Balanced => 12,
            Self::Layered | Self::Optical => 14,
        }
    }

    /// Returns the concentric control corner radius in logical pixels for this tier.
    #[must_use]
    pub const fn control_radius_px(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 3,
            Self::Flat => 8,
            Self::Balanced | Self::Layered | Self::Optical => 10,
        }
    }

    /// Returns the concentric inner corner radius (3 px inset from control radius).
    #[must_use]
    pub const fn inner_radius_px(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 2,
            Self::Flat => 5,
            Self::Balanced | Self::Layered | Self::Optical => 7,
        }
    }

    /// Returns the static badge corner radius in logical pixels for this tier.
    #[must_use]
    pub const fn badge_radius_px(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 2,
            Self::Flat => 4,
            Self::Balanced | Self::Layered | Self::Optical => 6,
        }
    }

    /// Returns the full-pill corner radius in logical pixels for this tier.
    #[must_use]
    pub const fn pill_radius_px(self) -> u16 {
        match self {
            Self::Plain => 0,
            Self::Solid => 4,
            Self::Flat | Self::Balanced | Self::Layered | Self::Optical => 999,
        }
    }

    /// Steps down one tier, saturating at [`Self::Plain`].
    #[must_use]
    pub const fn step_down(self) -> Self {
        match self {
            Self::Plain | Self::Solid => Self::Plain,
            Self::Flat => Self::Solid,
            Self::Balanced => Self::Flat,
            Self::Layered => Self::Balanced,
            Self::Optical => Self::Layered,
        }
    }

    /// Steps up one tier, saturating at [`Self::Optical`].
    #[must_use]
    pub const fn step_up(self) -> Self {
        match self {
            Self::Plain => Self::Solid,
            Self::Solid => Self::Flat,
            Self::Flat => Self::Balanced,
            Self::Balanced => Self::Layered,
            Self::Layered | Self::Optical => Self::Optical,
        }
    }

    /// Converts a compact `u8` tag (`0..=5`) into a [`FidelityProfile`].
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Plain),
            1 => Some(Self::Solid),
            2 => Some(Self::Flat),
            3 => Some(Self::Balanced),
            4 => Some(Self::Layered),
            5 => Some(Self::Optical),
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
/// Critical VRAM headroom threshold (`< 512 MiB` free) triggering immediate drop.
pub const CRITICAL_VRAM_FREE_BYTES: u64 = 512 * 1024 * 1024;
/// Elevated VRAM headroom threshold (`< 1,024 MiB` free) triggering soft drop.
pub const ELEVATED_VRAM_FREE_BYTES: u64 = 1_024 * 1024 * 1024;
/// Critical VRAM utilization ratio (`>= 90% = 9_000 bps`) triggering immediate drop.
pub const CRITICAL_VRAM_USAGE_BPS: u16 = 9_000;
/// Elevated VRAM utilization ratio (`>= 80% = 8_000 bps`) triggering soft drop.
pub const ELEVATED_VRAM_USAGE_BPS: u16 = 8_000;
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
    /// SBC (`pn-sbc`) ceiling: `F0..=F1`.
    pub const SBC: Self = Self {
        min: FidelityProfile::Plain,
        max: FidelityProfile::Solid,
    };

    /// Software rasterizer ceiling: `F0..=F1`.
    pub const SOFTWARE: Self = Self {
        min: FidelityProfile::Plain,
        max: FidelityProfile::Solid,
    };

    /// Mobile host ceiling: `F1..=F3`.
    pub const MOBILE: Self = Self {
        min: FidelityProfile::Solid,
        max: FidelityProfile::Balanced,
    };

    /// Tablet host ceiling: `F1..=F3`.
    pub const TABLET: Self = Self {
        min: FidelityProfile::Solid,
        max: FidelityProfile::Balanced,
    };

    /// WebGPU scrim-only ceiling: `F2..=F3`.
    pub const WEB_GPU: Self = Self {
        min: FidelityProfile::Flat,
        max: FidelityProfile::Balanced,
    };

    /// Web Canvas2D fallback ceiling: `F0..=F1`.
    pub const WEB_CANVAS2D: Self = Self {
        min: FidelityProfile::Plain,
        max: FidelityProfile::Solid,
    };

    /// `10-foot` TV wallboard fixed tier: `F2..=F2`.
    pub const TV: Self = Self {
        min: FidelityProfile::Flat,
        max: FidelityProfile::Flat,
    };

    /// Desktop hardware GPU range: `F2..=F5`.
    pub const DESKTOP_HW: Self = Self {
        min: FidelityProfile::Flat,
        max: FidelityProfile::Optical,
    };

    /// Unrestricted range: `F0..=F5`.
    pub const FULL: Self = Self {
        min: FidelityProfile::Plain,
        max: FidelityProfile::Optical,
    };

    /// Creates a bounded range; inverted bounds collapse fail-closed to `max..=max`.
    pub const fn new(min: FidelityProfile, max: FidelityProfile) -> Self {
        if (min as u8) > (max as u8) {
            Self { min: max, max }
        } else {
            Self { min, max }
        }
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

/// Orthogonal display panel color space, decoupled from RAM and VRAM tiers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum DisplayColorSpace {
    #[default]
    Srgb,
    DisplayP3,
    HdrEdr,
}

impl DisplayColorSpace {
    /// Returns the canonical lowercase string identifier for this color space.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Srgb => "srgb",
            Self::DisplayP3 => "display-p3",
            Self::HdrEdr => "hdr-edr",
        }
    }
}

/// Separates renderable capability from automatic policy stepping bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceFidelityBounds {
    pub renderable: TierRange,
    pub auto_range: TierRange,
}

impl SurfaceFidelityBounds {
    /// Constructs a new renderable and auto-stepping fidelity bounds pair.
    #[must_use]
    pub const fn new(renderable: TierRange, auto_range: TierRange) -> Self {
        Self {
            renderable,
            auto_range,
        }
    }
}

/// Immutable rendering capabilities implied by a [`FidelityProfile`] tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TierCapabilities {
    pub has_vector: bool,
    pub has_elevation_motion: bool,
    pub has_p3_material: bool,
    pub has_native_vibrancy: bool,
    pub has_optical_shaders: bool,
    pub has_hdr_specular: bool,
}

/// Resolves the canonical [`TierCapabilities`] for `profile`.
#[must_use]
pub const fn tier_capabilities(profile: FidelityProfile) -> TierCapabilities {
    match profile {
        FidelityProfile::Plain | FidelityProfile::Solid => TierCapabilities {
            has_vector: false,
            has_elevation_motion: false,
            has_p3_material: false,
            has_native_vibrancy: false,
            has_optical_shaders: false,
            has_hdr_specular: false,
        },
        FidelityProfile::Flat => TierCapabilities {
            has_vector: true,
            has_elevation_motion: false,
            has_p3_material: false,
            has_native_vibrancy: false,
            has_optical_shaders: false,
            has_hdr_specular: false,
        },
        FidelityProfile::Balanced => TierCapabilities {
            has_vector: true,
            has_elevation_motion: true,
            has_p3_material: false,
            has_native_vibrancy: false,
            has_optical_shaders: false,
            has_hdr_specular: false,
        },
        FidelityProfile::Layered => TierCapabilities {
            has_vector: true,
            has_elevation_motion: true,
            has_p3_material: true,
            has_native_vibrancy: true,
            has_optical_shaders: false,
            has_hdr_specular: false,
        },
        FidelityProfile::Optical => TierCapabilities {
            has_vector: true,
            has_elevation_motion: true,
            has_p3_material: true,
            has_native_vibrancy: true,
            has_optical_shaders: true,
            has_hdr_specular: true,
        },
    }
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

/// Reason a fidelity profile was capped below `TierRange::max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClampReason {
    MemoryCritical,
    VramPressure,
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
    PeerCapabilityLackOptical,
    UserPin,
}

impl ClampReason {
    /// Returns the canonical lowercase string identifier for this clamp reason.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MemoryCritical => "memory_critical",
            Self::VramPressure => "vram_pressure",
            Self::ThermalSerious => "thermal_serious",
            Self::BatterySaver => "battery_saver",
            Self::LlmYield => "llm_yield",
            Self::FrameDeadlineMiss => "frame_deadline_miss",
            Self::SoftwareRasterizer => "software_rasterizer",
            Self::RemoteSession => "remote_session",
            Self::ReducedMotion => "reduced_motion",
            Self::ReducedTransparency => "reduced_transparency",
            Self::HighContrast => "high_contrast",
            Self::TrueBlackOled => "true_black_oled",
            Self::UnverifiedCompositor => "unverified_compositor",
            Self::OrgMdmCap => "org_mdm_cap",
            Self::PeerCapabilityLackOptical => "peer_capability_lack_optical",
            Self::UserPin => "user_pin",
        }
    }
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
    pub vram_budget_bytes: Option<u64>,
    pub vram_usage_bytes: Option<u64>,
}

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

fn vram_pressure_cap(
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
    pub display_color_space: DisplayColorSpace,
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
            display_color_space: DisplayColorSpace::Srgb,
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
        } else if self.level_pct < 70 {
            Some(FidelityProfile::Balanced)
        } else if self.level_pct < 90 {
            Some(FidelityProfile::Layered)
        } else {
            Some(FidelityProfile::Optical)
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
    pub color_space: DisplayColorSpace,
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

/// Computes the uncapped native frame interval in microseconds.
///
/// This function applies no `1..=1_000 Hz` bound. `pn-render::FramePacer` derives
/// `PacingMode::InteractiveNative` from [`RefreshRate::from_millihertz`], which clamps the
/// rate before it computes [`RefreshRate::interval_us`]. Call that path instead.
#[deprecated(
    since = "0.0.1",
    note = "use `RefreshRate::from_millihertz(mhz).interval_us()`; the pacer clamps to 1..=1_000 Hz"
)]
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
    if !tier_capabilities(profile).has_native_vibrancy || !supports_verified_backdrop_blur {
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

/// Deterministic, allocation-free integer adaptive fidelity state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorphPolicyEngine {
    tier_range: TierRange,
    current_profile: FidelityProfile,
    histogram: TumblingHistogram,
    sample_count: u32,
    window_start_ms: Option<u64>,
    last_sample_ms: Option<u64>,
    last_budget_us: u64,
    ewma_p95_us: u64,
    miss_started_ms: Option<u64>,
    stable_started_ms: Option<u64>,
    demotion_timestamps_ms: [u64; 4],
    demotion_count: u8,
    backoff_step: u8,
    cooldown_until_ms: u64,
    session_latched: bool,
    last_transition_ms: Option<u64>,
    frames_missed_deadline: u32,
    active_yield: Option<YieldSignal>,
    last_clamp_mask: FidelityClampMask,
    pending_transitions: [Option<MorphTransitionRecord>; MAX_MORPH_TRANSITION_RECORDS],
    transition_head: u8,
    transition_len: u8,
}

impl MorphPolicyEngine {
    pub fn new(tier_range: TierRange) -> Self {
        let initial = tier_range.clamp(FidelityProfile::Balanced);
        Self {
            tier_range,
            current_profile: initial,
            histogram: TumblingHistogram::new(),
            sample_count: 0,
            window_start_ms: None,
            last_sample_ms: None,
            last_budget_us: 16_670,
            ewma_p95_us: 0,
            miss_started_ms: None,
            stable_started_ms: None,
            demotion_timestamps_ms: [0u64; 4],
            demotion_count: 0,
            backoff_step: 0,
            cooldown_until_ms: 0,
            session_latched: false,
            last_transition_ms: None,
            frames_missed_deadline: 0,
            active_yield: None,
            last_clamp_mask: FidelityClampMask::NONE,
            pending_transitions: [None; MAX_MORPH_TRANSITION_RECORDS],
            transition_head: 0,
            transition_len: 0,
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

    /// Returns the active [`FidelityClampMask`] recorded by the last [`Self::evaluate`].
    #[must_use]
    pub const fn clamp_mask(&self) -> FidelityClampMask {
        self.last_clamp_mask
    }

    /// Returns the static APCA-verified scrim opacity in basis points for `theme_idx`.
    #[must_use]
    pub const fn scrim_alpha_bps(&self, theme_idx: usize) -> u16 {
        if theme_idx >= THEME_COUNT {
            Bps::MAX
        } else {
            theme_scrim_min_bps(theme_idx as u8).value()
        }
    }

    /// Returns the number of buffered transition records (`0..=10`).
    #[must_use]
    pub const fn transition_count(&self) -> usize {
        self.transition_len as usize
    }

    /// Returns the buffered transition record at chronological index `idx` without allocating.
    #[must_use]
    pub fn transition_at(&self, idx: usize) -> Option<&MorphTransitionRecord> {
        if idx >= usize::from(self.transition_len) {
            return None;
        }
        let slot = (usize::from(self.transition_head) + idx) % MAX_MORPH_TRANSITION_RECORDS;
        self.pending_transitions[slot].as_ref()
    }

    pub fn reset_backoff(&mut self) {
        self.session_latched = false;
        self.backoff_step = 0;
        self.cooldown_until_ms = 0;
        self.demotion_timestamps_ms = [0u64; 4];
        self.demotion_count = 0;
        self.miss_started_ms = None;
        self.stable_started_ms = None;
        self.frames_missed_deadline = 0;
        self.active_yield = None;
    }

    pub fn drain_transitions(&mut self) -> Vec<MorphTransitionRecord> {
        let mut out = Vec::with_capacity(usize::from(self.transition_len));
        for idx in 0..usize::from(self.transition_len) {
            let slot = (usize::from(self.transition_head) + idx) % MAX_MORPH_TRANSITION_RECORDS;
            if let Some(rec) = self.pending_transitions[slot].take() {
                out.push(rec);
            }
        }
        self.transition_head = 0;
        self.transition_len = 0;
        out
    }

    /// Records one frame duration in microseconds using the last evaluated frame budget.
    pub fn record_frame_time_us(&mut self, frame_us: u64, now_ms: u64) {
        self.record_frame_time_with_budget_us(frame_us, self.last_budget_us, now_ms);
    }

    /// Records one frame duration in microseconds against an explicit `budget_us` (`O(1)`, zero-alloc).
    pub fn record_frame_time_with_budget_us(&mut self, frame_us: u64, budget_us: u64, now_ms: u64) {
        let safe_budget = budget_us.max(1);
        self.last_budget_us = safe_budget;
        if let Some(prev) = self.last_sample_ms
            && now_ms < prev
        {
            self.histogram.clear();
            self.window_start_ms = Some(now_ms);
            self.last_sample_ms = Some(now_ms);
            self.sample_count = 0;
            return;
        }
        let win_start = *self.window_start_ms.get_or_insert(now_ms);
        if now_ms.saturating_sub(win_start) >= WINDOW_MS {
            self.histogram.clear();
            self.window_start_ms = Some(now_ms);
        }
        self.last_sample_ms = Some(now_ms);
        self.histogram.record(frame_us, safe_budget);
        self.sample_count = self.sample_count.saturating_add(1);
        let p95 = self.histogram.p95_upper_us(safe_budget).unwrap_or(0);
        if self.ewma_p95_us == 0 {
            self.ewma_p95_us = p95;
        } else {
            self.ewma_p95_us =
                (EWMA_WEIGHT_BPS * p95 + (10_000 - EWMA_WEIGHT_BPS) * self.ewma_p95_us) / 10_000;
        }
    }

    const fn cooldown_for_step(step: u8) -> (u64, bool) {
        match step {
            0 => (BASE_COOLDOWN_MS, false),
            1 => (120_000, false),
            2 => (600_000, false),
            _ => (u64::MAX, true),
        }
    }

    fn record_demotion_timestamp(&mut self, now_ms: u64) -> usize {
        let cutoff = now_ms.saturating_sub(BACKOFF_WINDOW_MS);
        let mut kept = [0u64; 4];
        let mut kept_len = 0usize;
        for &ts in self
            .demotion_timestamps_ms
            .iter()
            .take(usize::from(self.demotion_count))
        {
            if ts >= cutoff && kept_len < kept.len() {
                kept[kept_len] = ts;
                kept_len += 1;
            }
        }
        if kept_len < kept.len() {
            kept[kept_len] = now_ms;
            kept_len += 1;
        } else {
            kept.copy_within(1.., 0);
            kept[3] = now_ms;
        }
        self.demotion_timestamps_ms = kept;
        self.demotion_count = kept_len as u8;
        kept_len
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
            p99_frame_us: self
                .histogram
                .p95_upper_us(self.last_budget_us)
                .unwrap_or(self.ewma_p95_us),
            frames_missed_deadline: self.frames_missed_deadline,
            timestamp_ms: now_ms,
        };
        if usize::from(self.transition_len) < MAX_MORPH_TRANSITION_RECORDS {
            let slot = (usize::from(self.transition_head) + usize::from(self.transition_len))
                % MAX_MORPH_TRANSITION_RECORDS;
            self.pending_transitions[slot] = Some(rec);
            self.transition_len = self.transition_len.saturating_add(1);
        } else {
            let slot = usize::from(self.transition_head);
            self.pending_transitions[slot] = Some(rec);
            self.transition_head = ((slot + 1) % MAX_MORPH_TRANSITION_RECORDS) as u8;
        }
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
        let latest_pressure = pressure.iter().max_by_key(|p| p.seq).copied();
        let avail_bytes = latest_pressure
            .map(|p| p.available_bytes)
            .or(snapshot.available_ram_bytes);
        let psi_bps = latest_pressure
            .map(|p| p.psi_some_avg10_bps)
            .unwrap_or(snapshot.psi_some_avg10_bps);
        let llm_active = latest_pressure.is_some_and(|p| p.llm_active);
        let vram_budget = latest_pressure
            .and_then(|p| p.vram_budget_bytes)
            .or(snapshot.vram_budget_bytes);
        let vram_usage = latest_pressure
            .and_then(|p| p.vram_usage_bytes)
            .or(snapshot.vram_usage_bytes);

        let mut ceiling = self.tier_range.max;
        let mut reason: Option<ClampReason> = None;
        let mut immediate = false;
        let mut clamp_mask = FidelityClampMask::NONE;

        let mut apply_cap =
            |cap: FidelityProfile, r: ClampReason, is_imm: bool, flag: FidelityClampMask| {
                let clamped = self.tier_range.clamp(cap);
                clamp_mask.insert(flag);
                if (clamped as u8) < (ceiling as u8)
                    || (clamped == ceiling
                        && reason.is_none()
                        && (clamped as u8) < (self.tier_range.max as u8))
                {
                    ceiling = clamped;
                    reason = Some(r);
                    immediate = immediate || is_imm;
                } else if clamped == ceiling && is_imm && !immediate {
                    reason = Some(r);
                    immediate = true;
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
                FidelityClampMask::PROBE_UNSUPPORTED,
            );
        }

        if snapshot.gpu_kind == GpuAdapterKind::Software {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::SoftwareRasterizer,
                true,
                FidelityClampMask::SOFTWARE_BACKEND,
            );
        } else if snapshot.gpu_kind == GpuAdapterKind::Virtual {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::RemoteSession,
                false,
                FidelityClampMask::REMOTE_SESSION,
            );
        }

        if matches!(
            snapshot.remote_session,
            RemoteKind::Ssh | RemoteKind::Rdp | RemoteKind::VirtualDisplay
        ) {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::RemoteSession,
                true,
                FidelityClampMask::REMOTE_SESSION,
            );
        }

        if avail_bytes.is_some_and(|b| b < CRITICAL_AVAILABLE_RAM_BYTES)
            || psi_bps >= CRITICAL_PSI_BPS
        {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::MemoryCritical,
                true,
                FidelityClampMask::MEMORY_PRESSURE,
            );
        } else if avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
            || psi_bps >= ELEVATED_PSI_BPS
        {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::MemoryCritical,
                false,
                FidelityClampMask::MEMORY_PRESSURE,
            );
        }

        if let Some((cap, imm)) = vram_pressure_cap(vram_budget, vram_usage) {
            apply_cap(
                cap,
                ClampReason::VramPressure,
                imm,
                FidelityClampMask::VRAM_PRESSURE,
            );
        }

        if matches!(
            snapshot.thermal_state,
            ThermalLevel::Serious | ThermalLevel::Critical
        ) {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::ThermalSerious,
                true,
                FidelityClampMask::THERMAL_PRESSURE,
            );
        }

        if matches!(
            snapshot.power_source,
            PowerSource::Battery | PowerSource::LowPower
        ) {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::BatterySaver,
                false,
                if snapshot.power_source == PowerSource::LowPower {
                    FidelityClampMask::LOW_POWER_MODE
                } else {
                    FidelityClampMask::BATTERY_POWER
                },
            );
        }

        if llm_active {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::LlmYield,
                false,
                FidelityClampMask::HOST_POLICY,
            );
        }
        if let Some(yield_sig) = self.active_yield {
            apply_cap(
                yield_sig.target_ceiling,
                ClampReason::LlmYield,
                true,
                FidelityClampMask::HOST_POLICY,
            );
        }

        if snapshot.os_reduced_motion {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::ReducedMotion,
                true,
                FidelityClampMask::REDUCED_MOTION,
            );
        }
        if snapshot.os_reduced_transparency {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::ReducedTransparency,
                true,
                FidelityClampMask::REDUCED_TRANSPARENCY,
            );
        }
        if snapshot.high_contrast {
            apply_cap(
                FidelityProfile::Flat,
                ClampReason::HighContrast,
                true,
                FidelityClampMask::HIGH_CONTRAST,
            );
        }
        if snapshot.true_black_oled {
            apply_cap(
                FidelityProfile::Balanced,
                ClampReason::TrueBlackOled,
                true,
                FidelityClampMask::TRUE_BLACK_OLED,
            );
        }
        if let Some(mdm) = snapshot.org_mdm_max_fidelity {
            apply_cap(
                mdm,
                ClampReason::OrgMdmCap,
                true,
                FidelityClampMask::HOST_POLICY,
            );
        }
        if let Some(user_cap) = slider.user_ceiling() {
            apply_cap(
                user_cap,
                ClampReason::UserPin,
                false,
                FidelityClampMask::SURFACE_CEILING,
            );
        }

        let budget_us = target_budget_us(snapshot.display_refresh_mhz);
        self.last_budget_us = budget_us;
        let miss_threshold = (9_000 * budget_us) / 10_000;
        let step_up_threshold = (5_500 * budget_us) / 10_000;
        let has_samples = self.sample_count > 0;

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
            let demoted = self.tier_range.clamp(prev.step_down());
            if now_ms.saturating_sub(start) >= SUSTAINED_MISS_MS && demoted != prev {
                next = demoted;
                next_reason = Some(ClampReason::FrameDeadlineMiss);
                clamp_mask.insert(FidelityClampMask::FRAME_BUDGET);
                self.frames_missed_deadline = self.frames_missed_deadline.saturating_add(1);
                self.miss_started_ms = None;

                if self.record_demotion_timestamp(now_ms) >= 2 {
                    self.backoff_step = self.backoff_step.saturating_add(1);
                    self.demotion_timestamps_ms = [0u64; 4];
                    self.demotion_count = 0;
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
            let power_ok_for_layered = snapshot.power_source == PowerSource::Ac
                || (eligible_target as u8) < (FidelityProfile::Layered as u8);
            let env_ok = !llm_active
                && snapshot.thermal_state == ThermalLevel::Nominal
                && !avail_bytes.is_some_and(|b| b < ELEVATED_AVAILABLE_RAM_BYTES)
                && psi_bps < ELEVATED_PSI_BPS
                && power_ok_for_layered;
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
                    next = self.tier_range.clamp(prev.step_up().min(eligible_target));
                    self.stable_started_ms = None;
                }
            } else {
                self.stable_started_ms = None;
            }
        }

        self.last_clamp_mask = clamp_mask;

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

        let caps = tier_capabilities(self.current_profile);
        let effect_mix_bps = self.current_profile.default_effect_mix_bps();
        let blur_enabled = resolve_backdrop_vibrancy(
            snapshot.backdrop_mode,
            snapshot.display_refresh_mhz,
            snapshot.max_refresh_hz,
            self.current_profile,
            snapshot.supports_verified_backdrop_blur,
        ) && !snapshot.os_reduced_transparency
            && !snapshot.high_contrast
            && !snapshot.true_black_oled;
        let shadow_enabled =
            caps.has_elevation_motion && !snapshot.high_contrast && !snapshot.true_black_oled;
        let motion_horizon_ms = if snapshot.os_reduced_motion || !caps.has_elevation_motion {
            0
        } else {
            match self.current_profile {
                FidelityProfile::Balanced => 150,
                FidelityProfile::Layered => SOFT_FADE_MS.min(MAX_MOTION_HORIZON_MS),
                FidelityProfile::Optical => MAX_MOTION_HORIZON_MS,
                _ => 0,
            }
        };

        EffectIntent {
            profile: self.current_profile,
            effect_mix_bps,
            blur_enabled,
            shadow_enabled,
            motion_horizon_ms,
            shader_pass: ShaderPassId::None,
            color_space: snapshot.display_color_space,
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
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let intent = engine.evaluate(snapshot, slider, pressure, *now_ms);
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}

/// Emits the canonical 20-scenario conformance fixture covering `F0`-`F5` constraints.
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
        display_color_space: DisplayColorSpace::DisplayP3,
        max_refresh_hz: None,
        org_mdm_max_fidelity: None,
        health: ProbeHealthMap::all_live(),
    };
    let manual_layered = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Layered.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Layered),
        ..MorphSliderState::default()
    };
    let manual_optical = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Optical.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Optical),
        ..MorphSliderState::default()
    };
    let auto_slider = MorphSliderState::default();
    let llm_pressure = [ExternalPressureEvent {
        seq: 1,
        psi_some_avg10_bps: 0,
        available_bytes: 24 * 1024 * 1024 * 1024,
        llm_active: true,
        vram_budget_bytes: None,
        vram_usage_bytes: None,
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
    ); 20] = [
        (
            "auto_live_144hz_starts_balanced",
            &base,
            &auto_slider,
            &[],
            false,
        ),
        (
            "manual_144hz_layered_vibrancy",
            &base,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_480hz_layered_opaque",
            &hz480,
            &manual_layered,
            &[],
            true,
        ),
        ("sw_raster_flat", &sw, &manual_layered, &[], true),
        (
            "laptop_battery_saver_balanced",
            &battery,
            &manual_layered,
            &[],
            true,
        ),
        (
            "llm_active_yield",
            &base,
            &manual_layered,
            &llm_pressure,
            true,
        ),
        ("high_contrast_flat", &hc, &manual_layered, &[], true),
        (
            "true_black_oled_balanced",
            &oled,
            &manual_layered,
            &[],
            true,
        ),
        (
            "unknown_gpu_probe_fail_closed",
            &unknown_gpu,
            &manual_layered,
            &[],
            true,
        ),
        ("remote_ssh_terminal_flat", &ssh, &manual_layered, &[], true),
        (
            "manual_240hz_layered_opaque",
            &hz240,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_240hz_explicit_vibrancy",
            &hz240_vibrancy,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_360hz_layered_opaque",
            &hz360,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_540hz_layered_opaque",
            &hz540,
            &manual_layered,
            &[],
            true,
        ),
        (
            "zero_refresh_fallback_60hz",
            &hz0,
            &manual_layered,
            &[],
            true,
        ),
        (
            "org_mdm_tighten_only_flat",
            &mdm_flat,
            &manual_layered,
            &[],
            true,
        ),
        (
            "thermal_critical_clamp",
            &thermal_critical,
            &manual_layered,
            &[],
            true,
        ),
        (
            "os_reduced_motion_and_transparency",
            &reduced_a11y,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_144hz_optical_workstation",
            &base,
            &manual_optical,
            &[],
            true,
        ),
        (
            "manual_480hz_optical_opaque",
            &hz480,
            &manual_optical,
            &[],
            true,
        ),
    ];

    let mut out = String::from("vectors:\n");
    for (name, snapshot, slider, pressure, settle) in cases {
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let intent = if settle {
            let _ = engine.evaluate(snapshot, slider, pressure, 0);
            let _ = engine.evaluate(snapshot, slider, pressure, STABILITY_STEP_UP_MS + 1_000);
            let _ = engine.evaluate(snapshot, slider, pressure, STABILITY_STEP_UP_MS + 2_000);
            engine.evaluate(snapshot, slider, pressure, 2 * STABILITY_STEP_UP_MS + 3_000)
        } else {
            engine.evaluate(snapshot, slider, pressure, 1_000)
        };
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}

// ===========================================================================
// Allocation-free Wave-3-parity FidelityPolicyKernel & APCA scrim LUT
// (`ADR-0011`, mirrors `wave3/pn_core/src/fidelity.sn` bit-for-bit)
// ===========================================================================

/// Number of canonical Vyuha themes aligned with `pn_sbc::ALL_THEMES`.
pub const THEME_COUNT: usize = 24;

/// Number of budget-relative bins in the `750 ms` tumbling histogram (`64 B` POD).
pub const HISTOGRAM_BINS: usize = 32;

/// Duration of one tumbling frame-time measurement window in milliseconds.
pub const WINDOW_DURATION_MS: u64 = 750;

/// Minimum clean active time required before stepping up one fidelity tier (`5 s`).
pub const STEP_UP_CLEAN_ACTIVE_MS: u64 = 5_000;

/// Minimum clean active frame count required before stepping up one fidelity tier.
pub const STEP_UP_CLEAN_ACTIVE_FRAMES: u32 = 30;

/// Rate limit for non-urgent transitions in milliseconds.
pub const RATE_LIMIT_MS: u64 = 350;

/// Capacity of the inline transition history ring (zero heap allocation).
pub const TRANSITION_RING_CAP: usize = 10;

/// First-level `FRAME_BUDGET` oscillation cooldown (`30 s`).
pub const COOLDOWN_L1_MS: u64 = 30_000;

/// Second-level `FRAME_BUDGET` oscillation cooldown (`120 s`).
pub const COOLDOWN_L2_MS: u64 = 120_000;

/// Third-level `FRAME_BUDGET` oscillation cooldown (`600 s`).
pub const COOLDOWN_L3_MS: u64 = 600_000;

/// Transient `HostPolicyCeiling` preemption cooldown (`5 s`, never latches session).
pub const HOST_POLICY_COOLDOWN_MS: u64 = 5_000;

/// Scrim opacity threshold above which values snap to fully opaque `10_000 bps`.
pub const SCRIM_OPAQUE_SNAP_THRESHOLD_BPS: u16 = 9_200;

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

/// User-selected fidelity mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityMode {
    Auto,
    Pinned(FidelityProfile),
}

/// Bitmask explaining every active ceiling or clamp applied to the effective tier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FidelityClampMask(pub u16);

impl FidelityClampMask {
    pub const NONE: Self = Self(0);
    pub const SURFACE_CEILING: Self = Self(1 << 0);
    pub const SOFTWARE_BACKEND: Self = Self(1 << 1);
    pub const REMOTE_SESSION: Self = Self(1 << 2);
    pub const PROBE_UNSUPPORTED: Self = Self(1 << 3);
    pub const REDUCED_MOTION: Self = Self(1 << 4);
    pub const REDUCED_TRANSPARENCY: Self = Self(1 << 5);
    pub const HIGH_CONTRAST: Self = Self(1 << 6);
    pub const TRUE_BLACK_OLED: Self = Self(1 << 7);
    pub const BATTERY_POWER: Self = Self(1 << 8);
    pub const LOW_POWER_MODE: Self = Self(1 << 9);
    pub const THERMAL_PRESSURE: Self = Self(1 << 10);
    pub const MEMORY_PRESSURE: Self = Self(1 << 11);
    pub const FRAME_BUDGET: Self = Self(1 << 12);
    pub const HOST_POLICY: Self = Self(1 << 13);
    pub const VRAM_PRESSURE: Self = Self(1 << 14);
    pub const SHADER_BREAKER: Self = Self(1 << 15);

    /// Wraps raw bit flags.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// Returns raw bit flags.
    #[must_use]
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Reports whether zero clamp flags are active.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Reports whether all bits in `flag` are set.
    #[must_use]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Sets `flag` in place.
    pub const fn insert(&mut self, flag: Self) {
        self.0 |= flag.0;
    }

    /// Clears `flag` in place.
    pub const fn remove(&mut self, flag: Self) {
        self.0 &= !flag.0;
    }

    /// Returns the union of two masks.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Opaque host-supplied ceiling keeping domain-specific rules out of `pn-core`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HostPolicyCeiling {
    pub max_tier: FidelityProfile,
    pub domain_id: u16,
    pub reason_code: u16,
}

/// Requested backdrop presentation mode for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityBackdropMode {
    Auto,
    Opaque,
    ScrimOnly,
    Vibrancy,
}

/// Window-creation latched backdrop capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LatchedBackdropCap {
    Opaque,
    ScrimOnly,
    Vibrancy,
}

/// Effective per-frame backdrop presentation without recreating the OS window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectiveBackdropPresentation {
    OpaqueOccluded,
    TranslucentWithScrim { scrim_min_bps: Bps },
}

/// Health status for one host telemetry probe in [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityProbeHealth {
    Ok,
    Degraded,
    Unsupported,
    Failed,
}

/// Health status map across all five host capability probe channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FidelityProbeHealthMap {
    pub gpu: FidelityProbeHealth,
    pub display: FidelityProbeHealth,
    pub power: FidelityProbeHealth,
    pub thermal: FidelityProbeHealth,
    pub memory: FidelityProbeHealth,
}

impl FidelityProbeHealthMap {
    /// Returns a map reporting all probes operational.
    #[must_use]
    pub const fn all_ok() -> Self {
        Self {
            gpu: FidelityProbeHealth::Ok,
            display: FidelityProbeHealth::Ok,
            power: FidelityProbeHealth::Ok,
            thermal: FidelityProbeHealth::Ok,
            memory: FidelityProbeHealth::Ok,
        }
    }

    /// Returns the default headless fail-closed probe map.
    #[must_use]
    pub const fn headless_unsupported() -> Self {
        Self {
            gpu: FidelityProbeHealth::Unsupported,
            display: FidelityProbeHealth::Unsupported,
            power: FidelityProbeHealth::Unsupported,
            thermal: FidelityProbeHealth::Unsupported,
            memory: FidelityProbeHealth::Unsupported,
        }
    }

    /// Reports whether any probe is `Unsupported` or `Failed`.
    #[must_use]
    pub const fn any_unsupported_or_failed(self) -> bool {
        matches!(
            self.gpu,
            FidelityProbeHealth::Unsupported | FidelityProbeHealth::Failed
        ) || matches!(
            self.display,
            FidelityProbeHealth::Unsupported | FidelityProbeHealth::Failed
        ) || matches!(
            self.power,
            FidelityProbeHealth::Unsupported | FidelityProbeHealth::Failed
        ) || matches!(
            self.thermal,
            FidelityProbeHealth::Unsupported | FidelityProbeHealth::Failed
        ) || matches!(
            self.memory,
            FidelityProbeHealth::Unsupported | FidelityProbeHealth::Failed
        )
    }
}

/// Host graphics adapter class for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityAdapterKind {
    HardwareDiscrete,
    HardwareIntegrated,
    Software,
    Headless,
}

/// Host power source state for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityPowerSource {
    Ac,
    Battery,
    LowPowerBattery,
    Unknown,
}

/// Host thermal pressure state for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityThermalLevel {
    Nominal,
    Fair,
    Serious,
    Critical,
}

/// Session transport classification for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityRemoteKind {
    Local,
    Rdp,
    Vnc,
    Ssh,
    Headless,
}

/// Kernel shader pass identifiers for Phase-B GPU backends.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FidelityShaderPass {
    None = 0,
    ScrimTint = 1,
    KawaseDown = 2,
    KawaseUp = 3,
    VibrancyComposite = 4,
}

/// Copyable pure-data host snapshot for [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityHostSnapshot {
    pub surface_range: TierRange,
    pub refresh_rate: RefreshRate,
    pub adapter_kind: FidelityAdapterKind,
    pub power_source: FidelityPowerSource,
    pub thermal_level: FidelityThermalLevel,
    pub remote_kind: FidelityRemoteKind,
    pub probe_health: FidelityProbeHealthMap,
    pub backdrop_mode: FidelityBackdropMode,
    pub theme_index: u8,
    pub reduced_motion: bool,
    pub reduced_transparency: bool,
    pub high_contrast: bool,
    pub true_black_oled: bool,
    pub memory_pressure: bool,
    pub software_fallback: bool,
}

impl Default for FidelityHostSnapshot {
    fn default() -> Self {
        Self {
            surface_range: TierRange::DESKTOP_HW,
            refresh_rate: RefreshRate::default(),
            adapter_kind: FidelityAdapterKind::HardwareDiscrete,
            power_source: FidelityPowerSource::Ac,
            thermal_level: FidelityThermalLevel::Nominal,
            remote_kind: FidelityRemoteKind::Local,
            probe_health: FidelityProbeHealthMap::all_ok(),
            backdrop_mode: FidelityBackdropMode::Auto,
            theme_index: 0,
            reduced_motion: false,
            reduced_transparency: false,
            high_contrast: false,
            true_black_oled: false,
            memory_pressure: false,
            software_fallback: false,
        }
    }
}

/// External host pressure update routed through `PrangriWorkbench` host methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FidelityPressureEvent {
    pub host_ceiling: Option<HostPolicyCeiling>,
    pub software_fallback: bool,
    pub memory_pressure: bool,
    pub thermal_level: Option<FidelityThermalLevel>,
    pub power_source: Option<FidelityPowerSource>,
    pub pressure_active: bool,
}

/// Externally observable fidelity state snapshot from [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityControlState {
    pub mode: FidelityMode,
    pub requested: FidelityProfile,
    pub effective: FidelityProfile,
    pub clamp_mask: FidelityClampMask,
    pub latched_backdrop: LatchedBackdropCap,
    pub backdrop: EffectiveBackdropPresentation,
    pub oscillation_level: u8,
    pub session_latched: bool,
    pub ewma_p95_us: u64,
}

/// Resolved rendering intent derived from [`FidelityControlState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityEffectIntent {
    pub tier: FidelityProfile,
    pub allow_shadows: bool,
    pub allow_motion: bool,
    pub transition_ms: u16,
    pub backdrop: EffectiveBackdropPresentation,
    pub shader_pass: FidelityShaderPass,
}

/// One inline transition log entry stored inside [`FidelityPolicyKernel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityTransitionRecord {
    pub from: FidelityProfile,
    pub to: FidelityProfile,
    pub clamp_mask: FidelityClampMask,
    pub timestamp_ms: u64,
    pub urgent_bypass: bool,
}

impl FidelityTransitionRecord {
    const EMPTY: Self = Self {
        from: FidelityProfile::Plain,
        to: FidelityProfile::Plain,
        clamp_mask: FidelityClampMask::NONE,
        timestamp_ms: 0,
        urgent_bypass: false,
    };
}

/// Initial startup verdict latched when [`FidelityPolicyKernel::new`] executes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityStartupVerdict {
    pub initial_tier: FidelityProfile,
    pub clamp_mask: FidelityClampMask,
    pub latched_backdrop: LatchedBackdropCap,
    pub timestamp_ms: u64,
}

/// Fixed-size `64 B` POD `32`-bin budget-relative frame histogram.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TumblingHistogram {
    bins: [u16; HISTOGRAM_BINS],
}

impl Default for TumblingHistogram {
    fn default() -> Self {
        Self::new()
    }
}

impl TumblingHistogram {
    /// Creates a zeroed `32`-bin histogram.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bins: [0u16; HISTOGRAM_BINS],
        }
    }

    /// Inserts one frame duration in `O(1)` using budget-relative binning (`u128` safe).
    ///
    /// Exact on-budget frames (`frame_us == budget_us`) land in bin `15` (upper bound
    /// `== budget_us`), while any frame strictly over budget (`frame_us > budget_us`)
    /// lands in bin `16+` (upper bound `> budget_us`, fail-closed).
    pub fn record(&mut self, frame_us: u64, budget_us: u64) {
        let safe_budget = if budget_us == 0 { 1 } else { budget_us };
        let scaled = if frame_us == 0 {
            0u128
        } else {
            (u128::from(frame_us).saturating_mul(16)).saturating_sub(1) / u128::from(safe_budget)
        };
        let idx = if scaled >= (HISTOGRAM_BINS as u128) {
            HISTOGRAM_BINS - 1
        } else {
            scaled as usize
        };
        self.bins[idx] = self.bins[idx].saturating_add(1);
    }

    /// Extracts the upper-bound fail-closed `p95` duration in microseconds across `32` bins.
    #[must_use]
    pub fn p95_upper_us(&self, budget_us: u64) -> Option<u64> {
        let safe_budget = if budget_us == 0 { 1 } else { budget_us };
        let mut total = 0u64;
        for &count in &self.bins {
            total = total.saturating_add(u64::from(count));
        }
        if total == 0 {
            return None;
        }
        let target_rank = (total.saturating_mul(95)).div_ceil(100);
        let mut cum = 0u64;
        let mut chosen_bin = HISTOGRAM_BINS - 1;
        for (idx, &count) in self.bins.iter().enumerate() {
            cum = cum.saturating_add(u64::from(count));
            if cum >= target_rank {
                chosen_bin = idx;
                break;
            }
        }
        let upper = (u128::from(chosen_bin as u64 + 1).saturating_mul(u128::from(safe_budget)))
            .div_ceil(16);
        Some(if upper > u128::from(u64::MAX) {
            u64::MAX
        } else {
            upper as u64
        })
    }

    /// Resets all `32` bins to zero.
    pub fn clear(&mut self) {
        self.bins = [0u16; HISTOGRAM_BINS];
    }
}

/// Computes the window-creation latched backdrop capability.
#[must_use]
pub const fn latch_backdrop_cap(
    mode: FidelityBackdropMode,
    refresh_rate: RefreshRate,
    surface_range: TierRange,
) -> LatchedBackdropCap {
    if (surface_range.max as u8) < (FidelityProfile::Balanced as u8) {
        return LatchedBackdropCap::Opaque;
    }
    match mode {
        FidelityBackdropMode::Opaque => LatchedBackdropCap::Opaque,
        FidelityBackdropMode::ScrimOnly => LatchedBackdropCap::ScrimOnly,
        FidelityBackdropMode::Vibrancy => {
            if refresh_rate.is_high_rate_opaque()
                || (surface_range.max as u8) < (FidelityProfile::Layered as u8)
            {
                LatchedBackdropCap::Opaque
            } else {
                LatchedBackdropCap::Vibrancy
            }
        }
        FidelityBackdropMode::Auto => {
            if refresh_rate.is_high_rate_opaque() {
                LatchedBackdropCap::Opaque
            } else if (surface_range.max as u8) >= (FidelityProfile::Layered as u8) {
                LatchedBackdropCap::Vibrancy
            } else {
                LatchedBackdropCap::ScrimOnly
            }
        }
    }
}

fn evaluate_kernel_ceiling(
    snapshot: &FidelityHostSnapshot,
    host_ceiling: Option<HostPolicyCeiling>,
) -> (FidelityProfile, FidelityClampMask) {
    let mut cap = snapshot.surface_range.max;
    let mut mask = FidelityClampMask::NONE;

    if snapshot.software_fallback || snapshot.adapter_kind == FidelityAdapterKind::Software {
        if (FidelityProfile::Solid as u8) < (cap as u8) {
            cap = FidelityProfile::Solid;
        }
        mask.insert(FidelityClampMask::SOFTWARE_BACKEND);
    }

    match snapshot.remote_kind {
        FidelityRemoteKind::Local => {}
        FidelityRemoteKind::Rdp | FidelityRemoteKind::Vnc => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::REMOTE_SESSION);
        }
        FidelityRemoteKind::Ssh | FidelityRemoteKind::Headless => {
            cap = FidelityProfile::Plain;
            mask.insert(FidelityClampMask::REMOTE_SESSION);
        }
    }

    if snapshot.adapter_kind == FidelityAdapterKind::Headless {
        cap = FidelityProfile::Plain;
        mask.insert(FidelityClampMask::REMOTE_SESSION);
    }

    if snapshot.probe_health.any_unsupported_or_failed() {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::PROBE_UNSUPPORTED);
    }

    if snapshot.reduced_motion {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::REDUCED_MOTION);
    }

    if snapshot.reduced_transparency {
        if (FidelityProfile::Balanced as u8) < (cap as u8) {
            cap = FidelityProfile::Balanced;
        }
        mask.insert(FidelityClampMask::REDUCED_TRANSPARENCY);
    }

    if snapshot.high_contrast {
        if (FidelityProfile::Flat as u8) < (cap as u8) {
            cap = FidelityProfile::Flat;
        }
        mask.insert(FidelityClampMask::HIGH_CONTRAST);
    }

    if snapshot.true_black_oled {
        if (FidelityProfile::Flat as u8) < (cap as u8) {
            cap = FidelityProfile::Flat;
        }
        mask.insert(FidelityClampMask::TRUE_BLACK_OLED);
    }

    match snapshot.power_source {
        FidelityPowerSource::Ac | FidelityPowerSource::Unknown => {}
        FidelityPowerSource::Battery => {
            if (FidelityProfile::Balanced as u8) < (cap as u8) {
                cap = FidelityProfile::Balanced;
            }
            mask.insert(FidelityClampMask::BATTERY_POWER);
        }
        FidelityPowerSource::LowPowerBattery => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::LOW_POWER_MODE);
        }
    }

    match snapshot.thermal_level {
        FidelityThermalLevel::Nominal | FidelityThermalLevel::Fair => {}
        FidelityThermalLevel::Serious => {
            if (FidelityProfile::Flat as u8) < (cap as u8) {
                cap = FidelityProfile::Flat;
            }
            mask.insert(FidelityClampMask::THERMAL_PRESSURE);
        }
        FidelityThermalLevel::Critical => {
            if (FidelityProfile::Solid as u8) < (cap as u8) {
                cap = FidelityProfile::Solid;
            }
            mask.insert(FidelityClampMask::THERMAL_PRESSURE);
        }
    }

    if snapshot.memory_pressure {
        if (FidelityProfile::Solid as u8) < (cap as u8) {
            cap = FidelityProfile::Solid;
        }
        mask.insert(FidelityClampMask::MEMORY_PRESSURE);
    }

    if let Some(policy) = host_ceiling {
        if (policy.max_tier as u8) < (cap as u8) {
            cap = policy.max_tier;
        }
        mask.insert(FidelityClampMask::HOST_POLICY);
    }

    let min_floor = snapshot.surface_range.min;
    let effective_cap = if (cap as u8) < (min_floor as u8)
        && !mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
        && !mask.contains(FidelityClampMask::MEMORY_PRESSURE)
        && !mask.contains(FidelityClampMask::REMOTE_SESSION)
        && !mask.contains(FidelityClampMask::THERMAL_PRESSURE)
        && !mask.contains(FidelityClampMask::HOST_POLICY)
    {
        min_floor
    } else {
        cap
    };

    (effective_cap, mask)
}

fn resolve_kernel_backdrop(
    tier: FidelityProfile,
    latched: LatchedBackdropCap,
    snapshot: &FidelityHostSnapshot,
) -> EffectiveBackdropPresentation {
    if (tier as u8) <= (FidelityProfile::Flat as u8)
        || latched == LatchedBackdropCap::Opaque
        || snapshot.software_fallback
        || snapshot.adapter_kind == FidelityAdapterKind::Software
        || snapshot.high_contrast
        || snapshot.true_black_oled
        || snapshot.reduced_transparency
        || snapshot.refresh_rate.is_high_rate_opaque()
    {
        return EffectiveBackdropPresentation::OpaqueOccluded;
    }
    let scrim = theme_scrim_min_bps(snapshot.theme_index);
    if scrim.is_opaque() {
        EffectiveBackdropPresentation::OpaqueOccluded
    } else {
        EffectiveBackdropPresentation::TranslucentWithScrim {
            scrim_min_bps: scrim,
        }
    }
}

const fn is_urgent_mask(mask: FidelityClampMask) -> bool {
    mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
        || mask.contains(FidelityClampMask::MEMORY_PRESSURE)
        || mask.contains(FidelityClampMask::THERMAL_PRESSURE)
        || mask.contains(FidelityClampMask::HIGH_CONTRAST)
        || mask.contains(FidelityClampMask::TRUE_BLACK_OLED)
        || mask.contains(FidelityClampMask::HOST_POLICY)
        || mask.contains(FidelityClampMask::REMOTE_SESSION)
}

const fn kernel_cooldown_for_level(level: u8) -> u64 {
    match level {
        0 => 0,
        1 => COOLDOWN_L1_MS,
        2 => COOLDOWN_L2_MS,
        _ => COOLDOWN_L3_MS,
    }
}

/// Fixed-layout `Copy` adaptive fidelity policy kernel mirroring `wave3/pn_core/src/fidelity.sn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FidelityPolicyKernel {
    snapshot: FidelityHostSnapshot,
    mode: FidelityMode,
    effective: FidelityProfile,
    budget_tier: FidelityProfile,
    clamp_mask: FidelityClampMask,
    host_ceiling: Option<HostPolicyCeiling>,
    latched_backdrop: LatchedBackdropCap,
    histogram: TumblingHistogram,
    window_start_ms: u64,
    ewma_p95_us: u64,
    ewma_initialized: bool,
    last_timestamp_ms: u64,
    last_transition_ms: u64,
    quiescent_wall_ms: u64,
    clean_active_ms: u64,
    clean_active_frames: u32,
    active_cooldown_ms: u64,
    oscillation_level: u8,
    session_latched: bool,
    transitions: [FidelityTransitionRecord; TRANSITION_RING_CAP],
    transition_head: usize,
    transition_len: usize,
    startup_verdict: FidelityStartupVerdict,
}

impl FidelityPolicyKernel {
    /// Initializes a new policy kernel from a host snapshot and monotonic timestamp.
    #[must_use]
    pub fn new(snapshot: FidelityHostSnapshot, now_ms: u64) -> Self {
        let latched_backdrop = latch_backdrop_cap(
            snapshot.backdrop_mode,
            snapshot.refresh_rate,
            snapshot.surface_range,
        );
        let (cap, mut mask) = evaluate_kernel_ceiling(&snapshot, None);
        let requested = snapshot.surface_range.max;
        let effective = if (requested as u8) > (cap as u8) {
            if mask.is_empty() {
                mask.insert(FidelityClampMask::SURFACE_CEILING);
            }
            cap
        } else {
            requested
        };
        let startup_verdict = FidelityStartupVerdict {
            initial_tier: effective,
            clamp_mask: mask,
            latched_backdrop,
            timestamp_ms: now_ms,
        };
        Self {
            snapshot,
            mode: FidelityMode::Auto,
            effective,
            budget_tier: effective,
            clamp_mask: mask,
            host_ceiling: None,
            latched_backdrop,
            histogram: TumblingHistogram::new(),
            window_start_ms: now_ms,
            ewma_p95_us: 0,
            ewma_initialized: false,
            last_timestamp_ms: now_ms,
            last_transition_ms: now_ms,
            quiescent_wall_ms: 0,
            clean_active_ms: 0,
            clean_active_frames: 0,
            active_cooldown_ms: 0,
            oscillation_level: 0,
            session_latched: false,
            transitions: [FidelityTransitionRecord::EMPTY; TRANSITION_RING_CAP],
            transition_head: 0,
            transition_len: 0,
            startup_verdict,
        }
    }

    fn advance_clock(&mut self, now_ms: u64) -> u64 {
        if now_ms < self.last_timestamp_ms {
            self.last_timestamp_ms = now_ms;
            self.window_start_ms = now_ms;
            self.last_transition_ms = now_ms;
            return 0;
        }
        let dt = now_ms.saturating_sub(self.last_timestamp_ms);
        self.last_timestamp_ms = now_ms;
        self.quiescent_wall_ms = self.quiescent_wall_ms.saturating_add(dt);
        dt
    }

    fn record_transition(
        &mut self,
        from: FidelityProfile,
        to: FidelityProfile,
        mask: FidelityClampMask,
        now_ms: u64,
        urgent_bypass: bool,
    ) {
        let rec = FidelityTransitionRecord {
            from,
            to,
            clamp_mask: mask,
            timestamp_ms: now_ms,
            urgent_bypass,
        };
        let slot = (self.transition_head + self.transition_len) % TRANSITION_RING_CAP;
        if self.transition_len < TRANSITION_RING_CAP {
            self.transitions[slot] = rec;
            self.transition_len += 1;
        } else {
            self.transitions[self.transition_head] = rec;
            self.transition_head = (self.transition_head + 1) % TRANSITION_RING_CAP;
        }
        self.last_transition_ms = now_ms;
    }

    fn recompute(&mut self, now_ms: u64, bypass_rate_limit: bool) -> FidelityControlState {
        let requested = match self.mode {
            FidelityMode::Auto => self.snapshot.surface_range.max,
            FidelityMode::Pinned(tier) => tier,
        };
        let (cap, mut mask) = evaluate_kernel_ceiling(&self.snapshot, self.host_ceiling);
        let mut target = requested;

        if (target as u8) > (cap as u8) {
            if mask.is_empty() {
                mask.insert(FidelityClampMask::SURFACE_CEILING);
            }
            target = cap;
        } else if (target as u8) > (self.snapshot.surface_range.max as u8) {
            mask.insert(FidelityClampMask::SURFACE_CEILING);
            target = self.snapshot.surface_range.max;
        }

        if matches!(self.mode, FidelityMode::Auto) && (self.budget_tier as u8) < (target as u8) {
            target = self.budget_tier;
            mask.insert(FidelityClampMask::FRAME_BUDGET);
        }

        if (target as u8) < (self.snapshot.surface_range.min as u8)
            && !mask.contains(FidelityClampMask::SOFTWARE_BACKEND)
            && !mask.contains(FidelityClampMask::MEMORY_PRESSURE)
            && !mask.contains(FidelityClampMask::REMOTE_SESSION)
            && !mask.contains(FidelityClampMask::THERMAL_PRESSURE)
            && !mask.contains(FidelityClampMask::HOST_POLICY)
        {
            target = self.snapshot.surface_range.min;
        }

        let prev = self.effective;
        let urgent = bypass_rate_limit || ((target as u8) < (prev as u8) && is_urgent_mask(mask));
        let elapsed_since_tx = now_ms.saturating_sub(self.last_transition_ms);

        if target != prev && (urgent || elapsed_since_tx >= RATE_LIMIT_MS) {
            self.effective = target;
            self.record_transition(prev, target, mask, now_ms, urgent);
        }
        self.clamp_mask = mask;
        self.state()
    }

    /// Updates user-requested [`FidelityMode`] (`Auto` or `Pinned(tier)`).
    pub fn set_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        self.mode = mode;
        if let FidelityMode::Pinned(tier) = mode {
            self.budget_tier = tier;
        }
        self.recompute(now_ms, true)
    }

    /// Replaces the host capability snapshot while preserving `latched_backdrop`.
    pub fn update_snapshot(
        &mut self,
        snapshot: FidelityHostSnapshot,
        now_ms: u64,
    ) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        self.snapshot = snapshot;
        self.recompute(now_ms, false)
    }

    /// Applies an external pressure update with `0 ms` downward bypass and zero backoff churn.
    pub fn apply_external_pressure(
        &mut self,
        event: FidelityPressureEvent,
        now_ms: u64,
    ) -> FidelityControlState {
        let _ = self.advance_clock(now_ms);
        let prev_host_ceiling = self.host_ceiling;

        if event.software_fallback {
            self.snapshot.software_fallback = true;
        }
        if event.memory_pressure {
            self.snapshot.memory_pressure = true;
        }
        if let Some(thermal) = event.thermal_level {
            self.snapshot.thermal_level = thermal;
        }
        if let Some(power) = event.power_source {
            self.snapshot.power_source = power;
        }
        if event.pressure_active {
            if let Some(ceiling) = event.host_ceiling {
                self.host_ceiling = Some(ceiling);
                if prev_host_ceiling.is_none() && self.active_cooldown_ms < HOST_POLICY_COOLDOWN_MS
                {
                    self.active_cooldown_ms = HOST_POLICY_COOLDOWN_MS;
                }
                self.quiescent_wall_ms = 0;
                self.clean_active_ms = 0;
                self.clean_active_frames = 0;
            }
        } else if event.host_ceiling.is_some() || prev_host_ceiling.is_some() {
            self.host_ceiling = None;
        }

        self.recompute(now_ms, true)
    }

    /// Records one completed frame duration and evaluates `750 ms` tumbling hysteresis.
    pub fn record_frame(&mut self, frame_us: u64, now_ms: u64) -> FidelityControlState {
        let dt_ms = self.advance_clock(now_ms);
        let budget_us = self.snapshot.refresh_rate.interval_us().max(1);

        self.histogram.record(frame_us, budget_us);
        let active_dt = if dt_ms > WINDOW_DURATION_MS {
            WINDOW_DURATION_MS
        } else {
            dt_ms
        };
        if frame_us <= budget_us {
            self.clean_active_ms = self.clean_active_ms.saturating_add(active_dt);
            self.clean_active_frames = self.clean_active_frames.saturating_add(1);
        } else {
            self.clean_active_ms = 0;
            self.clean_active_frames = 0;
        }

        let window_elapsed = now_ms.saturating_sub(self.window_start_ms);
        if window_elapsed >= WINDOW_DURATION_MS {
            let window_p95 = self.histogram.p95_upper_us(budget_us);
            if let Some(p95) = window_p95 {
                if !self.ewma_initialized {
                    self.ewma_p95_us = p95;
                    self.ewma_initialized = true;
                } else {
                    self.ewma_p95_us =
                        (self.ewma_p95_us.saturating_mul(3).saturating_add(p95) + 2) / 4;
                }
            }
            self.histogram.clear();
            self.window_start_ms = now_ms;

            if matches!(self.mode, FidelityMode::Auto) && self.ewma_initialized {
                let current_over = window_p95.is_some_and(|p95| p95 > budget_us);
                let over_budget = current_over && self.ewma_p95_us > budget_us;
                if over_budget {
                    self.clean_active_ms = 0;
                    self.clean_active_frames = 0;
                    self.quiescent_wall_ms = 0;
                    if (self.budget_tier as u8) > (self.snapshot.surface_range.min as u8) {
                        self.budget_tier = self.budget_tier.step_down();
                    }
                    self.oscillation_level = self.oscillation_level.saturating_add(1);
                    if self.oscillation_level >= 4 {
                        self.session_latched = true;
                        self.active_cooldown_ms = COOLDOWN_L3_MS;
                    } else {
                        self.active_cooldown_ms = kernel_cooldown_for_level(self.oscillation_level);
                    }
                    return self.recompute(now_ms, true);
                } else if !self.session_latched
                    && self.ewma_p95_us <= budget_us
                    && self.quiescent_wall_ms >= self.active_cooldown_ms
                    && self.clean_active_ms >= STEP_UP_CLEAN_ACTIVE_MS
                    && self.clean_active_frames >= STEP_UP_CLEAN_ACTIVE_FRAMES
                    && (self.budget_tier as u8) < (self.snapshot.surface_range.max as u8)
                {
                    self.budget_tier = self.budget_tier.step_up();
                    self.clean_active_ms = 0;
                    self.clean_active_frames = 0;
                    self.quiescent_wall_ms = 0;
                    return self.recompute(now_ms, false);
                }
            }
        }

        self.recompute(now_ms, false)
    }

    /// Returns the current externally observable [`FidelityControlState`].
    #[must_use]
    pub fn state(&self) -> FidelityControlState {
        let requested = match self.mode {
            FidelityMode::Auto => self.snapshot.surface_range.max,
            FidelityMode::Pinned(tier) => tier,
        };
        let backdrop =
            resolve_kernel_backdrop(self.effective, self.latched_backdrop, &self.snapshot);
        FidelityControlState {
            mode: self.mode,
            requested,
            effective: self.effective,
            clamp_mask: self.clamp_mask,
            latched_backdrop: self.latched_backdrop,
            backdrop,
            oscillation_level: self.oscillation_level,
            session_latched: self.session_latched,
            ewma_p95_us: self.ewma_p95_us,
        }
    }

    /// Returns the resolved [`FidelityEffectIntent`] for the active fidelity tier.
    #[must_use]
    pub fn effect_intent(&self) -> FidelityEffectIntent {
        let backdrop =
            resolve_kernel_backdrop(self.effective, self.latched_backdrop, &self.snapshot);
        let allow_shadows = self.effective.allows_shadows()
            && !self.snapshot.high_contrast
            && !self.snapshot.true_black_oled
            && !self.snapshot.software_fallback;
        let allow_motion = self.effective.allows_motion() && !self.snapshot.reduced_motion;
        let transition_ms = if !allow_motion {
            0
        } else if self.effective == FidelityProfile::Optical {
            250
        } else if self.effective == FidelityProfile::Layered {
            180
        } else {
            120
        };
        let shader_pass = match (self.effective, backdrop) {
            (
                FidelityProfile::Optical,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::KawaseDown,
            (
                FidelityProfile::Layered,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::VibrancyComposite,
            (
                FidelityProfile::Balanced,
                EffectiveBackdropPresentation::TranslucentWithScrim { .. },
            ) => FidelityShaderPass::ScrimTint,
            _ => FidelityShaderPass::None,
        };
        FidelityEffectIntent {
            tier: self.effective,
            allow_shadows,
            allow_motion,
            transition_ms,
            backdrop,
            shader_pass,
        }
    }

    /// Returns the startup verdict captured at kernel initialization.
    #[must_use]
    pub const fn startup_verdict(&self) -> FidelityStartupVerdict {
        self.startup_verdict
    }

    /// Returns the current EWMA `p95` frame duration in microseconds.
    #[must_use]
    pub const fn ewma_p95_us(&self) -> u64 {
        self.ewma_p95_us
    }

    /// Returns the retained inline transition history in chronological order.
    #[must_use]
    pub fn transitions(&self) -> Vec<FidelityTransitionRecord> {
        let mut out = Vec::with_capacity(self.transition_len);
        for offset in 0..self.transition_len {
            let idx = (self.transition_head + offset) % TRANSITION_RING_CAP;
            out.push(self.transitions[idx]);
        }
        out
    }

    /// Returns the retained transition count (`0..=10`).
    #[must_use]
    pub const fn transition_len(&self) -> usize {
        self.transition_len
    }
}

#[cfg(test)]
mod fidelity_kernel_tests {
    use super::*;

    #[test]
    fn refresh_rate_bounds_and_default() {
        assert_eq!(RefreshRate::from_millihertz(0).millihertz(), 60_000);
        assert_eq!(RefreshRate::from_millihertz(500).millihertz(), 1_000);
        assert_eq!(
            RefreshRate::from_millihertz(2_000_000).millihertz(),
            1_000_000
        );
        assert_eq!(RefreshRate::from_hz(120).interval_us(), 8_333);
        assert_eq!(RefreshRate::from_hz(480).interval_ns(), 2_083_333);
        assert_eq!(RefreshRate::from_hz(480).interval_us(), 2_083);
        assert!(!RefreshRate::from_hz(144).is_high_rate_opaque());
        assert!(RefreshRate::from_hz(145).is_high_rate_opaque());
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_uncapped_interval_matches_clamped_path_in_range() {
        // The deprecation note names `RefreshRate::from_millihertz(mhz).interval_us()` as the
        // replacement. Both paths agree for `0` and every in-range millihertz value.
        for mhz in [0u32, 1_000, 60_000, 120_000, 144_000, 540_000, 1_000_000] {
            assert_eq!(
                uncapped_interval_us(mhz),
                RefreshRate::from_millihertz(mhz).interval_us(),
                "mhz={mhz}"
            );
        }
        // Out-of-range inputs diverge: the clamped path bounds them to `1..=1_000 Hz`.
        assert_eq!(uncapped_interval_us(1), 1_000_000_000);
        assert_eq!(RefreshRate::from_millihertz(1).interval_us(), 1_000_000);
        assert_eq!(uncapped_interval_us(2_000_000), 500);
        assert_eq!(RefreshRate::from_millihertz(2_000_000).interval_us(), 1_000);
    }

    #[test]
    fn inverted_tier_range_normalizes_fail_closed() {
        let range = TierRange::new(FidelityProfile::F4, FidelityProfile::F2);
        assert_eq!(range.min, FidelityProfile::F2);
        assert_eq!(range.max, FidelityProfile::F2);
        assert_eq!(range.clamp(FidelityProfile::F4), FidelityProfile::F2);
        assert_eq!(range.clamp(FidelityProfile::F0), FidelityProfile::F2);
    }

    #[test]
    fn histogram_handles_1000hz_and_initializes_ewma_directly() {
        let snap = FidelityHostSnapshot {
            refresh_rate: RefreshRate::from_hz(1_000),
            ..FidelityHostSnapshot::default()
        };
        let mut engine = FidelityPolicyKernel::new(snap, 0);

        for i in 1u64..=750 {
            let _ = engine.record_frame(1_000, i);
        }
        assert!(engine.ewma_p95_us() >= 1_000);
        assert!(engine.ewma_p95_us() <= 1_100);
    }

    #[test]
    fn host_policy_bypasses_rate_limit_without_advancing_oscillation() {
        let mut engine = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 1_000);
        assert_eq!(engine.state().effective, FidelityProfile::F5);

        let st = engine.apply_external_pressure(
            FidelityPressureEvent {
                host_ceiling: Some(HostPolicyCeiling {
                    max_tier: FidelityProfile::F3,
                    domain_id: 1,
                    reason_code: 42,
                }),
                pressure_active: true,
                ..FidelityPressureEvent::default()
            },
            1_050,
        );
        assert_eq!(st.effective, FidelityProfile::F3);
        assert!(st.clamp_mask.contains(FidelityClampMask::HOST_POLICY));
        assert_eq!(st.oscillation_level, 0);
        assert!(!st.session_latched);
        assert_eq!(engine.transition_len(), 1);
    }

    #[test]
    fn frame_budget_oscillation_escalates_and_latches_session() {
        let snap = FidelityHostSnapshot {
            refresh_rate: RefreshRate::from_hz(60),
            ..FidelityHostSnapshot::default()
        };
        let mut engine = FidelityPolicyKernel::new(snap, 0);
        let mut now_ms = 0u64;

        for _ in 0..4 {
            now_ms += WINDOW_DURATION_MS;
            let _ = engine.record_frame(40_000, now_ms);
        }
        let st = engine.state();
        assert_eq!(st.effective, FidelityProfile::F2);
        assert_eq!(st.oscillation_level, 4);
        assert!(st.session_latched);
    }

    #[test]
    fn dormant_wake_and_clean_active_step_up_require_both_counters() {
        let snap = FidelityHostSnapshot {
            refresh_rate: RefreshRate::from_hz(60),
            ..FidelityHostSnapshot::default()
        };
        let mut engine = FidelityPolicyKernel::new(snap, 0);
        let _ = engine.record_frame(40_000, WINDOW_DURATION_MS);
        assert_eq!(engine.state().effective, FidelityProfile::F4);
        assert_eq!(engine.state().oscillation_level, 1);

        let mut now = WINDOW_DURATION_MS + 40_000;
        let _ = engine.record_frame(8_000, now);
        assert_eq!(engine.state().effective, FidelityProfile::F4);

        for _ in 0..35 {
            now += 200;
            let _ = engine.record_frame(8_000, now);
        }
        assert_eq!(engine.state().effective, FidelityProfile::F5);
    }

    #[test]
    fn clock_regression_does_not_corrupt_state() {
        let mut engine = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 50_000);
        let st = engine.record_frame(8_000, 1_000);
        assert_eq!(st.effective, FidelityProfile::F5);
    }

    #[test]
    fn theme_scrim_table_snaps_high_values_to_opaque() {
        assert_eq!(theme_scrim_min_bps(6), Bps::OPAQUE);
        assert_eq!(theme_scrim_min_bps(22), Bps::OPAQUE);
        assert_eq!(theme_scrim_min_bps(23), Bps::OPAQUE);
        assert_eq!(theme_scrim_min_bps(99), Bps::OPAQUE);
    }

    #[test]
    fn histogram_is_64_byte_pod_and_morph_ring_wraps_cleanly() {
        assert_eq!(core::mem::size_of::<TumblingHistogram>(), 64);
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let snap = HostCapabilitySnapshot::default();
        let slider_flat = MorphSliderState {
            auto: false,
            level_pct: FidelityProfile::Flat.default_level_pct(),
            preferred_profile: Some(FidelityProfile::Flat),
            ..MorphSliderState::default()
        };
        let slider_optical = MorphSliderState {
            auto: false,
            level_pct: FidelityProfile::Optical.default_level_pct(),
            preferred_profile: Some(FidelityProfile::Optical),
            ..MorphSliderState::default()
        };
        for i in 0..15u64 {
            let s = if i % 2 == 0 {
                &slider_flat
            } else {
                &slider_optical
            };
            let _ = engine.evaluate(&snap, s, &[], i * 10_000);
        }
        assert!(engine.transition_count() <= MAX_MORPH_TRANSITION_RECORDS);
        let drained = engine.drain_transitions();
        assert!(drained.len() <= MAX_MORPH_TRANSITION_RECORDS);
        assert_eq!(engine.transition_count(), 0);
    }

    #[test]
    fn fidelity_profile_radii_follow_concentric_scale() {
        assert_eq!(FidelityProfile::Plain.card_radius_px(), 0);
        assert_eq!(FidelityProfile::Plain.control_radius_px(), 0);
        assert_eq!(FidelityProfile::Plain.inner_radius_px(), 0);
        assert_eq!(FidelityProfile::Plain.badge_radius_px(), 0);

        assert_eq!(FidelityProfile::Balanced.card_radius_px(), 12);
        assert_eq!(FidelityProfile::Balanced.control_radius_px(), 10);
        assert_eq!(FidelityProfile::Balanced.inner_radius_px(), 7);
        assert_eq!(FidelityProfile::Balanced.badge_radius_px(), 6);
        assert_eq!(FidelityProfile::Plain.pill_radius_px(), 0);
        assert_eq!(FidelityProfile::Solid.pill_radius_px(), 4);
        assert_eq!(FidelityProfile::Balanced.pill_radius_px(), 999);

        for tier in [
            FidelityProfile::Flat,
            FidelityProfile::Balanced,
            FidelityProfile::Layered,
            FidelityProfile::Optical,
        ] {
            assert_eq!(tier.inner_radius_px() + 3, tier.control_radius_px());
            assert_eq!(tier.pill_radius_px(), 999);
        }
    }

    #[test]
    fn vram_pressure_clamp_elevated_critical_none_and_override() {
        let gib = 1_073_741_824u64;
        let full = TierRange::new(FidelityProfile::Plain, FidelityProfile::Optical);
        let healthy = HostCapabilitySnapshot {
            display_refresh_mhz: 144_000,
            vrr_capable: Some(true),
            oled_panel_hint: Some(false),
            gpu_kind: GpuAdapterKind::Discrete,
            supports_verified_backdrop_blur: true,
            total_ram_bytes: Some(32 * gib),
            available_ram_bytes: Some(24 * gib),
            vram_budget_bytes: Some(12 * gib),
            vram_usage_bytes: Some(2 * gib),
            power_source: PowerSource::Ac,
            thermal_state: ThermalLevel::Nominal,
            psi_some_avg10_bps: 0,
            remote_session: RemoteKind::Local,
            os_reduced_motion: false,
            os_reduced_transparency: false,
            high_contrast: false,
            true_black_oled: false,
            backdrop_mode: BackdropMode::Auto,
            display_color_space: DisplayColorSpace::Srgb,
            max_refresh_hz: None,
            org_mdm_max_fidelity: None,
            health: ProbeHealthMap::all_live(),
        };
        let slider = MorphSliderState {
            auto: false,
            level_pct: FidelityProfile::Optical.default_level_pct(),
            preferred_profile: Some(FidelityProfile::Optical),
            ..MorphSliderState::default()
        };

        // 1. Unknown usage does not clamp.
        let mut no_usage = healthy.clone();
        no_usage.vram_usage_bytes = None;
        let mut eng = MorphPolicyEngine::new(full);
        assert_eq!(
            eng.evaluate(&no_usage, &slider, &[], 0).profile,
            FidelityProfile::Balanced
        );
        eng.evaluate(&no_usage, &slider, &[], 5_500);
        assert!(!eng.clamp_mask().contains(FidelityClampMask::VRAM_PRESSURE));

        // 2. Elevated (85% used) caps to Balanced with VramPressure (rate-limited).
        let mut elevated = healthy.clone();
        elevated.vram_usage_bytes = Some((12 * gib * 85) / 100);
        let mut eng_elev = MorphPolicyEngine::new(full);
        for t in [0u64, 5_500, 6_000, 11_500] {
            eng_elev.evaluate(&healthy, &slider, &[], t);
        }
        assert_eq!(eng_elev.active_profile(), FidelityProfile::Optical);
        assert_eq!(
            eng_elev.evaluate(&elevated, &slider, &[], 11_600).profile,
            FidelityProfile::Optical
        );
        let elev_intent = eng_elev.evaluate(&elevated, &slider, &[], 12_000);
        assert_eq!(elev_intent.profile, FidelityProfile::Balanced);
        assert!(
            eng_elev
                .clamp_mask()
                .contains(FidelityClampMask::VRAM_PRESSURE)
        );
        let last_elev_reason = eng_elev
            .transition_at(eng_elev.transition_count() - 1)
            .and_then(|t| t.reason);
        assert_eq!(last_elev_reason, Some(ClampReason::VramPressure));

        // 3. Critical (92% used) drops immediately to Flat.
        let mut crit = healthy.clone();
        crit.vram_usage_bytes = Some((12 * gib * 92) / 100);
        let crit_intent = eng_elev.evaluate(&crit, &slider, &[], 12_050);
        assert_eq!(crit_intent.profile, FidelityProfile::Flat);
        assert!(
            eng_elev
                .clamp_mask()
                .contains(FidelityClampMask::VRAM_PRESSURE)
        );
        let last_crit_reason = eng_elev
            .transition_at(eng_elev.transition_count() - 1)
            .and_then(|t| t.reason);
        assert_eq!(last_crit_reason, Some(ClampReason::VramPressure));

        // 4. ExternalPressureEvent VRAM overrides healthy HostCapabilitySnapshot VRAM.
        let mut eng_ov = MorphPolicyEngine::new(full);
        let ev = [ExternalPressureEvent {
            seq: 1,
            psi_some_avg10_bps: 0,
            available_bytes: 24 * gib,
            llm_active: false,
            vram_budget_bytes: Some(8 * gib),
            vram_usage_bytes: Some(8 * gib - 256 * 1024 * 1024),
        }];
        let ov_intent = eng_ov.evaluate(&healthy, &slider, &ev, 0);
        assert_eq!(ov_intent.profile, FidelityProfile::Flat);
        assert!(
            eng_ov
                .clamp_mask()
                .contains(FidelityClampMask::VRAM_PRESSURE)
        );
        let last_ov_reason = eng_ov
            .transition_at(eng_ov.transition_count() - 1)
            .and_then(|t| t.reason);
        assert_eq!(last_ov_reason, Some(ClampReason::VramPressure));
    }

    #[test]
    fn classify_and_apply_vram_pressure_thresholds() {
        let gib = 1_024 * 1_024 * 1_024u64;
        assert_eq!(
            classify_vram_pressure(None, Some(100)),
            VramPressureLevel::None
        );
        assert_eq!(
            classify_vram_pressure(Some(0), Some(100)),
            VramPressureLevel::None
        );
        assert_eq!(
            classify_vram_pressure(Some(8 * gib), None),
            VramPressureLevel::None
        );
        assert_eq!(
            classify_vram_pressure(Some(12 * gib), Some(4 * gib)),
            VramPressureLevel::None
        );
        // 80% used -> Elevated
        assert_eq!(
            classify_vram_pressure(Some(10 * gib), Some(8 * gib)),
            VramPressureLevel::Elevated
        );
        // < 1 GiB free on large GPU (even < 80% used if huge budget)
        assert_eq!(
            classify_vram_pressure(Some(2 * gib), Some(gib + 1)),
            VramPressureLevel::Elevated
        );
        // 90% used -> Critical
        assert_eq!(
            classify_vram_pressure(Some(10 * gib), Some(9 * gib)),
            VramPressureLevel::Critical
        );
        // < 512 MiB free -> Critical
        assert_eq!(
            classify_vram_pressure(Some(2 * gib), Some(2 * gib - 256 * 1_024 * 1_024)),
            VramPressureLevel::Critical
        );
        // Usage > budget -> Critical
        assert_eq!(
            classify_vram_pressure(Some(8 * gib), Some(9 * gib)),
            VramPressureLevel::Critical
        );
        assert_eq!(VramPressureLevel::from_u8(0), VramPressureLevel::None);
        assert_eq!(VramPressureLevel::from_u8(1), VramPressureLevel::Elevated);
        assert_eq!(VramPressureLevel::from_u8(99), VramPressureLevel::Critical);

        let snap = FidelityHostSnapshot {
            surface_range: TierRange::new(FidelityProfile::Flat, FidelityProfile::Optical),
            refresh_rate: RefreshRate::from_millihertz(120_000),
            adapter_kind: FidelityAdapterKind::HardwareDiscrete,
            power_source: FidelityPowerSource::Ac,
            thermal_level: FidelityThermalLevel::Nominal,
            remote_kind: FidelityRemoteKind::Local,
            probe_health: FidelityProbeHealthMap::all_ok(),
            backdrop_mode: FidelityBackdropMode::Auto,
            theme_index: 0,
            ..FidelityHostSnapshot::default()
        };
        let base = FidelityPolicyKernel::new(snap, 0).state();
        assert_eq!(base.effective, FidelityProfile::Optical);

        let none_st = apply_vram_pressure_to_control_state(base, Some(12 * gib), Some(2 * gib));
        assert_eq!(none_st, base);

        let elev_st = apply_vram_pressure_to_control_state(base, Some(10 * gib), Some(8 * gib));
        assert_eq!(elev_st.effective, FidelityProfile::Balanced);
        assert!(
            elev_st
                .clamp_mask
                .contains(FidelityClampMask::VRAM_PRESSURE)
        );
        assert_eq!(elev_st.backdrop, base.backdrop);

        let crit_st = apply_vram_pressure_to_control_state(base, Some(10 * gib), Some(9 * gib));
        assert_eq!(crit_st.effective, FidelityProfile::Flat);
        assert!(
            crit_st
                .clamp_mask
                .contains(FidelityClampMask::VRAM_PRESSURE)
        );
        assert_eq!(
            crit_st.backdrop,
            EffectiveBackdropPresentation::OpaqueOccluded
        );
    }

    fn healthy_auto_snapshot() -> HostCapabilitySnapshot {
        HostCapabilitySnapshot {
            gpu_kind: GpuAdapterKind::Discrete,
            power_source: PowerSource::Ac,
            thermal_state: ThermalLevel::Nominal,
            health: ProbeHealthMap::all_live(),
            ..HostCapabilitySnapshot::default()
        }
    }

    #[test]
    fn sustained_miss_steps_down_the_full_mobile_ladder_without_latch() {
        let snapshot = healthy_auto_snapshot();
        let slider = MorphSliderState::default();
        let mut engine = MorphPolicyEngine::new(TierRange::MOBILE);
        assert_eq!(
            engine.evaluate(&snapshot, &slider, &[], 0).profile,
            FidelityProfile::Balanced
        );

        // Record one 30 ms frame and evaluate once per 10 ms for 3 s at 60 Hz.
        for step in 1..=300u64 {
            let now_ms = step * 10;
            engine.record_frame_time_us(30_000, now_ms);
            let _ = engine.evaluate(&snapshot, &slider, &[], now_ms);
        }

        assert_eq!(engine.active_profile(), FidelityProfile::Solid);
        assert_eq!(engine.transition_count(), 2);
        assert_eq!(
            engine
                .transition_at(0)
                .map(|t| (t.from, t.to, t.reason, t.cooldown_ms)),
            Some((
                FidelityProfile::Balanced,
                FidelityProfile::Flat,
                Some(ClampReason::FrameDeadlineMiss),
                BASE_COOLDOWN_MS
            ))
        );
        assert_eq!(
            engine
                .transition_at(1)
                .map(|t| (t.from, t.to, t.reason, t.cooldown_ms)),
            Some((
                FidelityProfile::Flat,
                FidelityProfile::Solid,
                Some(ClampReason::FrameDeadlineMiss),
                120_000
            ))
        );
        assert!(!engine.is_session_latched());
    }

    #[test]
    fn lifted_mdm_cap_steps_up_from_solid_inside_full_range() {
        let slider = MorphSliderState::default();
        let mut capped = healthy_auto_snapshot();
        capped.org_mdm_max_fidelity = Some(FidelityProfile::Solid);
        let mut engine = MorphPolicyEngine::new(TierRange::FULL);
        assert_eq!(
            engine.evaluate(&capped, &slider, &[], 0).profile,
            FidelityProfile::Solid
        );
        assert_eq!(engine.transition_count(), 1);

        let lifted = healthy_auto_snapshot();
        assert_eq!(
            engine.evaluate(&lifted, &slider, &[], 1_000).profile,
            FidelityProfile::Solid
        );
        let climbed = engine.evaluate(&lifted, &slider, &[], 1_000 + STABILITY_STEP_UP_MS);
        assert_eq!(climbed.profile, FidelityProfile::Flat);
        assert_eq!(engine.transition_count(), 2);
        assert_eq!(
            engine.transition_at(1).map(|t| (t.from, t.to)),
            Some((FidelityProfile::Solid, FidelityProfile::Flat))
        );
    }
}
