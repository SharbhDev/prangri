//! Read accessors and small state setters.

use pn_core::{
    A11yCoalescer, A11yCommit, AriaMirrorSnapshot, ChromePolicyInput, ChromePolicySurface,
    ChromePosture, OverlayDispatcher, OverlayLayer, Rect, ResolvedChromePolicy, RingTelemetrySink,
    Zone0PinReason, resolve_chrome_policy,
};
use pn_platform::{GpuRecoveryController, PackedViewportReader};
use pn_render::{FramePacer, SoftwareCompositor, WebGpuFailoverMachine};
use pn_sbc::{PaneId, SbcThemeId, WorkspaceKind};
use pn_seam::{AirgapBadgeState, AirgapViewModel, PaneEpochArena, ProximityViewModel, RenderGuard};
use pn_widgets::{
    AmbientUsageBadge, FocusScope, HitMap, ModalConfirmInput, PointerCapture, UsageSnapshot,
};

use super::{AMBIENT_USAGE_BADGE_A11Y_ID, PrangriWorkbench};

impl PrangriWorkbench {
    /// Borrows the per-frame [`HitMap`] populated during [`Self::step_frame`].
    #[must_use]
    pub const fn hit_map(&self) -> &HitMap {
        &self.hit_map
    }

    /// Borrows the [`PointerCapture`] dead-zone and modal-cooldown state machine.
    #[must_use]
    pub const fn pointer_capture(&self) -> &PointerCapture {
        &self.pointer_capture
    }

    /// Mutably borrows the [`PointerCapture`] state machine.
    pub fn pointer_capture_mut(&mut self) -> &mut PointerCapture {
        &mut self.pointer_capture
    }

    /// Borrows the retained pane [`FocusScope`].
    #[must_use]
    pub const fn focus_scope(&self) -> &FocusScope {
        &self.focus_scope
    }

    /// Borrows the latest pull-only [`AriaMirrorSnapshot`].
    #[must_use]
    pub const fn last_aria_snapshot(&self) -> &AriaMirrorSnapshot {
        &self.last_aria_snapshot
    }

    /// Checks whether a `SafetyModal` confirm input clears the lazy `300 ms` cooldown.
    pub fn allow_modal_confirm(&mut self, input: ModalConfirmInput, now_ms: u64) -> bool {
        self.pointer_capture.allow_modal_confirm(input, now_ms)
    }

    /// Returns the workbench surface width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the workbench surface height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Borrows the display-list operations from the most recently painted frame.
    #[must_use]
    pub fn last_display_ops(&self) -> &[pn_core::TaggedOp] {
        &self.last_display_ops
    }

    /// Reports whether a valid airgap export receipt modal payload is currently retained.
    #[must_use]
    pub fn airgap_pending_receipt_active(&self) -> bool {
        self.airgap_view
            .pending_receipt
            .as_ref()
            .is_some_and(|r| r.validate().is_ok())
    }

    /// Reports whether a valid proximity pairing sheet modal payload is active outside `AirgapLocal`.
    #[must_use]
    pub fn proximity_pairing_active(&self) -> bool {
        self.airgap_view.egress_state != pn_seam::AirgapBadgeState::AirgapLocal
            && self.proximity_view.is_active_valid()
            && self.proximity_view.validate().is_ok()
            && self
                .proximity_view
                .pairing_sheet
                .as_ref()
                .is_some_and(|s| s.validate().is_ok())
    }

    /// Reports whether the left explorer rail is open in `IdeFull` mode.
    #[must_use]
    pub const fn left_rail_open(&self) -> bool {
        self.left_rail_open
    }

    /// Reports whether the `SafetyModal` `Escape`-blocked micro-hint is visible.
    #[must_use]
    pub const fn is_safety_esc_hint_visible(&self) -> bool {
        self.safety_esc_hint_visible
    }

    /// Returns the most recent [`A11yCommit`] emitted by workbench actions.
    #[must_use]
    pub const fn last_a11y_commit(&self) -> Option<&A11yCommit> {
        self.last_a11y_commit.as_ref()
    }

    #[must_use]
    pub const fn compositor(&self) -> &SoftwareCompositor {
        &self.compositor
    }

    pub fn compositor_mut(&mut self) -> &mut SoftwareCompositor {
        &mut self.compositor
    }

    #[must_use]
    pub const fn pacer(&self) -> &FramePacer {
        &self.pacer
    }

    pub fn pacer_mut(&mut self) -> &mut FramePacer {
        &mut self.pacer
    }

