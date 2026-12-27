//! [`FocusScope`], 1D [`RovingFocus`], and [`EscPrecedence`] coordinator (`VER-SURF-27`).

pub use pn_core::FocusModality;
use pn_core::{OverlayDispatcher, OverlayEntry, WidgetId};
use pn_sbc::{FocusRing, PaneId, SbcThemeId};

use crate::primitives::context::SurfaceProfile;
use crate::safety::APPROVAL_ESC_MICRO_HINT;

/// Ordered focus scope with wrap-around traversal, modality tracking, and `F6`/`Shift+F6` landmarks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FocusScope {
    widgets: Vec<WidgetId>,
    active_idx: Option<usize>,
    landmarks: Option<FocusRing>,
    modality: FocusModality,
}

impl FocusScope {
    /// Creates an empty focus scope.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            widgets: Vec::new(),
            active_idx: None,
            landmarks: None,
            modality: FocusModality::Programmatic,
        }
    }

    /// Returns the input modality that caused the current focus state.
    #[must_use]
    pub const fn modality(&self) -> FocusModality {
        self.modality
    }

    /// Updates the active input modality.
    pub fn set_modality(&mut self, modality: FocusModality) {
        self.modality = modality;
    }

    /// Sets focus to `id` with explicit input `modality` when present in this scope.
    pub fn focus_with_modality(&mut self, id: WidgetId, modality: FocusModality) -> bool {
        if self.focus(id) {
            self.modality = modality;
            true
        } else {
            false
        }
    }

    /// Attaches a [`pn_sbc::FocusRing`] for `F6`/`Shift+F6` landmark navigation.
    pub fn set_landmarks(&mut self, ring: FocusRing) {
        self.landmarks = Some(ring);
    }

    /// Replaces the ordered focusable widget list, preserving focus if still present.
    pub fn set_widgets(&mut self, widgets: Vec<WidgetId>) {
        let prev = self.focused();
        self.widgets = widgets;
        self.active_idx = prev.and_then(|id| self.widgets.iter().position(|&w| w == id));
        if self.active_idx.is_none() && !self.widgets.is_empty() {
            self.active_idx = Some(0);
        }
    }

    /// Returns the currently focused widget ID, if any.
    #[must_use]
    pub fn focused(&self) -> Option<WidgetId> {
        self.active_idx.and_then(|i| self.widgets.get(i).copied())
    }

    /// Sets focus directly to `id` if present in this scope.
    pub fn focus(&mut self, id: WidgetId) -> bool {
        if let Some(pos) = self.widgets.iter().position(|&w| w == id) {
            self.active_idx = Some(pos);
            true
        } else {
            false
        }
    }

    /// Advances focus forward with wrap-around.
    pub fn focus_next(&mut self) -> Option<WidgetId> {
        if self.widgets.is_empty() {
            return None;
        }
        let next = self
            .active_idx
            .map_or(0, |idx| (idx + 1) % self.widgets.len());
        self.active_idx = Some(next);
        self.modality = FocusModality::Keyboard;
        self.focused()
    }

    /// Moves focus backward with wrap-around.
    pub fn focus_prev(&mut self) -> Option<WidgetId> {
        if self.widgets.is_empty() {
            return None;
        }
        let prev = match self.active_idx {
            Some(0) | None => self.widgets.len() - 1,
            Some(idx) => idx - 1,
        };
        self.active_idx = Some(prev);
        self.modality = FocusModality::Keyboard;
        self.focused()
    }

    /// Cycles to the next or previous landmark pane (`F6` / `Shift+F6`).
    pub fn cycle_landmark(&mut self, reverse: bool) -> Option<PaneId> {
        let ring = self.landmarks.as_mut()?;
        if reverse { ring.prev() } else { ring.next() }
    }

    /// Restores focus to `trigger` if present, otherwise to `fallback`.
    pub fn restore(&mut self, trigger: Option<u64>, fallback: Option<u64>) -> Option<WidgetId> {
        if let Some(id) = trigger
            && self.focus(WidgetId(id))
        {
            return Some(WidgetId(id));
        }
        if let Some(id) = fallback
            && self.focus(WidgetId(id))
        {
            return Some(WidgetId(id));
        }
        self.focused()
    }
}

