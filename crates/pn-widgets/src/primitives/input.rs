//! Flat [`HitMap`], [`PointerCapture`] dead-zone and `SafetyModal` `300 ms` cooldown, and key mapping.

use pn_core::{
    KeyModifiers, OverlayDispatcher, PointerButton, Rect, RenderBand, WidgetId, WidgetKey,
};
use pn_sbc::KeyEvent;

use crate::primitives::context::MAX_HIT_ENTRIES;

/// Manhattan pixel threshold required before a pointer press promotes to a drag.
pub const DRAG_DEADZONE_PX: i32 = 4;

/// Lazy input-acceptance cooldown enforced after a Band 2 `SafetyModal` mounts (`300 ms`).
pub const MODAL_COOLDOWN_MS: u64 = 300;

/// Single hit-testable region recorded during a frame paint pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitEntry {
    pub widget_id: WidgetId,
    pub band: RenderBand,
    pub bounds: Rect,
}

/// Bounded per-frame hit-test table resolving back-to-front by `(RenderBand, paint_order)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HitMap {
    entries: Vec<HitEntry>,
    dropped_entries: u64,
}

impl HitMap {
    /// Creates an empty hit map.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            dropped_entries: 0,
        }
    }

    /// Clears recorded regions while retaining backing capacity.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.dropped_entries = 0;
    }

    /// Appends a region, failing closed once [`MAX_HIT_ENTRIES`] is reached.
    pub fn push(&mut self, widget_id: WidgetId, band: RenderBand, bounds: Rect) -> bool {
        if self.entries.len() >= MAX_HIT_ENTRIES {
            self.dropped_entries = self.dropped_entries.saturating_add(1);
            return false;
        }
        self.entries.push(HitEntry {
            widget_id,
            band,
            bounds,
        });
        true
    }

    /// Returns the number of registered hit entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Reports whether zero hit entries are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns entries dropped because [`MAX_HIT_ENTRIES`] was exceeded.
    #[must_use]
    pub const fn dropped_entries(&self) -> u64 {
        self.dropped_entries
    }

    /// Hit-tests `(x, y)` back-to-front, blocking non-Overlay hits while a `SafetyModal` is unminimized.
    #[must_use]
    pub fn hit_test(&self, x: i32, y: i32, overlays: &OverlayDispatcher) -> Option<HitEntry> {
        let block_below_band2 = overlays.has_active_unminimized_safety_modal();
        let mut best: Option<(u8, usize, HitEntry)> = None;
        for (idx, &entry) in self.entries.iter().enumerate() {
            if block_below_band2 && entry.band != RenderBand::Overlay {
                continue;
            }
            if !entry.bounds.contains(x, y) {
                continue;
            }
            let key = (entry.band as u8, idx);
            if best.is_none_or(|(b_band, b_idx, _)| key > (b_band, b_idx)) {
                best = Some((key.0, key.1, entry));
            }
        }
        best.map(|(_, _, entry)| entry)
    }
}

/// Input event kind checked against the lazy `300 ms` `SafetyModal` cooldown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalConfirmInput {
    PointerDown,
    PointerUp,
    KeyConfirm,
}

/// Pointer capture state machine enforcing drag dead-zone, abort-on-modal, and lazy `300 ms` cooldown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerCapture {
    owner: Option<WidgetId>,
    button: Option<PointerButton>,
    start_x: i32,
    start_y: i32,
    dragging: bool,
    modal_mount_ms: Option<u64>,
    modal_cooldown_until_ms: Option<u64>,
    fresh_down_after_cooldown: bool,
    cooldown_rejections: u64,
}

