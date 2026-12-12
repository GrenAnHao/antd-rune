//! Ant Design `Cascader` and `TreeSelect` hierarchical dropdowns (`Data Entry`).

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, ScrollSpec, TextEdit, Transition, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::data_display::tree::{Tree, TreeNode};
use crate::data_entry::input::{
    field_affix_color, field_colors, field_hover_border, field_pad_x, field_radius, field_text_color,
};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

fn apply_select_trigger_chrome(
    mut trigger: El,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
    border: Option<Color>,
    accent: Color,
    hover_bg: Color,
) -> El {
    let hover_b = field_hover_border(theme, status);
    match (variant, border) {
        (Variant::Underlined, Some(b)) => {
            trigger = trigger
                .border_sides([0.0, 0.0, 1.0, 0.0], if open && !disabled { accent } else { b })
                .border_layout();
            if !disabled {
                trigger = trigger.hover_border(hover_b);
            }
        }
        (Variant::Filled, Some(b)) => {
            trigger = trigger
                .border(1.0, if open && !disabled { accent } else { b })
                .border_layout();
            if !disabled {
                trigger = trigger.hover_fill(hover_bg);
            }
        }
        (Variant::Outlined, Some(b)) => {
            trigger = trigger
                .border(1.0, if open && !disabled { accent } else { b })
                .border_layout();
            if !disabled {
                trigger = trigger.hover_border(hover_b);
                if open {
                    trigger = trigger.box_shadow(theme.focus_ring(accent));
                }
            }
        }
        _ => {}
    }
    if disabled {
        trigger.disabled(true).cursor(Cursor::NotAllowed)
    } else {
        trigger.cursor(Cursor::Pointer)
    }
}

/// Multi-level `Cascader` node.
#[derive(Clone)]
pub struct CascaderNode {
    pub value: String,
    pub label: String,
    pub children: Vec<CascaderNode>,
}

impl CascaderNode {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            children: Vec::new(),
        }
    }

    pub fn children(mut self, children: Vec<CascaderNode>) -> Self {
        self.children = children;
        self
    }
}

/// Multi-column drill-down `Cascader`.
pub struct Cascader {
    key: String,
    nodes: Vec<CascaderNode>,
    path: Vec<String>,
    open: bool,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>>,
}

