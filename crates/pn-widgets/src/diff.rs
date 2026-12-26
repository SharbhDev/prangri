//! Virtualized unified diff widget with non-color CVD sigils (`+`, `-`, `@`).

use pn_core::{
    A11yNodeSpec, A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, theme_swatches};

use crate::viewport::{SCROLLBAR_WIDTH_PX, VirtualViewport};

/// Classification of one row inside a unified diff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
    HunkHeader,
}

impl DiffLineKind {
    /// Non-color sigil character ensuring CVD-safe distinction without hue reliance.
    #[must_use]
    pub const fn sigil(self) -> char {
        match self {
            Self::Context => ' ',
            Self::Added => '+',
            Self::Removed => '-',
            Self::HunkHeader => '@',
        }
    }
}

/// One row displayed by [`UnifiedDiffWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

/// Aggregate counts computed across all rows of a [`UnifiedDiffWidget`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffSummary {
    pub additions: usize,
    pub deletions: usize,
    pub hunks: usize,
}

/// Semantic review priority tier for one diff file section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiffHunkRisk {
    High,
    Normal,
    Boilerplate,
}

impl DiffHunkRisk {
    /// Short uppercase display label for review headers.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::High => "HIGH",
            Self::Normal => "STD",
            Self::Boilerplate => "AUTO-FOLD",
        }
    }
}

fn contains_unsafe_keyword(text: &str) -> bool {
    let bytes = text.as_bytes();
    let needle = "unsafe";
    let mut offset = 0usize;
    while let Some(rel) = text[offset..].find(needle) {
        let start = offset + rel;
        let end = start + needle.len();
        let prev_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let next_ok = bytes
            .get(end)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'{');
        if prev_ok && next_ok {
            return true;
        }
        offset = end;
    }
    false
}

/// Classifies a diff hunk into `High`, `Normal`, or `Boilerplate` for risk-first review.
#[must_use]
pub fn classify_hunk_risk(path: &str, text: &str) -> DiffHunkRisk {
    let lower = path.replace('\\', "/").to_ascii_lowercase();
    let high_path = lower.ends_with(".cedar")
        || lower.contains("security")
        || lower.contains("policy")
        || lower.contains("auth")
        || lower.contains("crypto")
        || lower.contains("sandbox")
        || lower.contains(".github/workflows/")
        || lower.ends_with("cargo.toml")
        || lower.ends_with("deny.toml")
        || lower.ends_with("containerfile")
        || lower.ends_with("dockerfile");
    let high_text = contains_unsafe_keyword(text)
        || text.contains("BypassSandbox")
        || text.contains("0.0.0.0")
        || text.contains("permit(")
        || text.contains("forbid(");
    if high_path || high_text {
        return DiffHunkRisk::High;
    }
    let is_boilerplate = lower.ends_with("cargo.lock")
        || lower.ends_with("package-lock.json")
        || lower.ends_with("pnpm-lock.yaml")
        || lower.ends_with("yarn.lock")
        || lower.ends_with(".min.js")
        || lower.ends_with(".min.css")
        || lower.ends_with(".snap")
        || lower.contains("/generated/")
        || lower.starts_with("generated/")
        || lower.contains("/dist/")
        || lower.starts_with("dist/");
    if is_boilerplate {
        DiffHunkRisk::Boilerplate
    } else {
        DiffHunkRisk::Normal
    }
}

/// One file section inside a risk-sorted [`UnifiedDiffWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffFileSection {
    pub path: String,
    pub lines: Vec<DiffLine>,
    pub risk: DiffHunkRisk,
    pub folded: bool,
}

impl DiffFileSection {
    /// Creates a file section, classifies its risk tier, and auto-folds boilerplate.
    #[must_use]
    pub fn new(path: impl Into<String>, lines: Vec<DiffLine>) -> Self {
        let path = path.into();
        let mut joined = String::new();
        for (idx, line) in lines.iter().enumerate() {
            if idx > 0 {
                joined.push('\n');
            }
            joined.push_str(&line.text);
        }
        let risk = classify_hunk_risk(&path, &joined);
        let folded = risk == DiffHunkRisk::Boilerplate;
        Self {
            path,
            lines,
            risk,
            folded,
        }
    }
}

