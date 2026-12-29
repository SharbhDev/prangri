//! Twelve-column [`BentoGrid`] spotlight card composite (`ADR-0010`, `M3B` Batch 12).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::{GaugeTone, validate_safe_href};
use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on cards retained inside one [`BentoGrid`].
pub const MAX_BENTO_CARDS: usize = 12;

/// Hard upper bound on UTF-8 bytes retained for bento text fields.
pub const MAX_BENTO_TEXT_BYTES: usize = 160;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_BENTO_TEXT_BYTES {
        let mut end = MAX_BENTO_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn normalize_span(span: u8) -> u8 {
    match span {
        4 => 4,
        8 => 8,
        12 => 12,
        _ => 6,
    }
}

/// Single card inside [`BentoGrid`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BentoCard {
    pub id: u64,
    pub span: u8,
    pub eyebrow: String,
    pub title: String,
    pub body: String,
    pub foot: Option<String>,
    pub href: Option<String>,
    pub tone: GaugeTone,
}

impl BentoCard {
    /// Creates a sanitized [`BentoCard`] with normalized 12-column span.
    #[must_use]
    pub fn new(
        id: u64,
        span: u8,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            span: normalize_span(span),
            eyebrow: sanitize_bounded(&eyebrow.into()),
            title: sanitize_bounded(&title.into()),
            body: sanitize_bounded(&body.into()),
            foot: None,
            href: None,
            tone,
        }
    }

    /// Attaches a sanitized footer line.
    #[must_use]
    pub fn with_foot(mut self, foot: impl Into<String>) -> Self {
        self.foot = Some(sanitize_bounded(&foot.into()));
        self
    }

    /// Attaches a scheme-validated navigation target.
    #[must_use]
    pub fn with_href(mut self, href: impl AsRef<str>) -> Self {
        self.href = validate_safe_href(href.as_ref());
        self
    }
}

/// Keyboard-navigable 12-column spotlight card grid (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BentoGrid {
    widget_id: WidgetId,
    label: String,
    cards: Vec<BentoCard>,
    active: usize,
    focused: bool,
}

impl BentoGrid {
    /// Creates a [`BentoGrid`] capped at `MAX_BENTO_CARDS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, mut cards: Vec<BentoCard>) -> Self {
        cards.truncate(MAX_BENTO_CARDS);
        for c in &mut cards {
            c.span = normalize_span(c.span);
            c.eyebrow = sanitize_bounded(&c.eyebrow);
            c.title = sanitize_bounded(&c.title);
            c.body = sanitize_bounded(&c.body);
            c.foot = c.foot.as_deref().map(sanitize_bounded);
            c.href = c.href.as_deref().and_then(validate_safe_href);
        }
        Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            cards,
            active: 0,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained cards.
    #[must_use]
    pub fn cards(&self) -> &[BentoCard] {
        &self.cards
    }

    /// Returns the active card index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        match event {
            WidgetEvent::FocusChanged { focused } => {
                let now_focused = *focused == Some(self.widget_id);
                let changed = self.focused != now_focused;
                self.focused = now_focused;
                if changed {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused && !modifiers.ctrl && !modifiers.alt && !modifiers.meta =>
            {
                let count = self.cards.len();
                if count == 0 {
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Right | WidgetKey::Down if self.active + 1 < count => {
                        self.active += 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Left | WidgetKey::Up if self.active > 0 => {
                        self.active -= 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if self.active != 0 => {
                        self.active = 0;
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if self.active + 1 != count => {
                        self.active = count - 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        let card_id = self.cards[self.active].id;
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: card_id as usize,
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits 12-column packed cards and `Region`/`Button` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));

        // Pack cards into rows of up to 12 columns.
        let mut rows: Vec<Vec<(usize, &BentoCard)>> = Vec::new();
        let mut row_span = 0u8;
        for (idx, card) in self.cards.iter().enumerate() {
            if rows.is_empty() || row_span + card.span > 12 {
                rows.push(Vec::new());
                row_span = 0;
            }
            if let Some(last) = rows.last_mut() {
                last.push((idx, card));
                row_span += card.span;
            }
        }

        let row_count = rows.len().max(1) as u32;
        let row_gap = if row_count > 1 && bounds.height > row_count * 4 {
            2u32
        } else {
            0
        };
        let row_h = bounds
            .height
            .saturating_sub(row_gap.saturating_mul(row_count.saturating_sub(1)))
            / row_count;
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut aria_cards: Vec<(usize, Rect, &BentoCard)> = Vec::new();

        for (r_idx, row) in rows.iter().enumerate() {
            let ry = bounds.y.saturating_add(
                i32::try_from((r_idx as u32).saturating_mul(row_h.saturating_add(row_gap)))
                    .unwrap_or(i32::MAX),
            );
            let avail_i32 = bottom.saturating_sub(ry);
            if avail_i32 <= 0 {
                break;
            }
            let rh = if r_idx + 1 == rows.len() {
                avail_i32 as u32
            } else {
                row_h.min(avail_i32 as u32)
            };
            let mut col_used = 0u32;
            for (c_pos, (idx, card)) in row.iter().enumerate() {
                let cx = bounds.x.saturating_add(
                    i32::try_from((u64::from(bounds.width) * u64::from(col_used)) / 12)
                        .unwrap_or(i32::MAX),
                );
                col_used = (col_used + u32::from(card.span)).min(12);
                let next_x = if c_pos + 1 == row.len() {
                    bounds
                        .x
                        .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
                } else {
                    bounds.x.saturating_add(
                        i32::try_from((u64::from(bounds.width) * u64::from(col_used)) / 12)
                            .unwrap_or(i32::MAX),
                    )
                };
                let cw = next_x.saturating_sub(cx).max(0) as u32;
                if cw == 0 || rh == 0 {
                    continue;
                }
                let card_rect = Rect::new(cx, ry, cw, rh);
                let is_active = self.focused && *idx == self.active;
                let border = if is_active {
                    tokens.focus_ring
                } else {
                    swatches.border
                };
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: card_rect,
                    color_argb: swatches.bg_recessed,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                    border_width_px: 1,
                    border_argb: border,
                })?;
                let inner_w = cw.saturating_sub(6);
                if inner_w > 0 {
                    let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                    let card_bottom = ry.saturating_add(i32::try_from(rh).unwrap_or(i32::MAX));
                    let ty = ry.saturating_add(2);
                    if ty < card_bottom {
                        let th = cell_h.min(card_bottom.saturating_sub(ty) as u32);
                        let hdr = format!("{} {}", card.tone.tag(), card.title);
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(cx.saturating_add(3), ty, inner_w, th),
                            cols,
                            1,
                            swatches.fg_primary,
                            swatches.bg_recessed,
                            &hdr,
                        )?;
                        let by =
                            ty.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(0));
                        if by < card_bottom {
                            let bh = cell_h.min(card_bottom.saturating_sub(by) as u32);
                            let _ = ctx.push_glyph_slab_text(
                                Rect::new(cx.saturating_add(3), by, inner_w, bh),
                                cols,
                                1,
                                swatches.fg_muted,
                                bg,
                                &card.body,
                            )?;
                        }
                    }
                }
                aria_cards.push((*idx, card_rect, *card));
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, rect, card) in aria_cards {
                let mut cflags = A11yStateFlags::default();
                if self.focused && idx == self.active {
                    cflags = cflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    rect,
                    cflags,
                    A11yLivePoliteness::Off,
                    &card.title,
                    card.href.as_deref().unwrap_or(""),
                    &card.eyebrow,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for BentoGrid {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
