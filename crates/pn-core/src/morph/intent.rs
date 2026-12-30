//! Slider input, effect output, transition record, and their pure helper functions.

use super::{
    BACKDROP_VIBRANCY_MAX_HZ, BackdropMode, DEFAULT_REFRESH_MHZ, DisplayColorSpace,
    FidelityProfile, ShaderPassId, tier_capabilities,
};
#[cfg(doc)]
use super::{MorphPolicyEngine, RefreshRate}; // Intra-doc link targets.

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
