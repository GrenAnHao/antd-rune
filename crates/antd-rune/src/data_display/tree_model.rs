//! Data models, pure tree algorithms, part contracts, and `WidgetStore` state for [`Tree`](super::Tree).

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use rune::{El, StateAccess, Tx};

use crate::context::UiCtx;
use crate::primitives::{IconSource, Slot};

/// Sub-part contract for [`Tree`](super::Tree) and [`DirectoryTree`](super::DirectoryTree).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreePart {
    Root,
    Node,
    Switcher,
    Checkbox,
    Icon,
    Title,
    DropIndicator,
}

/// Drop placement relative to the target node during a `Tree` drag-and-drop gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeDropPosition {
    /// Insert immediately before `drop_key` at the same hierarchy level (`-1`).
    Before,
    /// Append as the last child of `drop_key` (`0`).
    Inside,
    /// Insert immediately after `drop_key` at the same hierarchy level (`1`).
    After,
}

/// DirectoryTree click-to-expand interaction rule (`directory` mode).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeExpandAction {
    /// Only the switcher caret/button toggles expansion.
    None,
    /// Single-clicking a parent directory node toggles expansion as well as selecting it.
    #[default]
    Click,
    /// Double-clicking a parent directory node toggles expansion.
    DoubleClick,
}

/// Payload delivered to `Tree::on_drag_start` / `Tree::on_drag_enter` / `Tree::on_drag_end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeDragInfo {
    pub key: String,
}

/// Payload delivered to `Tree::on_drop` after a valid drag-and-drop reorder.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeDropInfo {
    pub drag_key: String,
    pub drop_key: String,
    pub drop_position: TreeDropPosition,
    /// `true` when dropped between sibling gaps (`Before`/`After`), `false` when dropped `Inside`.
    pub drop_to_gap: bool,
    /// Updated tree hierarchy after applying the move.
    pub nodes: Vec<TreeNode>,
}

/// Arguments evaluated by `Tree::allow_drop` while hovering a candidate drop location.
#[derive(Clone, Debug)]
pub struct TreeAllowDrop {
    pub drag_node: TreeNode,
    pub drop_node: TreeNode,
    pub drop_position: TreeDropPosition,
}

/// Scroll alignment used by `Tree::scroll_to`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeScrollAlign {
    #[default]
    Top,
    Center,
    Bottom,
}

/// Hierarchical data node consumed by [`Tree`](super::Tree) and [`TreeSelect`](crate::data_entry::TreeSelect).
#[derive(Clone)]
pub struct TreeNode {
    pub key: String,
    pub title: String,
    pub icon: Option<IconSource>,
    pub disabled: bool,
    pub disable_checkbox: bool,
    pub children: Vec<TreeNode>,
    pub title_slot: Option<Slot>,
    pub selectable: bool,
    pub checkable: Option<bool>,
    /// Explicit leaf override for async `load_data` (`Some(false)` shows switcher even before children load).
    pub is_leaf: Option<bool>,
    /// Per-node switcher icon override (`demo/switcher-icon.tsx`).
    pub switcher_icon: Option<IconSource>,
}

impl std::fmt::Debug for TreeNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeNode")
            .field("key", &self.key)
            .field("title", &self.title)
            .field("disabled", &self.disabled)
            .field("disable_checkbox", &self.disable_checkbox)
            .field("children", &self.children.len())
            .field("selectable", &self.selectable)
            .field("is_leaf", &self.is_leaf)
            .finish()
    }
}

impl PartialEq for TreeNode {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.title == other.title
            && self.disabled == other.disabled
            && self.disable_checkbox == other.disable_checkbox
            && self.selectable == other.selectable
            && self.checkable == other.checkable
            && self.is_leaf == other.is_leaf
            && self.children == other.children
    }
}

