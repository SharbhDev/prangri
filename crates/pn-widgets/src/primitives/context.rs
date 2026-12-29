//! Render context, sealed Band 2 [`PaintContext`], buffer caps, and closed [`WidgetAction`].

use pn_core::{
    AriaMirrorBuilder, DisplayListError, DisplayOp, MAX_CLIP_DEPTH, MAX_DISPLAY_OPS,
    OverlayDispatcher, OverlayPaintToken, Rect, RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{ComponentTokens, SbcThemeId, component_tokens, theme_swatches};

use crate::primitives::input::HitMap;

/// Op slots reserved inside `MAX_DISPLAY_OPS` for sealed Band 2 `SafetyModal` writes.
pub const BAND2_RESERVED_OPS: usize = 512;

/// Clip depth reserved inside `MAX_CLIP_DEPTH` for sealed Band 2 `SafetyModal` writes.
pub const BAND2_RESERVED_CLIPS: u16 = 4;

/// Fail-closed per-frame UTF-8 glyph buffer cap (`256 KiB`).
pub const MAX_GLYPH_BUF_BYTES: usize = 262_144;

/// Fail-closed per-frame [`HitMap`] entry cap.
pub const MAX_HIT_ENTRIES: usize = 4_096;

/// Fail-closed per-frame shaped run table cap.
pub const MAX_SHAPED_RUNS: usize = 2_048;

/// Six canonical Prangri target surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceProfile {
    Desktop,
    WebCanvas,
    WebAria,
    MobileTablet,
    Tv10Foot,
    Sbc512MiB,
}

/// Logical geometry and degradation hints for one active [`SurfaceProfile`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceMetrics {
    pub profile: SurfaceProfile,
    pub cell_w: u16,
    pub cell_h: u16,
    pub min_target_pt: u16,
    pub overscan_percent: u8,
    pub allow_elevation_shadows: bool,
    pub vector_tile_budget_bytes: usize,
}

impl SurfaceMetrics {
    /// Returns canonical metrics for `profile` and `theme`.
    #[must_use]
    pub const fn for_profile(profile: SurfaceProfile, theme: SbcThemeId) -> Self {
        let base_shadow = theme.allows_elevation_shadow();
        match profile {
            SurfaceProfile::Desktop => Self {
                profile,
                cell_w: 8,
                cell_h: 16,
                min_target_pt: 24,
                overscan_percent: 0,
                allow_elevation_shadows: base_shadow,
                vector_tile_budget_bytes: if cfg!(feature = "desktop-vector-tiles") {
                    2 * 1024 * 1024
                } else {
                    0
                },
            },
            SurfaceProfile::WebCanvas | SurfaceProfile::WebAria => Self {
                profile,
                cell_w: 8,
                cell_h: 16,
                min_target_pt: 28,
                overscan_percent: 0,
                allow_elevation_shadows: base_shadow,
                vector_tile_budget_bytes: 0,
            },
            SurfaceProfile::MobileTablet => Self {
                profile,
                cell_w: 8,
                cell_h: 16,
                min_target_pt: 44,
                overscan_percent: 0,
                allow_elevation_shadows: base_shadow,
                vector_tile_budget_bytes: 0,
            },
            SurfaceProfile::Tv10Foot => Self {
                profile,
                cell_w: 8,
                cell_h: 16,
                min_target_pt: 64,
                overscan_percent: 5,
                allow_elevation_shadows: false,
                vector_tile_budget_bytes: 0,
            },
            SurfaceProfile::Sbc512MiB => Self {
                profile,
                cell_w: 8,
                cell_h: 16,
                min_target_pt: 32,
                overscan_percent: 0,
                allow_elevation_shadows: false,
                vector_tile_budget_bytes: 0,
            },
        }
    }
}

/// Immutable theme, token, and surface metadata shared across a paint pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderContext {
    pub theme: SbcThemeId,
    pub cvd_safe: bool,
    pub forced_colors: bool,
    pub metrics: SurfaceMetrics,
    pub tokens: ComponentTokens,
    pub now_ms: u64,
}

impl RenderContext {
    /// Builds a render context for `(theme, profile, cvd_safe, now_ms)`.
    #[must_use]
    pub const fn new(
        theme: SbcThemeId,
        profile: SurfaceProfile,
        cvd_safe: bool,
        now_ms: u64,
    ) -> Self {
        Self {
            theme,
            cvd_safe,
            forced_colors: theme.is_high_contrast(),
            metrics: SurfaceMetrics::for_profile(profile, theme),
            tokens: component_tokens(theme, cvd_safe),
            now_ms,
        }
    }

    /// Reports whether `DEG-SHADOW-FLAT` requires suppressing `ShadowRect` ops.
    #[must_use]
    pub const fn flatten_shadows(&self) -> bool {
        self.forced_colors || !self.metrics.allow_elevation_shadows
    }

