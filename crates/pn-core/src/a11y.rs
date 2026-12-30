//! `A11yNodeSpec` validation, `AccessKit` coalescer, and pull-only ARIA mirror (`VER-SURF-06`).

use crate::display_list::Rect;
use crate::sanitize::{is_unsafe_ui_char, sanitize_bounded_ui_text};
use crate::telemetry::scrub_k_inv_12;

/// Minimum interval between coalesced stream updates (`67 ms`, `~14.9 Hz`).
pub const MIN_STREAM_INTERVAL_MS: u64 = 67;

/// Hard upper bound on nodes retained inside one pull-only [`AriaMirrorSnapshot`].
pub const MAX_ARIA_NODES: usize = 2_048;

/// Semantic accessibility roles shared across Sharbh visual surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum A11yRole {
    Window,
    Pane,
    Region,
    TextInput,
    Terminal,
    Button,
    ListBox,
    Option,
    TabList,
    Tab,
    TabPanel,
    Splitter,
    Status,
    SafetyBanner,
    ModalDialog,
    Tile,
    Slider,
}

/// Compact accessibility state bitset attached to [`AriaMirrorNode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct A11yStateFlags(pub u16);

impl A11yStateFlags {
    pub const FOCUSED: u16 = 1 << 0;
    pub const DISABLED: u16 = 1 << 1;
    pub const SELECTED: u16 = 1 << 2;
    pub const EXPANDED: u16 = 1 << 3;
    pub const PRESSED: u16 = 1 << 4;
    pub const READ_ONLY: u16 = 1 << 5;
    pub const INVALID: u16 = 1 << 6;
    pub const MODAL: u16 = 1 << 7;
    pub const INERT: u16 = 1 << 8;
    pub const REQUIRED: u16 = 1 << 9;

    /// Returns a flag set with `bit` enabled.
    #[must_use]
    pub const fn with(self, bit: u16) -> Self {
        Self(self.0 | bit)
    }

    /// Returns a flag set with `bit` cleared.
    #[must_use]
    pub const fn without(self, bit: u16) -> Self {
        Self(self.0 & !bit)
    }

    /// Reports whether every bit in `mask` is enabled.
    #[must_use]
    pub const fn contains(self, mask: u16) -> bool {
        (self.0 & mask) == mask
    }
}

/// Screen-reader live-region politeness for pull-only ARIA announcements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum A11yLivePoliteness {
    #[default]
    Off,
    Polite,
    Assertive,
}

/// Compile-time contract requiring an ID, role, and non-empty label on accessible widgets.
pub trait A11yNodeSpec {
    fn a11y_id(&self) -> u64;
    fn a11y_role(&self) -> A11yRole;
    fn a11y_label(&self) -> &str;
}

/// Maximum UTF-8 byte length permitted for an accessible node label.
pub const MAX_A11Y_LABEL_BYTES: usize = 512;

/// Maximum UTF-8 byte length permitted for an accessibility commit text payload.
pub const MAX_A11Y_TEXT_BYTES: usize = 4_096;

/// Maximum UTF-8 byte length permitted for one local accessibility edit.
pub const MAX_LOCAL_A11Y_EDIT_BYTES: usize = 1_023;

/// Guard parameters checked by [`A11yCoalescer::validate_local_edit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalEditGuard {
    pub expected_rev: u64,
    pub current_rev: u64,
    pub expected_gen: u64,
    pub current_gen: u64,
    pub is_focused: bool,
    pub is_enabled: bool,
    pub is_readonly: bool,
    pub safety_modal_active: bool,
    pub ime_preedit_active: bool,
    pub utf8_bytes: usize,
}

