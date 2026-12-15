//! Ant Design `TreeSelect` (`Data Entry`): tree-structured dropdown selector supporting single,
//! multiple tag pills, `tree_checkable` cascading checkboxes, `tree_line`, `tree_default_expand_all`,
//! `max_count`, `prefix`, live search filtering, lazy i18n, uncontrolled fallback, Escape dismiss,
//! and `focus_return`.

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, TextEdit, Transition, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::context::UiCtx;
use crate::data_display::tree::{Tree, TreeNode, compute_node_check_state, toggle_tree_node_checked};
use crate::data_entry::choice::Checkbox;
use crate::data_entry::input::{field_affix_color, field_pad_x, field_radius, field_text_color};
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, PopupFrame};
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct TreeSelectUiState {
    open: bool,
    selected: Option<Vec<String>>,
    expanded: Option<Vec<String>>,
    query: String,
}

fn find_title<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a str> {
    for n in nodes {
        if n.key == key { return Some(&n.title); }
        if let Some(found) = find_title(&n.children, key) { return Some(found); }
    }
    None
}

fn collect_parent_keys(nodes: &[TreeNode], out: &mut Vec<String>) {
    for n in nodes {
        if !n.children.is_empty() {
            out.push(n.key.clone());
            collect_parent_keys(&n.children, out);
        }
    }
}

fn filter_nodes(nodes: &[TreeNode], needle: &str, auto_expand: &mut Vec<String>) -> Vec<TreeNode> {
    let mut out = Vec::new();
    for n in nodes {
        let matched_self = n.title.to_ascii_lowercase().contains(needle);
        let sub = filter_nodes(&n.children, needle, auto_expand);
        if matched_self || !sub.is_empty() {
            if !sub.is_empty() { auto_expand.push(n.key.clone()); }
            let mut cloned = n.clone();
            if !matched_self { cloned.children = sub; }
            out.push(cloned);
        }
    }
    out
}

/// Tree-structured dropdown selector (`TreeSelect`) supporting single/multiple tag pills,
/// `tree_checkable`, `tree_line`, `max_count`, `prefix`, search, lazy `cx.locale()`,
/// uncontrolled fallback, Escape dismiss, and `focus_return`.
pub struct TreeSelect<'a> {
    key: String,
    nodes: Vec<TreeNode>,
    selected_keys: Vec<String>,
    multiple: bool,
    tree_checkable: bool,
    tree_line: bool,
    tree_default_expand_all: bool,
    max_count: Option<usize>,
    expanded_keys: Vec<String>,
    open: Option<bool>,
    placeholder: Option<String>,
    not_found_content: Option<String>,
    prefix: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    searchable: bool,
    search_edit: Option<&'a TextEdit>,
    on_search_edit: Option<EditActs>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
    on_select: Option<StrHandler>,
    on_expand: Option<StrHandler>,
}