/// 1D roving tabindex helper for list boxes, menus, and tab strips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RovingFocus {
    len: usize,
    index: usize,
}

impl RovingFocus {
    /// Creates a roving focus cursor over `len` items.
    #[must_use]
    pub const fn new(len: usize) -> Self {
        Self { len, index: 0 }
    }

    /// Returns the active item index (clamped when non-empty).
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// Updates total item count, clamping the active index.
    pub fn set_len(&mut self, len: usize) {
        self.len = len;
        if len == 0 {
            self.index = 0;
        } else if self.index >= len {
            self.index = len - 1;
        }
    }

    /// Moves forward with wrap-around.
    pub fn move_next(&mut self) -> usize {
        if self.len > 0 {
            self.index = (self.index + 1) % self.len;
        }
        self.index
    }

    /// Moves backward with wrap-around.
    pub fn move_prev(&mut self) -> usize {
        if self.len > 0 {
            self.index = if self.index == 0 {
                self.len - 1
            } else {
                self.index - 1
            };
        }
        self.index
    }

    /// Jumps to the first item.
    pub fn move_home(&mut self) -> usize {
        self.index = 0;
        self.index
    }

    /// Jumps to the last item.
    pub fn move_end(&mut self) -> usize {
        self.index = self.len.saturating_sub(1);
        self.index
    }
}

/// Outcome returned by [`EscPrecedence::resolve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EscOutcome {
    /// Blocked by an active unminimized `SafetyModal` (`VER-SURF-27`).
    BlockedBySafetyModal { hint: &'static str },
    /// Cancelled only active IME preedit composition.
    CancelledImePreedit,
    /// Closed a transient popover or menu below Band 2.
    ClosedTransientPopover,
    /// Cleared an active non-empty filter or multi-selection.
    ClearedFilterOrSelection,
    /// Dismissed a non-`SafetyModal` overlay and returned its restore target.
    DismissedOverlay {
        entry: OverlayEntry,
        restore_focus: Option<u64>,
    },
    /// Nothing was active to handle `Escape`.
    Unhandled,
}

/// Five-step `Escape` precedence chain placing `SafetyModal` sealing first.
pub struct EscPrecedence;

impl EscPrecedence {
    /// Resolves one `Escape` press in strict priority order:
    /// 1. Unminimized `SafetyModal` (allows IME cancel only if focus is inside the modal; else blocks).
    /// 2. Active IME preedit.
    /// 3. Transient popover/menu below Band 2.
    /// 4. Non-empty filter or multi-selection.
    /// 5. Dismissible overlay via `OverlayDispatcher::pop_protected_with_restore`.
    #[allow(clippy::too_many_arguments)]
    pub fn resolve(
        overlays: &mut OverlayDispatcher,
        focus_inside_safety_modal: bool,
        ime_preedit_active: bool,
        transient_popover_open: bool,
        filter_or_selection_active: bool,
    ) -> EscOutcome {
        if overlays.has_active_unminimized_safety_modal() {
            if focus_inside_safety_modal && ime_preedit_active {
                return EscOutcome::CancelledImePreedit;
            }
            return EscOutcome::BlockedBySafetyModal {
                hint: APPROVAL_ESC_MICRO_HINT,
            };
        }
        if ime_preedit_active {
            return EscOutcome::CancelledImePreedit;
        }
        if transient_popover_open {
            return EscOutcome::ClosedTransientPopover;
        }
        if filter_or_selection_active {
            return EscOutcome::ClearedFilterOrSelection;
        }
        if let Some((entry, restore_focus)) = overlays.pop_protected_with_restore() {
            return EscOutcome::DismissedOverlay {
                entry,
                restore_focus,
            };
        }
        EscOutcome::Unhandled
    }
}

