//! Pure-data chrome policy kernel mirroring `srx-kit::density` (`design/minimal.md`).
//!
//! Governs `ChromePosture::Canvas` defaults, `Zone-0` unconditional pierce (`VER-SURF-27`),
//! `P-14` accessibility floors, `INV-SURF-02` repo-override rejection, and `INV-SURF-10` TV lock.

use core::fmt::Write as _;

/// Standard edge-dwell reveal latency (`ms`, grounded in Miller 1968).
pub const CHROME_REVEAL_DWELL_MS: u16 = 150;

/// Standard overlay auto-dismiss grace period (`ms`).
pub const CHROME_DISMISS_GRACE_MS: u16 = 300;

/// Standard `Zone-0` `SafetyCapsule` anti-accidental-click dwell guard (`ms`, `VER-SURF-27`).
pub const CHROME_ZONE0_DWELL_MS: u16 = 500;

/// Orthogonal resting chrome posture shared across all six Sharbh surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChromePosture {
    /// Default pure-canvas mode: hide bars, outer borders, and secondary pills at rest.
    #[default]
    Canvas,
    /// Calm quiet shell: keep compact top chrome and hide secondary panels and borders.
    Quiet,
    /// Keep user-selected chrome visible inside layout budgets.
    Pinned,
}

impl ChromePosture {
    /// All canonical chrome postures in progression order.
    pub const ALL: [Self; 3] = [Self::Canvas, Self::Quiet, Self::Pinned];

    /// Returns the canonical lowercase TOML/YAML slug for this posture.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Canvas => "canvas",
            Self::Quiet => "quiet",
            Self::Pinned => "pinned",
        }
    }

    /// Parses a posture slug strictly while rejecting control and BiDi characters.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        if raw.chars().any(crate::sanitize::is_unsafe_ui_char) {
            return None;
        }
        match raw.trim().to_ascii_lowercase().as_str() {
            "canvas" => Some(Self::Canvas),
            "quiet" => Some(Self::Quiet),
            "pinned" => Some(Self::Pinned),
            _ => None,
        }
    }

    /// Advances to the next posture in canonical progression order.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Canvas => Self::Quiet,
            Self::Quiet => Self::Pinned,
            Self::Pinned => Self::Canvas,
        }
    }
}

/// Bitmask of `PartRegion` slots hidden at rest and revealed as zero-reflow overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EphemeralSurfaceMask {
    pub hide_top_bar: bool,
    pub hide_workspace_rail: bool,
    pub hide_tool_drawer: bool,
    pub hide_terminal_dock: bool,
    pub hide_status_bar: bool,
    pub hide_outer_borders: bool,
}

impl EphemeralSurfaceMask {
    /// Pure-canvas resting mask: hide all six chrome and border slots.
    pub const CANVAS: Self = Self {
        hide_top_bar: true,
        hide_workspace_rail: true,
        hide_tool_drawer: true,
        hide_terminal_dock: true,
        hide_status_bar: true,
        hide_outer_borders: true,
    };

    /// Quiet shell resting mask: keep compact bars and hide drawers and outer borders.
    pub const QUIET: Self = Self {
        hide_top_bar: false,
        hide_workspace_rail: false,
        hide_tool_drawer: true,
        hide_terminal_dock: true,
        hide_status_bar: false,
        hide_outer_borders: true,
    };

    /// Pinned resting mask: show all chrome slots inside layout budgets.
    pub const PINNED: Self = Self {
        hide_top_bar: false,
        hide_workspace_rail: false,
        hide_tool_drawer: false,
        hide_terminal_dock: false,
        hide_status_bar: false,
        hide_outer_borders: false,
    };

    /// Read-only TV kiosk mask (`INV-SURF-10`): zero interactive chrome or decorative borders.
    pub const TV_KIOSK: Self = Self::CANVAS;

    /// Returns the default resting mask for `posture`.
    #[must_use]
    pub const fn for_posture(posture: ChromePosture) -> Self {
        match posture {
            ChromePosture::Canvas => Self::CANVAS,
            ChromePosture::Quiet => Self::QUIET,
            ChromePosture::Pinned => Self::PINNED,
        }
    }

    /// Returns `true` when at least one chrome or border slot is hidden at rest.
    #[must_use]
    pub const fn has_any_hidden(self) -> bool {
        self.hide_top_bar
            || self.hide_workspace_rail
            || self.hide_tool_drawer
            || self.hide_terminal_dock
            || self.hide_status_bar
            || self.hide_outer_borders
    }
}

