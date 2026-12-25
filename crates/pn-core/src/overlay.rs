//! Layered `OverlayDispatcher` enforcing `INV-GUI-08` WebView occlusion under Safety Modals.

use core::fmt;

use crate::display_list::Rect;

/// Maximum number of concurrent overlays retained by [`OverlayDispatcher`].
pub const MAX_OVERLAYS: usize = 32;

/// Maximum UTF-8 byte length permitted for an overlay title.
pub const MAX_OVERLAY_TITLE_BYTES: usize = 256;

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
}

impl fmt::Display for OverlayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StackFull { max } => write!(f, "overlay stack is full (max {max})"),
            Self::DuplicateId(id) => write!(f, "duplicate overlay id {id}"),
            Self::InvalidTitle => f.write_str("overlay title is empty, oversized, or unsafe"),
            Self::InvalidBounds => f.write_str("overlay bounds must have non-zero area"),
        }
    }
}

fn is_unsafe_title_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{061C}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn validate_overlay_title(title: &str) -> Result<(), OverlayError> {
    if title.is_empty()
        || title.len() > MAX_OVERLAY_TITLE_BYTES
        || title.trim() != title
        || title.chars().any(is_unsafe_title_char)
    {
        return Err(OverlayError::InvalidTitle);
    }
    Ok(())
}

impl core::error::Error for OverlayError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StoredOverlay {
    order: u64,
    entry: OverlayEntry,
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
        validate_overlay_title(&entry.title)?;
        if entry.bounds.width == 0 || entry.bounds.height == 0 {
            return Err(OverlayError::InvalidBounds);
        }
        if self.entries.len() >= MAX_OVERLAYS {
            return Err(OverlayError::StackFull { max: MAX_OVERLAYS });
        }
        if self.entries.iter().any(|s| s.entry.id == entry.id) {
            return Err(OverlayError::DuplicateId(entry.id));
        }
        let order = self.next_order;
        self.next_order = self.next_order.saturating_add(1);
        self.entries.push(StoredOverlay { order, entry });
        Ok(())
    }

    /// Removes and returns the most recently pushed overlay.
    pub fn pop(&mut self) -> Option<OverlayEntry> {
        self.entries.pop().map(|s| s.entry)
    }

    /// Removes and returns the overlay matching `id`, if active.
    pub fn dismiss(&mut self, id: u64) -> Option<OverlayEntry> {
        let pos = self.entries.iter().position(|s| s.entry.id == id)?;
        Some(self.entries.remove(pos).entry)
    }

    /// Reports whether any active overlay occupies `layer`.
    #[must_use]
    pub fn contains_layer(&self, layer: OverlayLayer) -> bool {
        self.entries.iter().any(|s| s.entry.layer == layer)
    }

    /// Pops the highest-priority overlay unless it is a sealed [`OverlayLayer::SafetyModal`].
    ///
    /// Strictly blocks `Esc` dismissal of pending approvals (`VER-SURF-27`).
    /// Use [`Self::dismiss`] for explicit `Alt+A` minimize or Allow/Deny decisions.
    pub fn pop_protected(&mut self) -> Option<OverlayEntry> {
        let (idx, entry) = self
            .entries
            .iter()
            .enumerate()
            .max_by_key(|(_, s)| (s.entry.layer, s.order))?;
        if entry.entry.layer == OverlayLayer::SafetyModal {
            return None;
        }
        Some(self.entries.remove(idx).entry)
    }

    /// Returns the number of active overlays.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Reports whether zero overlays are active.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the highest-priority active overlay (ties broken by latest push).
    #[must_use]
    pub fn top(&self) -> Option<&OverlayEntry> {
        self.entries
            .iter()
            .max_by_key(|s| (s.entry.layer, s.order))
            .map(|s| &s.entry)
    }

    /// Returns the ID of the highest-layer overlay that traps focus.
    #[must_use]
    pub fn active_focus_owner(&self) -> Option<u64> {
        self.entries
            .iter()
            .filter(|s| s.entry.traps_focus)
            .max_by_key(|s| (s.entry.layer, s.order))
            .map(|s| s.entry.id)
    }

    /// Reports whether an out-of-process `EmbeddedWebView` must be occluded (`INV-GUI-08`).
    #[must_use]
    pub fn is_webview_occluded(&self) -> bool {
        self.entries
            .iter()
            .any(|s| s.entry.layer > OverlayLayer::EmbeddedWebView)
    }

    /// Returns overlays sorted ascending by `(layer, insertion_order)` so top layers paint last.
    #[must_use]
    pub fn render_order(&self) -> Vec<&OverlayEntry> {
        let mut refs: Vec<&StoredOverlay> = self.entries.iter().collect();
        refs.sort_by_key(|s| (s.entry.layer, s.order));
        refs.into_iter().map(|s| &s.entry).collect()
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

    #[test]
    fn pop_protected_blocks_safety_modal_and_dismiss_allows_explicit_minimize() {
        let mut stack = OverlayDispatcher::new();
        assert!(stack.push(entry(1, OverlayLayer::ContextMenu)).is_ok());
        assert!(stack.push(entry(2, OverlayLayer::CommandPalette)).is_ok());
        assert!(stack.contains_layer(OverlayLayer::CommandPalette));

        assert_eq!(stack.pop_protected().map(|e| e.id), Some(2));
        assert!(!stack.contains_layer(OverlayLayer::CommandPalette));

        assert!(stack.push(entry(3, OverlayLayer::SafetyModal)).is_ok());
        assert!(stack.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(stack.pop_protected(), None);
        assert_eq!(stack.len(), 2);

        // Explicit dismiss removes the SafetyModal on Alt+A minimize or decision.
        assert_eq!(stack.dismiss(3).map(|e| e.id), Some(3));
        assert!(!stack.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(stack.pop_protected().map(|e| e.id), Some(1));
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
}
