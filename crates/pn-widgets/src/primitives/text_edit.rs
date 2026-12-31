//! [`TextEditPrimitive`] (UTF-8 IME preedit & `INV-GUI-02`), [`SelectionModel`], and [`SplitRatioKernel`].

use core::ops::Range;

use pn_core::{ImeClauseRange, Rect, strip_unsafe_ui_chars_with_count};
use pn_layout::{FlexDirection, split_pane_rects};

/// Hard upper bound on IME preedit clause spans accepted in one update.
pub const MAX_PREEDIT_CLAUSES: usize = 256;

/// Hard upper bound on indices retained inside one [`SelectionModel`].
pub const MAX_SELECTED_ITEMS: usize = 65_536;

/// Active IME preedit composition state freezing `buffer_rev` until commit or cancel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreeditState {
    pub text: String,
    pub clauses: Vec<ImeClauseRange>,
    pub cursor_byte: usize,
}

/// Outcome returned by [`TextEditPrimitive`] mutating calls.
///
/// `Stripped` means the call inserted nothing; `stripped_chars` counts the chars that
/// sanitization removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEditOutcome {
    Ignored,
    Updated { stripped_chars: usize },
    Stripped { stripped_chars: usize },
    PreeditUpdated,
    PreeditCancelled,
    SuppressedDuringComposition,
}

/// Headless UTF-8 text buffer with strict IME boundary validation and `INV-GUI-02` sanitization.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextEditPrimitive {
    buffer: String,
    cursor_byte: usize,
    buffer_rev: u64,
    preedit: Option<PreeditState>,
    max_bytes: usize,
}

impl TextEditPrimitive {
    /// Creates an empty text edit primitive capped at `max_bytes`.
    #[must_use]
    pub const fn new(max_bytes: usize) -> Self {
        Self {
            buffer: String::new(),
            cursor_byte: 0,
            buffer_rev: 0,
            preedit: None,
            max_bytes,
        }
    }