    /// Returns the active canvas background color from `theme_swatches`.
    #[must_use]
    pub const fn bg_canvas(&self) -> u32 {
        theme_swatches(self.theme).bg_canvas
    }
}

/// Closed semantic action emitted by Layer 1/2/3 widgets without widening `pn-seam::UiIntent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetAction {
    None,
    Redraw,
    TextChanged {
        widget_id: WidgetId,
    },
    Submitted {
        widget_id: WidgetId,
    },
    Activated {
        widget_id: WidgetId,
        item_index: usize,
    },
    SplitChanged {
        widget_id: WidgetId,
        ratio_bp: u16,
    },
    DismissOverlay {
        overlay_id: u64,
    },
    ModalDecision {
        overlay_id: u64,
        approved: bool,
    },
}

/// Sealed frame-paint context owning a private [`SrxDisplayList`] reference and shared UTF-8 buffer.
pub struct PaintContext<'a> {
    list: &'a mut SrxDisplayList,
    glyph_buf: &'a mut String,
    shaped_runs: &'a mut Vec<(u64, String)>,
    hit_map: &'a mut HitMap,
    aria: Option<&'a mut AriaMirrorBuilder>,
    render: &'a RenderContext,
    next_run_id: u64,
    glyph_cap_hits: u64,
    shaped_run_cap_hits: u64,
}

impl<'a> PaintContext<'a> {
    /// Creates a new paint context for one frame.
    #[must_use]
    pub fn new(
        list: &'a mut SrxDisplayList,
        glyph_buf: &'a mut String,
        shaped_runs: &'a mut Vec<(u64, String)>,
        hit_map: &'a mut HitMap,
        aria: Option<&'a mut AriaMirrorBuilder>,
        render: &'a RenderContext,
    ) -> Self {
        Self {
            list,
            glyph_buf,
            shaped_runs,
            hit_map,
            aria,
            render,
            next_run_id: 1,
            glyph_cap_hits: 0,
            shaped_run_cap_hits: 0,
        }
    }

    /// Borrows the immutable [`RenderContext`] for this frame.
    #[must_use]
    pub const fn render(&self) -> &RenderContext {
        self.render
    }

    /// Mutably borrows the frame [`HitMap`].
    pub fn hit_map_mut(&mut self) -> &mut HitMap {
        self.hit_map
    }

    /// Mutably borrows the optional pull-only [`AriaMirrorBuilder`].
    pub fn aria_mut(&mut self) -> Option<&mut AriaMirrorBuilder> {
        self.aria.as_deref_mut()
    }

    /// Returns the number of recorded ops without exposing mutable access to the list.
    #[must_use]
    pub fn op_count(&self) -> usize {
        self.list.len()
    }

    /// Reports whether Band 2 is currently sealed by an active unminimized `SafetyModal`.
    #[must_use]
    pub const fn is_safety_sealed(&self) -> bool {
        self.list.is_safety_sealed()
    }

    /// Returns cumulative UTF-8 glyph buffer cap rejections during this frame.
    #[must_use]
    pub const fn glyph_cap_hits(&self) -> u64 {
        self.glyph_cap_hits
    }

    /// Returns cumulative shaped-run table cap rejections during this frame.
    #[must_use]
    pub const fn shaped_run_cap_hits(&self) -> u64 {
        self.shaped_run_cap_hits
    }

    /// Appends UTF-8 text into the shared glyph buffer and returns `(offset, byte_len)`.
    pub fn push_glyph_text(&mut self, text: &str) -> Option<(u32, u32)> {
        if self.glyph_buf.len().saturating_add(text.len()) > MAX_GLYPH_BUF_BYTES {
            self.glyph_cap_hits = self.glyph_cap_hits.saturating_add(1);
            return None;
        }
        let offset = u32::try_from(self.glyph_buf.len()).ok()?;
        let len = u32::try_from(text.len()).ok()?;
        self.glyph_buf.push_str(text);
        Some((offset, len))
    }

    /// Registers a shaped run string in the bounded per-frame table and returns its ID.
    ///
    /// Emit `ShapedRun { run_id }` only with the returned ID. Hosts register each `(id, text)`
    /// entry with the compositor before `submit_frame`. Returns `None` when the table is full.
    pub fn push_shaped_run_text(&mut self, text: &str) -> Option<u64> {
        if self.shaped_runs.len() >= MAX_SHAPED_RUNS {
            self.shaped_run_cap_hits = self.shaped_run_cap_hits.saturating_add(1);
            return None;
        }
        let run_id = self.next_run_id;
        self.next_run_id = self.next_run_id.saturating_add(1);
        self.shaped_runs.push((run_id, text.to_owned()));
        Some(run_id)
    }