fn clamp_i64_to_i32(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

const fn is_bidi_or_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_display_text(raw: &str) -> String {
    raw.chars()
        .filter_map(|ch| {
            if is_bidi_or_invisible(ch) {
                None
            } else if ch.is_control() {
                Some(' ')
            } else {
                Some(ch)
            }
        })
        .collect()
}

fn sanitize_a11y_label(raw: impl Into<String>) -> String {
    raw.into()
        .chars()
        .filter(|&ch| !ch.is_control() && !is_bidi_or_invisible(ch))
        .collect()
}

fn flatten_sections(sections: &[DiffFileSection]) -> Vec<DiffLine> {
    let mut out = Vec::new();
    for section in sections {
        let suffix = if section.folded { " [folded]" } else { "" };
        let clean_path = sanitize_display_text(&section.path);
        out.push(DiffLine {
            kind: DiffLineKind::HunkHeader,
            old_line: None,
            new_line: None,
            text: format!(
                "[{}] {} ({} lines){suffix}",
                section.risk.label(),
                clean_path,
                section.lines.len()
            ),
        });
        if !section.folded {
            out.extend(section.lines.iter().cloned());
        }
    }
    out
}

/// Retained unified diff viewer backed by [`VirtualViewport`].
#[derive(Clone, Debug)]
pub struct UnifiedDiffWidget {
    a11y_id: u64,
    label: String,
    sections: Vec<DiffFileSection>,
    lines: Vec<DiffLine>,
    viewport_h_px: u32,
    viewport: VirtualViewport,
}

impl UnifiedDiffWidget {
    /// Creates a unified diff viewer with uniform `16 px` rows.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        lines: Vec<DiffLine>,
        viewport_h_px: u32,
    ) -> Self {
        let viewport = VirtualViewport::uniform(lines.len(), GLYPH_HEIGHT as u32, viewport_h_px);
        Self {
            a11y_id,
            label: sanitize_a11y_label(label),
            sections: Vec::new(),
            lines,
            viewport_h_px,
            viewport,
        }
    }

    /// Creates a risk-sorted unified diff viewer that auto-folds boilerplate sections.
    #[must_use]
    pub fn from_sections(
        a11y_id: u64,
        label: impl Into<String>,
        mut sections: Vec<DiffFileSection>,
        viewport_h_px: u32,
    ) -> Self {
        sections.sort_by_key(|s| s.risk);
        let lines = flatten_sections(&sections);
        let viewport = VirtualViewport::uniform(lines.len(), GLYPH_HEIGHT as u32, viewport_h_px);
        Self {
            a11y_id,
            label: sanitize_a11y_label(label),
            sections,
            lines,
            viewport_h_px,
            viewport,
        }
    }

    /// Borrows the risk-sorted file sections.
    #[must_use]
    pub fn sections(&self) -> &[DiffFileSection] {
        &self.sections
    }

    /// Borrows the currently flattened diff lines.
    #[must_use]
    pub fn lines(&self) -> &[DiffLine] {
        &self.lines
    }

    /// Counts sections in `(high, normal, boilerplate)` risk order.
    #[must_use]
    pub fn risk_counts(&self) -> (usize, usize, usize) {
        let mut high = 0usize;
        let mut normal = 0usize;
        let mut boilerplate = 0usize;
        for section in &self.sections {
            match section.risk {
                DiffHunkRisk::High => high = high.saturating_add(1),
                DiffHunkRisk::Normal => normal = normal.saturating_add(1),
                DiffHunkRisk::Boilerplate => boilerplate = boilerplate.saturating_add(1),
            }
        }
        (high, normal, boilerplate)
    }

    /// Toggles the folded state of one section and rebuilds visible diff rows.
    ///
    /// Returns the new `folded` state, or `false` when `section_idx` is out of bounds.
    pub fn toggle_section_fold(&mut self, section_idx: usize) -> bool {
        let Some(section) = self.sections.get_mut(section_idx) else {
            return false;
        };
        section.folded = !section.folded;
        let new_state = section.folded;
        self.lines = flatten_sections(&self.sections);
        self.viewport =
            VirtualViewport::uniform(self.lines.len(), GLYPH_HEIGHT as u32, self.viewport_h_px);
        new_state
    }

    /// Computes total additions, deletions, and hunk headers.
    #[must_use]
    pub fn summary(&self) -> DiffSummary {
        let mut out = DiffSummary::default();
        for line in &self.lines {
            match line.kind {
                DiffLineKind::Added => out.additions = out.additions.saturating_add(1),
                DiffLineKind::Removed => out.deletions = out.deletions.saturating_add(1),
                DiffLineKind::HunkHeader => out.hunks = out.hunks.saturating_add(1),
                DiffLineKind::Context => {}
            }
        }
        out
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

    /// Paints visible diff rows with tinted fills and non-color sigil `GlyphSlab` markers.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let swatches = theme_swatches(theme);
        let row_h = GLYPH_HEIGHT as u32;
        let content_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);

        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: bounds,
                color_argb: swatches.bg_canvas,
                radius_px: 0,
            },
        )?;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ClipPush {
                rect: bounds,
                radius_px: 0,
            },
        )?;

        let range = self.viewport.visible_range();
        let scroll_y = self.viewport.scroll_y_px();
        let mut painted = 0usize;
        let mut glyph_cursor = 0u32;

        for idx in range {
            let Some(line) = self.lines.get(idx) else {
                continue;
            };
            let Some(line_y_doc) = self.viewport.y_of_line(idx) else {
                continue;
            };
            let y_rel = i64::from(line_y_doc) - i64::from(scroll_y);
            let y = bounds.y.saturating_add(clamp_i64_to_i32(y_rel));
            let row_rect = Rect::new(bounds.x, y, content_w, row_h);
            let row_bg = diff_row_bg(theme, line.kind, cvd_safe);

            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: row_bg,
                    radius_px: 0,
                },
            )?;

            let cols = (content_w / (GLYPH_WIDTH as u32))
                .max(1)
                .min(u16::MAX as u32) as u16;
            // Include the leading non-color sigil cell (`+`, `-`, `@`, or ` `).
            let char_len = line
                .text
                .chars()
                .count()
                .saturating_add(1)
                .min(u32::MAX as usize) as u32;
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: row_h as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: row_bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: char_len,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(char_len);
            painted = painted.saturating_add(1);
        }

        list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
        self.viewport
            .emit_scrollbar(bounds, swatches.bg_recessed, swatches.border, list)?;
        Ok(painted)
    }
}