impl TreeNode {
    /// Creates a tree node with plain text title.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            disabled: false,
            disable_checkbox: false,
            children: Vec::new(),
            title_slot: None,
            selectable: true,
            checkable: None,
            is_leaf: None,
            switcher_icon: None,
        }
    }

    /// Creates a tree node using a rich [`Slot`] title while keeping searchable text in `title`.
    pub fn slot(key: impl Into<String>, title: impl Into<Slot>) -> Self {
        let slot = title.into();
        let plain = slot.search_text().unwrap_or_default().to_owned();
        let mut node = Self::new(key, plain);
        node.title_slot = Some(slot);
        node
    }

    /// Sets the custom node icon from a static/dynamic [`IconSource`].
    pub fn icon(mut self, ic: impl Into<IconSource>) -> Self {
        self.icon = Some(ic.into());
        self
    }

    /// Sets a rich [`Slot`] title while retaining `self.title` for search matching and labels.
    pub fn title_slot(mut self, slot: impl Into<Slot>) -> Self {
        let s = slot.into();
        if self.title.is_empty()
            && let Some(plain) = s.search_text()
        {
            self.title = plain.to_owned();
        }
        self.title_slot = Some(s);
        self
    }

    /// Attaches child nodes.
    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    /// Disables selection, expansion, and drag for this node.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Disables only the checkbox for this node (`checkable` mode).
    pub fn disable_checkbox(mut self, disable: bool) -> Self {
        self.disable_checkbox = disable;
        self
    }

    /// Controls whether this node can be selected.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Overrides the tree-level `checkable` flag on this individual node.
    pub fn checkable(mut self, checkable: bool) -> Self {
        self.checkable = Some(checkable);
        self
    }

    /// Marks this node explicitly as leaf (`true`) or async-expandable branch (`false`).
    pub fn is_leaf(mut self, leaf: bool) -> Self {
        self.is_leaf = Some(leaf);
        self
    }

    /// Overrides the switcher icon on this specific node.
    pub fn switcher_icon(mut self, ic: impl Into<IconSource>) -> Self {
        self.switcher_icon = Some(ic.into());
        self
    }

    /// Returns whether this node acts as a leaf (never shows expand switcher).
    pub(crate) fn effective_is_leaf(&self, has_load_data: bool) -> bool {
        match self.is_leaf {
            Some(explicit) => explicit,
            None => self.children.is_empty() && !has_load_data,
        }
    }
}

/// Computes `(checked, indeterminate)` for `node` from `checked_keys` (bottom-up leaf aggregation).
pub fn compute_node_check_state(node: &TreeNode, checked_keys: &[String]) -> (bool, bool) {
    if node.children.is_empty() {
        return (checked_keys.iter().any(|k| k == &node.key), false);
    }
    let mut checked_cnt = 0usize;
    let mut any_indeterminate = false;
    for child in &node.children {
        let (c, ind) = compute_node_check_state(child, checked_keys);
        if c {
            checked_cnt += 1;
        }
        if ind {
            any_indeterminate = true;
        }
    }
    let all = checked_cnt == node.children.len();
    let some = (checked_cnt > 0 && !all) || any_indeterminate;
    (all, some)
}

/// Collects all enabled leaf keys under `node`.
pub fn collect_leaf_keys(node: &TreeNode, out: &mut Vec<String>) {
    if node.children.is_empty() {
        if !node.disabled && !node.disable_checkbox {
            out.push(node.key.clone());
        }
    } else {
        for child in &node.children {
            collect_leaf_keys(child, out);
        }
    }
}

/// Toggles `target_key` inside `checked` using Ant Design hierarchical leaf-cascade rules.
pub fn toggle_tree_node_checked(nodes: &[TreeNode], target_key: &str, checked: &mut Vec<String>) {
    fn find_node<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
        for n in nodes {
            if n.key == key {
                return Some(n);
            }
            if let Some(found) = find_node(&n.children, key) {
                return Some(found);
            }
        }
        None
    }

    let Some(node) = find_node(nodes, target_key) else {
        return;
    };
    let (is_checked, _) = compute_node_check_state(node, checked);
    let mut leaves = Vec::new();
    collect_leaf_keys(node, &mut leaves);
    if is_checked {
        checked.retain(|k| !leaves.iter().any(|l| l == k));
    } else {
        for leaf in leaves {
            if !checked.iter().any(|k| k == &leaf) {
                checked.push(leaf);
            }
        }
    }
}

/// Toggles `target_key` independently without cascading (`check_strictly = true`).
pub fn toggle_tree_node_checked_strict(target_key: &str, checked: &mut Vec<String>) {
    if let Some(pos) = checked.iter().position(|k| k == target_key) {
        checked.remove(pos);
    } else {
        checked.push(target_key.to_owned());
    }
}

/// Returns `true` if `candidate_key` is a strict descendant of `ancestor_key`.
pub fn is_tree_descendant(nodes: &[TreeNode], ancestor_key: &str, candidate_key: &str) -> bool {
    fn contains_key(nodes: &[TreeNode], key: &str) -> bool {
        nodes.iter().any(|n| n.key == key || contains_key(&n.children, key))
    }
    fn find<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
        for n in nodes {
            if n.key == key {
                return Some(n);
            }
            if let Some(found) = find(&n.children, key) {
                return Some(found);
            }
        }
        None
    }
    find(nodes, ancestor_key).is_some_and(|anc| contains_key(&anc.children, candidate_key))
}

/// Finds a node by key in a slice of `TreeNode`.
pub(crate) fn find_tree_node<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
    for n in nodes {
        if n.key == key {
            return Some(n);
        }
        if let Some(found) = find_tree_node(&n.children, key) {
            return Some(found);
        }
    }
    None
}

