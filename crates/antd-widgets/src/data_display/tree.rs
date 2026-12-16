//! Ant Design `Tree` and `DirectoryTree`: checkable cascade/strict checkboxes, directory
//! highlight mode, guide lines, custom switcher/node icons, `Slot` titles, drag-and-drop reorder
//! with drop-position indicator & Escape rollback, keyword search highlight & ancestor auto-expand,
//! async `loadData` lazy children, virtualized rows, `scroll_to`, animated disclosure, and
//! keyboard navigation (`ArrowUp`/`Down`/`Left`/`Right`/`Home`/`End`/`Enter`/`Space`).

use std::rc::Rc;

use rune::{El, StateAccess, Tx, col};

use crate::context::UiCtx;
use crate::primitives::{IconSource, MotionPrimitives, PartModifiers};
use crate::store::WidgetStore;
use crate::theme::AntTheme;

#[path = "tree_dnd.rs"]
mod tree_dnd;
#[path = "tree_row.rs"]
mod tree_row;
#[path = "tree_model.rs"]
mod tree_model;

use tree_dnd::{TreeRenderEnv, resolve_tree_state, update_tree_state};
use tree_row::{render_tree_row, render_virtual_tree};
use tree_model::{
    FlatTreeRow, StrHandler, TreeAllowDropFn, TreeDragHandler, TreeDropHandler, TreeLoadDataFn,
    TreeNodeIconFn, TreeSwitcherFn, flatten_visible_tree, node_or_descendant_matches,
};

pub use tree_model::{
    TreeAllowDrop, TreeDragInfo, TreeDropInfo, TreeDropPosition, TreeExpandAction, TreeNode,
    TreePart, TreeScrollAlign, apply_tree_drop, collect_leaf_keys, collect_search_expand_keys,
    compute_node_check_state, insert_tree_node_children, is_tree_descendant,
    toggle_tree_node_checked, toggle_tree_node_checked_strict,
};

/// Ant Design `Tree` component (`data_display::tree`).
pub struct Tree {
    key: String,
    nodes: Vec<TreeNode>,
    expanded_keys: Vec<String>,
    selected_keys: Vec<String>,
    checked_keys: Vec<String>,
    checkable: bool,
    check_strictly: bool,
    multiple: bool,
    directory: bool,
    expand_action: TreeExpandAction,
    show_line: bool,
    show_leaf_icon: bool,
    show_icon: bool,
    block_node: bool,
    auto_expand_parent: bool,
    search_query: String,
    filter_search: bool,
    draggable: bool,
    item_height: Option<f32>,
    virtual_height: Option<f32>,
    scroll_to: Option<(String, TreeScrollAlign, u64)>,
    switcher_icon: Option<IconSource>,
    switcher_icon_fn: Option<TreeSwitcherFn>,
    node_icon_fn: Option<TreeNodeIconFn>,
    allow_drop: Option<TreeAllowDropFn>,
    on_drag_start: Option<TreeDragHandler>,
    on_drag_enter: Option<TreeDragHandler>,
    on_drag_end: Option<TreeDragHandler>,
    on_drop: Option<TreeDropHandler>,
    on_load_data: Option<TreeLoadDataFn>,
    on_expand: Option<StrHandler>,
    on_select: Option<StrHandler>,
    on_check: Option<StrHandler>,
    parts: PartModifiers<TreePart>,
}

