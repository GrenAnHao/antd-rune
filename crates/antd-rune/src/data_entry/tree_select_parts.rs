//! Shared models, `treeDataSimpleMode` builder, `ShowCheckedStrategy`/`maxCount` rules,
//! visible-tree flattening for keyboard navigation, and sub-part contracts for [`TreeSelect`](super::TreeSelect).

use std::rc::Rc;

use rune::{El, Tx};

use crate::context::UiCtx;
use crate::data_display::tree::TreeNode;

#[derive(Clone, Debug, Default)]
pub(crate) struct TreeSelectUiState {
    pub(crate) open: bool,
    pub(crate) selected: Option<Vec<String>>,
    pub(crate) expanded: Option<Vec<String>>,
    pub(crate) query: String,
    pub(crate) active_key: Option<String>,
}

/// Strategy controlling which checked keys appear in `TreeSelect` values & tags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeSelectCheckedStrategy {
    #[default]
    ShowChild,
    ShowParent,
    ShowAll,
}

/// Flat node definition used when `treeDataSimpleMode` is enabled on [`TreeSelect`](super::TreeSelect).
#[derive(Clone, Debug)]
pub struct TreeSelectSimpleNode {
    pub id: String,
    pub p_id: Option<String>,
    pub value: String,
    pub title: String,
    pub is_leaf: bool,
    pub disabled: bool,
    pub loading: bool,
}

impl TreeSelectSimpleNode {
    pub fn new(
        id: impl Into<String>,
        p_id: Option<impl Into<String>>,
        value: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            p_id: p_id.map(Into::into),
            value: value.into(),
            title: title.into(),
            is_leaf: false,
            disabled: false,
            loading: false,
        }
    }

    pub fn is_leaf(mut self, leaf: bool) -> Self {
        self.is_leaf = leaf;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

/// Customizable sub-parts of [`TreeSelect`](super::TreeSelect) exposed via [`PartModifiers`](crate::primitives::PartModifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeSelectPart {
    Root,
    Trigger,
    Prefix,
    Suffix,
    ClearButton,
    Tag,
    Popup,
    SearchInput,
    Tree,
    NodeRow,
    Checkbox,
    Empty,
}

pub type TreeSelectPopupRender = Rc<dyn Fn(&UiCtx, El) -> El>;
pub type TreeSelectNodeRender = Rc<dyn Fn(&UiCtx, &TreeNode) -> El>;
pub type TreeSelectValuesHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>;
pub type TreeSelectLoadDataHandler = Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>;

pub(crate) fn build_tree_from_simple_nodes(
    items: &[TreeSelectSimpleNode],
) -> (Vec<TreeNode>, Vec<String>, Vec<String>) {
    fn build_branch(parent_id: Option<&str>, items: &[TreeSelectSimpleNode]) -> Vec<TreeNode> {
        items
            .iter()
            .filter(|n| n.p_id.as_deref() == parent_id)
            .map(|n| {
                let children = build_branch(Some(n.id.as_str()), items);
                TreeNode::new(n.value.clone(), n.title.clone())
                    .disabled(n.disabled)
                    .children(children)
            })
            .collect()
    }
    let tree = build_branch(None, items);
    let mut non_leaf = Vec::new();
    let mut loading = Vec::new();
    for item in items {
        if !item.is_leaf && !items.iter().any(|ch| ch.p_id.as_deref() == Some(item.id.as_str())) {
            non_leaf.push(item.value.clone());
        }
        if item.loading {
            loading.push(item.value.clone());
        }
    }
    (tree, non_leaf, loading)
}

/// Computes effective `max_count` matching official Ant Design `TreeSelect` rules:
/// when `tree_checkable` is active and `!tree_check_strictly` with `ShowAll` or `ShowParent`,
/// `max_count` has no effect (`None`).
pub(crate) fn effective_max_count(
    max_count: Option<usize>,
    tree_checkable: bool,
    tree_check_strictly: bool,
    strategy: TreeSelectCheckedStrategy,
) -> Option<usize> {
    let mc = max_count?;
    if tree_checkable
        && ((strategy == TreeSelectCheckedStrategy::ShowAll && !tree_check_strictly)
            || strategy == TreeSelectCheckedStrategy::ShowParent)
    {
        None
    } else {
        Some(mc)
    }
}

pub(crate) fn find_title<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a str> {
    for n in nodes {
        if n.key == key {
            return Some(&n.title);
        }
        if let Some(found) = find_title(&n.children, key) {
            return Some(found);
        }
    }
    None
}

pub(crate) fn find_parent_key(nodes: &[TreeNode], target: &str) -> Option<String> {
    for n in nodes {
        if n.children.iter().any(|c| c.key == target) {
            return Some(n.key.clone());
        }
        if let Some(p) = find_parent_key(&n.children, target) {
            return Some(p);
        }
    }
    None
}

pub(crate) fn collect_parent_keys(nodes: &[TreeNode], out: &mut Vec<String>) {
    for n in nodes {
        if !n.children.is_empty() {
            out.push(n.key.clone());
            collect_parent_keys(&n.children, out);
        }
    }
}