/// Inserts loaded children into `parent_key` and marks `is_leaf` only if children remain empty when needed.
pub fn insert_tree_node_children(
    nodes: &mut [TreeNode],
    parent_key: &str,
    children: Vec<TreeNode>,
) -> bool {
    for n in nodes {
        if n.key == parent_key {
            n.children = children;
            if n.children.is_empty() {
                n.is_leaf = Some(true);
            }
            return true;
        }
        if insert_tree_node_children(&mut n.children, parent_key, children.clone()) {
            return true;
        }
    }
    false
}

/// Applies an immutable drag-and-drop move returning the reordered forest, or `None` if invalid.
pub fn apply_tree_drop(
    mut nodes: Vec<TreeNode>,
    drag_key: &str,
    drop_key: &str,
    position: TreeDropPosition,
) -> Option<Vec<TreeNode>> {
    if drag_key == drop_key || is_tree_descendant(&nodes, drag_key, drop_key) {
        return None;
    }

    fn take_node(nodes: &mut Vec<TreeNode>, target: &str) -> Option<TreeNode> {
        if let Some(idx) = nodes.iter().position(|n| n.key == target) {
            return Some(nodes.remove(idx));
        }
        for n in nodes {
            if let Some(found) = take_node(&mut n.children, target) {
                return Some(found);
            }
        }
        None
    }

    fn place_node(
        nodes: &mut Vec<TreeNode>,
        drop_key: &str,
        pos: TreeDropPosition,
        payload: TreeNode,
    ) -> Result<(), TreeNode> {
        if let Some(idx) = nodes.iter().position(|n| n.key == drop_key) {
            match pos {
                TreeDropPosition::Before => nodes.insert(idx, payload),
                TreeDropPosition::After => nodes.insert(idx + 1, payload),
                TreeDropPosition::Inside => {
                    nodes[idx].is_leaf = Some(false);
                    nodes[idx].children.push(payload);
                }
            }
            return Ok(());
        }
        let mut carried = payload;
        for n in nodes {
            match place_node(&mut n.children, drop_key, pos, carried) {
                Ok(()) => return Ok(()),
                Err(back) => carried = back,
            }
        }
        Err(carried)
    }

    let dragged = take_node(&mut nodes, drag_key)?;
    match place_node(&mut nodes, drop_key, position, dragged) {
        Ok(()) => Some(nodes),
        Err(_) => None,
    }
}

