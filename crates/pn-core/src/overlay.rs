//! Layered `OverlayDispatcher` enforcing `INV-GUI-08` WebView occlusion under Safety Modals.

use core::fmt;

use crate::display_list::{DisplayListError, Rect, SrxDisplayList};
use crate::sanitize::is_unsafe_ui_char;

/// Maximum number of concurrent overlays retained by [`OverlayDispatcher`].
pub const MAX_OVERLAYS: usize = 32;

/// Maximum UTF-8 byte length permitted for an overlay title.
pub const MAX_OVERLAY_TITLE_BYTES: usize = 256;

/// Maximum UTF-8 byte length permitted for a [`SafetyModalMeta`] summary.
pub const MAX_SAFETY_SUMMARY_BYTES: usize = 512;

/// Strict rendering trust tier separating host safety chrome from untrusted slots (`PN-ASSURE-01`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TrustLayer {
    UntrustedSlot = 0,
    TrustedChrome = 1,
}

/// Sealed modal kinds owned exclusively by [`TrustLayer::TrustedChrome`] (`PN-ASSURE-01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrustedModalKind {
    ApprovalCard,
    AirgapReceipt,
    ProximityPairing,
}

/// Reports whether two non-empty rectangles intersect using overflow-safe `i64` math.
#[must_use]
pub const fn rects_intersect(a: Rect, b: Rect) -> bool {
    if a.width == 0 || a.height == 0 || b.width == 0 || b.height == 0 {
        return false;
    }
    let a_l = a.x as i64;
    let a_r = a_l + a.width as i64;
    let a_t = a.y as i64;
    let a_b = a_t + a.height as i64;
    let b_l = b.x as i64;
    let b_r = b_l + b.width as i64;
    let b_t = b.y as i64;
    let b_b = b_t + b.height as i64;
    a_l < b_r && a_r > b_l && a_t < b_b && a_b > b_t
}

/// Clips an untrusted slot rectangle out whenever it overlaps any `TrustedChrome` bound.
#[must_use]
pub fn clip_untrusted_rect_against_trusted(slot: Rect, trusted_bounds: &[Rect]) -> Option<Rect> {
    if slot.width == 0 || slot.height == 0 {
        return None;
    }
    if trusted_bounds.iter().any(|&t| rects_intersect(slot, t)) {
        return None;
    }
    Some(slot)
}

/// Strict stacking order where `SafetyModal` always supersedes lower surfaces.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayLayer {
    EmbeddedWebView = 0,
    Tooltip = 1,
    ContextMenu = 2,
    CommandPalette = 3,
    SafetyModal = 4,
}

/// Visibility state of an active overlay entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayState {
    Active,
    Minimized,
}

/// Band 2 pointer hit-test target resolved in descending `(layer, order)` priority order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayHitTarget {
    /// Pointer landed inside an active overlay card; stop propagation before scrim dismissal.
    Card { id: u64, layer: OverlayLayer },
    /// Pointer landed outside a focus-trapping overlay; scrim absorbs the event.
    Scrim { owner_id: u64, layer: OverlayLayer },
    /// No active overlay intercepted the pointer coordinate.
    PassThrough,
}

/// Outcome of dispatching a pointer click against [`OverlayDispatcher`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlayClickOutcome {
    /// Click landed inside an active overlay card and did not dismiss it.
    CardClicked { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a dismissible focus-trapping overlay and dismissed it.
    ScrimDismissed { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a sealed `SafetyModal`; modal remains active.
    ScrimBlockedSafetyModal { id: u64 },
    /// No active overlay intercepted the click.
    PassThrough,
}

/// Explicit operator decision required to resolve a [`OverlayLayer::SafetyModal`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SafetyDecision {
    Allow,
    Deny,
}

/// Rendering metadata attached to a sealed [`OverlayLayer::SafetyModal`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafetyModalMeta {
    pub summary: String,
    pub risk_tier_code: u8,
    pub cvd_safe: bool,
}

/// Single overlay descriptor tracked by [`OverlayDispatcher`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayEntry {
    pub id: u64,
    pub layer: OverlayLayer,
    pub title: String,
    pub bounds: Rect,
    pub traps_focus: bool,
}

/// Fail-closed errors emitted by [`OverlayDispatcher::push`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayError {
    /// Overlay stack already holds [`MAX_OVERLAYS`] entries.
    StackFull { max: usize },
    /// An overlay with the same `id` is already active.
    DuplicateId(u64),
    /// Overlay title is empty, untrimmed, oversized, or contains unsafe control/invisible chars.
    InvalidTitle,
    /// Overlay bounds have zero width or zero height.
    InvalidBounds,
    /// Monotonic overlay mount generation exhausted `u64::MAX`.
    GenerationOverflow,
    /// Safety modal entry violated required layer, focus-trap, or summary constraints.
    InvalidSafetyModal,
}

