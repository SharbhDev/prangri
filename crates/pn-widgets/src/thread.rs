//! Typed Antigravity / Zed Delta thread cards, density morphing, and provenance chips.

use core::fmt::Write as _;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, WorkspaceKind, theme_swatches};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};
use crate::viewport::{SCROLLBAR_WIDTH_PX, VirtualViewport};
use crate::{clamp_i64_to_i32, clamp_u32_to_i32, sanitize_a11y_label, sanitize_inline_text};

/// Spacing density preset bound to workspace morphs and 3-mode density cycling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DensityProfile {
    #[default]
    Spacious,
    Compact,
    Comfortable,
}

/// Canonical color-mode preference across all six surfaces (`System` by default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemePolarityMode {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePolarityMode {
    /// Returns the canonical snake_case label for this polarity mode.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Cycles polarity (`System -> Light -> Dark -> System`).
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    /// Resolves whether a light palette should be active given the OS preference.
    #[must_use]
    pub const fn resolve_prefers_light(self, os_prefers_light: bool) -> bool {
        match self {
            Self::System => os_prefers_light,
            Self::Light => true,
            Self::Dark => false,
        }
    }
}

/// Antigravity pill, chip, and button padding metrics scaled by [`DensityProfile`].
///
/// Matches Sharbh's `srx_kit::PillPaddingMetrics` pixel-for-pixel across
/// `Compact`, `Spacious` (`Normal`), and `Comfortable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PillPaddingMetrics {
    pub badge_px: u16,
    pub badge_py: u16,
    pub chip_px: u16,
    pub chip_py: u16,
    pub btn_px: u16,
    pub btn_py: u16,
    pub hero_btn_px: u16,
    pub hero_btn_py: u16,
    pub btn_gap_px: u16,
    pub tab_gap_px: u16,
}

/// Canonical widget geometry and spacing defaults shared across Prangri surfaces.
///
/// Mirrors Sharbh's `CANONICAL_SURFACE_DEFAULTS` (`Normal`/`Spacious`, `F3 Balanced`,
/// `System` theme polarity, concentric `12/10/7/6` radii with `999 px` pills and
/// `3 px` segmented inset, `34/44/64 px` targets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetDefaults {
    pub theme_mode: ThemePolarityMode,
    pub density: DensityProfile,
    pub fidelity: pn_core::FidelityProfile,
    pub card_radius_px: u16,
    pub control_radius_px: u16,
    pub inner_radius_px: u16,
    pub badge_radius_px: u16,
    pub pill_radius_px: u16,
    pub segmented_inset_px: u16,
    pub control_min_height_px: u16,
    pub touch_min_target_px: u16,
    pub tv_min_target_px: u16,
}

/// Single-source default widget profile aligned with Sharbh six-surface defaults.
pub const CANONICAL_WIDGET_DEFAULTS: WidgetDefaults = WidgetDefaults {
    theme_mode: ThemePolarityMode::System,
    density: DensityProfile::Spacious,
    fidelity: pn_core::FidelityProfile::Balanced,
    card_radius_px: pn_core::FidelityProfile::Balanced.card_radius_px(),
    control_radius_px: pn_core::FidelityProfile::Balanced.control_radius_px(),
    inner_radius_px: pn_core::FidelityProfile::Balanced.inner_radius_px(),
    badge_radius_px: pn_core::FidelityProfile::Balanced.badge_radius_px(),
    pill_radius_px: pn_core::FidelityProfile::Balanced.pill_radius_px(),
    segmented_inset_px: 3,
    control_min_height_px: 34,
    touch_min_target_px: 44,
    tv_min_target_px: 64,
};

impl DensityProfile {
    /// Resolves density for the active [`WorkspaceKind`].
    #[must_use]
    pub const fn for_workspace(mode: WorkspaceKind) -> Self {
        match mode {
            WorkspaceKind::ThreadFirst => Self::Spacious,
            WorkspaceKind::IdeFull => Self::Compact,
        }
    }

    /// Returns card padding in logical pixels aligned to the 4 px grid.
    #[must_use]
    pub const fn padding_px(self) -> u32 {
        match self {
            Self::Compact => 8,
            Self::Spacious => 12,
            Self::Comfortable => 20,
        }
    }

    /// Returns uniform row height in logical pixels for virtualized thread rendering.
    #[must_use]
    pub const fn row_height_px(self) -> u32 {
        match self {
            Self::Compact => 48,
            Self::Spacious => 64,
            Self::Comfortable => 76,
        }
    }