/// Conditions that pierce [`ChromePosture::Canvas`] unconditionally (`Zone-0` and safety signals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone0PinReason {
    SafetyCapsulePending,
    PtyRawLockActive,
    BestEffortConfinement,
    CloudEgressActive,
    OfflineError,
}

impl Zone0PinReason {
    /// All canonical `Zone-0` pin reasons in deterministic bit order.
    pub const ALL: [Self; 5] = [
        Self::SafetyCapsulePending,
        Self::PtyRawLockActive,
        Self::BestEffortConfinement,
        Self::CloudEgressActive,
        Self::OfflineError,
    ];

    /// Returns the stable bitmask flag for this reason.
    #[must_use]
    pub const fn bit(self) -> u8 {
        match self {
            Self::SafetyCapsulePending => 1 << 0,
            Self::PtyRawLockActive => 1 << 1,
            Self::BestEffortConfinement => 1 << 2,
            Self::CloudEgressActive => 1 << 3,
            Self::OfflineError => 1 << 4,
        }
    }

    /// Returns the canonical lowercase slug for this reason.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SafetyCapsulePending => "safety_capsule_pending",
            Self::PtyRawLockActive => "pty_raw_lock_active",
            Self::BestEffortConfinement => "best_effort_confinement",
            Self::CloudEgressActive => "cloud_egress_active",
            Self::OfflineError => "offline_error",
        }
    }
}

/// Input event class that reveals ephemeral chrome without layout shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChromeRevealTrigger {
    PointerEdgeDwell,
    TrackpadSwipe,
    KeyboardPeek,
    ScrollPullUp,
    FocusLandmark,
    AttentionAlert,
}

impl ChromeRevealTrigger {
    /// Returns the canonical lowercase slug for this reveal trigger.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PointerEdgeDwell => "pointer_edge_dwell",
            Self::TrackpadSwipe => "trackpad_swipe",
            Self::KeyboardPeek => "keyboard_peek",
            Self::ScrollPullUp => "scroll_pull_up",
            Self::FocusLandmark => "focus_landmark",
            Self::AttentionAlert => "attention_alert",
        }
    }
}

/// Six native client surfaces governed by [`resolve_chrome_policy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChromePolicySurface {
    Cli,
    Tui,
    Desktop,
    Web,
    Mobile,
    TvKiosk,
}

impl ChromePolicySurface {
    /// All six Sharbh surfaces in deterministic order.
    pub const ALL: [Self; 6] = [
        Self::Cli,
        Self::Tui,
        Self::Desktop,
        Self::Web,
        Self::Mobile,
        Self::TvKiosk,
    ];

    /// Returns the canonical lowercase slug for this surface.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Tui => "tui",
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Mobile => "mobile",
            Self::TvKiosk => "tv_kiosk",
        }
    }
}

/// Highest-precedence rule that produced a [`ResolvedChromePolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChromePolicyOverride {
    TvKioskLock,
    Zone0SafetyPierce,
    AccessibilityFloor,
    UserGlobal,
    Default,
}

impl ChromePolicyOverride {
    /// Returns the canonical lowercase slug for this override reason.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TvKioskLock => "tv_kiosk_lock",
            Self::Zone0SafetyPierce => "zone0_safety_pierce",
            Self::AccessibilityFloor => "accessibility_floor",
            Self::UserGlobal => "user_global",
            Self::Default => "default",
        }
    }
}

/// Pure-data input to [`resolve_chrome_policy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChromePolicyInput {
    pub surface: ChromePolicySurface,
    pub requested_posture: Option<ChromePosture>,
    pub from_repo_config: bool,
    pub pin_reasons: u8,
    pub auto_hc: bool,
    pub reduced_motion: bool,
    pub accesskit_active: bool,
    pub tabs_auto_hide: Option<bool>,
    pub status_bar_auto_hide: Option<bool>,
}

impl Default for ChromePolicyInput {
    fn default() -> Self {
        Self {
            surface: ChromePolicySurface::Desktop,
            requested_posture: None,
            from_repo_config: false,
            pin_reasons: 0,
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        }
    }
}

/// Effective chrome visibility policy resolved across all six surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedChromePolicy {
    pub effective_posture: ChromePosture,
    pub mask: EphemeralSurfaceMask,
    pub override_reason: ChromePolicyOverride,
    pub zone0_pierced: bool,
    pub pin_reasons: u8,
    pub restore_hc_hairlines: bool,
    pub accesskit_landmarks_always_reachable: bool,
    pub reveal_duration_ms: u16,
    pub tabs_auto_hide: bool,
    pub status_bar_auto_hide: bool,
    pub repo_override_rejected: bool,
}