impl Tree {
    /// Creates a new `Tree` instance with an explicit component `key` and root `nodes`.
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            expanded_keys: Vec::new(),
            selected_keys: Vec::new(),
            checked_keys: Vec::new(),
            checkable: false,
            check_strictly: false,
            multiple: false,
            directory: false,
            expand_action: TreeExpandAction::Click,
            show_line: false,
            show_leaf_icon: true,
            show_icon: true,
            block_node: false,
            auto_expand_parent: true,
            search_query: String::new(),
            filter_search: false,
            draggable: false,
            item_height: None,
            virtual_height: None,
            scroll_to: None,
            switcher_icon: None,
            switcher_icon_fn: None,
            node_icon_fn: None,
            allow_drop: None,
            on_drag_start: None,
            on_drag_enter: None,
            on_drag_end: None,
            on_drop: None,
            on_load_data: None,
            on_expand: None,
            on_select: None,
            on_check: None,
            parts: PartModifiers::new(),
        }
    }

    /// Programmatically scrolls a `Tree` (virtual or scrollable) so `node_key` rests at `offset_from_top`.
    pub fn scroll_to_tx(tx: &mut Tx, tree_key: &str, node_key: &str, offset_from_top: f32) {
        tx.scroll_key_to(format!("{tree_key}/node-{node_key}"), offset_from_top);
    }

    /// Delivers lazily loaded child nodes into `WidgetStore` for an uncontrolled `loadData` tree.
    pub fn complete_load_data(
        store: &WidgetStore,
        scope: &str,
        tree_key: &str,
        node_key: &str,
        children: Vec<TreeNode>,
        fallback_nodes: &[TreeNode],
    ) {
        update_tree_state(store, scope, tree_key, |st| {
            let mut next = st
                .nodes_override
                .clone()
                .unwrap_or_else(|| fallback_nodes.to_vec());
            if insert_tree_node_children(&mut next, node_key, children) {
                st.nodes_override = Some(next);
            }
            st.loading_keys.retain(|k| k != node_key);
            if !st.loaded_keys.iter().any(|k| k == node_key) {
                st.loaded_keys.push(node_key.to_owned());
            }
        });
    }

    pub fn expanded(mut self, keys: Vec<String>) -> Self {
        self.expanded_keys = keys;
        self
    }

    pub fn selected(mut self, key: impl Into<String>) -> Self {
        let k = key.into();
        self.selected_keys = if k.is_empty() { Vec::new() } else { vec![k] };
        self
    }

    pub fn selected_keys(mut self, keys: Vec<String>) -> Self {
        self.selected_keys = keys;
        self
    }

    pub fn checked(mut self, keys: Vec<String>) -> Self {
        self.checked_keys = keys;
        self
    }

    pub fn checkable(mut self, checkable: bool) -> Self {
        self.checkable = checkable;
        self
    }

    pub fn check_strictly(mut self, strict: bool) -> Self {
        self.check_strictly = strict;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn directory(mut self, directory: bool) -> Self {
        self.directory = directory;
        self
    }

    pub fn expand_action(mut self, action: TreeExpandAction) -> Self {
        self.expand_action = action;
        self
    }

    pub fn show_line(mut self, show: bool) -> Self {
        self.show_line = show;
        self
    }

    pub fn show_leaf_icon(mut self, show: bool) -> Self {
        self.show_leaf_icon = show;
        self
    }

    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    pub fn block_node(mut self, block: bool) -> Self {
        self.block_node = block;
        self
    }

    pub fn auto_expand_parent(mut self, auto_expand: bool) -> Self {
        self.auto_expand_parent = auto_expand;
        self
    }

    /// Sets the keyword search string for substring highlighting and ancestor auto-expand.
    pub fn search_value(mut self, query: impl Into<String>) -> Self {
        self.search_query = query.into();
        self
    }

    /// Hides branches that have no matching descendants when `search_value` is non-empty.
    pub fn filter_search(mut self, filter: bool) -> Self {
        self.filter_search = filter;
        self
    }

    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    pub fn allow_drop(mut self, f: impl Fn(&TreeAllowDrop) -> bool + 'static) -> Self {
        self.allow_drop = Some(Rc::new(f));
        self
    }

    /// Enables virtualized scrolling (`El::virtual_rows_erased`) with fixed container height.
    pub fn virtual_scroll(mut self, height: f32) -> Self {
        self.virtual_height = Some(height.max(40.0));
        self
    }

    /// Overrides the per-node row height used in inline and virtualized tree layout.
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = Some(height.max(20.0));
        self
    }

    /// Requests scrolling to `node_key` (for example on virtualized or tall trees).
    pub fn scroll_to(mut self, node_key: impl Into<String>) -> Self {
        self.scroll_to = Some((node_key.into(), TreeScrollAlign::Top, 1));
        self
    }

    /// Requests scrolling to `node_key` with explicit alignment and request sequence counter.
    pub fn scroll_to_req(
        mut self,
        node_key: impl Into<String>,
        align: TreeScrollAlign,
        seq: u64,
    ) -> Self {
        self.scroll_to = Some((node_key.into(), align, seq));
        self
    }

    pub fn switcher_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.switcher_icon = Some(icon.into());
        self
    }

    pub fn switcher_icon_fn(mut self, f: impl Fn(bool, &UiCtx) -> El + 'static) -> Self {
        self.switcher_icon_fn = Some(Rc::new(f));
        self
    }

    pub fn node_icon_fn(mut self, f: impl Fn(bool, bool, &UiCtx) -> El + 'static) -> Self {
        self.node_icon_fn = Some(Rc::new(f));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<TreePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn part(mut self, part: TreePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn on_drag_start<S: 'static>(mut self, f: impl Fn(&mut S, &TreeDragInfo) + 'static) -> Self {
        self.on_drag_start = Some(Rc::new(move |s, info, _| {
            f(s.downcast::<S>(), info);
        }));
        self
    }

    pub fn on_drag_start_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &TreeDragInfo, &mut Tx) + 'static,
    ) -> Self {
        self.on_drag_start = Some(Rc::new(f));
        self
    }

    pub fn on_drag_enter<S: 'static>(mut self, f: impl Fn(&mut S, &TreeDragInfo) + 'static) -> Self {
        self.on_drag_enter = Some(Rc::new(move |s, info, _| {
            f(s.downcast::<S>(), info);
        }));
        self
    }

    pub fn on_drag_end<S: 'static>(mut self, f: impl Fn(&mut S, &TreeDragInfo) + 'static) -> Self {
        self.on_drag_end = Some(Rc::new(move |s, info, _| {
            f(s.downcast::<S>(), info);
        }));
        self
    }

    pub fn on_drop<S: 'static>(mut self, f: impl Fn(&mut S, &TreeDropInfo) + 'static) -> Self {
        self.on_drop = Some(Rc::new(move |s, info, _| {
            f(s.downcast::<S>(), info);
        }));
        self
    }

    pub fn on_drop_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &TreeDropInfo, &mut Tx) + 'static,
    ) -> Self {
        self.on_drop = Some(Rc::new(move |s, info, tx| {
            f(s.downcast::<S>(), info, tx);
        }));
        self
    }

    pub fn on_load_data<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_load_data = Some(Rc::new(move |s, k, _| {
            f(s.downcast::<S>(), k);
        }));
        self
    }

    pub fn on_load_data_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_load_data = Some(Rc::new(move |s, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self {
        self.on_expand = Some(Rc::new(move |s, k, _| {
            f(s.downcast::<S>(), k, true);
        }));
        self
    }

    pub fn on_expand_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_expand = Some(Rc::new(move |s, k, tx| {
            f(s.downcast::<S>(), k, true, tx);
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, k, _| {
            f(s.downcast::<S>(), k, true);
        }));
        self
    }

    pub fn on_select_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(move |s, k, tx| {
            f(s.downcast::<S>(), k, true, tx);
        }));
        self
    }

    pub fn on_check<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self {
        self.on_check = Some(Rc::new(move |s, k, _| {
            f(s.downcast::<S>(), k, true);
        }));
        self
    }

    pub fn on_check_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_check = Some(Rc::new(move |s, k, tx| {
            f(s.downcast::<S>(), k, true, tx);
        }));
        self
    }

    #[cfg(feature = "data-entry")]
    pub(crate) fn on_expand_raw(&mut self, h: StrHandler) {
        self.on_expand = Some(h);
    }

    #[cfg(feature = "data-entry")]
    pub(crate) fn on_select_raw(&mut self, h: StrHandler) {
        self.on_select = Some(h);
    }

    /// Builds the `Tree` element under `&UiCtx`.
    #[allow(clippy::too_many_arguments)]
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let item_height = self
            .item_height
            .unwrap_or_else(|| (theme.density.base_control_height() - 4.0).clamp(22.0, 32.0));

        let mut env = TreeRenderEnv {
            tree_key: self.key.clone(),
            store,
            scope,
            effective_nodes: Rc::new(Vec::new()),
            visible_order: Rc::new(Vec::new()),
            checkable: self.checkable,
            check_strictly: self.check_strictly,
            multiple: self.multiple,
            directory: self.directory,
            expand_action: self.expand_action,
            show_line: self.show_line,
            show_leaf_icon: self.show_leaf_icon,
            show_icon: self.show_icon,
            block_node: self.block_node,
            draggable: self.draggable,
            item_height,
            search_query: self.search_query.clone(),
            switcher_icon: self.switcher_icon,
            switcher_icon_fn: self.switcher_icon_fn,
            node_icon_fn: self.node_icon_fn,
            on_expand: self.on_expand,
            on_select: self.on_select,
            on_check: self.on_check,
            on_load_data: self.on_load_data,
            allow_drop: self.allow_drop,
            on_drag_start: self.on_drag_start,
            on_drag_enter: self.on_drag_enter,
            on_drag_end: self.on_drag_end,
            on_drop: self.on_drop,
            parts: self.parts,
        };

        let (nodes, expanded_keys, selected_keys, checked_keys, loading_keys, drag_state) =
            resolve_tree_state(
                &env,
                &self.nodes,
                &self.expanded_keys,
                &self.selected_keys,
                &self.checked_keys,
                self.auto_expand_parent,
            );

        let flat_rows = flatten_visible_tree(
            &nodes,
            &expanded_keys,
            &self.search_query,
            self.filter_search,
        );
        let visible_order: Vec<String> = flat_rows.iter().map(|r| r.node.key.clone()).collect();
        env.effective_nodes = Rc::new(nodes.clone());
        env.visible_order = Rc::new(visible_order);

        let body = if let Some(vh) = self.virtual_height {
            render_virtual_tree(
                flat_rows,
                expanded_keys,
                selected_keys,
                checked_keys,
                loading_keys,
                drag_state,
                vh,
                self.scroll_to,
                cx,
                &env,
            )
        } else {
            let mut root_col = render_inline_subtree(
                &nodes,
                0,
                None,
                &[],
                &expanded_keys,
                &selected_keys,
                &checked_keys,
                &loading_keys,
                drag_state.as_ref(),
                self.filter_search,
                cx,
                &env,
            );
            if let Some((target_key, align, seq)) = self.scroll_to
                && !target_key.is_empty()
            {
                let store_s = env.store.clone();
                let scope_s = env.scope.clone();
                let tk_s = env.tree_key.clone();
                root_col = root_col.on_layout_any(move |rect, tx| {
                    let should_jump = update_tree_state(&store_s, &scope_s, &tk_s, |st| {
                        let next_req = Some((target_key.clone(), seq));
                        if st.last_scroll_req != next_req {
                            st.last_scroll_req = next_req;
                            true
                        } else {
                            false
                        }
                    });
                    if should_jump {
                        let offset = match align {
                            TreeScrollAlign::Top => 0.0,
                            TreeScrollAlign::Center => ((rect[3] - item_height) * 0.5).max(0.0),
                            TreeScrollAlign::Bottom => (rect[3] - item_height).max(0.0),
                        };
                        tx.scroll_key_to(format!("{tk_s}/node-{target_key}"), offset);
                    }
                });
            }
            root_col
        };

        let root_el = col()
            .key(self.key)
            .w_full()
            .gap(0.0)
            .role("tree")
            .child(body);
        env.parts.apply_part(TreePart::Root, root_el, theme)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_inline_subtree(
    nodes: &[TreeNode],
    depth: usize,
    parent_key: Option<&str>,
    ancestor_last: &[bool],
    expanded_keys: &[String],
    selected_keys: &[String],
    checked_keys: &[String],
    loading_keys: &[String],
    drag_state: Option<&tree_model::TreeDragUiState>,
    filter_search: bool,
    cx: &UiCtx,
    env: &TreeRenderEnv,
) -> El {
    let theme = cx.theme();
    let visible: Vec<&TreeNode> = nodes
        .iter()
        .filter(|n| !filter_search || node_or_descendant_matches(n, &env.search_query))
        .collect();
    let len = visible.len();
    let mut stack = col().w_full().gap(0.0);

    for (idx, node) in visible.into_iter().enumerate() {
        let is_last = idx + 1 == len;
        let is_expanded = expanded_keys.iter().any(|k| k == &node.key);
        let is_loading = loading_keys.iter().any(|k| k == &node.key);
        let flat = FlatTreeRow {
            node: node.clone(),
            depth,
            ancestor_last: ancestor_last.to_vec(),
            is_last,
            parent_key: parent_key.map(str::to_owned),
        };
        stack = stack.child(render_tree_row(
            &flat,
            is_expanded,
            is_loading,
            selected_keys,
            checked_keys,
            drag_state,
            cx,
            env,
        ));

        let is_leaf = node.effective_is_leaf(env.on_load_data.is_some());
        if !is_leaf {
            let branch = if is_expanded && !node.children.is_empty() {
                let mut next_anc = ancestor_last.to_vec();
                next_anc.push(is_last);
                render_inline_subtree(
                    &node.children,
                    depth + 1,
                    Some(&node.key),
                    &next_anc,
                    expanded_keys,
                    selected_keys,
                    checked_keys,
                    loading_keys,
                    drag_state,
                    filter_search,
                    cx,
                    env,
                )
            } else {
                col().w_full().gap(0.0)
            };
            let branch = branch.key(format!("{}/branch-{}", env.tree_key, node.key));
            let disc = MotionPrimitives::animated_disclosure_box(branch, is_expanded, theme)
                .key(format!("{}/disc-{}", env.tree_key, node.key));
            stack = stack.child(disc);
        }
    }
    stack
}

