//! Opt-in zero-`zbus` native OS font providers (`--features native-fonts`, `ADR-0015`).
//!
//! Each backend routes `R8` coverage requests through [`OsLeafBridgeV1::rasterize_glyph`]
//! guarded by `LEAF_GLYPH` in [`FfiFaultRing`], and falls back fail-closed to
//! [`Rom8x16Provider`] when no host callback is wired, a glyph is unsupported, or the
//! circuit breaker trips open.

#![deny(unsafe_code)]

use pn_core::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};
use pn_render::Rom8x16Provider;

use crate::fault_ring::{FfiFaultRing, LEAF_GLYPH};
use crate::host_abi::OsLeafBridgeV1;

pub mod coretext;
pub mod directwrite;
pub mod fontconfig;

pub use coretext::CoreTextGlyphProvider;
pub use directwrite::DirectWriteGlyphProvider;
pub use fontconfig::FontconfigFreeTypeGlyphProvider;

/// Native font rasterizer backend selection (`PN-DEF-006`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeFontBackend {
    CoreText,
    FontconfigFreeType,
    DirectWrite,
    RomFallback,
}

/// Shared host-backed native font adapter with fail-closed [`Rom8x16Provider`] fallback.
#[derive(Clone, Debug)]
pub struct NativeGlyphProvider {
    backend: NativeFontBackend,
    bridge: Option<OsLeafBridgeV1>,
    fallback: Rom8x16Provider,
    clock_ms: u64,
    fallback_hits: u64,
}

impl NativeGlyphProvider {
    /// Creates a provider for `backend` backed by an optional validated [`OsLeafBridgeV1`].
    #[must_use]
    pub const fn new(backend: NativeFontBackend, bridge: Option<OsLeafBridgeV1>) -> Self {
        Self {
            backend,
            bridge,
            fallback: Rom8x16Provider,
            clock_ms: 0,
            fallback_hits: 0,
        }
    }

    /// Creates a provider that always falls back directly to [`Rom8x16Provider`].
    #[must_use]
    pub const fn rom_only() -> Self {
        Self::new(NativeFontBackend::RomFallback, None)
    }

    /// Sets the monotonic timestamp (ms) forwarded to [`FfiFaultRing`] breaker tracking.
    pub fn set_clock_ms(&mut self, now_ms: u64) {
        self.clock_ms = now_ms;
    }

    /// Returns the configured backend identity.
    #[must_use]
    pub const fn backend(&self) -> NativeFontBackend {
        self.backend
    }

    /// Returns how many rasterization calls fell back to [`Rom8x16Provider`].
    #[must_use]
    pub const fn fallback_hits(&self) -> u64 {
        self.fallback_hits
    }

    /// Reports whether the `LEAF_GLYPH` circuit breaker is open.
    #[must_use]
    pub fn is_fallback_latched(&self) -> bool {
        match &self.bridge {
            Some(bridge) => bridge.fault_ring().is_breaker_open(LEAF_GLYPH),
            None => true,
        }
    }

    /// Borrows the underlying [`FfiFaultRing`] when a host bridge is attached.
    #[must_use]
    pub fn fault_ring(&self) -> Option<&FfiFaultRing> {
        self.bridge.as_ref().map(OsLeafBridgeV1::fault_ring)
    }
}

