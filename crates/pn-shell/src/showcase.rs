//! Three-tier M4 component catalog showcase runner (`VER-SURF-68-component-catalog-showcase`).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use pn_core::{
    AriaMirrorBuilder, DisplayOp, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
    FidelityProfile, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBackend, RenderBand, SafetyModalMeta, SrxDisplayList, TileSlot, WidgetEvent, WidgetId,
    scrub_k_inv_12,
    theme::{PRANGRI_DARK, PRANGRI_METRICS},
};
use pn_layout::{ByteOffset, FlexDirection};
use pn_render::{DisplayListCellBackend, RgbaSurface, SoftwareCompositor};
use pn_sbc::{
    ALL_THEMES, RiskTier, SbcThemeId, WorkspaceKind, audit_all_component_tokens,
    build_theme_palette,
};
use pn_widgets::{
    AccordionGroup, AccordionSection, ActionItem, ActionList, ActionListOrientation, AlertBanner,
    AmbientUsageBadge, AvatarBadge, BreadcrumbSegment, BreadcrumbTrail, ButtonBar, CalendarDate,
    CalendarGrid, ChartBar, ChipGroup, ChipItem, CodeEditorWidget, ColorSwatch, ColorSwatchPicker,
    Combobox, CommandPaletteWidget, ContextMenu, DataTable, DensityProfile, DialogSheet, DiffLine,
    DiffLineKind, DrawerEdge, DrawerSheet, EmptyStateCard, FidelityControlWidget, FileDropZone,
    HitMap, HotkeyRecorder, KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, KeyBinding,
    KpiStatCard, LogEntry, LogLevel, LogStreamViewer, MarkdownViewer, MenuItem, MetricBarChart,
    NotificationCenter, NotificationEntry, NumericStepper, PaginationBar, PaintContext,
    PaletteItem, PinCodeInput, PlanChecklistWidget, PlanStepItem, PlanStepKind, PresenceStatus,
    ProgressMeter, PropertyEntry, PropertyInspector, RadioGroup, RadioOption, RadioOrientation,
    RangeSlider, RatingControl, RenderContext, SafetyCapsuleCard, SearchFilterBar, SegmentItem,
    SegmentedControl, SelectControl, ShortcutEntry, ShortcutHelpSheet, SkeletonPlaceholder,
    SkeletonVariant, SortOrder, SplitDivider, SplitTabStrip, StatusSegment, StatusToastBar,
    StepperWizard, SurfaceProfile, TabItem, TabPanelContainer, TabPanelPage, TableColumn, TableRow,
    TerminalLine, TerminalLineKind, TerminalPane, TextArea, TextField, ThemeCvdPicker, ThreadCard,
    ThreadCardKind, ThreadTimelineWidget, TileWallboardWidget, TimeInput, TimeValue, ToastItem,
    ToastSeverity, ToggleControl, TooltipPopover, TreeNode, TreeView, UnifiedDiffWidget,
    UsageSnapshot, WIDGET_CATALOG, WizardOrientation, WizardStep, WizardStepStatus,
};

use crate::gates::write_json_escaped;
use crate::workbench::PrangriWorkbench;

/// Canonical compact showcase canvas width in pixels.
pub const SHOWCASE_WIDTH: u32 = 320;
/// Canonical compact showcase canvas height in pixels.
pub const SHOWCASE_HEIGHT: u32 = 180;

/// Rust `const` golden FNV-1a 64-bit hashes for the seven covering-array showcase scenes.
pub const SHOWCASE_GOLDEN_HASHES: &[(&str, u64)] = &[
    ("desktop-core-controls", 0x0aec_25e5_1f89_a6a1),
    ("desktop-ade-widgets", 0x6e6c_884d_f1ed_9931),
    ("desktop-overlays-sealed", 0xb8ae_74f7_777b_7c94),
    ("tv-wallboard-10ft", 0x6487_411a_ee7d_c93f),
    ("sbc-high-contrast-forced", 0xcae4_df4b_24cd_543e),
    ("desktop-m3b-controls", 0xbf1d_86a6_5d28_7f12),
    ("desktop-m3b-batch2", 0x861f_393f_ff94_54b3),
    ("desktop-m3b-batch3", 0xd91e_c75a_ea08_3d11),
    ("desktop-m3b-batch4", 0xddd5_c4ea_55c0_3590),
    ("desktop-m3b-batch5", 0xf09d_c6b1_c350_6a1e),
    ("desktop-m3b-batch6", 0x3292_a1e5_b900_9e05),
    ("desktop-m3b-batch7", 0x3805_1849_e295_e013),
    ("desktop-m3b-batch8", 0x82df_a30e_1cc1_9f13),
    ("desktop-m3b-batch9", 0x9202_69e7_d921_f1cb),
    ("desktop-m3b-batch10", 0xe9bf_77e0_e86b_9151),
    ("desktop-m3b-batch11", 0xd3a5_f352_d437_59f9),
    ("desktop-m3b-batch12", 0x6edb_ba7a_c186_5f59),
];

/// Phase-S1 deterministic design-system showcase surface presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfacePreset {
    Sbc,
    Desktop,
    Web,
}

/// Canonical ordered list of all three Phase-S1 surface showcase presets.
pub const SURFACE_PRESETS: [SurfacePreset; 3] = [
    SurfacePreset::Sbc,
    SurfacePreset::Desktop,
    SurfacePreset::Web,
];

impl SurfacePreset {
    /// Returns the stable preset identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sbc => "sbc",
            Self::Desktop => "desktop",
            Self::Web => "web",
        }
    }

    /// Returns rendered framebuffer `(width, height)` in pixels.
    #[must_use]
    pub const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Sbc => (640, 360),
            Self::Desktop | Self::Web => (1280, 720),
        }
    }

    /// Returns integer display scale factor (`1` for SBC, `2` for Desktop/Web).
    #[must_use]
    pub const fn scale(self) -> u32 {
        match self {
            Self::Sbc => 1,
            Self::Desktop | Self::Web => 2,
        }
    }

    /// Reports whether integer half-pixel SDF anti-aliasing is enabled for this preset.
    #[must_use]
    pub const fn sdf_aa(self) -> bool {
        match self {
            Self::Sbc => false,
            Self::Desktop | Self::Web => true,
        }
    }
}

/// Rust `const` golden FNV-1a 64-bit hashes for the three Phase-S1 surface presets.
pub const SURFACE_PRESET_GOLDEN_HASHES: &[(&str, u64)] = &[
    ("sbc", 0xf21e_26a8_7368_9a47),
    ("desktop", 0x9e37_a13b_9d0f_9744),
    ("web", 0xca48_746d_d088_78c2),
];

/// Outcome and optional binary `P6` PPM payload for one Phase-S1 surface preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfacePresetResult {
    pub preset: &'static str,
    pub width: u32,
    pub height: u32,
    pub fnv1a64: u64,
    pub expected_fnv1a64: u64,
    pub passed: bool,
    pub ppm_bytes: Option<Vec<u8>>,
}

/// Outcome and optional binary `P6` PPM payload for one showcase scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowcaseSceneResult {
    pub id: &'static str,
    pub fnv1a64: u64,
    pub expected_fnv1a64: u64,
    pub hash_matched: bool,
    pub band2_ops: usize,
    pub hit_entries: usize,
    pub aria_nodes: usize,
    pub shadow_ops_after_seal: usize,
    pub passed: bool,
    pub detail: String,
    pub ppm_bytes: Option<Vec<u8>>,
}