    /// Borrows the committed UTF-8 buffer.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.buffer
    }

    /// Returns the committed cursor UTF-8 byte offset.
    #[must_use]
    pub const fn cursor_byte(&self) -> usize {
        self.cursor_byte
    }

    /// Returns the monotonic buffer revision (frozen while IME preedit is active).
    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Borrows active IME preedit state, if composing.
    #[must_use]
    pub const fn preedit(&self) -> Option<&PreeditState> {
        self.preedit.as_ref()
    }

    /// Reports whether IME composition is active.
    #[must_use]
    pub const fn is_composing(&self) -> bool {
        self.preedit.is_some()
    }

    /// Validates and sets IME preedit state without advancing `buffer_rev`.
    ///
    /// Rejects non-UTF-8 char boundaries or out-of-range clause spans fail-closed.
    pub fn set_preedit(
        &mut self,
        text: &str,
        clauses: &[ImeClauseRange],
        cursor_byte: usize,
    ) -> TextEditOutcome {
        if text.is_empty() {
            self.preedit = None;
            return TextEditOutcome::PreeditCancelled;
        }
        if clauses.len() > MAX_PREEDIT_CLAUSES {
            return TextEditOutcome::Ignored;
        }
        if cursor_byte > text.len() || !text.is_char_boundary(cursor_byte) {
            return TextEditOutcome::Ignored;
        }
        for clause in clauses {
            if clause.start > clause.end
                || clause.end > text.len()
                || !text.is_char_boundary(clause.start)
                || !text.is_char_boundary(clause.end)
            {
                return TextEditOutcome::Ignored;
            }
        }
        let raw_cap = self.max_bytes.saturating_mul(4).max(512);
        let raw_end = clamp_to_char_boundary(text, raw_cap);
        let (mut cleaned, _) = strip_unsafe_ui_chars_with_count(&text[..raw_end]);
        let bounded_end = clamp_to_char_boundary(&cleaned, self.max_bytes);
        let truncated = bounded_end < cleaned.len();
        if truncated {
            cleaned.truncate(bounded_end);
        }
        if cleaned.is_empty() {
            self.preedit = None;
            return TextEditOutcome::PreeditCancelled;
        }
        let safe_cursor = clamp_to_char_boundary(&cleaned, cursor_byte);
        let safe_clauses = if !truncated && raw_end == text.len() && cleaned.len() == text.len() {
            clauses.to_vec()
        } else {
            Vec::new()
        };
        self.preedit = Some(PreeditState {
            text: cleaned,
            clauses: safe_clauses,
            cursor_byte: safe_cursor,
        });
        TextEditOutcome::PreeditUpdated
    }

    /// Cancels active IME preedit without modifying `buffer` or `buffer_rev`.
    pub fn cancel_preedit(&mut self) -> TextEditOutcome {
        if self.preedit.take().is_some() {
            TextEditOutcome::PreeditCancelled
        } else {
            TextEditOutcome::Ignored
        }
    }

    /// Commits IME text (or sanitized paste text), advancing `buffer_rev` once.
    pub fn commit_text(&mut self, raw: &str) -> TextEditOutcome {
        self.preedit = None;
        self.insert_sanitized(raw)
    }

    /// Sanitizes and inserts one typed scalar at the committed cursor when not composing.
    ///
    /// Returns `SuppressedDuringComposition` while an IME preedit is active so the preedit
    /// and `buffer_rev` stay frozen until the host sends `ImeCommit` or `ImeCancel`.
    pub fn insert_char(&mut self, ch: char) -> TextEditOutcome {
        if self.is_composing() {
            return TextEditOutcome::SuppressedDuringComposition;
        }
        let mut buf = [0u8; 4];
        self.insert_sanitized(ch.encode_utf8(&mut buf))
    }

    /// Sanitizes and inserts untrusted paste text at the committed cursor.
    pub fn paste(&mut self, raw: &str) -> TextEditOutcome {
        if self.is_composing() {
            return TextEditOutcome::SuppressedDuringComposition;
        }
        self.insert_sanitized(raw)
    }

    /// Suppresses `Enter` and host shortcuts while IME composition is active.
    #[must_use]
    pub const fn allow_submit_or_shortcut(&self) -> bool {
        !self.is_composing()
    }

    /// Deletes one UTF-8 scalar before the cursor when not composing.
    pub fn backspace(&mut self) -> TextEditOutcome {
        if self.is_composing() {
            return TextEditOutcome::SuppressedDuringComposition;
        }
        if self.cursor_byte == 0 {
            return TextEditOutcome::Ignored;
        }
        let prev = self.buffer[..self.cursor_byte]
            .char_indices()
            .next_back()
            .map_or(0, |(idx, _)| idx);
        self.buffer.drain(prev..self.cursor_byte);
        self.cursor_byte = prev;
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        TextEditOutcome::Updated { stripped_chars: 0 }
    }

    /// Clears the buffer and resets `cursor_byte`, advancing `buffer_rev` if non-empty.
    pub fn clear(&mut self) {
        self.preedit = None;
        if !self.buffer.is_empty() {
            self.buffer.clear();
            self.cursor_byte = 0;
            self.buffer_rev = self.buffer_rev.saturating_add(1);
        }
    }

    fn insert_sanitized(&mut self, raw: &str) -> TextEditOutcome {
        let raw_cap = self.max_bytes.saturating_mul(4).max(512);
        let raw_end = clamp_to_char_boundary(raw, raw_cap);
        let (cleaned, stripped_chars) = strip_unsafe_ui_chars_with_count(&raw[..raw_end]);
        let avail = self.max_bytes.saturating_sub(self.buffer.len());
        let end = clamp_to_char_boundary(&cleaned, avail);
        let slice = &cleaned[..end];
        if slice.is_empty() {
            return if stripped_chars > 0 {
                TextEditOutcome::Stripped { stripped_chars }
            } else {
                TextEditOutcome::Ignored
            };
        }
        self.buffer.insert_str(self.cursor_byte, slice);
        self.cursor_byte = self.cursor_byte.saturating_add(slice.len());
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        TextEditOutcome::Updated { stripped_chars }
    }
}

fn clamp_to_char_boundary(s: &str, max_bytes: usize) -> usize {
    if max_bytes >= s.len() {
        return s.len();
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    end
}

/// Compact single/multi/range selection model over `u32` item indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionModel {
    selected: Vec<u32>,
    anchor: Option<u32>,
}

