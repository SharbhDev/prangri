//! Widget catalog lookup, widget mounting, and the glyph atlas on [`PnKitHost`].

use pn_render::glyph_atlas::GlyphAtlas;
use pn_widgets::{WIDGET_CATALOG, WidgetSpec};

use super::{KitSurface, KitWidgetSlot, PnKitHost};
use crate::handles::{KitError, KitHandle};

impl PnKitHost {
    /// Looks up a canonical [`WidgetSpec`] by its catalog identifier.
    #[must_use]
    pub fn catalog_spec(&self, catalog_id: &str) -> Option<&'static WidgetSpec> {
        WIDGET_CATALOG.iter().find(|spec| spec.id == catalog_id)
    }

    /// Lists all live `(handle, catalog_id)` widget bindings mounted on `surface`.
    pub fn widgets_on_surface(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Vec<(KitHandle<KitWidgetSlot>, &'static str)>, KitError> {
        if self.surfaces.get(surface).is_none() {
            return Err(KitError::StaleHandle);
        }
        Ok(self
            .widgets
            .iter()
            .filter(|(_, slot)| slot.surface == surface)
            .map(|(handle, slot)| (handle, slot.catalog_id))
            .collect())
    }

    /// Mounts a canonical [`WIDGET_CATALOG`] entry onto a live surface handle.
    pub fn mount_catalog_widget(
        &mut self,
        surface: KitHandle<KitSurface>,
        catalog_id: &str,
    ) -> Result<KitHandle<KitWidgetSlot>, KitError> {
        if self.surfaces.get(surface).is_none() {
            return Err(KitError::StaleHandle);
        }
        let Some(spec) = WIDGET_CATALOG.iter().find(|s| s.id == catalog_id) else {
            return Err(KitError::InvalidSurface);
        };
        self.widgets.insert(KitWidgetSlot {
            catalog_id: spec.id,
            surface,
        })
    }

    /// Resolves a live mounted widget handle.
    pub fn widget(&self, handle: KitHandle<KitWidgetSlot>) -> Result<KitWidgetSlot, KitError> {
        self.widgets
            .get(handle)
            .copied()
            .ok_or(KitError::StaleHandle)
    }

    /// Unmounts a live widget handle and bumps its slot generation.
    pub fn unmount_widget(
        &mut self,
        handle: KitHandle<KitWidgetSlot>,
    ) -> Result<KitWidgetSlot, KitError> {
        self.widgets.remove(handle)
    }

    /// Returns the number of live mounted widget handles across all surfaces.
    #[must_use]
    pub const fn live_widget_count(&self) -> usize {
        self.widgets.len()
    }

    /// Returns all canonical [`WIDGET_CATALOG`] entries exported by `pn-kit`.
    #[must_use]
    pub const fn catalog_entries(&self) -> &'static [WidgetSpec] {
        WIDGET_CATALOG
    }

    /// Borrows the lazy `R8` [`GlyphAtlas`].
    #[must_use]
    pub const fn glyph_atlas(&self) -> &GlyphAtlas {
        &self.atlas
    }

    /// Mutably borrows the lazy `R8` [`GlyphAtlas`].
    pub fn glyph_atlas_mut(&mut self) -> &mut GlyphAtlas {
        &mut self.atlas
    }
}