    #[must_use]
    pub const fn failover(&self) -> &WebGpuFailoverMachine {
        &self.failover
    }

    #[must_use]
    pub const fn overlays(&self) -> &OverlayDispatcher {
        &self.overlays
    }

    #[must_use]
    pub const fn a11y(&self) -> &A11yCoalescer {
        &self.a11y
    }

    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        &self.telemetry
    }

    #[must_use]
    pub const fn recovery(&self) -> &GpuRecoveryController {
        &self.recovery
    }

    #[must_use]
    pub const fn viewport_reader(&self) -> &PackedViewportReader {
        &self.viewport_reader
    }

    /// Returns the count of intents that wait for [`Self::step_frame`].
    ///
    /// The queue stays private, so a caller cannot push input past the workbench guards.
    #[must_use]
    pub fn pending_intent_count(&self) -> usize {
        self.intents.len()
    }

    #[must_use]
    pub const fn render_guard(&self) -> &RenderGuard {
        &self.render_guard
    }

    #[must_use]
    pub const fn pane_epochs(&self) -> &PaneEpochArena {
        &self.pane_epochs
    }

    #[must_use]
    pub const fn focused(&self) -> PaneId {
        self.focused
    }

    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    #[must_use]
    pub const fn theme(&self) -> SbcThemeId {
        self.theme
    }

    /// Borrows the optional ambient header usage badge.
    #[must_use]
    pub const fn usage_badge(&self) -> Option<&AmbientUsageBadge> {
        self.usage_badge.as_ref()
    }

    /// Updates the ambient token, spend, and circuit-breaker header badge.
    pub fn set_usage_snapshot(&mut self, snapshot: UsageSnapshot) {
        if let Some(badge) = &mut self.usage_badge {
            badge.update(snapshot);
        } else {
            self.usage_badge = Some(AmbientUsageBadge::new(
                AMBIENT_USAGE_BADGE_A11Y_ID,
                snapshot,
            ));
        }
        self.chrome_dirty = true;
    }

    #[must_use]
    pub const fn chrome_posture(&self) -> ChromePosture {
        self.chrome_posture
    }

    #[must_use]
    pub const fn status_bar_peek_open(&self) -> bool {
        self.status_bar_peek_open
    }

    #[must_use]
    pub const fn chrome_repo_override_rejected(&self) -> bool {
        self.chrome_repo_override_rejected
    }

    /// Returns the active `Zone-0` pin-reason bitmask that pierces `Canvas` unconditionally.
    #[must_use]
    pub fn active_zone0_pin_reasons(&self) -> u8 {
        let mut mask = 0u8;
        if self.overlays.contains_layer(OverlayLayer::SafetyModal)
            || self.lane_b_quarantine.as_ref().is_some_and(|q| q.active)
            || self.optical_frontier.is_some()
        {
            mask |= Zone0PinReason::SafetyCapsulePending.bit();
        }
        if self.airgap_view.egress_state == AirgapBadgeState::InternetRelay {
            mask |= Zone0PinReason::CloudEgressActive.bit();
        }
        mask
    }

    /// Resolves the effective pure-canvas chrome policy for this workbench frame.
    #[must_use]
    pub fn resolved_chrome_policy(&self) -> ResolvedChromePolicy {
        resolve_chrome_policy(ChromePolicyInput {
            surface: ChromePolicySurface::Desktop,
            requested_posture: if self.chrome_posture_user_set {
                Some(self.chrome_posture)
            } else {
                None
            },
            from_repo_config: false,
            pin_reasons: self.active_zone0_pin_reasons(),
            auto_hc: self.theme.is_high_contrast() || self.cvd_safe,
            reduced_motion: self.chrome_reduced_motion,
            accesskit_active: self.chrome_accesskit_active,
            tabs_auto_hide: None,
            status_bar_auto_hide: None,
        })
    }

    /// Updates resting chrome posture while rejecting repository-level overrides (`INV-SURF-02`).
    pub fn set_chrome_posture(
        &mut self,
        posture: ChromePosture,
        from_repo_config: bool,
    ) -> ResolvedChromePolicy {
        if from_repo_config {
            self.chrome_repo_override_rejected = true;
            return resolve_chrome_policy(ChromePolicyInput {
                surface: ChromePolicySurface::Desktop,
                requested_posture: Some(posture),
                from_repo_config: true,
                pin_reasons: self.active_zone0_pin_reasons(),
                auto_hc: self.theme.is_high_contrast() || self.cvd_safe,
                reduced_motion: self.chrome_reduced_motion,
                accesskit_active: self.chrome_accesskit_active,
                tabs_auto_hide: None,
                status_bar_auto_hide: None,
            });
        }
        self.chrome_posture = posture;
        self.chrome_posture_user_set = true;
        self.chrome_repo_override_rejected = false;
        let policy = self.resolved_chrome_policy();
        if !policy.mask.hide_status_bar {
            self.status_bar_peek_open = false;
        }
        self.chrome_dirty = true;
        policy
    }

    /// Toggles temporary zero-reflow status/header chrome peek under `Canvas` posture.
    pub fn toggle_status_bar_peek(&mut self) -> bool {
        if self.resolved_chrome_policy().mask.hide_status_bar {
            self.canvas_hint_dismissed = true;
            self.status_bar_peek_open = !self.status_bar_peek_open;
            self.chrome_dirty = true;
            self.status_bar_peek_open
        } else {
            self.status_bar_peek_open = false;
            false
        }
    }

    /// Returns `true` after the turn-0 `Canvas` discoverability hint chip has been retired.
    #[must_use]
    pub const fn canvas_hint_dismissed(&self) -> bool {
        self.canvas_hint_dismissed
    }

    /// Retires the turn-0 `Canvas` discoverability hint chip for the remainder of the session.
    pub fn dismiss_canvas_turn0_hint(&mut self) {
        if !self.canvas_hint_dismissed {
            self.canvas_hint_dismissed = true;
            self.chrome_dirty = true;
        }
    }

    /// Returns `true` when the dismissible turn-0 shortcut hint renders in the resting `Canvas` header.
    #[must_use]
    pub fn should_show_canvas_turn0_hint(&self) -> bool {
        if self.canvas_hint_dismissed || self.status_bar_peek_open || !self.overlays.is_empty() {
            return false;
        }
        if self.proximity_view.radio_active
            || self
                .usage_badge
                .as_ref()
                .is_some_and(AmbientUsageBadge::is_alert)
        {
            return false;
        }
        let policy = self.resolved_chrome_policy();
        policy.effective_posture == ChromePosture::Canvas
            && policy.mask.hide_top_bar
            && !policy.zone0_pierced
    }

    /// Computes the pixel bounding box of the resting turn-0 hint chip inside the `16 px` header strip.
    #[must_use]
    pub fn canvas_turn0_hint_rect(&self) -> Option<Rect> {
        if !self.should_show_canvas_turn0_hint() {
            return None;
        }
        let hdr_h = super::HEADER_HEIGHT_PX.min(self.height);
        let glyph_h = pn_sbc::GLYPH_HEIGHT as u32;
        let glyph_w = pn_sbc::GLYPH_WIDTH as u32;
        if hdr_h < glyph_h {
            return None;
        }
        let chars = super::CANVAS_TURN0_HINT_TEXT.len() as u32;
        let chip_w = chars.saturating_mul(glyph_w).saturating_add(8);
        if chip_w.saturating_add(4) > self.width {
            return None;
        }
        let x = self.width.saturating_sub(chip_w.saturating_add(4)) as i32;
        let y = hdr_h.saturating_sub(glyph_h) / 2;
        Some(Rect::new(x, y as i32, chip_w, glyph_h))
    }

    /// Updates accessibility floor inputs for chrome policy resolution (`P-14`).
    pub fn set_chrome_accessibility(&mut self, reduced_motion: bool, accesskit_active: bool) {
        self.chrome_reduced_motion = reduced_motion;
        self.chrome_accesskit_active = accesskit_active;
        self.chrome_dirty = true;
    }

    #[must_use]
    pub const fn airgap_view(&self) -> &AirgapViewModel {
        &self.airgap_view
    }

    #[must_use]
    pub const fn proximity_view(&self) -> &ProximityViewModel {
        &self.proximity_view
    }

    /// Returns the active [`pn_widgets::DensityProfile`] matching the workspace mode.
    #[must_use]
    pub const fn density_profile(&self) -> pn_widgets::DensityProfile {
        pn_widgets::DensityProfile::for_workspace(self.workspace)
    }

    /// Exports the rendered workbench surface as binary `P6` PPM bytes.
    #[must_use]
    pub fn encode_ppm(&self) -> Vec<u8> {
        self.compositor.surface().encode_ppm()
    }

    /// Returns the deterministic 64-bit FNV-1a digest of the rendered surface.
    #[must_use]
    pub fn fnv1a64(&self) -> u64 {
        self.compositor.surface().fnv1a64()
    }
}
