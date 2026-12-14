//! Ant Design `Cascader` hierarchical multi-column dropdown (`Data Entry`) with
//! `change_on_select`, `multiple` checkable tags, per-node `disabled`, `placement`,
//! uncontrolled fallback, Escape dismiss, and `focus_return`. (`TreeSelect` lives in `tree_select.rs`.)

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Side, Transition, Tx, col, el, row, text};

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
    expanded: Option<Vec<String>>,
    multi_paths: Option<Vec<Vec<String>>>,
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
    pub disabled: bool,
    pub children: Vec<CascaderNode>,
}

impl CascaderNode {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), disabled: false, children: Vec::new() }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn children(mut self, children: Vec<CascaderNode>) -> Self {
        self.children = children;
        self
    }
}

fn collect_leaf_paths(node: &CascaderNode, prefix: &[String], out: &mut Vec<Vec<String>>) {
    if node.disabled {
        return;
    }
    let mut cur = prefix.to_vec();
    cur.push(node.value.clone());
    if node.children.is_empty() {
        out.push(cur);
    } else {
        for ch in &node.children {
            collect_leaf_paths(ch, &cur, out);
        }
    }
}

fn resolve_path_labels<'a>(nodes: &'a [CascaderNode], path: &[String]) -> Vec<&'a str> {
    let mut labels = Vec::new();
    let mut cur_slice = nodes;
    for seg in path {
        if let Some(found) = cur_slice.iter().find(|n| &n.value == seg) {
            labels.push(found.label.as_str());
            cur_slice = found.children.as_slice();
        } else {
            break;
        }
    }
    labels
}

fn cascader_check_box(checked: bool, indeterminate: bool, disabled: bool, theme: &AntTheme) -> El {
    let active = checked && !indeterminate;
    let (bg, border) = if disabled {
        (theme.color_bg_container_disabled, theme.color_border)
    } else if active {
        (theme.primary.base, theme.primary.base)
    } else {
        (theme.color_bg_container, theme.color_border)
    };
    let mut box_el = el()
        .w(14.0).h(14.0).radius(theme.border_radius_xs)
        .fill(bg).border(1.0, border).border_layout().center();
    if active {
        let fg = if disabled { theme.color_text_disabled } else { theme.color_text_light_solid };
        box_el = box_el.child(AntIcon::new(&crate::icons::CHECK).size(9.0).color(fg).build(theme));
    } else if indeterminate {
        box_el = box_el.child(
            el().w(7.0).h(7.0).radius(1.0).fill(if disabled { theme.color_text_disabled } else { theme.primary.base }),
        );
    }
    box_el
}

type PathHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<String>, &mut Tx)>;
type MultiPathHandler = Rc<dyn Fn(rune::StateAccess<'_>, Vec<Vec<String>>, &mut Tx)>;

/// Multi-column drill-down `Cascader` with `change_on_select`, `multiple` mode,
/// per-option `disabled`, `placement`, uncontrolled fallback, and `focus_return`.
pub struct Cascader {
    key: String,
    nodes: Vec<CascaderNode>,
    path: Vec<String>,
    values: Vec<Vec<String>>,
    multiple: bool,
    change_on_select: bool,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    placement: Side,
    align: rune::Align,
    prefix: Option<El>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<PathHandler>,
    on_change_multiple: Option<MultiPathHandler>,
}

impl Cascader {
    pub fn new(key: impl Into<String>, nodes: Vec<CascaderNode>, path: Vec<String>) -> Self {
        Self {
            key: key.into(),
            nodes,
            path,
            values: Vec::new(),
            multiple: false,
            change_on_select: false,
            open: None,
            placeholder: "Please select".into(),
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: false,
            placement: Side::Bottom,
            align: rune::Align::Start,
            prefix: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_change_multiple: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn change_on_select(mut self, enabled: bool) -> Self { self.change_on_select = enabled; self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.values = paths;
        self.multiple = true;
        self
    }
    pub fn placement(mut self, side: Side, align: rune::Align) -> Self {
        self.placement = side;
        self.align = align;
        self
    }
    pub fn prefix(mut self, el: El) -> Self { self.prefix = Some(el); self }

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

    pub fn on_change_multiple<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<Vec<String>>, &mut Tx) + 'static,
    ) -> Self {
        self.multiple = true;
        self.on_change_multiple = Some(Rc::new(move |s: rune::StateAccess<'_>, paths, tx| {
            f(s.downcast::<S>(), paths, tx);
        }));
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
        let cur_multi = if self.on_change_multiple.is_some() {
            self.values.clone()
        } else {
            snap.multi_paths.clone().unwrap_or_else(|| self.values.clone())
        };
        let active_cols_path = snap.expanded.clone().unwrap_or_else(|| {
            if self.multiple {
                cur_multi.first().cloned().unwrap_or_default()
            } else {
                cur_path.clone()
            }
        });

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
        let emit_change: PathHandler = Rc::new(move |s, path, tx| {
            if let Some(cb) = &user_change {
                cb(s, path, tx);
            } else {
                CASCADER_UI.with(|m| { m.borrow_mut().entry(k_chg.clone()).or_default().path = Some(path); });
            }
        });

        let k_mchg = self.key.clone();
        let user_mchange = self.on_change_multiple.clone();
        let emit_multi: MultiPathHandler = Rc::new(move |s, paths, tx| {
            if let Some(cb) = &user_mchange {
                cb(s, paths, tx);
            } else {
                CASCADER_UI.with(|m| { m.borrow_mut().entry(k_mchg.clone()).or_default().multi_paths = Some(paths); });
            }
        });

        let display = if self.multiple {
            if cur_multi.is_empty() {
                text(self.placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
            } else {
                let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).py(2.0).center_y();
                let max_show = 3usize;
                let tag_h = (h - 8.0).clamp(18.0, 26.0);
                for (ti, p) in cur_multi.iter().take(max_show).enumerate() {
                    let lbls = resolve_path_labels(&self.nodes, p);
                    let tag_lbl = lbls.last().copied().unwrap_or_else(|| p.last().map_or("", String::as_str));
                    let mut next_paths = cur_multi.clone();
                    next_paths.remove(ti);
                    let em = emit_multi.clone();
                    let mut chip = row()
                        .key(format!("{}/tag-{ti}", self.key))
                        .h(tag_h).px(6.0).gap(4.0).center_y().radius(theme.border_radius_sm)
                        .fill(if self.disabled { theme.color_fill_quaternary } else { theme.color_fill_secondary })
                        .child(text(tag_lbl).font(theme.font_sm()).color(fg));
                    if !self.disabled {
                        chip = chip.child(
                            el().key(format!("{}/tag-x-{ti}", self.key)).role("button").label(format!("Remove {tag_lbl}"))
                                .w(14.0).h(14.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |s, tx| em(s, next_paths.clone(), tx)))
                                .child(AntIcon::new(&crate::icons::CLOSE).size(9.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme)),
                        );
                    }
                    tags = tags.child(chip);
                }
                if cur_multi.len() > max_show {
                    let rem = cur_multi.len() - max_show;
                    tags = tags.child(
                        el().h(tag_h).px(6.0).center().radius(theme.border_radius_sm)
                            .fill(theme.color_fill_secondary)
                            .child(text(format!("+{rem} ...")).font(theme.font_sm()).color(theme.color_text_secondary)),
                    );
                }
                tags
            }
        } else {
            let labels = resolve_path_labels(&self.nodes, &cur_path);
            if labels.is_empty() {
                text(self.placeholder.clone()).grow(1.0).truncate().font(font).color(theme.color_text_placeholder)
            } else {
                text(labels.join(" / ")).grow(1.0).truncate().font(font).color(fg)
            }
        };

        let trigger_key = format!("{}/trigger", self.key);
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(is_open)
            .w_full().min_w(120.0).shrink()
            .px(field_pad_x(size)).gap(theme.padding_xxs).center_y()
            .fill(bg).radius(radius).focusable(!self.disabled).keyboard_focus_only();
        trigger = if self.multiple { trigger.min_h(h) } else { trigger.h(h) };
        if let Some(pre) = self.prefix {
            trigger = trigger.child(pre.color(affix_c));
        }
        trigger = trigger.child(display);

        let has_val = if self.multiple { !cur_multi.is_empty() } else { !cur_path.is_empty() };
        if self.allow_clear && !self.disabled && has_val {
            let k_clr = self.key.clone();
            let chg_h = emit_change.clone();
            let mchg_h = emit_multi.clone();
            let is_multi = self.multiple;
            trigger = trigger.child(
                el().key(format!("{}/clear", self.key)).role("button").label("Clear selection")
                    .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| {
                        CASCADER_UI.with(|m| { m.borrow_mut().entry(k_clr.clone()).or_default().expanded = Some(Vec::new()); });
                        if is_multi { mchg_h(s, Vec::new(), tx); } else { chg_h(s, Vec::new(), tx); }
                    }))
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
                .hit()
                .on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
                .radius(theme.border_radius_lg).fill(theme.color_bg_elevated)
                .transition(Transition::scale(0.96).combined(Transition::opacity()))
                .anchored_fit(trigger_key.clone(), self.placement, self.align, 4.0)
                .focus_return(trigger_key);
            if theme.dark { cols_row = cols_row.border(1.0, theme.color_border_secondary); }
            cols_row = theme.apply_shadow(cols_row, &theme.box_shadow_secondary);

            let mut level_nodes: &[CascaderNode] = &self.nodes;
            let mut prefix_path = Vec::new();
            let mut depth = 0usize;
            loop {
                let active_val = active_cols_path.get(depth).cloned();
                let mut col_list = col()
                    .key(format!("{}/col-{depth}", self.key)).min_w(136.0).max_h(220.0)
                    .hit().on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
                    .padding(theme.padding_xxs).gap(2.0).scroll(ScrollSpec { stick_bottom: false });
                if depth > 0 {
                    col_list = col_list.border_sides([0.0, 0.0, 0.0, 1.0], theme.color_split).border_layout();
                }

                let mut next_nodes: Option<&[CascaderNode]> = None;
                for (i, node) in level_nodes.iter().enumerate() {
                    let is_active = active_val.as_deref() == Some(node.value.as_str());
                    if is_active && !node.disabled && !node.children.is_empty() {
                        next_nodes = Some(&node.children);
                    }
                    let mut new_path = prefix_path.clone();
                    new_path.push(node.value.clone());
                    let is_leaf = node.children.is_empty();
                    let k_exp = self.key.clone();

                    let mut item = row()
                        .key(format!("{}/col-{depth}-item-{i}", self.key))
                        .role("menuitem").label(node.label.clone())
                        .w_full().h(32.0).px(12.0).gap(8.0).center_y()
                        .radius(theme.border_radius_sm)
                        .fill(if is_active && !node.disabled { theme.primary.bg } else { Color::TRANSPARENT })
                        .keyboard_focus_only();

                    if self.multiple {
                        let mut leaves = Vec::new();
                        collect_leaf_paths(node, &prefix_path, &mut leaves);
                        let sel_cnt = leaves.iter().filter(|lp| cur_multi.contains(lp)).count();
                        let all_checked = !leaves.is_empty() && sel_cnt == leaves.len();
                        let indet = sel_cnt > 0 && sel_cnt < leaves.len();
                        let mut chk_el = el()
                            .key(format!("{}/col-{depth}-chk-{i}", self.key))
                            .w(18.0).h(18.0).center().keyboard_focus_only()
                            .child(cascader_check_box(all_checked, indet, node.disabled, theme));
                        if !node.disabled {
                            let cur_m = cur_multi.clone();
                            let leaves_c = leaves.clone();
                            let em = emit_multi.clone();
                            chk_el = chk_el.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| {
                                let mut next = cur_m.clone();
                                if all_checked {
                                    next.retain(|p| !leaves_c.contains(p));
                                } else {
                                    for lp in &leaves_c {
                                        if !next.contains(lp) { next.push(lp.clone()); }
                                    }
                                }
                                em(s, next, tx);
                            }));
                        }
                        item = item.child(chk_el);
                    }

                    let lbl_color = if node.disabled { theme.color_text_disabled } else { theme.color_text };
                    item = item.child(
                        text(node.label.clone()).grow(1.0)
                            .font(if is_active && !node.disabled { theme.font_strong() } else { theme.font_base() })
                            .color(lbl_color),
                    );
                    if !is_leaf {
                        item = item.child(AntIcon::new(&crate::icons::RIGHT).size(11.0).color(if node.disabled { theme.color_text_disabled } else { theme.color_text_tertiary }).build(theme));
                    }

                    if node.disabled {
                        item = item.disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        let chg_h = emit_change.clone();
                        let em_m = emit_multi.clone();
                        let cl_h = close_handler.clone();
                        let cos = self.change_on_select;
                        let is_multi = self.multiple;
                        let cur_m = cur_multi.clone();
                        item = item
                            .hover_fill(if is_active { theme.primary.bg } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer)
                            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                                CASCADER_UI.with(|m| {
                                    m.borrow_mut().entry(k_exp.clone()).or_default().expanded = Some(new_path.clone());
                                });
                                if is_multi {
                                    if is_leaf {
                                        let mut next = cur_m.clone();
                                        if let Some(pos) = next.iter().position(|p| p == &new_path) {
                                            next.remove(pos);
                                        } else {
                                            next.push(new_path.clone());
                                        }
                                        em_m(s, next, tx);
                                    }
                                } else if is_leaf {
                                    chg_h(s.reborrow(), new_path.clone(), tx);
                                    cl_h.call(s, tx);
                                } else if cos {
                                    chg_h(s, new_path.clone(), tx);
                                }
                            }));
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