    /// Returns item spacing in logical pixels for inline and stacked widget rows.
    #[must_use]
    pub const fn item_gap_px(self) -> u32 {
        match self {
            Self::Compact => 4,
            Self::Spacious => 8,
            Self::Comfortable => 16,
        }
    }

    /// Returns section spacing in logical pixels between major layout bands.
    #[must_use]
    pub const fn section_gap_px(self) -> u32 {
        match self {
            Self::Compact => 12,
            Self::Spacious => 24,
            Self::Comfortable => 36,
        }
    }

    /// Returns Antigravity pill, chip, and button padding metrics for this density preset.
    #[must_use]
    pub const fn pill_padding_px(self) -> PillPaddingMetrics {
        match self {
            Self::Compact => PillPaddingMetrics {
                badge_px: 8,
                badge_py: 2,
                chip_px: 8,
                chip_py: 3,
                btn_px: 10,
                btn_py: 4,
                hero_btn_px: 12,
                hero_btn_py: 5,
                btn_gap_px: 6,
                tab_gap_px: 4,
            },
            Self::Spacious => PillPaddingMetrics {
                badge_px: 10,
                badge_py: 3,
                chip_px: 10,
                chip_py: 4,
                btn_px: 14,
                btn_py: 6,
                hero_btn_px: 16,
                hero_btn_py: 7,
                btn_gap_px: 8,
                tab_gap_px: 6,
            },
            Self::Comfortable => PillPaddingMetrics {
                badge_px: 14,
                badge_py: 5,
                chip_px: 14,
                chip_py: 6,
                btn_px: 18,
                btn_py: 9,
                hero_btn_px: 20,
                hero_btn_py: 10,
                btn_gap_px: 12,
                tab_gap_px: 8,
            },
        }
    }

    /// Cycles density (`Compact -> Spacious -> Comfortable -> Compact`).
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Compact => Self::Spacious,
            Self::Spacious => Self::Comfortable,
            Self::Comfortable => Self::Compact,
        }
    }
}

/// Semantic category of one structured card in [`ThreadTimelineWidget`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadCardKind {
    Prompt,
    ToolCall,
    CommandBlock,
    DiffSummary,
    Approval,
    Handoff,
}

impl ThreadCardKind {
    /// Returns the non-color textual badge prefix for CVD and TUI parity.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Prompt => "[PROMPT]",
            Self::ToolCall => "[TOOL]",
            Self::CommandBlock => "[CMD]",
            Self::DiffSummary => "[DIFF]",
            Self::Approval => "[APPROVAL]",
            Self::Handoff => "[HANDOFF]",
        }
    }
}

/// Stable `Agent Blame` provenance link without fragile `hunk_index` numbering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeProvenance {
    pub change_id: [u8; 16],
    pub turn_id: u32,
    pub title: String,
}

impl ChangeProvenance {
    /// Formats the compact provenance chip label (`Turn N · title · short_hex`).
    #[must_use]
    pub fn chip_label(&self) -> String {
        let mut short_hex = String::with_capacity(8);
        for byte in &self.change_id[..4] {
            let _ = write!(&mut short_hex, "{byte:02x}");
        }
        let clean_title = sanitize_inline_text(&self.title);
        format!("Turn {} · {clean_title} · {short_hex}", self.turn_id)
    }
}

/// Structured conversation card rendered inside [`ThreadTimelineWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadCard {
    pub turn_id: u32,
    pub kind: ThreadCardKind,
    pub title: String,
    pub body: String,
    pub provenance: Option<ChangeProvenance>,
}

/// Virtualized thread timeline supporting `O(1)` `ThreadFirst <-> IdeFull` density morphs.
#[derive(Clone, Debug)]
pub struct ThreadTimelineWidget {
    a11y_id: u64,
    label: String,
    density: DensityProfile,
    cards: Vec<ThreadCard>,
    viewport: VirtualViewport,
    selected: usize,
}

