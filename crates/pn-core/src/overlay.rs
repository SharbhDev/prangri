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
            trigger_node_id: trigger_node_id.filter(|&id| id != 0),
            fallback_landmark_id: fallback_landmark_id.filter(|&id| id != 0),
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
mod tests;
