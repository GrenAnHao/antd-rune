//! Ant Design `Cascader` hierarchical multi-column dropdown (`Data Entry`) with uncontrolled
//! fallback, Escape dismiss, and `focus_return`. (`TreeSelect` lives in `tree_select.rs`.)

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Transition, Tx, col, el, row, text};

use crate::data_entry::input::{
    field_affix_color, field_colors, field_hover_border, field_pad_x, field_radius, field_text_color,
};
pub use crate::data_entry::tree_select::{TreeSelect, clear_tree_select_cache};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
struct CascaderUiState {
    open: bool,
    path: Option<Vec<String>>,
}

thread_local! {
    static CASCADER_UI: RefCell<HashMap<String, CascaderUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Cascader` & `TreeSelect` state caches (useful for isolated tests).
pub fn clear_cascader_cache() {
    CASCADER_UI.with(|m| m.borrow_mut().clear());
    clear_tree_select_cache();
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_select_trigger_chrome(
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
            trigger = trigger.border_sides([0.0, 0.0, 1.0, 0.0], if open && !disabled { accent } else { b }).border_layout();
            if !disabled { trigger = trigger.hover_border(hover_b); }
        }
        (Variant::Filled, Some(b)) => {
            trigger = trigger.border(1.0, if open && !disabled { accent } else { b }).border_layout();
            if !disabled { trigger = trigger.hover_fill(hover_bg); }
        }
        (Variant::Outlined, Some(b)) => {
            trigger = trigger.border(1.0, if open && !disabled { accent } else { b }).border_layout();
            if !disabled {
                trigger = trigger.hover_border(hover_b);
                if open { trigger = trigger.box_shadow(theme.focus_ring(accent)); }
            }
        }
        _ => {}
    }
    if disabled { trigger.disabled(true).cursor(Cursor::NotAllowed) } else { trigger.cursor(Cursor::Pointer) }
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
        Self { value: value.into(), label: label.into(), children: Vec::new() }
    }

    pub fn children(mut self, children: Vec<CascaderNode>) -> Self {
        self.children = children;
        self
    }
}

/// Multi-column drill-down `Cascader` with uncontrolled fallback and `focus_return`.
pub struct Cascader {
    key: String,
    nodes: Vec<CascaderNode>,
    path: Vec<String>,
    open: Option<bool>,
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
            open: None,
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

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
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
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, path, tx| f(s.downcast::<S>(), path, tx)));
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
        let snap = CASCADER_UI.with(|m| m.borrow().get(&self.key).cloned().unwrap_or_default());
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_path = if self.on_change.is_some() {
            self.path.clone()
        } else {
            snap.path.clone().unwrap_or_else(|| self.path.clone())
        };

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            CASCADER_UI.with(|m| { m.borrow_mut().entry(k_cl.clone()).or_default().open = false; });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            Some(rune::TxHandler::from_erased(move |_, _| {
                CASCADER_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_tog.clone()).or_default();
                    st.open = !st.open;
                });
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let user_change = self.on_change.clone();
        let emit_change: Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)> = Rc::new(move |s, path, tx| {
            if let Some(cb) = &user_change {
                cb(s, path, tx);
            } else {
                CASCADER_UI.with(|m| { m.borrow_mut().entry(k_chg.clone()).or_default().path = Some(path); });
            }
        });

        let mut labels = Vec::new();
        let mut cur_slice = self.nodes.as_slice();
        for seg in &cur_path {
            if let Some(found) = cur_slice.iter().find(|n| &n.value == seg) {
                labels.push(found.label.as_str());
                cur_slice = found.children.as_slice();
            } else {
                break;
            }
        }

        let display = if labels.is_empty() {
            text(self.placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
        } else {
            text(labels.join(" / ")).grow(1.0).truncate().font(font).color(fg)
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(is_open)
            .w_full().min_w(120.0).shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y()
            .fill(bg).radius(radius).focusable(!self.disabled).keyboard_focus_only()
            .child(display);

        if self.allow_clear && !self.disabled && !cur_path.is_empty() {
            let chg_h = emit_change.clone();
            trigger = trigger.child(
                el().key(format!("{}/clear", self.key)).role("button").label("Clear selection")
                    .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| chg_h(s, Vec::new(), tx)))
                    .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme)),
            );
        }

        trigger = trigger.child(AntIcon::new(if is_open { &crate::icons::UP } else { &crate::icons::DOWN }).size(12.0).color(affix_c).build(theme));
        trigger = apply_select_trigger_chrome(trigger, theme, self.variant, self.status, self.disabled, is_open, border, accent, hover_bg);
        if !self.disabled && let Some(t) = toggle_handler {
            trigger = trigger.on_press(t);
        }

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let mut cols_row = row()
                .key(format!("{}/popup", self.key))
                .radius(theme.border_radius_lg).fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(trigger_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0)
                .focus_return(trigger_key);
            if theme.dark { cols_row = cols_row.border(1.0, theme.color_border_secondary); }
            cols_row = theme.apply_shadow(cols_row, &theme.box_shadow_secondary);

            let mut level_nodes: &[CascaderNode] = &self.nodes;
            let mut prefix_path = Vec::new();
            let mut depth = 0usize;
            loop {
                let active_val = cur_path.get(depth).cloned();
                let mut col_list = col()
                    .key(format!("{}/col-{depth}", self.key)).min_w(136.0).max_h(220.0)
                    .padding(theme.padding_xxs).gap(2.0).scroll(ScrollSpec { stick_bottom: false });
                if depth > 0 {
                    col_list = col_list.border_sides([0.0, 0.0, 0.0, 1.0], theme.color_split).border_layout();
                }

                let mut next_nodes: Option<&[CascaderNode]> = None;
                for (i, node) in level_nodes.iter().enumerate() {
                    let is_active = active_val.as_deref() == Some(node.value.as_str());
                    if is_active && !node.children.is_empty() { next_nodes = Some(&node.children); }
                    let mut new_path = prefix_path.clone();
                    new_path.push(node.value.clone());
                    let is_leaf = node.children.is_empty();
                    let chg_h = emit_change.clone();
                    let cl_h = close_handler.clone();

                    let mut item = row()
                        .key(format!("{}/col-{depth}-item-{i}", self.key)).role("menuitem").label(node.label.clone())
                        .w_full().h(32.0).px(12.0).gap(8.0).center_y().justify_between()
                        .radius(theme.border_radius_sm)
                        .fill(if is_active { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if is_active { theme.primary.bg } else { theme.color_fill_tertiary })
                        .cursor(Cursor::Pointer).keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            chg_h(s.reborrow(), new_path.clone(), tx);
                            if is_leaf { cl_h.call(s, tx); }
                        }))
                        .child(text(node.label.clone()).font(if is_active { theme.font_strong() } else { theme.font_base() }).color(theme.color_text));
                    if !is_leaf {
                        item = item.child(AntIcon::new(&crate::icons::RIGHT).size(11.0).color(theme.color_text_tertiary).build(theme));
                    }
                    col_list = col_list.child(item);
                }
                cols_row = cols_row.child(col_list);
                if let Some(val) = active_val { prefix_path.push(val); }
                match next_nodes {
                    Some(nn) => { level_nodes = nn; depth += 1; }
                    None => break,
                }
            }
            cols_row = cols_row.on_escape_handler(close_handler);
            layer.push_popup(cols_row);
        }

        trigger
    }
}
