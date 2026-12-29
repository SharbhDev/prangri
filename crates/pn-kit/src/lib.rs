//! Zero-dependency safe export facade for Prangri widgets, design tokens, and `PnBackendDriver`.

#![forbid(unsafe_code)]

pub mod driver;
pub mod handles;
pub mod session;

pub use driver::{
    DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities,
    SurfaceDegradationMode, SurfaceKind, WireSurfaceDriver,
};
pub use handles::{
    HandleTable, KitError, KitHandle, MAX_KIT_SURFACES, MAX_KIT_THEMES, MAX_KIT_TIMERS,
    MAX_KIT_WIDGETS,
};
pub use pn_core::glyph::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};
pub use pn_core::morph::FidelityProfile;
pub use pn_core::sanitize::{
    MAX_TAINT_ORIGIN_LABEL_BYTES, UnicodeTextMode, is_unsafe_ui_char, is_unsafe_ui_char_for_mode,
    sanitize_ui_text_for_mode, strip_unsafe_ui_chars, strip_unsafe_ui_chars_with_count,
    validate_taint_origin_label,
};
pub use pn_core::theme::{
    DesignMetrics, DesignSystem, ElevationSpec, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS,
    ThemeContrastDiagnostic, ThemePolarity, ThemeTokens, ThemeTrustTier, ThemeValidationError,
    audit_builtin_themes, composite_srgb_bps,
};
pub use pn_core::theme_lut::{
    APCA_BLK_CLAMP_Q22, APCA_POW_Q16, APCA_TRC_Q24, CBRT_SEED_Q16, CvdKind, SRGB_TO_LIN_Q24,
    THEME_LUT_ROM_BYTES, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
};
pub use pn_core::theme_pack::{
    MAX_THEME_PACK_BYTES, THEME_PACK_HEADER_BYTES, THEME_PACK_MAGIC, THEME_PACK_PAYLOAD_BYTES,
    THEME_PACK_VERSION, ThemePackError, ThemePackHeaderV1, decode_theme_pack_v1,
    encode_theme_pack_v1, parse_theme_pack_header_v1, theme_pack_fnv1a64,
};
pub use pn_core::{
    AriaMirrorBuilder, AriaMirrorNode, AriaMirrorSnapshot, Direction, DisplayOp, KeyModifiers,
    MAX_OVERLAYS, MAX_SAFETY_SUMMARY_BYTES, OverlayClickOutcome, OverlayDispatcher, OverlayEntry,
    OverlayError, OverlayHitTarget, OverlayLayer, OverlayPaintToken, OverlayState, PointerButton,
    Rect, RenderBand, SafetyDecision, SafetyModalMeta, SrxDisplayList, TileId, TileSlot,
    TrustLayer, TrustedModalKind, WidgetEvent, WidgetId, WidgetKey,
    clip_untrusted_rect_against_trusted, rects_intersect,
};
pub use pn_layout::{
    ComputedBox, FlexDirection, Insets, LayoutError, LayoutNodeId, LayoutStyle, LayoutTree,
    SizeSpec, split_pane_rects, split_pane_rects_pair,
};
pub use pn_render::glyph_atlas::{
    CachedGlyphProvider, GLYPH_ATLAS_PAGE_DIM, GlyphAtlas, GlyphAtlasEntry, GlyphAtlasError,
    MAX_GLYPH_ATLAS_BYTES, MAX_GLYPH_ATLAS_ENTRIES, MAX_GLYPH_ATLAS_PAGES,
};
pub use pn_render::{RgbaSurface, Rom8x16Provider};
pub use pn_sbc::{
    ALL_THEMES, ComponentTokens, RiskTier, SbcThemeId, component_tokens, theme_swatches,
};
pub use pn_seam::{IntentQueue, UiIntent};
pub use pn_web::components::{
    NX_COMPONENTS_CSS, NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow, NxFlow,
    NxFlowNode, NxGauge, NxIslandCta, NxPopover, NxStep, NxStepper, NxTone, render_accordion,
    render_bento, render_compare, render_flow, render_gauges, render_island_cta, render_popover,
    render_stepper,
};
pub use pn_web::wire::{
    MAX_STUDIO_CMD_BYTES, WIRE_HEADER_BYTES, WIRE_MAGIC, WIRE_VERSION, WireError, WireHeader,
    encode_wire_v1, validate_wire_v1,
};
pub use pn_widgets::*;
pub use session::{KitSurface, KitWidgetSlot, PnKitHost};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_handle_rejected_after_remove_and_wrap() -> Result<(), KitError> {
        let mut table: HandleTable<u32, 4> = HandleTable::new();
        let h1 = table.insert(42)?;
        assert_eq!(table.get(h1), Some(&42));
        assert_eq!(table.remove(h1)?, 42);
        assert_eq!(table.get(h1), None);
        assert_eq!(table.remove(h1), Err(KitError::StaleHandle));

        // Zero generation handle is always invalid.
        assert_eq!(table.get(KitHandle::new(0, 0)), None);

        let h2 = table.insert(99)?;
        assert_eq!(h2.index, h1.index);
        assert_ne!(h2.generation, h1.generation);
        assert_eq!(table.get(h1), None);
        assert_eq!(table.get(h2), Some(&99));
        Ok(())
    }

    #[test]
    fn handle_table_enforces_hard_caps() -> Result<(), KitError> {
        let mut table: HandleTable<u8, 2> = HandleTable::new();
        let _ = table.insert(1)?;
        let _ = table.insert(2)?;
        assert_eq!(table.len(), 2);
        assert_eq!(table.insert(3), Err(KitError::CapacityExceeded { max: 2 }));
        Ok(())
    }

    #[test]
    fn kit_exports_all_78_catalog_entries() {
        assert_eq!(WIDGET_CATALOG.len(), 78);
        let mut seen = std::collections::BTreeSet::new();
        for spec in WIDGET_CATALOG {
            assert!(seen.insert(spec.id), "duplicate catalog id {}", spec.id);
        }
        assert_eq!(seen.len(), 78);
    }
}
