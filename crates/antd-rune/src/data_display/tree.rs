//! Ant Design `Tree` and `DirectoryTree` with cascading parent/child check state, connecting lines
//! (`show_line`), custom icons/switcher icons, `block_node`, and uncontrolled fallback (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::context::UiCtx;
use crate::data_entry::choice::Checkbox;
use crate::icons::AntIcon;
use crate::primitives::IconSource;

#[derive(Clone, Default)]
struct TreeUiState {
    expanded: Option<Vec<String>>,
    selected: Option<Option<String>>,
    checked: Option<Vec<String>>,
}

/// Node in an Ant Design `Tree` or `TreeSelect`.
#[derive(Clone)]
pub struct TreeNode {
    pub key: String,
    pub title: String,
    pub icon: Option<IconSource>,
    pub disabled: bool,
    pub disable_checkbox: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            disabled: false,
            disable_checkbox: false,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn disable_checkbox(mut self, disabled: bool) -> Self {
        self.disable_checkbox = disabled;
        self
    }
}

/// Computes `(checked, indeterminate)` for a `TreeNode` given the set of checked leaf keys.
pub fn compute_node_check_state(node: &TreeNode, checked_keys: &[String]) -> (bool, bool) {
    if node.children.is_empty() {
        return (checked_keys.iter().any(|k| k == &node.key), false);
    }
    let mut all_checked = true;
    let mut any_checked = false;
    for child in &node.children {
        let (c, ind) = compute_node_check_state(child, checked_keys);
        if c || ind {
            any_checked = true;
        }
        if !c {
            all_checked = false;
        }
    }
    (all_checked, !all_checked && any_checked)
}

/// Collects all descendant leaf keys (plus self if leaf) for cascading check toggles.
pub fn collect_leaf_keys(node: &TreeNode, out: &mut Vec<String>) {
    if node.children.is_empty() {
        out.push(node.key.clone());
    } else {
        for child in &node.children {
            collect_leaf_keys(child, out);
        }
    }
}

/// Toggles a `TreeNode` (and all its descendant leaves) in a checked leaf-key list.
pub fn toggle_tree_node_checked(nodes: &[TreeNode], target_key: &str, checked: &mut Vec<String>) {
    fn find<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
        for n in nodes {
            if n.key == key {
                return Some(n);
            }
            if let Some(f) = find(&n.children, key) {
                return Some(f);
            }
        }
        None
    }
    let Some(node) = find(nodes, target_key) else {
        return;
    };
    let (is_checked, _) = compute_node_check_state(node, checked);
    let mut leaves = Vec::new();
    collect_leaf_keys(node, &mut leaves);
    if is_checked {
        checked.retain(|k| !leaves.contains(k));
    } else {
        for k in leaves {
            if !checked.contains(&k) {
                checked.push(k);
            }
        }
    }
}

/// Ant Design `Tree` / `DirectoryTree` component with checkable cascade, `show_line`, custom icons,
/// `block_node`, and uncontrolled fallback when callbacks are omitted.
pub struct Tree {
    key: String,
    nodes: Vec<TreeNode>,
    expanded_keys: Vec<String>,
    selected_key: Option<String>,
    checked_keys: Vec<String>,
    checkable: bool,
    directory_mode: bool,
    show_line: bool,
    show_icon: bool,
    block_node: bool,
    switcher_icon: Option<IconSource>,
    on_expand: Option<StrHandler>,
    on_select: Option<StrHandler>,
    on_check: Option<StrHandler>,
}