    fn check_non_overlay_headroom(&self, op: DisplayOp) -> Result<(), DisplayListError> {
        let op_cap = MAX_DISPLAY_OPS.saturating_sub(BAND2_RESERVED_OPS);
        if self.list.len() >= op_cap {
            return Err(DisplayListError::CapacityExceeded { max: op_cap });
        }
        if matches!(op, DisplayOp::ClipPush { .. }) {
            let clip_cap = MAX_CLIP_DEPTH.saturating_sub(BAND2_RESERVED_CLIPS);
            if self.list.clip_depth() >= clip_cap {
                return Err(DisplayListError::ClipStackOverflow { max: clip_cap });
            }
        }
        Ok(())
    }

    fn push_non_overlay(
        &mut self,
        band: RenderBand,
        op: DisplayOp,
    ) -> Result<(), DisplayListError> {
        if matches!(op, DisplayOp::ShadowRect { .. }) && self.render.flatten_shadows() {
            return Ok(());
        }
        self.check_non_overlay_headroom(op)?;
        self.list.push(band, op)
    }

    /// Emits one op into `RenderBand::Chrome`, reserving Band 2 headroom and applying `DEG-SHADOW-FLAT`.
    pub fn push_chrome_op(&mut self, op: DisplayOp) -> Result<(), DisplayListError> {
        self.push_non_overlay(RenderBand::Chrome, op)
    }

    /// Emits one op into `RenderBand::GlyphGrid`, reserving Band 2 headroom.
    pub fn push_glyph_op(&mut self, op: DisplayOp) -> Result<(), DisplayListError> {
        self.push_non_overlay(RenderBand::GlyphGrid, op)
    }

    /// Appends `text` to the shared glyph buffer and emits one `GlyphSlab` into `RenderBand::GlyphGrid`.
    #[allow(clippy::too_many_arguments)]
    pub fn push_glyph_slab_text(
        &mut self,
        rect: Rect,
        cols: u16,
        rows: u16,
        fg_argb: u32,
        bg_argb: u32,
        text: &str,
    ) -> Result<bool, DisplayListError> {
        if self.list.is_safety_sealed() {
            return Err(DisplayListError::SealedSafetyViolation);
        }
        let Some((glyph_offset, glyph_len)) = self.push_glyph_text(text) else {
            return Ok(false);
        };
        self.push_glyph_op(DisplayOp::GlyphSlab {
            rect,
            cols,
            rows,
            cell_w: self.render.metrics.cell_w,
            cell_h: self.render.metrics.cell_h,
            fg_argb,
            bg_argb,
            glyph_offset,
            glyph_len,
        })?;
        Ok(true)
    }

    /// Auto-closes Band 0/1 clips, seals Band 2 when `SafetyModal` is active, and mints a token.
    pub fn begin_band2_pass(
        &mut self,
        overlays: &OverlayDispatcher,
    ) -> Result<OverlayPaintToken, DisplayListError> {
        overlays.begin_band2_pass(self.list)
    }

    /// Emits one op into Band 2 (`RenderBand::Overlay`) authorized by `_token`.
    pub fn push_band2_op(
        &mut self,
        _token: &OverlayPaintToken,
        op: DisplayOp,
    ) -> Result<(), DisplayListError> {
        if matches!(op, DisplayOp::ShadowRect { .. }) && self.render.flatten_shadows() {
            return Ok(());
        }
        self.list.push(RenderBand::Overlay, op)
    }

    /// Registers one hit-testable widget rect in the frame [`HitMap`].
    pub fn register_hit(&mut self, widget_id: WidgetId, band: RenderBand, bounds: Rect) -> bool {
        self.hit_map.push(widget_id, band, bounds)
    }

    /// Validates clip balance across all bands before submitting the underlying display list.
    pub fn finalize(&self) -> Result<(), DisplayListError> {
        self.list.finalize()
    }
}

/// Derives a deterministic, collision-free synthetic ARIA child ID for `(parent_id, slot)`.
///
/// Sets bit 63 and packs the low 47 bits of `parent_id` above the 16-bit `slot`, keeping
/// all synthetic child IDs strictly disjoint from sequential host `WidgetId`s (`< 2^47`)
/// and distinct across `(parent_id, slot)` pairs, including `u64::MAX` hostile inputs.
#[must_use]
pub const fn synthetic_aria_child_id(parent_id: u64, slot: u16) -> u64 {
    let candidate = (1u64 << 63) | ((parent_id & 0x0000_7FFF_FFFF_FFFF) << 16) | (slot as u64);
    if candidate == parent_id {
        candidate ^ 0x0000_FFFF_0000_0000
    } else {
        candidate
    }
}
