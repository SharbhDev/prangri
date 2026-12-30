//! Headless DOM IME textarea overlay, pull-only ARIA shadow mirror, and virtualized `Cmd+F` bridge.

use std::collections::HashMap;

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorSnapshot, OverlayDispatcher,
    is_unsafe_ui_char, scrub_k_inv_12,
};
use pn_layout::{ByteOffset, Utf16UnitOffset, byte_to_utf16_offset};

use crate::security::{IME_GRID_CSS_COLS, IME_GRID_CSS_ROWS};

/// Maximum UTF-8 characters retained in a single [`AriaLiveAnnouncement`].
pub const MAX_ARIA_ANNOUNCEMENT_CHARS: usize = 512;

/// Maximum match spans returned by [`virtualized_find`].
pub const MAX_VIRTUALIZED_FIND_MATCHES: usize = 10_000;

/// Maximum patch operations emitted by one [`WebDomBridge::sync_aria_mirror`] diff.
pub const MAX_ARIA_PATCH_OPS: usize = 2_048;

/// Maximum deduplicated nodes retained inside [`WebDomBridge`]'s shadow ARIA mirror.
pub const MAX_ARIA_MIRROR_NODES: usize = pn_core::MAX_ARIA_NODES;

const MAX_ARIA_RAW_SCAN_BYTES: usize = 16_384;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn sanitize_aria_text(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_ARIA_RAW_SCAN_BYTES);
    let cleaned: String = bounded.chars().filter(|&c| !is_unsafe_ui_char(c)).collect();
    scrub_k_inv_12(&cleaned)
        .chars()
        .take(MAX_ARIA_ANNOUNCEMENT_CHARS)
        .collect()
}

/// Maps all 17 canonical [`A11yRole`] variants to WAI-ARIA role attribute strings.
#[must_use]
pub const fn aria_role_attr(role: A11yRole) -> &'static str {
    match role {
        A11yRole::Window => "application",
        A11yRole::Pane | A11yRole::Region => "region",
        A11yRole::TextInput => "textbox",
        A11yRole::Terminal => "log",
        A11yRole::Button => "button",
        A11yRole::ListBox => "listbox",
        A11yRole::Option => "option",
        A11yRole::TabList => "tablist",
        A11yRole::Tab => "tab",
        A11yRole::TabPanel => "tabpanel",
        A11yRole::Splitter => "separator",
        A11yRole::Status => "status",
        A11yRole::SafetyBanner => "alert",
        A11yRole::ModalDialog => "alertdialog",
        A11yRole::Tile => "article",
        A11yRole::Slider => "slider",
    }
}

/// Computes a CSP-safe static CSS class string for quantized IME textarea placement.
#[must_use]
pub fn ime_grid_class(caret: CaretOverlayRect, viewport_w: u32, viewport_h: u32) -> String {
    let col = if viewport_w == 0 {
        0
    } else {
        let clamped = u64::from(caret.x_px.max(0) as u32).min(u64::from(viewport_w));
        ((clamped * (IME_GRID_CSS_COLS as u64 - 1)) / u64::from(viewport_w)) as usize
    };
    let row = if viewport_h == 0 {
        0
    } else {
        let clamped = u64::from(caret.y_px.max(0) as u32).min(u64::from(viewport_h));
        ((clamped * (IME_GRID_CSS_ROWS as u64 - 1)) / u64::from(viewport_h)) as usize
    };
    format!("pn-ime-grid pn-ime-c{col} pn-ime-r{row}")
}

/// Sanitized shadow DOM node retained by [`WebDomBridge`] for pull-only `sr-only` ARIA projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AriaShadowNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub role: A11yRole,
    pub role_attr: &'static str,
    pub label: String,
    pub value_text: String,
    pub description: String,
    pub flags: A11yStateFlags,
    pub live: A11yLivePoliteness,
    pub inert: bool,
}

/// Minimal diff operation emitted by [`WebDomBridge::sync_aria_mirror`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AriaShadowPatch {
    Upsert(AriaShadowNode),
    Remove { id: u64 },
    SetFocus { id: Option<u64> },
    SetGlobalInert { inert: bool },
}

