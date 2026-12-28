//! Linux `Fontconfig` + `FreeType` zero-`zbus` `GlyphProvider` adapter (`ADR-0015`).

#![forbid(unsafe_code)]

use pn_core::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};

use crate::fonts::{NativeFontBackend, NativeGlyphProvider};
use crate::host_abi::OsLeafBridgeV1;

/// `Fontconfig` + `FreeType` host-leaf font provider with fail-closed `Rom8x16Provider` fallback.
#[derive(Clone, Debug)]
pub struct FontconfigFreeTypeGlyphProvider {
    inner: NativeGlyphProvider,
}

impl FontconfigFreeTypeGlyphProvider {
    /// Constructs a `Fontconfig`/`FreeType` provider backed by an optional host bridge.
    #[must_use]
    pub const fn new(bridge: Option<OsLeafBridgeV1>) -> Self {
        Self {
            inner: NativeGlyphProvider::new(NativeFontBackend::FontconfigFreeType, bridge),
        }
    }

    /// Borrows the underlying [`NativeGlyphProvider`].
    #[must_use]
    pub const fn inner(&self) -> &NativeGlyphProvider {
        &self.inner
    }

    /// Mutably borrows the underlying [`NativeGlyphProvider`].
    pub fn inner_mut(&mut self) -> &mut NativeGlyphProvider {
        &mut self.inner
    }
}

impl GlyphProvider for FontconfigFreeTypeGlyphProvider {
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError> {
        self.inner.rasterize_into(key, dst_r8)
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(self.clone())
    }
}
