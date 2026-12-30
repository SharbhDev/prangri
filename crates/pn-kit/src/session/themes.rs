//! Theme registration, lookup, and application on [`PnKitHost`].

use pn_core::theme::DesignSystem;
use pn_core::theme_pack::decode_theme_pack_v1;

use super::{KitSurface, PnKitHost};
use crate::handles::{KitError, KitHandle};

impl PnKitHost {
    /// Returns the built-in dark theme handle.
    #[must_use]
    pub const fn dark_theme(&self) -> KitHandle<DesignSystem> {
        self.dark_theme
    }

    /// Returns the built-in light theme handle.
    #[must_use]
    pub const fn light_theme(&self) -> KitHandle<DesignSystem> {
        self.light_theme
    }

    /// Decodes an external `ThemePackV1` (`PNT1`) as `ThemeTrustTier::Untrusted` and registers it.
    pub fn register_theme_pack(
        &mut self,
        bytes: &[u8],
    ) -> Result<KitHandle<DesignSystem>, KitError> {
        let ds = decode_theme_pack_v1(bytes).map_err(KitError::ThemePackInvalid)?;
        self.themes.insert(ds)
    }

    /// Resolves a live theme handle immutably.
    pub fn theme(&self, handle: KitHandle<DesignSystem>) -> Result<&DesignSystem, KitError> {
        self.themes.get(handle).ok_or(KitError::StaleHandle)
    }

    /// Applies a registered theme handle to a live surface handle.
    pub fn apply_theme(
        &mut self,
        surface: KitHandle<KitSurface>,
        theme: KitHandle<DesignSystem>,
    ) -> Result<(), KitError> {
        let ds = *self.themes.get(theme).ok_or(KitError::StaleHandle)?;
        let target = self
            .surfaces
            .get_mut(surface)
            .ok_or(KitError::StaleHandle)?;
        target.set_theme(&ds)
    }

    /// Unregisters an external theme handle while protecting built-in dark and light themes.
    pub fn unregister_theme(
        &mut self,
        handle: KitHandle<DesignSystem>,
    ) -> Result<DesignSystem, KitError> {
        if handle == self.dark_theme || handle == self.light_theme {
            return Err(KitError::ProtectedBuiltin);
        }
        self.themes.remove(handle)
    }

    /// Returns the number of live registered theme handles (including built-in dark and light).
    #[must_use]
    pub const fn live_theme_count(&self) -> usize {
        self.themes.len()
    }
}