impl<'a> TreeSelect<'a> {
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            selected_keys: Vec::new(),
            multiple: false,
            tree_checkable: false,
            tree_line: false,
            tree_default_expand_all: false,
            max_count: None,
            expanded_keys: Vec::new(),
            open: None,
            placeholder: None,
            not_found_content: None,
            prefix: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            searchable: false,
            search_edit: None,
            on_search_edit: None,
            on_toggle: None,
            on_close: None,
            on_clear: None,
            on_select: None,
            on_expand: None,
        }
    }

    pub fn value(mut self, key: Option<&str>) -> Self {
        self.selected_keys = key.map(|k| vec![k.to_owned()]).unwrap_or_default();
        self
    }

    pub fn values(mut self, keys: Vec<String>) -> Self {
        self.selected_keys = keys;
        self.multiple = true;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    /// Displays cascading `Checkbox` controls inside the dropdown tree (implies `multiple = true`).
    pub fn tree_checkable(mut self, checkable: bool) -> Self {
        self.tree_checkable = checkable;
        if checkable { self.multiple = true; }
        self
    }
    /// Draws subtle tree connector guides along nested levels (official `treeLine`).
    pub fn tree_line(mut self, line: bool) -> Self { self.tree_line = line; self }
    /// Expands all parent nodes by default when `expanded` is empty.
    pub fn tree_default_expand_all(mut self, expand_all: bool) -> Self { self.tree_default_expand_all = expand_all; self }
    /// Limits maximum selectable items in multiple mode (official 5.23+ `maxCount`).
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    pub fn expanded(mut self, keys: Vec<String>) -> Self { self.expanded_keys = keys; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn prefix(mut self, pre: impl Into<String>) -> Self { self.prefix = Some(pre.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    /// Enables built-in uncontrolled search input inside the dropdown popup.
    pub fn searchable(mut self, searchable: bool) -> Self { self.searchable = searchable; self }

    pub fn show_search<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        lens: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        self.search_edit = Some(edit);
        let mut acts = EditActs::new();
        acts.edit(lens);
        self.on_search_edit = Some(acts);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| f(s.downcast::<S>(), k, tx)));
        self
    }

    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_expand = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| f(s.downcast::<S>(), k, tx)));
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn render_tree_node(
        cx: &UiCtx,
        tree_key: &str,
        node: &TreeNode,
        depth: usize,
        expanded: &[String],
        selected: &[String],
        is_multi: bool,
        checkable: bool,
        show_line: bool,
        at_max: bool,
        emit_expand: &StrHandler,
        emit_pick: &StrHandler,
        close_on_pick: Option<&rune::TxHandler>,
    ) -> El {
        let theme = cx.theme();
        let has_children = !node.children.is_empty();
        let is_expanded = expanded.iter().any(|k| k == &node.key);
        let is_selected = selected.iter().any(|k| k == &node.key);
        let row_dis = node.disabled || (is_multi && !checkable && at_max && !is_selected);

        let row_bg = if is_selected && !checkable { theme.primary.bg } else { Color::TRANSPARENT };
        let fg = if row_dis {
            theme.color_text_disabled
        } else if is_selected && !checkable {
            theme.primary.base
        } else {
            theme.color_text
        };

        let mut r = row()
            .key(format!("{tree_key}/node-{}", node.key))
            .role("treeitem")
            .label(node.title.clone())
            .a11y_selected(is_selected)
            .w_full()
            .h(28.0)
            .pl(depth as f32 * 20.0 + 4.0)
            .pr(8.0)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(row_bg);
        if !row_dis {
            r = r.hover_fill(if is_selected && !checkable { theme.primary.bg_hover } else { theme.color_fill_tertiary });
        }

        if has_children {
            let caret = if is_expanded { &crate::icons::CARET_DOWN } else { &crate::icons::CARET_RIGHT };
            let eh = emit_expand.clone();
            let k = node.key.clone();
            let sw = el()
                .key(format!("{tree_key}/exp-{}", node.key))
                .role("button")
                .label(if is_expanded { "Collapse" } else { "Expand" })
                .w(22.0).h(22.0).radius(theme.border_radius_sm).center()
                .hover_group_pointer().hover_fill(theme.color_bg_text_hover)
                .cursor(Cursor::Pointer).focusable(true).keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| eh(s, &k, tx)))
                .child(AntIcon::new(caret).size(11.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(cx));
            r = r.child(sw);
        } else if show_line && depth > 0 {
            r = r.child(el().w(22.0).h(22.0).center().child(el().w(10.0).h(1.0).fill(theme.color_border_secondary)));
        } else {
            r = r.child(el().w(22.0).h(22.0));
        }

        if checkable {
            let (chk, ind) = compute_node_check_state(node, selected);
            let ph = emit_pick.clone();
            let k = node.key.clone();
            let cb_dis = node.disabled || (at_max && !chk);
            let mut cb = Checkbox::new(format!("{tree_key}/chk-{}", node.key), chk)
                .indeterminate(ind)
                .disabled(cb_dis)
                .aria_label(node.title.clone());
            if !cb_dis {
                cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| ph(s, &k, tx)));
            }
            r = r.child(cb.build(cx));
        }

        let mut lbl = row()
            .grow(1.0).min_w(0.0).h_full().center_y().gap(6.0)
            .child(
                text(node.title.clone()).grow(1.0).truncate()
                    .font(if is_selected && !checkable { theme.font_strong() } else { theme.font_base() })
                    .color(fg),
            );
        if is_selected && is_multi && !checkable {
            lbl = lbl.child(AntIcon::new(&crate::icons::CHECK).size(12.0).color(theme.primary.base).build(cx));
        }
        if !row_dis {
            let ph = emit_pick.clone();
            let cl = close_on_pick.cloned();
            let k = node.key.clone();
            lbl = lbl
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    ph(s.reborrow(), &k, tx);
                    if let Some(c) = &cl { c.call(s, tx); }
                }));
        } else {
            lbl = lbl.cursor(Cursor::NotAllowed);
        }
        r = r.child(lbl);

        if has_children && is_expanded {
            let mut branch = col().w_full().gap(2.0).child(r);
            let mut children_col = col().w_full().gap(2.0);
            for ch in &node.children {
                children_col = children_col.child(Self::render_tree_node(
                    cx, tree_key, ch, depth + 1, expanded, selected, is_multi, checkable, show_line, at_max,
                    emit_expand, emit_pick, close_on_pick,
                ));
            }
            if show_line {
                children_col = el()
                    .w_full()
                    .pl(depth as f32 * 20.0 + 14.0)
                    .child(
                        el().w_full()
                            .border_sides([0.0, 0.0, 0.0, 1.0], theme.color_border_secondary)
                            .child(children_col),
                    );
            }
            branch = branch.child(children_col);
            branch
        } else {
            r
        }
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let placeholder = self
            .placeholder
            .unwrap_or_else(|| locale.select.placeholder.clone());
        let search_placeholder = locale.select.search_placeholder.clone();
        let empty_text = self
            .not_found_content
            .unwrap_or_else(|| locale.select.not_found.clone());

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let has_builtin_search = self.search_edit.is_none() && self.searchable;

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let snap = store
            .get::<TreeSelectUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_selected = if self.on_select.is_some() {
            self.selected_keys.clone()
        } else {
            snap.selected.clone().unwrap_or_else(|| self.selected_keys.clone())
        };
        let default_expanded = if self.tree_default_expand_all && self.expanded_keys.is_empty() {
            let mut all = Vec::new();
            collect_parent_keys(&self.nodes, &mut all);
            all
        } else {
            self.expanded_keys.clone()
        };
        let cur_expanded = if self.on_expand.is_some() {
            default_expanded
        } else {
            snap.expanded.clone().unwrap_or(default_expanded)
        };
        let is_multi = self.multiple || self.tree_checkable;
        let at_max = is_multi && self.max_count.is_some_and(|mc| cur_selected.len() >= mc);

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, TreeSelectUiState::default, |st| {
                st.open = false;
                st.query.clear();
            });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            let store_tog = store.clone();
            let scope_tog = scope.to_owned();
            Some(rune::TxHandler::from_erased(move |_, _| {
                store_tog.update(&scope_tog, &k_tog, TreeSelectUiState::default, |st| {
                    st.open = !st.open;
                    if !st.open { st.query.clear(); }
                });
            }))
        } else {
            None
        };

        let k_sel = self.key.clone();
        let init_sel = cur_selected.clone();
        let max_c = self.max_count;
        let checkable = self.tree_checkable;
        let all_nodes_for_check = self.nodes.clone();
        let user_select = self.on_select.clone();
        let store_sel = store.clone();
        let scope_sel = scope.to_owned();
        let emit_select: StrHandler = Rc::new(move |s, k, tx| {
            if let Some(cb) = &user_select {
                cb(s, k, tx);
            } else {
                store_sel.update(&scope_sel, &k_sel, TreeSelectUiState::default, |st| {
                    let list = st.selected.get_or_insert_with(|| init_sel.clone());
                    if checkable {
                        let prev = list.clone();
                        toggle_tree_node_checked(&all_nodes_for_check, k, list);
                        if let Some(mc) = max_c && list.len() > mc {
                            *list = prev;
                        }
                    } else if is_multi {
                        if let Some(p) = list.iter().position(|x| x == k) {
                            list.remove(p);
                        } else if max_c.is_none_or(|mc| list.len() < mc) {
                            list.push(k.to_owned());
                        }
                    } else {
                        *list = vec![k.to_owned()];
                    }
                });
            }
        });

        let k_exp = self.key.clone();
        let init_exp = cur_expanded.clone();
        let user_expand = self.on_expand.clone();
        let store_exp = store.clone();
        let scope_exp = scope.to_owned();
        let emit_expand: StrHandler = Rc::new(move |s, k, tx| {
            if let Some(cb) = &user_expand {
                cb(s, k, tx);
            } else {
                store_exp.update(&scope_exp, &k_exp, TreeSelectUiState::default, |st| {
                    let list = st.expanded.get_or_insert_with(|| init_exp.clone());
                    if let Some(p) = list.iter().position(|x| x == k) { list.remove(p); } else { list.push(k.to_owned()); }
                });
            }
        });

        let content_el = if cur_selected.is_empty() {
            text(placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
        } else if !is_multi {
            let k = &cur_selected[0];
            let lbl = find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned();
            text(lbl).grow(1.0).truncate().font(font).color(fg)
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            for (idx, k) in cur_selected.iter().enumerate() {
                let lbl = find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned();
                let mut x = el()
                    .key(format!("{}/tag-x-{idx}", self.key)).role("button").label(format!("Remove {lbl}"))
                    .w(14.0).h(14.0).center()
                    .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                    .hover_group_pointer().keyboard_focus_only()
                    .child(AntIcon::new(&crate::icons::CLOSE).size(10.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(cx));
                if !self.disabled {
                    let sh = emit_select.clone();
                    let key_owned = k.clone();
                    x = x.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, &key_owned, tx)));
                }
                tags = tags.child(
                    row().key(format!("{}/chip-{k}", self.key)).px(6.0).py(2.0).gap(4.0).center_y()
                        .radius(theme.border_radius_sm).fill(theme.color_fill_secondary)
                        .child(text(lbl).font(theme.font_sm()).color(fg)).child(x),
                );
            }
            tags
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(placeholder).expanded(is_open)
            .w_full().min_w(120.0).shrink().min_h(h).px(field_pad_x(size))
            .py(if is_multi && !cur_selected.is_empty() { 3.0 } else { 0.0 }).gap(theme.padding_xxs).center_y()
            .radius(radius).focusable(!self.disabled).keyboard_focus_only();
        trigger = PopupFrame::attach_trigger_width_observer(trigger, cx, trigger_key.clone(), is_open);
        if let Some(pre) = self.prefix {
            trigger = trigger.child(text(pre).font(font).color(affix_c));
        }
        trigger = trigger.child(content_el);

        if is_multi && let Some(mc) = self.max_count {
            trigger = trigger.child(
                text(format!("{}/{mc}", cur_selected.len()))
                    .font(theme.font_sm())
                    .color(if at_max { theme.warning.base } else { theme.color_text_tertiary }),
            );
        }

        if self.allow_clear && !self.disabled && !cur_selected.is_empty() {
            let clear_h = if let Some(h_clr) = self.on_clear.take() {
                Some(h_clr)
            } else if self.on_select.is_none() {
                let k_clr = self.key.clone();
                let store_c = store.clone();
                let scope_c = scope.to_owned();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    store_c.update(&scope_c, &k_clr, TreeSelectUiState::default, |st| {
                        st.selected = Some(Vec::new());
                    });
                }))
            } else {
                None
            };
            if let Some(h_clr) = clear_h {
                trigger = trigger.child(
                    el().key(format!("{}/clear", self.key)).role("button").label("Clear selection")
                        .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                        .on_press(h_clr)
                        .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(cx)),
                );
            }
        }

        trigger = trigger.child(AntIcon::new(if is_open { &crate::icons::UP } else { &crate::icons::DOWN }).size(12.0).color(affix_c).build(cx));
        trigger = FieldChrome::new(trigger_key.clone())
            .variant(self.variant)
            .size(size)
            .status(self.status)
            .disabled(self.disabled)
            .focused(is_open)
            .track_focus_within(false)
            .radius(radius)
            .apply(trigger, cx);
        if self.disabled {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            trigger = trigger.cursor(Cursor::Pointer);
            if let Some(t) = toggle_handler {
                trigger = trigger.on_press(t);
            }
        }

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let needle = if let Some(ed) = self.search_edit {
                ed.text.trim().to_ascii_lowercase()
            } else if has_builtin_search {
                snap.query.trim().to_ascii_lowercase()
            } else {
                String::new()
            };
            let mut expanded = cur_expanded;
            let visible_nodes = if needle.is_empty() { self.nodes } else { filter_nodes(&self.nodes, &needle, &mut expanded) };
            let pop_w = PopupFrame::measured_or_width(cx, &trigger_key, None, 240.0).max(220.0);
            let pop_trans = if theme.motion {
                Transition::scale(0.96).combined(Transition::opacity())
            } else {
                Transition::none()
            };

            let mut popup = col()
                .key(format!("{}/popup", self.key)).min_w(pop_w).py(theme.padding_xs).px(theme.padding_xxs).gap(4.0)
                .radius(theme.border_radius_lg).fill(theme.color_bg_elevated)
                .transition(pop_trans)
                .anchored_fit(trigger_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0)
                .focus_return(trigger_key);
            if theme.dark { popup = popup.border(1.0, theme.color_border_secondary); }
            popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key)).label("Search tree").single_line()
                    .grow(1.0).min_w(0.0).h_full().align_y(Align::Center)
                    .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder(search_placeholder.clone(), theme.color_text_placeholder);
                si = acts.apply(si, false).on_escape_handler(close_handler.clone());
                popup = popup.child(
                    row().w_full().h(28.0).px(8.0).gap(6.0).center_y().radius(theme.border_radius_sm)
                        .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                        .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
                        .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_tertiary).build(cx))
                        .child(si),
                );
            } else if has_builtin_search {
                let sk = format!("{}/search", self.key);
                let focus_sk = sk.clone();
                let k_q = self.key.clone();
                let store_q = store.clone();
                let scope_q = scope.to_owned();
                let mut sb = row()
                    .key(sk).role("textbox").label("Search tree")
                    .w_full().h(28.0).px(8.0).gap(6.0).center_y().radius(theme.border_radius_sm)
                    .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                    .hover_border(theme.primary.hover).focus_border(theme.primary.base)
                    .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
                    .cursor(Cursor::Text).focusable(true).focus_on_press()
                    .on_press(rune::TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_sk, false)))
                    .on_escape_handler(close_handler.clone())
                    .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| match &ev.key {
                        Key::Text(txt) if !txt.chars().all(char::is_control) => {
                            store_q.update(&scope_q, &k_q, TreeSelectUiState::default, |st| {
                                st.query.push_str(txt);
                            });
                            tx.instant();
                            true
                        }
                        Key::Backspace => {
                            store_q.update(&scope_q, &k_q, TreeSelectUiState::default, |st| {
                                st.query.pop();
                            });
                            tx.instant();
                            true
                        }
                        _ => false,
                    }))
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_tertiary).build(cx))
                    .child(
                        text(if snap.query.is_empty() { search_placeholder } else { snap.query.clone() })
                            .grow(1.0).truncate().font(theme.font_sm())
                            .color(if snap.query.is_empty() { theme.color_text_placeholder } else { theme.color_text }),
                    );
                if !snap.query.is_empty() {
                    let k_clr = self.key.clone();
                    let store_qc = store.clone();
                    let scope_qc = scope.to_owned();
                    sb = sb.child(
                        el().key(format!("{}/search-clear", self.key)).role("button").label("Clear search")
                            .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                            .on_press(rune::TxHandler::from_erased(move |_, tx| {
                                store_qc.update(&scope_qc, &k_clr, TreeSelectUiState::default, |st| {
                                    st.query.clear();
                                });
                                tx.instant();
                            }))
                            .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(cx)),
                    );
                }
                popup = popup.child(sb);
            }

            let content = if visible_nodes.is_empty() {
                col().w_full().py(16.0).center().gap(4.0)
                    .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                    .child(text(empty_text).font(theme.font_sm()).color(theme.color_text_disabled))
            } else if !is_multi && !checkable && !self.tree_line {
                let mut tree = Tree::new(format!("{}/tree", self.key), visible_nodes).expanded(expanded);
                if let Some(sel) = cur_selected.first() { tree = tree.selected(sel.clone()); }
                tree.on_expand_raw(emit_expand);
                let cl_pick = close_handler.clone();
                tree.on_select_raw(Rc::new(move |mut s, k, tx| {
                    emit_select(s.reborrow(), k, tx);
                    cl_pick.call(s, tx);
                }));
                col().w_full().max_h(260.0).scroll(ScrollSpec { stick_bottom: false }).child(tree.build(cx))
            } else {
                let tree_key = format!("{}/tree", self.key);
                let cl_opt = (!is_multi).then_some(&close_handler);
                let mut list = col().key(tree_key.clone()).role("tree").w_full().gap(2.0);
                for n in &visible_nodes {
                    list = list.child(Self::render_tree_node(
                        cx, &tree_key, n, 0, &expanded, &cur_selected, is_multi, checkable, self.tree_line, at_max,
                        &emit_expand, &emit_select, cl_opt,
                    ));
                }
                col().w_full().max_h(260.0).scroll(ScrollSpec { stick_bottom: false }).child(list)
            };
            popup = popup.child(content).on_escape_handler(close_handler);
            cx.push_popup(popup);
        }

        trigger
    }
}