pub(crate) fn filter_nodes(
    nodes: &[TreeNode],
    needle: &str,
    auto_expand: &mut Vec<String>,
) -> Vec<TreeNode> {
    let mut out = Vec::new();
    for n in nodes {
        let matched_self = n.title.to_ascii_lowercase().contains(needle);
        let sub = filter_nodes(&n.children, needle, auto_expand);
        if matched_self || !sub.is_empty() {
            if !sub.is_empty() {
                auto_expand.push(n.key.clone());
            }
            let mut cloned = n.clone();
            if !matched_self {
                cloned.children = sub;
            }
            out.push(cloned);
        }
    }
    out
}

fn collect_enabled_leaves(node: &TreeNode, out: &mut Vec<String>) {
    if node.disabled || node.disable_checkbox {
        return;
    }
    if node.children.is_empty() {
        out.push(node.key.clone());
    } else {
        for ch in &node.children {
            collect_enabled_leaves(ch, out);
        }
    }
}

fn find_node<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
    for n in nodes {
        if n.key == key {
            return Some(n);
        }
        if let Some(f) = find_node(&n.children, key) {
            return Some(f);
        }
    }
    None
}

/// Expands mixed parent/leaf keys into canonical checked leaf keys when `!check_strictly`.
pub(crate) fn expand_selected_to_leaves(
    nodes: &[TreeNode],
    selected: &[String],
    check_strictly: bool,
) -> Vec<String> {
    if check_strictly {
        return selected.to_vec();
    }
    let mut out = Vec::new();
    for k in selected {
        if let Some(node) = find_node(nodes, k) {
            let mut leaves = Vec::new();
            collect_enabled_leaves(node, &mut leaves);
            if leaves.is_empty() {
                if !out.contains(k) {
                    out.push(k.clone());
                }
            } else {
                for lp in leaves {
                    if !out.contains(&lp) {
                        out.push(lp);
                    }
                }
            }
        } else if !out.contains(k) {
            out.push(k.clone());
        }
    }
    out
}

fn format_node_by_strategy(
    node: &TreeNode,
    checked_leaves: &[String],
    strategy: TreeSelectCheckedStrategy,
    out: &mut Vec<String>,
) {
    if node.disabled || node.disable_checkbox {
        return;
    }
    let mut leaves = Vec::new();
    collect_enabled_leaves(node, &mut leaves);
    let all_checked = !leaves.is_empty() && leaves.iter().all(|l| checked_leaves.contains(l));
    match strategy {
        TreeSelectCheckedStrategy::ShowChild => {
            if node.children.is_empty() && checked_leaves.contains(&node.key) {
                out.push(node.key.clone());
            } else {
                for ch in &node.children {
                    format_node_by_strategy(ch, checked_leaves, strategy, out);
                }
            }
        }
        TreeSelectCheckedStrategy::ShowParent => {
            if all_checked {
                out.push(node.key.clone());
            } else {
                for ch in &node.children {
                    format_node_by_strategy(ch, checked_leaves, strategy, out);
                }
            }
        }
        TreeSelectCheckedStrategy::ShowAll => {
            if all_checked || (node.children.is_empty() && checked_leaves.contains(&node.key)) {
                out.push(node.key.clone());
            }
            for ch in &node.children {
                format_node_by_strategy(ch, checked_leaves, strategy, out);
            }
        }
    }
}

pub(crate) fn format_selected_by_strategy(
    nodes: &[TreeNode],
    checked_leaves: &[String],
    strategy: TreeSelectCheckedStrategy,
    check_strictly: bool,
) -> Vec<String> {
    if check_strictly {
        return checked_leaves.to_vec();
    }
    let mut out = Vec::new();
    for n in nodes {
        format_node_by_strategy(n, checked_leaves, strategy, &mut out);
    }
    out
}

#[derive(Clone, Debug)]
pub(crate) struct VisibleTreeRow {
    pub(crate) key: String,
    pub(crate) disabled: bool,
    pub(crate) can_expand: bool,
    pub(crate) is_expanded: bool,
    pub(crate) first_child: Option<String>,
    pub(crate) is_unloaded_lazy: bool,
}

pub(crate) fn flatten_visible_tree(
    nodes: &[TreeNode],
    expanded: &[String],
    non_leaf_keys: &[String],
    out: &mut Vec<VisibleTreeRow>,
) {
    for n in nodes {
        let has_ch = !n.children.is_empty();
        let is_lazy = !has_ch && non_leaf_keys.iter().any(|k| k == &n.key);
        let can_expand = has_ch || is_lazy;
        let is_expanded = can_expand && expanded.iter().any(|k| k == &n.key);
        out.push(VisibleTreeRow {
            key: n.key.clone(),
            disabled: n.disabled,
            can_expand,
            is_expanded,
            first_child: n.children.iter().find(|c| !c.disabled).map(|c| c.key.clone()),
            is_unloaded_lazy: is_lazy,
        });
        if has_ch && is_expanded {
            flatten_visible_tree(&n.children, expanded, non_leaf_keys, out);
        }
    }
}

pub(crate) fn step_visible_tree(
    rows: &[VisibleTreeRow],
    cur_key: Option<&str>,
    delta: isize,
) -> Option<String> {
    let enabled: Vec<&VisibleTreeRow> = rows.iter().filter(|r| !r.disabled).collect();
    if enabled.is_empty() {
        return None;
    }
    let pos = cur_key.and_then(|ck| enabled.iter().position(|r| r.key == ck));
    let next_pos = match pos {
        Some(p) => (p as isize + delta).rem_euclid(enabled.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[next_pos].key.clone())
}
