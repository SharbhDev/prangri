//! Mobile and tablet `OsSurfaceLeafV1` adapter (`iOS UIKit`, `iPadOS UIKit`,
//! `Android SurfaceView`, `ADR-0015`).

#![deny(unsafe_code)]

use pn_core::{GlyphProvider, Rect, RenderBackend, SrxDisplayList};
use pn_render::{FramePacer, PacingMode, RgbaSurface, SoftwareCompositor};

use crate::fault_ring::LEAF_PRESENT;
use crate::host_abi::{OsLeafBridgeV1, PnSurfaceDescriptorV1, PnSurfaceKind};
use crate::surfaces::{
    SurfaceAdapterError, SurfaceFrameResult, SurfaceLeafAdapter, clamp_safe_insets,
};

/// Native mobile/tablet host platform variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobilePlatformKind {
    IosUiKit,
    IpadOsUiKit,
    AndroidSurfaceView,
}

/// Mobile / tablet surface adapter extending `SoftwareCompositor` and `FramePacer`.
#[derive(Debug)]
pub struct MobileSurfaceAdapter {
    platform: MobilePlatformKind,
    descriptor: PnSurfaceDescriptorV1,
    compositor: SoftwareCompositor,
    pacer: FramePacer,
    bridge: Option<OsLeafBridgeV1>,
    ime_rect_xywh: [i32; 4],
    utf16_cursor: u32,
}

impl MobileSurfaceAdapter {
    /// Creates a mobile or tablet adapter with safe-area inset clamping and `0 B` tile budget.
    pub fn new(
        platform: MobilePlatformKind,
        mut descriptor: PnSurfaceDescriptorV1,
        clear_argb: u32,
        bridge: Option<OsLeafBridgeV1>,
    ) -> Result<Self, SurfaceAdapterError> {
        let kind = descriptor
            .surface_kind()
            .ok_or(SurfaceAdapterError::InvalidSurfaceKind)?;
        if !matches!(kind, PnSurfaceKind::Mobile | PnSurfaceKind::Tablet) {
            return Err(SurfaceAdapterError::InvalidSurfaceKind);
        }
        if descriptor.width_px == 0 || descriptor.height_px == 0 {
            return Err(SurfaceAdapterError::InvalidDimensions);
        }
        let clamped = clamp_safe_insets(
            descriptor.width_px,
            descriptor.height_px,
            [
                descriptor.inset_top_px,
                descriptor.inset_right_px,
                descriptor.inset_bottom_px,
                descriptor.inset_left_px,
            ],
        );
        descriptor.inset_top_px = clamped[0];
        descriptor.inset_right_px = clamped[1];
        descriptor.inset_bottom_px = clamped[2];
        descriptor.inset_left_px = clamped[3];
        let compositor = SoftwareCompositor::new_with_tile_budget(
            descriptor.width_px,
            descriptor.height_px,
            clear_argb,
            0,
            0,
            true,
        )
        .map_err(SurfaceAdapterError::Render)?;
        Ok(Self {
            platform,
            descriptor,
            compositor,
            pacer: FramePacer::new(PacingMode::Dormant0Hz),
            bridge,
            ime_rect_xywh: [0; 4],
            utf16_cursor: 0,
        })
    }

    /// Returns the mobile platform kind.
    #[must_use]
    pub const fn platform(&self) -> MobilePlatformKind {
        self.platform
    }

    /// Updates safe-area insets from `UIKit` safeAreaInsets or Android `WindowInsets`.
    pub fn update_safe_insets(&mut self, raw: [u16; 4]) {
        let clamped = clamp_safe_insets(self.descriptor.width_px, self.descriptor.height_px, raw);
        self.descriptor.inset_top_px = clamped[0];
        self.descriptor.inset_right_px = clamped[1];
        self.descriptor.inset_bottom_px = clamped[2];
        self.descriptor.inset_left_px = clamped[3];
    }