/// Resolves the effective pure-canvas chrome policy with fail-closed precedence (`design/minimal.md`).
///
/// Precedence (highest wins): `TvKioskLock` (`INV-SURF-10`) > `Zone0SafetyPierce` (`VER-SURF-27`)
/// `> AccessibilityFloor` (`P-14`) > `UserGlobal` (`~/.config/srx/config.toml`) > `Default`.
/// Repository configs (`from_repo_config = true`) are always rejected (`INV-SURF-02`).
#[must_use]
pub const fn resolve_chrome_policy(input: ChromePolicyInput) -> ResolvedChromePolicy {
    let restore_hc_hairlines = input.auto_hc || input.accesskit_active;
    let zone0_pierced = input.pin_reasons != 0;

    if matches!(input.surface, ChromePolicySurface::TvKiosk) {
        let mut mask = EphemeralSurfaceMask::TV_KIOSK;
        if restore_hc_hairlines {
            mask.hide_outer_borders = false;
        }
        return ResolvedChromePolicy {
            effective_posture: ChromePosture::Canvas,
            mask,
            override_reason: ChromePolicyOverride::TvKioskLock,
            zone0_pierced,
            pin_reasons: input.pin_reasons,
            restore_hc_hairlines,
            accesskit_landmarks_always_reachable: input.accesskit_active,
            reveal_duration_ms: 0,
            tabs_auto_hide: true,
            status_bar_auto_hide: true,
            repo_override_rejected: input.from_repo_config,
        };
    }

    let repo_override_rejected = input.from_repo_config
        && (input.requested_posture.is_some()
            || input.tabs_auto_hide.is_some()
            || input.status_bar_auto_hide.is_some());

    let (user_posture, tabs_auto_hide, status_bar_auto_hide, used_user_global) =
        if input.from_repo_config {
            (ChromePosture::Canvas, true, true, false)
        } else {
            let posture = match input.requested_posture {
                Some(p) => p,
                None => ChromePosture::Canvas,
            };
            let default_auto_hide = matches!(posture, ChromePosture::Canvas);
            let tabs = match input.tabs_auto_hide {
                Some(v) => v,
                None => default_auto_hide,
            };
            let status = match input.status_bar_auto_hide {
                Some(v) => v,
                None => default_auto_hide,
            };
            let has_user_pref = input.requested_posture.is_some()
                || input.tabs_auto_hide.is_some()
                || input.status_bar_auto_hide.is_some();
            (posture, tabs, status, has_user_pref)
        };

    let mut mask = EphemeralSurfaceMask::for_posture(user_posture);
    mask.hide_workspace_rail =
        tabs_auto_hide && matches!(user_posture, ChromePosture::Canvas | ChromePosture::Quiet);
    mask.hide_status_bar = status_bar_auto_hide;
    if restore_hc_hairlines {
        mask.hide_outer_borders = false;
    }

    let reveal_duration_ms = if input.reduced_motion {
        0
    } else {
        CHROME_REVEAL_DWELL_MS
    };

    let override_reason = if zone0_pierced {
        ChromePolicyOverride::Zone0SafetyPierce
    } else if input.auto_hc || input.reduced_motion || input.accesskit_active {
        ChromePolicyOverride::AccessibilityFloor
    } else if used_user_global {
        ChromePolicyOverride::UserGlobal
    } else {
        ChromePolicyOverride::Default
    };

    ResolvedChromePolicy {
        effective_posture: user_posture,
        mask,
        override_reason,
        zone0_pierced,
        pin_reasons: input.pin_reasons,
        restore_hc_hairlines,
        accesskit_landmarks_always_reachable: input.accesskit_active,
        reveal_duration_ms,
        tabs_auto_hide,
        status_bar_auto_hide,
        repo_override_rejected,
    }
}

