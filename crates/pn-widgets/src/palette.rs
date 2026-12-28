//! Deterministic fuzzy-ranked command palette overlay widget.

use crate::{clamp_u32_to_i32, sanitize_a11y_label};
use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    OverlayDispatcher, OverlayPaintToken, Rect, RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, theme_swatches};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};
/// Single actionable entry listed inside [`CommandPaletteWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    pub id: u32,
    pub label: String,
    pub shortcut: String,
    pub category: String,
}

/// Match result produced by [`fuzzy_score`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoredMatch {
    pub item_idx: usize,
    pub score: i32,
}

/// Deterministic case- and accent-insensitive subsequence scorer (`wave3` Unicode parity).
///
/// Returns `Some(0)` for an empty query and `None` when `query` is not a subsequence.
/// Matches `wave3/pn_widgets` bit-for-bit across ASCII, Latin-1, Latin Extended-A,
/// combining marks, and all `15` ligatures plus thorn (`Þ`/`þ`).
#[must_use]
pub fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    if query.is_ascii() && candidate.is_ascii() {
        return fuzzy_score_ascii(query.as_bytes(), candidate.as_bytes());
    }
    fuzzy_score_unicode(query, candidate)
}

fn fuzzy_score_ascii(q_bytes: &[u8], c_bytes: &[u8]) -> Option<i32> {
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut last_match: Option<usize> = None;

    for (ci, &cb) in c_bytes.iter().enumerate() {
        if qi >= q_bytes.len() {
            break;
        }
        if cb.eq_ignore_ascii_case(&q_bytes[qi]) {
            score = score.saturating_add(10);
            if ci == 0 {
                score = score.saturating_add(15);
            } else if matches!(c_bytes[ci - 1], b'_' | b'-' | b'/' | b' ') {
                score = score.saturating_add(12);
            }
            if last_match.is_some_and(|prev| prev + 1 == ci) {
                score = score.saturating_add(8);
            }
            if last_match.is_none() {
                score = score.saturating_sub((ci.min(20)) as i32);
            }
            last_match = Some(ci);
            qi += 1;
        }
    }

    if qi == q_bytes.len() {
        Some(score)
    } else {
        None
    }
}

#[inline]
fn next_folded_char(
    chars: &mut core::str::Chars<'_>,
    buf: &mut [char; 3],
    pos: &mut u8,
    len: &mut u8,
) -> Option<char> {
    loop {
        if *pos < *len {
            let ch = buf[*pos as usize];
            *pos += 1;
            return Some(ch);
        }
        let raw = chars.next()?;
        let (folded, count) = pn_core::fold_char(raw);
        if count == 0 {
            continue;
        }
        *buf = folded;
        *pos = 1;
        *len = count;
        return Some(folded[0]);
    }
}

fn fuzzy_score_unicode(query: &str, candidate: &str) -> Option<i32> {
    let mut q_chars = query.chars();
    let mut q_buf = ['\0'; 3];
    let (mut q_pos, mut q_len) = (0u8, 0u8);
    let mut target = match next_folded_char(&mut q_chars, &mut q_buf, &mut q_pos, &mut q_len) {
        Some(ch) => ch,
        None => return Some(0),
    };

    let mut score = 0i32;
    let mut last_match_ci: Option<usize> = None;
    let mut prev_src: Option<char> = None;

    for (ci, raw_c) in candidate.chars().enumerate() {
        let (folded, count) = pn_core::fold_char(raw_c);
        if count == 0 {
            continue;
        }
        let mut matched_in_src = false;
        for &fc in &folded[..usize::from(count)] {
            if fc != target {
                continue;
            }
            score = score.saturating_add(10);
            if !matched_in_src {
                if ci == 0 {
                    score = score.saturating_add(15);
                } else if matches!(prev_src, Some('_' | '-' | '/' | ' ')) {
                    score = score.saturating_add(12);
                }
            }
            if matched_in_src || last_match_ci.is_some_and(|prev| prev + 1 == ci) {
                score = score.saturating_add(8);
            }
            if last_match_ci.is_none() {
                score = score.saturating_sub((ci.min(20)) as i32);
            }
            last_match_ci = Some(ci);
            matched_in_src = true;
            match next_folded_char(&mut q_chars, &mut q_buf, &mut q_pos, &mut q_len) {
                Some(next_q) => target = next_q,
                None => return Some(score),
            }
        }
        prev_src = Some(raw_c);
    }

    None
}

/// Retained modal command palette with deterministic ranking and wrapping selection.
#[derive(Clone, Debug)]
pub struct CommandPaletteWidget {
    a11y_id: u64,
    label: String,
    items: Vec<PaletteItem>,
    query: String,
    matches: Vec<ScoredMatch>,
    selected: usize,
    max_visible: usize,
}

