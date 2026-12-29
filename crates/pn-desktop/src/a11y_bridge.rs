//! `AccessKit` tree bridge mapping all `17` [`A11yRole`] variants (`VER-SURF-06`).

use std::collections::BTreeSet;

use accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use pn_core::{A11yRole, scrub_k_inv_12};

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

fn is_stripped_a11y_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_a11y_label(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_A11Y_RAW_LABEL_BYTES);
    let mut cleaned = String::with_capacity(bounded.len());
    for ch in bounded.chars() {
        match ch {
            '\t' | '\r' | '\n' => cleaned.push(' '),
            c if is_stripped_a11y_char(c) => {}
            c => cleaned.push(c),
        }
    }
    let scrubbed = scrub_k_inv_12(&cleaned);
    truncate_utf8(&scrubbed, MAX_A11Y_LABEL_BYTES).to_owned()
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
