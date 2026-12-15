//! Horizontal `Menu` bar renderer with 2px inset bottom indicator and responsive `...` overflow.

use std::collections::HashMap;

use rune::{BoolHandler, Color, Cursor, El, TxHandler, el, row, text};
use rune_headless::StrHandler;

use super::menu_model::{MenuItem, MenuPart, MenuTriggerAction, MenuUiState};
use super::menu_popup::{
    OVERFLOW_SUBMENU_KEY, PopupMenuCtx, attach_popup_trigger, menu_hover_anim, push_submenu_popups,
    toggle_key_in_selected,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

pub(crate) struct HorizBuildCfg<'a> {
    pub(crate) key: &'a str,
    pub(crate) items: &'a [MenuItem],
    pub(crate) dark_sider: bool,
    pub(crate) bg: Color,
    pub(crate) selectable: bool,
    pub(crate) multiple: bool,
    pub(crate) sel_controlled: bool,
    pub(crate) open_controlled: bool,
    pub(crate) trigger_action: MenuTriggerAction,
    pub(crate) open_delay: f32,
    pub(crate) close_delay: f32,
    pub(crate) selected_keys: &'a [String],
    pub(crate) popup_path: &'a [String],
    pub(crate) horiz_width: Option<f32>,
    pub(crate) horiz_bar_x: Option<f32>,
    pub(crate) item_widths: &'a HashMap<String, f32>,
    pub(crate) item_xs: &'a HashMap<String, f32>,
    pub(crate) on_select: &'a Option<StrHandler>,
    pub(crate) on_click: &'a Option<StrHandler>,
    pub(crate) on_open_change: &'a Option<StrHandler>,
    pub(crate) parts: &'a PartModifiers<MenuPart>,
    pub(crate) ctx: PopupMenuCtx,
}

pub(crate) fn build_horizontal(cfg: &HorizBuildCfg<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let h_bar = (theme.control_height_lg * 1.15).round();
    let top_items: Vec<&MenuItem> = cfg
        .items
        .iter()
        .filter(|it| !it.is_divider && !it.is_group)
        .collect();

    let visible_count = compute_horiz_visible_count(&top_items, cfg.horiz_width, cfg.item_widths);
    let overflowed: Vec<MenuItem> = top_items[visible_count..].iter().map(|&it| it.clone()).collect();
    let overflow_item = (!overflowed.is_empty())
        .then(|| MenuItem::submenu(OVERFLOW_SUBMENU_KEY, "", overflowed));

    let visible_items = &top_items[..visible_count];
    let has_visible_sel = visible_items.iter().any(|it| {
        cfg.selected_keys.iter().any(|k| k == &it.key)
            || (!it.children.is_empty() && it.contains_selected(cfg.selected_keys))
    });
    let active_dark_key: Option<&str> = if cfg.dark_sider && !cfg.multiple {
        visible_items
            .iter()
            .find(|it| {
                cfg.selected_keys.iter().any(|k| k == &it.key)
                    || (!it.children.is_empty() && it.contains_selected(cfg.selected_keys))
            })
            .map(|it| it.key.as_str())
            .or_else(|| {
                overflow_item
                    .as_ref()
                    .filter(|ov| ov.contains_selected(cfg.selected_keys))
                    .map(|_| OVERFLOW_SUBMENU_KEY)
            })
    } else {
        None
    };
    let dark_pill_geom = active_dark_key.and_then(|ak| {
        let bx = cfg.horiz_bar_x?;
        let ix = *cfg.item_xs.get(ak)?;
        let iw = *cfg.item_widths.get(ak)?;
        (iw > 0.0).then_some(((ix - bx).max(0.0), iw))
    });
    let has_dark_pill = dark_pill_geom.is_some();

    let store_lay = cx.store().clone();
    let scope_lay = cx.scope().to_owned();
    let k_lay = cfg.key.to_owned();
    let ease = menu_hover_anim(theme);
    let mut r = row()
        .key(cfg.key.to_owned())
        .role("menubar")
        .w_full()
        .min_w(0.0)
        .h(h_bar)
        .clip_x()
        .gap(0.0)
        .center_y()
        .fill(cfg.bg)
        .hover_motion_within(ease, ease)
        .on_layout_any(move |rect, tx| {
            let mut changed = false;
            store_lay.update(&scope_lay, &k_lay, MenuUiState::default, |st| {
                let w_diff = st.horiz_width.is_none_or(|prev| (prev - rect[2]).abs() > 0.5);
                let x_diff = st.horiz_bar_x.is_none_or(|prev| (prev - rect[0]).abs() > 0.5);
                if w_diff {
                    st.horiz_width = Some(rect[2]);
                }
                if x_diff {
                    st.horiz_bar_x = Some(rect[0]);
                }
                changed = w_diff || x_diff;
            });
            if changed {
                tx.instant();
            } else {
                tx.live_only();
            }
        });
    if !cfg.dark_sider {
        r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
    }
    if let Some((px, pw)) = dark_pill_geom {
        let mut pill = el()
            .key(format!("{}/dark-pill", cfg.key))
            .absolute(px, 0.0)
            .w(pw)
            .h(h_bar)
            .fill(theme.primary.base)
            .frame_motion(crate::motion::slide_anim(theme))
            .inert();
        if theme.motion {
            pill = pill.animated_changes();
        }
        pill = cfg.parts.apply_part(MenuPart::Indicator, pill, theme);
        r = r.child(pill);
    }

    for item in visible_items {
        r = r.child(build_horiz_item(cfg, item, h_bar, has_dark_pill, cx));
    }
    if let Some(ov) = &overflow_item {
        r = r.child(build_horiz_overflow_item(
            cfg,
            ov,
            h_bar,
            !has_visible_sel,
            has_dark_pill,
            cx,
        ));
    }

    push_submenu_popups(&cfg.ctx, cfg.items, overflow_item.as_ref(), cfg.popup_path, cx);
    r
}

