//! `AccessKit` tree bridge mapping all `17` [`A11yRole`] variants (`VER-SURF-06`).

use std::collections::BTreeSet;

use accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use pn_core::{A11yRole, sanitize_bounded_ui_text};

/// Fixed root node identifier for the desktop host `AccessKit` tree.
pub const ROOT_NODE_ID: u64 = 1;

/// Maximum non-root nodes emitted in one `accesskit::TreeUpdate`.
pub const MAX_A11Y_NODES: usize = 4_096;

/// Maximum UTF-8 byte length retained for one scrubbed `AccessKit` node label.
pub const MAX_A11Y_LABEL_BYTES: usize = 256;

const MAX_A11Y_RAW_LABEL_BYTES: usize = 4_096;

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn sanitize_a11y_label(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_A11Y_RAW_LABEL_BYTES);
    let mut normalized = String::with_capacity(bounded.len());
    for ch in bounded.chars() {
        match ch {
            '\t' | '\r' | '\n' => normalized.push(' '),
            _ => normalized.push(ch),
        }
    }
    sanitize_bounded_ui_text(&normalized, MAX_A11Y_LABEL_BYTES)
}

/// Maps all `17` [`A11yRole`] variants onto `accesskit::Role`.
#[must_use]
pub const fn map_a11y_role(role: A11yRole) -> Role {
    match role {
        A11yRole::Window => Role::Window,
        A11yRole::Pane => Role::Pane,
        A11yRole::Region => Role::Region,
        A11yRole::TextInput => Role::TextInput,
        A11yRole::Terminal => Role::Terminal,
        A11yRole::Button => Role::Button,
        A11yRole::ListBox => Role::ListBox,
        A11yRole::Option => Role::ListBoxOption,
        A11yRole::TabList => Role::TabList,
        A11yRole::Tab => Role::Tab,
        A11yRole::TabPanel => Role::TabPanel,
        A11yRole::Splitter => Role::Splitter,
        A11yRole::Status => Role::Status,
        A11yRole::SafetyBanner => Role::Alert,
        A11yRole::ModalDialog => Role::Dialog,
        A11yRole::Tile => Role::ListItem,
        A11yRole::Slider => Role::Slider,
    }
}

/// Builds a scrubbed `accesskit::TreeUpdate`, marking non-safety nodes inert under `SafetyModal`.
#[must_use]
pub fn build_accesskit_tree(
    root_label: &str,
    safety_modal_active: bool,
    nodes: &[(u64, A11yRole, &str)],
) -> TreeUpdate {
    let root_id = NodeId(ROOT_NODE_ID);
    let mut root_node = Node::new(Role::Window);
    root_node.set_label(sanitize_a11y_label(root_label));

    let cap = nodes.len().min(MAX_A11Y_NODES);
    let mut seen = BTreeSet::new();
    let mut children = Vec::with_capacity(cap);
    let mut out_nodes = Vec::with_capacity(cap);

    for &(raw_id, role, raw_label) in nodes {
        if children.len() >= MAX_A11Y_NODES {
            break;
        }
        if raw_id == 0 || raw_id == ROOT_NODE_ID || !seen.insert(raw_id) {
            continue;
        }
        let id = NodeId(raw_id);
        children.push(id);
        let mut node = Node::new(map_a11y_role(role));
        node.set_label(sanitize_a11y_label(raw_label));
        let is_safety = matches!(role, A11yRole::SafetyBanner | A11yRole::ModalDialog);
        if safety_modal_active && !is_safety {
            node.set_disabled();
            node.set_hidden();
        }
        out_nodes.push((id, node));
    }

    root_node.set_children(children);
    let mut all_nodes = Vec::with_capacity(out_nodes.len().saturating_add(1));
    all_nodes.push((root_id, root_node));
    all_nodes.extend(out_nodes);

    TreeUpdate {
        nodes: all_nodes,
        tree: Some(TreeInfo::new(root_id)),
        tree_id: TreeId::ROOT,
        focus: root_id,
    }
}

#[cfg(test)]
mod tests {
    use super::{ROOT_NODE_ID, build_accesskit_tree};
    use pn_core::A11yRole;

