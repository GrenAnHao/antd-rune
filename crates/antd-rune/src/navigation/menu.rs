//! Ant Design `Menu` (`Inline`, `Vertical`, `Horizontal` modes, `Light`/`Dark` themes,
//! floating hover/click popup submenus, collapsed tooltips, responsive horizontal overflow,
//! multi-level accordion, and uncontrolled fallback) (`Navigation`).

use std::time::Duration;

use rune::{BoolHandler, Color, Curve, Cursor, Easing, El, Spring, Tx, TxHandler, col, el, row, text};
use rune_headless::StrHandler;

pub use super::menu_model::{MenuItem, MenuMode, MenuTheme, MenuTooltip, MenuTriggerAction, clear_menu_cache};
use super::menu_horiz::{HorizBuildCfg, build_horizontal};
use super::menu_model::MENU_UI;
use super::menu_popup::{
    PopupMenuCtx, attach_popup_trigger, build_local_submenu_popups, menu_hover_anim,
    push_collapsed_tooltip, push_submenu_popups, toggle_key_in_selected, vertical_item_colors,
};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;

/// Ant Design `Menu` supporting `Inline`, `Vertical`, and `Horizontal` modes, `Light`/`Dark`
/// palettes (plus per-submenu theme override), floating popup submenus, collapsed tooltips,
/// multi-level accordion, responsive horizontal overflow, and uncontrolled fallback.
pub struct Menu {
    key: String,
    mode: MenuMode,
    menu_theme: MenuTheme,
    width: Option<f32>,
    items: Vec<MenuItem>,
    selected_keys: Vec<String>,
    open_keys: Option<Vec<String>>,
    default_open_keys: Vec<String>,
    inline_collapsed: bool,
    inline_indent: f32,
    selectable: bool,
    multiple: bool,
    accordion: bool,
    group_divider: bool,
    trigger_action: MenuTriggerAction,
    open_delay: f32,
    close_delay: f32,
    tooltip: MenuTooltip,
    popup_in_parent: bool,
    on_select: Option<StrHandler>,
    on_click: Option<StrHandler>,
    on_open_change: Option<StrHandler>,
}