impl ThreadTimelineWidget {
    /// Creates a thread timeline initialized to the density matching `mode`.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        mode: WorkspaceKind,
        cards: Vec<ThreadCard>,
        viewport_h_px: u32,
    ) -> Self {
        let density = DensityProfile::for_workspace(mode);
        let viewport =
            VirtualViewport::uniform(cards.len(), density.row_height_px(), viewport_h_px);
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            density,
            cards,
            viewport,
            selected: 0,
        }
    }

    /// Switches spacing density for `mode` in `O(1)` while preserving cards and selection.
    pub fn set_workspace_mode(&mut self, mode: WorkspaceKind) {
        let next = DensityProfile::for_workspace(mode);
        if self.density == next {
            return;
        }
        self.density = next;
        let vh = self.viewport.viewport_h_px();
        self.viewport = VirtualViewport::uniform(self.cards.len(), next.row_height_px(), vh);
        if self.selected >= self.cards.len() && !self.cards.is_empty() {
            self.selected = self.cards.len() - 1;
        }
    }

    /// Returns the active [`DensityProfile`].
    #[must_use]
    pub const fn density(&self) -> DensityProfile {
        self.density
    }

    /// Returns the structured cards in order.
    #[must_use]
    pub fn cards(&self) -> &[ThreadCard] {
        &self.cards
    }

    /// Returns the selected card index.
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// Selects a card index clamped to the card list bounds.
    pub fn select(&mut self, idx: usize) {
        if self.cards.is_empty() {
            self.selected = 0;
        } else {
            self.selected = idx.min(self.cards.len() - 1);
        }
    }

    /// Borrows the virtual scroll viewport.
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Mutably borrows the virtual scroll viewport.
    pub fn viewport_mut(&mut self) -> &mut VirtualViewport {
        &mut self.viewport
    }

    /// Paints visible cards through [`PaintContext`] honoring zero-shadow and focus rules.
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        ctx: &mut PaintContext<'_>,
    ) -> Result<usize, DisplayListError> {
        let theme = ctx.render().theme;
        let swatches = theme_swatches(theme);
        let row_h = self.density.row_height_px();
        let pad = self.density.padding_px();
        let content_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: swatches.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        ctx.push_glyph_op(DisplayOp::ClipPush {
            rect: bounds,
            radius_px: 0,
        })?;

        let range = self.viewport.visible_range();
        let scroll_y = self.viewport.scroll_y_px();
        let mut painted = 0usize;

        for idx in range {
            let Some(card) = self.cards.get(idx) else {
                continue;
            };
            let Some(line_y_doc) = self.viewport.y_of_line(idx) else {
                continue;
            };
            let y_rel = i64::from(line_y_doc) - i64::from(scroll_y);
            let card_rect = Rect::new(
                bounds.x.saturating_add(clamp_u32_to_i32(pad / 2)),
                bounds
                    .y
                    .saturating_add(clamp_i64_to_i32(y_rel))
                    .saturating_add(2),
                content_w.saturating_sub(pad),
                row_h.saturating_sub(4),
            );
            if theme.allows_elevation_shadow() {
                ctx.push_chrome_op(DisplayOp::ShadowRect {
                    rect: card_rect,
                    spread_px: 1,
                    blur_px: 3,
                    radius_px: 0,
                    color_argb: 0x3300_0000,
                })?;
            }
            let border = if idx == self.selected {
                swatches.accent
            } else {
                swatches.border
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: card_rect,
                color_argb: border,
                radius_px: CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let inner = Rect::new(
                card_rect.x.saturating_add(1),
                card_rect.y.saturating_add(1),
                card_rect.width.saturating_sub(2),
                card_rect.height.saturating_sub(2),
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: inner,
                color_argb: swatches.bg_recessed,
                radius_px: CANONICAL_WIDGET_DEFAULTS.card_radius_px.saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            })?;
            let label_text = match &card.provenance {
                Some(prov) => format!("{} {} ({})", card.kind.tag(), card.title, prov.chip_label()),
                None => format!("{} {}", card.kind.tag(), card.title),
            };
            if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&label_text) {
                let cols = (inner.width / (GLYPH_WIDTH as u32))
                    .max(1)
                    .min(u16::MAX as u32) as u16;
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(clamp_u32_to_i32(pad)),
                        inner.y.saturating_add(4),
                        inner.width.saturating_sub(pad.saturating_mul(2)),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: swatches.bg_recessed,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            painted = painted.saturating_add(1);
        }

        ctx.push_glyph_op(DisplayOp::ClipPop)?;
        self.viewport.emit_scrollbar_with_context(
            bounds,
            swatches.bg_recessed,
            swatches.border,
            ctx,
        )?;

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let value = format!("{} cards", self.cards.len());
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                &value,
                "",
            );
        }
        Ok(painted)
    }

    /// Paints visible cards honoring `ShunyaDark` zero-shadow rules and active focus borders.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, false, 0);
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut ctx = PaintContext::new(
            list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        self.paint_with_context(bounds, &mut ctx)
    }
}

