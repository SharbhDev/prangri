//! Isolated OS backdrop capability probe and regime leaf (`Gfx-M1`).

#![deny(unsafe_code)]

use std::env;

use pn_core::graphics::{BackdropLeaf, BackdropLeafError, PresentationRegime, SurfaceBackdropCap};

/// Error code returned when a caller requests an unprobed or unsupported backdrop capability.
const ERR_UNSUPPORTED_CAP: i32 = -1;

/// Stateless OS backdrop capability probe with probed-capability and regime latch tracking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsBackdropLeaf {
    last_probed_cap: Option<SurfaceBackdropCap>,
    active_regime: Option<(PresentationRegime, SurfaceBackdropCap)>,
}

impl OsBackdropLeaf {
    /// Creates a new backdrop leaf with no probed capability or latched regime.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            last_probed_cap: None,
            active_regime: None,
        }
    }

    /// Creates a backdrop leaf pre-seeded with a known probed capability.
    #[must_use]
    pub const fn with_probed_cap(cap: SurfaceBackdropCap) -> Self {
        Self {
            last_probed_cap: Some(cap),
            active_regime: None,
        }
    }

    /// Returns the last latched probed capability, if any.
    #[must_use]
    pub const fn last_probed_cap(&self) -> Option<SurfaceBackdropCap> {
        self.last_probed_cap
    }

    /// Returns the last applied `(regime, capability)` pair, if any.
    #[must_use]
    pub const fn active_regime(&self) -> Option<(PresentationRegime, SurfaceBackdropCap)> {
        self.active_regime
    }

    /// Probes the platform capability and stores it as `last_probed_cap`.
    pub fn probe_and_latch(&mut self) -> Result<SurfaceBackdropCap, BackdropLeafError> {
        let cap = self.probe_capability()?;
        self.last_probed_cap = Some(cap);
        Ok(cap)
    }
}

/// Resolves backdrop capability deterministically from explicit platform inputs.
///
/// Fails closed to [`SurfaceBackdropCap::OpaqueOnly`] on X11, unprobed Wayland,
/// unprobed Windows, or unknown OSes.
#[must_use]
pub fn probe_for_platform(
    os: &str,
    wayland_display: Option<&str>,
    xdg_session_type: Option<&str>,
    xdg_current_desktop: Option<&str>,
    verified_wayland_blur: bool,
    win_backdrop: Option<&str>,
) -> SurfaceBackdropCap {
    match os {
        "macos" => SurfaceBackdropCap::MacVibrancy,
        "windows" => match win_backdrop {
            Some(v) if v.eq_ignore_ascii_case("acrylic") => SurfaceBackdropCap::WinAcrylic,
            Some(v) if v.eq_ignore_ascii_case("mica") => SurfaceBackdropCap::WinMica,
            _ => SurfaceBackdropCap::OpaqueOnly,
        },
        "linux" => {
            let is_x11 = xdg_session_type.is_some_and(|s| s.eq_ignore_ascii_case("x11"));
            let has_wayland = wayland_display.is_some_and(|d| !d.is_empty());
            if is_x11 || !has_wayland {
                return SurfaceBackdropCap::OpaqueOnly;
            }
            let known_desktop = xdg_current_desktop.is_some_and(|desktop| {
                desktop.split(':').any(|part| {
                    part.eq_ignore_ascii_case("KDE") || part.eq_ignore_ascii_case("Hyprland")
                })
            });
            if verified_wayland_blur && known_desktop {
                SurfaceBackdropCap::WaylandVerifiedBlur
            } else {
                SurfaceBackdropCap::OpaqueOnly
            }
        }
        _ => SurfaceBackdropCap::OpaqueOnly,
    }
}

impl BackdropLeaf for OsBackdropLeaf {
    fn probe_capability(&self) -> Result<SurfaceBackdropCap, BackdropLeafError> {
        // Production probes do not trust environment-variable spoofing overrides.
        #[cfg(test)]
        let (verified_wayland_blur, win_backdrop) = (
            env::var("PN_BACKDROP_VERIFIED_BLUR").ok().as_deref() == Some("1"),
            env::var("PN_WIN_BACKDROP").ok(),
        );
        #[cfg(not(test))]
        let (verified_wayland_blur, win_backdrop): (bool, Option<String>) = (false, None);

        let wayland_display = env::var("WAYLAND_DISPLAY").ok();
        let xdg_session_type = env::var("XDG_SESSION_TYPE").ok();
        let xdg_current_desktop = env::var("XDG_CURRENT_DESKTOP").ok();
        Ok(probe_for_platform(
            env::consts::OS,
            wayland_display.as_deref(),
            xdg_session_type.as_deref(),
            xdg_current_desktop.as_deref(),
            verified_wayland_blur,
            win_backdrop.as_deref(),
        ))
    }

