//! Pure-data `Gfx-M1` graphics policy, backdrop capability, and Two-Regime presentation contracts.

use core::fmt;

use crate::morph::Bps;

/// Default unopted minimum content opacity in basis points (`92.00%`).
///
/// Values below this threshold snap to [`OPAQUE_BPS`] to preserve APCA-W3 `|Lc| >= 75`
/// under worst-case linear-light `#FFFFFF` bleed.
pub const CONTENT_OPACITY_SNAP_BPS: u16 = 9_200;

/// Hard floor for content opacity in basis points (`50.00%`), even with explicit opt-in.
pub const CONTENT_OPACITY_HARD_FLOOR_BPS: u16 = 5_000;

/// Fully opaque basis-point constant (`100.00%`).
pub const OPAQUE_BPS: u16 = 10_000;

/// Maximum refresh rate (`Hz`) that keeps [`PresentationRegime::WindowedBackdrop`].
pub const DIRECT_SCANOUT_REFRESH_HZ: u16 = 144;

/// Presentation regime for the Two-Regime Presentation Policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresentationRegime {
    /// Windowed translucent mode with one window-level OS backdrop.
    WindowedBackdrop,
    /// Opaque direct scanout mode for MPO or `ALLOW_TEARING`.
    DirectScanout,
}

/// Platform backdrop capability reported by an isolated backdrop leaf probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceBackdropCap {
    /// No verified compositor blur exists; fail closed to opaque surfaces.
    OpaqueOnly,
    /// macOS window-level vibrancy backdrop.
    MacVibrancy,
    /// Windows 11 Mica system backdrop.
    WinMica,
    /// Windows 11 Acrylic system backdrop.
    WinAcrylic,
    /// Linux Wayland compositor with verified blur support.
    WaylandVerifiedBlur,
}

/// HDR/EDR policy mode reserved above `F4`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HdrPolicyMode {
    /// Keep all surfaces clamped to SDR white `[0.0, 1.0]`.
    #[default]
    Off,
    /// Permit automatic HDR negotiation when hardware gates pass.
    Auto,
}

/// Reason why effective graphics settings differ from requested settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClampReason {
    /// No clamp occurred.
    None,
    /// Display server or compositor lacks verified backdrop support.
    UnsupportedCompositor,
    /// Display refresh rate exceeds [`DIRECT_SCANOUT_REFRESH_HZ`].
    HighRefreshDirectScanout,
    /// Unopted content opacity fell below [`CONTENT_OPACITY_SNAP_BPS`].
    LinearLightContrastFloor,
    /// Opted-in content opacity fell below [`CONTENT_OPACITY_HARD_FLOOR_BPS`].
    OptInHardFloor,
    /// High-contrast theme lock forced opaque surfaces.
    HighContrastTheme,
    /// True-black OLED theme lock forced opaque surfaces.
    TrueBlackOled,
    /// Host opacity ceiling locked minimum opacity.
    HostPolicyCeiling,
}

/// Error returned by an OS [`BackdropLeaf`] probe or regime transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BackdropLeafError {
    /// The target platform has no native backdrop backend.
    UnsupportedPlatform,
    /// The platform capability probe failed with an OS error code.
    ProbeFailed(i32),
    /// Applying the requested presentation regime failed with an OS error code.
    ApplyFailed(i32),
}

impl fmt::Display for BackdropLeafError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => f.write_str("backdrop backend unsupported on platform"),
            Self::ProbeFailed(code) => write!(f, "backdrop capability probe failed ({code})"),
            Self::ApplyFailed(code) => write!(f, "backdrop regime apply failed ({code})"),
        }
    }
}

impl core::error::Error for BackdropLeafError {}

/// Requested appearance settings layered orthogonally above `F4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphicsConfig {
    /// Requested opacity for `RenderBand 0` (`Chrome`).
    pub chrome_opacity: Bps,
    /// Requested opacity for `RenderBand 1` (`GlyphGrid`).
    pub content_opacity: Bps,
    /// Explicit user opt-in to reduce content opacity below [`CONTENT_OPACITY_SNAP_BPS`].
    pub low_contrast_opt_in: bool,
    /// Requested HDR/EDR policy mode.
    pub hdr_policy: HdrPolicyMode,
    /// Future opt-in for animated background shaders.
    pub animated_shaders_opt_in: bool,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            chrome_opacity: Bps::OPAQUE,
            content_opacity: Bps::OPAQUE,
            low_contrast_opt_in: false,
            hdr_policy: HdrPolicyMode::Off,
            animated_shaders_opt_in: false,
        }
    }
}

/// Resolved presentation state after platform, refresh, contrast, and policy clamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectiveGraphicsState {
    /// Active presentation regime (`WindowedBackdrop` or `DirectScanout`).
    pub regime: PresentationRegime,
    /// Probed platform backdrop capability.
    pub backdrop_cap: SurfaceBackdropCap,
    /// Effective opacity for `RenderBand 0` (`Chrome`).
    pub chrome_opacity: Bps,
    /// Effective opacity for `RenderBand 1` (`GlyphGrid`).
    pub content_opacity: Bps,
    /// Primary reason effective values differ from requested values.
    pub clamp_reason: ClampReason,
    /// True when effective content opacity stays below [`CONTENT_OPACITY_SNAP_BPS`].
    pub contrast_warning: bool,
}