impl fmt::Display for OverlayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StackFull { max } => write!(f, "overlay stack is full (max {max})"),
            Self::DuplicateId(id) => write!(f, "duplicate overlay id {id}"),
            Self::InvalidTitle => f.write_str("overlay title is empty, oversized, or unsafe"),
            Self::InvalidBounds => f.write_str("overlay bounds must have non-zero area"),
            Self::GenerationOverflow => f.write_str("overlay mount generation exhausted u64::MAX"),
            Self::InvalidSafetyModal => f.write_str(
                "safety modal requires SafetyModal layer, traps_focus, and safe summary",
            ),
        }
    }
}

/// Single-use capability token authorizing Band 2 (`RenderBand::Overlay`) emissions.
#[derive(Debug)]
pub struct OverlayPaintToken {
    _sealed: (),
}

fn validate_overlay_title(title: &str) -> Result<(), OverlayError> {
    if title.is_empty()
        || title.len() > MAX_OVERLAY_TITLE_BYTES
        || title.trim() != title
        || title.chars().any(is_unsafe_ui_char)
    {
        return Err(OverlayError::InvalidTitle);
    }
    Ok(())
}

fn validate_safety_summary(summary: &str) -> Result<(), OverlayError> {
    if summary.is_empty()
        || summary.len() > MAX_SAFETY_SUMMARY_BYTES
        || summary.trim() != summary
        || summary.chars().any(is_unsafe_ui_char)
    {
        return Err(OverlayError::InvalidSafetyModal);
    }
    Ok(())
}

impl core::error::Error for OverlayError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StoredOverlay {
    order: u64,
    entry: OverlayEntry,
    state: OverlayState,
    safety_meta: Option<SafetyModalMeta>,
    trigger_node_id: Option<u64>,
    fallback_landmark_id: Option<u64>,
}

/// Layered LIFO overlay stack enforcing focus ownership and `INV-GUI-08` occlusion.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayDispatcher {
    entries: Vec<StoredOverlay>,
    next_order: u64,
}