    fn apply_regime(
        &mut self,
        regime: PresentationRegime,
        cap: SurfaceBackdropCap,
    ) -> Result<(), BackdropLeafError> {
        if cap != SurfaceBackdropCap::OpaqueOnly && self.last_probed_cap != Some(cap) {
            return Err(BackdropLeafError::ApplyFailed(ERR_UNSUPPORTED_CAP));
        }
        if regime == PresentationRegime::WindowedBackdrop && cap == SurfaceBackdropCap::OpaqueOnly {
            return Err(BackdropLeafError::ApplyFailed(ERR_UNSUPPORTED_CAP));
        }
        self.active_regime = Some((regime, cap));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_reports_vibrancy_and_windows_fails_closed_without_probe() {
        assert_eq!(
            probe_for_platform("macos", None, None, None, false, None),
            SurfaceBackdropCap::MacVibrancy
        );
        assert_eq!(
            probe_for_platform("windows", None, None, None, false, None),
            SurfaceBackdropCap::OpaqueOnly
        );
        assert_eq!(
            probe_for_platform("windows", None, None, None, false, Some("mica")),
            SurfaceBackdropCap::WinMica
        );
        assert_eq!(
            probe_for_platform("windows", None, None, None, false, Some("acrylic")),
            SurfaceBackdropCap::WinAcrylic
        );
        assert_eq!(
            probe_for_platform("windows", None, None, None, false, Some("unknown")),
            SurfaceBackdropCap::OpaqueOnly
        );
    }

    #[test]
    fn linux_fails_closed_on_x11_and_unprobed_wayland() {
        assert_eq!(
            probe_for_platform("linux", None, Some("x11"), Some("KDE"), true, None),
            SurfaceBackdropCap::OpaqueOnly
        );
        assert_eq!(
            probe_for_platform(
                "linux",
                Some("wayland-0"),
                Some("x11"),
                Some("KDE"),
                true,
                None
            ),
            SurfaceBackdropCap::OpaqueOnly
        );
        assert_eq!(
            probe_for_platform(
                "linux",
                Some("wayland-0"),
                Some("wayland"),
                Some("KDE"),
                false,
                None
            ),
            SurfaceBackdropCap::OpaqueOnly
        );
        assert_eq!(
            probe_for_platform(
                "linux",
                Some("wayland-0"),
                Some("wayland"),
                Some("GNOME"),
                true,
                None
            ),
            SurfaceBackdropCap::OpaqueOnly
        );
        assert_eq!(
            probe_for_platform(
                "linux",
                Some("wayland-0"),
                Some("wayland"),
                Some("ubuntu:KDE"),
                true,
                None
            ),
            SurfaceBackdropCap::WaylandVerifiedBlur
        );
        assert_eq!(
            probe_for_platform("freebsd", Some("wayland-0"), None, Some("KDE"), true, None),
            SurfaceBackdropCap::OpaqueOnly
        );
    }

    #[test]
    fn apply_regime_requires_matching_probed_cap_and_rejects_windowed_opaque() {
        let mut leaf = OsBackdropLeaf::new();
        assert_eq!(
            leaf.apply_regime(
                PresentationRegime::WindowedBackdrop,
                SurfaceBackdropCap::OpaqueOnly
            ),
            Err(BackdropLeafError::ApplyFailed(ERR_UNSUPPORTED_CAP))
        );
        assert_eq!(
            leaf.apply_regime(
                PresentationRegime::WindowedBackdrop,
                SurfaceBackdropCap::MacVibrancy
            ),
            Err(BackdropLeafError::ApplyFailed(ERR_UNSUPPORTED_CAP))
        );
        assert_eq!(leaf.active_regime(), None);

        assert!(
            leaf.apply_regime(
                PresentationRegime::DirectScanout,
                SurfaceBackdropCap::OpaqueOnly
            )
            .is_ok()
        );
        assert_eq!(
            leaf.active_regime(),
            Some((
                PresentationRegime::DirectScanout,
                SurfaceBackdropCap::OpaqueOnly
            ))
        );

        let mut probed = OsBackdropLeaf::with_probed_cap(SurfaceBackdropCap::MacVibrancy);
        assert_eq!(
            probed.apply_regime(
                PresentationRegime::WindowedBackdrop,
                SurfaceBackdropCap::WinMica
            ),
            Err(BackdropLeafError::ApplyFailed(ERR_UNSUPPORTED_CAP))
        );
        assert!(
            probed
                .apply_regime(
                    PresentationRegime::WindowedBackdrop,
                    SurfaceBackdropCap::MacVibrancy
                )
                .is_ok()
        );
        assert_eq!(
            probed.last_probed_cap(),
            Some(SurfaceBackdropCap::MacVibrancy)
        );
    }

    #[test]
    fn probe_and_latch_records_platform_capability() {
        let mut leaf = OsBackdropLeaf::new();
        let Ok(cap) = leaf.probe_and_latch() else {
            panic!("expected probe_and_latch ok");
        };
        assert_eq!(leaf.last_probed_cap(), Some(cap));
        #[cfg(target_os = "macos")]
        assert_eq!(cap, SurfaceBackdropCap::MacVibrancy);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(cap, SurfaceBackdropCap::OpaqueOnly);
    }
}
