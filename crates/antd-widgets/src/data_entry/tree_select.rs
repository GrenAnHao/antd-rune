//! Ant Design `TreeSelect` (`Data Entry`): tree-structured dropdown selector supporting single,
//! multiple tag pills, `tree_checkable` + `ShowCheckedStrategy` (`ShowAll`/`ShowParent`/`ShowChild`),
//! `tree_line`, `treeDataSimpleMode` + async `on_load_data`, `max_count`, `placement`, `status`,
//! `suffix`, `prefix`, live search filtering, `PartModifiers<TreeSelectPart>`, full keyboard
//! navigation (`Up`/`Down`/`Left`/`Right`/`Enter`/`Escape`), lazy i18n, and uncontrolled fallback.

#[path = "tree_select_parts.rs"]
mod tree_select_parts;
#[path = "tree_select_popup.rs"]
mod tree_select_popup;

use std::rc::Rc;

use rune::{Cursor, El, TextEdit, Tx, el, row, text};
use rune_headless::{EditActs, StrHandler};

pub use tree_select_parts::{
    TreeSelectCheckedStrategy, TreeSelectLoadDataHandler, TreeSelectNodeRender, TreeSelectPart,
    TreeSelectPopupRender, TreeSelectSimpleNode, TreeSelectValuesHandler,
};

use tree_select_parts::{
    TreeSelectUiState, build_tree_from_simple_nodes, collect_parent_keys, effective_max_count,
    expand_selected_to_leaves, filter_nodes, find_title, flatten_visible_tree,
    format_selected_by_strategy,
};
use tree_select_popup::{
    TreeSelectKbConfig, TreeSelectPopupArgs, build_tree_select_key_handler, render_tree_select_popup,
};

use crate::context::UiCtx;
use crate::data_display::tree::{TreeNode, toggle_tree_node_checked};
use crate::data_entry::auto_complete_parts::PopupMatchWidth;
use crate::data_entry::input::{field_affix_color, field_pad_x, field_radius, field_text_color};
use crate::data_entry::select::{
    MaxTagCount, clear_button_with_icon, compute_responsive_visible_count,
};
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, IconSource, PartModifiers, PopupFrame, Slot};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// Tree-structured dropdown selector (`TreeSelect`) with single/multiple/checkable modes,
/// `ShowCheckedStrategy`, `treeDataSimpleMode` + lazy `on_load_data`, `placement`, `status`,
/// `suffix`, `PartModifiers<TreeSelectPart>`, full keyboard nav, and uncontrolled fallback.
pub struct TreeSelect<'a> {
    key: String,
    nodes: Vec<TreeNode>,
    selected_keys: Vec<String>,
    multiple: bool,
    tree_checkable: bool,
    tree_check_strictly: bool,
    tree_line: bool,
    tree_default_expand_all: bool,
    strategy: TreeSelectCheckedStrategy,
    max_count: Option<usize>,
    max_tag_count: Option<MaxTagCount>,
    expanded_keys: Vec<String>,
    loading_keys: Vec<String>,
    non_leaf_keys: Vec<String>,
    open: Option<bool>,
    placeholder: Option<String>,
    not_found_content: Option<String>,
    not_found_slot: Option<Slot>,
    prefix: Option<Slot>,
    suffix_icon: Option<IconSource>,
    suffix_slot: Option<Slot>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    match_select_width: PopupMatchWidth,
    width: Option<f32>,
    disabled: bool,
    allow_clear: bool,
    searchable: bool,
    node_render: Option<TreeSelectNodeRender>,
    popup_render: Option<TreeSelectPopupRender>,
    parts: PartModifiers<TreeSelectPart>,
    search_edit: Option<&'a TextEdit>,
    on_search_edit: Option<EditActs>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_clear: Option<rune::TxHandler>,
    on_select: Option<StrHandler>,
    on_change_values: Option<TreeSelectValuesHandler>,
    on_expand: Option<StrHandler>,
    on_load_data: Option<TreeSelectLoadDataHandler>,
}

