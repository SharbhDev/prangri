//! Context-scoped [`KeybindingResolver`] and pure-Rust [`GlyphRasterizer`].

use pn_core::{GlyphError, GlyphKey as CoreGlyphKey, GlyphMetrics, GlyphProvider};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, KeyEvent, rasterize_8x16_into};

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
        let scale = key.scale.clamp(1, 4);
        let width = GLYPH_WIDTH.checked_mul(usize::from(scale))?;
        let height = GLYPH_HEIGHT.checked_mul(usize::from(scale))?;
        let mut coverage = vec![0u8; width.checked_mul(height)?];
        let (rw, rh) = rasterize_8x16_into(key.ch, scale, &mut coverage)?;
        Some(RasterizedGlyph {
            width: rw,
            height: rh,
            coverage,
        })
    }
}

impl GlyphProvider for Builtin8x16Rasterizer {
    fn rasterize_into(
        &mut self,
        key: CoreGlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError> {
        if key.scale_q8 == 0 {
            return Err(GlyphError::InvalidScale);
        }
        let scale = ((u32::from(key.scale_q8).saturating_add(128)) / 256).clamp(1, 4) as u8;
        let ch = char::from_u32(key.codepoint).ok_or(GlyphError::UnsupportedCodepoint)?;
        let needed = (GLYPH_WIDTH * usize::from(scale)) * (GLYPH_HEIGHT * usize::from(scale));
        if dst_r8.len() < needed {
            return Err(GlyphError::BufferTooSmall { needed });
        }
        let (width, height) =
            rasterize_8x16_into(ch, scale, dst_r8).ok_or(GlyphError::InvalidScale)?;
        Ok(GlyphMetrics {
            width,
            height,
            bearing_x: 0,
            bearing_y: i16::try_from(height).unwrap_or(i16::MAX),
            advance_q8: width.saturating_mul(256),
        })
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(*self)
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

    #[test]
    fn legacy_glyph_key_adapter_matches_rom_8x16() {
        let mut legacy = Builtin8x16Rasterizer;
        let mut scratch = [0xAAu8; 16 * 32];
        for (ch, scale) in [('A', 1u8), ('─', 1u8), ('!', 2u8)] {
            let Some(old) = legacy.rasterize(GlyphKey { ch, scale }) else {
                panic!("legacy rasterize failed");
            };
            let core_key = CoreGlyphKey {
                codepoint: u32::from(ch),
                font_role: 0,
                px_size_q4: 16 * 16,
                scale_q8: u16::from(scale) * 256,
            };
            let Ok(metrics) = legacy.rasterize_into(core_key, &mut scratch) else {
                panic!("provider rasterize_into failed");
            };
            assert_eq!(old.width, metrics.width);
            assert_eq!(old.height, metrics.height);
            assert_eq!(old.coverage.as_slice(), &scratch[..old.coverage.len()]);
        }
    }
}
