//! `10-foot` TV `OsSurfaceLeafV1` adapter (`tvOS`, `Android TV`, `VER-SURF-50`, `ADR-0015`).
//!
//! Enforces a minimum `5%` overscan safe inset, routes D-pad focus through
//! [`NormalizedTileGrid`] Tarjan SCC reachability, and keeps text fields `ReadOnly`.

#![forbid(unsafe_code)]

use pn_core::{
    Direction, GlyphProvider, NormalizedTileGrid, Rect, RenderBackend, SrxDisplayList, TileId,
    TileSlot,
};
use pn_render::{FramePacer, PacingMode, RgbaSurface, SoftwareCompositor};

use crate::fault_ring::LEAF_PRESENT;
use crate::host_abi::{OsLeafBridgeV1, PnSurfaceDescriptorV1, PnSurfaceKind};
use crate::surfaces::{
    SurfaceAdapterError, SurfaceFrameResult, SurfaceLeafAdapter, clamp_safe_insets,
};

/// Native `10-foot` TV host platform variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TvPlatformKind {
    TvOs,
    AndroidTv,
}

/// Computes minimum `5%` overscan safe insets along each edge of `(width_px, height_px)`.
#[must_use]
pub fn tv_min_overscan_insets(width_px: u32, height_px: u32) -> [u16; 4] {
    let horiz = (u64::from(width_px) * 5)
        .div_ceil(100)
        .min(u64::from(u16::MAX)) as u16;
    let vert = (u64::from(height_px) * 5)
        .div_ceil(100)
        .min(u64::from(u16::MAX)) as u16;
    [vert, horiz, vert, horiz]
}

/// `10-foot` TV surface adapter enforcing overscan, Tarjan SCC focus, and `ReadOnly` text posture.
#[derive(Debug)]
pub struct TvSurfaceAdapter {
    platform: TvPlatformKind,
    descriptor: PnSurfaceDescriptorV1,
    compositor: SoftwareCompositor,
    pacer: FramePacer,
    grid: NormalizedTileGrid,
    bridge: Option<OsLeafBridgeV1>,
}