/// Screen-space geometry for the synchronized hidden IME textarea overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaretOverlayRect {
    pub x_px: i32,
    pub y_px: i32,
    pub height_px: u32,
}

/// Synchronized state of the hidden DOM textarea used for IME placement and paste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImeTextareaState {
    pub focused: bool,
    pub preedit_active: bool,
    pub caret: CaretOverlayRect,
    pub selection_utf16_start: Utf16UnitOffset,
    pub selection_utf16_end: Utf16UnitOffset,
}

/// Match location returned by [`virtualized_find`] over the text model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub line_idx: usize,
    pub byte_start: ByteOffset,
    pub byte_end: ByteOffset,
    pub utf16_start: Utf16UnitOffset,
    pub utf16_end: Utf16UnitOffset,
}

/// Counter-keyed ARIA live announcement so repeated identical text still notifies readers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AriaLiveAnnouncement {
    pub seq: u64,
    pub text: String,
}

/// Headless semantic DOM bridge decoupled from browser APIs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebDomBridge {
    ime: ImeTextareaState,
    aria_seq: u64,
    last_announcement: Option<AriaLiveAnnouncement>,
    mirror_nodes: Vec<AriaShadowNode>,
    mirror_focus_id: Option<u64>,
    mirror_safety_inert: bool,
}

