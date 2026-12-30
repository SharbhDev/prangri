//! Safe single-crate `PnKitHost` session managing handles, themes, atlas, and all six surfaces.

#![forbid(unsafe_code)]

use pn_core::theme::{DesignSystem, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemeTrustTier};
use pn_render::glyph_atlas::{GlyphAtlas, MAX_GLYPH_ATLAS_PAGES};
#[cfg(doc)]
use pn_widgets::WIDGET_CATALOG;

use crate::handles::{
    HandleTable, KitError, KitHandle, MAX_KIT_SURFACES, MAX_KIT_THEMES, MAX_KIT_TIMERS,
    MAX_KIT_WIDGETS,
};

mod surface;
mod surfaces;
#[cfg(test)]
mod tests;
mod themes;
mod timers;
mod widgets;

pub use surface::KitSurface;

/// Mounted widget handle entry linked to a canonical [`WIDGET_CATALOG`] identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitWidgetSlot {
    pub catalog_id: &'static str,
    pub surface: KitHandle<KitSurface>,
}

/// Single-crate host session exporting Prangri widgets, themes, atlas, and six surfaces to Sharbh.
#[derive(Debug)]
pub struct PnKitHost {
    themes: HandleTable<DesignSystem, MAX_KIT_THEMES>,
    surfaces: HandleTable<KitSurface, MAX_KIT_SURFACES>,
    widgets: HandleTable<KitWidgetSlot, MAX_KIT_WIDGETS>,
    timers: HandleTable<u64, MAX_KIT_TIMERS>,
    atlas: GlyphAtlas,
    dark_theme: KitHandle<DesignSystem>,
    light_theme: KitHandle<DesignSystem>,
}

impl PnKitHost {
    /// Creates a new host session preloaded with built-in dark and light Prangri themes.
    ///
    /// Initializes [`GlyphAtlas`] lazily with zero allocated pages (`0 B`) until a desktop native
    /// rasterizer requests glyph storage.
    pub fn new() -> Result<Self, KitError> {
        let mut themes = HandleTable::new();
        let dark =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let light =
            DesignSystem::try_from_tokens(PRANGRI_LIGHT, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let dark_theme = themes.insert(dark)?;
        let light_theme = themes.insert(light)?;
        Ok(Self {
            themes,
            surfaces: HandleTable::new(),
            widgets: HandleTable::new(),
            timers: HandleTable::new(),
            atlas: GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES),
            dark_theme,
            light_theme,
        })
    }
}