impl Tree {
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            expanded_keys: Vec::new(),
            selected_key: None,
            checked_keys: Vec::new(),
            checkable: false,
            directory_mode: false,
            show_line: false,
            show_icon: true,
            block_node: true,
            switcher_icon: None,
            on_expand: None,
            on_select: None,
            on_check: None,
        }
    }

    pub fn expanded(mut self, keys: Vec<String>) -> Self {
        self.expanded_keys = keys;
        self
    }

    pub fn selected(mut self, key: impl Into<String>) -> Self {
        self.selected_key = Some(key.into());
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

    pub fn directory(mut self, dir: bool) -> Self {
        self.directory_mode = dir;
        self
    }

    /// Draws connecting tree hierarchy lines and `±` boxed switchers (`tree/demo/line.tsx`).
    pub fn show_line(mut self, show: bool) -> Self {
        self.show_line = show;
        self
    }

    /// Shows or hides node icons (`tree/demo/customized-icon.tsx`).
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    pub fn block_node(mut self, block: bool) -> Self {
        self.block_node = block;
        self
    }

    /// Custom expand/collapse switcher glyph (`tree/demo/switcher-icon.tsx`).
    pub fn switcher_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.switcher_icon = Some(icon.into());
        self
    }

    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_expand = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_check<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_check = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub(crate) fn on_expand_raw(&mut self, h: StrHandler) {
        self.on_expand = Some(h);
    }

    pub(crate) fn on_select_raw(&mut self, h: StrHandler) {
        self.on_select = Some(h);
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let store = cx.store();
        let scope = cx.scope();
        let cached = store.get::<TreeUiState>(scope, &self.key);
        if self.on_expand.is_none() {
            if let Some(exp) = cached.as_ref().and_then(|c| c.expanded.clone()) {
                self.expanded_keys = exp;
            }
            let st = store.clone();
            let sc = scope.to_owned();
            let tk = self.key.clone();
            let init_exp = self.expanded_keys.clone();
            self.on_expand = Some(Rc::new(move |_, k, _| {
                let init = init_exp.clone();
                st.update(&sc, &tk, TreeUiState::default, |state| {
                    let list = state.expanded.get_or_insert_with(|| init);
                    if let Some(pos) = list.iter().position(|x| x == k) {
                        list.remove(pos);
                    } else {
                        list.push(k.to_owned());
                    }
                });
            }));
        }
        if self.on_select.is_none() {
            if let Some(sel) = cached.as_ref().and_then(|c| c.selected.clone()) {
                self.selected_key = sel;
            }
            let st = store.clone();
            let sc = scope.to_owned();
            let tk = self.key.clone();
            self.on_select = Some(Rc::new(move |_, k, _| {
                st.update(&sc, &tk, TreeUiState::default, |state| {
                    state.selected = Some(Some(k.to_owned()));
                });
            }));
        }
        if self.on_check.is_none() && self.checkable {
            if let Some(chk) = cached.as_ref().and_then(|c| c.checked.clone()) {
                self.checked_keys = chk;
            }
            let st = store.clone();
            let sc = scope.to_owned();
            let tk = self.key.clone();
            let init_chk = self.checked_keys.clone();
            let nodes_copy = self.nodes.clone();
            self.on_check = Some(Rc::new(move |_, k, _| {
                let init = init_chk.clone();
                st.update(&sc, &tk, TreeUiState::default, |state| {
                    let list = state.checked.get_or_insert_with(|| init);
                    toggle_tree_node_checked(&nodes_copy, k, list);
                });
            }));
        }

        let mut root = col().key(self.key.clone()).role("tree").w_full().gap(if self.show_line { 0.0 } else { 2.0 });
        let total = self.nodes.len();
        for (idx, node) in self.nodes.iter().enumerate() {
            root = root.child(self.render_node(node, &[], idx + 1 == total, cx));
        }
        root
    }

    fn render_node(&self, node: &TreeNode, ancestor_continues: &[bool], is_last: bool, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let depth = ancestor_continues.len();
        let has_children = !node.children.is_empty();
        let is_expanded = self.expanded_keys.iter().any(|k| k == &node.key);
        let is_selected = self.selected_key.as_deref() == Some(node.key.as_str());
        let full_row_hl = self.directory_mode || self.block_node;

        let row_bg = if is_selected && full_row_hl {
            if self.directory_mode {
                theme.primary.base
            } else {
                theme.primary.bg
            }
        } else {
            Color::TRANSPARENT
        };

        let mut r = row()
            .key(format!("{}/node-{}", self.key, node.key))
            .role("treeitem")
            .label(node.title.clone())
            .a11y_selected(is_selected)
            .w_full()
            .h(28.0)
            .pr(8.0)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(row_bg);

        if self.show_line {
            r = r.pl(4.0);
            for &cont in ancestor_continues {
                let mut indent = el().w(24.0).h(28.0);
                if cont {
                    indent = indent.child(
                        el().w(1.0)
                            .h(28.0)
                            .fill(theme.color_border)
                            .pin(Some(11.5), Some(0.0), None, None),
                    );
                }
                r = r.child(indent);
            }
        } else {
            r = r.pl(depth as f32 * 24.0 + 4.0);
        }

        if !node.disabled && full_row_hl {
            r = r.hover_fill(if is_selected {
                row_bg
            } else {
                theme.color_fill_tertiary
            });
        }

        let fg = if node.disabled {
            theme.color_text_disabled
        } else if is_selected && self.directory_mode {
            theme.components.button_primary_color
        } else if is_selected {
            theme.primary.base
        } else {
            theme.color_text
        };

        // Expand/collapse switcher (24px slot)
        if has_children {
            let sw_fg = if is_selected && self.directory_mode {
                theme.components.button_primary_color
            } else {
                theme.color_text_tertiary
            };
            let sw_hover = if is_selected && self.directory_mode {
                theme.components.button_primary_color.alpha(0.16)
            } else {
                theme.color_bg_text_hover
            };
            let sw_glyph = if self.show_line {
                let box_ic = if is_expanded { &crate::icons::MINUS } else { &crate::icons::PLUS };
                el().w(14.0)
                    .h(14.0)
                    .radius(2.0)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border)
                    .center()
                    .child(AntIcon::new(box_ic).size(9.0).color(theme.color_text_secondary).build(cx))
            } else if let Some(custom_sw) = self.switcher_icon.clone() {
                let mut ic = AntIcon::new(custom_sw)
                    .size(12.0)
                    .color(sw_fg)
                    .rotate(if is_expanded { 0.0 } else { -90.0 })
                    .build(cx);
                if theme.motion {
                    ic = ic.animated_changes();
                }
                ic
            } else {
                let caret = if is_expanded {
                    &crate::icons::CARET_DOWN
                } else {
                    &crate::icons::CARET_RIGHT
                };
                let mut sw_ic = AntIcon::new(caret).size(12.0).color(sw_fg);
                if !(is_selected && self.directory_mode) {
                    sw_ic = sw_ic.group_color(theme.color_text);
                }
                sw_ic.build(cx)
            };

            let sw_lbl = if is_expanded {
                locale.typography.collapse.clone()
            } else {
                locale.typography.expand.clone()
            };
            let mut sw = el()
                .key(format!("{}/exp-{}", self.key, node.key))
                .role("button")
                .label(sw_lbl)
                .w(24.0)
                .h(24.0)
                .radius(theme.border_radius_sm)
                .center()
                .hover_group_pointer()
                .hover_fill(sw_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(sw_glyph);
            if let Some(eh) = self.on_expand.clone() {
                let k = node.key.clone();
                sw = sw.on_press(rune::TxHandler::from_erased(move |s, tx| eh(s, &k, tx)));
            }
            r = r.child(sw);
        } else if self.show_line {
            let v_h = if is_last { 14.0 } else { 28.0 };
            let leaf_conn = el()
                .w(24.0)
                .h(28.0)
                .child(el().w(1.0).h(v_h).fill(theme.color_border).pin(Some(11.5), Some(0.0), None, None))
                .child(el().w(10.0).h(1.0).fill(theme.color_border).pin(Some(11.5), Some(13.5), None, None));
            r = r.child(leaf_conn);
        } else {
            r = r.child(el().w(24.0).h(24.0));
        }

        if self.checkable {
            let (chk, ind) = compute_node_check_state(node, &self.checked_keys);
            let chk_disabled = node.disabled || node.disable_checkbox;
            let mut cb = Checkbox::new(format!("{}/chk-{}", self.key, node.key), chk)
                .indeterminate(ind)
                .disabled(chk_disabled)
                .aria_label(format!("Check {}", node.title));
            if !chk_disabled {
                if let Some(ch) = self.on_check.clone() {
                    let k = node.key.clone();
                    cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| ch(s, &k, tx)));
                }
            }
            r = r.child(el().pr(2.0).center_y().child(cb.build(cx)));
        }

        let icon_glyph: Option<IconSource> = if self.show_icon {
            node.icon.clone().or_else(|| {
                if self.directory_mode {
                    Some(
                        if has_children {
                            if is_expanded {
                                &crate::icons::FOLDER_OPEN
                            } else {
                                &crate::icons::FOLDER
                            }
                        } else {
                            &crate::icons::FILE_TEXT
                        }
                        .into(),
                    )
                } else {
                    None
                }
            })
        } else {
            None
        };

        let mut title_el = row()
            .key(format!("{}/title-{}", self.key, node.key))
            .role("button")
            .label(node.title.clone())
            .focusable(!node.disabled)
            .keyboard_focus_only()
            .h(24.0)
            .px(4.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .cursor(if node.disabled { Cursor::NotAllowed } else { Cursor::Pointer });
        if full_row_hl {
            title_el = title_el.grow(1.0).min_w(0.0).h_full();
        } else {
            title_el = title_el
                .w_fit()
                .fill(if is_selected { theme.primary.bg } else { Color::TRANSPARENT });
            if !node.disabled && !is_selected {
                title_el = title_el.hover_fill(theme.color_fill_tertiary);
            }
        }
        if let Some(ic) = icon_glyph {
            title_el = title_el.child(AntIcon::new(ic).size(14.0).color(fg).build(cx));
        }
        title_el = title_el.child(text(node.title.clone()).font(theme.font_base()).color(fg).truncate());
        if node.disabled {
            title_el = title_el.disabled(true);
        } else if let Some(sh) = self.on_select.clone() {
            let k = node.key.clone();
            title_el = title_el.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, &k, tx)));
        }
        r = r.child(title_el);

        let mut branch = col()
            .key(format!("{}/branch-{}", self.key, node.key))
            .w_full()
            .gap(if self.show_line { 0.0 } else { 2.0 })
            .child(r);
        if has_children && is_expanded {
            let mut child_anc = ancestor_continues.to_vec();
            child_anc.push(!is_last);
            let child_len = node.children.len();
            for (ci, child) in node.children.iter().enumerate() {
                branch = branch.child(self.render_node(child, &child_anc, ci + 1 == child_len, cx));
            }
        }
        branch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_cascade_computes_checked_and_indeterminate() {
        let root = TreeNode::new("root", "Root").children(vec![
            TreeNode::new("a", "Leaf A"),
            TreeNode::new("b", "Leaf B"),
        ]);
        let mut checked = vec!["a".to_owned()];
        assert_eq!(compute_node_check_state(&root, &checked), (false, true));

        toggle_tree_node_checked(std::slice::from_ref(&root), "root", &mut checked);
        assert_eq!(compute_node_check_state(&root, &checked), (true, false));
        assert!(checked.contains(&"a".to_owned()) && checked.contains(&"b".to_owned()));

        toggle_tree_node_checked(std::slice::from_ref(&root), "root", &mut checked);
        assert!(checked.is_empty());
        assert_eq!(compute_node_check_state(&root, &checked), (false, false));
    }
}