impl SelectionModel {
    /// Creates an empty selection model.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            selected: Vec::new(),
            anchor: None,
        }
    }

    /// Selects exactly one item index.
    pub fn select_single(&mut self, idx: u32) {
        self.selected.clear();
        self.selected.push(idx);
        self.anchor = Some(idx);
    }

    /// Toggles `idx` inside a multi-selection set.
    pub fn toggle(&mut self, idx: u32) {
        if let Some(pos) = self.selected.iter().position(|&v| v == idx) {
            self.selected.remove(pos);
        } else if self.selected.len() < MAX_SELECTED_ITEMS {
            self.selected.push(idx);
            self.selected.sort_unstable();
        }
        self.anchor = Some(idx);
    }

    /// Selects the inclusive range between `anchor` (or `idx`) and `idx`.
    pub fn select_range_to(&mut self, idx: u32) {
        let start = self.anchor.unwrap_or(idx);
        let (lo, hi) = if start <= idx {
            (start, idx)
        } else {
            (idx, start)
        };
        let max_span = (MAX_SELECTED_ITEMS.saturating_sub(1)) as u32;
        let span = hi.saturating_sub(lo).min(max_span);
        let capped_hi = lo.saturating_add(span);
        self.selected.clear();
        self.selected.reserve((span as usize).saturating_add(1));
        for v in lo..=capped_hi {
            self.selected.push(v);
        }
    }

    /// Clears all selected indices.
    pub fn clear(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    /// Reports whether `idx` is selected.
    #[must_use]
    pub fn contains(&self, idx: u32) -> bool {
        self.selected.binary_search(&idx).is_ok()
    }

    /// Returns the number of selected items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.selected.len()
    }

    /// Reports whether zero items are selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    /// Borrows selected item indices in ascending order.
    #[must_use]
    pub fn items(&self) -> &[u32] {
        &self.selected
    }

    /// Returns a half-open range when the selection is a single contiguous span.
    ///
    /// Returns `None` for an empty selection, for a selection with a gap, and for a span
    /// that ends at `u32::MAX`. A half-open `Range<u32>` cannot represent an inclusive end
    /// of `u32::MAX`, so callers read [`Self::items`] for that span.
    #[must_use]
    pub fn contiguous_range(&self) -> Option<Range<u32>> {
        let first = *self.selected.first()?;
        let last = *self.selected.last()?;
        let end = last.checked_add(1)?;
        if u64::from(last - first) + 1 == self.selected.len() as u64 {
            Some(first..end)
        } else {
            None
        }
    }
}

/// Split-pane ratio controller wrapping `pn_layout::split_pane_rects` with `0.05..=0.95` clamping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitRatioKernel {
    ratio_bp: u16,
    preview_ratio_bp: Option<u16>,
    direction: FlexDirection,
    gap_px: u32,
}

impl SplitRatioKernel {
    /// Minimum split ratio in basis points (`5%`).
    pub const MIN_RATIO_BP: u16 = 500;
    /// Maximum split ratio in basis points (`95%`).
    pub const MAX_RATIO_BP: u16 = 9_500;

    /// Creates a split kernel clamped to `0.05..=0.95`.
    #[must_use]
    pub const fn new(direction: FlexDirection, ratio_bp: u16, gap_px: u32) -> Self {
        Self {
            ratio_bp: clamp_ratio_bp(ratio_bp),
            preview_ratio_bp: None,
            direction,
            gap_px,
        }
    }

    /// Returns the committed ratio in basis points.
    #[must_use]
    pub const fn ratio_bp(&self) -> u16 {
        self.ratio_bp
    }

    /// Returns the active ratio (preview while dragging, committed otherwise).
    #[must_use]
    pub const fn effective_ratio_bp(&self) -> u16 {
        match self.preview_ratio_bp {
            Some(p) => p,
            None => self.ratio_bp,
        }
    }

    /// Updates a live drag preview without modifying the committed ratio.
    pub fn set_preview_bp(&mut self, ratio_bp: u16) {
        self.preview_ratio_bp = Some(clamp_ratio_bp(ratio_bp));
    }

    /// Commits the active preview ratio (if any) and returns the committed value.
    pub fn commit_preview(&mut self) -> u16 {
        if let Some(p) = self.preview_ratio_bp.take() {
            self.ratio_bp = p;
        }
        self.ratio_bp
    }

    /// Reverts any uncommitted drag preview (used on `SafetyModal` mount cancel).
    pub fn revert_preview(&mut self) {
        self.preview_ratio_bp = None;
    }

    /// Computes `[first_pane, second_pane]` rects using `pn_layout::split_pane_rects`.
    #[must_use]
    pub fn layout(&self, container: Rect) -> [Rect; 2] {
        let r = f32::from(self.effective_ratio_bp()) / 10_000.0;
        let rects = split_pane_rects(container, self.direction, &[r, 1.0 - r], self.gap_px);
        let first = rects.first().copied().unwrap_or(container);
        let second = rects.get(1).copied().unwrap_or(Rect::new(0, 0, 0, 0));
        [first, second]
    }
}

