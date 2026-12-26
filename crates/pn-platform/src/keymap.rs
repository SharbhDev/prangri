//! Context-scoped [`KeybindingResolver`] and pure-Rust [`GlyphRasterizer`].

use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, KeyEvent, glyph_8x16};

/// Focus context governing shortcut resolution and Safety Modal isolation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyContext {
    Global,
    Editor,
    Terminal,
    SafetyModal,
}

/// Normalized key combination matched by [`KeybindingResolver`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub key: KeyEvent,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl KeyChord {
    /// Creates an unmodified key chord.
    #[must_use]
    pub const fn plain(key: KeyEvent) -> Self {
        Self {
            key,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        }
    }

    /// Creates a `Ctrl`-modified key chord.
    #[must_use]
    pub const fn ctrl(key: KeyEvent) -> Self {
        Self {
            key,
            ctrl: true,
            alt: false,
            shift: false,
            meta: false,
        }
    }

    /// Creates an `Alt`-modified key chord.
    #[must_use]
    pub const fn alt(key: KeyEvent) -> Self {
        Self {
            key,
            ctrl: false,
            alt: true,
            shift: false,
            meta: false,
        }
    }
}

/// Logical UI actions triggered by key chords.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyAction {
    FocusNext,
    FocusPrev,
    ToggleRail,
    MorphWorkspace,
    OpenCommandPalette,
    DismissOverlay,
    MinimizeSafetyModal,
    ConfirmSafetyModal,
}

/// Hard upper bound on distinct keybindings retained by [`KeybindingResolver`].
pub const MAX_KEYBINDINGS: usize = 512;

/// Deterministic keybinding table that blocks global shortcut leakage inside `SafetyModal`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeybindingResolver {
    bindings: Vec<(KeyContext, KeyChord, KeyAction)>,
}

impl KeybindingResolver {
    /// Creates an empty keybinding resolver.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }

    /// Creates a resolver populated with canonical Sharbh defaults.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut r = Self::new();
        r.bind(
            KeyContext::Global,
            KeyChord::plain(KeyEvent::Tab),
            KeyAction::FocusNext,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::plain(KeyEvent::BackTab),
            KeyAction::FocusPrev,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::ctrl(KeyEvent::Char('b')),
            KeyAction::ToggleRail,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::ctrl(KeyEvent::Char('m')),
            KeyAction::MorphWorkspace,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::ctrl(KeyEvent::Char('p')),
            KeyAction::OpenCommandPalette,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::plain(KeyEvent::Escape),
            KeyAction::DismissOverlay,
        );
        r.bind(
            KeyContext::Global,
            KeyChord::alt(KeyEvent::Char('a')),
            KeyAction::MinimizeSafetyModal,
        );
        r.bind(
            KeyContext::SafetyModal,
            KeyChord::plain(KeyEvent::Enter),
            KeyAction::ConfirmSafetyModal,
        );
        r.bind(
            KeyContext::SafetyModal,
            KeyChord::alt(KeyEvent::Char('a')),
            KeyAction::MinimizeSafetyModal,
        );
        r.bind(
            KeyContext::SafetyModal,
            KeyChord::plain(KeyEvent::Escape),
            KeyAction::DismissOverlay,
        );
        r
    }

    /// Inserts or replaces a binding for `(context, chord)`.
    pub fn bind(&mut self, context: KeyContext, chord: KeyChord, action: KeyAction) {
        if let Some(entry) = self
            .bindings
            .iter_mut()
            .find(|(ctx, ch, _)| *ctx == context && *ch == chord)
        {
            entry.2 = action;
        } else if self.bindings.len() < MAX_KEYBINDINGS {
            self.bindings.push((context, chord, action));
        }
    }

    /// Resolves `chord` inside `context`, isolating `SafetyModal` from `Global` bindings.
    #[must_use]
    pub fn resolve(&self, context: KeyContext, chord: KeyChord) -> Option<KeyAction> {
        if let Some((_, _, action)) = self
            .bindings
            .iter()
            .find(|(ctx, ch, _)| *ctx == context && *ch == chord)
        {
            return Some(*action);
        }
        if context == KeyContext::SafetyModal || context == KeyContext::Global {
            return None;
        }
        self.bindings
            .iter()
            .find(|(ctx, ch, _)| *ctx == KeyContext::Global && *ch == chord)
            .map(|(_, _, action)| *action)
    }
}

/// Lookup key for [`GlyphRasterizer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub ch: char,
    pub scale: u8,
}

/// Alpha coverage mask emitted by [`GlyphRasterizer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RasterizedGlyph {
    pub width: u16,
    pub height: u16,
    pub coverage: Vec<u8>,
}

/// Backend-neutral glyph rasterizer trait from `design/renderer.md`.
pub trait GlyphRasterizer {
    fn rasterize(&mut self, key: GlyphKey) -> Option<RasterizedGlyph>;
}

/// Zero-dependency integer-scaled rasterizer backed by `pn_sbc::glyph_8x16`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Builtin8x16Rasterizer;

impl GlyphRasterizer for Builtin8x16Rasterizer {
    fn rasterize(&mut self, key: GlyphKey) -> Option<RasterizedGlyph> {
        let scale = usize::from(key.scale.clamp(1, 4));
        let width = GLYPH_WIDTH.checked_mul(scale)?;
        let height = GLYPH_HEIGHT.checked_mul(scale)?;
        let mut coverage = vec![0u8; width.checked_mul(height)?];
        let bitmap = glyph_8x16(key.ch);

        for (ry, &bits) in bitmap.iter().enumerate() {
            for rx in 0..GLYPH_WIDTH {
                let alpha = if (bits & (0x80u8 >> rx)) != 0 {
                    0xFFu8
                } else {
                    0x00u8
                };
                if alpha == 0 {
                    continue;
                }
                for sy in 0..scale {
                    let y = ry * scale + sy;
                    for sx in 0..scale {
                        let x = rx * scale + sx;
                        coverage[y * width + x] = alpha;
                    }
                }
            }
        }

        Some(RasterizedGlyph {
            width: u16::try_from(width).ok()?,
            height: u16::try_from(height).ok()?,
            coverage,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keybinding_table_enforces_capacity_while_allowing_updates() {
        let mut resolver = KeybindingResolver::new();
        for idx in 0..MAX_KEYBINDINGS + 32 {
            let ch = char::from_u32(0x0021 + (idx as u32)).unwrap_or('!');
            resolver.bind(
                KeyContext::Editor,
                KeyChord::plain(KeyEvent::Char(ch)),
                KeyAction::FocusNext,
            );
        }
        assert_eq!(resolver.bindings.len(), MAX_KEYBINDINGS);

        // Existing bindings can still be updated at capacity.
        let first = KeyChord::plain(KeyEvent::Char('!'));
        resolver.bind(KeyContext::Editor, first, KeyAction::ToggleRail);
        assert_eq!(
            resolver.resolve(KeyContext::Editor, first),
            Some(KeyAction::ToggleRail)
        );
        assert_eq!(resolver.bindings.len(), MAX_KEYBINDINGS);
    }
}