/// Aggregate verdict across Tier 1 contrast, Tier 2 behavioral/dormancy, and Tier 3 hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowcaseReport {
    pub tier1_states_checked: usize,
    pub tier1_passed: bool,
    pub tier2_catalog_covered: usize,
    pub tier2_catalog_total: usize,
    pub tier2_dormancy_passed: bool,
    pub tier2_passed: bool,
    pub tier3_passed: bool,
    pub all_passed: bool,
    pub scenes: Vec<ShowcaseSceneResult>,
    pub presets: Vec<SurfacePresetResult>,
}

impl ShowcaseReport {
    /// Serializes the showcase report into compact single-line RFC 8259 JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out =
            String::with_capacity(512 + self.scenes.len() * 160 + self.presets.len() * 96);
        let _ = write!(
            out,
            "{{\"tier1_states_checked\":{},\"tier1_passed\":{},\"tier2_catalog_covered\":{},\"tier2_catalog_total\":{},\"tier2_dormancy_passed\":{},\"tier2_passed\":{},\"tier3_passed\":{},\"all_passed\":{},\"scenes\":[",
            self.tier1_states_checked,
            self.tier1_passed,
            self.tier2_catalog_covered,
            self.tier2_catalog_total,
            self.tier2_dormancy_passed,
            self.tier2_passed,
            self.tier3_passed,
            self.all_passed,
        );
        for (idx, s) in self.scenes.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"id\":\"");
            let _ = write_json_escaped(&mut out, s.id);
            let _ = write!(
                out,
                "\",\"fnv1a64\":\"0x{:016x}\",\"expected_fnv1a64\":\"0x{:016x}\",\"hash_matched\":{},\"band2_ops\":{},\"hit_entries\":{},\"aria_nodes\":{},\"shadow_ops_after_seal\":{},\"passed\":{},\"detail\":\"",
                s.fnv1a64,
                s.expected_fnv1a64,
                s.hash_matched,
                s.band2_ops,
                s.hit_entries,
                s.aria_nodes,
                s.shadow_ops_after_seal,
                s.passed,
            );
            let _ = write_json_escaped(&mut out, &s.detail);
            out.push_str("\"}");
        }
        out.push_str("],\"presets\":[");
        for (idx, p) in self.presets.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"preset\":\"");
            let _ = write_json_escaped(&mut out, p.preset);
            let _ = write!(
                out,
                "\",\"width\":{},\"height\":{},\"fnv1a64\":\"0x{:016x}\",\"passed\":{}}}",
                p.width, p.height, p.fnv1a64, p.passed,
            );
        }
        out.push_str("]}");
        out
    }
}

fn expected_preset_hash(id: &str) -> Option<u64> {
    SURFACE_PRESET_GOLDEN_HASHES
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, hash)| *hash)
}

fn with_alpha_bps(rgb_argb: u32, alpha_bps: u16) -> u32 {
    let alpha = ((u32::from(alpha_bps) * 255 + 5_000) / 10_000).min(255);
    (alpha << 24) | (rgb_argb & 0x00FF_FFFF)
}

/// Renders one deterministic Phase-S1 `PRANGRI_DARK` showcase surface preset.
pub fn render_surface_preset(preset: SurfacePreset) -> Result<RgbaSurface, String> {
    let (w, h) = preset.dimensions();
    let s = preset.scale();
    let si = s as i32;
    let su = s as u16;
    let t = PRANGRI_DARK;
    let m = PRANGRI_METRICS;

    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::with_capacity(256);

    let push_glyph = |list: &mut SrxDisplayList,
                      buf: &mut String,
                      x: i32,
                      y: i32,
                      text: &str,
                      fg: u32,
                      bg: u32|
     -> Result<(), String> {
        let off = buf.len() as u32;
        buf.push_str(text);
        let len = text.len() as u32;
        let chars = text.chars().count() as u16;
        let cell_w = 8u16.saturating_mul(su);
        let cell_h = 16u16.saturating_mul(su);
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    x,
                    y,
                    u32::from(chars) * u32::from(cell_w),
                    u32::from(cell_h),
                ),
                cols: chars,
                rows: 1,
                cell_w,
                cell_h,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: off,
                glyph_len: len,
            },
        )
        .map_err(|e| format!("{}: glyph push failed: {e}", preset.id()))
    };

    // Header chrome bar.
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, w, 40 * s),
            color_argb: t.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 40 * si,
            x1: w as i32,
            y1: 40 * si,
            color_argb: t.border_subtle,
        },
    )
    .map_err(|e| e.to_string())?;

    let header_label = match preset {
        SurfacePreset::Sbc => "PRANGRI · SBC 1x · 0 HZ IDLE",
        SurfacePreset::Desktop => "PRANGRI · DESKTOP 2x · 0 HZ IDLE",
        SurfacePreset::Web => "PRANGRI · WEB 2x · 0 HZ IDLE",
    };
    push_glyph(
        &mut list,
        &mut glyph_buf,
        24 * si,
        12 * si,
        header_label,
        t.fg_primary,
        0,
    )?;

    // Elevated card shadow + bordered card fill.
    let card = Rect::new(32 * si, 64 * si, 576 * s, 260 * s);
    let elev = m.elevation[2];
    let shadow_alpha = ((u32::from(elev.alpha_bps) * 255 + 5_000) / 10_000).min(255);
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(
                card.x,
                card.y + i32::from(elev.offset_y_px) * si,
                card.width,
                card.height,
            ),
            spread_px: elev.spread_px.saturating_mul(su),
            blur_px: elev.blur_px.saturating_mul(su),
            radius_px: m.radius_md_px.saturating_mul(su),
            color_argb: shadow_alpha << 24,
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: card,
            color_argb: t.bg_elevated,
            radius_px: m.radius_md_px.saturating_mul(su),
            border_width_px: m.border_default_px.saturating_mul(su),
            border_argb: t.border_default,
        },
    )
    .map_err(|e| e.to_string())?;

    // Surface accent badge bar differentiates SBC / Desktop / Web deterministically.
    let badge_color = match preset {
        SurfacePreset::Sbc => t.status_warn,
        SurfacePreset::Desktop => t.accent_primary,
        SurfacePreset::Web => t.status_info,
    };
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(56 * si, 86 * si, 140 * s, 24 * s),
            color_argb: badge_color,
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    let badge_label = match preset {
        SurfacePreset::Sbc => "SBC PIXEL",
        SurfacePreset::Desktop => "DESKTOP SDF",
        SurfacePreset::Web => "WEB WIRE",
    };
    push_glyph(
        &mut list,
        &mut glyph_buf,
        68 * si,
        90 * si,
        badge_label,
        t.accent_on_primary,
        0,
    )?;

    push_glyph(
        &mut list,
        &mut glyph_buf,
        56 * si,
        124 * si,
        "DESIGN SYSTEM · TOKENS · SDF AA",
        t.fg_secondary,
        0,
    )?;

    // Translucent hover and active FillRect controls with opaque borders (zero double-blend).
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(56 * si, 158 * si, 248 * s, 44 * s),
            color_argb: with_alpha_bps(t.bg_hover, t.bg_hover_alpha_bps),
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_default_px.saturating_mul(su),
            border_argb: t.border_strong,
        },
    )
    .map_err(|e| e.to_string())?;
    push_glyph(
        &mut list,
        &mut glyph_buf,
        74 * si,
        172 * si,
        "HOVER · 35% ALPHA",
        t.fg_primary,
        0,
    )?;

    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(324 * si, 158 * si, 248 * s, 44 * s),
            color_argb: with_alpha_bps(t.bg_active, t.bg_active_alpha_bps),
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_focus_px.saturating_mul(su),
            border_argb: t.accent_primary,
        },
    )
    .map_err(|e| e.to_string())?;
    push_glyph(
        &mut list,
        &mut glyph_buf,
        342 * si,
        172 * si,
        "ACTIVE · 50% ALPHA",
        t.fg_primary,
        0,
    )?;

    // Rounded ClipPush container with clipped status swatches.
    let clip_rect = Rect::new(56 * si, 224 * si, 516 * s, 68 * s);
    list.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: clip_rect,
            radius_px: m.radius_sm_px.saturating_mul(su),
        },
    )
    .map_err(|e| e.to_string())?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: clip_rect,
            color_argb: t.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|e| e.to_string())?;
    let chips = [
        t.status_pass,
        t.status_warn,
        t.status_info,
        t.accent_primary,
    ];
    for (idx, color) in chips.iter().enumerate() {
        let cx = clip_rect.x + (idx as i32) * 130 * si;
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(cx, clip_rect.y, 126 * s, clip_rect.height),
                color_argb: *color,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .map_err(|e| e.to_string())?;
    }
    list.push(RenderBand::Chrome, DisplayOp::ClipPop)
        .map_err(|e| e.to_string())?;

    // Outer subtle border on clipped strip.
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: clip_rect,
            color_argb: 0,
            radius_px: m.radius_sm_px.saturating_mul(su),
            border_width_px: m.border_hairline_px.saturating_mul(su),
            border_argb: t.border_subtle,
        },
    )
    .map_err(|e| e.to_string())?;

    list.finalize().map_err(|e| e.to_string())?;

    let mut comp =
        SoftwareCompositor::new_with_tile_budget(w, h, t.bg_canvas, 0, 0, preset.sdf_aa())
            .map_err(|e| format!("{}: compositor init failed: {e}", preset.id()))?;
    comp.set_glyph_buffer(glyph_buf);
    comp.submit_frame(&list, &[Rect::new(0, 0, w, h)])
        .map_err(|e| format!("{}: submit_frame failed: {e}", preset.id()))?;
    Ok(comp.surface().clone())
}