const fn clamp_ratio_bp(ratio_bp: u16) -> u16 {
    if ratio_bp < SplitRatioKernel::MIN_RATIO_BP {
        SplitRatioKernel::MIN_RATIO_BP
    } else if ratio_bp > SplitRatioKernel::MAX_RATIO_BP {
        SplitRatioKernel::MAX_RATIO_BP
    } else {
        ratio_bp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preedit_enforces_max_bytes_and_clause_cap() {
        let mut edit = TextEditPrimitive::new(5);
        assert_eq!(
            edit.set_preedit("a😀😀", &[], 0),
            TextEditOutcome::PreeditUpdated
        );
        assert_eq!(edit.preedit().map(|p| p.text.as_str()), Some("a😀"));
        assert!(
            edit.preedit()
                .is_some_and(|p| p.clauses.is_empty() && p.cursor_byte == 0)
        );

        let mut zero_cap = TextEditPrimitive::new(0);
        assert_eq!(
            zero_cap.set_preedit("abc", &[], 0),
            TextEditOutcome::PreeditCancelled
        );
        assert!(zero_cap.preedit().is_none());

        let too_many = vec![
            ImeClauseRange {
                start: 0,
                end: 1,
                selected: false,
            };
            MAX_PREEDIT_CLAUSES + 1
        ];
        assert_eq!(
            edit.set_preedit("abc", &too_many, 0),
            TextEditOutcome::Ignored
        );
    }

    #[test]
    fn selection_model_caps_range_and_toggle_without_oom() {
        let mut sel = SelectionModel::new();
        sel.select_single(0);
        sel.select_range_to(u32::MAX);
        assert_eq!(sel.len(), MAX_SELECTED_ITEMS);
        assert_eq!(sel.contiguous_range(), Some(0..MAX_SELECTED_ITEMS as u32));

        // Additional distinct toggle at cap does not grow beyond MAX_SELECTED_ITEMS.
        sel.toggle(MAX_SELECTED_ITEMS as u32);
        assert_eq!(sel.len(), MAX_SELECTED_ITEMS);
        assert!(!sel.contains(MAX_SELECTED_ITEMS as u32));

        // Deselecting an existing item still succeeds at cap.
        sel.toggle(0);
        assert_eq!(sel.len(), MAX_SELECTED_ITEMS - 1);
        assert!(!sel.contains(0));
    }

    #[test]
    fn selection_model_contiguous_range_rejects_unrepresentable_end() {
        let mut sel = SelectionModel::new();
        sel.select_single(5);
        assert_eq!(sel.contiguous_range(), Some(5..6));

        sel.select_single(3);
        sel.select_range_to(7);
        assert_eq!(sel.contiguous_range(), Some(3..8));

        // A half-open `Range<u32>` cannot hold an inclusive end of `u32::MAX`.
        sel.select_single(u32::MAX);
        assert_eq!(sel.len(), 1);
        assert_eq!(sel.items(), &[u32::MAX]);
        assert_eq!(sel.contiguous_range(), None);

        sel.select_single(u32::MAX - 2);
        sel.select_range_to(u32::MAX);
        assert_eq!(sel.len(), 3);
        assert_eq!(sel.contiguous_range(), None);

        // The span one below the limit stays representable.
        sel.select_single(u32::MAX - 1);
        assert_eq!(sel.contiguous_range(), Some(u32::MAX - 1..u32::MAX));
    }

    #[test]
    fn m34_text_edit_bounds_oversized_paste_and_preedit_raw_scan() {
        let mut huge = "\u{200B}".repeat(45_000);
        huge.push_str("tail_after_cap");

        let mut edit = TextEditPrimitive::new(128);
        let _ = edit.paste(&huge);
        assert!(edit.text().len() <= 128);
        assert!(!edit.text().contains("tail_after_cap"));
        assert!(!edit.text().chars().any(pn_core::is_unsafe_ui_char));

        let mut mixed = "ok\u{202E}\u{0600}".to_owned();
        mixed.push_str(&"x".repeat(128 * 1024));
        assert_eq!(
            edit.set_preedit(&mixed, &[], 0),
            TextEditOutcome::PreeditUpdated
        );
        let Some(pre) = edit.preedit() else {
            panic!("expected preedit state");
        };
        assert!(pre.text.len() <= 128);
        assert!(!pre.text.chars().any(pn_core::is_unsafe_ui_char));
    }
}