fn build_horiz_item(
    cfg: &HorizBuildCfg<'_>,
    item: &MenuItem,
    h_bar: f32,
    has_dark_pill: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let is_sel = cfg.selected_keys.iter().any(|k| k == &item.key);
    let has_children = !item.children.is_empty();
    let child_sel = has_children && item.contains_selected(cfg.selected_keys);
    let selected = is_sel || child_sel;
    let is_open = cfg.popup_path.first().map(String::as_str) == Some(item.key.as_str());
    let highlighted = selected || is_open;

    let (fg, hover_fg, accent) = horiz_item_colors(item, selected, is_open, cfg.dark_sider, theme);
    let a11y_label = if item.label.trim().is_empty() {
        item.key.clone()
    } else {
        item.label.clone()
    };
    let store_lay = cx.store().clone();
    let scope_lay = cx.scope().to_owned();
    let ik_lay = cfg.key.to_owned();
    let it_key = item.key.clone();

    let mut tab = row()
        .key(format!("{}/h-{}", cfg.key, item.key))
        .role("menuitem")
        .label(a11y_label)
        .shrink_by(0.0)
        .h(h_bar)
        .px(theme.padding)
        .gap(10.0)
        .center_y()
        .focusable(!item.disabled)
        .keyboard_focus_only()
        .on_layout_any(move |rect, tx| {
            let mut changed = false;
            store_lay.update(&scope_lay, &ik_lay, MenuUiState::default, |st| {
                let w_diff = st
                    .horiz_item_widths
                    .get(&it_key)
                    .copied()
                    .is_none_or(|p| (p - rect[2]).abs() > 0.5);
                let x_diff = st
                    .horiz_item_x
                    .get(&it_key)
                    .copied()
                    .is_none_or(|p| (p - rect[0]).abs() > 0.5);
                if w_diff {
                    st.horiz_item_widths.insert(it_key.clone(), rect[2]);
                }
                if x_diff {
                    st.horiz_item_x.insert(it_key.clone(), rect[0]);
                }
                changed = w_diff || x_diff;
            });
            if changed {
                tx.instant();
            } else {
                tx.live_only();
            }
        });

    if cfg.dark_sider && selected && !has_dark_pill {
        tab = tab.fill(accent);
    } else if !cfg.dark_sider {
        tab = tab.child(build_light_ink_bar(
            cfg.key,
            &item.key,
            selected && !cfg.multiple,
            is_open || (selected && cfg.multiple),
            !item.disabled && !highlighted,
            accent,
            theme,
        ));
    }

    if let Some(ref ic) = item.icon {
        let mut ic_b = AntIcon::new(ic.clone()).size(theme.font_size).color(fg);
        if let Some(hc) = hover_fg {
            ic_b = ic_b.group_color(hc);
        }
        tab = tab.child(ic_b.build(cx));
    }
    let lbl = if let Some(ref slot) = item.label_slot {
        slot.render_styled(cx, theme.font_base(), fg)
    } else {
        let mut t = text(item.label.clone()).font(theme.font_base()).color(fg);
        if let Some(hc) = hover_fg {
            t = t.group_color(hc);
        }
        t
    };
    tab = tab.child(lbl);

    if item.disabled {
        return cfg.parts.apply_part(
            if has_children { MenuPart::SubMenuTitle } else { MenuPart::Item },
            tab.disabled(true).cursor(Cursor::NotAllowed),
            theme,
        );
    }
    tab = tab
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .focus_ring(3.0, 1.0, theme.primary.border);

    let built = if has_children {
        attach_popup_trigger(
            cx,
            tab,
            cfg.key,
            &item.key,
            0,
            is_open,
            cfg.open_controlled,
            cfg.trigger_action,
            cfg.open_delay,
            cfg.close_delay,
            cfg.on_open_change,
        )
    } else {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let menu_id = cfg.key.to_owned();
        let k = item.key.clone();
        let sel_h = cfg.on_select.clone();
        let clk_h = cfg.on_click.clone();
        let can_sel = cfg.selectable;
        let sel_ctrl = cfg.sel_controlled;
        let mult = cfg.multiple;
        let base_sel = cfg.selected_keys.to_vec();
        if !cfg.open_controlled {
            let store_l = store.clone();
            let scope_l = scope.clone();
            let mid_l = menu_id.clone();
            tab = tab.on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                let mut changed = false;
                if inside && store_l.contains::<MenuUiState>(&scope_l, &mid_l) {
                    store_l.update(&scope_l, &mid_l, MenuUiState::default, |st| {
                        changed = !st.popup_path.is_empty() || !st.hovered_anchors.is_empty();
                        if changed {
                            st.popup_path.clear();
                            st.hovered_anchors.clear();
                        }
                    });
                }
                if !changed {
                    tx.live_only();
                }
            }));
        }
        tab.on_press(TxHandler::from_erased(move |mut s, tx| {
            if can_sel && !sel_ctrl {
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
        }))
    };
    cfg.parts.apply_part(
        if has_children { MenuPart::SubMenuTitle } else { MenuPart::Item },
        built,
        theme,
    )
}