/// Emits the deterministic canonical YAML golden vectors for cross-repo pure-canvas parity.
#[must_use]
pub fn canonical_minimal_chrome_vectors_yaml() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "schema_version: 1");
    let _ = writeln!(out, "default_posture: {}", ChromePosture::Canvas.as_str());
    let _ = writeln!(out, "reveal_dwell_ms: {CHROME_REVEAL_DWELL_MS}");
    let _ = writeln!(out, "dismiss_grace_ms: {CHROME_DISMISS_GRACE_MS}");
    let _ = writeln!(out, "zone0_dwell_ms: {CHROME_ZONE0_DWELL_MS}");
    let _ = writeln!(out, "vectors:");

    let push_vec = |buf: &mut String, name: &str, input: ChromePolicyInput| {
        let p = resolve_chrome_policy(input);
        let _ = writeln!(buf, "  - name: {name}");
        let _ = writeln!(buf, "    surface: {}", input.surface.as_str());
        let _ = writeln!(
            buf,
            "    effective_posture: {}",
            p.effective_posture.as_str()
        );
        let _ = writeln!(buf, "    override_reason: {}", p.override_reason.as_str());
        let _ = writeln!(buf, "    hide_top_bar: {}", p.mask.hide_top_bar);
        let _ = writeln!(
            buf,
            "    hide_workspace_rail: {}",
            p.mask.hide_workspace_rail
        );
        let _ = writeln!(buf, "    hide_tool_drawer: {}", p.mask.hide_tool_drawer);
        let _ = writeln!(buf, "    hide_terminal_dock: {}", p.mask.hide_terminal_dock);
        let _ = writeln!(buf, "    hide_status_bar: {}", p.mask.hide_status_bar);
        let _ = writeln!(buf, "    hide_outer_borders: {}", p.mask.hide_outer_borders);
        let _ = writeln!(buf, "    zone0_pierced: {}", p.zone0_pierced);
        let _ = writeln!(buf, "    restore_hc_hairlines: {}", p.restore_hc_hairlines);
        let _ = writeln!(
            buf,
            "    accesskit_landmarks_always_reachable: {}",
            p.accesskit_landmarks_always_reachable
        );
        let _ = writeln!(buf, "    reveal_duration_ms: {}", p.reveal_duration_ms);
        let _ = writeln!(buf, "    tabs_auto_hide: {}", p.tabs_auto_hide);
        let _ = writeln!(buf, "    status_bar_auto_hide: {}", p.status_bar_auto_hide);
        let _ = writeln!(
            buf,
            "    repo_override_rejected: {}",
            p.repo_override_rejected
        );
    };

    for surface in ChromePolicySurface::ALL {
        let name = format!("default_{}", surface.as_str());
        push_vec(
            &mut out,
            &name,
            ChromePolicyInput {
                surface,
                requested_posture: None,
                from_repo_config: false,
                pin_reasons: 0,
                auto_hc: false,
                reduced_motion: false,
                accesskit_active: false,
                tabs_auto_hide: None,
                status_bar_auto_hide: None,
            },
        );
    }

    push_vec(
        &mut out,
        "desktop_user_quiet",
        ChromePolicyInput {
            surface: ChromePolicySurface::Desktop,
            requested_posture: Some(ChromePosture::Quiet),
            from_repo_config: false,
            pin_reasons: 0,
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        },
    );

    push_vec(
        &mut out,
        "desktop_user_pinned",
        ChromePolicyInput {
            surface: ChromePolicySurface::Desktop,
            requested_posture: Some(ChromePosture::Pinned),
            from_repo_config: false,
            pin_reasons: 0,
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        },
    );

    push_vec(
        &mut out,
        "repo_config_pinned_rejected",
        ChromePolicyInput {
            surface: ChromePolicySurface::Desktop,
            requested_posture: Some(ChromePosture::Pinned),
            from_repo_config: true,
            pin_reasons: 0,
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: Some(false),
            status_bar_auto_hide: Some(false),
        },
    );

    push_vec(
        &mut out,
        "zone0_safety_capsule_pierces_canvas",
        ChromePolicyInput {
            surface: ChromePolicySurface::Tui,
            requested_posture: Some(ChromePosture::Canvas),
            from_repo_config: false,
            pin_reasons: Zone0PinReason::SafetyCapsulePending.bit(),
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        },
    );

    push_vec(
        &mut out,
        "accessibility_floor_restores_hairlines_zero_motion",
        ChromePolicyInput {
            surface: ChromePolicySurface::Web,
            requested_posture: Some(ChromePosture::Canvas),
            from_repo_config: false,
            pin_reasons: 0,
            auto_hc: true,
            reduced_motion: true,
            accesskit_active: true,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        },
    );

    push_vec(
        &mut out,
        "tv_kiosk_locks_against_user_pinned_and_repo",
        ChromePolicyInput {
            surface: ChromePolicySurface::TvKiosk,
            requested_posture: Some(ChromePosture::Pinned),
            from_repo_config: true,
            pin_reasons: Zone0PinReason::OfflineError.bit(),
            auto_hc: false,
            reduced_motion: false,
            accesskit_active: false,
            tabs_auto_hide: Some(false),
            status_bar_auto_hide: Some(false),
        },
    );

    out
}