/// Ant Design `DirectoryTree` component preset (`tree/demo/directory.tsx`), wrapping [`Tree`]
/// with folder/file icons, full-row selection highlight, and click/double-click folder expansion.
pub struct DirectoryTree(Tree);

impl DirectoryTree {
    /// Creates a `DirectoryTree` with `directory(true)`, `show_icon(true)`, and `block_node(true)`.
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self(
            Tree::new(key, nodes)
                .directory(true)
                .show_icon(true)
                .block_node(true)
                .expand_action(TreeExpandAction::Click),
        )
    }

    pub fn expanded(mut self, keys: Vec<String>) -> Self { self.0 = self.0.expanded(keys); self }
    pub fn selected(mut self, key: impl Into<String>) -> Self { self.0 = self.0.selected(key); self }
    pub fn selected_keys(mut self, keys: Vec<String>) -> Self { self.0 = self.0.selected_keys(keys); self }
    pub fn checked(mut self, keys: Vec<String>) -> Self { self.0 = self.0.checked(keys); self }
    pub fn checkable(mut self, checkable: bool) -> Self { self.0 = self.0.checkable(checkable); self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.0 = self.0.multiple(multiple); self }
    pub fn expand_action(mut self, action: TreeExpandAction) -> Self { self.0 = self.0.expand_action(action); self }
    pub fn show_line(mut self, show: bool) -> Self { self.0 = self.0.show_line(show); self }
    pub fn draggable(mut self, draggable: bool) -> Self { self.0 = self.0.draggable(draggable); self }
    pub fn search_value(mut self, query: impl Into<String>) -> Self { self.0 = self.0.search_value(query); self }
    pub fn virtual_scroll(mut self, height: f32) -> Self { self.0 = self.0.virtual_scroll(height); self }
    pub fn parts(mut self, parts: PartModifiers<TreePart>) -> Self { self.0 = self.0.parts(parts); self }
    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self { self.0 = self.0.on_expand(f); self }
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self { self.0 = self.0.on_select(f); self }
    pub fn on_check<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool) + 'static) -> Self { self.0 = self.0.on_check(f); self }
    pub fn on_drop<S: 'static>(mut self, f: impl Fn(&mut S, &TreeDropInfo) + 'static) -> Self { self.0 = self.0.on_drop(f); self }
    pub fn on_load_data<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self { self.0 = self.0.on_load_data(f); self }

    /// Unwraps the underlying configured [`Tree`] builder.
    pub fn into_tree(self) -> Tree {
        self.0
    }

    /// Builds the `DirectoryTree` element under `&UiCtx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.0.build(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_cascade_check_computes_indeterminate_and_toggles() {
        let root = TreeNode::new("root", "Root").children(vec![
            TreeNode::new("a", "Leaf A"),
            TreeNode::new("b", "Leaf B"),
        ]);
        let mut checked = vec!["a".to_owned()];
        assert_eq!(compute_node_check_state(&root, &checked), (false, true));

        toggle_tree_node_checked(std::slice::from_ref(&root), "root", &mut checked);
        assert_eq!(compute_node_check_state(&root, &checked), (true, false));
        assert_eq!(checked.len(), 2);

        toggle_tree_node_checked(std::slice::from_ref(&root), "root", &mut checked);
        assert_eq!(compute_node_check_state(&root, &checked), (false, false));
        assert!(checked.is_empty());
    }

    #[test]
    fn tree_drop_reorders_and_blocks_descendant_cycles() {
        let nodes = vec![
            TreeNode::new("p1", "Parent 1").children(vec![
                TreeNode::new("c1", "Child 1"),
                TreeNode::new("c2", "Child 2"),
            ]),
            TreeNode::new("p2", "Parent 2"),
        ];
        assert!(apply_tree_drop(nodes.clone(), "p1", "c1", TreeDropPosition::Inside).is_none());

        let moved = apply_tree_drop(nodes, "c1", "p2", TreeDropPosition::Inside).unwrap();
        assert_eq!(moved[0].children.len(), 1);
        assert_eq!(moved[0].children[0].key, "c2");
        assert_eq!(moved[1].children.len(), 1);
        assert_eq!(moved[1].children[0].key, "c1");
    }

    #[test]
    fn search_collects_ancestors_and_load_data_inserts_children() {
        let mut nodes = vec![TreeNode::new("0", "Root").children(vec![
            TreeNode::new("0-0", "Alpha").children(vec![TreeNode::new("0-0-0", "Beta Token")]),
            TreeNode::new("0-1", "Async Parent").is_leaf(false),
        ])];
        let expand = collect_search_expand_keys(&nodes, "beta");
        assert_eq!(expand, vec!["0-0".to_owned(), "0".to_owned()]);

        let inserted = insert_tree_node_children(
            &mut nodes,
            "0-1",
            vec![TreeNode::new("0-1-0", "Loaded Child").is_leaf(true)],
        );
        assert!(inserted);
        assert_eq!(nodes[0].children[1].children.len(), 1);
    }
}