impl OverlayDispatcher {
    /// Creates an empty overlay dispatcher.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_order: 0,
        }
    }

    /// Inserts an overlay entry, rejecting invalid titles/bounds, duplicates, and capacity overflows.
    pub fn push(&mut self, entry: OverlayEntry) -> Result<(), OverlayError> {
        self.push_internal(entry, None, None, None)
    }

    /// Inserts an overlay entry recording its focus-restoration trigger and fallback landmark IDs.
    pub fn push_with_trigger(
        &mut self,
        entry: OverlayEntry,
        trigger_node_id: Option<u64>,
        fallback_landmark_id: Option<u64>,
    ) -> Result<(), OverlayError> {
        self.push_internal(entry, None, trigger_node_id, fallback_landmark_id)
    }

    /// Inserts a sealed [`OverlayLayer::SafetyModal`] with summary and risk metadata.
    pub fn push_safety_modal(
        &mut self,
        entry: OverlayEntry,
        meta: SafetyModalMeta,
    ) -> Result<(), OverlayError> {
        self.push_internal(entry, Some(meta), None, None)
    }

    /// Inserts a sealed [`OverlayLayer::SafetyModal`] with trigger and fallback focus targets.
    pub fn push_safety_modal_with_trigger(
        &mut self,
        entry: OverlayEntry,
        meta: SafetyModalMeta,
        trigger_node_id: Option<u64>,
        fallback_landmark_id: Option<u64>,
    ) -> Result<(), OverlayError> {
        self.push_internal(entry, Some(meta), trigger_node_id, fallback_landmark_id)
    }

    /// Inserts a `TrustedChrome` sealed modal (`ApprovalCard`, `AirgapReceipt`, `ProximityPairing`).
    pub fn push_trusted_modal(
        &mut self,
        _kind: TrustedModalKind,
        entry: OverlayEntry,
        meta: SafetyModalMeta,
    ) -> Result<(), OverlayError> {
        if entry.layer != OverlayLayer::SafetyModal || !entry.traps_focus {
            return Err(OverlayError::InvalidSafetyModal);
        }
        self.push_safety_modal(entry, meta)
    }

    /// Reports whether any active `TrustedChrome` safety modal currently holds focus.
    #[must_use]
    pub fn has_active_trusted_modal(&self) -> bool {
        self.entries
            .iter()
            .any(|s| s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Active)
    }

    /// Returns bounds of every active `TrustedChrome` safety modal for `UntrustedSlot` clipping.
    #[must_use]
    pub fn active_trusted_bounds(&self) -> Vec<Rect> {
        self.entries
            .iter()
            .filter(|s| {
                s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Active
            })
            .map(|s| s.entry.bounds)
            .collect()
    }

    /// Reports whether untrusted slots may change keyboard focus right now.
    #[must_use]
    pub fn allows_untrusted_focus_change(&self) -> bool {
        !self.has_active_trusted_modal()
    }

    /// Reports whether untrusted slots may receive pointer events right now.
    #[must_use]
    pub fn allows_untrusted_pointer_event(&self) -> bool {
        !self.has_active_trusted_modal()
    }

    fn push_internal(
        &mut self,
        entry: OverlayEntry,
        safety_meta: Option<SafetyModalMeta>,
        trigger_node_id: Option<u64>,
        fallback_landmark_id: Option<u64>,
    ) -> Result<(), OverlayError> {
        validate_overlay_title(&entry.title)?;
        if entry.bounds.width == 0 || entry.bounds.height == 0 {
            return Err(OverlayError::InvalidBounds);
        }
        if let Some(ref meta) = safety_meta {
            if entry.layer != OverlayLayer::SafetyModal {
                return Err(OverlayError::InvalidSafetyModal);
            }
            validate_safety_summary(&meta.summary)?;
        }
        if entry.layer == OverlayLayer::SafetyModal && !entry.traps_focus {
            return Err(OverlayError::InvalidSafetyModal);
        }
        if self.entries.len() >= MAX_OVERLAYS {
            return Err(OverlayError::StackFull { max: MAX_OVERLAYS });
        }
        if self.entries.iter().any(|s| s.entry.id == entry.id) {
            return Err(OverlayError::DuplicateId(entry.id));
        }
        let order = self
            .next_order
            .checked_add(1)
            .ok_or(OverlayError::GenerationOverflow)?;
        self.next_order = order;
        self.entries.push(StoredOverlay {
            order,
            entry,
            state: OverlayState::Active,
            safety_meta,
            trigger_node_id,
            fallback_landmark_id,
        });
        Ok(())
    }

    /// Removes and returns the most recently pushed non-`SafetyModal` overlay.
    ///
    /// Fails closed (returns `None`) if the most recently pushed overlay is a `SafetyModal`.
    pub fn pop(&mut self) -> Option<OverlayEntry> {
        if self
            .entries
            .last()
            .is_some_and(|s| s.entry.layer == OverlayLayer::SafetyModal)
        {
            return None;
        }
        self.entries.pop().map(|s| s.entry)
    }

    /// Removes and returns the non-`SafetyModal` overlay matching `id`, if present.
    ///
    /// Fails closed (returns `None`) for [`OverlayLayer::SafetyModal`]. Use
    /// [`Self::resolve_safety_modal`] for explicit `Allow` or `Deny` resolution.
    pub fn dismiss(&mut self, id: u64) -> Option<OverlayEntry> {
        let pos = self.entries.iter().position(|s| s.entry.id == id)?;
        if self.entries[pos].entry.layer == OverlayLayer::SafetyModal {
            return None;
        }
        Some(self.entries.remove(pos).entry)
    }

    /// Removes a non-`SafetyModal` overlay by `id`, returning its entry and focus-restore target.
    pub fn dismiss_with_restore(&mut self, id: u64) -> Option<(OverlayEntry, Option<u64>)> {
        let pos = self.entries.iter().position(|s| s.entry.id == id)?;
        if self.entries[pos].entry.layer == OverlayLayer::SafetyModal {
            return None;
        }
        let stored = self.entries.remove(pos);
        let restore = stored.trigger_node_id.or(stored.fallback_landmark_id);
        Some((stored.entry, restore))
    }

    /// Returns the preferred focus-restore target (`trigger` or `fallback_landmark`) for `id`.
    #[must_use]
    pub fn restore_target_for(&self, id: u64) -> Option<u64> {
        self.entries
            .iter()
            .find(|s| s.entry.id == id)
            .and_then(|s| s.trigger_node_id.or(s.fallback_landmark_id))
    }

    /// Resolves and removes a [`OverlayLayer::SafetyModal`] (active or minimized).
    pub fn resolve_safety_modal(
        &mut self,
        id: u64,
        decision: SafetyDecision,
    ) -> Option<(OverlayEntry, SafetyDecision)> {
        self.resolve_safety_modal_with_restore(id, decision)
            .map(|(entry, dec, _)| (entry, dec))
    }

    /// Resolves a [`OverlayLayer::SafetyModal`], returning its entry, decision, and restore target.
    pub fn resolve_safety_modal_with_restore(
        &mut self,
        id: u64,
        decision: SafetyDecision,
    ) -> Option<(OverlayEntry, SafetyDecision, Option<u64>)> {
        let pos = self
            .entries
            .iter()
            .position(|s| s.entry.id == id && s.entry.layer == OverlayLayer::SafetyModal)?;
        let stored = self.entries.remove(pos);
        let restore = stored.trigger_node_id.or(stored.fallback_landmark_id);
        Some((stored.entry, decision, restore))
    }

    /// Returns the visibility state of overlay `id`, if present.
    #[must_use]
    pub fn overlay_state(&self, id: u64) -> Option<OverlayState> {
        self.entries
            .iter()
            .find(|s| s.entry.id == id)
            .map(|s| s.state)
    }

    /// Returns attached [`SafetyModalMeta`] for overlay `id`, if present.
    #[must_use]
    pub fn safety_meta(&self, id: u64) -> Option<&SafetyModalMeta> {
        self.entries
            .iter()
            .find(|s| s.entry.id == id)
            .and_then(|s| s.safety_meta.as_ref())
    }

    /// Sets minimized state for a [`OverlayLayer::SafetyModal`] without removing it.
    pub fn set_minimized(&mut self, id: u64, minimized: bool) -> bool {
        if let Some(slot) = self
            .entries
            .iter_mut()
            .find(|s| s.entry.id == id && s.entry.layer == OverlayLayer::SafetyModal)
        {
            slot.state = if minimized {
                OverlayState::Minimized
            } else {
                OverlayState::Active
            };
            true
        } else {
            false
        }
    }

    /// Minimizes the top active `SafetyModal`, or restores the latest minimized `SafetyModal`.
    pub fn toggle_minimize_top_safety_modal(&mut self) -> Option<(u64, OverlayState)> {
        if let Some((idx, _)) = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Active
            })
            .max_by_key(|(_, s)| s.order)
        {
            self.entries[idx].state = OverlayState::Minimized;
            return Some((self.entries[idx].entry.id, OverlayState::Minimized));
        }
        let id = self.restore_minimized_safety_modal()?;
        Some((id, OverlayState::Active))
    }

    /// Restores the most recently pushed minimized [`OverlayLayer::SafetyModal`] to `Active`.
    pub fn restore_minimized_safety_modal(&mut self) -> Option<u64> {
        let (idx, _) = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Minimized
            })
            .max_by_key(|(_, s)| s.order)?;
        self.entries[idx].state = OverlayState::Active;
        Some(self.entries[idx].entry.id)
    }

    /// Reports whether any [`OverlayLayer::SafetyModal`] is currently minimized.
    #[must_use]
    pub fn has_minimized_safety_modal(&self) -> bool {
        self.entries.iter().any(|s| {
            s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Minimized
        })
    }

    /// Reports whether any unminimized [`OverlayLayer::SafetyModal`] is currently active.
    #[must_use]
    pub fn has_active_unminimized_safety_modal(&self) -> bool {
        self.entries
            .iter()
            .any(|s| s.entry.layer == OverlayLayer::SafetyModal && s.state == OverlayState::Active)
    }

    /// Auto-closes Band 0/1 clips, seals Band 2 when a `SafetyModal` is active, and mints a token.
    pub fn begin_band2_pass(
        &self,
        list: &mut SrxDisplayList,
    ) -> Result<OverlayPaintToken, DisplayListError> {
        let _ = list.close_non_overlay_clips()?;
        if self.has_active_unminimized_safety_modal() {
            list.begin_sealed_safety();
        }
        Ok(OverlayPaintToken { _sealed: () })
    }

    /// Reports whether any overlay (active or minimized) occupies `layer`.
    #[must_use]
    pub fn contains_layer(&self, layer: OverlayLayer) -> bool {
        self.entries.iter().any(|s| s.entry.layer == layer)
    }

    /// Pops the highest-priority active overlay unless it is a sealed [`OverlayLayer::SafetyModal`].
    ///
    /// Strictly blocks `Esc` dismissal of pending approvals (`VER-SURF-27`).
    /// Use [`Self::set_minimized`] for `Alt+A` minimize or [`Self::resolve_safety_modal`] for Allow/Deny.
    pub fn pop_protected(&mut self) -> Option<OverlayEntry> {
        self.pop_protected_with_restore().map(|(entry, _)| entry)
    }

    /// Pops the highest-priority active non-`SafetyModal` overlay and returns its restore target.
    pub fn pop_protected_with_restore(&mut self) -> Option<(OverlayEntry, Option<u64>)> {
        let (idx, entry) = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, s)| s.state == OverlayState::Active)
            .max_by_key(|(_, s)| (s.entry.layer, s.order))?;
        if entry.entry.layer == OverlayLayer::SafetyModal {
            return None;
        }
        let stored = self.entries.remove(idx);
        let restore = stored.trigger_node_id.or(stored.fallback_landmark_id);
        Some((stored.entry, restore))
    }

    /// Returns the number of tracked overlays (active and minimized).
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Reports whether zero overlays are tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the highest-priority active overlay (ties broken by latest push).
    #[must_use]
    pub fn top(&self) -> Option<&OverlayEntry> {
        self.entries
            .iter()
            .filter(|s| s.state == OverlayState::Active)
            .max_by_key(|s| (s.entry.layer, s.order))
            .map(|s| &s.entry)
    }

    /// Returns the ID of the highest-layer active overlay that traps focus.
    #[must_use]
    pub fn active_focus_owner(&self) -> Option<u64> {
        self.entries
            .iter()
            .filter(|s| s.state == OverlayState::Active && s.entry.traps_focus)
            .max_by_key(|s| (s.entry.layer, s.order))
            .map(|s| s.entry.id)
    }

    /// Reports whether an out-of-process `EmbeddedWebView` must be occluded (`INV-GUI-08`).
    ///
    /// Any `SafetyModal` (active or minimized) occludes unconditionally (fail-closed), so
    /// approvals cannot be bypassed. Other overlays occlude only a webview whose bounds they
    /// intersect from a higher layer.
    #[must_use]
    pub fn is_webview_occluded(&self) -> bool {
        if self.contains_layer(OverlayLayer::SafetyModal) {
            return true;
        }
        self.entries
            .iter()
            .filter(|s| s.entry.layer == OverlayLayer::EmbeddedWebView)
            .any(|web| self.webview_entry_occluded(web))
    }

    /// Reports whether the webview entry `web` must be occluded (`INV-GUI-08`).
    fn webview_entry_occluded(&self, web: &StoredOverlay) -> bool {
        self.entries.iter().any(|s| {
            s.entry.layer == OverlayLayer::SafetyModal
                || (s.entry.layer > web.entry.layer
                    && rects_intersect(s.entry.bounds, web.entry.bounds))
        })
    }

    /// Returns active overlays sorted ascending by `(layer, insertion_order)` so top layers paint last.
    #[must_use]
    pub fn render_order(&self) -> Vec<&OverlayEntry> {
        let mut refs: Vec<&StoredOverlay> = self
            .entries
            .iter()
            .filter(|s| s.state == OverlayState::Active)
            .collect();
        refs.sort_by_key(|s| (s.entry.layer, s.order));
        refs.into_iter().map(|s| &s.entry).collect()
    }

    /// Writes active overlay indices sorted ascending by `(layer, order)` into caller-owned `out`.
    pub fn write_render_order_indices(&self, out: &mut Vec<usize>) {
        out.clear();
        for (idx, stored) in self.entries.iter().enumerate() {
            if stored.state == OverlayState::Active {
                out.push(idx);
            }
        }
        out.sort_unstable_by_key(|&i| (self.entries[i].entry.layer, self.entries[i].order));
    }

    /// Borrows the overlay entry stored at raw index `index`, if in bounds.
    #[must_use]
    pub fn entry_at(&self, index: usize) -> Option<&OverlayEntry> {
        self.entries.get(index).map(|s| &s.entry)
    }

    /// Returns the monotonic mount generation (`>= 1`) of overlay `id`, if present.
    #[must_use]
    pub fn mount_generation(&self, id: u64) -> Option<u64> {
        self.entries
            .iter()
            .find(|s| s.entry.id == id)
            .map(|s| s.order)
    }

    /// Resolves Band 2 pointer hit-testing in descending `(layer, insertion_order)` priority.
    ///
    /// Occluded `EmbeddedWebView` entries are skipped (`INV-GUI-08`), including while a
    /// `SafetyModal` is minimized. Focus-trapping active overlays absorb outside clicks as
    /// [`OverlayHitTarget::Scrim`].
    #[must_use]
    pub fn hit_test(&self, x: i32, y: i32) -> OverlayHitTarget {
        let mut refs: Vec<&StoredOverlay> = self
            .entries
            .iter()
            .filter(|s| {
                s.state == OverlayState::Active
                    && !(s.entry.layer == OverlayLayer::EmbeddedWebView
                        && self.webview_entry_occluded(s))
            })
            .collect();
        refs.sort_by_key(|s| core::cmp::Reverse((s.entry.layer, s.order)));

        for stored in refs {
            if stored.entry.bounds.contains(x, y) {
                return OverlayHitTarget::Card {
                    id: stored.entry.id,
                    layer: stored.entry.layer,
                };
            }
            if stored.entry.traps_focus {
                return OverlayHitTarget::Scrim {
                    owner_id: stored.entry.id,
                    layer: stored.entry.layer,
                };
            }
        }
        OverlayHitTarget::PassThrough
    }

    /// Dispatches a pointer click against Band 2 overlays with fail-closed `SafetyModal` scrims.
    pub fn dispatch_pointer_click(&mut self, x: i32, y: i32) -> OverlayClickOutcome {
        match self.hit_test(x, y) {
            OverlayHitTarget::Card { id, layer } => OverlayClickOutcome::CardClicked { id, layer },
            OverlayHitTarget::Scrim { owner_id, layer } => {
                if layer == OverlayLayer::SafetyModal {
                    OverlayClickOutcome::ScrimBlockedSafetyModal { id: owner_id }
                } else {
                    let _ = self.dismiss(owner_id);
                    OverlayClickOutcome::ScrimDismissed {
                        id: owner_id,
                        layer,
                    }
                }
            }
            OverlayHitTarget::PassThrough => OverlayClickOutcome::PassThrough,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: u64, layer: OverlayLayer) -> OverlayEntry {
        OverlayEntry {
            id,
            layer,
            title: format!("overlay-{id}"),
            bounds: Rect::new(0, 0, 120, 40),
            traps_focus: layer >= OverlayLayer::CommandPalette,
        }
    }

    fn boxed(id: u64, layer: OverlayLayer, bounds: Rect) -> OverlayEntry {
        OverlayEntry {
            id,
            layer,
            title: format!("overlay-{id}"),
            bounds,
            traps_focus: layer >= OverlayLayer::CommandPalette,
        }
    }

    #[test]
    fn inv_gui_08_occlusion_uses_rect_intersection_and_layer_order() {
        let web = Rect::new(0, 0, 400, 300);
        let mut stack = OverlayDispatcher::new();
        assert!(
            stack
                .push(boxed(1, OverlayLayer::EmbeddedWebView, web))
                .is_ok()
        );
        assert!(!stack.is_webview_occluded());

        // Tooltip outside the webview (edge-adjacent) does not occlude it.
        assert!(
            stack
                .push(boxed(2, OverlayLayer::Tooltip, Rect::new(400, 0, 80, 20)))
                .is_ok()
        );
        assert!(!stack.is_webview_occluded());
        assert_eq!(
            stack.hit_test(10, 10),
            OverlayHitTarget::Card {
                id: 1,
                layer: OverlayLayer::EmbeddedWebView,
            }
        );

        // Overlapping context menu occludes it.
        assert!(
            stack
                .push(boxed(
                    3,
                    OverlayLayer::ContextMenu,
                    Rect::new(390, 290, 40, 40)
                ))
                .is_ok()
        );
        assert!(stack.is_webview_occluded());
        assert_eq!(stack.hit_test(10, 10), OverlayHitTarget::PassThrough);
        assert!(stack.dismiss(3).is_some());
        assert!(!stack.is_webview_occluded());

        // A second webview never occludes the first (same layer, not above).
        assert!(
            stack
                .push(boxed(
                    4,
                    OverlayLayer::EmbeddedWebView,
                    Rect::new(10, 10, 50, 50)
                ))
                .is_ok()
        );
        assert!(!stack.is_webview_occluded());

        // SafetyModal occludes unconditionally, even with no overlap and while minimized.
        assert!(
            stack
                .push(boxed(
                    5,
                    OverlayLayer::SafetyModal,
                    Rect::new(1000, 1000, 50, 50)
                ))
                .is_ok()
        );
        assert!(stack.is_webview_occluded());
        assert!(stack.set_minimized(5, true));
        assert!(stack.is_webview_occluded());
        assert!(
            stack
                .resolve_safety_modal(5, SafetyDecision::Deny)
                .is_some()
        );
        assert!(!stack.is_webview_occluded());

        // SafetyModal occludes fail-closed even before any webview mounts.
        let mut lone = OverlayDispatcher::new();
        assert!(
            lone.push(boxed(9, OverlayLayer::CommandPalette, web))
                .is_ok()
        );
        assert!(!lone.is_webview_occluded());
        assert!(lone.push(boxed(10, OverlayLayer::SafetyModal, web)).is_ok());
        assert!(lone.is_webview_occluded());
    }

    #[test]
    fn pop_dismiss_and_pop_protected_guard_safety_modal_without_priority_inversion() {
        let mut stack = OverlayDispatcher::new();
        assert!(stack.push(entry(1, OverlayLayer::ContextMenu)).is_ok());
        assert!(stack.push(entry(2, OverlayLayer::CommandPalette)).is_ok());
        assert!(stack.contains_layer(OverlayLayer::CommandPalette));

        assert_eq!(stack.pop_protected().map(|e| e.id), Some(2));
        assert!(!stack.contains_layer(OverlayLayer::CommandPalette));

        assert!(stack.push(entry(3, OverlayLayer::SafetyModal)).is_ok());
        assert!(stack.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(stack.pop_protected(), None);
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.dismiss(3), None);
        assert_eq!(stack.len(), 2);

        // Lower-layer overlay pushed after SafetyModal cannot invert priority on Escape.
        assert!(stack.push(entry(4, OverlayLayer::Tooltip)).is_ok());
        assert_eq!(stack.top().map(|e| e.id), Some(3));
        assert_eq!(stack.pop_protected(), None);
        assert_eq!(stack.len(), 3);

        // Minimize yields focus/paint while keeping SafetyModal occlusion active.
        assert_eq!(
            stack.toggle_minimize_top_safety_modal(),
            Some((3, OverlayState::Minimized))
        );
        assert!(stack.has_minimized_safety_modal());
        assert!(stack.contains_layer(OverlayLayer::SafetyModal));
        assert!(stack.is_webview_occluded());
        assert_eq!(stack.top().map(|e| e.id), Some(1));

        // Restore brings SafetyModal back to top focus.
        assert_eq!(
            stack.toggle_minimize_top_safety_modal(),
            Some((3, OverlayState::Active))
        );
        assert_eq!(stack.top().map(|e| e.id), Some(3));

        // Only resolve_safety_modal removes SafetyModal.
        assert_eq!(
            stack
                .resolve_safety_modal(3, SafetyDecision::Allow)
                .map(|(e, d)| (e.id, d)),
            Some((3, SafetyDecision::Allow))
        );
        assert!(!stack.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(stack.pop_protected().map(|e| e.id), Some(1));
        assert_eq!(stack.pop_protected().map(|e| e.id), Some(4));
    }

    #[test]
    fn push_rejects_unsafe_titles_and_zero_area_bounds() {
        let mut stack = OverlayDispatcher::new();
        for bad_title in [
            String::new(),
            " leading".to_owned(),
            "trailing ".to_owned(),
            "bidi\u{202E}spoof".to_owned(),
            "zwsp\u{200B}hidden".to_owned(),
            "tag\u{E0001}hidden".to_owned(),
            "ctrl\nline".to_owned(),
            "x".repeat(MAX_OVERLAY_TITLE_BYTES + 1),
        ] {
            let mut e = entry(10, OverlayLayer::SafetyModal);
            e.title = bad_title;
            assert_eq!(stack.push(e), Err(OverlayError::InvalidTitle));
        }

        let mut zero_w = entry(11, OverlayLayer::SafetyModal);
        zero_w.bounds = Rect::new(0, 0, 0, 40);
        assert_eq!(stack.push(zero_w), Err(OverlayError::InvalidBounds));

        let mut zero_h = entry(12, OverlayLayer::SafetyModal);
        zero_h.bounds = Rect::new(0, 0, 120, 0);
        assert_eq!(stack.push(zero_h), Err(OverlayError::InvalidBounds));
        assert!(stack.is_empty());
    }

    #[test]
    fn safety_modal_enforces_layer_focus_trap_and_safe_summary() {
        let mut stack = OverlayDispatcher::new();
        let mut no_trap = entry(20, OverlayLayer::SafetyModal);
        no_trap.traps_focus = false;
        assert_eq!(stack.push(no_trap), Err(OverlayError::InvalidSafetyModal));

        let valid_meta = SafetyModalMeta {
            summary: "Approve workspace export".to_owned(),
            risk_tier_code: 2,
            cvd_safe: false,
        };
        assert_eq!(
            stack.push_safety_modal(entry(21, OverlayLayer::Tooltip), valid_meta.clone()),
            Err(OverlayError::InvalidSafetyModal)
        );

        for bad_summary in [
            String::new(),
            " leading".to_owned(),
            "bidi\u{202E}spoof".to_owned(),
            "ctrl\nline".to_owned(),
            "x".repeat(MAX_SAFETY_SUMMARY_BYTES + 1),
        ] {
            let meta = SafetyModalMeta {
                summary: bad_summary,
                risk_tier_code: 2,
                cvd_safe: false,
            };
            assert_eq!(
                stack.push_safety_modal(entry(22, OverlayLayer::SafetyModal), meta),
                Err(OverlayError::InvalidSafetyModal)
            );
        }

        assert!(
            stack
                .push_safety_modal(entry(23, OverlayLayer::SafetyModal), valid_meta)
                .is_ok()
        );
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn rect_contains_handles_edges_negatives_max_bounds_and_zero_area() {
        let r = Rect::new(-10, 5, 20, 10);
        assert!(r.contains(-10, 5));
        assert!(r.contains(9, 14));
        assert!(!r.contains(-11, 5));
        assert!(!r.contains(10, 5));
        assert!(!r.contains(0, 4));
        assert!(!r.contains(0, 15));

        let edge_max = Rect::new(i32::MAX - 2, i32::MAX - 2, 10, 10);
        assert!(edge_max.contains(i32::MAX - 2, i32::MAX - 2));
        assert!(edge_max.contains(i32::MAX, i32::MAX));
        assert!(!edge_max.contains(i32::MAX - 3, i32::MAX));

        assert!(!Rect::new(0, 0, 0, 10).contains(0, 0));
        assert!(!Rect::new(0, 0, 10, 0).contains(0, 0));
    }

    #[test]
    fn mount_generation_starts_at_one_increments_on_remount_and_checks_overflow() {
        let mut stack = OverlayDispatcher::new();
        assert!(stack.push(entry(42, OverlayLayer::CommandPalette)).is_ok());
        let gen1 = stack.mount_generation(42);
        assert_eq!(gen1, Some(1));
        assert!(stack.dismiss(42).is_some());
        assert_eq!(stack.mount_generation(42), None);

        assert!(stack.push(entry(42, OverlayLayer::CommandPalette)).is_ok());
        let gen2 = stack.mount_generation(42);
        assert_eq!(gen2, Some(2));
        assert!(gen2 > gen1);

        stack.next_order = u64::MAX;
        assert_eq!(
            stack.push(entry(99, OverlayLayer::ContextMenu)),
            Err(OverlayError::GenerationOverflow)
        );
    }

    #[test]
    fn write_render_order_indices_matches_render_order_and_entry_at() {
        let mut stack = OverlayDispatcher::new();
        assert!(stack.push(entry(1, OverlayLayer::CommandPalette)).is_ok());
        assert!(stack.push(entry(2, OverlayLayer::ContextMenu)).is_ok());
        assert!(stack.push(entry(3, OverlayLayer::SafetyModal)).is_ok());
        stack.set_minimized(3, true);

        let mut indices = Vec::with_capacity(4);
        stack.write_render_order_indices(&mut indices);
        let expected: Vec<u64> = stack.render_order().into_iter().map(|e| e.id).collect();
        let actual: Vec<u64> = indices
            .iter()
            .filter_map(|&i| stack.entry_at(i).map(|e| e.id))
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(stack.entry_at(99), None);
    }

    #[test]
    fn hit_test_and_click_absorb_scrim_and_block_priority_inversion() {
        let mut stack = OverlayDispatcher::new();
        assert!(
            stack
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::CommandPalette,
                    title: "Palette".to_owned(),
                    bounds: Rect::new(100, 50, 200, 100),
                    traps_focus: true,
                })
                .is_ok()
        );
        // Click inside card does not dismiss.
        assert_eq!(
            stack.dispatch_pointer_click(150, 80),
            OverlayClickOutcome::CardClicked {
                id: 1,
                layer: OverlayLayer::CommandPalette,
            }
        );
        assert_eq!(stack.len(), 1);
        // Click outside card dismisses CommandPalette via scrim.
        assert_eq!(
            stack.dispatch_pointer_click(10, 10),
            OverlayClickOutcome::ScrimDismissed {
                id: 1,
                layer: OverlayLayer::CommandPalette,
            }
        );
        assert!(stack.is_empty());

        assert!(
            stack
                .push(OverlayEntry {
                    id: 10,
                    layer: OverlayLayer::EmbeddedWebView,
                    title: "WebView".to_owned(),
                    bounds: Rect::new(20, 20, 180, 120),
                    traps_focus: false,
                })
                .is_ok()
        );
        assert!(
            stack
                .push(OverlayEntry {
                    id: 20,
                    layer: OverlayLayer::SafetyModal,
                    title: "Safety".to_owned(),
                    bounds: Rect::new(200, 80, 160, 100),
                    traps_focus: true,
                })
                .is_ok()
        );
        // Lower-layer overlay pushed after SafetyModal must not steal hit-testing.
        assert!(
            stack
                .push(OverlayEntry {
                    id: 30,
                    layer: OverlayLayer::Tooltip,
                    title: "Tip".to_owned(),
                    bounds: Rect::new(400, 40, 100, 50),
                    traps_focus: false,
                })
                .is_ok()
        );

        assert_eq!(
            stack.dispatch_pointer_click(250, 100),
            OverlayClickOutcome::CardClicked {
                id: 20,
                layer: OverlayLayer::SafetyModal,
            }
        );
        assert_eq!(
            stack.dispatch_pointer_click(420, 60),
            OverlayClickOutcome::ScrimBlockedSafetyModal { id: 20 }
        );
        assert_eq!(
            stack.dispatch_pointer_click(50, 50),
            OverlayClickOutcome::ScrimBlockedSafetyModal { id: 20 }
        );
        assert!(stack.contains_layer(OverlayLayer::SafetyModal));

        // Minimize lets Tooltip receive clicks while keeping EmbeddedWebView occluded.
        assert_eq!(
            stack.toggle_minimize_top_safety_modal(),
            Some((20, OverlayState::Minimized))
        );
        assert!(stack.is_webview_occluded());
        assert_eq!(stack.hit_test(50, 50), OverlayHitTarget::PassThrough);
        assert_eq!(
            stack.hit_test(420, 60),
            OverlayHitTarget::Card {
                id: 30,
                layer: OverlayLayer::Tooltip,
            }
        );
    }

    #[test]
    fn pn_assure_01_trusted_chrome_clips_untrusted_slot_and_blocks_hijack() {
        let mut stack = OverlayDispatcher::new();
        assert!(stack.allows_untrusted_focus_change());
        assert!(stack.allows_untrusted_pointer_event());
        let modal_rect = Rect::new(100, 100, 200, 120);
        let res = stack.push_trusted_modal(
            TrustedModalKind::ApprovalCard,
            OverlayEntry {
                id: 1,
                layer: OverlayLayer::SafetyModal,
                title: "Approve write".to_owned(),
                bounds: modal_rect,
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Confirm action".to_owned(),
                risk_tier_code: 2,
                cvd_safe: true,
            },
        );
        assert!(res.is_ok());
        assert!(!stack.allows_untrusted_focus_change());
        assert!(!stack.allows_untrusted_pointer_event());
        let trusted = stack.active_trusted_bounds();
        assert_eq!(trusted, vec![modal_rect]);
        assert_eq!(
            clip_untrusted_rect_against_trusted(Rect::new(150, 150, 80, 40), &trusted),
            None
        );
        assert_eq!(
            clip_untrusted_rect_against_trusted(Rect::new(320, 100, 80, 40), &trusted),
            Some(Rect::new(320, 100, 80, 40))
        );
    }
}
