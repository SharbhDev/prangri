//! Safe facade crate exposing the closed `0.x` Prangri desktop API (`ADR-0016`).
//!
//! Default builds stay headless and `#![forbid(unsafe_code)]`. Enable the optional
//! `window` feature to export [`PnWindow`] backed by `pn-desktop`.

#![forbid(unsafe_code)]

mod button_bar;
#[doc(hidden)]
pub mod driver;
#[doc(hidden)]
pub mod handles;
#[doc(hidden)]
pub mod session;
#[cfg(feature = "window")]
pub mod window;

// Closed `0.x` author API (`design/usability.md`).
pub use button_bar::ButtonBar;
pub use handles::{KitError, KitHandle};
pub use pn_core::theme::{DesignSystem, PRANGRI_DARK, PRANGRI_LIGHT};
pub use pn_core::{
    DisplayOp, KeyModifiers, PointerButton, Rect, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
pub use pn_widgets::{ActionItem, TextField, WidgetAction};
pub use session::{KitSurface, PnKitHost};
#[cfg(feature = "window")]
pub use window::PnWindow;

/// Internal SPI, catalog, theme-pack, glyph-atlas, and six-surface exports for workspace hosts.
#[doc(hidden)]
pub mod internal {
    pub use crate::driver::{
        DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities,
        SurfaceDegradationMode, SurfaceKind, WireSurfaceDriver,
    };
    pub use crate::handles::{
        HandleTable, MAX_KIT_SURFACES, MAX_KIT_THEMES, MAX_KIT_TIMERS, MAX_KIT_WIDGETS,
    };
    pub use crate::session::KitWidgetSlot;
    pub use pn_core::chrome::{
        CHROME_DISMISS_GRACE_MS, CHROME_REVEAL_DWELL_MS, CHROME_ZONE0_DWELL_MS, ChromePolicyInput,
        ChromePolicyOverride, ChromePolicySurface, ChromePosture, ChromeRevealTrigger,
        EphemeralSurfaceMask, ResolvedChromePolicy, Zone0PinReason,
        canonical_minimal_chrome_vectors_yaml, resolve_chrome_policy,
    };
    pub use pn_core::glyph::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};
    pub use pn_core::graphics::{
        BackdropLeaf, BackdropLeafError, CONTENT_OPACITY_HARD_FLOOR_BPS, CONTENT_OPACITY_SNAP_BPS,
        ClampReason, DIRECT_SCANOUT_REFRESH_HZ, EffectiveGraphicsState, GraphicsConfig,
        HdrPolicyMode, OPAQUE_BPS, PresentationRegime, SurfaceBackdropCap,
        resolve_effective_graphics,
    };
    pub use pn_core::morph::FidelityProfile;
    pub use pn_core::sanitize::{
        MAX_TAINT_ORIGIN_LABEL_BYTES, UnicodeTextMode, is_unsafe_ui_char,
        is_unsafe_ui_char_for_mode, sanitize_bounded_ui_text, sanitize_ui_text_for_mode,
        strip_unsafe_ui_chars, strip_unsafe_ui_chars_with_count, validate_taint_origin_label,
    };
    pub use pn_core::sentinel::{
        BootSentinelState, MAX_SENTINEL_BYTES, SENTINEL_SCHEMA_V1, SentinelParseError,
        SentinelStatus, parse_v1,
    };
    pub use pn_core::shader_pack::{
        BLAKE3_HEX_LEN, CANONICAL_SHADER_TARGETS, MAX_BUILTIN_TEXTURE_SAMPLES,
        MAX_COMPILER_VER_BYTES, MAX_ENVELOPE_JSON_BYTES, MAX_ENVELOPE_JSON_DEPTH,
        MAX_LAYER0_TEXTURE_SAMPLES, MAX_LOCAL_BYTES, MAX_LOOP_TRIP, MAX_PAYLOAD_BYTES,
        MAX_SOURCE_BYTES, MAX_SRXSPK01_PACK_BYTES, MAX_TARGET_MODEL_BYTES, MAX_UNIFORM_BYTES,
        MAX_UNIFORM_STR_BYTES, MAX_UNIFORMS, MAX_WEIGHTED_IR_OPS, SHADER_SCHEMA_VER,
        SRXSPK01_MAGIC, SRXSPK01_SCHEMA_VER, ShaderCostReceipt, ShaderPackError,
        ShaderPackManifestView, ShaderPackTargetSlice, ShaderPackUniform, ShaderProfileTier,
        ShaderTargetKind, SrxShaderPackBinary, canonical_target_model, parse_envelope_v1_metadata,
        parse_srxspk01_pack, validate_shader_pack_manifest,
    };
    pub use pn_core::theme::{
        DesignMetrics, ElevationSpec, PRANGRI_METRICS, ThemeContrastDiagnostic, ThemePolarity,
        ThemeTokens, ThemeTrustTier, ThemeValidationError, audit_builtin_themes,
        composite_srgb_bps,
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
        AriaMirrorBuilder, AriaMirrorNode, AriaMirrorSnapshot, Direction, MAX_OVERLAYS,
        MAX_SAFETY_SUMMARY_BYTES, OverlayClickOutcome, OverlayDispatcher, OverlayEntry,
        OverlayError, OverlayHitTarget, OverlayLayer, OverlayPaintToken, OverlayState, RenderBand,
        SafetyDecision, SafetyModalMeta, TileId, TileSlot, TrustLayer, TrustedModalKind,
        clip_untrusted_rect_against_trusted, rects_intersect,
    };
    #[cfg(feature = "window")]
    pub use pn_desktop::gallery::{
        GALLERY_DEFAULT_HEIGHT, GALLERY_DEFAULT_WIDTH, GalleryFrame, GalleryLayout, GalleryPreset,
        ThemeGallery,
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
        render_bento, render_compare, render_flow, render_gauges, render_island_cta,
        render_kit_alert_dialog, render_kit_aspect, render_kit_attachment, render_kit_badge,
        render_kit_bubble, render_kit_card, render_kit_carousel, render_kit_code, render_kit_date,
        render_kit_direction, render_kit_dropdown, render_kit_field, render_kit_hover_card,
        render_kit_input_group, render_kit_item, render_kit_kbd, render_kit_label,
        render_kit_marker, render_kit_menubar, render_kit_message, render_kit_native_select,
        render_kit_nav_menu, render_kit_popover, render_kit_questionnaire, render_kit_scroller,
        render_kit_separator, render_kit_sidebar, render_kit_spinner, render_kit_trace,
        render_kit_type, render_popover, render_stepper,
    };
    pub use pn_web::wire::{
        MAX_STUDIO_CMD_BYTES, WIRE_HEADER_BYTES, WIRE_MAGIC, WIRE_VERSION, WireError, WireHeader,
        encode_wire_v1, validate_wire_v1,
    };
    pub use pn_widgets::*;
}