/// Runs all three Phase-S1 showcase surface presets and verifies FNV-1a 64-bit golden hashes.
pub fn run_surface_presets(capture_ppm: bool) -> Result<Vec<SurfacePresetResult>, String> {
    let mut results = Vec::with_capacity(SURFACE_PRESETS.len());
    for preset in SURFACE_PRESETS {
        let surf = render_surface_preset(preset)?;
        let (width, height) = preset.dimensions();
        let fnv1a64 = surf.fnv1a64();
        let expected_fnv1a64 = expected_preset_hash(preset.id()).unwrap_or(0);
        let passed = expected_fnv1a64 != 0 && fnv1a64 == expected_fnv1a64;
        let ppm_bytes = if capture_ppm {
            Some(surf.encode_ppm())
        } else {
            None
        };
        results.push(SurfacePresetResult {
            preset: preset.id(),
            width,
            height,
            fnv1a64,
            expected_fnv1a64,
            passed,
            ppm_bytes,
        });
    }
    Ok(results)
}

fn expected_hash_for(id: &str) -> Option<u64> {
    SHOWCASE_GOLDEN_HASHES
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, hash)| *hash)
}

fn verify_two_tick_dormancy() -> bool {
    let Ok(mut wb) = PrangriWorkbench::new(
        SHOWCASE_WIDTH,
        SHOWCASE_HEIGHT,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return false;
    };
    let Ok(first) = wb.step_frame(0) else {
        return false;
    };
    let Ok(idle_one) = wb.step_frame(16_666) else {
        return false;
    };
    let Ok(idle_two) = wb.step_frame(33_333) else {
        return false;
    };
    first.painted
        && !idle_one.painted
        && idle_one.ops_submitted == 0
        && !idle_two.painted
        && idle_two.ops_submitted == 0
        && wb.pacer().next_deadline_us(33_333, false).is_none()
}

fn verify_glyph_buf_utf8(list: &SrxDisplayList, glyph_buf: &str) -> bool {
    for tagged in list.ops() {
        if let DisplayOp::GlyphSlab {
            glyph_offset,
            glyph_len,
            ..
        } = tagged.op
        {
            let start = glyph_offset as usize;
            let Some(end) = start.checked_add(glyph_len as usize) else {
                return false;
            };
            if end > glyph_buf.len()
                || !glyph_buf.is_char_boundary(start)
                || !glyph_buf.is_char_boundary(end)
            {
                return false;
            }
        }
    }
    true
}

struct SceneSpec<'a> {
    id: &'static str,
    expect_zero_band2: bool,
    expect_sealed: bool,
    expect_zero_shadows: bool,
    capture_ppm: bool,
    covered: &'a [&'static str],
}

struct SceneFrame<'a> {
    render: &'a RenderContext,
    list: &'a SrxDisplayList,
    glyph_buf: String,
    hit_map: &'a HitMap,
    aria: AriaMirrorBuilder,
}

fn finish_scene(
    spec: SceneSpec<'_>,
    frame: SceneFrame<'_>,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let SceneSpec {
        id,
        expect_zero_band2,
        expect_sealed,
        expect_zero_shadows,
        capture_ppm,
        covered,
    } = spec;
    let SceneFrame {
        render,
        list,
        glyph_buf,
        hit_map,
        aria,
    } = frame;
    list.finalize()
        .map_err(|err| format!("{id}: display list finalize failed: {err}"))?;
    let utf8_ok = verify_glyph_buf_utf8(list, &glyph_buf);
    let band2_ops = list.band_counts()[RenderBand::Overlay as usize];
    let shadow_ops_after_seal = if expect_sealed {
        list.ops()
            .iter()
            .filter(|t| {
                t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::ShadowRect { .. })
            })
            .count()
    } else {
        0
    };
    let total_shadows = list
        .ops()
        .iter()
        .filter(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        .count();
    let snap = aria.finish();
    let aria_clean = snap.nodes.iter().all(|n| {
        n.label == scrub_k_inv_12(&n.label)
            && n.value_text == scrub_k_inv_12(&n.value_text)
            && n.description == scrub_k_inv_12(&n.description)
    });
    let mut aria_ids = BTreeSet::new();
    let aria_unique_ids = snap.nodes.iter().all(|n| aria_ids.insert(n.id));

    let mut comp = SoftwareCompositor::new(SHOWCASE_WIDTH, SHOWCASE_HEIGHT, render.bg_canvas())
        .map_err(|err| format!("{id}: compositor init failed: {err}"))?;
    comp.set_glyph_buffer(glyph_buf);
    comp.submit_frame(list, &[Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT)])
        .map_err(|err| format!("{id}: submit_frame failed: {err}"))?;
    let fnv1a64 = comp.surface().fnv1a64();
    let expected_fnv1a64 = expected_hash_for(id).unwrap_or(0);
    let hash_matched = expected_fnv1a64 != 0 && fnv1a64 == expected_fnv1a64;

    for widget_id in covered {
        let _ = seen.insert(*widget_id);
    }

    let seal_ok = (!expect_zero_band2 || band2_ops == 0)
        && (!expect_sealed || (list.is_safety_sealed() && snap.safety_modal_active))
        && (!expect_zero_shadows || total_shadows == 0);
    let passed = utf8_ok
        && seal_ok
        && aria_clean
        && aria_unique_ids
        && !hit_map.is_empty()
        && !snap.nodes.is_empty()
        && shadow_ops_after_seal == 0
        && hash_matched;
    let detail = if passed {
        format!(
            "ops={} band2={} hits={} aria={}",
            list.len(),
            band2_ops,
            hit_map.len(),
            snap.nodes.len()
        )
    } else {
        format!(
            "utf8={utf8_ok} seal={seal_ok} aria_clean={aria_clean} aria_unique={aria_unique_ids} hash={hash_matched} shadow_after_seal={shadow_ops_after_seal}"
        )
    };
    let ppm_bytes = if capture_ppm {
        Some(comp.surface().encode_ppm())
    } else {
        None
    };

    Ok(ShowcaseSceneResult {
        id,
        fnv1a64,
        expected_fnv1a64,
        hash_matched,
        band2_ops,
        hit_entries: hit_map.len(),
        aria_nodes: snap.nodes.len(),
        shadow_ops_after_seal,
        passed,
        detail,
        ppm_bytes,
    })
}

