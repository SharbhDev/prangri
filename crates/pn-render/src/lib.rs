//! Pure-Rust Prangri 3-band software [`pn_core::RenderBackend`] compositor,
//! LRU [`VectorTileCache`], adaptive [`FramePacer`], and [`WebGpuFailoverMachine`].

#![forbid(unsafe_code)]

pub mod compositor;
pub mod failover;
pub mod pacer;
pub mod surface;

pub use compositor::{CompositorStats, SoftwareCompositor};
pub use failover::{MAX_FAILOVER_MS, MAX_REINIT_MS, WebGpuFailoverMachine};
pub use pacer::{FramePacer, PacingMode};
pub use pn_sbc::{FALLBACK_GLYPH, GLYPH_HEIGHT, GLYPH_WIDTH, glyph_8x16};
pub use surface::{
    CachedTile, MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaAtlas, RgbaSurface, VectorTileCache,
};