impl Menu {
    pub fn new(key: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            key: key.into(),
            mode: MenuMode::Inline,
            menu_theme: MenuTheme::Light,
            width: None,
            items,
            selected_keys: Vec::new(),
            open_keys: None,
            default_open_keys: Vec::new(),
            inline_collapsed: false,
            inline_indent: 24.0,
            selectable: true,
            multiple: false,
            accordion: false,
            group_divider: false,
            trigger_action: MenuTriggerAction::Hover,
            open_delay: 0.1,
            close_delay: 0.1,
            tooltip: MenuTooltip::Auto,
            popup_in_parent: false,
            on_select: None,
            on_click: None,
            on_open_change: None,
        }
    }

    pub fn mode(mut self, mode: MenuMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn menu_theme(mut self, t: MenuTheme) -> Self {
        self.menu_theme = t;
        self
    }

    /// Explicit width for `Inline`/`Vertical` menus (collapses smoothly to `80px` when `inline_collapsed`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    pub fn selected(mut self, key: impl Into<String>) -> Self {
        self.selected_keys = vec![key.into()];
        self
    }

    pub fn selected_opt(mut self, key: Option<&str>) -> Self {
        self.selected_keys = key.map(|k| vec![k.to_owned()]).unwrap_or_default();
        self
    }

    pub fn selected_keys(mut self, keys: &[String]) -> Self {
        self.selected_keys = keys.to_vec();
        self
    }

    pub fn open_keys(mut self, keys: &[String]) -> Self {
        self.open_keys = Some(keys.to_vec());
        self
    }

    pub fn default_open_keys(mut self, keys: &[String]) -> Self {
        self.default_open_keys = keys.to_vec();
        self
    }

    pub fn inline_collapsed(mut self, collapsed: bool) -> Self {
        self.inline_collapsed = collapsed;
        self
    }

    pub fn inline_indent(mut self, px: f32) -> Self {
        self.inline_indent = px.max(8.0);
        self
    }

    /// Whether menu items can be selected (default `true`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Enables multi-item selection (`multiple` in Ant Design).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Accordion mode: opening a submenu closes sibling submenus at the same or deeper level.
    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Optional divider rule below group headers (used by docs navigation sidebar).
    pub fn group_divider(mut self, divider: bool) -> Self {
        self.group_divider = divider;
        self
    }

    /// Trigger action for floating submenus (`Hover` default or `Click`).
    pub fn trigger_sub_menu_action(mut self, action: MenuTriggerAction) -> Self {
        self.trigger_action = action;
        self
    }

    pub fn sub_menu_open_delay(mut self, seconds: f32) -> Self {
        self.open_delay = seconds.max(0.0);
        self
    }

    pub fn sub_menu_close_delay(mut self, seconds: f32) -> Self {
        self.close_delay = seconds.max(0.0);
        self
    }

    /// Configures hover tooltips when `inline_collapsed(true)` (`Auto`, `Disabled`, or custom `Placement`).
    pub fn tooltip(mut self, tooltip: MenuTooltip) -> Self {
        self.tooltip = tooltip;
        self
    }

    /// Renders open vertical/collapsed submenu popups inline beside the menu instead of `OverlayLayer`
    /// (mirrors `getPopupContainer={(node) => node.parentNode}`).
    pub fn popup_in_parent(mut self, in_parent: bool) -> Self {
        self.popup_in_parent = in_parent;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Click callback invoked on item press without forcing controlled selection.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        self.build_inner(theme, None)
    }

    /// Builds `Menu` with overlay support for floating submenus (`Horizontal`/`Vertical`/`InlineCollapsed`)
    /// and collapsed item tooltips.
    pub fn build_with_layer(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        self.build_inner(theme, Some(layer))
    }

    fn build_inner(self, theme: &AntTheme, layer: Option<&mut OverlayLayer>) -> El {
        let dark_sider = self.menu_theme == MenuTheme::Dark;
        let bg = if dark_sider {
            theme.components.menu_dark_bg
        } else {
            theme.color_bg_container
        };

        let sel_controlled = self.on_select.is_some();
        let open_controlled = self.on_open_change.is_some();
        let ui_snap = MENU_UI.with(|m| m.borrow().get(&self.key).cloned()).unwrap_or_default();

        let active_selected_keys: Vec<String> = if !self.selectable {
            Vec::new()
        } else if sel_controlled {
            self.selected_keys.clone()
        } else if self.multiple {
            ui_snap.selected_keys.clone().unwrap_or_else(|| self.selected_keys.clone())
        } else if let Some(sel) = ui_snap.selected.as_ref() {
            vec![sel.clone()]
        } else {
            self.selected_keys.clone()
        };

        let init_open = self.open_keys.clone().unwrap_or_else(|| self.default_open_keys.clone());
        let active_open_keys = if open_controlled {
            init_open.clone()
        } else {
            ui_snap.open_keys.clone().unwrap_or_else(|| init_open.clone())
        };

        let has_popup_host = layer.is_some() || self.popup_in_parent;
        let use_popup_mode = has_popup_host
            && (matches!(self.mode, MenuMode::Horizontal | MenuMode::Vertical)
                || (self.mode == MenuMode::Inline && self.inline_collapsed));

        let active_popup_path: Vec<String> = if use_popup_mode {
            if open_controlled {
                collect_controlled_popup_path(&self.items, &active_open_keys)
            } else {
                ui_snap.popup_path.clone()
            }
        } else {
            Vec::new()
        };

        let root = if self.mode == MenuMode::Horizontal {
            let ctx = layer.is_some().then(|| self.popup_ctx(sel_controlled, open_controlled, &active_selected_keys));
            let cfg = HorizBuildCfg {
                key: &self.key,
                items: &self.items,
                dark_sider,
                bg,
                selectable: self.selectable,
                multiple: self.multiple,
                sel_controlled,
                open_controlled,
                trigger_action: self.trigger_action,
                open_delay: self.open_delay,
                close_delay: self.close_delay,
                selected_keys: &active_selected_keys,
                popup_path: &active_popup_path,
                horiz_width: ui_snap.horiz_width,
                horiz_bar_x: ui_snap.horiz_bar_x,
                item_widths: &ui_snap.horiz_item_widths,
                item_xs: &ui_snap.horiz_item_x,
                on_select: &self.on_select,
                on_click: &self.on_click,
                on_open_change: &self.on_open_change,
                ctx,
            };
            build_horizontal(&cfg, theme, layer)
        } else {
            self.build_vertical_inline(
                theme,
                dark_sider,
                bg,
                sel_controlled,
                open_controlled,
                &active_selected_keys,
                &active_open_keys,
                &active_popup_path,
                ui_snap.hovered_tooltip.as_deref(),
                layer,
            )
        };

        root
    }

    #[allow(clippy::too_many_arguments)]
    fn build_vertical_inline(
        &self,
        theme: &AntTheme,
        dark_sider: bool,
        bg: Color,
        sel_controlled: bool,
        open_controlled: bool,
        selected_keys: &[String],
        open_keys: &[String],
        popup_path: &[String],
        hovered_tooltip: Option<&str>,
        layer: Option<&mut OverlayLayer>,
    ) -> El {
        let collapsed = self.mode == MenuMode::Inline && self.inline_collapsed;
        let collapsed_w = (theme.control_height_lg * 2.0).round();
        let use_popup = (layer.is_some() || self.popup_in_parent) && (self.mode == MenuMode::Vertical || collapsed);
        let width_anim = if theme.motion {
            Curve::tween(0.3, Easing::cubic(0.2, 0.0, 0.0, 1.0)).into()
        } else {
            rune::Anim::INSTANT
        };

        let ease = menu_hover_anim(theme);
        let mut list = col()
            .key(self.key.clone())
            .role("menu")
            .py(theme.padding_xxs)
            .gap(theme.margin_xxs)
            .fill(bg)
            .hover_motion_within(ease, ease)
            .frame_motion(width_anim);
        if self.mode == MenuMode::Inline {
            list = list.clip_x().clip_y();
            if theme.motion {
                list = list.animated_changes();
            }
        }

        list = if collapsed {
            list.w(collapsed_w)
        } else if let Some(w) = self.width {
            list.w(w)
        } else {
            list.w_full()
        };

        if !dark_sider {
            list = list.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_split);
        }

        for item in &self.items {
            let mut item_el = self.render_item(
                item,
                0,
                false,
                selected_keys,
                open_keys,
                popup_path,
                sel_controlled,
                open_controlled,
                use_popup,
                theme,
            );
            if self.mode == MenuMode::Inline && theme.motion {
                item_el = item_el.instant_changes();
            }
            list = list.child(item_el);
        }

        if let Some(layer) = layer {
            if use_popup && !self.popup_in_parent {
                let ctx = self.popup_ctx(sel_controlled, open_controlled, selected_keys);
                push_submenu_popups(&ctx, &self.items, None, popup_path, theme, layer);
            }
            if collapsed {
                push_collapsed_tooltip(&self.key, &self.items, hovered_tooltip, self.tooltip, theme, layer);
            }
        }
        if use_popup && self.popup_in_parent && !popup_path.is_empty() {
            let ctx = self.popup_ctx(sel_controlled, open_controlled, selected_keys);
            let local_popups = build_local_submenu_popups(&ctx, &self.items, popup_path, theme);
            if !local_popups.is_empty() {
                return row().items_start().gap(4.0).child(list).children(local_popups);
            }
        }
        list
    }

    #[allow(clippy::too_many_arguments)]
    fn render_item(
        &self,
        item: &MenuItem,
        depth: usize,
        in_group: bool,
        selected_keys: &[String],
        open_keys: &[String],
        popup_path: &[String],
        sel_controlled: bool,
        open_controlled: bool,
        use_popup: bool,
        theme: &AntTheme,
    ) -> El {
        let dark_sider = self.menu_theme == MenuTheme::Dark;

        if item.is_divider {
            return el()
                .key(format!("{}/div-{}", self.key, item.key))
                .w_full()
                .h(1.0)
                .fill(if dark_sider { Color::WHITE.alpha(0.12) } else { theme.color_split });
        }

        if item.is_group {
            let mut g = col().key(format!("{}/grp-{}", self.key, item.key)).w_full().gap(theme.margin_xxs);
            if !self.inline_collapsed {
                let title_pl = if depth > 0 { 32.0 } else { 16.0 };
                let title_c = if dark_sider { Color::WHITE.alpha(0.65) } else { theme.color_text_tertiary };
                let mut hdr = col().w_full().py(theme.padding_xs).gap(8.0).child(
                    text(item.label.clone())
                        .pl(title_pl)
                        .pr(16.0)
                        .font(theme.font_base())
                        .color(title_c),
                );
                if self.group_divider {
                    let split_c = if dark_sider { Color::WHITE.alpha(0.12) } else { theme.color_split };
                    hdr = hdr.child(el().w_full().pl(title_pl).pr(16.0).child(el().w_full().h(1.0).fill(split_c)));
                }
                g = g.child(hdr);
            }
            for child in &item.children {
                g = g.child(self.render_item(child, depth, true, selected_keys, open_keys, popup_path, sel_controlled, open_controlled, use_popup, theme));
            }
            return g;
        }

        let is_selected = selected_keys.iter().any(|k| k == &item.key);
        let has_children = !item.children.is_empty();
        let has_selected_child = has_children && item.contains_selected(selected_keys);
        let is_popup_open = use_popup && popup_path.first().map(String::as_str) == Some(item.key.as_str());
        let is_inline_open = !use_popup && open_keys.iter().any(|k| k == &item.key);
        let is_open = is_popup_open || is_inline_open;

        let (item_bg, hover_bg, press_bg, fg, hover_fg) = vertical_item_colors(
            item,
            is_selected,
            has_selected_child,
            is_popup_open,
            has_children,
            dark_sider,
            theme,
        );

        let a11y_label = if item.label.trim().is_empty() { item.key.clone() } else { item.label.clone() };
        let item_h = theme.components.menu_item_height;
        let pill_radius = if theme.wireframe { 0.0 } else { theme.border_radius_lg };
        let icon_gap = (theme.control_height_sm - theme.font_size).clamp(6.0, 10.0);
        let icon_sz = if self.inline_collapsed { theme.font_size_lg } else { theme.font_size };
        let indent = if self.mode == MenuMode::Vertical {
            if in_group { theme.font_size * 2.0 } else { theme.padding }
        } else if in_group && depth == 0 {
            theme.font_size * 2.0
        } else {
            self.inline_indent * (depth as f32 + 1.0)
        };

        let mut r = row()
            .key(format!("{}/item-{}", self.key, item.key))
            .role("menuitem")
            .label(a11y_label)
            .mx(4.0)
            .h(item_h)
            .radius(pill_radius)
            .fill(item_bg)
            .center_y()
            .gap(icon_gap)
            .focusable(!item.disabled)
            .keyboard_focus_only();

        if self.inline_collapsed {
            r = r.justify_center();
        } else {
            r = r.pl(indent).pr(if has_children { 34.0 } else { 16.0 });
        }

        if let Some(ic) = item.icon {
            let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
            if let Some(hc) = hover_fg {
                ic_b = ic_b.group_color(hc);
            }
            r = r.child(ic_b.build(theme));
        }

        if !self.inline_collapsed {
            r = self.append_item_labels(r, item, is_selected, has_children, dark_sider, fg, hover_fg, is_open, theme);
        }

        if !item.disabled {
            let ease = menu_hover_anim(theme);
            r = r
                .hover_group_pointer()
                .hover_fill(hover_bg)
                .press_fill(press_bg)
                .press_motion(ease, ease)
                .cursor(Cursor::Pointer)
                .focus_ring(3.0, 1.0, theme.primary.border);

            if has_children && use_popup {
                r = attach_popup_trigger(r, &self.key, &item.key, 0, is_open, open_controlled, self.trigger_action, self.open_delay, self.close_delay, &self.on_open_change);
            } else if has_children {
                let menu_id = self.key.clone();
                let k = item.key.clone();
                let open_h = self.on_open_change.clone();
                let is_acc = self.accordion;
                let init_open = self.open_keys.clone().unwrap_or_else(|| self.default_open_keys.clone());
                let level_k = MenuItem::level_of(&self.items, &k).unwrap_or(1);
                let items_snap = self.items.clone();
                r = r.on_press(TxHandler::from_erased(move |s, tx| {
                    if !open_controlled {
                        MENU_UI.with(|m| {
                            let mut map = m.borrow_mut();
                            let st = map.entry(menu_id.clone()).or_default();
                            let keys = st.open_keys.get_or_insert_with(|| init_open.clone());
                            if let Some(pos) = keys.iter().position(|x| x == &k) {
                                keys.remove(pos);
                            } else {
                                if is_acc {
                                    keys.retain(|ok| MenuItem::level_of(&items_snap, ok).is_some_and(|l| l < level_k));
                                }
                                keys.push(k.clone());
                            }
                        });
                    }
                    if let Some(h) = &open_h {
                        h(s, &k, tx);
                    }
                }));
            } else {
                if self.inline_collapsed {
                    let mid_tip = self.key.clone();
                    let k_tip = item.key.clone();
                    r = r
                        .hover_delays(Duration::from_secs_f32(0.1), Duration::from_secs_f32(0.1))
                        .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                            let changed = MENU_UI.with(|m| {
                                let mut map = m.borrow_mut();
                                let st = map.entry(mid_tip.clone()).or_default();
                                if inside {
                                    let diff = st.hovered_tooltip.as_deref() != Some(k_tip.as_str());
                                    st.hovered_tooltip = Some(k_tip.clone());
                                    diff
                                } else if st.hovered_tooltip.as_deref() == Some(k_tip.as_str()) {
                                    st.hovered_tooltip = None;
                                    true
                                } else {
                                    false
                                }
                            });
                            if !changed {
                                tx.live_only();
                            }
                        }));
                }
                let menu_id = self.key.clone();
                let k = item.key.clone();
                let sel_h = self.on_select.clone();
                let clk_h = self.on_click.clone();
                let can_sel = self.selectable;
                let mult = self.multiple;
                let base_sel = selected_keys.to_vec();
                r = r.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if can_sel && !sel_controlled {
                        MENU_UI.with(|m| {
                            let mut map = m.borrow_mut();
                            let st = map.entry(menu_id.clone()).or_default();
                            toggle_key_in_selected(st, &k, mult, &base_sel);
                        });
                    }
                    if can_sel && let Some(h) = &sel_h {
                        h(s.reborrow(), &k, tx);
                    }
                    if let Some(h) = &clk_h {
                        h(s, &k, tx);
                    }
                }));
            }
        } else {
            r = r.disabled(true).cursor(Cursor::NotAllowed);
        }

        if has_children && is_inline_open && !self.inline_collapsed && !use_popup {
            let sub_bg = if dark_sider { theme.components.menu_dark_item_bg } else { theme.color_fill_alter };
            let first_is_group = item.children.first().is_some_and(|c| c.is_group);
            let top_pad = if first_is_group { 0.0 } else { theme.padding_xxs };
            let mut sub_list = col().w_full().pt(top_pad).pb(theme.padding_xxs).gap(theme.margin_xxs).fill(sub_bg);
            for child in &item.children {
                sub_list = sub_list.child(self.render_item(child, depth + 1, false, selected_keys, open_keys, popup_path, sel_controlled, open_controlled, use_popup, theme));
            }
            col()
                .key(format!("{}/sub-{}", self.key, item.key))
                .w_full()
                .gap(theme.margin_xxs)
                .child(r)
                .child(sub_list)
        } else {
            r
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn append_item_labels(
        &self,
        mut r: El,
        item: &MenuItem,
        is_selected: bool,
        has_children: bool,
        dark_sider: bool,
        fg: Color,
        hover_fg: Option<Color>,
        is_open: bool,
        theme: &AntTheme,
    ) -> El {
        if let Some(sub) = &item.sub_label {
            let sub_fg = if item.disabled {
                fg
            } else if is_selected && !has_children && !dark_sider {
                theme.primary.base.alpha(0.75)
            } else if dark_sider {
                Color::WHITE.alpha(0.45)
            } else {
                theme.color_text_tertiary
            };
            let mut main_lbl = text(item.label.clone()).truncate().font(theme.font_base()).color(fg);
            if let Some(hc) = hover_fg {
                main_lbl = main_lbl.group_color(hc);
            }
            r = r.child(
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(6.0)
                    .center_y()
                    .child(main_lbl)
                    .child(text(sub.clone()).truncate().font(theme.font_sm()).color(sub_fg)),
            );
        } else {
            let mut main_lbl = text(item.label.clone()).grow(1.0).truncate().font(theme.font_base()).color(fg);
            if let Some(hc) = hover_fg {
                main_lbl = main_lbl.group_color(hc);
            }
            r = r.child(main_lbl);
        }

        if let Some(extra) = &item.extra {
            let ex_c = if dark_sider { Color::WHITE.alpha(0.45) } else { theme.color_text_tertiary };
            r = r.child(text(extra.clone()).font(theme.font_sm()).color(ex_c));
        } else if let Some(tag_text) = &item.tag {
            let ramp = item.tag_color.map(|c| theme.preset(c)).unwrap_or(theme.success);
            r = r.child(
                el().px(6.0)
                    .py(1.0)
                    .radius(theme.border_radius_sm)
                    .fill(ramp.bg)
                    .border(1.0, ramp.border)
                    .child(text(tag_text.clone()).font(rune::TextStyle::new(11.0, 500.0).lh(16.0)).color(ramp.base)),
            );
        } else if let Some(badge) = &item.badge {
            let is_version = badge.starts_with('v') || badge.contains('.');
            if is_version {
                r = r.child(
                    el().px(6.0)
                        .py(1.0)
                        .radius(theme.border_radius_sm)
                        .fill(theme.success.bg)
                        .border(1.0, theme.success.border)
                        .child(text(badge.clone()).font(rune::TextStyle::new(11.0, 500.0).lh(16.0)).color(theme.success.base)),
                );
            } else {
                r = r.child(
                    el().px(6.0)
                        .py(1.0)
                        .radius(8.0)
                        .fill(theme.primary.bg)
                        .child(text(badge.clone()).font(theme.font_sm()).color(theme.primary.base)),
                );
            }
        }

        if has_children {
            let arrow = if self.mode == MenuMode::Vertical {
                &crate::icons::RIGHT
            } else {
                &crate::icons::DOWN
            };
            let mut arr_b = AntIcon::new(arrow).size(10.0).color(fg);
            if let Some(hc) = hover_fg {
                arr_b = arr_b.group_color(hc);
            }
            let mut arr_el = arr_b.build(theme);
            if self.mode == MenuMode::Inline {
                let sp = if theme.motion { rune::tok::motion::SNAPPY } else { Spring::NONE };
                arr_el = arr_el.motion(sp).icon_rotation(if is_open { std::f32::consts::PI } else { 0.0 });
                if theme.motion {
                    arr_el = arr_el.animated_changes();
                }
            }
            r = r.child(
                el().inert()
                    .pin(None, Some(0.0), Some(16.0), Some(0.0))
                    .h_full()
                    .center_y()
                    .child(arr_el),
            );
        }
        r
    }

    fn popup_ctx(&self, sel_controlled: bool, open_controlled: bool, selected_keys: &[String]) -> PopupMenuCtx {
        PopupMenuCtx {
            menu_key: self.key.clone(),
            mode: self.mode,
            parent_theme: self.menu_theme,
            selectable: self.selectable,
            multiple: self.multiple,
            sel_controlled,
            open_controlled,
            trigger_action: self.trigger_action,
            open_delay: self.open_delay,
            close_delay: self.close_delay,
            selected_keys: selected_keys.to_vec(),
            on_select: self.on_select.clone(),
            on_click: self.on_click.clone(),
            on_open_change: self.on_open_change.clone(),
        }
    }
}

fn collect_controlled_popup_path(items: &[MenuItem], open_keys: &[String]) -> Vec<String> {
    fn walk(list: &[MenuItem], open_keys: &[String], out: &mut Vec<String>) -> bool {
        for item in list {
            if item.is_divider {
                continue;
            }
            if item.is_group {
                if walk(&item.children, open_keys, out) {
                    return true;
                }
                continue;
            }
            if !item.children.is_empty() && open_keys.iter().any(|k| k == &item.key) {
                out.push(item.key.clone());
                walk(&item.children, open_keys, out);
                return true;
            }
        }
        false
    }
    let mut path = Vec::new();
    walk(items, open_keys, &mut path);
    path
}
