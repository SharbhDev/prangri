//! Windows TSF composition leaf.

use super::*;

/// Windows `IMM`/`TSF` UTF-16 composition bridge enforcing `ADR-0006` surrogate and Vim invariants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsTsfComposition {
    pub(super) ime_enabled: bool,
    pub(super) composing: bool,
    pub(super) preedit: String,
    pub(super) committed: String,
    pub(super) caret_utf16: usize,
    pub(super) buffer_rev: u64,
}

impl WindowsTsfComposition {
    /// Creates a new Windows TSF composition state machine.
    #[must_use]
    pub const fn new(ime_enabled: bool) -> Self {
        Self {
            ime_enabled,
            composing: false,
            preedit: String::new(),
            committed: String::new(),
            caret_utf16: 0,
            buffer_rev: 0,
        }
    }

    #[must_use]
    pub const fn ime_enabled(&self) -> bool {
        self.ime_enabled
    }

    #[must_use]
    pub const fn is_composing(&self) -> bool {
        self.composing
    }

    #[must_use]
    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    #[must_use]
    pub fn committed(&self) -> &str {
        &self.committed
    }

    #[must_use]
    pub const fn caret_utf16(&self) -> usize {
        self.caret_utf16
    }

    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Toggles IME mode (disabling in Vim Normal mode drops active composition without commit).
    pub fn set_ime_enabled(&mut self, enabled: bool) {
        self.ime_enabled = enabled;
        if !enabled {
            self.cancel_composition();
        }
    }

    /// Starts a composition session only when IME is enabled.
    pub fn start_composition(&mut self) -> bool {
        if !self.ime_enabled {
            return false;
        }
        self.composing = true;
        self.preedit.clear();
        self.caret_utf16 = 0;
        true
    }

    /// Updates composition from UTF-16 code units, rejecting unpaired/split surrogates.
    pub fn update_composition_utf16(
        &mut self,
        units: &[u16],
        caret_utf16: usize,
    ) -> Result<(), OsLeafError> {
        if !self.ime_enabled {
            return Err(OsLeafError::OutOfBounds {
                offset: caret_utf16,
                len: 0,
            });
        }
        if units.len() > MAX_WIRE_STRING_BYTES {
            return Err(OsLeafError::StringTooLong(units.len()));
        }
        let decoded = String::from_utf16(units).map_err(|_| OsLeafError::InvalidUtf8)?;
        if caret_utf16 > units.len() {
            return Err(OsLeafError::OutOfBounds {
                offset: caret_utf16,
                len: units.len(),
            });
        }
        if utf16_to_utf8_offset(&decoded, caret_utf16).is_none() {
            return Err(OsLeafError::SplitSurrogate(caret_utf16));
        }
        self.composing = true;
        self.preedit = decoded;
        self.caret_utf16 = caret_utf16;
        Ok(())
    }

    /// Commits active preedit text, advancing `buffer_rev` once.
    pub fn commit_composition(&mut self) -> bool {
        if !self.ime_enabled || !self.composing {
            return false;
        }
        self.committed.push_str(&self.preedit);
        self.preedit.clear();
        self.composing = false;
        self.caret_utf16 = self.committed.encode_utf16().count();
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        true
    }

    /// Drops active composition without mutating `committed` or `buffer_rev`.
    pub fn cancel_composition(&mut self) {
        self.preedit.clear();
        self.composing = false;
        self.caret_utf16 = self.committed.encode_utf16().count();
    }

    /// Returns the integer caret rectangle for the active composition or committed buffer.
    #[must_use]
    pub fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        let text = if self.composing {
            self.preedit.as_str()
        } else {
            self.committed.as_str()
        };
        nstext_first_rect(text, self.caret_utf16, 0, cell_w, cell_h)
    }

    /// Applies one typed Windows `TSF` event; returns `Ok(true)` only on commit.
    pub fn apply_event(&mut self, ev: &WindowsTsfEvent) -> Result<bool, OsLeafError> {
        match ev {
            WindowsTsfEvent::StartComposition => {
                let _ = self.start_composition();
                Ok(false)
            }
            WindowsTsfEvent::UpdateCompositionUtf16 { units, caret_utf16 } => {
                self.update_composition_utf16(units, *caret_utf16)?;
                Ok(false)
            }
            WindowsTsfEvent::CommitComposition => Ok(self.commit_composition()),
            WindowsTsfEvent::CancelComposition => {
                self.cancel_composition();
                Ok(false)
            }
            WindowsTsfEvent::SetImeEnabled(enabled) => {
                self.set_ime_enabled(*enabled);
                Ok(false)
            }
        }
    }
}

/// Typed event dispatched into [`WindowsTsfComposition::apply_event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowsTsfEvent {
    StartComposition,
    UpdateCompositionUtf16 { units: Vec<u16>, caret_utf16: usize },
    CommitComposition,
    CancelComposition,
    SetImeEnabled(bool),
}

impl OsImeLeaf for WindowsTsfComposition {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_ime_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.ime_enabled()
    }

    fn preedit(&self) -> &str {
        self.preedit()
    }

    fn committed(&self) -> &str {
        self.committed()
    }

    fn buffer_rev(&self) -> u64 {
        self.buffer_rev()
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        self.caret_rect(cell_w, cell_h)
    }
}