impl CommandPaletteWidget {
    /// Creates a command palette initialized with all items visible.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        items: Vec<PaletteItem>,
        max_visible: usize,
    ) -> Self {
        let items: Vec<PaletteItem> = items
            .into_iter()
            .map(|item| PaletteItem {
                id: item.id,
                label: sanitize_a11y_label(&item.label),
                shortcut: sanitize_a11y_label(&item.shortcut),
                category: sanitize_a11y_label(&item.category),
            })
            .collect();
        let matches = (0..items.len())
            .map(|item_idx| ScoredMatch { item_idx, score: 0 })
            .collect();
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            items,
            query: String::new(),
            matches,
            selected: 0,
            max_visible,
        }
    }

    /// Updates the filter query, ranks matches deterministically, and resets selection to `0`.
    pub fn set_query(&mut self, query: impl Into<String>) {
        let owned = query.into();
        self.set_query_str(&owned);
    }

    /// Updates the filter query in-place, reusing retained query and match buffers.
    pub fn set_query_str(&mut self, query: &str) {
        self.query.clear();
        self.query.push_str(query);
        self.matches.clear();
        for (item_idx, item) in self.items.iter().enumerate() {
            if let Some(score) = fuzzy_score(&self.query, &item.label) {
                self.matches.push(ScoredMatch { item_idx, score });
            }
        }
        self.matches.sort_unstable_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.item_idx.cmp(&b.item_idx))
        });
        self.selected = 0;
    }

    /// Moves selection down one row, wrapping to `0` at the bottom.
    pub fn move_down(&mut self) {
        if !self.matches.is_empty() {
            self.selected = (self.selected + 1) % self.matches.len();
        }
    }

    /// Moves selection up one row, wrapping to the last row from `0`.
    pub fn move_up(&mut self) {
        if !self.matches.is_empty() {
            self.selected = if self.selected == 0 {
                self.matches.len() - 1
            } else {
                self.selected - 1
            };
        }
    }

    /// Returns the currently highlighted item, if any match exists.
    #[must_use]
    pub fn selected_item(&self) -> Option<&PaletteItem> {
        let m = self.matches.get(self.selected)?;
        self.items.get(m.item_idx)
    }

    /// Borrows the current ranked matches slice.
    #[must_use]
    pub fn matches(&self) -> &[ScoredMatch] {
        &self.matches
    }

    /// Emits overlay shadow, frame, search bar, and visible result rows through [`PaintContext`].
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        token: &OverlayPaintToken,
        ctx: &mut PaintContext<'_>,
    ) -> Result<usize, DisplayListError> {
        let theme = ctx.render().theme;
        let swatches = theme_swatches(theme);
        let row_h = (GLYPH_HEIGHT as u32).saturating_add(4);

        if theme.allows_elevation_shadow() && !ctx.is_safety_sealed() {
            ctx.push_band2_op(
                token,
                DisplayOp::ShadowRect {
                    rect: bounds,
                    spread_px: 2,
                    blur_px: 6,
                    radius_px: 0,
                    color_argb: 0x8800_0000,
                },
            )?;
        }
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: swatches.bg_recessed,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let frame_border = if theme.is_high_contrast() {
            swatches.fg_primary
        } else {
            swatches.border
        };
        ctx.push_band2_op(
            token,
            DisplayOp::HairlineRule {
                x0: bounds.x,
                y0: bounds.y,
                x1: bounds.x.saturating_add(clamp_u32_to_i32(bounds.width)),
                y1: bounds.y,
                color_argb: frame_border,
            },
        )?;

        let bar_h = row_h.min(bounds.height);
        let bar_rect = Rect::new(
            bounds.x.saturating_add(4),
            bounds.y.saturating_add(4),
            bounds.width.saturating_sub(8),
            bar_h.saturating_sub(4),
        );
        ctx.push_band2_op(
            token,
            DisplayOp::FillRect {
                rect: bar_rect,
                color_argb: swatches.bg_canvas,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.control_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let bar_bottom = bar_rect.y.saturating_add(clamp_u32_to_i32(bar_rect.height));
        ctx.push_band2_op(
            token,
            DisplayOp::HairlineRule {
                x0: bar_rect.x,
                y0: bar_bottom,
                x1: bar_rect.x.saturating_add(clamp_u32_to_i32(bar_rect.width)),
                y1: bar_bottom,
                color_argb: swatches.accent,
            },
        )?;

        let count = self.matches.len().min(self.max_visible);
        let window_start = if count == 0 || self.selected < count {
            0
        } else {
            (self.selected + 1)
                .saturating_sub(count)
                .min(self.matches.len().saturating_sub(count))
        };
        let mut painted = 0usize;

        let bounds_bottom = bounds.y.saturating_add(clamp_u32_to_i32(bounds.height));
        for (vis_idx, (match_idx, m)) in self
            .matches
            .iter()
            .enumerate()
            .skip(window_start)
            .take(count)
            .enumerate()
        {
            let vis_off = i32::try_from(vis_idx)
                .unwrap_or(i32::MAX)
                .saturating_mul(clamp_u32_to_i32(row_h));
            let y = bounds
                .y
                .saturating_add(clamp_u32_to_i32(bar_h.saturating_add(4)))
                .saturating_add(vis_off);
            if y.saturating_add(clamp_u32_to_i32(row_h)) > bounds_bottom {
                break;
            }
            let row_rect = Rect::new(
                bounds.x.saturating_add(4),
                y,
                bounds.width.saturating_sub(8),
                row_h,
            );
            let is_sel = match_idx == self.selected;
            let row_bg = if is_sel {
                swatches.accent
            } else {
                swatches.bg_recessed
            };
            let row_fg = if is_sel {
                swatches.bg_canvas
            } else {
                swatches.fg_primary
            };
            ctx.push_band2_op(
                token,
                DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: row_bg,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;

            if let Some(item) = self.items.get(m.item_idx)
                && let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&item.label)
            {
                let cols = (row_rect.width / (GLYPH_WIDTH as u32))
                    .max(1)
                    .min(u16::MAX as u32) as u16;
                ctx.push_band2_op(
                    token,
                    DisplayOp::GlyphSlab {
                        rect: row_rect,
                        cols,
                        rows: 1,
                        cell_w: GLYPH_WIDTH as u16,
                        cell_h: GLYPH_HEIGHT as u16,
                        fg_argb: row_fg,
                        bg_argb: row_bg,
                        glyph_offset,
                        glyph_len,
                    },
                )?;
            }
            painted = painted.saturating_add(1);
        }

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::Overlay, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default().with(A11yStateFlags::MODAL),
                A11yLivePoliteness::Off,
                &self.label,
                &self.query,
                "",
            );
        }

        Ok(painted)
    }

    /// Emits overlay shadow, frame, search bar, and visible result rows.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, false, 0);
        let overlays = OverlayDispatcher::new();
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
        let token = ctx.begin_band2_pass(&overlays)?;
        self.paint_with_context(bounds, &token, &mut ctx)
    }
}

