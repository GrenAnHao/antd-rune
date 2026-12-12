//! Ant Design `TreeSelect` (`Data Entry`): tree-structured dropdown selector supporting single &
//! multiple tag pills, search filtering, uncontrolled fallback, Escape dismiss, and `focus_return`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Align, Cursor, El, ScrollSpec, TextEdit, Transition, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::data_display::tree::{Tree, TreeNode};
use crate::data_entry::cascader_tree::apply_select_trigger_chrome;
use crate::data_entry::input::{
    field_affix_color, field_colors, field_pad_x, field_radius, field_text_color,
};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct TreeSelectUiState {
    open: bool,
    selected: Option<Vec<String>>,
    expanded: Option<Vec<String>>,
}

thread_local! {
    static TREE_SEL_UI: RefCell<HashMap<String, TreeSelectUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `TreeSelect` state caches (useful for isolated tests).
pub fn clear_tree_select_cache() {
    TREE_SEL_UI.with(|m| m.borrow_mut().clear());
}

fn find_title<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a str> {
    for n in nodes {
        if n.key == key { return Some(&n.title); }
        if let Some(found) = find_title(&n.children, key) { return Some(found); }
    }
    None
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
/// optional search, uncontrolled fallback, and `focus_return`.
pub struct TreeSelect<'a> {
    key: String,
    nodes: Vec<TreeNode>,
    selected_keys: Vec<String>,
    multiple: bool,
    expanded_keys: Vec<String>,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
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
            expanded_keys: Vec::new(),
            open: None,
            placeholder: "Please select".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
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
    pub fn expanded(mut self, keys: Vec<String>) -> Self { self.expanded_keys = keys; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }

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

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let snap = TREE_SEL_UI.with(|m| m.borrow().get(&self.key).cloned().unwrap_or_default());
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_selected = if self.on_select.is_some() {
            self.selected_keys.clone()
        } else {
            snap.selected.clone().unwrap_or_else(|| self.selected_keys.clone())
        };
        let cur_expanded = if self.on_expand.is_some() {
            self.expanded_keys.clone()
        } else {
            snap.expanded.clone().unwrap_or_else(|| self.expanded_keys.clone())
        };

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            TREE_SEL_UI.with(|m| { m.borrow_mut().entry(k_cl.clone()).or_default().open = false; });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            Some(rune::TxHandler::from_erased(move |_, _| {
                TREE_SEL_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_tog.clone()).or_default();
                    st.open = !st.open;
                });
            }))
        } else {
            None
        };

        let k_sel = self.key.clone();
        let is_multi = self.multiple;
        let init_sel = cur_selected.clone();
        let user_select = self.on_select.clone();
        let emit_select: StrHandler = Rc::new(move |s, k, tx| {
            if let Some(cb) = &user_select {
                cb(s, k, tx);
            } else {
                TREE_SEL_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_sel.clone()).or_default();
                    let list = st.selected.get_or_insert_with(|| init_sel.clone());
                    if is_multi {
                        if let Some(p) = list.iter().position(|x| x == k) { list.remove(p); } else { list.push(k.to_owned()); }
                    } else {
                        *list = vec![k.to_owned()];
                    }
                });
            }
        });

        let k_exp = self.key.clone();
        let init_exp = cur_expanded.clone();
        let user_expand = self.on_expand.clone();
        let emit_expand: StrHandler = Rc::new(move |s, k, tx| {
            if let Some(cb) = &user_expand {
                cb(s, k, tx);
            } else {
                TREE_SEL_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_exp.clone()).or_default();
                    let list = st.expanded.get_or_insert_with(|| init_exp.clone());
                    if let Some(p) = list.iter().position(|x| x == k) { list.remove(p); } else { list.push(k.to_owned()); }
                });
            }
        });

        let content_el = if cur_selected.is_empty() {
            text(self.placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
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
                    .child(AntIcon::new(&crate::icons::CLOSE).size(10.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme));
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
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(is_open)
            .w_full().min_w(120.0).shrink().min_h(h).px(field_pad_x(size))
            .py(if is_multi { 3.0 } else { 0.0 }).gap(theme.padding_xxs).center_y()
            .fill(bg).radius(radius).focusable(!self.disabled).keyboard_focus_only()
            .child(content_el);

        if self.allow_clear && !self.disabled && !cur_selected.is_empty() {
            let clear_h = if let Some(h_clr) = self.on_clear.take() {
                Some(h_clr)
            } else if self.on_select.is_none() {
                let k_clr = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    TREE_SEL_UI.with(|m| { m.borrow_mut().entry(k_clr.clone()).or_default().selected = Some(Vec::new()); });
                }))
            } else {
                None
            };
            if let Some(h_clr) = clear_h {
                trigger = trigger.child(
                    el().key(format!("{}/clear", self.key)).role("button").label("Clear selection")
                        .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                        .on_press(h_clr)
                        .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme)),
                );
            }
        }

        trigger = trigger.child(AntIcon::new(if is_open { &crate::icons::UP } else { &crate::icons::DOWN }).size(12.0).color(affix_c).build(theme));
        trigger = apply_select_trigger_chrome(trigger, theme, self.variant, self.status, self.disabled, is_open, border, accent, hover_bg);
        if !self.disabled && let Some(t) = toggle_handler {
            trigger = trigger.on_press(t);
        }

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let needle = self.search_edit.map(|e| e.text.trim().to_ascii_lowercase()).unwrap_or_default();
            let mut expanded = cur_expanded;
            let visible_nodes = if needle.is_empty() { self.nodes } else { filter_nodes(&self.nodes, &needle, &mut expanded) };

            let mut popup = col()
                .key(format!("{}/popup", self.key)).min_w(240.0).py(theme.padding_xs).px(theme.padding_xxs).gap(4.0)
                .radius(theme.border_radius_lg).fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(trigger_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0)
                .focus_return(trigger_key);
            if theme.dark { popup = popup.border(1.0, theme.color_border_secondary); }
            popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key)).label("Search tree").single_line()
                    .grow(1.0).min_w(0.0).h_full().align_y(Align::Center)
                    .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder("Search...", theme.color_text_placeholder);
                si = acts.apply(si, false).on_escape_handler(close_handler.clone());
                popup = popup.child(
                    row().w_full().h(28.0).px(8.0).gap(6.0).center_y().radius(theme.border_radius_sm)
                        .fill(theme.color_bg_container).border(1.0, theme.color_border_secondary).border_layout()
                        .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
                        .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_tertiary).build(theme))
                        .child(si),
                );
            }

            let content = if visible_nodes.is_empty() {
                el().w_full().py(16.0).center().child(text("No Data").font(theme.font_sm()).color(theme.color_text_tertiary))
            } else {
                let mut tree = Tree::new(format!("{}/tree", self.key), visible_nodes).expanded(expanded);
                if let Some(sel) = cur_selected.first() { tree = tree.selected(sel.clone()); }
                tree.on_expand_raw(emit_expand);
                let cl_opt = (!is_multi).then(|| close_handler.clone());
                tree.on_select_raw(Rc::new(move |mut s, k, tx| {
                    emit_select(s.reborrow(), k, tx);
                    if let Some(cl) = &cl_opt { cl.call(s, tx); }
                }));
                col().w_full().max_h(260.0).scroll(ScrollSpec { stick_bottom: false }).child(tree.build(theme))
            };
            popup = popup.child(content).on_escape_handler(close_handler);
            layer.push_popup(popup);
        }

        trigger
    }
}
