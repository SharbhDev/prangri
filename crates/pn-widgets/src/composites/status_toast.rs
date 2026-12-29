//! Tickless [`StatusToastBar`] with persistent status segments and bounded toasts (`M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on persistent status segments inside [`StatusToastBar`].
pub const MAX_STATUS_SEGMENTS: usize = 12;

/// Hard upper bound on concurrent toasts retained inside [`StatusToastBar`].
pub const MAX_TOASTS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for one segment label or toast message.
pub const MAX_TOAST_BYTES: usize = 256;

fn sanitize_toast_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TOAST_BYTES {
        let mut end = MAX_TOAST_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Severity classification driving non-color markers and ARIA live politeness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastSeverity {
    #[default]
    Info,
    Pass,
    Warn,
    Fail,
}

impl ToastSeverity {
    /// Returns the non-color ASCII severity tag.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Info => "[INFO]",
            Self::Pass => "[OK]",
            Self::Warn => "[WARN]",
            Self::Fail => "[FAIL]",
        }
    }

    /// Returns the ARIA live-region politeness for this severity.
    #[must_use]
    pub const fn politeness(self) -> A11yLivePoliteness {
        match self {
            Self::Fail => A11yLivePoliteness::Assertive,
            Self::Info | Self::Pass | Self::Warn => A11yLivePoliteness::Polite,
        }
    }

    const fn color_for(self, tokens: pn_sbc::ComponentTokens) -> u32 {
        match self {
            Self::Info => tokens.status_info,
            Self::Pass => tokens.status_pass,
            Self::Warn => tokens.status_warn,
            Self::Fail => tokens.status_fail,
        }
    }
}

/// Persistent status bar segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusSegment {
    pub id: u64,
    pub label: String,
    pub severity: ToastSeverity,
}

impl StatusSegment {
    /// Creates a sanitized status segment.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, severity: ToastSeverity) -> Self {
        Self {
            id,
            label: sanitize_toast_text(&label.into()),
            severity,
        }
    }
}

/// Transient toast notification with caller-driven monotonic expiry (`0 Hz` timers).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub severity: ToastSeverity,
    pub created_ms: u64,
    pub ttl_ms: u64,
}

impl ToastItem {
    /// Creates a sanitized toast item (`ttl_ms == 0` means sticky until dismissed).
    #[must_use]
    pub fn new(
        id: u64,
        message: impl Into<String>,
        severity: ToastSeverity,
        created_ms: u64,
        ttl_ms: u64,
    ) -> Self {
        Self {
            id,
            message: sanitize_toast_text(&message.into()),
            severity,
            created_ms,
            ttl_ms,
        }
    }

    /// Reports whether this toast has expired at monotonic `now_ms`.
    #[must_use]
    pub const fn is_expired_at(&self, now_ms: u64) -> bool {
        self.ttl_ms > 0 && now_ms.saturating_sub(self.created_ms) >= self.ttl_ms
    }
}

/// Persistent status bar and tickless toast stack (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusToastBar {
    widget_id: WidgetId,
    label: String,
    segments: Vec<StatusSegment>,
    toasts: Vec<ToastItem>,
    focused: bool,
}

