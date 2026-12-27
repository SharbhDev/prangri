//! `A11yNodeSpec` validation, `AccessKit` coalescer, and pull-only ARIA mirror (`VER-SURF-06`).

use crate::display_list::Rect;
use crate::sanitize::{is_unsafe_ui_char, strip_unsafe_ui_chars};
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

fn sanitize_aria_text(raw: &str) -> String {
    let cleaned = strip_unsafe_ui_chars(raw);
    let scrubbed = scrub_k_inv_12(&cleaned);
    if scrubbed.len() <= MAX_A11Y_LABEL_BYTES {
        return scrubbed;
    }
    let mut end = MAX_A11Y_LABEL_BYTES;
    while !scrubbed.is_char_boundary(end) {
        end -= 1;
    }
    scrubbed[..end].to_owned()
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

    /// Sets the currently focused node ID.
    pub fn set_focus(&mut self, focus_node_id: Option<u64>) {
        self.focus_node_id = focus_node_id;
    }

    /// Marks whether an unminimized `SafetyModal` currently gates non-safety subtrees `inert`.
    pub fn set_safety_modal_active(&mut self, active: bool) {
        self.safety_modal_active = active;
    }

    /// Appends a sanitized node, failing closed once [`MAX_ARIA_NODES`] is reached.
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
        if id == 0 || self.nodes.len() >= MAX_ARIA_NODES {
            self.dropped_nodes = self.dropped_nodes.saturating_add(1);
            return false;
        }
        let is_safety = matches!(role, A11yRole::SafetyBanner | A11yRole::ModalDialog);
        let effective_flags = if self.safety_modal_active && !is_safety {
            flags.with(A11yStateFlags::INERT)
        } else {
            flags
        };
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
            label,
            text,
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
            label,
            text,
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
}