impl A11yNodeSpec for CommandPaletteWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::ModalDialog
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_score_preserves_wave3_ascii_and_matches_unicode_ligatures() {
        assert_eq!(fuzzy_score("go", "git_open"), Some(47));
        assert_eq!(fuzzy_score("go", "go_top"), Some(43));
        assert!(fuzzy_score("cafe", "Café").is_some());
        assert!(fuzzy_score("strasse", "Straße").is_some());
        assert!(fuzzy_score("file", "ﬁle").is_some());
        assert!(fuzzy_score("istanbul", "İstanbul").is_some());
        assert_eq!(fuzzy_score("\u{0301}", "anything"), Some(0));
    }

    #[test]
    fn set_query_str_reuses_buffers_and_ranks_deterministically() {
        let items = vec![
            PaletteItem {
                id: 1,
                label: "Café Menu".to_owned(),
                shortcut: String::new(),
                category: "app".to_owned(),
            },
            PaletteItem {
                id: 2,
                label: "Straße Map".to_owned(),
                shortcut: String::new(),
                category: "app".to_owned(),
            },
            PaletteItem {
                id: 3,
                label: "open ﬁle".to_owned(),
                shortcut: String::new(),
                category: "fs".to_owned(),
            },
        ];
        let mut palette = CommandPaletteWidget::new(10, "Commands", items, 8);
        palette.set_query_str("cafe");
        let cap_q = palette.query.capacity();
        let cap_m = palette.matches.capacity();
        assert_eq!(palette.matches.len(), 1);
        assert_eq!(palette.matches[0].item_idx, 0);

        palette.set_query_str("file");
        assert_eq!(palette.matches.len(), 1);
        assert_eq!(palette.matches[0].item_idx, 2);
        assert_eq!(palette.query.capacity(), cap_q);
        assert_eq!(palette.matches.capacity(), cap_m);
    }

    #[test]
    fn palette_gates_shadow_rect_and_emits_focus_hairline() {
        let palette = CommandPaletteWidget::new(
            1,
            "Command Palette",
            vec![PaletteItem {
                id: 1,
                label: "Open Settings".to_owned(),
                shortcut: "Cmd+,".to_owned(),
                category: "Appearance".to_owned(),
            }],
            8,
        );
        let bounds = Rect::new(0, 0, 320, 180);

        for blocked_theme in [
            SbcThemeId::ShunyaDark,
            SbcThemeId::HcDark,
            SbcThemeId::HcLight,
        ] {
            let mut list = SrxDisplayList::new();
            let painted = palette.paint(bounds, blocked_theme, &mut list);
            assert!(painted.is_ok());
            assert!(
                !list
                    .ops()
                    .iter()
                    .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. })),
                "unexpected shadow on {blocked_theme:?}"
            );
            assert!(
                list.ops()
                    .iter()
                    .any(|t| matches!(t.op, DisplayOp::HairlineRule { .. })),
                "missing hairline on {blocked_theme:?}"
            );
        }

        let mut list = SrxDisplayList::new();
        let painted = palette.paint(bounds, SbcThemeId::SharbhDark, &mut list);
        assert!(painted.is_ok());
        assert_eq!(
            list.ops()
                .iter()
                .filter(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
                .count(),
            1
        );
    }

    #[test]
    fn palette_scrolls_visible_window_when_selected_exceeds_max_visible()
    -> Result<(), DisplayListError> {
        let items: Vec<PaletteItem> = (0u32..6)
            .map(|id| PaletteItem {
                id,
                label: format!("Item {id}"),
                shortcut: String::new(),
                category: "Test".to_owned(),
            })
            .collect();
        let mut palette = CommandPaletteWidget::new(2, "Palette", items, 3);
        for _ in 0..4 {
            palette.move_down();
        }
        assert_eq!(palette.selected_item().map(|i| i.id), Some(4));

        let swatches = theme_swatches(SbcThemeId::SharbhDark);
        let mut list = SrxDisplayList::new();
        let painted =
            palette.paint(Rect::new(0, 0, 320, 200), SbcThemeId::SharbhDark, &mut list)?;
        assert_eq!(painted, 3);
        let selected_rows = list
            .ops()
            .iter()
            .filter(|t| {
                matches!(
                    t.op,
                    DisplayOp::FillRect {
                        color_argb,
                        radius_px,
                        ..
                    } if color_argb == swatches.accent
                        && radius_px == crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px
                )
            })
            .count();
        assert_eq!(selected_rows, 1);
        Ok(())
    }

    #[test]
    fn palette_sanitizes_a11y_label_and_clamps_large_bounds_without_wrapping()
    -> Result<(), DisplayListError> {
        let palette = CommandPaletteWidget::new(
            3,
            "Cmd\x1b\u{202E}\u{2028}\u{E0041}Palette",
            vec![PaletteItem {
                id: 1,
                label: "Run".to_owned(),
                shortcut: String::new(),
                category: "Test".to_owned(),
            }],
            4,
        );
        assert_eq!(palette.a11y_label(), "CmdPalette");

        let mut list = SrxDisplayList::new();
        let painted = palette.paint(
            Rect::new(0, 10, u32::MAX, u32::MAX),
            SbcThemeId::SharbhDark,
            &mut list,
        )?;
        assert_eq!(painted, 1);
        for tagged in list.ops() {
            if let DisplayOp::HairlineRule { x0, x1, .. } = tagged.op {
                assert!(x1 >= x0, "hairline endpoint wrapped: x0={x0} x1={x1}");
            }
        }
        Ok(())
    }

    #[test]
    fn palette_sanitizes_a11y_label_and_item_fields() {
        let palette = CommandPaletteWidget::new(
            3,
            "Cmd\x1b\u{202E}Palette\u{E0041}\u{3164}",
            vec![PaletteItem {
                id: 7,
                label: "Run\u{200B}Task\u{202E}\u{E0020}".to_owned(),
                shortcut: "Ctrl\u{00AD}+K\x07".to_owned(),
                category: "Ops\u{FEFF}\nSafe".to_owned(),
            }],
            4,
        );
        assert_eq!(palette.a11y_label(), "CmdPalette");
        let item = palette.selected_item();
        assert_eq!(
            item,
            Some(&PaletteItem {
                id: 7,
                label: "RunTask".to_owned(),
                shortcut: "Ctrl+K".to_owned(),
                category: "OpsSafe".to_owned(),
            })
        );
    }

    #[test]
    fn palette_clamps_large_bounds_without_negative_wrap() -> Result<(), DisplayListError> {
        let palette = CommandPaletteWidget::new(
            4,
            "Palette",
            vec![PaletteItem {
                id: 1,
                label: "Action".to_owned(),
                shortcut: String::new(),
                category: "General".to_owned(),
            }],
            4,
        );
        let bounds = Rect::new(10, 20, u32::MAX, u32::MAX);
        let mut list = SrxDisplayList::new();
        let painted = palette.paint(bounds, SbcThemeId::SharbhDark, &mut list)?;
        assert_eq!(painted, 1);
        for tagged in list.ops() {
            if let DisplayOp::HairlineRule { x0, x1, .. } = tagged.op {
                assert!(x1 >= x0, "hairline x1={x1} wrapped below x0={x0}");
            }
        }
        Ok(())
    }
}
