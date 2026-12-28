//! Pure-integer Gregorian [`CalendarGrid`] control (`ADR-0010`, `M3B` Batch 7).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Earliest supported Gregorian year inside [`CalendarGrid`].
pub const MIN_CALENDAR_YEAR: u16 = 1970;

/// Latest supported Gregorian year inside [`CalendarGrid`].
pub const MAX_CALENDAR_YEAR: u16 = 2100;

/// Hard upper bound on UTF-8 bytes retained for calendar labels.
pub const MAX_CALENDAR_LABEL_BYTES: usize = 128;

fn sanitize_calendar_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_CALENDAR_LABEL_BYTES {
        let mut end = MAX_CALENDAR_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Reports whether Gregorian `year` is a leap year.
#[must_use]
pub const fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// Returns the number of days in `(year, month)` (`month` clamped to `1..=12`).
#[must_use]
pub const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Returns weekday index (`0 = Sun ..= 6 = Sat`) via Sakamoto's integer algorithm.
#[must_use]
pub const fn weekday_sun0(year: u16, month: u8, day: u8) -> u8 {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = if month < 1 {
        1
    } else if month > 12 {
        12
    } else {
        month
    };
    let y = if m < 3 {
        year.saturating_sub(1) as i32
    } else {
        year as i32
    };
    let sum = y + y / 4 - y / 100 + y / 400 + OFFSETS[(m - 1) as usize] + day as i32;
    sum.rem_euclid(7) as u8
}

/// Clamped pure-integer Gregorian calendar date (`1970-01-01..=2100-12-31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    /// Creates a normalized [`CalendarDate`] clamped to valid year, month, and day bounds.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Self {
        let y = if year < MIN_CALENDAR_YEAR {
            MIN_CALENDAR_YEAR
        } else if year > MAX_CALENDAR_YEAR {
            MAX_CALENDAR_YEAR
        } else {
            year
        };
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let dim = days_in_month(y, m);
        let d = if day < 1 {
            1
        } else if day > dim {
            dim
        } else {
            day
        };
        Self {
            year: y,
            month: m,
            day: d,
        }
    }

    /// Shifts this date by `delta_days`, clamping to `MIN_CALENDAR_YEAR..=MAX_CALENDAR_YEAR`.
    #[must_use]
    pub fn add_days(self, delta_days: i32) -> Self {
        let mut cur = Self::new(self.year, self.month, self.day);
        let mut remaining = i64::from(delta_days);
        while remaining > 0 {
            let dim = days_in_month(cur.year, cur.month);
            if cur.day < dim {
                let step = remaining.min(i64::from(dim - cur.day));
                cur.day += step as u8;
                remaining -= step;
            } else if cur.month < 12 {
                cur.month += 1;
                cur.day = 1;
                remaining -= 1;
            } else if cur.year < MAX_CALENDAR_YEAR {
                cur.year += 1;
                cur.month = 1;
                cur.day = 1;
                remaining -= 1;
            } else {
                break;
            }
        }
        while remaining < 0 {
            if cur.day > 1 {
                let step = (-remaining).min(i64::from(cur.day - 1));
                cur.day -= step as u8;
                remaining += step;
            } else if cur.month > 1 {
                cur.month -= 1;
                cur.day = days_in_month(cur.year, cur.month);
                remaining += 1;
            } else if cur.year > MIN_CALENDAR_YEAR {
                cur.year -= 1;
                cur.month = 12;
                cur.day = 31;
                remaining += 1;
            } else {
                break;
            }
        }
        cur
    }

    /// Shifts this date by `delta_months`, clamping day to the target month's length.
    #[must_use]
    pub fn add_months(self, delta_months: i32) -> Self {
        let cur = Self::new(self.year, self.month, self.day);
        let total = i32::from(cur.year)
            .saturating_mul(12)
            .saturating_add(i32::from(cur.month - 1))
            .saturating_add(delta_months);
        let min_total = i32::from(MIN_CALENDAR_YEAR) * 12;
        let max_total = i32::from(MAX_CALENDAR_YEAR) * 12 + 11;
        let clamped = total.clamp(min_total, max_total);
        let y = (clamped / 12) as u16;
        let m = ((clamped % 12) + 1) as u8;
        Self::new(y, m, cur.day)
    }

    /// Formats this date as ISO `YYYY-MM-DD`.
    #[must_use]
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Keyboard-accessible Gregorian month calendar grid (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarGrid {
    widget_id: WidgetId,
    label: String,
    selected: CalendarDate,
    focused_date: CalendarDate,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled: bool,
    focused: bool,
}

impl CalendarGrid {
    /// Creates a [`CalendarGrid`] initialized to `initial`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, initial: CalendarDate) -> Self {
        let initial = CalendarDate::new(initial.year, initial.month, initial.day);
        Self {
            widget_id,
            label: sanitize_calendar_label(&label.into()),
            selected: initial,
            focused_date: initial,
            min_date: None,
            max_date: None,
            disabled: false,
            focused: false,
        }
    }

    /// Sets inclusive date bounds, normalizing inverted `(min, max)` fail-closed.
    #[must_use]
    pub fn with_bounds(
        mut self,
        min_date: Option<CalendarDate>,
        max_date: Option<CalendarDate>,
    ) -> Self {
        let min_date = min_date.map(|d| CalendarDate::new(d.year, d.month, d.day));
        let max_date = max_date.map(|d| CalendarDate::new(d.year, d.month, d.day));
        let (lo, hi) = match (min_date, max_date) {
            (Some(a), Some(b)) if a > b => (Some(b), Some(a)),
            pair => pair,
        };
        self.min_date = lo;
        self.max_date = hi;
        if let Some(min) = self.min_date {
            if self.selected < min {
                self.selected = min;
            }
            if self.focused_date < min {
                self.focused_date = min;
            }
        }
        if let Some(max) = self.max_date {
            if self.selected > max {
                self.selected = max;
            }
            if self.focused_date > max {
                self.focused_date = max;
            }
        }
        self
    }

    /// Disables keyboard navigation and selection when `true`.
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

    /// Returns the committed selected date.
    #[must_use]
    pub const fn selected(&self) -> CalendarDate {
        self.selected
    }

    /// Returns the currently focused calendar date.
    #[must_use]
    pub const fn focused_date(&self) -> CalendarDate {
        self.focused_date
    }

    /// Returns the displayed month's year.
    #[must_use]
    pub const fn view_year(&self) -> u16 {
        self.focused_date.year
    }

    /// Returns the displayed month (`1..=12`).
    #[must_use]
    pub const fn view_month(&self) -> u8 {
        self.focused_date.month
    }

    /// Reports whether `date` lies within configured `[min_date, max_date]` bounds.
    #[must_use]
    pub fn is_in_range(&self, date: CalendarDate) -> bool {
        let date = CalendarDate::new(date.year, date.month, date.day);
        if let Some(min) = self.min_date
            && date < min
        {
            return false;
        }
        if let Some(max) = self.max_date
            && date > max
        {
            return false;
        }
        true
    }

    /// Commits `date` if it lies within range.
    pub fn select_date(&mut self, date: CalendarDate) -> bool {
        let date = CalendarDate::new(date.year, date.month, date.day);
        if !self.is_in_range(date) {
            return false;
        }
        self.selected = date;
        self.focused_date = date;
        true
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
                if self.focused
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                let prev = self.focused_date;
                let next = match key {
                    WidgetKey::Left => Some(self.focused_date.add_days(-1)),
                    WidgetKey::Right => Some(self.focused_date.add_days(1)),
                    WidgetKey::Up => Some(self.focused_date.add_days(-7)),
                    WidgetKey::Down => Some(self.focused_date.add_days(7)),
                    WidgetKey::PageUp => Some(self.focused_date.add_months(-1)),
                    WidgetKey::PageDown => Some(self.focused_date.add_months(1)),
                    WidgetKey::Home => Some(CalendarDate::new(
                        self.focused_date.year,
                        self.focused_date.month,
                        1,
                    )),
                    WidgetKey::End => Some(CalendarDate::new(
                        self.focused_date.year,
                        self.focused_date.month,
                        days_in_month(self.focused_date.year, self.focused_date.month),
                    )),
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        return if self.is_in_range(self.focused_date) {
                            self.selected = self.focused_date;
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: usize::from(self.selected.day),
                            }
                        } else {
                            WidgetAction::None
                        };
                    }
                    _ => None,
                };
                if let Some(d) = next
                    && d != prev
                {
                    self.focused_date = d;
                    return WidgetAction::Redraw;
                }
                WidgetAction::None
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits month header, weekday row, 7-column integer grid, and `ListBox`/`Option` ARIA.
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
        let border = if self.focused && !self.disabled {
            tokens.focus_ring
        } else {
            swatches.border
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: border,
        })?;

        let inner_w = bounds.width.saturating_sub(8);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut cy = bounds.y.saturating_add(2);

        if inner_w > 0 && cy < bottom {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            let hdr = format!(
                "{:04}-{:02}",
                self.focused_date.year, self.focused_date.month
            );
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cy, inner_w, h),
                cols,
                1,
                swatches.accent,
                bg,
                &hdr,
            )?;
            cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
        }

        if inner_w > 0 && cy < bottom {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cy, inner_w, h),
                cols,
                1,
                swatches.fg_muted,
                bg,
                "Su Mo Tu We Th Fr Sa",
            )?;
            cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
        }

        let start_col = weekday_sun0(self.focused_date.year, self.focused_date.month, 1);
        let dim = days_in_month(self.focused_date.year, self.focused_date.month);
        let mut day = 1u8;
        let mut first_row = true;
        while day <= dim && cy < bottom && inner_w > 0 {
            let avail_i32 = bottom.saturating_sub(cy);
            if avail_i32 <= 0 {
                break;
            }
            let h = cell_h.min(avail_i32 as u32);
            let mut row = String::new();
            for col in 0..7u8 {
                if first_row && col < start_col {
                    row.push_str("   ");
                    continue;
                }
                if day > dim {
                    break;
                }
                let d = CalendarDate::new(self.focused_date.year, self.focused_date.month, day);
                let token = if !self.is_in_range(d) {
                    "-- ".to_owned()
                } else if d == self.selected {
                    format!("*{day:02}")
                } else if d == self.focused_date && self.focused {
                    format!("[{day:02}")
                } else {
                    format!("{day:02} ")
                };
                row.push_str(&token);
                day += 1;
            }
            first_row = false;
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.fg_primary
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cy, inner_w, h),
                cols,
                1,
                fg,
                bg,
                &row,
            )?;
            cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            let root_label = format!(
                "{} ({:04}-{:02})",
                self.label, self.focused_date.year, self.focused_date.month
            );
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &root_label,
                &self.selected.format_iso(),
                "",
            );
            let mut dflags = A11yStateFlags::default();
            if self.focused_date == self.selected {
                dflags = dflags.with(A11yStateFlags::SELECTED);
            }
            if self.focused {
                dflags = dflags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled || !self.is_in_range(self.focused_date) {
                dflags = dflags.with(A11yStateFlags::DISABLED);
            }
            let day_label = self.focused_date.format_iso();
            let _ = aria.push_node(
                synthetic_aria_child_id(self.widget_id.0, 1),
                Some(self.widget_id.0),
                A11yRole::Option,
                bounds,
                dflags,
                A11yLivePoliteness::Off,
                &day_label,
                "",
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for CalendarGrid {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::ListBox
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