impl StatusToastBar {
    /// Creates a [`StatusToastBar`] capped at `MAX_STATUS_SEGMENTS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut segments: Vec<StatusSegment>,
    ) -> Self {
        segments.truncate(MAX_STATUS_SEGMENTS);
        for seg in &mut segments {
            seg.label = sanitize_toast_text(&seg.label);
        }
        Self {
            widget_id,
            label: sanitize_toast_text(&label.into()),
            segments,
            toasts: Vec::new(),
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows persistent status segments.
    #[must_use]
    pub fn segments(&self) -> &[StatusSegment] {
        &self.segments
    }

    /// Borrows currently retained toast items.
    #[must_use]
    pub fn toasts(&self) -> &[ToastItem] {
        &self.toasts
    }

    /// Reports whether this bar owns focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Pushes a toast, evicting the oldest non-`Fail` toast first when full.
    pub fn push_toast(&mut self, mut toast: ToastItem) {
        toast.message = sanitize_toast_text(&toast.message);
        if self.toasts.len() >= MAX_TOASTS {
            let evict_idx = self
                .toasts
                .iter()
                .position(|t| t.severity != ToastSeverity::Fail)
                .unwrap_or(0);
            let _ = self.toasts.remove(evict_idx);
        }
        self.toasts.push(toast);
    }

    /// Drops expired toasts using monotonic `now_ms`; safe under clock regression.
    pub fn prune_expired(&mut self, now_ms: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|t| !t.is_expired_at(now_ms));
        self.toasts.len() != before
    }

    /// Returns the earliest expiry deadline in ms for `FramePacer`, or `None` when idle.
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        self.toasts
            .iter()
            .filter(|t| t.ttl_ms > 0)
            .map(|t| t.created_ms.saturating_add(t.ttl_ms))
            .min()
    }

    /// Dismisses the newest retained toast.
    pub fn dismiss_latest(&mut self) -> bool {
        self.toasts.pop().is_some()
    }

    /// Handles normalized keyboard and focus events (`Esc` dismisses latest toast).
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused;
            self.focused = now_focused;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Escape => {
                if self.dismiss_latest() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Paints persistent status row and unsealed active toasts (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let bar_h = cell_h.min(bounds.height.max(1));
        let bar_y = bounds
            .y
            .saturating_add(i32::try_from(bounds.height.saturating_sub(bar_h)).unwrap_or(i32::MAX));
        let bar_rect = Rect::new(bounds.x, bar_y, bounds.width, bar_h);

        let sealed = ctx.is_safety_sealed();
        if !sealed {
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: bar_rect,
                color_argb: bg,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            })?;
            ctx.push_chrome_op(DisplayOp::HairlineRule {
                x0: bar_rect.x,
                y0: bar_rect.y,
                x1: bar_rect
                    .x
                    .saturating_add(i32::try_from(bar_rect.width).unwrap_or(i32::MAX)),
                y1: bar_rect.y,
                color_argb: if self.focused {
                    tokens.focus_ring
                } else {
                    tokens.status_info
                },
            })?;
        }

        let mut summary = String::new();
        let mut worst = ToastSeverity::Info;
        for (idx, seg) in self.segments.iter().enumerate() {
            if idx > 0 {
                summary.push_str(" | ");
            }
            summary.push_str(seg.severity.marker());
            summary.push(' ');
            summary.push_str(&seg.label);
            if matches!(seg.severity, ToastSeverity::Fail)
                || (matches!(seg.severity, ToastSeverity::Warn)
                    && !matches!(worst, ToastSeverity::Fail))
            {
                worst = seg.severity;
            }
        }
        let inner_w = bar_rect.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        if !sealed {
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bar_rect.x.saturating_add(2),
                    bar_rect.y,
                    inner_w,
                    bar_rect.height,
                ),
                cols,
                1,
                worst.color_for(tokens),
                bg,
                &summary,
            )?;
            let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bar_rect);
        }

        let mut drawn_toasts = Vec::new();
        if !sealed {
            let mut cursor_y = bar_rect.y;
            let top_limit = bounds.y;
            for toast in self.toasts.iter().rev() {
                if toast.is_expired_at(render.now_ms) {
                    continue;
                }
                let next_y =
                    cursor_y.saturating_sub(i32::try_from(cell_h.saturating_add(2)).unwrap_or(18));
                if next_y < top_limit {
                    break;
                }
                let tr = Rect::new(bounds.x, next_y, bounds.width, cell_h);
                if !render.flatten_shadows() {
                    ctx.push_chrome_op(DisplayOp::ShadowRect {
                        rect: tr,
                        spread_px: 1,
                        blur_px: 4,
                        radius_px: 0,
                        color_argb: 0x6600_0000,
                    })?;
                }
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: tr,
                    color_argb: bg,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let text = format!("{} {}", toast.severity.marker(), toast.message);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(tr.x.saturating_add(2), tr.y, inner_w, tr.height),
                    cols,
                    1,
                    toast.severity.color_for(tokens),
                    bg,
                    &text,
                )?;
                let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, tr);
                drawn_toasts.push((toast, tr));
                cursor_y = next_y;
            }
        }

        if let Some(aria) = ctx.aria_mut() {
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bar_rect,
                cflags,
                A11yLivePoliteness::Polite,
                &self.label,
                &summary,
                "",
            );
            for (toast, tr) in drawn_toasts {
                if toast.id == 0 {
                    continue;
                }
                let _ = aria.push_node(
                    toast.id,
                    Some(self.widget_id.0),
                    A11yRole::Status,
                    tr,
                    A11yStateFlags::default(),
                    toast.severity.politeness(),
                    toast.severity.marker(),
                    &toast.message,
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for StatusToastBar {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