#[cfg(test)]
mod tests {
    use super::internal::*;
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
    fn kit_exports_all_108_catalog_entries() {
        assert_eq!(WIDGET_CATALOG.len(), 108);
        let mut seen = std::collections::BTreeSet::new();
        for spec in WIDGET_CATALOG {
            assert!(seen.insert(spec.id), "duplicate catalog id {}", spec.id);
        }
        assert_eq!(seen.len(), 108);
    }

    #[test]
    fn window_feature_gate_reports_repair_command_when_disabled() -> Result<(), KitError> {
        let host = PnKitHost::new()?;
        #[cfg(not(feature = "window"))]
        {
            let Err(err) = host.check_window_feature() else {
                panic!("expected WindowFeatureDisabled on headless build");
            };
            assert_eq!(err, KitError::WindowFeatureDisabled);
            let msg = err.to_string();
            assert!(msg.contains("window"), "missing feature name: {msg}");
            assert!(
                msg.contains("cargo add pn-kit --features window"),
                "missing repair command: {msg}"
            );
        }
        #[cfg(feature = "window")]
        {
            assert_eq!(host.check_window_feature(), Ok(()));
        }
        Ok(())
    }

    #[test]
    fn closed_button_bar_wrapper_activates_on_focus_and_pointer_down() {
        let id = WidgetId(41);
        let mut bar = super::ButtonBar::new(id, "Hello", vec![ActionItem::new(1, "Hello")]);
        assert_eq!(bar.widget_id(), id);
        assert_eq!(bar.items().len(), 1);
        assert!(!bar.is_focused());
        assert_eq!(
            bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
            WidgetAction::Redraw
        );
        assert!(bar.is_focused());
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 8,
                y: 8,
                button: PointerButton::Primary,
                now_ms: 10,
            }),
            WidgetAction::Activated {
                widget_id: id,
                item_index: 0,
            }
        );
    }

    #[test]
    fn kit_reexports_canonical_zero_js_website_components_without_inline_styles() {
        assert!(!NX_COMPONENTS_CSS.is_empty());
        assert!(!NX_COMPONENTS_CSS.contains("<script"));

        let badges = [NxBadge {
            label: "Apache-2.0",
            tone: NxTone::Ok,
        }];
        let steps = [
            NxStep {
                label: "Spec",
                eyebrow: "01",
                title: "Design",
                body: "Zero JS",
                code: Some("cargo xtask site check"),
                badges: &badges,
            },
            NxStep {
                label: "Ship",
                eyebrow: "02",
                title: "Deploy",
                body: "Static HTML5",
                code: None,
                badges: &badges,
            },
        ];
        let stepper = render_stepper(&NxStepper {
            id: "s1",
            aria_label: "Steps",
            steps: &steps,
        });
        let rows = [NxCompareRow {
            metric: "RAM",
            baseline_label: "180 MiB",
            baseline_pct: 25,
            native_label: "32 MiB",
            native_pct: 95,
            delta: "-82%",
            tone: NxTone::Ok,
        }];
        let compare = render_compare(&NxCompare {
            id: "c1",
            baseline_name: "Legacy",
            native_name: "Prangri",
            rows: &rows,
            evidence_summary: Some("Proof"),
            evidence_body: Some("78/78 verified"),
        });
        let bento = render_bento(&[
            NxBentoCard {
                span: 6,
                eyebrow: "UI",
                title: "Safe",
                body: "Valid link",
                foot: Some("Docs"),
                href: Some("https://prangri.dev/docs"),
                tone: Some(NxTone::Info),
            },
            NxBentoCard {
                span: 6,
                eyebrow: "XSS",
                title: "Blocked",
                body: "Unsafe link dropped",
                foot: None,
                href: Some("javascript:alert(1)"),
                tone: Some(NxTone::Danger),
            },
        ]);
        let gauges = render_gauges(&[NxGauge {
            value: "0 Hz",
            label: "Idle",
            status: "Dormant",
            pct: 100,
            tone: NxTone::Ok,
            aria_label: "Idle 0 Hz",
        }]);
        let accordion = render_accordion(
            "faq",
            &[NxAccordionItem {
                question: "Zero JS?",
                answer: "Yes.",
                open: true,
            }],
        );
        let popover = render_popover(&NxPopover {
            id: "p1",
            trigger_label: "Inspect",
            title: "Proof",
            body: "Verified",
            code: Some("srx-gui gates"),
            link_href: Some("javascript:alert(1)"),
            link_label: Some("Bad"),
        });
        let flow = render_flow(&NxFlow {
            id: "f1",
            aria_label: "Pipeline",
            nodes: &[NxFlowNode {
                id: "n1",
                eyebrow: "01",
                title: "Build",
                sub: "pn-web",
                tone: NxTone::Accent,
            }],
        });
        let cta = render_island_cta(&NxIslandCta {
            eyebrow: "Launch",
            title: "Prangri UI",
            body: "Canonical website kit",
            primary_href: "javascript:alert(1)",
            primary_label: "Blocked",
            secondary_href: Some("/docs"),
            secondary_label: Some("Docs"),
            badges: &badges,
        });

        for (name, html) in [
            ("stepper", stepper),
            ("compare", compare),
            ("bento", bento),
            ("gauges", gauges),
            ("accordion", accordion),
            ("popover", popover),
            ("flow", flow),
            ("cta", cta),
            ("kit-badge", render_kit_badge("Ready", "ok")),
            ("kit-card", render_kit_card("Card", "Body")),
        ] {
            assert!(!html.is_empty(), "{name} rendered empty HTML");
            assert!(!html.contains("<script"), "{name} emitted <script");
            assert!(!html.contains("style=\""), "{name} emitted inline style=");
            assert!(
                !html.contains("javascript:"),
                "{name} leaked javascript: href"
            );
        }
    }

    #[test]
    fn kit_reexports_minimal_chrome_policy_and_vectors() {
        let resolved = resolve_chrome_policy(ChromePolicyInput {
            surface: ChromePolicySurface::Desktop,
            ..ChromePolicyInput::default()
        });
        assert_eq!(resolved.effective_posture, ChromePosture::Canvas);
        assert!(!canonical_minimal_chrome_vectors_yaml().is_empty());
    }
}