/// Evaluates whether a structural focus ring must render under top-down surface precedence:
///
/// 1. High-contrast themes (`HcDark`, `HcLight`) always show focus rings.
/// 2. `TV 10-foot` always shows focus rings.
/// 3. Editable text fields show a focus ring only on `Keyboard` modality (pointer shows caret).
/// 4. `512 MiB SBC` shows focus rings on `Keyboard` and `Programmatic` modalities.
/// 5. Desktop, Web, and Mobile hide rings on `Pointer`, show on `Keyboard`, and inherit trigger
///    modality on `Programmatic` (defaulting to visible when un-triggered).
#[must_use]
pub const fn focus_ring_visible(
    profile: SurfaceProfile,
    theme: SbcThemeId,
    modality: FocusModality,
    is_editable_text: bool,
    trigger_modality: Option<FocusModality>,
) -> bool {
    if theme.is_high_contrast() || matches!(profile, SurfaceProfile::Tv10Foot) {
        return true;
    }
    if is_editable_text {
        return matches!(modality, FocusModality::Keyboard);
    }
    if matches!(profile, SurfaceProfile::Sbc512MiB) {
        return !matches!(modality, FocusModality::Pointer);
    }
    match modality {
        FocusModality::Pointer => false,
        FocusModality::Keyboard => true,
        FocusModality::Programmatic => !matches!(trigger_modality, Some(FocusModality::Pointer)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_ring_visible_follows_six_surface_precedence() {
        for profile in [
            SurfaceProfile::Desktop,
            SurfaceProfile::WebCanvas,
            SurfaceProfile::WebAria,
            SurfaceProfile::MobileTablet,
            SurfaceProfile::Tv10Foot,
            SurfaceProfile::Sbc512MiB,
        ] {
            assert!(focus_ring_visible(
                profile,
                SbcThemeId::HcDark,
                FocusModality::Pointer,
                true,
                Some(FocusModality::Pointer),
            ));
            assert!(focus_ring_visible(
                profile,
                SbcThemeId::HcLight,
                FocusModality::Pointer,
                false,
                Some(FocusModality::Pointer),
            ));
        }

        assert!(focus_ring_visible(
            SurfaceProfile::Tv10Foot,
            SbcThemeId::PrangriDark,
            FocusModality::Pointer,
            true,
            Some(FocusModality::Pointer),
        ));
        assert!(!focus_ring_visible(
            SurfaceProfile::Desktop,
            SbcThemeId::PrangriDark,
            FocusModality::Pointer,
            false,
            None,
        ));
        assert!(focus_ring_visible(
            SurfaceProfile::Desktop,
            SbcThemeId::PrangriDark,
            FocusModality::Programmatic,
            false,
            None,
        ));
        assert!(!focus_ring_visible(
            SurfaceProfile::Desktop,
            SbcThemeId::PrangriDark,
            FocusModality::Programmatic,
            false,
            Some(FocusModality::Pointer),
        ));
        assert!(!focus_ring_visible(
            SurfaceProfile::Desktop,
            SbcThemeId::PrangriDark,
            FocusModality::Programmatic,
            true,
            None,
        ));
        assert!(focus_ring_visible(
            SurfaceProfile::Desktop,
            SbcThemeId::PrangriDark,
            FocusModality::Keyboard,
            true,
            None,
        ));
        assert!(!focus_ring_visible(
            SurfaceProfile::Sbc512MiB,
            SbcThemeId::ShunyaDark,
            FocusModality::Pointer,
            false,
            None,
        ));
        assert!(focus_ring_visible(
            SurfaceProfile::Sbc512MiB,
            SbcThemeId::ShunyaDark,
            FocusModality::Programmatic,
            false,
            Some(FocusModality::Pointer),
        ));
    }

    #[test]
    fn focus_scope_tracks_modality_transitions() {
        let mut scope = FocusScope::new();
        scope.set_widgets(vec![WidgetId(1), WidgetId(2)]);
        assert_eq!(scope.modality(), FocusModality::Programmatic);
        assert!(scope.focus_with_modality(WidgetId(2), FocusModality::Pointer));
        assert_eq!(scope.modality(), FocusModality::Pointer);
        assert_eq!(scope.focus_next(), Some(WidgetId(1)));
        assert_eq!(scope.modality(), FocusModality::Keyboard);
    }
}