impl Default for WebDomBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl WebDomBridge {
    /// Creates a new DOM bridge with unfocused IME state and sequence `0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ime: ImeTextareaState {
                focused: false,
                preedit_active: false,
                caret: CaretOverlayRect {
                    x_px: 0,
                    y_px: 0,
                    height_px: 0,
                },
                selection_utf16_start: Utf16UnitOffset(0),
                selection_utf16_end: Utf16UnitOffset(0),
            },
            aria_seq: 0,
            last_announcement: None,
            mirror_nodes: Vec::new(),
            mirror_focus_id: None,
            mirror_safety_inert: false,
        }
    }

    /// Returns the current hidden textarea IME state.
    #[must_use]
    pub const fn ime_state(&self) -> ImeTextareaState {
        self.ime
    }

    /// Returns the last emitted ARIA live announcement, if any.
    #[must_use]
    pub fn last_announcement(&self) -> Option<&AriaLiveAnnouncement> {
        self.last_announcement.as_ref()
    }

    /// Returns the monotonic ARIA announcement counter.
    #[must_use]
    pub const fn aria_seq(&self) -> u64 {
        self.aria_seq
    }

    /// Borrows the current shadow ARIA mirror nodes.
    #[must_use]
    pub fn mirror_nodes(&self) -> &[AriaShadowNode] {
        &self.mirror_nodes
    }

    /// Returns the currently focused node ID in the ARIA shadow mirror.
    #[must_use]
    pub const fn mirror_focus_id(&self) -> Option<u64> {
        self.mirror_focus_id
    }

    /// Reports whether non-safety mirror subtrees are currently gated `inert`.
    #[must_use]
    pub const fn mirror_safety_inert(&self) -> bool {
        self.mirror_safety_inert
    }

    /// Synchronizes hidden textarea caret geometry and UTF-16 selection bounds from byte offsets.
    ///
    /// Returns `None` if `start` or `end` is out of bounds or splits a UTF-8 character boundary.
    pub fn sync_caret_selection(
        &mut self,
        line: &str,
        start: ByteOffset,
        end: ByteOffset,
        caret: CaretOverlayRect,
    ) -> Option<ImeTextareaState> {
        let u_start = byte_to_utf16_offset(line, start)?;
        let u_end = byte_to_utf16_offset(line, end)?;
        let (lo, hi) = if u_start.0 <= u_end.0 {
            (u_start, u_end)
        } else {
            (u_end, u_start)
        };
        self.ime.caret = caret;
        self.ime.selection_utf16_start = lo;
        self.ime.selection_utf16_end = hi;
        Some(self.ime)
    }

    /// Updates IME preedit composition state.
    pub fn set_preedit(&mut self, active: bool) {
        self.ime.preedit_active = active;
    }

    /// Updates focus ownership of the hidden IME textarea.
    pub fn set_focus(&mut self, focused: bool) {
        self.ime.focused = focused;
    }

    /// Emits a sanitized, bounded, counter-keyed ARIA live announcement.
    pub fn announce_live(&mut self, text: impl Into<String>) -> AriaLiveAnnouncement {
        let raw = text.into();
        self.aria_seq = self.aria_seq.saturating_add(1);
        let entry = AriaLiveAnnouncement {
            seq: self.aria_seq,
            text: sanitize_aria_text(&raw),
        };
        self.last_announcement = Some(entry.clone());
        entry
    }

    /// Emits a counter-keyed ARIA live announcement reporting stripped or redacted items.
    pub fn announce_redaction(&mut self, count: usize) -> AriaLiveAnnouncement {
        let msg = if count == 1 {
            "Redacted 1 sensitive or unsafe item".to_owned()
        } else {
            format!("Redacted {count} sensitive or unsafe items")
        };
        self.announce_live(msg)
    }

    /// Diffs a pull-only [`AriaMirrorSnapshot`] into bounded [`AriaShadowPatch`] ops.
    ///
    /// Deduplicates node IDs, bounds retained nodes to [`MAX_ARIA_MIRROR_NODES`], keeps internal mirror
    /// state synchronized with emitted patches under [`MAX_ARIA_PATCH_OPS`], and gates `inert`
    /// strictly on `overlays.has_active_unminimized_safety_modal()`.
    pub fn sync_aria_mirror(
        &mut self,
        snapshot: &AriaMirrorSnapshot,
        overlays: &OverlayDispatcher,
    ) -> Vec<AriaShadowPatch> {
        let safety_modal_active = overlays.has_active_unminimized_safety_modal();
        let cap = snapshot.nodes.len().min(MAX_ARIA_MIRROR_NODES);
        let mut desired_nodes: Vec<AriaShadowNode> = Vec::with_capacity(cap);
        let mut desired_index: HashMap<u64, usize> = HashMap::with_capacity(cap);
        for n in &snapshot.nodes {
            if n.id == 0 {
                continue;
            }
            let is_safety = matches!(n.role, A11yRole::SafetyBanner | A11yRole::ModalDialog);
            let inert =
                (!is_safety && safety_modal_active) || n.flags.contains(A11yStateFlags::INERT);
            let flags = if inert || n.flags.contains(A11yStateFlags::DISABLED) {
                n.flags.without(A11yStateFlags::FOCUSED)
            } else {
                n.flags
            };
            let node = AriaShadowNode {
                id: n.id,
                parent_id: n.parent_id,
                role: n.role,
                role_attr: aria_role_attr(n.role),
                label: sanitize_aria_text(&n.label),
                value_text: sanitize_aria_text(&n.value_text),
                description: sanitize_aria_text(&n.description),
                flags,
                live: n.live,
                inert,
            };
            if let Some(&slot) = desired_index.get(&node.id) {
                desired_nodes[slot] = node;
            } else if desired_nodes.len() < MAX_ARIA_MIRROR_NODES {
                let slot = desired_nodes.len();
                desired_index.insert(node.id, slot);
                desired_nodes.push(node);
            }
        }

        let next_focus_id = snapshot.focus_node_id.filter(|id| {
            desired_index.get(id).is_some_and(|&slot| {
                !desired_nodes[slot].inert
                    && !desired_nodes[slot].flags.contains(A11yStateFlags::DISABLED)
            })
        });
        let prev_by_id: HashMap<u64, usize> = self
            .mirror_nodes
            .iter()
            .enumerate()
            .map(|(idx, n)| (n.id, idx))
            .collect();

        let mut patches = Vec::new();
        if safety_modal_active != self.mirror_safety_inert && patches.len() < MAX_ARIA_PATCH_OPS {
            patches.push(AriaShadowPatch::SetGlobalInert {
                inert: safety_modal_active,
            });
            self.mirror_safety_inert = safety_modal_active;
        }
        let focus_insert_idx = patches.len();
        let reserve_focus_slot = next_focus_id != self.mirror_focus_id
            || self
                .mirror_focus_id
                .is_some_and(|id| !desired_index.contains_key(&id));
        let node_op_limit = MAX_ARIA_PATCH_OPS.saturating_sub(usize::from(reserve_focus_slot));

        let mut retained_removed = Vec::new();
        for prev in &self.mirror_nodes {
            if !desired_index.contains_key(&prev.id) {
                if patches.len() < node_op_limit {
                    patches.push(AriaShadowPatch::Remove { id: prev.id });
                } else {
                    retained_removed.push(prev.clone());
                }
            }
        }

        let mut applied_nodes = Vec::with_capacity(desired_nodes.len());
        for next in desired_nodes {
            let prev_node = prev_by_id
                .get(&next.id)
                .and_then(|&idx| self.mirror_nodes.get(idx));
            if prev_node == Some(&next) {
                applied_nodes.push(next);
            } else if patches.len() < node_op_limit {
                patches.push(AriaShadowPatch::Upsert(next.clone()));
                applied_nodes.push(next);
            } else if let Some(prev) = prev_node {
                applied_nodes.push(prev.clone());
            }
        }
        applied_nodes.extend(retained_removed);

        let effective_focus_id = next_focus_id.filter(|id| {
            applied_nodes
                .iter()
                .any(|n| n.id == *id && !n.inert && !n.flags.contains(A11yStateFlags::DISABLED))
        });
        if effective_focus_id != self.mirror_focus_id && patches.len() < MAX_ARIA_PATCH_OPS {
            patches.insert(
                focus_insert_idx,
                AriaShadowPatch::SetFocus {
                    id: effective_focus_id,
                },
            );
            self.mirror_focus_id = effective_focus_id;
        }

        self.mirror_nodes = applied_nodes;
        patches
    }

    /// Renders the retained shadow mirror as CSP-safe `sr-only` HTML with zero inline `style=`.
    #[must_use]
    pub fn render_aria_mirror_html(&self) -> String {
        let mut out = String::new();
        let inert_attr = if self.mirror_safety_inert {
            "true"
        } else {
            "false"
        };
        out.push_str("<div class=\"pn-sr-only pn-aria-mirror\" data-safety-inert=\"");
        out.push_str(inert_attr);
        out.push_str("\">");
        for node in &self.mirror_nodes {
            out.push_str("<div class=\"pn-aria-node\" id=\"pn-a11y-");
            out.push_str(&node.id.to_string());
            out.push_str("\" role=\"");
            out.push_str(node.role_attr);
            out.push_str("\" aria-label=\"");
            push_escaped_html(&mut out, &node.label);
            out.push('"');
            if !node.value_text.is_empty() {
                out.push_str(" aria-valuetext=\"");
                push_escaped_html(&mut out, &node.value_text);
                out.push('"');
            }
            if !node.description.is_empty() {
                out.push_str(" aria-description=\"");
                push_escaped_html(&mut out, &node.description);
                out.push('"');
            }
            if node.flags.contains(A11yStateFlags::DISABLED) {
                out.push_str(" aria-disabled=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::SELECTED) {
                out.push_str(" aria-selected=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::EXPANDED) {
                out.push_str(" aria-expanded=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::PRESSED) {
                out.push_str(" aria-pressed=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::READ_ONLY) {
                out.push_str(" aria-readonly=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::INVALID) {
                out.push_str(" aria-invalid=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::MODAL) {
                out.push_str(" aria-modal=\"true\"");
            }
            if node.flags.contains(A11yStateFlags::REQUIRED) {
                out.push_str(" aria-required=\"true\"");
            }
            match node.live {
                A11yLivePoliteness::Off => {}
                A11yLivePoliteness::Polite => out.push_str(" aria-live=\"polite\""),
                A11yLivePoliteness::Assertive => out.push_str(" aria-live=\"assertive\""),
            }
            if !node.inert
                && !node.flags.contains(A11yStateFlags::DISABLED)
                && (self.mirror_focus_id == Some(node.id)
                    || node.flags.contains(A11yStateFlags::FOCUSED))
            {
                out.push_str(" data-focused=\"true\"");
            }
            if node.inert {
                out.push_str(" inert");
            }
            out.push_str("></div>");
        }
        out.push_str("</div>");
        out
    }
}

fn push_escaped_html(out: &mut String, raw: &str) {
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
}

/// Searches the text model directly (`Cmd+F`), returning bounded UTF-8 and UTF-16 match spans.
///
/// Returns an empty vector if `query` is empty or `max_matches == 0`.
#[must_use]
pub fn virtualized_find(lines: &[&str], query: &str, max_matches: usize) -> Vec<SearchMatch> {
    if query.is_empty() || max_matches == 0 {
        return Vec::new();
    }
    let limit = max_matches.min(MAX_VIRTUALIZED_FIND_MATCHES);
    let query_utf16_len: usize = query.chars().map(char::len_utf16).sum();
    let mut matches = Vec::new();
    for (line_idx, line) in lines.iter().enumerate() {
        let mut cursor = 0usize;
        let mut utf16_cursor = 0usize;
        while cursor <= line.len() {
            let Some(rel) = line[cursor..].find(query) else {
                break;
            };
            let byte_start_raw = cursor + rel;
            let byte_end_raw = byte_start_raw + query.len();
            let gap_utf16: usize = line[cursor..byte_start_raw]
                .chars()
                .map(char::len_utf16)
                .sum();
            let utf16_start = utf16_cursor.saturating_add(gap_utf16);
            let utf16_end = utf16_start.saturating_add(query_utf16_len);
            matches.push(SearchMatch {
                line_idx,
                byte_start: ByteOffset(byte_start_raw),
                byte_end: ByteOffset(byte_end_raw),
                utf16_start: Utf16UnitOffset(utf16_start),
                utf16_end: Utf16UnitOffset(utf16_end),
            });
            if matches.len() >= limit {
                return matches;
            }
            cursor = byte_end_raw;
            utf16_cursor = utf16_end;
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announce_live_strips_controls_bidi_invisibles_and_caps_length() {
        let mut dom = WebDomBridge::new();
        let entry = dom.announce_live("Saved\x1b[31m\u{202E} file\u{200B}!");
        assert_eq!(entry.seq, 1);
        assert_eq!(entry.text, "Saved[31m file!");

        let long = "x".repeat(MAX_ARIA_ANNOUNCEMENT_CHARS + 128);
        let capped = dom.announce_live(long);
        assert_eq!(capped.seq, 2);
        assert_eq!(capped.text.chars().count(), MAX_ARIA_ANNOUNCEMENT_CHARS);
    }

    #[test]
    fn virtualized_find_tracks_incremental_utf16_offsets_across_surrogates() {
        let line = "😀a中😀a";
        let hits = virtualized_find(&[line], "a", 10);
        assert_eq!(hits.len(), 2);
        // First 'a': after 4-byte emoji (2 UTF-16 code units).
        assert_eq!(hits[0].byte_start, ByteOffset(4));
        assert_eq!(hits[0].utf16_start, Utf16UnitOffset(2));
        assert_eq!(hits[0].utf16_end, Utf16UnitOffset(3));
        // Second 'a': after emoji(2) + 'a'(1) + '中'(1) + emoji(2) = 6 UTF-16 units.
        assert_eq!(hits[1].byte_start, ByteOffset(12));
        assert_eq!(hits[1].utf16_start, Utf16UnitOffset(6));
        assert_eq!(hits[1].utf16_end, Utf16UnitOffset(7));
    }

    #[test]
    fn virtualized_find_clamps_usize_max_to_max_matches_cap() {
        let dense = "a".repeat(MAX_VIRTUALIZED_FIND_MATCHES + 128);
        let hits = virtualized_find(&[dense.as_str()], "a", usize::MAX);
        assert_eq!(hits.len(), MAX_VIRTUALIZED_FIND_MATCHES);
    }

    #[test]
    fn sync_aria_mirror_deduplicates_bounds_converges_under_patch_cap_and_renders_flags() {
        use pn_core::{AriaMirrorNode, MAX_ARIA_NODES, Rect};

        let make_node = |id: u64, label: &str, flags: A11yStateFlags| AriaMirrorNode {
            id,
            parent_id: None,
            role: A11yRole::Button,
            bounds: Rect::new(0, 0, 10, 10),
            flags,
            live: A11yLivePoliteness::Off,
            label: label.to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        };

        let mut dom = WebDomBridge::new();
        let overlays = OverlayDispatcher::new();
        let flags = A11yStateFlags::default()
            .with(A11yStateFlags::EXPANDED)
            .with(A11yStateFlags::PRESSED)
            .with(A11yStateFlags::REQUIRED);
        let dup_snap = AriaMirrorSnapshot {
            focus_node_id: Some(0),
            safety_modal_active: false,
            nodes: vec![
                make_node(1, "Old", A11yStateFlags::default()),
                make_node(1, "New", flags),
            ],
            dropped_nodes: 0,
        };
        let _ = dom.sync_aria_mirror(&dup_snap, &overlays);
        assert_eq!(dom.mirror_nodes().len(), 1);
        assert_eq!(dom.mirror_nodes()[0].label, "New");
        assert_eq!(dom.mirror_focus_id(), None);
        let html = dom.render_aria_mirror_html();
        assert!(html.contains("aria-expanded=\"true\""));
        assert!(html.contains("aria-pressed=\"true\""));
        assert!(html.contains("aria-required=\"true\""));

        // Over-cap snapshot (> MAX_ARIA_PATCH_OPS) converges across two syncs without dropping focus.
        let total = MAX_ARIA_NODES + 64;
        let big_snap = AriaMirrorSnapshot {
            focus_node_id: Some(42),
            safety_modal_active: false,
            nodes: (1..=total as u64)
                .map(|id| make_node(id, "Item", A11yStateFlags::default()))
                .collect(),
            dropped_nodes: 0,
        };
        let p1 = dom.sync_aria_mirror(&big_snap, &overlays);
        assert_eq!(p1.len(), MAX_ARIA_PATCH_OPS);
        assert_eq!(dom.mirror_focus_id(), Some(42));
        assert!(dom.mirror_nodes().len() < MAX_ARIA_NODES);

        let p2 = dom.sync_aria_mirror(&big_snap, &overlays);
        assert!(!p2.is_empty());
        assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_NODES);
        assert!(dom.sync_aria_mirror(&big_snap, &overlays).is_empty());
    }

    #[test]
    fn m22_sync_aria_mirror_strips_focused_on_inert_and_disabled_nodes_and_omits_data_focused() {
        use pn_core::{AriaMirrorNode, OverlayEntry, OverlayLayer, Rect, SafetyModalMeta};

        let make_node = |id: u64, role: A11yRole, flags: A11yStateFlags| AriaMirrorNode {
            id,
            parent_id: None,
            role,
            bounds: Rect::new(0, 0, 40, 20),
            flags,
            live: A11yLivePoliteness::Off,
            label: "Item".to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        };

        let mut dom = WebDomBridge::new();
        let mut overlays = OverlayDispatcher::new();
        let dis_snap = AriaMirrorSnapshot {
            focus_node_id: Some(1),
            safety_modal_active: false,
            nodes: vec![make_node(
                1,
                A11yRole::Button,
                A11yStateFlags::default()
                    .with(A11yStateFlags::DISABLED)
                    .with(A11yStateFlags::FOCUSED),
            )],
            dropped_nodes: 0,
        };
        let _ = dom.sync_aria_mirror(&dis_snap, &overlays);
        assert_eq!(dom.mirror_focus_id(), None);
        assert!(
            !dom.mirror_nodes()[0]
                .flags
                .contains(A11yStateFlags::FOCUSED)
        );
        let dis_html = dom.render_aria_mirror_html();
        assert!(dis_html.contains("aria-disabled=\"true\""));
        assert!(!dis_html.contains("data-focused=\"true\""));

        assert!(
            overlays
                .push_safety_modal(
                    OverlayEntry {
                        id: 90,
                        layer: OverlayLayer::SafetyModal,
                        title: "Approve".to_owned(),
                        bounds: Rect::new(0, 0, 120, 80),
                        traps_focus: true,
                    },
                    SafetyModalMeta {
                        summary: "Confirm".to_owned(),
                        risk_tier_code: 2,
                        cvd_safe: false,
                    },
                )
                .is_ok()
        );
        let modal_snap = AriaMirrorSnapshot {
            focus_node_id: Some(3),
            safety_modal_active: true,
            nodes: vec![
                make_node(
                    2,
                    A11yRole::TextInput,
                    A11yStateFlags::default().with(A11yStateFlags::FOCUSED),
                ),
                make_node(
                    3,
                    A11yRole::ModalDialog,
                    A11yStateFlags::default()
                        .with(A11yStateFlags::MODAL)
                        .with(A11yStateFlags::FOCUSED),
                ),
            ],
            dropped_nodes: 0,
        };
        let _ = dom.sync_aria_mirror(&modal_snap, &overlays);
        assert!(dom.mirror_nodes()[0].inert);
        assert!(
            !dom.mirror_nodes()[0]
                .flags
                .contains(A11yStateFlags::FOCUSED)
        );
        assert!(!dom.mirror_nodes()[1].inert);
        assert!(
            dom.mirror_nodes()[1]
                .flags
                .contains(A11yStateFlags::FOCUSED)
        );
        let modal_html = dom.render_aria_mirror_html();
        assert!(
            modal_html.contains("id=\"pn-a11y-2\" role=\"textbox\" aria-label=\"Item\" inert>")
        );
        assert!(modal_html.contains("id=\"pn-a11y-3\" role=\"alertdialog\" aria-label=\"Item\" aria-modal=\"true\" data-focused=\"true\""));
    }

    #[test]
    fn m28_sync_aria_mirror_blocks_inert_focus_and_bounds_raw_scan() {
        use pn_core::{AriaMirrorNode, OverlayEntry, OverlayLayer, Rect, SafetyModalMeta};

        let make_node = |id: u64, role: A11yRole, flags: A11yStateFlags| AriaMirrorNode {
            id,
            parent_id: None,
            role,
            bounds: Rect::new(0, 0, 40, 20),
            flags,
            live: A11yLivePoliteness::Off,
            label: "Item".to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        };

        let mut dom = WebDomBridge::new();
        let mut overlays = OverlayDispatcher::new();

        // Explicit INERT flag must block focus target even without SafetyModal.
        let inert_snap = AriaMirrorSnapshot {
            focus_node_id: Some(7),
            safety_modal_active: false,
            nodes: vec![make_node(
                7,
                A11yRole::Button,
                A11yStateFlags::default()
                    .with(A11yStateFlags::INERT)
                    .with(A11yStateFlags::FOCUSED),
            )],
            dropped_nodes: 0,
        };
        let patches = dom.sync_aria_mirror(&inert_snap, &overlays);
        assert_eq!(dom.mirror_focus_id(), None);
        assert!(
            !patches
                .iter()
                .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(7) }))
        );

        // Under active unminimized SafetyModal, non-safety focus is blocked while ModalDialog works.
        assert!(
            overlays
                .push_safety_modal(
                    OverlayEntry {
                        id: 91,
                        layer: OverlayLayer::SafetyModal,
                        title: "Confirm".to_owned(),
                        bounds: Rect::new(0, 0, 120, 80),
                        traps_focus: true,
                    },
                    SafetyModalMeta {
                        summary: "Review".to_owned(),
                        risk_tier_code: 2,
                        cvd_safe: false,
                    },
                )
                .is_ok()
        );
        let non_safety_focus = AriaMirrorSnapshot {
            focus_node_id: Some(2),
            safety_modal_active: true,
            nodes: vec![
                make_node(2, A11yRole::TextInput, A11yStateFlags::default()),
                make_node(
                    3,
                    A11yRole::ModalDialog,
                    A11yStateFlags::default().with(A11yStateFlags::MODAL),
                ),
            ],
            dropped_nodes: 0,
        };
        let modal_patches = dom.sync_aria_mirror(&non_safety_focus, &overlays);
        assert_eq!(dom.mirror_focus_id(), None);
        assert!(
            !modal_patches
                .iter()
                .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(2) }))
        );

        let safety_focus = AriaMirrorSnapshot {
            focus_node_id: Some(3),
            ..non_safety_focus
        };
        let _ = dom.sync_aria_mirror(&safety_focus, &overlays);
        assert_eq!(dom.mirror_focus_id(), Some(3));

        // 128 KiB invisible-prefix payload truncates at MAX_ARIA_RAW_SCAN_BYTES -> "".
        let flooded = format!("{}ok", "\u{200B}".repeat(45_000));
        assert_eq!(dom.announce_live(flooded).text, "");

        let mixed = format!(
            "hi\u{202E}\u{0600} token=sk-supersecret123456 {}",
            "a".repeat(1_000)
        );
        let cleaned = dom.announce_live(mixed).text;
        assert!(cleaned.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
        assert!(!cleaned.contains('\u{202E}'));
        assert!(!cleaned.contains('\u{0600}'));
        assert!(!cleaned.contains("sk-supersecret123456"));
        assert!(cleaned.contains("[REDACTED:secret]"));
    }

    #[test]
    fn sync_aria_mirror_never_leaves_dangling_focus_under_patch_cap_swap() {
        use pn_core::{AriaMirrorNode, Rect};

        let make_node = |id: u64| AriaMirrorNode {
            id,
            parent_id: None,
            role: A11yRole::Button,
            bounds: Rect::new(0, 0, 10, 10),
            flags: A11yStateFlags::default(),
            live: A11yLivePoliteness::Off,
            label: "Item".to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        };

        let mut dom = WebDomBridge::new();
        let overlays = OverlayDispatcher::new();
        let count = MAX_ARIA_MIRROR_NODES as u64;

        // Populate MAX_ARIA_MIRROR_NODES nodes focused on id=1 across two syncs.
        let snap_a = AriaMirrorSnapshot {
            focus_node_id: Some(1),
            safety_modal_active: false,
            nodes: (1..=count).map(make_node).collect(),
            dropped_nodes: 0,
        };
        let _ = dom.sync_aria_mirror(&snap_a, &overlays);
        let _ = dom.sync_aria_mirror(&snap_a, &overlays);
        assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_MIRROR_NODES);
        assert_eq!(dom.mirror_focus_id(), Some(1));

        // Swap to disjoint nodes focused on id=10_001; first sync exhausts patch cap on removals.
        let snap_b = AriaMirrorSnapshot {
            focus_node_id: Some(10_001),
            safety_modal_active: false,
            nodes: (10_001..=10_000 + count).map(make_node).collect(),
            dropped_nodes: 0,
        };
        let p1 = dom.sync_aria_mirror(&snap_b, &overlays);
        assert_eq!(p1.len(), MAX_ARIA_PATCH_OPS);
        assert_eq!(dom.mirror_focus_id(), None);
        assert!(
            dom.mirror_focus_id()
                .is_none_or(|fid| dom.mirror_nodes().iter().any(|n| n.id == fid))
        );

        let p2 = dom.sync_aria_mirror(&snap_b, &overlays);
        assert!(!p2.is_empty());
        assert_eq!(dom.mirror_focus_id(), Some(10_001));
        assert!(dom.mirror_nodes().iter().any(|n| n.id == 10_001));

        let _ = dom.sync_aria_mirror(&snap_b, &overlays);
        assert!(dom.sync_aria_mirror(&snap_b, &overlays).is_empty());
        assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_MIRROR_NODES);
        assert_eq!(dom.mirror_focus_id(), Some(10_001));
    }
}
