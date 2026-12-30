//! macOS NSTextInputClient leaf.

use super::*;

/// UTF-16 character range mirroring AppKit's `NSRange` for `NSTextInputClient`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NsRange {
    pub location: usize,
    pub length: usize,
}

impl NsRange {
    /// Returns the exclusive UTF-16 end offset, or `None` on overflow.
    #[must_use]
    pub const fn end(&self) -> Option<usize> {
        self.location.checked_add(self.length)
    }
}

/// Typed event dispatched into [`MacOsTextInputClient::apply_event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacOsTextInputEvent {
    SetMarkedText {
        text: String,
        selected_range: NsRange,
    },
    InsertText {
        text: String,
    },
    UnmarkText,
    SetImeEnabled(bool),
}

/// Safe Rust macOS `NSTextInputClient` state machine mirroring `probes/os-leaf/macos_spike.m`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsTextInputClient {
    pub(super) ime_enabled: bool,
    pub(super) committed: String,
    pub(super) marked: String,
    pub(super) marked_range: Option<NsRange>,
    pub(super) selected_range: NsRange,
    pub(super) buffer_rev: u64,
}

impl MacOsTextInputClient {
    /// Creates a new macOS text input client with the given IME enable state.
    #[must_use]
    pub const fn new(ime_enabled: bool) -> Self {
        Self {
            ime_enabled,
            committed: String::new(),
            marked: String::new(),
            marked_range: None,
            selected_range: NsRange {
                location: 0,
                length: 0,
            },
            buffer_rev: 0,
        }
    }

    /// Reports whether active uncommitted marked (`preedit`) text is present.
    #[must_use]
    pub const fn has_marked_text(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Returns the active marked range inside UTF-16 coordinates, if any.
    #[must_use]
    pub const fn marked_range(&self) -> Option<NsRange> {
        self.marked_range
    }

    /// Returns the active UTF-16 selection range.
    #[must_use]
    pub const fn selected_range(&self) -> NsRange {
        self.selected_range
    }

    /// Enables or disables IME composition, clearing active marked text when disabled.
    pub fn set_ime_enabled(&mut self, enabled: bool) {
        self.ime_enabled = enabled;
        if !enabled {
            self.marked.clear();
            self.marked_range = None;
        }
    }

    /// Stages marked (`preedit`) text with fail-closed UTF-16 surrogate validation.
    ///
    /// Never increments `buffer_rev`; rejects invalid ranges without mutating active state.
    pub fn set_marked_text(
        &mut self,
        text: impl Into<String>,
        selected_range: NsRange,
    ) -> Result<(), OsLeafError> {
        if !self.ime_enabled {
            self.marked.clear();
            self.marked_range = None;
            return Ok(());
        }
        let text = text.into();
        if text.len() > MAX_WIRE_STRING_BYTES {
            return Err(OsLeafError::StringTooLong(text.len()));
        }
        let utf16_len = text.encode_utf16().count();
        if selected_range.location > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: selected_range.location,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(&text, selected_range.location).is_none() {
            return Err(OsLeafError::SplitSurrogate(selected_range.location));
        }
        let Some(end) = selected_range.end() else {
            return Err(OsLeafError::OutOfBounds {
                offset: usize::MAX,
                len: utf16_len,
            });
        };
        if end > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: end,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(&text, end).is_none() {
            return Err(OsLeafError::SplitSurrogate(end));
        }
        self.marked = text;
        self.marked_range = if utf16_len == 0 {
            None
        } else {
            Some(NsRange {
                location: self.committed.encode_utf16().count(),
                length: utf16_len,
            })
        };
        self.selected_range = selected_range;
        Ok(())
    }

    /// Clears active marked text without mutating `committed` or `buffer_rev`.
    pub fn unmark_text(&mut self) {
        self.marked.clear();
        self.marked_range = None;
    }

    /// Commits text into the document buffer and increments `buffer_rev` once.
    pub fn insert_text(&mut self, text: impl Into<String>) -> bool {
        if !self.ime_enabled {
            self.marked.clear();
            self.marked_range = None;
            return false;
        }
        let s = text.into();
        self.committed.push_str(&s);
        self.marked.clear();
        self.marked_range = None;
        self.selected_range = NsRange {
            location: self.committed.encode_utf16().count(),
            length: 0,
        };
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        true
    }

    /// Computes `NSTextInputClient::firstRectForCharacterRange` with surrogate guarding.
    #[must_use]
    pub fn first_rect_for_character_range(
        &self,
        range: NsRange,
        cell_w: i32,
        cell_h: i32,
    ) -> OsCaretRect {
        nstext_first_rect(
            &self.committed,
            range.location,
            range.length,
            cell_w,
            cell_h,
        )
    }

    /// Returns the committed substring for a validated UTF-16 range, or `None` fail-closed.
    #[must_use]
    pub fn attributed_substring_for_proposed_range(&self, range: NsRange) -> Option<&str> {
        let end = range.end()?;
        let b0 = utf16_to_utf8_offset(&self.committed, range.location)?;
        let b1 = utf16_to_utf8_offset(&self.committed, end)?;
        self.committed.get(b0..b1)
    }

    /// Dispatches one typed macOS text input event; returns `Ok(true)` only on commit.
    pub fn apply_event(&mut self, ev: &MacOsTextInputEvent) -> Result<bool, OsLeafError> {
        match ev {
            MacOsTextInputEvent::SetMarkedText {
                text,
                selected_range,
            } => {
                self.set_marked_text(text.clone(), *selected_range)?;
                Ok(false)
            }
            MacOsTextInputEvent::InsertText { text } => Ok(self.insert_text(text.clone())),
            MacOsTextInputEvent::UnmarkText => {
                self.unmark_text();
                Ok(false)
            }
            MacOsTextInputEvent::SetImeEnabled(enabled) => {
                self.set_ime_enabled(*enabled);
                Ok(false)
            }
        }
    }
}

impl OsImeLeaf for MacOsTextInputClient {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_ime_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.ime_enabled
    }

    fn preedit(&self) -> &str {
        &self.marked
    }

    fn committed(&self) -> &str {
        &self.committed
    }

    fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        let text = if !self.marked.is_empty() {
            self.marked.as_str()
        } else {
            self.committed.as_str()
        };
        let end_utf16 = text.encode_utf16().count();
        nstext_first_rect(text, end_utf16, 0, cell_w, cell_h)
    }
}
