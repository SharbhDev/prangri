//! Safe [`FileDropZone`] attachment queue composite (`ADR-0010`, `M3B` Batch 9).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, is_unsafe_ui_char, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on queued files retained inside one [`FileDropZone`].
pub const MAX_DROP_FILES: usize = 32;

/// Hard upper bound on allowed extensions in one [`FileDropZone`] allowlist.
pub const MAX_DROP_EXTENSIONS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for file names and zone labels.
pub const MAX_DROP_NAME_BYTES: usize = 128;

fn sanitize_drop_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_DROP_NAME_BYTES {
        let mut end = MAX_DROP_NAME_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Formats `bytes` with pure-integer binary units (`B`, `KB`, `MB`, `GB`).
#[must_use]
pub fn format_size_bytes(bytes: u64) -> String {
    const KB: u64 = 1_024;
    const MB: u64 = 1_024 * KB;
    const GB: u64 = 1_024 * MB;
    if bytes >= GB {
        format!("{} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{} MB", bytes / MB)
    } else if bytes >= KB {
        format!("{} KB", bytes / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Rejection reason returned by [`FileDropZone::try_add_file`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropRejectReason {
    CapacityFull,
    UnsafeName,
    DisallowedExtension,
}

/// One accepted file attachment inside [`FileDropZone`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedFile {
    pub id: u64,
    pub name: String,
    pub size_bytes: u64,
}

/// Validated file attachment list rejecting traversal and unsafe names (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDropZone {
    widget_id: WidgetId,
    label: String,
    allowed_extensions: Vec<String>,
    files: Vec<DroppedFile>,
    active: usize,
    disabled: bool,
    focused: bool,
}

impl FileDropZone {
    /// Creates an empty [`FileDropZone`] accepting any safe filename.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_drop_text(&label.into()),
            allowed_extensions: Vec::new(),
            files: Vec::new(),
            active: 0,
            disabled: false,
            focused: false,
        }
    }

    /// Restricts accepted files to a case-insensitive extension allowlist (leading `.` stripped).
    #[must_use]
    pub fn with_allowed_extensions(
        mut self,
        exts: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let mut out = Vec::new();
        for ext in exts {
            if out.len() >= MAX_DROP_EXTENSIONS {
                break;
            }
            let raw = sanitize_drop_text(&ext.into());
            let trimmed = raw.trim().trim_start_matches('.').to_ascii_lowercase();
            if !trimmed.is_empty()
                && trimmed
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                && !out.contains(&trimmed)
            {
                out.push(trimmed);
            }
        }
        self.allowed_extensions = out;
        self
    }

    /// Disables file removal and activation when `true`.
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

    /// Borrows accepted files.
    #[must_use]
    pub fn files(&self) -> &[DroppedFile] {
        &self.files
    }

    /// Returns the active keyboard file index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Validates and appends a file entry, failing closed on traversal or unsafe chars.
    pub fn try_add_file(
        &mut self,
        id: u64,
        raw_name: &str,
        size_bytes: u64,
    ) -> Result<(), DropRejectReason> {
        if self.files.len() >= MAX_DROP_FILES {
            return Err(DropRejectReason::CapacityFull);
        }
        if raw_name.is_empty()
            || raw_name != raw_name.trim()
            || raw_name.len() > MAX_DROP_NAME_BYTES
            || raw_name == "."
            || raw_name.ends_with('.')
            || raw_name.contains('/')
            || raw_name.contains('\\')
            || raw_name.contains(':')
            || raw_name.contains("..")
            || raw_name
                .chars()
                .any(|c| c.is_control() || is_unsafe_ui_char(c))
        {
            return Err(DropRejectReason::UnsafeName);
        }
        if !self.allowed_extensions.is_empty() {
            let Some((stem, ext)) = raw_name.rsplit_once('.') else {
                return Err(DropRejectReason::DisallowedExtension);
            };
            if stem.is_empty() || ext.is_empty() {
                return Err(DropRejectReason::DisallowedExtension);
            }
            let ext_lower = ext.to_ascii_lowercase();
            if !self.allowed_extensions.iter().any(|a| a == &ext_lower) {
                return Err(DropRejectReason::DisallowedExtension);
            }
        }
        let clean = sanitize_drop_text(raw_name);
        if clean.is_empty() {
            return Err(DropRejectReason::UnsafeName);
        }
        self.files.push(DroppedFile {
            id,
            name: clean,
            size_bytes,
        });
        Ok(())
    }

    /// Removes the active file entry, returning `true` if one existed.
    pub fn remove_active(&mut self) -> bool {
        if self.files.is_empty() {
            return false;
        }
        let _ = self.files.remove(self.active.min(self.files.len() - 1));
        self.active = if self.files.is_empty() {
            0
        } else {
            self.active.min(self.files.len() - 1)
        };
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
                match key {
                    WidgetKey::Down if self.active + 1 < self.files.len() => {
                        self.active += 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Up if self.active > 0 => {
                        self.active -= 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if !self.files.is_empty() && self.active != 0 => {
                        self.active = 0;
                        WidgetAction::Redraw
                    }
                    WidgetKey::End
                        if !self.files.is_empty() && self.active + 1 != self.files.len() =>
                    {
                        self.active = self.files.len() - 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Backspace => {
                        if self.remove_active() {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.files.len(),
                    },
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits drop zone header, queued file rows, and `Region`/`Option` ARIA (`0` Band 2).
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

        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 && hdr_h > 0 {
            let hdr_text = format!("{} ({}/{})", self.label, self.files.len(), MAX_DROP_FILES);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(4),
                    bounds.y.saturating_add(1),
                    inner_w,
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &hdr_text,
            )?;
        }

        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let start_y = bounds
            .y
            .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX));
        if self.files.is_empty() {
            let avail_i32 = bottom.saturating_sub(start_y);
            if inner_w > 0 && avail_i32 > 0 {
                let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let th = cell_h.min(avail_i32 as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), start_y, inner_w, th),
                    cols,
                    1,
                    swatches.fg_muted,
                    bg,
                    "[Drop files or press Enter]",
                )?;
            }
        } else {
            let row_h = cell_h.saturating_add(2).max(1);
            for (idx, file) in self.files.iter().enumerate() {
                let ry = start_y.saturating_add(
                    i32::try_from((idx as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
                );
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 <= 0 {
                    break;
                }
                let rh = row_h.min(avail_i32 as u32);
                let is_active = idx == self.active && self.focused;
                let rbg = if is_active { tokens.selection_bg } else { bg };
                let rfg = if self.disabled {
                    tokens.disabled_fg
                } else if is_active {
                    tokens.selection_fg
                } else {
                    swatches.fg_primary
                };
                if inner_w > 0 {
                    let marker = if idx == self.active { ">" } else { " " };
                    let text = format!(
                        "{marker} {} ({})",
                        file.name,
                        format_size_bytes(file.size_bytes)
                    );
                    let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(4), ry, inner_w, cell_h.min(rh)),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &text,
                    )?;
                }
            }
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
            let val = format!("{} files", self.files.len());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                "",
            );
            for (idx, file) in self.files.iter().enumerate() {
                let mut fflags = A11yStateFlags::default();
                if idx == self.active {
                    fflags = fflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        fflags = fflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let size_str = format_size_bytes(file.size_bytes);
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    fflags,
                    A11yLivePoliteness::Off,
                    &file.name,
                    &size_str,
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for FileDropZone {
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