fn build_light_ink_bar(
    menu_key: &str,
    item_key: &str,
    matched_sel: bool,
    highlighted: bool,
    hover_reveal: bool,
    accent: Color,
    theme: &AntTheme,
) -> El {
    if matched_sel {
        let mut bar = el()
            .key(format!("{menu_key}/ink-{item_key}"))
            .matched(format!("menu-h-ink:{menu_key}"))
            .matched_motion(crate::motion::slide_anim(theme))
            .inert()
            .h(2.0)
            .pin(Some(theme.padding), None, Some(theme.padding), Some(0.0))
            .fill(accent);
        if theme.motion {
            bar = bar.animated_changes();
        }
        return bar;
    }
    let mut bar = el()
        .inert()
        .h(2.0)
        .pin(Some(theme.padding), None, Some(theme.padding), Some(0.0))
        .fill(if highlighted { accent } else { Color::TRANSPARENT });
    if hover_reveal {
        bar = bar.group_fill(accent);
    }
    bar
}

fn build_horiz_overflow_item(
    cfg: &HorizBuildCfg<'_>,
    ov: &MenuItem,
    h_bar: f32,
    claim_matched: bool,
    has_dark_pill: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let is_open = cfg.popup_path.first().map(String::as_str) == Some(OVERFLOW_SUBMENU_KEY);
    let child_sel = ov.contains_selected(cfg.selected_keys);
    let highlighted = is_open || child_sel;
    let (fg, hover_fg, accent) = horiz_item_colors(ov, child_sel, is_open, cfg.dark_sider, theme);
    let store_ov = cx.store().clone();
    let scope_ov = cx.scope().to_owned();
    let ov_menu_key = cfg.key.to_owned();

    let mut tab = row()
        .key(format!("{}/overflow", cfg.key))
        .role("menuitem")
        .label(cx.locale().common.more.clone())
        .shrink_by(0.0)
        .h(h_bar)
        .px(theme.padding)
        .center()
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(3.0, 1.0, theme.primary.border)
        .on_layout_any(move |rect, tx| {
            let mut changed = false;
            store_ov.update(&scope_ov, &ov_menu_key, MenuUiState::default, |st| {
                let w_diff = st
                    .horiz_item_widths
                    .get(OVERFLOW_SUBMENU_KEY)
                    .copied()
                    .is_none_or(|p| (p - rect[2]).abs() > 0.5);
                let x_diff = st
                    .horiz_item_x
                    .get(OVERFLOW_SUBMENU_KEY)
                    .copied()
                    .is_none_or(|p| (p - rect[0]).abs() > 0.5);
                if w_diff {
                    st.horiz_item_widths
                        .insert(OVERFLOW_SUBMENU_KEY.to_owned(), rect[2]);
                }
                if x_diff {
                    st.horiz_item_x
                        .insert(OVERFLOW_SUBMENU_KEY.to_owned(), rect[0]);
                }
                changed = w_diff || x_diff;
            });
            if changed {
                tx.instant();
            } else {
                tx.live_only();
            }
        });

    if cfg.dark_sider && child_sel && !has_dark_pill {
        tab = tab.fill(accent);
    } else if !cfg.dark_sider {
        tab = tab.child(build_light_ink_bar(
            cfg.key,
            OVERFLOW_SUBMENU_KEY,
            claim_matched && child_sel && !cfg.multiple,
            is_open || (child_sel && cfg.multiple),
            !highlighted,
            accent,
            theme,
        ));
    }
    let mut ic_b = AntIcon::new(&crate::icons::ELLIPSIS)
        .size(theme.font_size)
        .color(fg);
    if let Some(hc) = hover_fg {
        ic_b = ic_b.group_color(hc);
    }
    tab = tab.child(ic_b.build(cx));

    attach_popup_trigger(
        cx,
        tab,
        cfg.key,
        OVERFLOW_SUBMENU_KEY,
        0,
        is_open,
        cfg.open_controlled,
        cfg.trigger_action,
        cfg.open_delay,
        cfg.close_delay,
        cfg.on_open_change,
    )
}