impl PointerCapture {
    /// Creates an idle pointer capture state machine.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            owner: None,
            button: None,
            start_x: 0,
            start_y: 0,
            dragging: false,
            modal_mount_ms: None,
            modal_cooldown_until_ms: None,
            fresh_down_after_cooldown: false,
            cooldown_rejections: 0,
        }
    }

    /// Returns the widget currently holding pointer capture, if any.
    #[must_use]
    pub const fn owner(&self) -> Option<WidgetId> {
        self.owner
    }

    /// Reports whether the captured pointer has cleared [`DRAG_DEADZONE_PX`].
    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Returns the active cooldown deadline in milliseconds, if a `SafetyModal` is mounted.
    #[must_use]
    pub const fn modal_cooldown_until_ms(&self) -> Option<u64> {
        self.modal_cooldown_until_ms
    }

    /// Returns the count of premature inputs rejected by the modal cooldown.
    #[must_use]
    pub const fn cooldown_rejections(&self) -> u64 {
        self.cooldown_rejections
    }

    /// Begins pointer capture for `owner` at `(x, y)`.
    pub fn begin(&mut self, owner: WidgetId, button: PointerButton, x: i32, y: i32) {
        self.owner = Some(owner);
        self.button = Some(button);
        self.start_x = x;
        self.start_y = y;
        self.dragging = false;
    }

    /// Updates drag promotion based on Manhattan distance from the capture origin.
    pub fn update_move(&mut self, x: i32, y: i32) -> bool {
        if self.owner.is_none() {
            return false;
        }
        if !self.dragging {
            let dx = i64::from(x).saturating_sub(i64::from(self.start_x)).abs();
            let dy = i64::from(y).saturating_sub(i64::from(self.start_y)).abs();
            if dx.saturating_add(dy) >= i64::from(DRAG_DEADZONE_PX) {
                self.dragging = true;
            }
        }
        self.dragging
    }

    /// Ends active capture and returns `(owner, was_dragging)`.
    pub fn end(&mut self) -> Option<(WidgetId, bool)> {
        let owner = self.owner.take()?;
        let was_dragging = self.dragging;
        self.button = None;
        self.dragging = false;
        Some((owner, was_dragging))
    }

    /// Cancels active capture immediately without committing any drag preview.
    pub fn cancel(&mut self) -> Option<WidgetId> {
        let owner = self.owner.take();
        self.button = None;
        self.dragging = false;
        owner
    }

    /// Records a `SafetyModal` mount, cancelling any active drag and arming the `300 ms` cooldown.
    pub fn on_safety_modal_mounted(&mut self, mount_ms: u64) -> Option<WidgetId> {
        let aborted = self.cancel();
        self.modal_mount_ms = Some(mount_ms);
        self.modal_cooldown_until_ms = Some(mount_ms.saturating_add(MODAL_COOLDOWN_MS));
        self.fresh_down_after_cooldown = false;
        aborted
    }

    /// Clears modal cooldown state once no `SafetyModal` remains open.
    pub fn on_safety_modal_closed(&mut self) {
        self.modal_mount_ms = None;
        self.modal_cooldown_until_ms = None;
        self.fresh_down_after_cooldown = false;
    }

    /// Checks whether a `SafetyModal` confirm input is permitted at `now_ms`.
    ///
    /// Re-anchors the cooldown deadline if the monotonic clock regresses (`now_ms < mount_ms`),
    /// and requires a fresh `PointerDown` after expiry before accepting `PointerUp`.
    pub fn allow_modal_confirm(&mut self, input: ModalConfirmInput, now_ms: u64) -> bool {
        let (Some(mount_ms), Some(until_ms)) = (self.modal_mount_ms, self.modal_cooldown_until_ms)
        else {
            return true;
        };
        if now_ms < mount_ms {
            self.modal_mount_ms = Some(now_ms);
            self.modal_cooldown_until_ms = Some(now_ms.saturating_add(MODAL_COOLDOWN_MS));
            self.fresh_down_after_cooldown = false;
            self.cooldown_rejections = self.cooldown_rejections.saturating_add(1);
            return false;
        }
        if now_ms < until_ms {
            if input == ModalConfirmInput::PointerDown {
                self.fresh_down_after_cooldown = false;
            }
            self.cooldown_rejections = self.cooldown_rejections.saturating_add(1);
            return false;
        }
        match input {
            ModalConfirmInput::PointerDown => {
                self.fresh_down_after_cooldown = true;
                true
            }
            ModalConfirmInput::PointerUp => {
                if self.fresh_down_after_cooldown {
                    self.fresh_down_after_cooldown = false;
                    true
                } else {
                    self.cooldown_rejections = self.cooldown_rejections.saturating_add(1);
                    false
                }
            }
            ModalConfirmInput::KeyConfirm => true,
        }
    }
}

/// Converts a [`pn_sbc::KeyEvent`] into [`pn_core::WidgetKey`].
#[must_use]
pub const fn widget_key_from_sbc(key: KeyEvent) -> WidgetKey {
    match key {
        KeyEvent::Char(ch) => WidgetKey::Char(ch),
        KeyEvent::Enter => WidgetKey::Enter,
        KeyEvent::Backspace => WidgetKey::Backspace,
        KeyEvent::Tab => WidgetKey::Tab,
        KeyEvent::BackTab => WidgetKey::BackTab,
        KeyEvent::Escape => WidgetKey::Escape,
        KeyEvent::Up => WidgetKey::Up,
        KeyEvent::Down => WidgetKey::Down,
        KeyEvent::Left => WidgetKey::Left,
        KeyEvent::Right => WidgetKey::Right,
        KeyEvent::Home => WidgetKey::Home,
        KeyEvent::End => WidgetKey::End,
        KeyEvent::PageUp => WidgetKey::PageUp,
        KeyEvent::PageDown => WidgetKey::PageDown,
        KeyEvent::Ctrl(c) => WidgetKey::Ctrl(c),
        KeyEvent::F6 => WidgetKey::F6,
    }
}

/// Helper building default [`KeyModifiers`] for a [`pn_sbc::KeyEvent`].
#[must_use]
pub const fn modifiers_from_sbc(key: KeyEvent) -> KeyModifiers {
    match key {
        KeyEvent::Ctrl(_) => KeyModifiers {
            shift: false,
            ctrl: true,
            alt: false,
            meta: false,
        },
        KeyEvent::BackTab => KeyModifiers {
            shift: true,
            ctrl: false,
            alt: false,
            meta: false,
        },
        _ => KeyModifiers::none(),
    }
}
