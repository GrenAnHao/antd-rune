//! Inline and vertical item row, badge/tag, and disclosure chevron builders for `Menu`.

use std::time::Duration;

use rune::{BoolHandler, Color, Cursor, El, Spring, TxHandler, col, el, row, text};

use super::menu::Menu;
use super::menu_model::{MenuItem, MenuMode, MenuPart, MenuTheme, MenuUiState};
use super::menu_popup::{
    attach_popup_trigger, menu_hover_anim, toggle_key_in_selected, vertical_item_colors,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;

impl Menu {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_item(
        &self,
        cx: &UiCtx,
        item: &MenuItem,
        depth: usize,
        in_group: bool,
        selected_keys: &[String],
        open_keys: &[String],
        popup_path: &[String],
        sel_controlled: bool,
        open_controlled: bool,
        use_popup: bool,
    ) -> El {
        let theme = cx.theme();
        let dark_sider = self.menu_theme == MenuTheme::Dark;

        if item.is_divider {
            return self.parts.apply_part(
                MenuPart::Divider,
                el().key(format!("{}/div-{}", self.key, item.key))
                    .w_full()
                    .h(1.0)
                    .fill(if dark_sider {
                        Color::WHITE.alpha(0.12)
                    } else {
                        theme.color_split
                    }),
                theme,
            );
        }

        if item.is_group {
            let mut g = col()
                .key(format!("{}/grp-{}", self.key, item.key))
                .w_full()
                .gap(theme.margin_xxs);
            if !self.inline_collapsed {
                let title_pl = if depth > 0 { 32.0 } else { 16.0 };
                let title_c = if dark_sider {
                    Color::WHITE.alpha(0.65)
                } else {
                    theme.color_text_tertiary
                };
                let gt_lbl = if let Some(ref slot) = item.label_slot {
                    slot.render_styled(cx, theme.font_base(), title_c)
                } else {
                    text(item.label.clone())
                        .font(theme.font_base())
                        .color(title_c)
                };
                let mut hdr = col()
                    .w_full()
                    .py(theme.padding_xs)
                    .gap(8.0)
                    .child(gt_lbl.pl(title_pl).pr(16.0));
                if self.group_divider {
                    let split_c = if dark_sider {
                        Color::WHITE.alpha(0.12)
                    } else {
                        theme.color_split
                    };
                    hdr = hdr.child(
                        el().w_full()
                            .pl(title_pl)
                            .pr(16.0)
                            .child(el().w_full().h(1.0).fill(split_c)),
                    );
                }
                g = g.child(self.parts.apply_part(MenuPart::GroupTitle, hdr, theme));
            }
            for child in &item.children {
                g = g.child(self.render_item(
                    cx,
                    child,
                    depth,
                    true,
                    selected_keys,
                    open_keys,
                    popup_path,
                    sel_controlled,
                    open_controlled,
                    use_popup,
                ));
            }
            return g;
        }

        let is_selected = selected_keys.iter().any(|k| k == &item.key);
        let has_children = !item.children.is_empty();
        let has_selected_child = has_children && item.contains_selected(selected_keys);
        let is_popup_open =
            use_popup && popup_path.first().map(String::as_str) == Some(item.key.as_str());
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

        let a11y_label = if item.label.trim().is_empty() {
            item.key.clone()
        } else {
            item.label.clone()
        };
        let item_h = theme.components.menu_item_height;
        let pill_radius = if theme.wireframe {
            0.0
        } else {
            theme.border_radius_lg
        };
        let icon_gap = (theme.control_height_sm - theme.font_size).clamp(6.0, 10.0);
        let icon_sz = if self.inline_collapsed {
            theme.font_size_lg
        } else {
            theme.font_size
        };
        let indent = if self.mode == MenuMode::Vertical {
            if in_group {
                theme.font_size * 2.0
            } else {
                theme.padding
            }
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

        if let Some(ref ic) = item.icon {
            let mut ic_b = AntIcon::new(ic.clone()).size(icon_sz).color(fg);
            if let Some(hc) = hover_fg {
                ic_b = ic_b.group_color(hc);
            }
            r = r.child(ic_b.build(cx));
        }

        if !self.inline_collapsed {
            r = self.append_item_labels(
                cx,
                r,
                item,
                is_selected,
                has_children,
                dark_sider,
                fg,
                hover_fg,
                is_open,
            );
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
                r = attach_popup_trigger(
                    cx,
                    r,
                    &self.key,
                    &item.key,
                    0,
                    is_open,
                    open_controlled,
                    self.trigger_action,
                    self.open_delay,
                    self.close_delay,
                    &self.on_open_change,
                );
            } else if has_children {
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                let menu_id = self.key.clone();
                let k = item.key.clone();
                let open_h = self.on_open_change.clone();
                let is_acc = self.accordion;
                let init_open = self
                    .open_keys
                    .clone()
                    .unwrap_or_else(|| self.default_open_keys.clone());
                let level_k = MenuItem::level_of(&self.items, &k).unwrap_or(1);
                let items_snap = self.items.clone();
                r = r.on_press(TxHandler::from_erased(move |s, tx| {
                    if !open_controlled {
                        store.update(&scope, &menu_id, MenuUiState::default, |st| {
                            let keys = st.open_keys.get_or_insert_with(|| init_open.clone());
                            if let Some(pos) = keys.iter().position(|x| x == &k) {
                                keys.remove(pos);
                            } else {
                                if is_acc {
                                    keys.retain(|ok| {
                                        MenuItem::level_of(&items_snap, ok)
                                            .is_some_and(|l| l < level_k)
                                    });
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
                    let store_tip = cx.store().clone();
                    let scope_tip = cx.scope().to_owned();
                    let mid_tip = self.key.clone();
                    let k_tip = item.key.clone();
                    r = r
                        .hover_delays(Duration::from_secs_f32(0.1), Duration::from_secs_f32(0.1))
                        .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                            let mut changed = false;
                            store_tip.update(&scope_tip, &mid_tip, MenuUiState::default, |st| {
                                if inside {
                                    changed = st.hovered_tooltip.as_deref() != Some(k_tip.as_str());
                                    st.hovered_tooltip = Some(k_tip.clone());
                                } else if st.hovered_tooltip.as_deref() == Some(k_tip.as_str()) {
                                    st.hovered_tooltip = None;
                                    changed = true;
                                }
                            });
                            if !changed {
                                tx.live_only();
                            }
                        }));
                }
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                let menu_id = self.key.clone();
                let k = item.key.clone();
                let sel_h = self.on_select.clone();
                let clk_h = self.on_click.clone();
                let can_sel = self.selectable;
                let mult = self.multiple;
                let base_sel = selected_keys.to_vec();
                r = r.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if can_sel && !sel_controlled {
                        store.update(&scope, &menu_id, MenuUiState::default, |st| {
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
        r = self.parts.apply_part(
            if has_children { MenuPart::SubMenuTitle } else { MenuPart::Item },
            r,
            theme,
        );

        if has_children && is_inline_open && !self.inline_collapsed && !use_popup {
            let sub_bg = if dark_sider {
                theme.components.menu_dark_item_bg
            } else {
                theme.color_fill_alter
            };
            let first_is_group = item.children.first().is_some_and(|c| c.is_group);
            let top_pad = if first_is_group {
                0.0
            } else {
                theme.padding_xxs
            };
            let mut sub_list = col()
                .w_full()
                .pt(top_pad)
                .pb(theme.padding_xxs)
                .gap(theme.margin_xxs)
                .fill(sub_bg);
            for child in &item.children {
                sub_list = sub_list.child(self.render_item(
                    cx,
                    child,
                    depth + 1,
                    false,
                    selected_keys,
                    open_keys,
                    popup_path,
                    sel_controlled,
                    open_controlled,
                    use_popup,
                ));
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
        cx: &UiCtx,
        mut r: El,
        item: &MenuItem,
        is_selected: bool,
        has_children: bool,
        dark_sider: bool,
        fg: Color,
        hover_fg: Option<Color>,
        is_open: bool,
    ) -> El {
        let theme = cx.theme();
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
            let mut main_lbl = text(item.label.clone())
                .truncate()
                .font(theme.font_base())
                .color(fg);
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
            let mut main_lbl = if let Some(ref slot) = item.label_slot {
                slot.render_styled(cx, theme.font_base(), fg)
            } else {
                let mut t = text(item.label.clone())
                    .truncate()
                    .font(theme.font_base())
                    .color(fg);
                if let Some(hc) = hover_fg {
                    t = t.group_color(hc);
                }
                t
            };
            main_lbl = main_lbl.grow(1.0);
            r = r.child(main_lbl);
        }

        if let Some(extra) = &item.extra {
            let ex_c = if dark_sider {
                Color::WHITE.alpha(0.45)
            } else {
                theme.color_text_tertiary
            };
            r = r.child(text(extra.clone()).font(theme.font_sm()).color(ex_c));
        } else if let Some(tag_text) = &item.tag {
            let ramp = item
                .tag_color
                .map(|c| theme.preset(c))
                .unwrap_or(theme.success);
            r = r.child(
                el().px(6.0)
                    .py(1.0)
                    .radius(theme.border_radius_sm)
                    .fill(ramp.bg)
                    .border(1.0, ramp.border)
                    .child(
                        text(tag_text.clone())
                            .font(rune::TextStyle::new(11.0, 500.0).lh(16.0))
                            .color(ramp.base),
                    ),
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
                        .child(
                            text(badge.clone())
                                .font(rune::TextStyle::new(11.0, 500.0).lh(16.0))
                                .color(theme.success.base),
                        ),
                );
            } else {
                r = r.child(
                    el().px(6.0)
                        .py(1.0)
                        .radius(8.0)
                        .fill(theme.primary.bg)
                        .child(
                            text(badge.clone())
                                .font(theme.font_sm())
                                .color(theme.primary.base),
                        ),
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
            let mut arr_el = arr_b.build(cx);
            if self.mode == MenuMode::Inline {
                let sp = if theme.motion {
                    rune::tok::motion::SNAPPY
                } else {
                    Spring::NONE
                };
                arr_el = arr_el
                    .motion(sp)
                    .icon_rotation(if is_open { std::f32::consts::PI } else { 0.0 });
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
}
