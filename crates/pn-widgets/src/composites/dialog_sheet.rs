//! Non-safety Band-1 [`DialogSheet`] composite (`DEG-MOB-SHEET`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::{ActionItem, ActionListOrientation, ButtonBar};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on UTF-8 bytes retained for dialog title and body text.
pub const MAX_DIALOG_TEXT_BYTES: usize = 1_024;

fn sanitize_dialog_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_DIALOG_TEXT_BYTES {
        let mut end = MAX_DIALOG_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Non-safety confirmation dialog / mobile bottom sheet (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogSheet {
    widget_id: WidgetId,
    title: String,
    body: String,
    actions: ButtonBar,
    open: bool,
    focused: bool,
}

impl DialogSheet {
    /// Creates a [`DialogSheet`] wrapping a horizontal [`ButtonBar`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        body: impl Into<String>,
        actions: Vec<ActionItem>,
        open: bool,
    ) -> Self {
        let clean_title = sanitize_dialog_text(&title.into());
        let bar_id = WidgetId(synthetic_aria_child_id(widget_id.0, 1));
        Self {
            widget_id,
            body: sanitize_dialog_text(&body.into()),
            actions: ButtonBar::new(
                bar_id,
                clean_title.clone(),
                actions,
                ActionListOrientation::Horizontal,
            ),
            title: clean_title,
            open,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the sanitized dialog title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the sanitized dialog body text.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Borrows the action [`ButtonBar`].
    #[must_use]
    pub const fn actions(&self) -> &ButtonBar {
        &self.actions
    }

    /// Reports whether the dialog is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the dialog.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Reports whether this dialog owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Computes surface-adaptive sheet bounds (bottom sheet on mobile, inset card on desktop).
    #[must_use]
    pub fn sheet_rect(&self, bounds: Rect, profile: SurfaceProfile) -> Rect {
        match profile {
            SurfaceProfile::MobileTablet => {
                let h = (((u64::from(bounds.height) * 2) / 3) as u32)
                    .max(48)
                    .min(bounds.height);
                let y = bounds
                    .y
                    .saturating_add(i32::try_from(bounds.height.saturating_sub(h)).unwrap_or(0));
                Rect::new(bounds.x, y, bounds.width, h)
            }
            SurfaceProfile::Sbc512MiB | SurfaceProfile::Tv10Foot => bounds,
            SurfaceProfile::Desktop | SurfaceProfile::WebCanvas | SurfaceProfile::WebAria => {
                let pad_x = (bounds.width / 10).min(24);
                let pad_y = (bounds.height / 10).min(16);
                let w = bounds
                    .width
                    .saturating_sub(pad_x.saturating_mul(2))
                    .max(1)
                    .min(bounds.width);
                let h = bounds
                    .height
                    .saturating_sub(pad_y.saturating_mul(2))
                    .max(1)
                    .min(bounds.height);
                Rect::new(
                    bounds.x.saturating_add(i32::try_from(pad_x).unwrap_or(0)),
                    bounds.y.saturating_add(i32::try_from(pad_y).unwrap_or(0)),
                    w,
                    h,
                )
            }
        }
    }

    /// Handles normalized keyboard and focus events (`Esc` closes; delegates buttons to `ButtonBar`).
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused;
            self.focused = now_focused;
            self.actions.set_focused(now_focused);
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.open || !self.focused {
            return WidgetAction::None;
        }
        if let WidgetEvent::Key {
            key: WidgetKey::Escape,
            modifiers,
            ..
        } = event
            && !modifiers.ctrl
            && !modifiers.alt
            && !modifiers.meta
        {
            self.open = false;
            return WidgetAction::Redraw;
        }
        match self.actions.handle_event(event) {
            WidgetAction::Activated { item_index, .. } => {
                self.open = false;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index,
                }
            }
            other => other,
        }
    }

    /// Paints Band-1 dialog sheet (`0` Band 2 ops; suppressed completely when safety-sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.open || ctx.is_safety_sealed() {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let sheet = self.sheet_rect(bounds, render.metrics.profile);

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: sheet,
                spread_px: 2,
                blur_px: 6,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: sheet,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        ctx.push_chrome_op(DisplayOp::HairlineRule {
            x0: sheet.x,
            y0: sheet.y,
            x1: sheet
                .x
                .saturating_add(i32::try_from(sheet.width).unwrap_or(i32::MAX)),
            y1: sheet.y,
            color_argb: if self.focused {
                tokens.focus_ring
            } else {
                tokens.status_info
            },
        })?;

        let inner_w = sheet.width.saturating_sub(8);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let title_h = cell_h.min(sheet.height);
        let _ = ctx.push_glyph_slab_text(
            Rect::new(
                sheet.x.saturating_add(4),
                sheet.y.saturating_add(2),
                inner_w,
                title_h,
            ),
            cols,
            1,
            tokens.focus_ring,
            bg,
            &self.title,
        )?;

        let body_y = sheet
            .y
            .saturating_add(i32::try_from(title_h.saturating_add(4)).unwrap_or(i32::MAX));
        let action_h = cell_h.saturating_add(4).min(sheet.height);
        let body_avail = sheet
            .height
            .saturating_sub(title_h.saturating_add(4))
            .saturating_sub(action_h);
        if body_avail >= cell_h.min(body_avail) && body_avail > 0 {
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    sheet.x.saturating_add(4),
                    body_y,
                    inner_w,
                    cell_h.min(body_avail),
                ),
                cols,
                1,
                tokens.status_info,
                bg,
                &self.body,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, sheet);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                sheet,
                flags,
                A11yLivePoliteness::Off,
                &self.title,
                &self.body,
                "",
            );
        }

        let action_y = sheet
            .y
            .saturating_add(i32::try_from(sheet.height.saturating_sub(action_h)).unwrap_or(0));
        let action_rect = Rect::new(
            sheet.x.saturating_add(4),
            action_y,
            sheet.width.saturating_sub(8),
            action_h,
        );
        self.actions.paint(ctx, action_rect)
    }
}

impl A11yNodeSpec for DialogSheet {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.title
    }
}