impl Cascader {
    pub fn new(key: impl Into<String>, nodes: Vec<CascaderNode>, path: Vec<String>) -> Self {
        Self {
            key: key.into(),
            nodes,
            path,
            open: false,
            placeholder: "Please select".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            on_toggle: None,
            on_close: None,
            on_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, path, tx| {
            f(s.downcast::<S>(), path, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let mut labels = Vec::new();
        let mut cur_slice = self.nodes.as_slice();
        for seg in &self.path {
            if let Some(found) = cur_slice.iter().find(|n| &n.value == seg) {
                labels.push(found.label.as_str());
                cur_slice = found.children.as_slice();
            } else {
                break;
            }
        }

        let display = if labels.is_empty() {
            text(self.placeholder.clone())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(theme.color_text_placeholder)
        } else {
            text(labels.join(" / "))
                .grow(1.0)
                .truncate()
                .font(font)
                .color(fg)
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(self.placeholder.clone())
            .expanded(self.open)
            .w_full()
            .min_w(120.0)
            .shrink()
            .h(h)
            .px(field_pad_x(size))
            .gap(theme.padding_xxs)
            .center_y()
            .fill(bg)
            .radius(radius)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(display);

        if self.allow_clear && !self.disabled && !self.path.is_empty() {
            if let Some(chg_h) = self.on_change.clone() {
                trigger = trigger.child(
                    el()
                        .key(format!("{}/clear", self.key))
                        .role("button")
                        .label("Clear selection")
                        .w(16.0)
                        .h(16.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover_group_pointer()
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| chg_h(s, Vec::new(), tx)))
                        .child(
                            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                                .size(12.0)
                                .color(theme.color_text_quaternary)
                                .group_color(theme.color_text_tertiary)
                                .build(theme),
                        ),
                );
            }
        }

        trigger = trigger.child(
            AntIcon::new(if self.open { &crate::icons::UP } else { &crate::icons::DOWN })
                .size(12.0)
                .color(affix_c)
                .build(theme),
        );
        trigger = apply_select_trigger_chrome(
            trigger, theme, self.variant, self.status, self.disabled, self.open, border, accent, hover_bg,
        );
        if !self.disabled {
            if let Some(t) = self.on_toggle {
                trigger = trigger.on_press(t);
            }
        }

        if self.open && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let mut cols_row = row()
                .key(format!("{}/popup", self.key))
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(trigger_key, rune::Side::Bottom, rune::Align::Start, 4.0);
            if theme.dark {
                cols_row = cols_row.border(1.0, theme.color_border_secondary);
            }
            cols_row = theme.apply_shadow(cols_row, &theme.box_shadow_secondary);

            let mut level_nodes: &[CascaderNode] = &self.nodes;
            let mut prefix_path = Vec::new();
            let mut depth = 0usize;
            loop {
                let active_val = self.path.get(depth).cloned();
                let mut col_list = col()
                    .key(format!("{}/col-{depth}", self.key))
                    .min_w(136.0)
                    .max_h(220.0)
                    .padding(theme.padding_xxs)
                    .gap(2.0)
                    .scroll(ScrollSpec { stick_bottom: false });
                if depth > 0 {
                    col_list = col_list
                        .border_sides([0.0, 0.0, 0.0, 1.0], theme.color_split)
                        .border_layout();
                }

                let mut next_nodes: Option<&[CascaderNode]> = None;
                for (i, node) in level_nodes.iter().enumerate() {
                    let is_active = active_val.as_deref() == Some(node.value.as_str());
                    if is_active && !node.children.is_empty() {
                        next_nodes = Some(&node.children);
                    }
                    let mut new_path = prefix_path.clone();
                    new_path.push(node.value.clone());
                    let is_leaf = node.children.is_empty();
                    let chg_h = self.on_change.clone();
                    let close_h = self.on_close.clone();

                    let mut item = row()
                        .key(format!("{}/col-{depth}-item-{i}", self.key))
                        .role("menuitem")
                        .label(node.label.clone())
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .gap(8.0)
                        .center_y()
                        .justify_between()
                        .radius(theme.border_radius_sm)
                        .fill(if is_active { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if is_active {
                            theme.primary.bg
                        } else {
                            theme.color_fill_tertiary
                        })
                        .cursor(Cursor::Pointer)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            if let Some(h) = &chg_h {
                                h(s.reborrow(), new_path.clone(), tx);
                            }
                            if is_leaf {
                                if let Some(cl) = &close_h {
                                    cl.call(s, tx);
                                }
                            }
                        }))
                        .child(
                            text(node.label.clone())
                                .font(if is_active { theme.font_strong() } else { theme.font_base() })
                                .color(theme.color_text),
                        );
                    if !is_leaf {
                        item = item.child(
                            AntIcon::new(&crate::icons::RIGHT)
                                .size(11.0)
                                .color(theme.color_text_tertiary)
                                .build(theme),
                        );
                    }
                    col_list = col_list.child(item);
                }
                cols_row = cols_row.child(col_list);
                if let Some(val) = active_val {
                    prefix_path.push(val);
                }
                match next_nodes {
                    Some(nn) => {
                        level_nodes = nn;
                        depth += 1;
                    }
                    None => break,
                }
            }
            if let Some(close_h) = self.on_close {
                cols_row = cols_row.on_escape_handler(close_h);
            }
            layer.push_popup(cols_row);
        }

        trigger
    }
}

