//! Bounded keyboard and pointer [`SplitDivider`] control (`ADR-0010`, `M3B` Batch 6).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};
use pn_layout::FlexDirection;

use crate::primitives::{PaintContext, PointerCapture, SplitRatioKernel, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for splitter labels.
pub const MAX_SPLITTER_LABEL_BYTES: usize = 128;

/// Default keyboard ratio step in basis points (`5%`).
pub const DEFAULT_SPLITTER_STEP_BP: u16 = 500;

/// Minimum allowed keyboard ratio step in basis points (`0.5%`).
pub const MIN_SPLITTER_STEP_BP: u16 = 50;

/// Maximum allowed keyboard ratio step in basis points (`25%`).
pub const MAX_SPLITTER_STEP_BP: u16 = 2_500;

fn sanitize_splitter_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SPLITTER_LABEL_BYTES {
        let mut end = MAX_SPLITTER_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Interactive split-pane divider wrapping [`SplitRatioKernel`] (`A11yRole::Splitter`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDivider {
    widget_id: WidgetId,
    label: String,
    direction: FlexDirection,
    gap_px: u32,
    step_bp: u16,
    kernel: SplitRatioKernel,
    capture: PointerCapture,
    disabled: bool,
    focused: bool,
    dragging: bool,
}

impl SplitDivider {
    /// Creates a [`SplitDivider`] clamped to `SplitRatioKernel::MIN_RATIO_BP..=MAX_RATIO_BP`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        direction: FlexDirection,
        ratio_bp: u16,
        gap_px: u32,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_splitter_label(&label.into()),
            direction,
            gap_px,
            step_bp: DEFAULT_SPLITTER_STEP_BP,
            kernel: SplitRatioKernel::new(direction, ratio_bp, gap_px),
            capture: PointerCapture::new(),
            disabled: false,
            focused: false,
            dragging: false,
        }
    }

    /// Configures keyboard step size clamped to `MIN_SPLITTER_STEP_BP..=MAX_SPLITTER_STEP_BP`.
    #[must_use]
    pub const fn with_step_bp(mut self, step_bp: u16) -> Self {
        self.step_bp = if step_bp < MIN_SPLITTER_STEP_BP {
            MIN_SPLITTER_STEP_BP
        } else if step_bp > MAX_SPLITTER_STEP_BP {
            MAX_SPLITTER_STEP_BP
        } else {
            step_bp
        };
        self
    }

    /// Disables keyboard and pointer adjustment when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the committed ratio in basis points.
    #[must_use]
    pub const fn ratio_bp(&self) -> u16 {
        self.kernel.ratio_bp()
    }

    /// Returns the effective ratio (preview while dragging, committed otherwise).
    #[must_use]
    pub const fn effective_ratio_bp(&self) -> u16 {
        self.kernel.effective_ratio_bp()
    }

    /// Returns the split axis.
    #[must_use]
    pub const fn direction(&self) -> FlexDirection {
        self.direction
    }

    /// Reports whether a pointer drag is active.
    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Reports whether adjustment is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this divider holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates and commits the ratio, clamped to `SplitRatioKernel` bounds.
    pub fn set_ratio_bp(&mut self, ratio_bp: u16) {
        self.kernel.set_preview_bp(ratio_bp);
        let _ = self.kernel.commit_preview();
    }

    /// Cancels any uncommitted pointer drag preview.
    pub fn revert_drag(&mut self) {
        self.kernel.revert_preview();
        let _ = self.capture.cancel();
        self.dragging = false;
    }

    /// Computes `[first_pane, second_pane]` rectangles inside `container`.
    #[must_use]
    pub fn layout(&self, container: Rect) -> [Rect; 2] {
        self.kernel.layout(container)
    }

    /// Computes the divider handle rectangle separating the two panes inside `container`.
    #[must_use]
    pub fn divider_rect(&self, container: Rect) -> Rect {
        if container.width == 0 || container.height == 0 {
            return Rect::new(container.x, container.y, 0, 0);
        }
        let [first, _] = self.kernel.layout(container);
        let thickness = self.gap_px.max(4);
        match self.direction {
            FlexDirection::Row => {
                let off = i32::try_from(first.width).unwrap_or(i32::MAX);
                let x = first.x.saturating_add(off);
                let right = container
                    .x
                    .saturating_add(i32::try_from(container.width).unwrap_or(i32::MAX));
                let avail = right.saturating_sub(x).max(0) as u32;
                let w = if avail == 0 {
                    thickness.min(container.width)
                } else {
                    thickness.min(avail)
                };
                let draw_x = if avail == 0 {
                    right.saturating_sub(i32::try_from(w).unwrap_or(0))
                } else {
                    x
                };
                Rect::new(draw_x, container.y, w, container.height)
            }
            FlexDirection::Column => {
                let off = i32::try_from(first.height).unwrap_or(i32::MAX);
                let y = first.y.saturating_add(off);
                let bottom = container
                    .y
                    .saturating_add(i32::try_from(container.height).unwrap_or(i32::MAX));
                let avail = bottom.saturating_sub(y).max(0) as u32;
                let h = if avail == 0 {
                    thickness.min(container.height)
                } else {
                    thickness.min(avail)
                };
                let draw_y = if avail == 0 {
                    bottom.saturating_sub(i32::try_from(h).unwrap_or(0))
                } else {
                    y
                };
                Rect::new(container.x, draw_y, container.width, h)
            }
        }
    }

    fn ratio_from_pointer(&self, container: Rect, x: i32, y: i32) -> u16 {
        let (origin, span, pos) = match self.direction {
            FlexDirection::Row => (container.x, container.width, x),
            FlexDirection::Column => (container.y, container.height, y),
        };
        if span == 0 {
            return self.kernel.ratio_bp();
        }
        let rel = i64::from(pos).saturating_sub(i64::from(origin)).max(0) as u64;
        let denom = u64::from(span);
        let bp = rel.saturating_mul(10_000) / denom;
        bp.clamp(
            u64::from(SplitRatioKernel::MIN_RATIO_BP),
            u64::from(SplitRatioKernel::MAX_RATIO_BP),
        ) as u16
    }

    fn adjust_by(&mut self, delta: i32) -> WidgetAction {
        let prev = self.kernel.ratio_bp();
        let next = i32::from(prev).saturating_add(delta).clamp(
            i32::from(SplitRatioKernel::MIN_RATIO_BP),
            i32::from(SplitRatioKernel::MAX_RATIO_BP),
        ) as u16;
        if next == prev {
            return WidgetAction::None;
        }
        self.set_ratio_bp(next);
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: usize::from(next),
        }
    }

    fn formatted_aria_label(&self) -> String {
        let pct = self.effective_ratio_bp() / 100;
        if self.label.is_empty() {
            format!("Splitter ({pct}%)")
        } else {
            format!("{} ({pct}%)", self.label)
        }
    }

    /// Handles normalized keyboard, focus, and pointer drag events.
    pub fn handle_event(&mut self, event: &WidgetEvent, container: Rect) -> WidgetAction {
        match event {
            WidgetEvent::FocusChanged { focused } => {
                let now_focused = *focused == Some(self.widget_id);
                let had_drag = self.dragging;
                if !now_focused && had_drag {
                    self.revert_drag();
                }
                let changed = self.focused != now_focused || had_drag;
                self.focused = now_focused;
                if changed {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::PointerDown {
                x,
                y,
                button: PointerButton::Primary,
                ..
            } if !self.disabled => {
                let rect = self.divider_rect(container);
                if rect.contains(*x, *y) {
                    self.capture
                        .begin(self.widget_id, PointerButton::Primary, *x, *y);
                    self.dragging = true;
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::PointerMove { x, y, .. } if self.dragging && !self.disabled => {
                let _ = self.capture.update_move(*x, *y);
                let next_bp = self.ratio_from_pointer(container, *x, *y);
                self.kernel.set_preview_bp(next_bp);
                WidgetAction::Redraw
            }
            WidgetEvent::PointerUp { x, y, .. } if self.dragging => {
                let _ = self.capture.end();
                self.dragging = false;
                if self.disabled {
                    self.kernel.revert_preview();
                    return WidgetAction::Redraw;
                }
                let next_bp = self.ratio_from_pointer(container, *x, *y);
                self.kernel.set_preview_bp(next_bp);
                let committed = self.kernel.commit_preview();
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: usize::from(committed),
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                let step = i32::from(self.step_bp);
                match (self.direction, key) {
                    (FlexDirection::Row, WidgetKey::Left)
                    | (FlexDirection::Column, WidgetKey::Up) => self.adjust_by(-step),
                    (FlexDirection::Row, WidgetKey::Right)
                    | (FlexDirection::Column, WidgetKey::Down) => self.adjust_by(step),
                    (_, WidgetKey::Home) => {
                        let prev = self.kernel.ratio_bp();
                        self.set_ratio_bp(SplitRatioKernel::MIN_RATIO_BP);
                        if prev == SplitRatioKernel::MIN_RATIO_BP {
                            WidgetAction::None
                        } else {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: usize::from(SplitRatioKernel::MIN_RATIO_BP),
                            }
                        }
                    }
                    (_, WidgetKey::End) => {
                        let prev = self.kernel.ratio_bp();
                        self.set_ratio_bp(SplitRatioKernel::MAX_RATIO_BP);
                        if prev == SplitRatioKernel::MAX_RATIO_BP {
                            WidgetAction::None
                        } else {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: usize::from(SplitRatioKernel::MAX_RATIO_BP),
                            }
                        }
                    }
                    (_, WidgetKey::Escape) if self.dragging => {
                        self.revert_drag();
                        WidgetAction::Redraw
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits divider fill, non-color grip, focus rule, hit entry, and `Splitter` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = if self.dragging {
            swatches.accent
        } else if self.focused && !self.disabled {
            tokens.focus_ring
        } else {
            swatches.border
        };
        let fg = if self.disabled {
            tokens.disabled_fg
        } else {
            swatches.fg_primary
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let grip = match self.direction {
            FlexDirection::Row => "|||",
            FlexDirection::Column => "===",
        };
        let inner_w = bounds.width.saturating_sub(2);
        if inner_w > 0 && bounds.height >= cell_h {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let text_y = bounds.y.saturating_add(
                i32::try_from(bounds.height.saturating_sub(cell_h) / 2).unwrap_or(0),
            );
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(1), text_y, inner_w, cell_h),
                cols,
                1,
                fg,
                bg,
                grip,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::Chrome, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            let pct = self.effective_ratio_bp() / 100;
            let label = self.formatted_aria_label();
            let val = format!("{pct}%");
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Splitter,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &label,
                &val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for SplitDivider {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Splitter
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
