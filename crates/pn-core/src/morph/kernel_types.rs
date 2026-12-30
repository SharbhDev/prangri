//! Plain data types of the `FidelityPolicyKernel` interface.

#[cfg(doc)]
use super::FidelityPolicyKernel; // Intra-doc link target.
use super::{Bps, FidelityProfile, RefreshRate, TierRange};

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
    pub(super) const EMPTY: Self = Self {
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
