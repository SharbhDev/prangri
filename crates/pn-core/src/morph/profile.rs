//! Canonical `F0`-`F5` profiles, tier ranges, and per-tier capabilities.

use super::EFFECT_MIX_FULL_BPS;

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
