//! Ant Design `Tree` and `DirectoryTree` with cascading parent/child check state (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless::StrHandler;

use crate::data_entry::choice::Checkbox;
use crate::icons::AntIcon;
use crate::theme::AntTheme;

/// Node in an Ant Design `Tree` or `TreeSelect`.
#[derive(Clone)]
pub struct TreeNode {
    pub key: String,
    pub title: String,
    pub icon: Option<&'static rune::Icon>,
    pub disabled: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            icon: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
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

/// Ant Design `Tree` / `DirectoryTree` component.
pub struct Tree {
    key: String,
    nodes: Vec<TreeNode>,
    expanded_keys: Vec<String>,
    selected_key: Option<String>,
    checked_keys: Vec<String>,
    checkable: bool,
    directory_mode: bool,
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

    pub fn build(self, theme: &AntTheme) -> El {
        let mut root = col().key(self.key.clone()).role("tree").w_full().gap(2.0);
        for node in &self.nodes {
            root = root.child(self.render_node(node, 0, theme));
        }
        root
    }

    fn render_node(&self, node: &TreeNode, depth: usize, theme: &AntTheme) -> El {
        let has_children = !node.children.is_empty();
        let is_expanded = self.expanded_keys.iter().any(|k| k == &node.key);
        let is_selected = self.selected_key.as_deref() == Some(node.key.as_str());

        let row_bg = if is_selected {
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
            .pl(depth as f32 * 24.0 + 4.0)
            .pr(8.0)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(row_bg);
        if !node.disabled {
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

        // Expand/collapse switcher (24px slot + 12px official caret icon)
        if has_children {
            let caret = if is_expanded {
                &crate::icons::CARET_DOWN
            } else {
                &crate::icons::CARET_RIGHT
            };
            let sw_fg = if is_selected && self.directory_mode {
                theme.components.button_primary_color
            } else {
                theme.color_text_tertiary
            };
            let mut sw_ic = AntIcon::new(caret).size(12.0).color(sw_fg);
            if !(is_selected && self.directory_mode) {
                sw_ic = sw_ic.group_color(theme.color_text);
            }
            let sw_hover = if is_selected && self.directory_mode {
                theme.components.button_primary_color.alpha(0.16)
            } else {
                theme.color_bg_text_hover
            };
            let mut sw = el()
                .key(format!("{}/exp-{}", self.key, node.key))
                .role("button")
                .label(if is_expanded { "Collapse" } else { "Expand" })
                .w(24.0)
                .h(24.0)
                .radius(theme.border_radius_sm)
                .center()
                .hover_group_pointer()
                .hover_fill(sw_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(sw_ic.build(theme));
            if let Some(eh) = self.on_expand.clone() {
                let k = node.key.clone();
                sw = sw.on_press(rune::TxHandler::from_erased(move |s, tx| eh(s, &k, tx)));
            }
            r = r.child(sw);
        } else {
            r = r.child(el().w(24.0).h(24.0));
        }

        if self.checkable {
            let (chk, ind) = compute_node_check_state(node, &self.checked_keys);
            let mut cb = Checkbox::new(format!("{}/chk-{}", self.key, node.key), chk)
                .indeterminate(ind)
                .disabled(node.disabled)
                .aria_label(format!("Check {}", node.title));
            if !node.disabled {
                if let Some(ch) = self.on_check.clone() {
                    let k = node.key.clone();
                    cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| ch(s, &k, tx)));
                }
            }
            r = r.child(el().pr(2.0).center_y().child(cb.build(theme)));
        }

        let icon_glyph = node.icon.or_else(|| {
            if self.directory_mode {
                Some(if has_children {
                    if is_expanded {
                        &crate::icons::FOLDER_OPEN
                    } else {
                        &crate::icons::FOLDER
                    }
                } else {
                    &crate::icons::FILE_TEXT
                })
            } else {
                None
            }
        });

        let mut title_el = row()
            .key(format!("{}/title-{}", self.key, node.key))
            .role("button")
            .label(node.title.clone())
            .focusable(!node.disabled)
            .keyboard_focus_only()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .px(4.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .cursor(if node.disabled { Cursor::NotAllowed } else { Cursor::Pointer });
        if let Some(ic) = icon_glyph {
            title_el = title_el.child(AntIcon::new(ic).size(14.0).color(fg).build(theme));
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
            .gap(2.0)
            .child(r);
        if has_children && is_expanded {
            for child in &node.children {
                branch = branch.child(self.render_node(child, depth + 1, theme));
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