    /// Syncs UTF-16 IME cursor offset clamped to `utf8_text`'s UTF-16 length without splitting
    /// surrogate pairs (`VER-SURF-36`).
    pub fn sync_ime_utf16_cursor(&mut self, utf8_text: &str, requested_utf16: u32) -> u32 {
        let target = requested_utf16 as usize;
        let mut pos = 0usize;
        for ch in utf8_text.chars() {
            let next = pos.saturating_add(ch.len_utf16());
            if next > target {
                break;
            }
            pos = next;
        }
        let clamped = u32::try_from(pos).unwrap_or(u32::MAX);
        self.utf16_cursor = clamped;
        clamped
    }

    /// Queries IME rect from the attached host bridge when available.
    pub fn refresh_ime_rect(&mut self, now_ms: u64) -> [i32; 4] {
        if let Some(bridge) = self.bridge.as_mut()
            && let Ok(rect) = bridge.query_ime_rect(now_ms)
        {
            self.ime_rect_xywh = rect;
        }
        self.ime_rect_xywh
    }

    /// Returns the last known IME rect `[x, y, w, h]`.
    #[must_use]
    pub const fn ime_rect_xywh(&self) -> [i32; 4] {
        self.ime_rect_xywh
    }

    /// Returns the validated UTF-16 IME cursor offset.
    #[must_use]
    pub const fn utf16_cursor(&self) -> u32 {
        self.utf16_cursor
    }

    /// Borrows the optional [`OsLeafBridgeV1`].
    #[must_use]
    pub const fn bridge(&self) -> Option<&OsLeafBridgeV1> {
        self.bridge.as_ref()
    }

    /// Replaces the compositor glyph rasterizer provider.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.compositor.set_glyph_provider(provider);
    }

    /// Sets the UTF-8 glyph text buffer used by subsequent compositor frames.
    pub fn set_glyph_buffer_str(&mut self, text: &str) {
        self.compositor.set_glyph_buffer_str(text);
    }

    /// Updates the canvas background color and clears the software surface.
    pub fn set_clear_argb(&mut self, clear_argb: u32) {
        self.compositor.set_clear_argb(clear_argb);
        self.compositor.clear_surface();
    }

    /// Borrows the rendered `RGBA8` software framebuffer.
    #[must_use]
    pub const fn surface(&self) -> &RgbaSurface {
        self.compositor.surface()
    }

    /// Returns the FNV-1a 64-bit digest of the rendered `RGBA8` framebuffer.
    #[must_use]
    pub fn rgba_fnv1a64(&self) -> u64 {
        self.compositor.surface().fnv1a64()
    }
}

impl SurfaceLeafAdapter for MobileSurfaceAdapter {
    fn descriptor(&self) -> PnSurfaceDescriptorV1 {
        self.descriptor
    }

    fn safe_insets_px(&self) -> [u16; 4] {
        [
            self.descriptor.inset_top_px,
            self.descriptor.inset_right_px,
            self.descriptor.inset_bottom_px,
            self.descriptor.inset_left_px,
        ]
    }

    fn present_frame(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        now_ms: u64,
    ) -> Result<SurfaceFrameResult, SurfaceAdapterError> {
        let is_clean = list.is_empty() && damage.is_empty();
        let next_deadline_us = if is_clean {
            self.pacer.set_mode(PacingMode::Dormant0Hz);
            None
        } else {
            self.pacer.set_mode(PacingMode::Interactive120Hz);
            self.pacer
                .next_deadline_us(now_ms.saturating_mul(1_000), true)
        };

        let mut ops_executed = 0usize;
        if !is_clean {
            self.compositor
                .submit_frame(list, damage)
                .map_err(SurfaceAdapterError::Render)?;
            ops_executed = self.compositor.stats().ops_executed;
        }

        let mut fallback_engaged = false;
        if let Some(bridge) = self.bridge.as_mut()
            && !is_clean
        {
            let stride = self
                .descriptor
                .width_px
                .checked_mul(4)
                .ok_or(SurfaceAdapterError::InvalidDimensions)?;
            let expected = (stride as usize)
                .checked_mul(self.descriptor.height_px as usize)
                .ok_or(SurfaceAdapterError::InvalidDimensions)?;
            let bytes = self.compositor.surface().pixels();
            if bytes.len() != expected {
                return Err(SurfaceAdapterError::InvalidDimensions);
            }
            if bridge.fault_ring().is_breaker_open(LEAF_PRESENT)
                || bridge.present_rgba(bytes, stride, now_ms).is_err()
            {
                fallback_engaged = true;
            }
        }

        Ok(SurfaceFrameResult {
            ops_executed,
            next_deadline_us,
            fallback_engaged,
            active_insets_px: self.safe_insets_px(),
        })
    }
}