impl TvSurfaceAdapter {
    /// Creates a TV adapter with mandatory `>= 5%` overscan insets and validated tile grid.
    pub fn new(
        platform: TvPlatformKind,
        mut descriptor: PnSurfaceDescriptorV1,
        cols: u8,
        rows: u8,
        tiles: Vec<TileSlot>,
        clear_argb: u32,
        bridge: Option<OsLeafBridgeV1>,
    ) -> Result<Self, SurfaceAdapterError> {
        if descriptor.surface_kind() != Some(PnSurfaceKind::Tv10ft) {
            return Err(SurfaceAdapterError::InvalidSurfaceKind);
        }
        if descriptor.width_px == 0 || descriptor.height_px == 0 {
            return Err(SurfaceAdapterError::InvalidDimensions);
        }
        let min_ov = tv_min_overscan_insets(descriptor.width_px, descriptor.height_px);
        let merged = [
            descriptor.inset_top_px.max(min_ov[0]),
            descriptor.inset_right_px.max(min_ov[1]),
            descriptor.inset_bottom_px.max(min_ov[2]),
            descriptor.inset_left_px.max(min_ov[3]),
        ];
        let clamped = clamp_safe_insets(descriptor.width_px, descriptor.height_px, merged);
        descriptor.inset_top_px = clamped[0];
        descriptor.inset_right_px = clamped[1];
        descriptor.inset_bottom_px = clamped[2];
        descriptor.inset_left_px = clamped[3];

        let grid =
            NormalizedTileGrid::new(cols, rows, tiles).map_err(SurfaceAdapterError::TvGrid)?;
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
            grid,
            bridge,
        })
    }

    /// Returns the TV platform kind.
    #[must_use]
    pub const fn platform(&self) -> TvPlatformKind {
        self.platform
    }

    /// Returns the Tarjan SCC count of the focus grid (`1` means every tile is reachable).
    #[must_use]
    pub fn scc_count(&self) -> usize {
        self.grid.tarjan_scc_count()
    }

    /// Returns the currently focused [`TileId`].
    #[must_use]
    pub const fn focused_tile(&self) -> Option<TileId> {
        self.grid.focused()
    }

    /// Advances D-pad focus along `direction` inside the [`NormalizedTileGrid`].
    pub fn move_focus(&mut self, direction: Direction) -> Option<TileId> {
        self.grid.move_focus(direction)
    }

    /// Rejects text mutation unconditionally because `10-foot` TV surfaces use `ReadOnly` posture.
    pub fn try_edit_text(&mut self, _text: &str) -> Result<(), SurfaceAdapterError> {
        Err(SurfaceAdapterError::ReadOnlyTextInput)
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

impl SurfaceLeafAdapter for TvSurfaceAdapter {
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
            self.pacer.set_mode(PacingMode::TvWallboard2Hz);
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
    use super::*;

    #[test]
    fn tv_enforces_overscan_scc_navigation_readonly_and_0hz_idle() {
        #[cfg(miri)]
        let (w, h, expected_insets) = (64u32, 40u32, [2u16, 4, 2, 4]);
        #[cfg(not(miri))]
        let (w, h, expected_insets) = (1920u32, 1080u32, [54u16, 96, 54, 96]);
        let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Tv10ft, w, h, 256);
        let tiles = vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ];
        let Ok(mut tv) =
            TvSurfaceAdapter::new(TvPlatformKind::TvOs, desc, 2, 1, tiles, 0xFF00_0000, None)
        else {
            panic!("valid TV descriptor and grid must succeed");
        };

        assert_eq!(tv.safe_insets_px(), expected_insets);
        assert_eq!(tv.scc_count(), 1);
        assert_eq!(tv.focused_tile(), Some(1));
        assert_eq!(tv.move_focus(Direction::Right), Some(2));
        assert_eq!(tv.move_focus(Direction::Left), Some(1));
        assert_eq!(
            tv.try_edit_text("x"),
            Err(SurfaceAdapterError::ReadOnlyTextInput)
        );

        let empty = SrxDisplayList::new();
        let Ok(res) = tv.present_frame(&empty, &[], 500) else {
            panic!("idle TV frame must succeed");
        };
        assert_eq!(res.next_deadline_us, None);
        assert_eq!(res.ops_executed, 0);
    }

    #[test]
    fn tv_min_overscan_insets_uses_ceiling_5_percent_and_saturates_at_u16_max() {
        assert_eq!(tv_min_overscan_insets(0, 0), [0; 4]);
        assert_eq!(tv_min_overscan_insets(19, 19), [1; 4]);
        assert_eq!(tv_min_overscan_insets(1366, 768), [39, 69, 39, 69]);
        assert_eq!(tv_min_overscan_insets(1920, 1080), [54, 96, 54, 96]);
        assert_eq!(tv_min_overscan_insets(u32::MAX, u32::MAX), [u16::MAX; 4]);

        #[cfg(miri)]
        let (w, h, expected_insets) = (64u32, 40u32, [2u16, 4, 2, 4]);
        #[cfg(not(miri))]
        let (w, h, expected_insets) = (1366u32, 768u32, [39u16, 69, 39, 69]);
        let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Tv10ft, w, h, 256);
        let tiles = vec![TileSlot {
            id: 1,
            col: 0,
            row: 0,
            col_span: 1,
            row_span: 1,
            stale: false,
        }];
        let Ok(tv) = TvSurfaceAdapter::new(
            TvPlatformKind::AndroidTv,
            desc,
            1,
            1,
            tiles,
            0xFF00_0000,
            None,
        ) else {
            panic!("valid TV descriptor and grid must succeed");
        };
        assert_eq!(tv.safe_insets_px(), expected_insets);
    }
}