fn compute_horiz_visible_count(
    top_items: &[&MenuItem],
    horiz_width: Option<f32>,
    widths: &HashMap<String, f32>,
) -> usize {
    let Some(bar_w) = horiz_width else {
        return top_items.len();
    };
    if bar_w <= 1.0 || top_items.is_empty() {
        return top_items.len();
    }
    let mut total = 0.0_f32;
    for it in top_items {
        let Some(&iw) = widths.get(&it.key) else {
            return top_items.len();
        };
        total += iw;
    }
    if total <= bar_w + 0.5 {
        return top_items.len();
    }
    let budget = (bar_w - 46.0).max(0.0);
    let mut used = 0.0_f32;
    let mut count = 0usize;
    for it in top_items {
        let iw = widths[&it.key];
        if used + iw > budget + 0.5 {
            break;
        }
        used += iw;
        count += 1;
    }
    count
}

fn horiz_item_colors(
    item: &MenuItem,
    selected: bool,
    is_open: bool,
    dark: bool,
    theme: &AntTheme,
) -> (Color, Option<Color>, Color) {
    let accent = if item.danger {
        theme.error.base
    } else {
        theme.primary.base
    };
    if item.disabled {
        return (
            if dark {
                Color::WHITE.alpha(0.25)
            } else {
                theme.color_text_disabled
            },
            None,
            accent,
        );
    }
    if selected {
        let fg = if dark {
            theme.color_text_light_solid
        } else {
            accent
        };
        return (fg, None, accent);
    }
    if item.danger {
        let fg = if dark && is_open {
            theme.error.hover
        } else {
            theme.error.base
        };
        return (fg, dark.then_some(theme.error.hover), theme.error.base);
    }
    if dark {
        let fg = if is_open {
            theme.color_text_light_solid
        } else {
            Color::WHITE.alpha(0.65)
        };
        (fg, (!is_open).then_some(theme.color_text_light_solid), accent)
    } else {
        (theme.color_text, None, accent)
    }
}