impl<'a> TreeSelect<'a> {
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            selected_keys: Vec::new(),
            multiple: false,
            tree_checkable: false,
            tree_check_strictly: false,
            tree_line: false,
            tree_default_expand_all: false,
            strategy: TreeSelectCheckedStrategy::ShowChild,
            max_count: None,
            max_tag_count: None,
            expanded_keys: Vec::new(),
            loading_keys: Vec::new(),
            non_leaf_keys: Vec::new(),
            open: None,
            placeholder: None,
            not_found_content: None,
            not_found_slot: None,
            prefix: None,
            suffix_icon: None,
            suffix_slot: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            match_select_width: PopupMatchWidth::MatchTrigger,
            width: None,
            disabled: false,
            allow_clear: false,
            searchable: false,
            node_render: None,
            popup_render: None,
            parts: PartModifiers::new(),
            search_edit: None,
            on_search_edit: None,
            on_toggle: None,
            on_close: None,
            on_clear: None,
            on_select: None,
            on_change_values: None,
            on_expand: None,
            on_load_data: None,
        }
    }

    /// Constructs a `TreeSelect` from flat `treeDataSimpleMode` records `(id, pId, value, title)`.
    pub fn from_simple(key: impl Into<String>, simple_nodes: Vec<TreeSelectSimpleNode>) -> Self {
        let (nodes, non_leaf_keys, loading_keys) = build_tree_from_simple_nodes(&simple_nodes);
        Self::new(key, nodes)
            .non_leaf_keys(non_leaf_keys)
            .loading_keys(loading_keys)
    }

    pub fn simple_tree(mut self, simple_nodes: Vec<TreeSelectSimpleNode>) -> Self {
        let (nodes, non_leaf_keys, loading_keys) = build_tree_from_simple_nodes(&simple_nodes);
        self.nodes = nodes;
        self.non_leaf_keys = non_leaf_keys;
        self.loading_keys = loading_keys;
        self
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

    pub fn tree_checkable(mut self, checkable: bool) -> Self {
        self.tree_checkable = checkable;
        if checkable {
            self.multiple = true;
        }
        self
    }

    pub fn tree_check_strictly(mut self, strictly: bool) -> Self {
        self.tree_check_strictly = strictly;
        self
    }

    pub fn show_checked_strategy(mut self, strategy: TreeSelectCheckedStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    pub fn tree_line(mut self, line: bool) -> Self { self.tree_line = line; self }
    pub fn tree_default_expand_all(mut self, expand_all: bool) -> Self {
        self.tree_default_expand_all = expand_all;
        self
    }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    pub fn max_tag_count(mut self, max: impl Into<MaxTagCount>) -> Self { self.max_tag_count = Some(max.into()); self }
    pub fn expanded(mut self, keys: Vec<String>) -> Self { self.expanded_keys = keys; self }
    pub fn loading_keys(mut self, keys: Vec<String>) -> Self { self.loading_keys = keys; self }
    pub fn non_leaf_keys(mut self, keys: Vec<String>) -> Self { self.non_leaf_keys = keys; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn not_found_content(mut self, msg: impl Into<String>) -> Self { self.not_found_content = Some(msg.into()); self }
    pub fn not_found_slot(mut self, slot: impl Into<Slot>) -> Self { self.not_found_slot = Some(slot.into()); self }
    pub fn prefix(mut self, pre: impl Into<Slot>) -> Self { self.prefix = Some(pre.into()); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix_icon = Some(icon.into()); self }
    pub fn suffix(mut self, suffix: impl Into<Slot>) -> Self { self.suffix_slot = Some(suffix.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn popup_match_select_width(mut self, mode: impl Into<PopupMatchWidth>) -> Self {
        self.match_select_width = mode.into();
        self
    }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn searchable(mut self, searchable: bool) -> Self { self.searchable = searchable; self }

    pub fn node_render(mut self, f: impl Fn(&UiCtx, &TreeNode) -> El + 'static) -> Self {
        self.node_render = Some(Rc::new(f));
        self
    }
    pub fn popup_render(mut self, f: impl Fn(&UiCtx, El) -> El + 'static) -> Self {
        self.popup_render = Some(Rc::new(f));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<TreeSelectPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(
        mut self,
        part: TreeSelectPart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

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
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }
    pub fn on_change_values<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change_values = Some(Rc::new(move |s: rune::StateAccess<'_>, vals, tx| {
            f(s.downcast::<S>(), vals, tx);
        }));
        self
    }
    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_expand = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }
    pub fn on_load_data<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_load_data = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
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
        let trigger_key = format!("{}/trigger", self.key);
        let measured_w = PopupFrame::measured_trigger_width(cx, &trigger_key);
        let snap = store
            .get::<TreeSelectUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let is_controlled_val = self.on_select.is_some() || self.on_change_values.is_some();
        let cur_selected = if is_controlled_val {
            self.selected_keys.clone()
        } else {
            snap.selected
                .clone()
                .unwrap_or_else(|| self.selected_keys.clone())
        };
        let checked_leaves = if self.tree_checkable {
            expand_selected_to_leaves(&self.nodes, &cur_selected, self.tree_check_strictly)
        } else {
            Vec::new()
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
        let eff_max = effective_max_count(
            self.max_count,
            self.tree_checkable,
            self.tree_check_strictly,
            self.strategy,
        );
        let at_max = is_multi && eff_max.is_some_and(|mc| cur_selected.len() >= mc);

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, TreeSelectUiState::default, |st| {
                st.open = false;
                st.active_key = None;
                st.query.clear();
            });
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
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
                    if !st.open {
                        st.active_key = None;
                        st.query.clear();
                    }
                });
            }))
        } else {
            None
        };

        let k_sel = self.key.clone();
        let init_leaves = if self.tree_checkable {
            checked_leaves.clone()
        } else {
            cur_selected.clone()
        };
        let checkable = self.tree_checkable;
        let check_strictly = self.tree_check_strictly;
        let strategy = self.strategy;
        let all_nodes_check = self.nodes.clone();
        let user_select = self.on_select.take();
        let user_vals = self.on_change_values.take();
        let store_sel = store.clone();
        let scope_sel = scope.to_owned();
        let emit_select: StrHandler = Rc::new(move |mut s, k, tx| {
            if let Some(cb) = &user_select {
                cb(s.reborrow(), k, tx);
            }
            if user_vals.is_some() || !is_controlled_val {
                let mut next_vals = init_leaves.clone();
                if checkable {
                    let prev = next_vals.clone();
                    if check_strictly {
                        if let Some(p) = next_vals.iter().position(|x| x == k) {
                            next_vals.remove(p);
                        } else {
                            next_vals.push(k.to_owned());
                        }
                    } else {
                        toggle_tree_node_checked(&all_nodes_check, k, &mut next_vals);
                    }
                    let formatted = format_selected_by_strategy(
                        &all_nodes_check,
                        &next_vals,
                        strategy,
                        check_strictly,
                    );
                    next_vals = if let Some(mc) = eff_max
                        && formatted.len() > mc
                    {
                        format_selected_by_strategy(
                            &all_nodes_check,
                            &prev,
                            strategy,
                            check_strictly,
                        )
                    } else {
                        formatted
                    };
                } else if is_multi {
                    if let Some(p) = next_vals.iter().position(|x| x == k) {
                        next_vals.remove(p);
                    } else if eff_max.is_none_or(|mc| next_vals.len() < mc) {
                        next_vals.push(k.to_owned());
                    }
                } else {
                    next_vals = vec![k.to_owned()];
                }

                if let Some(cb_vals) = &user_vals {
                    cb_vals(s, next_vals, tx);
                } else {
                    store_sel.update(&scope_sel, &k_sel, TreeSelectUiState::default, |st| {
                        st.selected = Some(next_vals);
                    });
                }
            }
        });

        let k_exp = self.key.clone();
        let init_exp = cur_expanded.clone();
        let user_expand = self.on_expand.take();
        let store_exp = store.clone();
        let scope_exp = scope.to_owned();
        let emit_expand: StrHandler = Rc::new(move |s, k, tx| {
            if let Some(cb) = &user_expand {
                cb(s, k, tx);
            } else {
                store_exp.update(&scope_exp, &k_exp, TreeSelectUiState::default, |st| {
                    let list = st.expanded.get_or_insert_with(|| init_exp.clone());
                    if let Some(p) = list.iter().position(|x| x == k) {
                        list.remove(p);
                    } else {
                        list.push(k.to_owned());
                    }
                });
            }
        });

        let needle = if let Some(ed) = self.search_edit {
            ed.text.trim().to_ascii_lowercase()
        } else if has_builtin_search {
            snap.query.trim().to_ascii_lowercase()
        } else {
            String::new()
        };
        let mut popup_expanded = cur_expanded;
        let visible_nodes = if needle.is_empty() {
            self.nodes.clone()
        } else {
            filter_nodes(&self.nodes, &needle, &mut popup_expanded)
        };
        let mut visible_rows = Vec::new();
        flatten_visible_tree(&visible_nodes, &popup_expanded, &self.non_leaf_keys, &mut visible_rows);

        let kb_cfg = Rc::new(TreeSelectKbConfig {
            key: self.key.clone(),
            nodes: visible_nodes.clone(),
            visible_rows,
            is_multi,
            emit_select: emit_select.clone(),
            emit_expand: emit_expand.clone(),
            on_load_data: self.on_load_data.clone(),
            close_handler: close_handler.clone(),
            toggle_handler: toggle_handler.clone(),
        });

        let content_el = if cur_selected.is_empty() {
            text(placeholder.clone())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(theme.color_text_placeholder)
        } else if !is_multi {
            let k = &cur_selected[0];
            let lbl = find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned();
            text(lbl).grow(1.0).truncate().font(font).color(fg)
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            let labels: Vec<String> = cur_selected
                .iter()
                .map(|k| find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned())
                .collect();
            let visible_n = match self.max_tag_count {
                Some(MaxTagCount::Count(m)) => m.min(cur_selected.len()),
                Some(MaxTagCount::Responsive) => {
                    let avail = (measured_w.or(self.width).unwrap_or(240.0) - 52.0).max(40.0);
                    compute_responsive_visible_count(avail, &labels, theme.font_sm().size)
                }
                None => cur_selected.len(),
            };
            for (idx, k) in cur_selected.iter().take(visible_n).enumerate() {
                let lbl = labels[idx].clone();
                let mut x = el()
                    .key(format!("{}/tag-x-{idx}", self.key))
                    .role("button")
                    .label(format!("Remove {lbl}"))
                    .w(14.0)
                    .h(14.0)
                    .center()
                    .cursor(if self.disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
                    .hover_group_pointer()
                    .preserve_focus_on_press(true)
                    .keyboard_focus_only()
                    .child(
                        AntIcon::new(&crate::icons::CLOSE)
                            .size(10.0)
                            .color(theme.color_text_tertiary)
                            .group_color(theme.color_text)
                            .build(cx),
                    );
                if !self.disabled {
                    let sh = emit_select.clone();
                    let key_owned = k.clone();
                    x = x.on_press(rune::TxHandler::from_erased(move |s, tx| {
                        sh(s, &key_owned, tx)
                    }));
                }
                let chip = row()
                    .key(format!("{}/chip-{k}", self.key))
                    .px(6.0)
                    .py(2.0)
                    .gap(4.0)
                    .center_y()
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_fill_secondary)
                    .child(text(lbl).font(theme.font_sm()).color(fg))
                    .child(x);
                tags = tags.child(self.parts.apply_part(TreeSelectPart::Tag, chip, theme));
            }
            if cur_selected.len() > visible_n {
                let rem = cur_selected.len() - visible_n;
                let rest = el()
                    .key(format!("{}/tag-rest", self.key))
                    .px(6.0)
                    .py(2.0)
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_fill_secondary)
                    .child(
                        text(format!("+{rem} ..."))
                            .font(theme.font_sm())
                            .color(theme.color_text_secondary),
                    );
                tags = tags.child(self.parts.apply_part(TreeSelectPart::Tag, rest, theme));
            }
            tags
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(placeholder)
            .expanded(is_open)
            .min_w(120.0)
            .shrink()
            .min_h(h)
            .px(field_pad_x(size))
            .py(if is_multi && !cur_selected.is_empty() {
                3.0
            } else {
                0.0
            })
            .gap(theme.padding_xxs)
            .center_y()
            .radius(radius)
            .focusable(!self.disabled)
            .keyboard_focus_only();
        trigger = if let Some(w) = self.width {
            trigger.w(w)
        } else {
            trigger.w_full()
        };
        trigger = PopupFrame::attach_trigger_width_observer(
            trigger,
            cx,
            trigger_key.clone(),
            is_open,
        );
        if let Some(pre) = self.prefix {
            let pre_el = el().color(affix_c).child(pre.render_styled(cx, font, affix_c));
            trigger = trigger.child(self.parts.apply_part(TreeSelectPart::Prefix, pre_el, theme));
        }
        trigger = trigger.child(content_el);

        if is_multi && let Some(mc) = eff_max {
            trigger = trigger.child(
                text(format!("{}/{mc}", cur_selected.len()))
                    .font(theme.font_sm())
                    .color(if at_max {
                        theme.warning.base
                    } else {
                        theme.color_text_tertiary
                    }),
            );
        }

        if self.allow_clear && !self.disabled && !cur_selected.is_empty() {
            let clear_h = if let Some(h_clr) = self.on_clear.take() {
                Some(h_clr)
            } else if let Some(cb_vals) = self.on_change_values.clone() {
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    cb_vals(s, Vec::new(), tx)
                }))
            } else if !is_controlled_val {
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
                let clr = clear_button_with_icon(
                    cx,
                    format!("{}/clear", self.key),
                    "Clear selection",
                    &crate::icons::CLOSE_CIRCLE_FILLED,
                    true,
                    Some(h_clr),
                );
                trigger = trigger.child(self.parts.apply_part(TreeSelectPart::ClearButton, clr, theme));
            }
        }

        let suffix_el = if let Some(slot) = self.suffix_slot {
            el().color(affix_c).child(slot.render_styled(cx, font, affix_c))
        } else if let Some(icon) = self.suffix_icon {
            AntIcon::new(icon).size(12.0).color(affix_c).build(cx)
        } else if is_open && (self.searchable || self.search_edit.is_some()) {
            AntIcon::new(&crate::icons::SEARCH).size(12.0).color(affix_c).build(cx)
        } else {
            AntIcon::new(if is_open {
                &crate::icons::UP
            } else {
                &crate::icons::DOWN
            })
            .size(12.0)
            .color(affix_c)
            .build(cx)
        };
        trigger = trigger.child(self.parts.apply_part(TreeSelectPart::Suffix, suffix_el, theme));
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
            trigger = trigger
                .cursor(Cursor::Pointer)
                .on_key_handler(build_tree_select_key_handler(cx, Rc::clone(&kb_cfg), is_open, false));
            if let Some(t) = toggle_handler {
                trigger = trigger.on_press(t);
            }
            if is_open {
                trigger = trigger.on_escape_handler(close_handler.clone());
            }
        }
        trigger = self.parts.apply_part(TreeSelectPart::Trigger, trigger, theme);

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let popup = render_tree_select_popup(
                cx,
                TreeSelectPopupArgs {
                    key: &self.key,
                    trigger_key,
                    placement: self.placement,
                    match_width: self.match_select_width,
                    width: self.width,
                    search_edit: self.search_edit,
                    on_search_edit: self.on_search_edit,
                    has_builtin_search,
                    query: &snap.query,
                    search_placeholder,
                    empty_text,
                    not_found_slot: self.not_found_slot,
                    visible_nodes,
                    expanded: popup_expanded,
                    checked_leaves,
                    cur_selected,
                    active_key: snap.active_key,
                    is_multi,
                    checkable: self.tree_checkable,
                    check_strictly: self.tree_check_strictly,
                    show_line: self.tree_line,
                    at_max,
                    loading_keys: &self.loading_keys,
                    non_leaf_keys: &self.non_leaf_keys,
                    node_render: self.node_render.as_ref(),
                    popup_render: self.popup_render,
                    parts: &self.parts,
                    emit_expand,
                    emit_select,
                    on_load_data: self.on_load_data.as_ref(),
                    close_handler,
                    key_handler_popup: build_tree_select_key_handler(cx, Rc::clone(&kb_cfg), true, false),
                    key_handler_search_edit: build_tree_select_key_handler(cx, Rc::clone(&kb_cfg), true, false),
                    key_handler_search_builtin: build_tree_select_key_handler(cx, kb_cfg, true, true),
                },
            );
            cx.push_popup(popup);
        }

        self.parts.apply_root(trigger, theme)
    }
}