fn truncate_utf8(mut s: String, max_bytes: usize) -> String {
    if s.len() > max_bytes {
        let mut end = max_bytes;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    s
}

fn truncate_utf8_prefix(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn sanitize_aria_text(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_A11Y_LABEL_BYTES)
}

fn sanitize_a11y_commit_text(raw: &str) -> String {
    let raw_cap = MAX_A11Y_TEXT_BYTES.saturating_mul(4);
    let bounded = truncate_utf8_prefix(raw, raw_cap);
    let scrubbed = scrub_k_inv_12(bounded);
    let mut cleaned = String::with_capacity(scrubbed.len().min(MAX_A11Y_TEXT_BYTES));
    let mut dropped = 0usize;
    for ch in scrubbed.chars() {
        if matches!(ch, '\n' | '\t') || !is_unsafe_ui_char(ch) {
            cleaned.push(ch);
        } else {
            dropped += 1;
        }
    }
    let final_text = if dropped > 0 {
        scrub_k_inv_12(&cleaned)
    } else {
        cleaned
    };
    truncate_utf8(final_text, MAX_A11Y_TEXT_BYTES)
}

/// Verifies that an [`A11yNodeSpec`] carries a non-zero ID and bounded, safe, non-blank label.
#[must_use]
pub fn validate_node_spec<T: A11yNodeSpec>(node: &T) -> bool {
    let label = node.a11y_label();
    node.a11y_id() != 0
        && !label.trim().is_empty()
        && label.len() <= MAX_A11Y_LABEL_BYTES
        && !label.chars().any(is_unsafe_ui_char)
}

/// Pull-only sanitized accessibility node projected to `AccessKit` or the `pn-web` ARIA mirror.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AriaMirrorNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub role: A11yRole,
    pub bounds: Rect,
    pub flags: A11yStateFlags,
    pub live: A11yLivePoliteness,
    pub label: String,
    pub value_text: String,
    pub description: String,
    /// Monotonic overlay mount generation (`0` for non-overlay static controls).
    pub mount_generation: u64,
}

/// Pull-only accessibility snapshot emitted at the end of a paint pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AriaMirrorSnapshot {
    pub focus_node_id: Option<u64>,
    pub safety_modal_active: bool,
    pub nodes: Vec<AriaMirrorNode>,
    pub dropped_nodes: u64,
}

/// Bounded builder populating an [`AriaMirrorSnapshot`] with sanitized, redacted strings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AriaMirrorBuilder {
    focus_node_id: Option<u64>,
    safety_modal_active: bool,
    nodes: Vec<AriaMirrorNode>,
    dropped_nodes: u64,
}