/// Returns a polarity-aware, optionally CVD-safe `0xAARRGGBB` row background for `kind`.
#[must_use]
pub const fn diff_row_bg(theme: SbcThemeId, kind: DiffLineKind, cvd_safe: bool) -> u32 {
    let swatches = theme_swatches(theme);
    match kind {
        DiffLineKind::Context => swatches.bg_canvas,
        DiffLineKind::HunkHeader => swatches.bg_recessed,
        DiffLineKind::Added => match (theme.is_dark(), cvd_safe) {
            (true, false) => 0xFF14_3320,
            (true, true) => 0xFF14_2B3B,
            (false, false) => 0xFFDC_F5E4,
            (false, true) => 0xFFDB_EEF9,
        },
        DiffLineKind::Removed => match (theme.is_dark(), cvd_safe) {
            (true, false) => 0xFF3B_1418,
            (true, true) => 0xFF3B_2414,
            (false, false) => 0xFFFC_E2E4,
            (false, true) => 0xFFFB_E9D8,
        },
    }
}

impl A11yNodeSpec for UnifiedDiffWidget {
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
    use pn_sbc::{ALL_THEMES, quantized_contrast_ratio};

    #[test]
    fn diff_row_bg_meets_wcag_contrast_across_all_44_states() {
        assert_ne!(
            diff_row_bg(SbcThemeId::SharbhLight, DiffLineKind::Added, false),
            diff_row_bg(SbcThemeId::SharbhDark, DiffLineKind::Added, false)
        );
        for theme in ALL_THEMES {
            let fg = theme_swatches(theme).fg_primary;
            let min_ratio = if theme.is_high_contrast() { 7.0 } else { 4.5 };
            for cvd_safe in [false, true] {
                for kind in [DiffLineKind::Added, DiffLineKind::Removed] {
                    let bg = diff_row_bg(theme, kind, cvd_safe);
                    let ratio = quantized_contrast_ratio(fg, bg);
                    assert!(
                        ratio >= min_ratio,
                        "{theme:?} cvd={cvd_safe} {kind:?} contrast {ratio:.2} < {min_ratio:.1}"
                    );
                }
            }
        }
    }

    #[test]
    fn high_risk_paths_and_content_cannot_hide_under_boilerplate_dirs() {
        assert_eq!(
            classify_hunk_risk("generated/exploit.rs", "+unsafe\t{ ptr::read(p) }"),
            DiffHunkRisk::High
        );
        assert_eq!(
            classify_hunk_risk("src/dist/bypass.rs", "+BypassSandbox"),
            DiffHunkRisk::High
        );
        assert_eq!(
            classify_hunk_risk("dist/override.cedar", "+permit(principal);"),
            DiffHunkRisk::High
        );
        assert_eq!(
            classify_hunk_risk(r".github\workflows\release.yml", "+run: echo hi"),
            DiffHunkRisk::High
        );
        assert_eq!(
            classify_hunk_risk("src/lib.rs", "+unsafe\n{ foo(); }"),
            DiffHunkRisk::High
        );
        assert_eq!(
            classify_hunk_risk("src/lib.rs", "+let is_unsafe_mode = false;"),
            DiffHunkRisk::Normal
        );
        assert_eq!(
            classify_hunk_risk("generated/table.rs", "+const X: u32 = 1;"),
            DiffHunkRisk::Boilerplate
        );
    }

    #[test]
    fn diff_sanitizes_labels_and_paths_and_clamps_large_scroll_offsets() {
        let diff = UnifiedDiffWidget::from_sections(
            9,
            "Diff\x1b\u{202E}\u{E0041}Pane",
            vec![DiffFileSection::new(
                "src/a\u{202E}\u{2028}\u{E0042}\nb.rs",
                vec![DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(1),
                    text: "ok".to_owned(),
                }],
            )],
            64,
        );
        assert_eq!(diff.a11y_label(), "DiffPane");
        assert!(diff.lines()[0].text.contains("src/a b.rs"));
        assert!(!diff.lines()[0].text.contains('\u{202E}'));
        assert!(!diff.lines()[0].text.contains('\u{E0042}'));
        assert_eq!(clamp_i64_to_i32(i64::from(u32::MAX)), i32::MAX);
        assert_eq!(clamp_i64_to_i32(-i64::from(u32::MAX)), i32::MIN);
    }
}