    #[test]
    fn accesskit_tree_strips_ansi_and_redacts_split_k_inv_12_secrets() {
        let update = build_accesskit_tree(
            "App\x1b[31m\u{009B}2J\nWindow",
            true,
            &[
                (
                    2,
                    A11yRole::Button,
                    "btn SRX-PQC-\x1b[31mSK1:a11y_csi_canary",
                ),
                (
                    3,
                    A11yRole::SafetyBanner,
                    "warn \x1bSRX-PQC-\u{200B}SK1:a11y_esc_canary \x1b]0;SRX-SECRET:a11y_osc\x07",
                ),
            ],
        );

        let root_label = update
            .nodes
            .iter()
            .find(|(id, _)| id.0 == ROOT_NODE_ID)
            .and_then(|(_, n)| n.label())
            .unwrap_or("");
        assert_eq!(root_label, "App Window");

        let btn = update
            .nodes
            .iter()
            .find(|(id, _)| id.0 == 2)
            .map(|(_, n)| n);
        assert!(btn.is_some_and(|n| n.is_disabled() && n.is_hidden()));
        let btn_label = btn.and_then(|n| n.label()).unwrap_or("");
        assert!(!btn_label.contains("[31m"), "leaked CSI: {btn_label:?}");
        assert!(
            !btn_label.contains("a11y_csi_canary"),
            "leaked secret: {btn_label:?}"
        );
        assert!(
            btn_label.contains("[REDACTED:secret]"),
            "label={btn_label:?}"
        );

        let banner = update
            .nodes
            .iter()
            .find(|(id, _)| id.0 == 3)
            .map(|(_, n)| n);
        assert!(banner.is_some_and(|n| !n.is_disabled() && !n.is_hidden()));
        let banner_label = banner.and_then(|n| n.label()).unwrap_or("");
        assert!(
            !banner_label.contains("a11y_esc_canary"),
            "leaked secret: {banner_label:?}"
        );
        assert!(
            !banner_label.contains("a11y_osc"),
            "leaked OSC secret: {banner_label:?}"
        );
        assert!(
            banner_label.contains("[REDACTED:secret]"),
            "label={banner_label:?}"
        );
    }

    #[test]
    fn m38_accesskit_bridge_blocks_csi_hyphen_colon_semicolon_and_pem_bypasses() {
        for (case, raw, leaks) in [
            ("bare CSI ghp", "gh\x1b[p_m38a11ycsi", &["m38a11ycsi"][..]),
            ("C1 CSI ghp", "gh\u{009B}p_m38a11yc1", &["m38a11yc1"][..]),
            (
                "CSI hyphen sk-ant",
                "sk\x1b[-ant-m38a11yant",
                &["m38a11yant"][..],
            ),
            (
                "CSI colon SRX-SECRET",
                "SRX-SECRET\x1b[:m38a11ycol",
                &["m38a11ycol"][..],
            ),
            (
                "CSI PEM",
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m38a11ypem\n-----END PRIVATE KEY-----",
                &["MIIE_m38a11ypem", "PRIVATE KEY"][..],
            ),
            (
                "inner semicolon CSI ghp",
                "ghp_abcd\x1b[31;1mm38a11ysemi",
                &["m38a11ysemi"][..],
            ),
            (
                "unterminated CSI prefix",
                "\x1b[31;ghp_m38a11ytail",
                &["m38a11ytail"][..],
            ),
        ] {
            let tree = build_accesskit_tree(raw, false, &[(2, A11yRole::Button, raw)]);
            for (_, node) in &tree.nodes {
                let label = node.label().unwrap_or("");
                assert!(
                    !label.chars().any(pn_core::is_unsafe_ui_char),
                    "{case}: unsafe char in {label:?}"
                );
                assert!(!label.contains("[31m"), "{case}: leaked [31m in {label:?}");
                for leak in leaks {
                    assert!(
                        !label.contains(leak),
                        "{case}: leaked {leak:?} in {label:?}"
                    );
                }
                assert!(
                    label.contains("[REDACTED:secret]"),
                    "{case}: missing redaction marker in {label:?}"
                );
            }
        }
    }
}
