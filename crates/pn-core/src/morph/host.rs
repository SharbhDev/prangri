//! Pure-data host signals consumed by `MorphPolicyEngine`.

#[cfg(doc)]
use super::MorphPolicyEngine; // Intra-doc link target.
use super::{DEFAULT_REFRESH_MHZ, FidelityProfile};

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