fn scene_desktop_core_controls(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut field = TextField::new(WidgetId(1001), "Query", "Search workspace", 64);
    let _ = field.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(1001)),
    });
    let actions = ActionList::new(
        WidgetId(1002),
        "Actions",
        vec![
            ActionItem::new(1003, "Run Verify"),
            ActionItem::new(1004, "Disabled").with_disabled(true),
        ],
        ActionListOrientation::Vertical,
    );
    let bar = ButtonBar::new(
        WidgetId(1005),
        "Toolbar",
        vec![
            ActionItem::new(1006, "Allow"),
            ActionItem::new(1007, "Deny"),
        ],
        ActionListOrientation::Horizontal,
    );
    let strip = SplitTabStrip::new(
        WidgetId(1008),
        "Views",
        vec![TabItem::new(1009, "Editor"), TabItem::new(1010, "Diff")],
        FlexDirection::Row,
        6_000,
        4,
    );
    let usage = AmbientUsageBadge::new(
        1011,
        UsageSnapshot {
            prompt_tokens: 120,
            completion_tokens: 45,
            total_usd_micros: 12_000,
            task_usd_cap_micros: 1_000_000,
            breaker_state: "closed".to_owned(),
        },
    );

    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 10);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field
            .paint(&mut ctx, Rect::new(4, 4, 152, 24))
            .map_err(|e| e.to_string())?;
        actions
            .paint(&mut ctx, Rect::new(4, 32, 152, 56))
            .map_err(|e| e.to_string())?;
        bar.paint(&mut ctx, Rect::new(4, 92, 152, 28))
            .map_err(|e| e.to_string())?;
        strip
            .paint(&mut ctx, Rect::new(160, 4, 156, 116))
            .map_err(|e| e.to_string())?;
        usage
            .paint_with_context(Rect::new(4, 128, 312, 24), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-core-controls",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "primitives.context",
                "primitives.input",
                "primitives.focus",
                "primitives.text_edit",
                "primitives.viewport",
                "controls.text_field",
                "controls.action_list",
                "controls.button_bar",
                "composites.split_tab_strip",
                "composites.ambient_usage_badge",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_ade_widgets(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut editor = CodeEditorWidget::new(
        2001,
        "Editor",
        vec!["fn main() {}".to_owned(), "let ok = true".to_owned()],
        64,
    );
    let _ = editor.set_caret(0, ByteOffset(3));
    editor.set_ime_preedit(true);

    let diff = UnifiedDiffWidget::new(
        2002,
        "Diff",
        vec![DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "seal_band2()".to_owned(),
        }],
        64,
    );
    let plan = PlanChecklistWidget::new(
        2003,
        "Plan",
        vec![PlanStepItem {
            id: 1,
            kind: PlanStepKind::Write,
            summary: "Verify showcase".to_owned(),
            selected: true,
            risk: RiskTier::Low,
        }],
        48,
    );
    let thread = ThreadTimelineWidget::new(
        2004,
        "Thread",
        WorkspaceKind::ThreadFirst,
        vec![ThreadCard {
            turn_id: 1,
            kind: ThreadCardKind::Prompt,
            title: "Run M4 gate".to_owned(),
            body: "Check hashes".to_owned(),
            provenance: None,
        }],
        48,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 20);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let _ = editor
            .paint_with_context(Rect::new(4, 4, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = diff
            .paint_with_context(Rect::new(162, 4, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = plan
            .paint_with_context(Rect::new(4, 92, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = thread
            .paint_with_context(Rect::new(162, 92, 154, 80), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-ade-widgets",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "composites.code_editor",
                "composites.unified_diff",
                "composites.plan_checklist",
                "composites.thread_timeline",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_overlays_sealed(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let palette = CommandPaletteWidget::new(
        3001,
        "Palette",
        vec![PaletteItem {
            id: 1,
            label: "Open Showcase".to_owned(),
            shortcut: "Cmd+K".to_owned(),
            category: "View".to_owned(),
        }],
        4,
    );
    let mut kernel = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 0);
    let fstate = kernel.set_mode(FidelityMode::Pinned(FidelityProfile::Balanced), 10);
    let fidelity = FidelityControlWidget::new(3002, "Fidelity", fstate, DensityProfile::Compact);
    let mut capsule = SafetyCapsuleCard::new(
        3003,
        "Approve",
        "Verify secret sk-proj-0123456789abcdef0123456789",
        RiskTier::High,
        true,
    );
    let _ = capsule.handle_escape_blocked();

    let mut overlays = OverlayDispatcher::new();
    overlays
        .push_safety_modal(
            OverlayEntry {
                id: 3003,
                layer: OverlayLayer::SafetyModal,
                title: "Approve".to_owned(),
                bounds: Rect::new(16, 16, 288, 96),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Verify approval".to_owned(),
                risk_tier_code: RiskTier::High as u8,
                cvd_safe: true,
            },
        )
        .map_err(|e| e.to_string())?;

    let render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, true, 30);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    aria.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let token = ctx.begin_band2_pass(&overlays).map_err(|e| e.to_string())?;
        let _ = palette
            .paint_with_context(Rect::new(12, 12, 144, 72), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        fidelity
            .paint_with_context(Rect::new(164, 12, 144, 60), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        let _ = capsule
            .paint_with_context(Rect::new(16, 92, 288, 76), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-overlays-sealed",
            expect_zero_band2: false,
            expect_sealed: true,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &[
                "composites.command_palette",
                "composites.fidelity_control",
                "composites.safety_capsule_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_tv_wallboard_10ft(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut grid = NormalizedTileGrid::new(
        2,
        1,
        vec![
            TileSlot {
                id: 4001,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
            TileSlot {
                id: 4002,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ],
    )
    .map_err(|e| e.to_string())?;
    grid.update_offline_duration(90);
    let wallboard = TileWallboardWidget::new(4000, "Wallboard", grid);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Tv10Foot, false, 40);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        let _ = wallboard
            .paint_with_context(Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT), &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "tv-wallboard-10ft",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &["composites.tile_wallboard"],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_sbc_high_contrast_forced(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let field = TextField::new(WidgetId(5001), "Cmd", "Ready", 32);
    let actions = ActionList::new(
        WidgetId(5002),
        "SBC Actions",
        vec![
            ActionItem::new(5003, "Allow"),
            ActionItem::new(5004, "Deny"),
        ],
        ActionListOrientation::Horizontal,
    );
    let usage = AmbientUsageBadge::new(
        5005,
        UsageSnapshot {
            prompt_tokens: 10,
            completion_tokens: 5,
            total_usd_micros: 0,
            task_usd_cap_micros: 1_000_000,
            breaker_state: "closed".to_owned(),
        },
    );
    let capsule = SafetyCapsuleCard::new(5006, "SBC Guard", "Zero tiles", RiskTier::Medium, true);
    let mut overlays = OverlayDispatcher::new();
    overlays
        .push_safety_modal(
            OverlayEntry {
                id: 5006,
                layer: OverlayLayer::SafetyModal,
                title: "SBC Guard".to_owned(),
                bounds: Rect::new(8, 84, 304, 88),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Zero tiles".to_owned(),
                risk_tier_code: RiskTier::Medium as u8,
                cvd_safe: true,
            },
        )
        .map_err(|e| e.to_string())?;

    let render = RenderContext::new(SbcThemeId::HcDark, SurfaceProfile::Sbc512MiB, true, 50);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    aria.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        field
            .paint(&mut ctx, Rect::new(8, 8, 304, 24))
            .map_err(|e| e.to_string())?;
        actions
            .paint(&mut ctx, Rect::new(8, 36, 180, 24))
            .map_err(|e| e.to_string())?;
        usage
            .paint_with_context(Rect::new(192, 36, 120, 24), &mut ctx)
            .map_err(|e| e.to_string())?;
        let token = ctx.begin_band2_pass(&overlays).map_err(|e| e.to_string())?;
        let _ = capsule
            .paint_with_context(Rect::new(8, 84, 304, 88), &token, &mut ctx)
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    // Verify 0 B SBC vector-tile path renders cleanly onto an 80x24 DisplayListCellBackend.
    let mut cell = DisplayListCellBackend::new(80, 24, build_theme_palette(SbcThemeId::HcDark))
        .map_err(|e| format!("sbc-high-contrast-forced: cell init failed: {e}"))?;
    cell.set_glyph_buffer(glyph_buf.clone());
    cell.submit_frame(&list, &[Rect::new(0, 0, SHOWCASE_WIDTH, SHOWCASE_HEIGHT)])
        .map_err(|e| format!("sbc-high-contrast-forced: cell submit failed: {e}"))?;

    let sbc_zero_tiles = render.metrics.vector_tile_budget_bytes == 0;
    let mut res = finish_scene(
        SceneSpec {
            id: "sbc-high-contrast-forced",
            expect_zero_band2: false,
            expect_sealed: true,
            expect_zero_shadows: true,
            capture_ppm,
            covered: &[
                "controls.text_field",
                "controls.action_list",
                "composites.ambient_usage_badge",
                "composites.safety_capsule_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )?;
    if !sbc_zero_tiles {
        res.passed = false;
        res.detail.push_str(" sbc_tiles_nonzero");
    }
    Ok(res)
}

fn scene_desktop_m3b_controls(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut toggle = ToggleControl::checkbox(WidgetId(6001), "Strict mode", true);
    let _ = toggle.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(6001)),
    });
    let mut select = SelectControl::new(
        WidgetId(6002),
        "Backend",
        "Choose...",
        vec![
            ActionItem::new(6003, "Rust"),
            ActionItem::new(6004, "Shulni"),
        ],
    )
    .with_selected(0);
    let _ = select.open();
    let tree = TreeView::new(
        WidgetId(6005),
        "Explorer",
        vec![
            TreeNode::branch(6006, None, 0, "crates", true),
            TreeNode::leaf(6007, Some(0), 1, "pn-widgets"),
        ],
        16,
        36,
    );
    let mut status = StatusToastBar::new(
        WidgetId(6008),
        "Status",
        vec![StatusSegment::new(6009, "GATES 23/23", ToastSeverity::Pass)],
    );
    status.push_toast(ToastItem::new(
        6010,
        "M3B ready",
        ToastSeverity::Info,
        0,
        5_000,
    ));
    let picker = ThemeCvdPicker::new(WidgetId(6011), "Theme", SbcThemeId::PrangriDark, true);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        toggle
            .paint(&mut ctx, Rect::new(8, 6, 148, 22))
            .map_err(|e| e.to_string())?;
        select
            .paint(&mut ctx, Rect::new(164, 6, 148, 60))
            .map_err(|e| e.to_string())?;
        tree.paint(&mut ctx, Rect::new(8, 34, 148, 48))
            .map_err(|e| e.to_string())?;
        picker
            .paint(&mut ctx, Rect::new(8, 88, 304, 38))
            .map_err(|e| e.to_string())?;
        status
            .paint(&mut ctx, Rect::new(8, 132, 304, 40))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-controls",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.toggle",
                "controls.select",
                "composites.tree_view",
                "composites.status_toast_bar",
                "composites.theme_cvd_picker",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch2(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let mut meter = ProgressMeter::new(WidgetId(7001), "Build", 6_500);
    for s in [2_000u16, 4_500, 3_200, 7_800, 6_500] {
        meter.push_sample(s);
    }
    let crumbs = BreadcrumbTrail::new(
        WidgetId(7002),
        "Path",
        vec![
            BreadcrumbSegment::new(7003, "prangri"),
            BreadcrumbSegment::new(7004, "crates"),
            BreadcrumbSegment::new(7005, "pn-widgets"),
        ],
    );
    let accordion = AccordionGroup::new(
        WidgetId(7006),
        "Panels",
        vec![
            AccordionSection::new(7007, "Theme", "PrangriDark", true),
            AccordionSection::new(7008, "Pacing", "0 Hz idle", false),
        ],
        false,
    );
    let mut table = DataTable::new(
        WidgetId(7009),
        "Gates",
        vec![
            TableColumn::new(7010, "ID", 10),
            TableColumn::new(7011, "Status", 8),
        ],
        vec![
            TableRow::new(7012, vec!["G13".to_owned(), "PASS".to_owned()]),
            TableRow::new(7013, vec!["G17".to_owned(), "PASS".to_owned()]),
        ],
        16,
        52,
    );
    table.sort_by_column(0, SortOrder::Ascending);
    let dialog = DialogSheet::new(
        WidgetId(7014),
        "Confirm",
        "Apply view?",
        vec![ActionItem::new(7015, "OK"), ActionItem::new(7016, "Cancel")],
        true,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        crumbs
            .paint(&mut ctx, Rect::new(8, 4, 304, 20))
            .map_err(|e| e.to_string())?;
        meter
            .paint(&mut ctx, Rect::new(8, 28, 148, 44))
            .map_err(|e| e.to_string())?;
        accordion
            .paint(&mut ctx, Rect::new(164, 28, 148, 48))
            .map_err(|e| e.to_string())?;
        table
            .paint(&mut ctx, Rect::new(8, 78, 148, 94))
            .map_err(|e| e.to_string())?;
        dialog
            .paint(&mut ctx, Rect::new(164, 82, 148, 90))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch2",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.progress_meter",
                "controls.breadcrumb_trail",
                "composites.accordion_group",
                "composites.data_table",
                "composites.dialog_sheet",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch3(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let stepper = NumericStepper::new(WidgetId(8001), "Retries", 0, 10, 1, 3).with_unit("x");
    let chips = ChipGroup::new(
        WidgetId(8002),
        "Scope",
        vec![
            ChipItem::new(8003, "SBC").with_selected(true),
            ChipItem::new(8004, "Web").with_removable(true),
        ],
        true,
    );
    let menu = ContextMenu::new(
        WidgetId(8005),
        "Menu",
        vec![
            MenuItem::action(8006, "Run").with_shortcut("Enter"),
            MenuItem::separator(8007),
            MenuItem::action(8008, "Stop").with_shortcut("Esc"),
        ],
        12,
        56,
        true,
    );
    let mut logs = LogStreamViewer::new(WidgetId(8009), "Logs", 16, 48);
    logs.push_entry(LogEntry::new(8010, 10, LogLevel::Info, "pn", "ready"));
    logs.push_entry(LogEntry::new(8011, 20, LogLevel::Warn, "pn", "0 Hz idle"));
    let sheet = ShortcutHelpSheet::new(
        WidgetId(8012),
        "Keys",
        vec![
            ShortcutEntry::new(8013, "Nav", "Ctrl+P", "Palette"),
            ShortcutEntry::new(8014, "Logs", "End", "Tail"),
        ],
        16,
        52,
        true,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        stepper
            .paint(&mut ctx, Rect::new(8, 4, 148, 22))
            .map_err(|e| e.to_string())?;
        chips
            .paint(&mut ctx, Rect::new(164, 4, 148, 22))
            .map_err(|e| e.to_string())?;
        menu.paint(&mut ctx, Rect::new(8, 32, 148, 72))
            .map_err(|e| e.to_string())?;
        logs.paint(&mut ctx, Rect::new(164, 32, 148, 72))
            .map_err(|e| e.to_string())?;
        sheet
            .paint(&mut ctx, Rect::new(8, 108, 304, 68))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch3",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.numeric_stepper",
                "controls.chip_group",
                "composites.context_menu",
                "composites.log_stream_viewer",
                "composites.shortcut_help_sheet",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch4(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let slider = RangeSlider::range(WidgetId(9001), "Threshold", 0, 100, 5, 20, 80).with_unit("%");
    let radio = RadioGroup::new(
        WidgetId(9002),
        "Mode",
        vec![
            RadioOption::new(9003, "Auto"),
            RadioOption::new(9004, "Manual"),
        ],
        RadioOrientation::Horizontal,
    )
    .with_selected(0);
    let pager = PaginationBar::new(WidgetId(9005), "Pages", 2, 12);
    let inspector = PropertyInspector::new(
        WidgetId(9006),
        "Inspector",
        vec![
            PropertyEntry::new(9007, "Theme", "id", "PrangriDark").with_read_only(true),
            PropertyEntry::new(9008, "Pacer", "idle", "0 Hz"),
        ],
        16,
        64,
    );
    let banner = AlertBanner::new(WidgetId(9009), ToastSeverity::Pass, "Gates", "23/23 pass")
        .with_action_label("Log")
        .with_dismissible(true);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        banner
            .paint(&mut ctx, Rect::new(8, 4, 304, 24))
            .map_err(|e| e.to_string())?;
        slider
            .paint(&mut ctx, Rect::new(8, 32, 148, 34))
            .map_err(|e| e.to_string())?;
        radio
            .paint(&mut ctx, Rect::new(164, 32, 148, 34))
            .map_err(|e| e.to_string())?;
        inspector
            .paint(&mut ctx, Rect::new(8, 72, 304, 72))
            .map_err(|e| e.to_string())?;
        pager
            .paint(&mut ctx, Rect::new(8, 148, 304, 24))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch4",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.range_slider",
                "controls.radio_group",
                "controls.pagination_bar",
                "composites.property_inspector",
                "composites.alert_banner",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch5(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let area = TextArea::new(WidgetId(10001), "Notes", "Draft", 16, 52).with_text("line 1\nline 2");
    let mut combo = Combobox::new(
        WidgetId(10002),
        "Preset",
        "Search",
        vec![
            ActionItem::new(10003, "PrangriDark"),
            ActionItem::new(10004, "HcDark"),
        ],
    )
    .with_selected(0);
    combo.open();
    let seg = SegmentedControl::new(
        WidgetId(10005),
        "Mode",
        vec![
            SegmentItem::new(10006, "Edit"),
            SegmentItem::new(10007, "Diff"),
        ],
    )
    .with_selected(0);
    let tip = TooltipPopover::new(WidgetId(10008), "Hint", "0 Hz idle", 16, 128, true);
    let mut card = KpiStatCard::new(WidgetId(10009), "p99", "28", ToastSeverity::Pass)
        .with_unit("us")
        .with_delta_bps(-50);
    for s in [2_000u16, 4_000, 6_000, 3_500, 7_500] {
        card.push_sample(s);
    }

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        seg.paint(&mut ctx, Rect::new(8, 4, 304, 22))
            .map_err(|e| e.to_string())?;
        area.paint(&mut ctx, Rect::new(8, 30, 148, 84))
            .map_err(|e| e.to_string())?;
        combo
            .paint(&mut ctx, Rect::new(164, 30, 148, 84))
            .map_err(|e| e.to_string())?;
        card.paint(&mut ctx, Rect::new(164, 118, 148, 56))
            .map_err(|e| e.to_string())?;
        tip.paint(&mut ctx, Rect::new(8, 118, 148, 56))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch5",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.text_area",
                "controls.combobox",
                "controls.segmented_control",
                "composites.tooltip_popover",
                "composites.kpi_stat_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch6(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let div = SplitDivider::new(WidgetId(11001), "Split", FlexDirection::Row, 5_000, 6);
    let mut tabs = TabPanelContainer::new(
        WidgetId(11002),
        "Panels",
        vec![
            TabPanelPage::new(
                1,
                "Logs",
                vec!["ok boot".to_owned(), "0 Hz idle".to_owned()],
            ),
            TabPanelPage::new(2, "Audit", vec!["DCO ok".to_owned()]),
        ],
    );
    let wiz = StepperWizard::new(
        WidgetId(11003),
        "Setup",
        vec![
            WizardStep::new(1, "Key", "SSH ready").with_status(WizardStepStatus::Completed),
            WizardStep::new(2, "Gate", "Check DAG").with_status(WizardStepStatus::Active),
            WizardStep::new(3, "Ship", "Push main").with_status(WizardStepStatus::Pending),
        ],
    )
    .with_orientation(WizardOrientation::Horizontal);
    let search = SearchFilterBar::new(WidgetId(11004), "Find", "Filter...")
        .with_query("pn")
        .with_case_sensitive(true)
        .with_matches(2, 5);
    let empty = EmptyStateCard::new(
        WidgetId(11005),
        ToastSeverity::Info,
        "No Alerts",
        "All checks green",
    )
    .with_action("Refresh");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        search
            .paint(&mut ctx, Rect::new(8, 4, 304, 24))
            .map_err(|e| e.to_string())?;
        wiz.paint(&mut ctx, Rect::new(8, 32, 304, 44))
            .map_err(|e| e.to_string())?;
        tabs.paint(&mut ctx, Rect::new(8, 80, 146, 92))
            .map_err(|e| e.to_string())?;
        div.paint(&mut ctx, Rect::new(156, 80, 8, 92))
            .map_err(|e| e.to_string())?;
        empty
            .paint(&mut ctx, Rect::new(166, 80, 146, 92))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch6",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.split_divider",
                "composites.tab_panel",
                "composites.stepper_wizard",
                "composites.search_filter_bar",
                "composites.empty_state_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch7(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let cal = CalendarGrid::new(WidgetId(12001), "Cal", CalendarDate::new(2026, 12, 28));
    let picker = ColorSwatchPicker::new(
        WidgetId(12002),
        "Swatches",
        vec![
            ColorSwatch::new(1, "Cyan", 0xFF38_BDF8),
            ColorSwatch::new(2, "Green", 0xFF4A_DE80),
            ColorSwatch::new(3, "Amber", 0xFFFB_BF24),
            ColorSwatch::new(4, "Rose", 0xFFFB_7185),
        ],
        2,
    )
    .with_selected(0);
    let mut drawer = DrawerSheet::new(
        WidgetId(12003),
        DrawerEdge::Right,
        "Drawer",
        vec!["line 1".to_owned(), "line 2".to_owned()],
        92,
        true,
    )
    .with_action("Done");
    let mut term = TerminalPane::new(WidgetId(12004), "TTY", 16, 48);
    term.push_line(TerminalLine::new(
        1,
        TerminalLineKind::Command,
        "cargo test",
    ));
    term.push_line(TerminalLine::new(2, TerminalLineKind::Output, "ok 53/53"));
    let board = KanbanBoard::new(
        WidgetId(12005),
        "Board",
        vec![
            KanbanColumn::new(
                1,
                "Todo",
                vec![KanbanCard::new(1, "Verify", KanbanPriority::P1)],
            ),
            KanbanColumn::new(
                2,
                "Done",
                vec![KanbanCard::new(2, "Ship", KanbanPriority::P2)],
            ),
        ],
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        cal.paint(&mut ctx, Rect::new(4, 4, 152, 86))
            .map_err(|e| e.to_string())?;
        picker
            .paint(&mut ctx, Rect::new(160, 4, 156, 46))
            .map_err(|e| e.to_string())?;
        term.paint(&mut ctx, Rect::new(4, 94, 152, 82))
            .map_err(|e| e.to_string())?;
        board
            .paint(&mut ctx, Rect::new(160, 54, 156, 122))
            .map_err(|e| e.to_string())?;
        drawer
            .paint(&mut ctx, Rect::new(212, 54, 104, 122))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch7",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.calendar_grid",
                "controls.color_swatch_picker",
                "composites.drawer_sheet",
                "composites.terminal_pane",
                "composites.kanban_board",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch8(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let time = TimeInput::new(WidgetId(13001), "Time", TimeValue::new(14, 30, 0));
    let rating = RatingControl::new(WidgetId(13002), "Score", 5, 4);
    let hotkey = HotkeyRecorder::new(
        WidgetId(13003),
        "Key",
        Some(KeyBinding::new(true, false, true, false, "P")),
    );
    let mut inbox = NotificationCenter::new(WidgetId(13004), "Inbox", 16, 48);
    inbox.push(NotificationEntry::new(
        1,
        ToastSeverity::Pass,
        "Build",
        "58/58 ok",
        100,
    ));
    inbox.push(NotificationEntry::new(
        2,
        ToastSeverity::Warn,
        "Gate",
        "Check",
        200,
    ));
    let chart = MetricBarChart::new(
        WidgetId(13005),
        "Ops",
        vec![
            ChartBar::new(1, "SBC", 12, ToastSeverity::Pass),
            ChartBar::new(2, "Desk", 38, ToastSeverity::Info),
            ChartBar::new(3, "Web", 24, ToastSeverity::Warn),
        ],
    )
    .with_unit("us");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        time.paint(&mut ctx, Rect::new(4, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        rating
            .paint(&mut ctx, Rect::new(162, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        hotkey
            .paint(&mut ctx, Rect::new(4, 32, 312, 24))
            .map_err(|e| e.to_string())?;
        inbox
            .paint(&mut ctx, Rect::new(4, 60, 154, 116))
            .map_err(|e| e.to_string())?;
        chart
            .paint(&mut ctx, Rect::new(162, 60, 154, 116))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch8",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.time_input",
                "controls.rating_control",
                "controls.hotkey_recorder",
                "composites.notification_center",
                "composites.metric_bar_chart",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch9(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    let pin = PinCodeInput::new(WidgetId(14001), "PIN", 4);
    let avatar = AvatarBadge::new(WidgetId(14002), "Sarvex", PresenceStatus::Online)
        .with_subtitle("Lead")
        .with_interactive(true);
    let skel = SkeletonPlaceholder::new(WidgetId(14003), "Load", SkeletonVariant::Lines, 3);
    let mut md = MarkdownViewer::new(
        WidgetId(14004),
        "Docs",
        "# Prangri\n- 63/63 widgets\n> 0 Hz idle",
        16,
        56,
    );
    let mut drop_zone = FileDropZone::new(WidgetId(14005), "Files");
    let _ = drop_zone.try_add_file(1, "tokens.toml", 2_048);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        pin.paint(&mut ctx, Rect::new(4, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        avatar
            .paint(&mut ctx, Rect::new(162, 4, 154, 24))
            .map_err(|e| e.to_string())?;
        skel.paint(&mut ctx, Rect::new(4, 32, 312, 54))
            .map_err(|e| e.to_string())?;
        md.paint(&mut ctx, Rect::new(4, 90, 154, 86))
            .map_err(|e| e.to_string())?;
        drop_zone
            .paint(&mut ctx, Rect::new(162, 90, 154, 86))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch9",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.pin_code_input",
                "controls.avatar_badge",
                "controls.skeleton_placeholder",
                "composites.markdown_viewer",
                "composites.file_drop_zone",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch10(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        CollapsibleSection, CommandBar, CommandBarItem, MeterGauge, TagInput, TimelineEvent,
        TimelineFeed,
    };

    let meter = MeterGauge::new(WidgetId(15001), "CPU", 0, 100, 62)
        .with_unit("%")
        .with_thresholds(50, 85, 20);
    let tags = TagInput::new(
        WidgetId(15002),
        "Tags",
        vec!["pn".to_owned(), "sbc".to_owned()],
    );
    let sec = CollapsibleSection::new(
        WidgetId(15003),
        "Info",
        vec!["68/68 ok".to_owned(), "0 Hz idle".to_owned()],
        true,
    );
    let bar = CommandBar::new(
        WidgetId(15004),
        "Bar",
        vec![
            CommandBarItem::button(1, "Run").with_shortcut("F5"),
            CommandBarItem::separator(2),
            CommandBarItem::toggle(3, "Pin", true),
        ],
    );
    let mut feed = TimelineFeed::new(
        WidgetId(15005),
        "Feed",
        vec![
            TimelineEvent::new(1, ToastSeverity::Pass, "12:00", "ci", "68/68 ok"),
            TimelineEvent::new(2, ToastSeverity::Info, "12:01", "pn", "0 Hz"),
        ],
        16,
        56,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        bar.paint(&mut ctx, Rect::new(4, 4, 312, 24))
            .map_err(|e| e.to_string())?;
        meter
            .paint(&mut ctx, Rect::new(4, 32, 154, 38))
            .map_err(|e| e.to_string())?;
        tags.paint(&mut ctx, Rect::new(162, 32, 154, 38))
            .map_err(|e| e.to_string())?;
        sec.paint(&mut ctx, Rect::new(4, 74, 154, 102))
            .map_err(|e| e.to_string())?;
        feed.paint(&mut ctx, Rect::new(162, 74, 154, 102))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch10",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.meter_gauge",
                "controls.tag_input",
                "controls.collapsible_section",
                "composites.command_bar",
                "composites.timeline_feed",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch11(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        CopyableCodeChip, DualRangeSlider, JsonTreeInspector, JsonTreeNode, JsonValueKind,
        LinkButton, LinkTargetKind, TransferItem, TransferList,
    };

    let slider =
        DualRangeSlider::new(WidgetId(16001), "Latency", 0, 100, 15, 65, 5).with_unit("ms");
    let chip =
        CopyableCodeChip::new(WidgetId(16002), "Token", "sk-1234567890abcdef").with_masked(true);
    let link = LinkButton::new(
        WidgetId(16003),
        "Docs",
        "https://prangri.dev/docs",
        LinkTargetKind::Docs,
    );
    let tl = TransferList::new(
        WidgetId(16004),
        "Flags",
        vec![TransferItem::new(1, "SBC"), TransferItem::new(2, "Web")],
        vec![TransferItem::new(3, "TV")],
    );
    let mut json = JsonTreeInspector::new(
        WidgetId(16005),
        "Config",
        vec![
            JsonTreeNode::container(1, None, 0, "prangri", JsonValueKind::Object, true),
            JsonTreeNode::leaf(2, Some(0), 1, "catalog", JsonValueKind::Number, "73"),
            JsonTreeNode::leaf(3, Some(0), 1, "idle", JsonValueKind::String, "0Hz"),
        ],
        16,
        56,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        slider
            .paint(&mut ctx, Rect::new(4, 4, 312, 34))
            .map_err(|e| e.to_string())?;
        chip.paint(&mut ctx, Rect::new(4, 42, 180, 24))
            .map_err(|e| e.to_string())?;
        link.paint(&mut ctx, Rect::new(188, 42, 128, 24))
            .map_err(|e| e.to_string())?;
        tl.paint(&mut ctx, Rect::new(4, 70, 154, 106))
            .map_err(|e| e.to_string())?;
        json.paint(&mut ctx, Rect::new(162, 70, 154, 106))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch11",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.dual_range_slider",
                "controls.copyable_code_chip",
                "controls.link_button",
                "composites.transfer_list",
                "composites.json_tree_inspector",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

fn scene_desktop_m3b_batch12(
    capture_ppm: bool,
    seen: &mut BTreeSet<&'static str>,
) -> Result<ShowcaseSceneResult, String> {
    use pn_widgets::{
        BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric, GaugeTone,
        IslandCtaCard, PipelineFlowDiagram, PipelineStage, RadialGaugeStrip,
    };

    let gauges = RadialGaugeStrip::new(
        WidgetId(17001),
        "Budgets",
        vec![
            GaugeMetric::new(1, "0 Hz", "Idle", "Dormant", 100, GaugeTone::Ok),
            GaugeMetric::new(2, "0 B", "JS", "Pure", 100, GaugeTone::Accent),
        ],
    );
    let matrix = ComparisonMatrix::new(
        WidgetId(17002),
        "Compare",
        "Legacy",
        "Prangri",
        vec![ComparisonRow::new(
            1,
            "Memory",
            "180 MiB",
            22,
            "32 MiB",
            94,
            "-82%",
            GaugeTone::Ok,
        )],
    )
    .with_evidence("Source", "78/78 verified");
    let bento = BentoGrid::new(
        WidgetId(17003),
        "Pillars",
        vec![
            BentoCard::new(1, 6, "UI", "Zero Deps", "10 crates", GaugeTone::Info)
                .with_href("/docs"),
            BentoCard::new(2, 6, "Web", "Zero JS", "pn-web", GaugeTone::Ok).with_foot("Apache-2.0"),
        ],
    );
    let flow = PipelineFlowDiagram::new(
        WidgetId(17004),
        "Pipeline",
        vec![
            PipelineStage::new(1, "01", "Spec", "ADR-0010", GaugeTone::Info),
            PipelineStage::new(2, "02", "Build", "pn-web", GaugeTone::Accent),
            PipelineStage::new(3, "03", "Ship", "78/78", GaugeTone::Ok),
        ],
    );
    let cta = IslandCtaCard::new(
        WidgetId(17005),
        "Launch",
        "Prangri UI",
        "Canonical widgets",
        "Docs",
        "https://prangri.dev/docs",
    )
    .with_secondary("Repo", "/repo")
    .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 100);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        gauges
            .paint(&mut ctx, Rect::new(4, 4, 312, 34))
            .map_err(|e| e.to_string())?;
        matrix
            .paint(&mut ctx, Rect::new(4, 42, 154, 54))
            .map_err(|e| e.to_string())?;
        bento
            .paint(&mut ctx, Rect::new(162, 42, 154, 54))
            .map_err(|e| e.to_string())?;
        flow.paint(&mut ctx, Rect::new(4, 100, 312, 34))
            .map_err(|e| e.to_string())?;
        cta.paint(&mut ctx, Rect::new(4, 138, 312, 38))
            .map_err(|e| e.to_string())?;
        ctx.finalize().map_err(|e| e.to_string())?;
    }

    finish_scene(
        SceneSpec {
            id: "desktop-m3b-batch12",
            expect_zero_band2: true,
            expect_sealed: false,
            expect_zero_shadows: false,
            capture_ppm,
            covered: &[
                "controls.radial_gauge_strip",
                "composites.comparison_matrix",
                "composites.bento_grid",
                "composites.pipeline_flow_diagram",
                "composites.island_cta_card",
            ],
        },
        SceneFrame {
            render: &render,
            list: &list,
            glyph_buf,
            hit_map: &hit_map,
            aria,
        },
        seen,
    )
}

/// Runs all three M4 showcase verification tiers across `100%` of `WIDGET_CATALOG`.
pub fn run_showcase(capture_ppm: bool) -> Result<ShowcaseReport, String> {
    let audit = audit_all_component_tokens();
    let tier1_passed = audit.passed && audit.states_checked == ALL_THEMES.len() * 2;

    let mut seen = BTreeSet::new();
    let scenes = vec![
        scene_desktop_core_controls(capture_ppm, &mut seen)?,
        scene_desktop_ade_widgets(capture_ppm, &mut seen)?,
        scene_desktop_overlays_sealed(capture_ppm, &mut seen)?,
        scene_tv_wallboard_10ft(capture_ppm, &mut seen)?,
        scene_sbc_high_contrast_forced(capture_ppm, &mut seen)?,
        scene_desktop_m3b_controls(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch2(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch3(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch4(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch5(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch6(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch7(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch8(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch9(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch10(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch11(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch12(capture_ppm, &mut seen)?,
    ];

    let presets = run_surface_presets(capture_ppm)?;
    let tier2_catalog_total = WIDGET_CATALOG.len();
    let tier2_catalog_covered = WIDGET_CATALOG
        .iter()
        .filter(|spec| seen.contains(spec.id))
        .count();
    let tier2_dormancy_passed = verify_two_tick_dormancy();
    let tier2_passed = tier2_catalog_covered == tier2_catalog_total && tier2_dormancy_passed;
    let tier3_passed =
        scenes.iter().all(|s| s.passed && s.hash_matched) && presets.iter().all(|p| p.passed);
    let all_passed = tier1_passed && tier2_passed && tier3_passed;

    Ok(ShowcaseReport {
        tier1_states_checked: audit.states_checked,
        tier1_passed,
        tier2_catalog_covered,
        tier2_catalog_total,
        tier2_dormancy_passed,
        tier2_passed,
        tier3_passed,
        all_passed,
        scenes,
        presets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_covers_catalog_dormancy_and_golden_hashes() -> Result<(), String> {
        let report = run_showcase(true)?;
        assert!(report.tier1_passed, "tier1 failed: {}", report.to_json());
        assert!(
            report.tier2_dormancy_passed,
            "two-tick 0 Hz dormancy failed"
        );
        assert_eq!(report.tier2_catalog_covered, report.tier2_catalog_total);
        assert_eq!(report.presets.len(), 3);
        for scene in &report.scenes {
            let ppm = scene
                .ppm_bytes
                .as_ref()
                .ok_or_else(|| format!("missing ppm for {}", scene.id))?;
            assert!(ppm.starts_with(b"P6\n320 180\n255\n"));
        }
        assert!(report.all_passed, "{}", report.to_json());
        let json = report.to_json();
        assert!(!json.contains('\n'));
        assert!(json.contains("\"all_passed\":true"));
        assert!(json.contains("\"presets\":["));
        Ok(())
    }
}