/// Tree-structured dropdown selector (`TreeSelect`) supporting single/multiple tag pills and optional search.
pub struct TreeSelect<'a> {
    key: String,
    nodes: Vec<TreeNode>,
    selected_keys: Vec<String>,
    multiple: bool,
    expanded_keys: Vec<String>,
    open: bool,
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
            open: false,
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
    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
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
        self.on_select = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_expand<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_expand = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        fn find_title<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a str> {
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

        fn filter_nodes(nodes: &[TreeNode], needle: &str, auto_expand: &mut Vec<String>) -> Vec<TreeNode> {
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

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, self.status, self.disabled);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let content_el = if self.selected_keys.is_empty() {
            text(self.placeholder.clone())
                .grow(1.0)
                .truncate()
                .font(font)
                .color(theme.color_text_placeholder)
        } else if !self.multiple {
            let k = &self.selected_keys[0];
            let lbl = find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned();
            text(lbl).grow(1.0).truncate().font(font).color(fg)
        } else {
            let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).center_y();
            for (idx, k) in self.selected_keys.iter().enumerate() {
                let lbl = find_title(&self.nodes, k).unwrap_or(k.as_str()).to_owned();
                let mut x = el()
                    .key(format!("{}/tag-x-{idx}", self.key))
                    .role("button")
                    .label(format!("Remove {lbl}"))
                    .w(14.0)
                    .h(14.0)
                    .center()
                    .cursor(if self.disabled { Cursor::NotAllowed } else { Cursor::Pointer })
                    .hover_group_pointer()
                    .keyboard_focus_only()
                    .child(
                        AntIcon::new(&crate::icons::CLOSE)
                            .size(10.0)
                            .color(theme.color_text_tertiary)
                            .group_color(theme.color_text)
                            .build(theme),
                    );
                if !self.disabled {
                    if let Some(sh) = self.on_select.clone() {
                        let key_owned = k.clone();
                        x = x.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, &key_owned, tx)));
                    }
                }
                tags = tags.child(
                    row()
                        .key(format!("{}/chip-{k}", self.key))
                        .px(6.0)
                        .py(2.0)
                        .gap(4.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(theme.color_fill_secondary)
                        .child(text(lbl).font(theme.font_sm()).color(fg))
                        .child(x),
                );
            }
            tags
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(self.placeholder.clone())
            .expanded(self.open)
            .w_full()
            .min_w(120.0)
            .shrink()
            .min_h(h)
            .px(field_pad_x(size))
            .py(if self.multiple { 3.0 } else { 0.0 })
            .gap(theme.padding_xxs)
            .center_y()
            .fill(bg)
            .radius(radius)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(content_el);

        if self.allow_clear && !self.disabled && !self.selected_keys.is_empty() {
            if let Some(h_clr) = self.on_clear {
                trigger = trigger.child(
                    el()
                        .key(format!("{}/clear", self.key))
                        .role("button")
                        .label("Clear selection")
                        .w(16.0)
                        .h(16.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .hover_group_pointer()
                        .keyboard_focus_only()
                        .on_press(h_clr)
                        .child(
                            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                                .size(12.0)
                                .color(theme.color_text_quaternary)
                                .group_color(theme.color_text_tertiary)
                                .build(theme),
                        ),
                );
            }
        }

        trigger = trigger.child(
            AntIcon::new(if self.open { &crate::icons::UP } else { &crate::icons::DOWN })
                .size(12.0)
                .color(affix_c)
                .build(theme),
        );
        trigger = apply_select_trigger_chrome(
            trigger, theme, self.variant, self.status, self.disabled, self.open, border, accent, hover_bg,
        );
        if !self.disabled {
            if let Some(t) = self.on_toggle {
                trigger = trigger.on_press(t);
            }
        }

        if self.open && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let needle = self
                .search_edit
                .map(|e| e.text.trim().to_ascii_lowercase())
                .unwrap_or_default();
            let mut expanded = self.expanded_keys;
            let visible_nodes = if needle.is_empty() {
                self.nodes
            } else {
                filter_nodes(&self.nodes, &needle, &mut expanded)
            };

            let mut popup = col()
                .key(format!("{}/popup", self.key))
                .min_w(240.0)
                .py(theme.padding_xs)
                .px(theme.padding_xxs)
                .gap(4.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(trigger_key, rune::Side::Bottom, rune::Align::Start, 4.0);
            if theme.dark {
                popup = popup.border(1.0, theme.color_border_secondary);
            }
            popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);

            if let (Some(edit), Some(acts)) = (self.search_edit, self.on_search_edit) {
                let mut si = rune::text_input(edit, theme.font_sm())
                    .key(format!("{}/search", self.key))
                    .label("Search tree")
                    .single_line()
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .align_y(Align::Center)
                    .color(theme.color_text)
                    .caret(theme.primary.base, theme.primary.base.alpha(0.22))
                    .placeholder("Search...", theme.color_text_placeholder);
                si = acts.apply(si, false);
                popup = popup.child(
                    row()
                        .w_full()
                        .h(28.0)
                        .px(8.0)
                        .gap(6.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(theme.color_bg_container)
                        .border(1.0, theme.color_border_secondary)
                        .border_layout()
                        .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
                        .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_tertiary).build(theme))
                        .child(si),
                );
            }

            let content = if visible_nodes.is_empty() {
                el().w_full()
                    .py(16.0)
                    .center()
                    .child(text("No Data").font(theme.font_sm()).color(theme.color_text_tertiary))
            } else {
                let mut tree = Tree::new(format!("{}/tree", self.key), visible_nodes).expanded(expanded);
                if let Some(sel) = self.selected_keys.first() {
                    tree = tree.selected(sel.clone());
                }
                if let Some(exp) = self.on_expand {
                    tree.on_expand_raw(exp);
                }
                if let Some(sel_h) = self.on_select {
                    let close_h = (!self.multiple).then(|| self.on_close.clone()).flatten();
                    tree.on_select_raw(Rc::new(move |mut s, k, tx| {
                        sel_h(s.reborrow(), k, tx);
                        if let Some(cl) = &close_h {
                            cl.call(s, tx);
                        }
                    }));
                }
                col()
                    .w_full()
                    .max_h(260.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(tree.build(theme))
            };
            popup = popup.child(content);
            if let Some(close_h) = self.on_close {
                popup = popup.on_escape_handler(close_h);
            }
            layer.push_popup(popup);
        }

        trigger
    }
}