impl AriaMirrorBuilder {
    /// Creates an empty ARIA mirror builder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            focus_node_id: None,
            safety_modal_active: false,
            nodes: Vec::new(),
            dropped_nodes: 0,
        }
    }

    /// Clears recorded nodes while retaining backing capacity.
    pub fn clear(&mut self) {
        self.focus_node_id = None;
        self.safety_modal_active = false;
        self.nodes.clear();
        self.dropped_nodes = 0;
    }

    /// Sets the currently focused node ID (`0` is rejected as invalid).
    pub fn set_focus(&mut self, focus_node_id: Option<u64>) {
        self.focus_node_id = focus_node_id.filter(|&id| id != 0);
    }

    /// Marks whether an unminimized `SafetyModal` currently gates non-safety subtrees `inert`.
    pub fn set_safety_modal_active(&mut self, active: bool) {
        self.safety_modal_active = active;
    }

    /// Appends a sanitized static node (`mount_generation = 0`), failing closed at [`MAX_ARIA_NODES`].
    #[allow(clippy::too_many_arguments)]
    pub fn push_node(
        &mut self,
        id: u64,
        parent_id: Option<u64>,
        role: A11yRole,
        bounds: Rect,
        flags: A11yStateFlags,
        live: A11yLivePoliteness,
        label: &str,
        value_text: &str,
        description: &str,
    ) -> bool {
        self.push_node_with_generation(
            id,
            parent_id,
            role,
            bounds,
            flags,
            live,
            label,
            value_text,
            description,
            0,
        )
    }

    /// Appends a sanitized node bound to `mount_generation` (`>= 1` for overlays, `0` static).
    #[allow(clippy::too_many_arguments)]
    pub fn push_node_with_generation(
        &mut self,
        id: u64,
        parent_id: Option<u64>,
        role: A11yRole,
        bounds: Rect,
        flags: A11yStateFlags,
        live: A11yLivePoliteness,
        label: &str,
        value_text: &str,
        description: &str,
        mount_generation: u64,
    ) -> bool {
        if id == 0 || self.nodes.len() >= MAX_ARIA_NODES {
            self.dropped_nodes = self.dropped_nodes.saturating_add(1);
            return false;
        }
        let is_safety = matches!(role, A11yRole::SafetyBanner | A11yRole::ModalDialog);
        let mut effective_flags = if self.safety_modal_active && !is_safety {
            flags.with(A11yStateFlags::INERT)
        } else {
            flags
        };
        if effective_flags.contains(A11yStateFlags::DISABLED)
            || effective_flags.contains(A11yStateFlags::INERT)
        {
            effective_flags = effective_flags.without(A11yStateFlags::FOCUSED);
        }
        self.nodes.push(AriaMirrorNode {
            id,
            parent_id,
            role,
            bounds,
            flags: effective_flags,
            live,
            label: sanitize_aria_text(label),
            value_text: sanitize_aria_text(value_text),
            description: sanitize_aria_text(description),
            mount_generation,
        });
        true
    }

    /// Returns the number of buffered nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Reports whether zero nodes are buffered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Materializes a pull-only snapshot clone.
    #[must_use]
    pub fn snapshot(&self) -> AriaMirrorSnapshot {
        AriaMirrorSnapshot {
            focus_node_id: self.focus_node_id,
            safety_modal_active: self.safety_modal_active,
            nodes: self.nodes.clone(),
            dropped_nodes: self.dropped_nodes,
        }
    }

    /// Consumes the builder into an [`AriaMirrorSnapshot`].
    #[must_use]
    pub fn finish(self) -> AriaMirrorSnapshot {
        AriaMirrorSnapshot {
            focus_node_id: self.focus_node_id,
            safety_modal_active: self.safety_modal_active,
            nodes: self.nodes,
            dropped_nodes: self.dropped_nodes,
        }
    }

    /// Moves recorded nodes into `out` and swaps backing storage so both retain capacity.
    pub fn take_into(&mut self, out: &mut AriaMirrorSnapshot) {
        out.focus_node_id = self.focus_node_id;
        out.safety_modal_active = self.safety_modal_active;
        out.dropped_nodes = self.dropped_nodes;
        core::mem::swap(&mut self.nodes, &mut out.nodes);
        self.clear();
    }
}

/// Accessibility tree commit emitted by [`A11yCoalescer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct A11yCommit {
    pub node_id: u64,
    pub role: A11yRole,
    pub label: String,
    pub text: String,
    pub timestamp_ms: u64,
    pub immediate: bool,
}

/// Coalesces high-frequency stream updates to `<= 15 Hz` while flushing user input at `0 ms`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct A11yCoalescer {
    last_stream_flush_ms: Option<u64>,
    pending_stream: Option<A11yCommit>,
}