/// Narrow OS backdrop capability and regime boundary implemented by leaf crates.
pub trait BackdropLeaf {
    /// Probes compositor backdrop support and fails closed on errors.
    fn probe_capability(&self) -> Result<SurfaceBackdropCap, BackdropLeafError>;

    /// Applies one presentation regime transition at window creation or fullscreen change.
    fn apply_regime(
        &mut self,
        regime: PresentationRegime,
        cap: SurfaceBackdropCap,
    ) -> Result<(), BackdropLeafError>;
}

/// Resolves effective graphics state from requested settings, capability, display, and locks.
#[must_use]
pub fn resolve_effective_graphics(
    req: GraphicsConfig,
    cap: SurfaceBackdropCap,
    refresh_hz: u16,
    is_fullscreen: bool,
    is_high_contrast: bool,
    is_true_black_oled: bool,
    host_min_opacity: Option<Bps>,
) -> EffectiveGraphicsState {
    if is_high_contrast {
        return EffectiveGraphicsState {
            regime: PresentationRegime::DirectScanout,
            backdrop_cap: cap,
            chrome_opacity: Bps::OPAQUE,
            content_opacity: Bps::OPAQUE,
            clamp_reason: ClampReason::HighContrastTheme,
            contrast_warning: false,
        };
    }
    if is_true_black_oled {
        return EffectiveGraphicsState {
            regime: PresentationRegime::DirectScanout,
            backdrop_cap: cap,
            chrome_opacity: Bps::OPAQUE,
            content_opacity: Bps::OPAQUE,
            clamp_reason: ClampReason::TrueBlackOled,
            contrast_warning: false,
        };
    }

    let mut chrome_opacity = req.chrome_opacity;
    let mut content_opacity = req.content_opacity;
    let mut clamp_reason = ClampReason::None;

    if let Some(min_bps) = host_min_opacity {
        if chrome_opacity.value() < min_bps.value() {
            chrome_opacity = min_bps;
            clamp_reason = ClampReason::HostPolicyCeiling;
        }
        if content_opacity.value() < min_bps.value() {
            content_opacity = min_bps;
            clamp_reason = ClampReason::HostPolicyCeiling;
        }
    }

    if cap == SurfaceBackdropCap::OpaqueOnly {
        let was_translucent =
            chrome_opacity.value() < OPAQUE_BPS || content_opacity.value() < OPAQUE_BPS;
        chrome_opacity = Bps::OPAQUE;
        content_opacity = Bps::OPAQUE;
        if was_translucent && clamp_reason == ClampReason::None {
            clamp_reason = ClampReason::UnsupportedCompositor;
        }
        return EffectiveGraphicsState {
            regime: PresentationRegime::DirectScanout,
            backdrop_cap: cap,
            chrome_opacity,
            content_opacity,
            clamp_reason,
            contrast_warning: false,
        };
    }

    if refresh_hz > DIRECT_SCANOUT_REFRESH_HZ {
        let was_translucent =
            chrome_opacity.value() < OPAQUE_BPS || content_opacity.value() < OPAQUE_BPS;
        chrome_opacity = Bps::OPAQUE;
        content_opacity = Bps::OPAQUE;
        if was_translucent && clamp_reason == ClampReason::None {
            clamp_reason = ClampReason::HighRefreshDirectScanout;
        }
        return EffectiveGraphicsState {
            regime: PresentationRegime::DirectScanout,
            backdrop_cap: cap,
            chrome_opacity,
            content_opacity,
            clamp_reason,
            contrast_warning: false,
        };
    }

    // Host policy ceilings disable low-contrast opt-in.
    let opt_in_allowed = req.low_contrast_opt_in && host_min_opacity.is_none();
    if opt_in_allowed {
        if content_opacity.value() < CONTENT_OPACITY_HARD_FLOOR_BPS {
            content_opacity = Bps::new(CONTENT_OPACITY_HARD_FLOOR_BPS);
            if clamp_reason == ClampReason::None {
                clamp_reason = ClampReason::OptInHardFloor;
            }
        }
    } else if content_opacity.value() < CONTENT_OPACITY_SNAP_BPS {
        content_opacity = Bps::OPAQUE;
        if clamp_reason == ClampReason::None {
            clamp_reason = if req.low_contrast_opt_in && host_min_opacity.is_some() {
                ClampReason::HostPolicyCeiling
            } else {
                ClampReason::LinearLightContrastFloor
            };
        }
    }

    if is_fullscreen {
        let was_translucent =
            chrome_opacity.value() < OPAQUE_BPS || content_opacity.value() < OPAQUE_BPS;
        chrome_opacity = Bps::OPAQUE;
        content_opacity = Bps::OPAQUE;
        if was_translucent && clamp_reason == ClampReason::None {
            clamp_reason = ClampReason::HighRefreshDirectScanout;
        }
    }

    let regime = if is_fullscreen || chrome_opacity.value() >= OPAQUE_BPS {
        if content_opacity.value() < OPAQUE_BPS {
            content_opacity = Bps::OPAQUE;
            if clamp_reason == ClampReason::None {
                clamp_reason = ClampReason::HighRefreshDirectScanout;
            }
        }
        PresentationRegime::DirectScanout
    } else {
        PresentationRegime::WindowedBackdrop
    };
    let contrast_warning = regime == PresentationRegime::WindowedBackdrop
        && content_opacity.value() < CONTENT_OPACITY_SNAP_BPS;

    EffectiveGraphicsState {
        regime,
        backdrop_cap: cap,
        chrome_opacity,
        content_opacity,
        clamp_reason,
        contrast_warning,
    }
}
