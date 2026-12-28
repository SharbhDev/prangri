//! Pure-Rust Prangri 3-band software [`pn_core::RenderBackend`] compositor,
//! LRU [`VectorTileCache`], adaptive [`FramePacer`], and [`WebGpuFailoverMachine`].

#![forbid(unsafe_code)]

pub mod cell_backend;
pub mod compositor;
pub mod failover;
pub mod glyph_atlas;
pub mod optical;
pub mod pacer;
pub mod rom_glyph;
pub mod sdf;
pub mod surface;

pub use cell_backend::{
    CellBackendStats, DisplayListCellBackend, MAX_CELL_GLYPH_BUFFER_BYTES,
    MAX_CELL_SHAPED_RUN_BYTES, MAX_CELL_SHAPED_RUNS,
};
pub use compositor::{CompositorStats, SoftwareCompositor};
pub use failover::{MAX_FAILOVER_MS, MAX_REINIT_MS, WebGpuFailoverMachine};
pub use glyph_atlas::{
    CachedGlyphProvider, GLYPH_ATLAS_PAGE_DIM, GlyphAtlas, GlyphAtlasEntry, GlyphAtlasError,
    MAX_GLYPH_ATLAS_BYTES, MAX_GLYPH_ATLAS_ENTRIES, MAX_GLYPH_ATLAS_PAGES,
};
pub use optical::{
    MAX_OPTICAL_SCRATCH_BYTES, MAX_OPTICAL_WGSL_BYTES, OPTICAL_DOWNSAMPLE_WGSL,
    OPTICAL_UPSAMPLE_WGSL, OpticalBlurPipeline, OpticalPassOutcome, OpticalPipelineError,
    OpticalPipelineStats, OpticalScratchTargets, OpticalSkipReason, QuarterResFootprint,
    compute_quarter_res_footprint, validate_optical_wgsl_contract,
};
pub use pacer::{FramePacer, PacingMode};
pub use pn_sbc::{FALLBACK_GLYPH, GLYPH_HEIGHT, GLYPH_WIDTH, glyph_8x16};
pub use rom_glyph::Rom8x16Provider;
pub use surface::{
    CachedTile, MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaAtlas, RgbaSurface, VectorTileCache,
};