#[cfg(test)]
mod tests {
    use core::ffi::c_void;
    use core::ptr;

    use super::*;
    use crate::host_abi::PnOsLeafVtableV1;
    use pn_core::{DisplayOp, RenderBand};

    #[allow(unsafe_code)]
    unsafe extern "C" fn fail_present(
        _ctx: *mut c_void,
        _rgba: *const u8,
        _len: u32,
        _stride: u32,
    ) -> u32 {
        5
    }

    #[test]
    fn mobile_clamps_insets_syncs_utf16_and_stays_dormant_when_clean() {
        #[cfg(miri)]
        let (w, h, inset_v, inset_h) = (39u32, 84u32, 90u16, 25u16);
        #[cfg(not(miri))]
        let (w, h, inset_v, inset_h) = (390u32, 844u32, 900u16, 250u16);
        let mut desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Mobile, w, h, 512);
        desc.inset_top_px = inset_v;
        desc.inset_bottom_px = inset_v;
        desc.inset_left_px = inset_h;
        desc.inset_right_px = inset_h;
        let Ok(mut adapter) =
            MobileSurfaceAdapter::new(MobilePlatformKind::IosUiKit, desc, 0xFF00_0000, None)
        else {
            panic!("valid mobile descriptor must succeed");
        };
        let [top, right, bottom, left] = adapter.safe_insets_px();
        assert!(u32::from(top) + u32::from(bottom) < h);
        assert!(u32::from(left) + u32::from(right) < w);

        // Surrogate-pair emoji counts as 2 UTF-16 code units; mid-pair offsets snap back.
        for (req, expected) in [(0u32, 0u32), (1, 1), (2, 1), (3, 3), (4, 4), (99, 4)] {
            assert_eq!(adapter.sync_ime_utf16_cursor("a😀b", req), expected);
            assert_eq!(adapter.utf16_cursor(), expected);
        }

        let empty = SrxDisplayList::new();
        let Ok(idle) = adapter.present_frame(&empty, &[], 1_000) else {
            panic!("idle frame must succeed");
        };
        assert_eq!(idle.ops_executed, 0);
        assert_eq!(idle.next_deadline_us, None);
    }

    #[test]
    fn mobile_engages_cpu_fallback_on_present_error() {
        let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Tablet, 64, 64, 512);
        let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
        vt.present_rgba = Some(fail_present);
        let Ok((bridge, _)) = OsLeafBridgeV1::new(vt, 0) else {
            panic!("valid vtable must construct bridge");
        };
        let Ok(mut adapter) = MobileSurfaceAdapter::new(
            MobilePlatformKind::AndroidSurfaceView,
            desc,
            0xFF00_0000,
            Some(bridge),
        ) else {
            panic!("valid tablet descriptor must succeed");
        };

        let mut list = SrxDisplayList::new();
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 16, 16),
                color_argb: 0xFFFF_FFFF,
                radius_px: 0,
                border_argb: 0,
                border_width_px: 0,
            },
        );
        let Ok(res) = adapter.present_frame(&list, &[Rect::new(0, 0, 16, 16)], 1_000) else {
            panic!("present_frame must fail closed to CPU fallback");
        };
        assert!(res.fallback_engaged);
        assert!(res.ops_executed >= 1);
    }
}