impl A11yNodeSpec for ThreadTimelineWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Pane
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::{APPROVAL_ESC_MICRO_HINT, SafetyCapsuleCard};
    use pn_sbc::RiskTier;

    #[test]
    fn thread_timeline_morphs_density_and_omits_shunya_shadows() {
        let cards = vec![
            ThreadCard {
                turn_id: 1,
                kind: ThreadCardKind::Prompt,
                title: "Polish UI".to_owned(),
                body: "Check Trinity parity".to_owned(),
                provenance: None,
            },
            ThreadCard {
                turn_id: 1,
                kind: ThreadCardKind::DiffSummary,
                title: "Update overlay".to_owned(),
                body: "1 hunk".to_owned(),
                provenance: Some(ChangeProvenance {
                    change_id: [0xde, 0xad, 0xbe, 0xef, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                    turn_id: 1,
                    title: "Polish UI".to_owned(),
                }),
            },
        ];
        assert_eq!(
            cards[1]
                .provenance
                .as_ref()
                .map(ChangeProvenance::chip_label),
            Some("Turn 1 · Polish UI · deadbeef".to_owned())
        );

        let mut timeline =
            ThreadTimelineWidget::new(7, "Thread", WorkspaceKind::ThreadFirst, cards, 200);
        assert_eq!(timeline.density(), DensityProfile::Spacious);
        timeline.select(1);

        let mut shunya_list = SrxDisplayList::new();
        let painted = timeline
            .paint(
                Rect::new(0, 0, 480, 200),
                SbcThemeId::ShunyaDark,
                &mut shunya_list,
            )
            .unwrap_or_else(|e| panic!("shunya paint failed: {e}"));
        assert_eq!(painted, 2);
        assert!(
            !shunya_list
                .ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        );

        timeline.set_workspace_mode(WorkspaceKind::IdeFull);
        assert_eq!(timeline.density(), DensityProfile::Compact);
        assert_eq!(timeline.selected(), 1);
        assert_eq!(timeline.cards().len(), 2);

        let mut card = SafetyCapsuleCard::new(9, "Shell", "rm", RiskTier::High, true);
        let mut capsule_shunya = SrxDisplayList::new();
        assert!(
            card.paint(
                Rect::new(0, 0, 320, 80),
                SbcThemeId::ShunyaDark,
                &mut capsule_shunya
            )
            .is_ok()
        );
        assert!(
            !capsule_shunya
                .ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        );
        assert_eq!(card.handle_escape_blocked(), APPROVAL_ESC_MICRO_HINT);
        assert!(card.is_esc_hint_visible());
        assert!(card.toggle_minimize());
        assert!(!card.is_esc_hint_visible());
    }

    #[test]
    fn thread_timeline_blocks_high_contrast_shadows_and_sanitizes_provenance_chip() {
        let prov = ChangeProvenance {
            change_id: [0xaa, 0xbb, 0xcc, 0xdd, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            turn_id: 2,
            title: "Fix\u{202E}UI\nnext\u{200B}\u{E0020}\u{3164}".to_owned(),
        };
        assert_eq!(prov.chip_label(), "Turn 2 · FixUI next · aabbccdd");

        let timeline = ThreadTimelineWidget::new(
            8,
            "Thread\u{202E}\u{E0001}",
            WorkspaceKind::ThreadFirst,
            vec![ThreadCard {
                turn_id: 2,
                kind: ThreadCardKind::Prompt,
                title: "Check HC".to_owned(),
                body: "body".to_owned(),
                provenance: Some(prov),
            }],
            160,
        );
        assert_eq!(timeline.a11y_label(), "Thread");
        for hc_theme in [SbcThemeId::HcDark, SbcThemeId::HcLight] {
            let mut list = SrxDisplayList::new();
            assert!(
                timeline
                    .paint(Rect::new(0, 0, 400, 160), hc_theme, &mut list)
                    .is_ok()
            );
            assert!(
                !list
                    .ops()
                    .iter()
                    .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. })),
                "unexpected shadow on {hc_theme:?}"
            );
        }
    }

    #[test]
    fn thread_strips_unicode_tags_and_avoids_large_scroll_y_overflow() {
        let prov = ChangeProvenance {
            change_id: [0x11, 0x22, 0x33, 0x44, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            turn_id: 3,
            title: "Tag\u{E0041}Line\u{2028}Sep".to_owned(),
        };
        assert_eq!(prov.chip_label(), "Turn 3 · TagLineSep · 11223344");

        let timeline = ThreadTimelineWidget::new(
            10,
            "Thread\x1b\u{E0041}\u{2028}",
            WorkspaceKind::ThreadFirst,
            vec![ThreadCard {
                turn_id: 3,
                kind: ThreadCardKind::Prompt,
                title: "Check".to_owned(),
                body: "body".to_owned(),
                provenance: Some(prov),
            }],
            160,
        );
        assert_eq!(timeline.a11y_label(), "Thread");
        let mut list = SrxDisplayList::new();
        assert!(
            timeline
                .paint(Rect::new(0, 0, 400, 160), SbcThemeId::SharbhDark, &mut list)
                .is_ok()
        );
        assert_eq!(clamp_i64_to_i32(i64::from(u32::MAX)), i32::MAX);
        assert_eq!(clamp_i64_to_i32(-i64::from(u32::MAX)), i32::MIN);
    }

    #[test]
    fn canonical_widget_defaults_match_sharbh_six_surface_invariants() {
        assert_eq!(DensityProfile::default(), DensityProfile::Spacious);
        assert_eq!(
            CANONICAL_WIDGET_DEFAULTS.theme_mode,
            ThemePolarityMode::System
        );
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.density, DensityProfile::Spacious);
        assert_eq!(
            CANONICAL_WIDGET_DEFAULTS.fidelity,
            pn_core::FidelityProfile::Balanced
        );
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.card_radius_px, 12);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.control_radius_px, 10);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.inner_radius_px, 7);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.badge_radius_px, 6);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.pill_radius_px, 999);
        assert_eq!(
            CANONICAL_WIDGET_DEFAULTS.inner_radius_px
                + CANONICAL_WIDGET_DEFAULTS.segmented_inset_px,
            CANONICAL_WIDGET_DEFAULTS.control_radius_px
        );
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.control_min_height_px, 34);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.touch_min_target_px, 44);
        assert_eq!(CANONICAL_WIDGET_DEFAULTS.tv_min_target_px, 64);

        let c = DensityProfile::Compact.pill_padding_px();
        let n = DensityProfile::Spacious.pill_padding_px();
        let f = DensityProfile::Comfortable.pill_padding_px();
        assert!(c.badge_px < n.badge_px && n.badge_px < f.badge_px);
        assert!(c.chip_px < n.chip_px && n.chip_px < f.chip_px);
        assert!(c.btn_px < n.btn_px && n.btn_px < f.btn_px);
        assert!(c.hero_btn_px < n.hero_btn_px && n.hero_btn_px < f.hero_btn_px);
        assert_eq!(ThemePolarityMode::default(), ThemePolarityMode::System);
        assert_eq!(ThemePolarityMode::System.as_str(), "system");
        assert_eq!(ThemePolarityMode::System.cycle(), ThemePolarityMode::Light);
        assert_eq!(ThemePolarityMode::Light.cycle(), ThemePolarityMode::Dark);
        assert_eq!(ThemePolarityMode::Dark.cycle(), ThemePolarityMode::System);
        assert!(ThemePolarityMode::System.resolve_prefers_light(true));
        assert!(!ThemePolarityMode::System.resolve_prefers_light(false));
    }

    #[test]
    fn thread_timeline_clamps_large_scroll_offset_without_wrapping() {
        let cards = vec![
            ThreadCard {
                turn_id: 1,
                kind: ThreadCardKind::Prompt,
                title: "First".to_owned(),
                body: String::new(),
                provenance: None,
            },
            ThreadCard {
                turn_id: 2,
                kind: ThreadCardKind::Prompt,
                title: "Second".to_owned(),
                body: String::new(),
                provenance: None,
            },
        ];
        let mut timeline =
            ThreadTimelineWidget::new(9, "Thread", WorkspaceKind::ThreadFirst, cards, 64);
        timeline.viewport = VirtualViewport::from_line_heights(&[u32::MAX - 128, 64], 64);
        timeline
            .viewport
            .set_scroll_y(timeline.viewport.max_scroll_y_px());
        let mut list = SrxDisplayList::new();
        let painted = timeline
            .paint(Rect::new(0, 10, 400, 64), SbcThemeId::SharbhDark, &mut list)
            .unwrap_or_else(|e| panic!("paint failed: {e}"));
        assert_eq!(painted, 1);
    }
}