impl A11yCoalescer {
    /// Creates an empty accessibility coalescer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            last_stream_flush_ms: None,
            pending_stream: None,
        }
    }

    /// Emits a user-input update immediately (`0 ms` delay) per `VER-SURF-06`.
    pub fn push_input_update(
        &mut self,
        node_id: u64,
        role: A11yRole,
        label: String,
        text: String,
        now_ms: u64,
    ) -> A11yCommit {
        A11yCommit {
            node_id,
            role,
            label: sanitize_aria_text(&label),
            text: sanitize_a11y_commit_text(&text),
            timestamp_ms: now_ms,
            immediate: true,
        }
    }

    /// Throttles high-frequency stream output to at most one commit per [`MIN_STREAM_INTERVAL_MS`].
    pub fn push_stream_update(
        &mut self,
        node_id: u64,
        role: A11yRole,
        label: String,
        text: String,
        now_ms: u64,
    ) -> Option<A11yCommit> {
        let candidate = A11yCommit {
            node_id,
            role,
            label: sanitize_aria_text(&label),
            text: sanitize_a11y_commit_text(&text),
            timestamp_ms: now_ms,
            immediate: false,
        };
        let due = match self.last_stream_flush_ms {
            None => true,
            Some(last) => now_ms < last || now_ms >= last.saturating_add(MIN_STREAM_INTERVAL_MS),
        };
        if due {
            self.last_stream_flush_ms = Some(now_ms);
            self.pending_stream = None;
            Some(candidate)
        } else {
            self.pending_stream = Some(candidate);
            None
        }
    }

    /// Flushes a retained pending stream commit once [`MIN_STREAM_INTERVAL_MS`] elapses.
    pub fn poll_stream(&mut self, now_ms: u64) -> Option<A11yCommit> {
        let last = self.last_stream_flush_ms?;
        if now_ms >= last && now_ms < last.saturating_add(MIN_STREAM_INTERVAL_MS) {
            return None;
        }
        let mut commit = self.pending_stream.take()?;
        commit.timestamp_ms = now_ms;
        self.last_stream_flush_ms = Some(now_ms);
        Some(commit)
    }

    /// Checks `BufferRev` compare-and-swap equality for editable `AccessKit` actions.
    #[must_use]
    pub const fn check_buffer_rev(expected_rev: u64, current_rev: u64) -> bool {
        expected_rev == current_rev
    }

    /// Verifies all local edit preconditions before applying an accessibility text edit.
    #[must_use]
    pub const fn validate_local_edit(guard: LocalEditGuard) -> bool {
        guard.expected_rev == guard.current_rev
            && guard.expected_gen == guard.current_gen
            && guard.is_focused
            && guard.is_enabled
            && !guard.is_readonly
            && !guard.safety_modal_active
            && !guard.ime_preedit_active
            && guard.utf8_bytes <= MAX_LOCAL_A11Y_EDIT_BYTES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestNode<'a>(u64, &'a str);

    impl A11yNodeSpec for TestNode<'_> {
        fn a11y_id(&self) -> u64 {
            self.0
        }
        fn a11y_role(&self) -> A11yRole {
            A11yRole::Button
        }
        fn a11y_label(&self) -> &str {
            self.1
        }
    }

    #[test]
    fn validate_node_spec_rejects_oversized_and_unsafe_labels() {
        assert!(validate_node_spec(&TestNode(1, "Submit")));
        assert!(!validate_node_spec(&TestNode(1, "bidi\u{202E}spoof")));
        assert!(!validate_node_spec(&TestNode(1, "zwsp\u{200B}text")));
        assert!(!validate_node_spec(&TestNode(1, "ctrl\ntext")));
        let huge = "a".repeat(MAX_A11Y_LABEL_BYTES + 1);
        assert!(!validate_node_spec(&TestNode(1, &huge)));
    }

    #[test]
    fn coalescer_reanchors_on_clock_regression() {
        let mut c = A11yCoalescer::new();
        assert!(
            c.push_stream_update(
                1,
                A11yRole::Terminal,
                "t".to_owned(),
                "a".to_owned(),
                10_000
            )
            .is_some()
        );
        // Queued within throttle window.
        assert!(
            c.push_stream_update(
                1,
                A11yRole::Terminal,
                "t".to_owned(),
                "b".to_owned(),
                10_010
            )
            .is_none()
        );
        // Clock regresses to 500 -> poll_stream must not stall for 9.5s.
        let flushed = c.poll_stream(500);
        assert!(flushed.is_some());
        // Direct push on further clock regression also re-anchors immediately.
        assert!(
            c.push_stream_update(1, A11yRole::Terminal, "t".to_owned(), "c".to_owned(), 100)
                .is_some()
        );
    }

    #[test]
    fn coalescer_sanitizes_redacts_and_bounds_commits() {
        let mut c = A11yCoalescer::new();
        let input = c.push_input_update(
            7,
            A11yRole::TextInput,
            "lbl\u{202E}\u{E0041}\u{3164}\n Bearer secret_tok".to_owned(),
            "line1\n\tline2\x1b[31m\u{202E}\u{E0041}\u{3164} password=hunter2".to_owned(),
            10,
        );
        assert!(!input.label.contains('\u{202E}'));
        assert!(!input.label.contains('\u{E0041}'));
        assert!(!input.label.contains('\u{3164}'));
        assert!(!input.label.contains('\n'));
        assert!(!input.label.contains("secret_tok"));
        assert!(input.label.contains("[REDACTED:secret]"));

        assert!(input.text.contains('\n'));
        assert!(input.text.contains('\t'));
        assert!(!input.text.contains('\x1b'));
        assert!(!input.text.contains('\u{202E}'));
        assert!(!input.text.contains('\u{E0041}'));
        assert!(!input.text.contains('\u{3164}'));
        assert!(!input.text.contains("hunter2"));
        assert!(input.text.contains("[REDACTED:secret]"));

        let long_label = format!("a{}", "😀".repeat(MAX_A11Y_LABEL_BYTES / 4 + 2));
        let long_text = format!("z{}", "😀".repeat(MAX_A11Y_TEXT_BYTES / 4 + 2));
        let stream = c.push_stream_update(8, A11yRole::Terminal, long_label, long_text, 200);
        let commit = stream.as_ref();
        assert!(commit.is_some());
        if let Some(cm) = commit {
            assert!(cm.label.len() <= MAX_A11Y_LABEL_BYTES);
            assert_eq!(cm.label.len() % 4, 1);
            assert!(cm.text.len() <= MAX_A11Y_TEXT_BYTES);
            assert_eq!(cm.text.len() % 4, 1);
        }
    }

    #[test]
    fn validate_local_edit_and_mount_generation_enforce_all_guards() {
        let mut builder = AriaMirrorBuilder::new();
        assert!(builder.push_node_with_generation(
            1,
            None,
            A11yRole::TextInput,
            Rect::new(0, 0, 80, 20),
            A11yStateFlags::default(),
            A11yLivePoliteness::Off,
            "Prompt",
            "",
            "",
            3,
        ));
        assert_eq!(builder.snapshot().nodes[0].mount_generation, 3);

        let valid = LocalEditGuard {
            expected_rev: 7,
            current_rev: 7,
            expected_gen: 3,
            current_gen: 3,
            is_focused: true,
            is_enabled: true,
            is_readonly: false,
            safety_modal_active: false,
            ime_preedit_active: false,
            utf8_bytes: MAX_LOCAL_A11Y_EDIT_BYTES,
        };
        assert!(A11yCoalescer::validate_local_edit(valid));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            expected_rev: 6,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            expected_gen: 2,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            is_focused: false,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            is_enabled: false,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            is_readonly: true,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            safety_modal_active: true,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            ime_preedit_active: true,
            ..valid
        }));
        assert!(!A11yCoalescer::validate_local_edit(LocalEditGuard {
            utf8_bytes: MAX_LOCAL_A11Y_EDIT_BYTES + 1,
            ..valid
        }));
    }

    #[test]
    fn m22_aria_mirror_strips_focused_on_disabled_and_inert_and_rejects_zero_focus_id() {
        let mut builder = AriaMirrorBuilder::new();
        builder.set_focus(Some(0));
        assert_eq!(builder.snapshot().focus_node_id, None);
        builder.set_focus(Some(7));
        assert_eq!(builder.snapshot().focus_node_id, Some(7));

        let dis_flags = A11yStateFlags::default()
            .with(A11yStateFlags::DISABLED)
            .with(A11yStateFlags::FOCUSED);
        assert!(builder.push_node(
            1,
            None,
            A11yRole::Button,
            Rect::new(0, 0, 40, 20),
            dis_flags,
            A11yLivePoliteness::Off,
            "Locked",
            "",
            "",
        ));
        let inert_flags = A11yStateFlags::default()
            .with(A11yStateFlags::INERT)
            .with(A11yStateFlags::FOCUSED);
        assert!(builder.push_node(
            2,
            None,
            A11yRole::Button,
            Rect::new(0, 0, 40, 20),
            inert_flags,
            A11yLivePoliteness::Off,
            "Inert",
            "",
            "",
        ));

        builder.set_safety_modal_active(true);
        assert!(builder.push_node(
            3,
            None,
            A11yRole::TextInput,
            Rect::new(0, 0, 40, 20),
            A11yStateFlags::default().with(A11yStateFlags::FOCUSED),
            A11yLivePoliteness::Off,
            "Background",
            "",
            "",
        ));
        assert!(
            builder.push_node(
                4,
                None,
                A11yRole::ModalDialog,
                Rect::new(0, 0, 100, 80),
                A11yStateFlags::default()
                    .with(A11yStateFlags::MODAL)
                    .with(A11yStateFlags::FOCUSED),
                A11yLivePoliteness::Assertive,
                "Approval",
                "",
                "",
            )
        );

        let snap = builder.finish();
        assert!(snap.nodes[0].flags.contains(A11yStateFlags::DISABLED));
        assert!(!snap.nodes[0].flags.contains(A11yStateFlags::FOCUSED));
        assert!(snap.nodes[1].flags.contains(A11yStateFlags::INERT));
        assert!(!snap.nodes[1].flags.contains(A11yStateFlags::FOCUSED));
        assert!(snap.nodes[2].flags.contains(A11yStateFlags::INERT));
        assert!(!snap.nodes[2].flags.contains(A11yStateFlags::FOCUSED));
        assert!(!snap.nodes[3].flags.contains(A11yStateFlags::INERT));
        assert!(snap.nodes[3].flags.contains(A11yStateFlags::FOCUSED));
    }

    #[test]
    fn m33_a11y_bounds_raw_scan_and_redacts_split_secrets() {
        let mut huge = concat!(
            "sk-\u{200B}m33leak12345 ",
            "pass\u{200C}word=m33hunter2 ",
            "Bea\u{202E}rer m33tok9876 ",
            "sk-\nm33nlsecret ",
            "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
        )
        .to_owned();
        huge.push_str(&"x".repeat(128 * 1024));

        let mut builder = AriaMirrorBuilder::new();
        assert!(builder.push_node(
            10,
            None,
            A11yRole::Region,
            Rect::new(0, 0, 100, 40),
            A11yStateFlags::default(),
            A11yLivePoliteness::Off,
            &huge,
            &huge,
            &huge,
        ));
        let snap = builder.finish();
        for field in [
            snap.nodes[0].label.as_str(),
            snap.nodes[0].value_text.as_str(),
            snap.nodes[0].description.as_str(),
        ] {
            assert!(field.len() <= MAX_A11Y_LABEL_BYTES);
            assert!(!field.chars().any(is_unsafe_ui_char));
            for leak in ["m33leak12345", "m33hunter2", "m33tok9876", "m33nlsecret"] {
                assert!(!field.contains(leak), "leaked {leak} in aria field");
            }
        }

        let mut commit_payload = concat!(
            "line1\n\t",
            "sk-\u{200B}m33leak12345 ",
            "pass\u{200C}word=m33hunter2 ",
            "Bea\u{202E}rer m33tok9876 ",
            "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
        )
        .to_owned();
        commit_payload.push_str(&"x".repeat(128 * 1024));

        let mut coalescer = A11yCoalescer::new();
        let commit =
            coalescer.push_input_update(11, A11yRole::TextInput, huge, commit_payload, 100);
        assert!(commit.label.len() <= MAX_A11Y_LABEL_BYTES);
        assert!(commit.text.len() <= MAX_A11Y_TEXT_BYTES);
        assert!(commit.text.contains('\n'));
        assert!(commit.text.contains('\t'));
        assert!(
            commit
                .text
                .chars()
                .all(|ch| matches!(ch, '\n' | '\t') || !is_unsafe_ui_char(ch))
        );
        for leak in ["m33leak12345", "m33hunter2", "m33tok9876"] {
            assert!(!commit.text.contains(leak), "leaked {leak} in commit text");
        }
    }
}
