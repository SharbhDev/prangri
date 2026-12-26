//! `AccessKit` tree bridge mapping all `9` [`A11yRole`] variants (`VER-SURF-06`).

use accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use pn_core::{A11yRole, scrub_k_inv_12};

/// Fixed root node identifier for the desktop host `AccessKit` tree.
pub const ROOT_NODE_ID: u64 = 1;

/// Maps all `9` [`A11yRole`] variants onto `accesskit::Role`.
#[must_use]
pub const fn map_a11y_role(role: A11yRole) -> Role {
    match role {
        A11yRole::Window => Role::Window,
        A11yRole::Pane => Role::Pane,
        A11yRole::TextInput => Role::TextInput,
        A11yRole::Terminal => Role::Terminal,
        A11yRole::Button => Role::Button,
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
    root_node.set_label(scrub_k_inv_12(root_label));

    let mut children = Vec::with_capacity(nodes.len());
    let mut out_nodes = Vec::with_capacity(nodes.len().saturating_add(1));

    for &(raw_id, role, raw_label) in nodes {
        if raw_id == 0 || raw_id == ROOT_NODE_ID {
            continue;
        }
        let id = NodeId(raw_id);
        children.push(id);
        let mut node = Node::new(map_a11y_role(role));
        node.set_label(scrub_k_inv_12(raw_label));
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