/// Finds UTF-8 safe case-insensitive match byte ranges in `haystack` for `needle`.
pub(crate) fn find_case_insensitive_ranges(haystack: &str, needle: &str) -> Vec<Range<usize>> {
    if needle.is_empty() || haystack.is_empty() {
        return Vec::new();
    }
    let needle_chars: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_chars.is_empty() {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut search_from = 0usize;
    while search_from < haystack.len() {
        let slice = &haystack[search_from..];
        let mut h_chars = slice.char_indices();
        let mut n_idx = 0usize;
        let mut end_rel = 0usize;
        let mut matched = true;
        while n_idx < needle_chars.len() {
            let Some((byte_off, ch)) = h_chars.next() else {
                matched = false;
                break;
            };
            let ch_end = byte_off + ch.len_utf8();
            let mut ch_lower = ch.to_lowercase();
            let mut sub_ok = true;
            for lc in &mut ch_lower {
                if n_idx >= needle_chars.len() || lc != needle_chars[n_idx] {
                    sub_ok = false;
                    break;
                }
                n_idx += 1;
            }
            if !sub_ok {
                matched = false;
                break;
            }
            end_rel = ch_end;
        }
        if matched && n_idx == needle_chars.len() && end_rel > 0 {
            let abs_start = search_from;
            let abs_end = search_from + end_rel;
            ranges.push(abs_start..abs_end);
            search_from = abs_end;
        } else {
            let step = slice.chars().next().map_or(1, char::len_utf8);
            search_from += step;
        }
    }
    ranges
}

/// Collects keys of every ancestor node that contains at least one descendant matching `query`.
pub fn collect_search_expand_keys(nodes: &[TreeNode], query: &str) -> Vec<String> {
    fn walk(nodes: &[TreeNode], query: &str, out: &mut Vec<String>) -> bool {
        let mut any_here = false;
        for n in nodes {
            let self_hit = !find_case_insensitive_ranges(&n.title, query).is_empty();
            let child_hit = walk(&n.children, query, out);
            if child_hit && !out.iter().any(|k| k == &n.key) {
                out.push(n.key.clone());
            }
            if self_hit || child_hit {
                any_here = true;
            }
        }
        any_here
    }
    if query.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let _ = walk(nodes, query, &mut out);
    out
}

/// Returns `true` if `node` or any descendant title matches `query`.
pub(crate) fn node_or_descendant_matches(node: &TreeNode, query: &str) -> bool {
    if query.is_empty() || !find_case_insensitive_ranges(&node.title, query).is_empty() {
        return true;
    }
    node.children
        .iter()
        .any(|c| node_or_descendant_matches(c, query))
}

/// Flattened visible tree item for virtualization and keyboard tree traversal.
#[derive(Clone)]
pub(crate) struct FlatTreeRow {
    pub node: TreeNode,
    pub depth: usize,
    pub ancestor_last: Vec<bool>,
    pub is_last: bool,
    pub parent_key: Option<String>,
}

/// Flattens visible nodes in visual top-to-bottom order given `expanded_keys`.
pub(crate) fn flatten_visible_tree(
    nodes: &[TreeNode],
    expanded: &[String],
    search_query: &str,
    filter_search: bool,
) -> Vec<FlatTreeRow> {
    fn walk(
        list: &[TreeNode],
        depth: usize,
        parent_key: Option<&str>,
        ancestor_last: &[bool],
        expanded: &[String],
        search_query: &str,
        filter_search: bool,
        out: &mut Vec<FlatTreeRow>,
    ) {
        let visible: Vec<&TreeNode> = list
            .iter()
            .filter(|n| !filter_search || node_or_descendant_matches(n, search_query))
            .collect();
        let len = visible.len();
        for (idx, node) in visible.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            out.push(FlatTreeRow {
                node: node.clone(),
                depth,
                ancestor_last: ancestor_last.to_vec(),
                is_last,
                parent_key: parent_key.map(str::to_owned),
            });
            if !node.children.is_empty() && expanded.iter().any(|k| k == &node.key) {
                let mut next_anc = ancestor_last.to_vec();
                next_anc.push(is_last);
                walk(
                    &node.children,
                    depth + 1,
                    Some(&node.key),
                    &next_anc,
                    expanded,
                    search_query,
                    filter_search,
                    out,
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, 0, None, &[], expanded, search_query, filter_search, &mut out);
    out
}

/// Active drag-and-drop session stored inside [`TreeUiState`].
#[derive(Clone, Debug, Default)]
pub(crate) struct TreeDragUiState {
    pub drag_key: String,
    pub active: bool,
    pub drop_key: Option<String>,
    pub drop_pos: Option<TreeDropPosition>,
    pub valid: bool,
    pub backup_nodes: Vec<TreeNode>,
    pub backup_expanded: Vec<String>,
    pub backup_ordered: Vec<String>,
}

/// Per-instance persistent UI state held inside `WidgetStore`.
#[derive(Clone, Default)]
pub(crate) struct TreeUiState {
    pub expanded_keys: Vec<String>,
    pub seeded_expanded: bool,
    pub selected_keys: Vec<String>,
    pub seeded_selected: bool,
    pub checked_keys: Vec<String>,
    pub seeded_checked: bool,
    pub nodes_override: Option<Vec<TreeNode>>,
    pub loading_keys: Vec<String>,
    pub loaded_keys: Vec<String>,
    pub active_key: Option<String>,
    pub last_search_query: String,
    pub last_scroll_req: Option<(String, u64)>,
    pub last_prop_sig: u64,
    pub has_prop_sig: bool,
    pub node_rects: HashMap<String, [f32; 4]>,
    pub drag: Option<TreeDragUiState>,
}

/// Computes a structural signature over caller-supplied `TreeNode` props.
pub(crate) fn nodes_prop_signature(nodes: &[TreeNode]) -> u64 {
    use std::hash::{Hash, Hasher};
    fn feed(list: &[TreeNode], h: &mut std::collections::hash_map::DefaultHasher) {
        list.len().hash(h);
        for n in list {
            n.key.hash(h);
            n.title.hash(h);
            n.disabled.hash(h);
            n.disable_checkbox.hash(h);
            n.is_leaf.hash(h);
            feed(&n.children, h);
        }
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    feed(nodes, &mut h);
    h.finish()
}

pub(crate) type StrHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
pub(crate) type TreeDropHandler = Rc<dyn Fn(StateAccess<'_>, &TreeDropInfo, &mut Tx)>;
pub(crate) type TreeDragHandler = Rc<dyn Fn(StateAccess<'_>, &TreeDragInfo, &mut Tx)>;
pub(crate) type TreeAllowDropFn = Rc<dyn Fn(&TreeAllowDrop) -> bool>;
pub(crate) type TreeLoadDataFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
pub(crate) type TreeSwitcherFn = Rc<dyn Fn(bool, &UiCtx) -> El>;
pub(crate) type TreeNodeIconFn = Rc<dyn Fn(bool, bool, &UiCtx) -> El>;