impl GlyphProvider for NativeGlyphProvider {
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError> {
        if key.scale_q8 == 0 {
            return Err(GlyphError::InvalidScale);
        }
        if self.backend != NativeFontBackend::RomFallback
            && let Some(bridge) = self.bridge.as_mut()
            && !bridge.fault_ring().is_breaker_open(LEAF_GLYPH)
        {
            match bridge.rasterize_glyph(
                key.codepoint,
                key.px_size_q4,
                key.scale_q8,
                dst_r8,
                self.clock_ms,
            ) {
                Ok([width, height, bearing_x_bits, bearing_y_bits]) => {
                    let advance_q8 = width.saturating_mul(256);
                    return Ok(GlyphMetrics {
                        width,
                        height,
                        bearing_x: i16::from_ne_bytes(bearing_x_bits.to_ne_bytes()),
                        bearing_y: i16::from_ne_bytes(bearing_y_bits.to_ne_bytes()),
                        advance_q8,
                    });
                }
                Err(_) => {
                    self.fallback_hits = self.fallback_hits.saturating_add(1);
                }
            }
        } else {
            self.fallback_hits = self.fallback_hits.saturating_add(1);
        }
        self.fallback.rasterize_into(key, dst_r8)
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use core::ffi::c_void;
    use core::ptr;

    use super::*;
    use crate::host_abi::{PN_HOST_OK, PnOsLeafVtableV1};

    #[allow(unsafe_code)]
    unsafe extern "C" fn ok_glyph(
        _ctx: *mut c_void,
        _cp: u32,
        _px_q4: u16,
        _scale_q8: u16,
        dst_r8: *mut u8,
        dst_cap: u32,
        out_wh4: *mut u16,
    ) -> u32 {
        if dst_r8.is_null() || out_wh4.is_null() || dst_cap < 4 {
            return 1;
        }
        // SAFETY: `dst_r8` holds >= 4 bytes and `out_wh4` holds 4 `u16` values per test contract.
        unsafe {
            *dst_r8 = 0xFF;
            *dst_r8.add(1) = 0x80;
            *dst_r8.add(2) = 0x40;
            *dst_r8.add(3) = 0x20;
            *out_wh4 = 2;
            *out_wh4.add(1) = 2;
            *out_wh4.add(2) = 0;
            *out_wh4.add(3) = 2;
        }
        PN_HOST_OK
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn failing_glyph(
        _ctx: *mut c_void,
        _cp: u32,
        _px_q4: u16,
        _scale_q8: u16,
        _dst_r8: *mut u8,
        _dst_cap: u32,
        _out_wh4: *mut u16,
    ) -> u32 {
        7
    }

    #[test]
    fn native_font_falls_back_to_rom_without_callback_and_after_trip() {
        let key = GlyphKey {
            codepoint: u32::from(b'A'),
            font_role: 0,
            px_size_q4: 16 * 16,
            scale_q8: 256,
        };
        let mut buf = [0u8; 256];

        // Absent bridge falls back immediately to Rom8x16Provider.
        let mut rom = NativeGlyphProvider::rom_only();
        let Ok(metrics) = rom.rasterize_into(key, &mut buf) else {
            panic!("ROM fallback must succeed for ASCII 'A'");
        };
        assert_eq!(metrics.width, 8);
        assert_eq!(metrics.height, 16);
        assert_eq!(rom.fallback_hits(), 1);

        // Three failing host callbacks inside 5s trip LEAF_GLYPH breaker.
        let mut bad_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        bad_vt.rasterize_glyph = Some(failing_glyph);
        let Ok((bridge, _)) = OsLeafBridgeV1::new(bad_vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let mut provider =
            NativeGlyphProvider::new(NativeFontBackend::FontconfigFreeType, Some(bridge));
        for t in [1_000u64, 2_000, 3_000] {
            provider.set_clock_ms(t);
            let Ok(m) = provider.rasterize_into(key, &mut buf) else {
                panic!("fallback to ROM must succeed on host error");
            };
            assert_eq!(m.width, 8);
            assert_eq!(m.height, 16);
        }
        assert!(provider.is_fallback_latched());
        assert_eq!(provider.fallback_hits(), 3);
    }

    #[test]
    #[allow(unsafe_code)]
    fn native_font_uses_host_callback_when_healthy() {
        let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        vt.rasterize_glyph = Some(ok_glyph);
        let Ok((bridge, _)) = OsLeafBridgeV1::new(vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let mut provider = CoreTextGlyphProvider::new(Some(bridge));
        let key = GlyphKey {
            codepoint: u32::from(b'Z'),
            font_role: 0,
            px_size_q4: 16 * 16,
            scale_q8: 256,
        };
        let mut buf = [0u8; 16];
        let Ok(metrics) = provider.rasterize_into(key, &mut buf) else {
            panic!("healthy host callback must succeed");
        };
        assert_eq!(metrics.width, 2);
        assert_eq!(metrics.height, 2);
        assert_eq!(&buf[..4], &[0xFF, 0x80, 0x40, 0x20]);
        assert_eq!(provider.inner().fallback_hits(), 0);
    }
}
