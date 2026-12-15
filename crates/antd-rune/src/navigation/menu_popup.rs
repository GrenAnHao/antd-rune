//! Floating popup submenu cards, cascading hover-bridges, and collapsed tooltips for `Menu`.

use std::time::Duration;

use rune::{
    Align, BoolHandler, Color, Curve, Cursor, Easing, El, ScrollSpec, Side, Transition, TxHandler,
    col, el, row, text,
};
use rune_headless::StrHandler;

use super::menu_model::{MenuItem, MenuMode, MenuPart, MenuTheme, MenuTooltip, MenuTriggerAction, MenuUiState};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::{AntTheme, AntThemeExt};

pub(crate) const OVERFLOW_SUBMENU_KEY: &str = "__antd_menu_overflow";

pub(crate) fn menu_hover_anim(theme: &AntTheme) -> rune::Anim {
    if theme.motion {
        Curve::tween(0.3, Easing::cubic(0.645, 0.045, 0.355, 1.0)).into()
    } else {
        rune::Anim::INSTANT
    }
}

pub(crate) fn vertical_item_colors(
    item: &MenuItem,
    is_selected: bool,
    has_selected_child: bool,
    is_popup_open: bool,
    has_children: bool,
    dark: bool,
    theme: &AntTheme,
) -> (Color, Color, Color, Color, Option<Color>) {
    if item.disabled {
        return (
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            if dark {
                Color::WHITE.alpha(0.25)
            } else {
                theme.color_text_disabled
            },
            None,
        );
    }
    if is_selected && !has_children {
        if item.danger {
            return if dark {
                (
                    theme.error.base,
                    theme.error.base,
                    theme.error.base,
                    theme.color_text_light_solid,
                    None,
                )
            } else {
                (theme.error.bg, theme.error.bg, theme.error.bg, theme.error.base, None)
            };
        }
        return if dark {
            (
                theme.primary.base,
                theme.primary.base,
                theme.primary.base,
                theme.color_text_light_solid,
                None,
            )
        } else {
            (
                theme.primary.bg,
                theme.primary.bg,
                theme.primary.bg,
                theme.primary.base,
                None,
            )
        };
    }
    if has_selected_child {
        return if dark {
            (
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                theme.color_text_light_solid,
                None,
            )
        } else {
            (
                Color::TRANSPARENT,
                theme.color_bg_text_hover,
                theme.primary.bg,
                theme.primary.base,
                None,
            )
        };
    }
    if dark && is_popup_open {
        return (
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            theme.color_text_light_solid,
            None,
        );
    }
    if item.danger {
        return if dark {
            (
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                theme.error.base,
                theme.error.base,
                Some(theme.error.hover),
            )
        } else {
            (
                Color::TRANSPARENT,
                theme.color_bg_text_hover,
                theme.error.bg,
                theme.error.base,
                None,
            )
        };
    }
    if dark {
        (
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            Color::TRANSPARENT,
            Color::WHITE.alpha(0.65),
            Some(theme.color_text_light_solid),
        )
    } else {
        (
            Color::TRANSPARENT,
            theme.color_bg_text_hover,
            theme.primary.bg,
            theme.color_text,
            None,
        )
    }
}

#[derive(Clone)]
pub(crate) struct PopupMenuCtx {
    pub(crate) menu_key: String,
    pub(crate) mode: MenuMode,
    pub(crate) parent_theme: MenuTheme,
    pub(crate) selectable: bool,
    pub(crate) multiple: bool,
    pub(crate) sel_controlled: bool,
    pub(crate) open_controlled: bool,
    pub(crate) trigger_action: MenuTriggerAction,
    pub(crate) open_delay: f32,
    pub(crate) close_delay: f32,
    pub(crate) selected_keys: Vec<String>,
    pub(crate) parts: PartModifiers<MenuPart>,
    pub(crate) on_select: Option<StrHandler>,
    pub(crate) on_click: Option<StrHandler>,
    pub(crate) on_open_change: Option<StrHandler>,
}

pub(crate) fn prune_popup_path(st: &mut MenuUiState) {
    while let Some(last) = st.popup_path.last() {
        if st.hovered_anchors.contains(last) || st.hovered_popups.contains(last) {
            break;
        }
        st.popup_path.pop();
    }
}

pub(crate) fn toggle_key_in_selected(st: &mut MenuUiState, k: &str, multiple: bool, base: &[String]) {
    if multiple {
        let list = st.selected_keys.get_or_insert_with(|| base.to_vec());
        if let Some(pos) = list.iter().position(|x| x == k) {
            list.remove(pos);
        } else {
            list.push(k.to_owned());
        }
    } else {
        st.selected = Some(k.to_owned());
        st.selected_keys = Some(vec![k.to_owned()]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn attach_popup_trigger(
    cx: &UiCtx,
    mut el_row: El,
    menu_key: &str,
    sub_key: &str,
    parent_depth: usize,
    is_open: bool,
    open_controlled: bool,
    trigger_action: MenuTriggerAction,
    open_delay: f32,
    close_delay: f32,
    on_open_change: &Option<StrHandler>,
) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let mid = menu_key.to_owned();
    let sk = sub_key.to_owned();
    let oc = on_open_change.clone();

    if trigger_action == MenuTriggerAction::Hover {
        let enter_dur = if is_open {
            Duration::ZERO
        } else {
            Duration::from_secs_f32(open_delay.max(0.0))
        };
        let leave_dur = Duration::from_secs_f32(close_delay.max(0.0));
        let store_h = store.clone();
        let scope_h = scope.clone();
        let mid_h = mid.clone();
        let sk_h = sk.clone();
        let oc_h = oc.clone();
        el_row = el_row
            .hover_delays(enter_dur, leave_dur)
            .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                let mut changed = false;
                let mut notify_open = false;
                store_h.update(&scope_h, &mid_h, MenuUiState::default, |st| {
                    if inside {
                        let cleared_tip = st.hovered_tooltip.take().is_some();
                        st.hovered_anchors.insert(sk_h.clone());
                        let mut path_changed = cleared_tip;
                        if !open_controlled {
                            let already = st.popup_path.len() == parent_depth + 1
                                && st.popup_path.get(parent_depth).map(String::as_str)
                                    == Some(sk_h.as_str());
                            if !already {
                                st.popup_path.truncate(parent_depth);
                                st.popup_path.push(sk_h.clone());
                                path_changed = true;
                            }
                        }
                        changed = path_changed;
                        notify_open = !is_open;
                    } else {
                        st.hovered_anchors.remove(&sk_h);
                        changed = if !open_controlled {
                            let len_before = st.popup_path.len();
                            prune_popup_path(st);
                            st.popup_path.len() != len_before
                        } else {
                            false
                        };
                        notify_open = is_open && !st.hovered_popups.contains(&sk_h);
                    }
                });
                let fire_open = open_controlled && notify_open && oc_h.is_some();
                if !changed && !fire_open {
                    tx.live_only();
                }
                if let (true, Some(h)) = (fire_open, &oc_h) {
                    h(s, &sk_h, tx);
                }
            }));
    }

    el_row.on_press(TxHandler::from_erased(move |s, tx| {
        if trigger_action == MenuTriggerAction::Click && !open_controlled {
            store.update(&scope, &mid, MenuUiState::default, |st| {
                let already =
                    st.popup_path.get(parent_depth).map(String::as_str) == Some(sk.as_str());
                st.popup_path.truncate(parent_depth);
                if !already {
                    st.popup_path.push(sk.clone());
                }
            });
        }
        if open_controlled && let Some(h) = &oc {
            h(s, &sk, tx);
        }
    }))
}

fn wrap_hover_bridge(shell_key: String, side: Side, gap: f32, child: El) -> El {
    let s = el().key(shell_key).child(child);
    match side {
        Side::Bottom => s.pt(gap),
        Side::Top => s.pb(gap),
        Side::Right => s.pl(gap),
        Side::Left => s.pr(gap),
    }
}

fn popup_transition(side: Side) -> Transition {
    let (ox, oy) = match side {
        Side::Bottom => (0.0, -4.0),
        Side::Right => (-4.0, 0.0),
        Side::Top => (0.0, 4.0),
        Side::Left => (4.0, 0.0),
    };
    Transition::offset(ox, oy).combined(Transition::opacity())
}

#[allow(clippy::too_many_arguments)]
fn build_popup_item(
    cx: &UiCtx,
    ctx: &PopupMenuCtx,
    item: &MenuItem,
    level: usize,
    pop_theme: MenuTheme,
    in_group: bool,
    active_child_key: Option<&str>,
) -> El {
    let theme = cx.theme();
    let dark = pop_theme == MenuTheme::Dark;

    if item.is_divider {
        return ctx.parts.apply_part(
            MenuPart::Divider,
            el().key(format!("{}/pop-div-{}", ctx.menu_key, item.key))
                .w_full()
                .h(1.0)
                .my(theme.margin_xxs)
                .fill(if dark {
                    Color::WHITE.alpha(0.12)
                } else {
                    theme.color_split
                }),
            theme,
        );
    }

    if item.is_group {
        let mut g = col()
            .key(format!("{}/pop-grp-{}", ctx.menu_key, item.key))
            .w_full()
            .gap(4.0);
        let title_c = if dark {
            Color::WHITE.alpha(0.45)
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
        g = g.child(ctx.parts.apply_part(
            MenuPart::GroupTitle,
            gt_lbl.px(16.0).py(8.0),
            theme,
        ));
        for child in &item.children {
            g = g.child(build_popup_item(
                cx,
                ctx,
                child,
                level,
                pop_theme,
                true,
                active_child_key,
            ));
        }
        return g;
    }

    let has_children = !item.children.is_empty();
    let is_selected = ctx.selected_keys.iter().any(|k| k == &item.key);
    let has_selected_child = has_children && item.contains_selected(&ctx.selected_keys);
    let child_open = active_child_key == Some(item.key.as_str());

    let (bg, hover_bg, press_bg, fg, hover_fg) = vertical_item_colors(
        item,
        is_selected,
        has_selected_child,
        child_open,
        has_children,
        dark,
        theme,
    );

    let item_h = theme.components.menu_item_height;
    let pl = if in_group { 28.0 } else { 16.0 };
    let pr = if has_children { 32.0 } else { 16.0 };
    let a11y_label = if item.label.trim().is_empty() {
        item.key.clone()
    } else {
        item.label.clone()
    };
    let mut r = row()
        .key(format!("{}/item-{}", ctx.menu_key, item.key))
        .role("menuitem")
        .label(a11y_label)
        .mx(4.0)
        .h(item_h)
        .pl(pl)
        .pr(pr)
        .gap(10.0)
        .radius(theme.border_radius_lg)
        .fill(bg)
        .center_y()
        .focusable(!item.disabled)
        .keyboard_focus_only();

    if let Some(ref ic) = item.icon {
        let mut ic_b = AntIcon::new(ic.clone()).size(theme.font_size).color(fg);
        if let Some(hc) = hover_fg {
            ic_b = ic_b.group_color(hc);
        }
        r = r.child(ic_b.build(cx));
    }
    let lbl = if let Some(ref slot) = item.label_slot {
        slot.render_styled(cx, theme.font_base(), fg).grow(1.0)
    } else {
        let mut t = text(item.label.clone())
            .grow(1.0)
            .truncate()
            .font(theme.font_base())
            .color(fg);
        if let Some(hc) = hover_fg {
            t = t.group_color(hc);
        }
        t
    };
    r = r.child(lbl);

    if has_children {
        let mut arr = AntIcon::new(&crate::icons::RIGHT).size(10.0).color(fg);
        if let Some(hc) = hover_fg {
            arr = arr.group_color(hc);
        }
        r = r.child(
            el().inert()
                .pin(None, Some(0.0), Some(16.0), Some(0.0))
                .h_full()
                .center_y()
                .child(arr.build(cx)),
        );
    }

    let part_kind = if has_children { MenuPart::SubMenuTitle } else { MenuPart::Item };
    if item.disabled {
        return ctx.parts.apply_part(part_kind, r.disabled(true).cursor(Cursor::NotAllowed), theme);
    }

    let ease = menu_hover_anim(theme);
    r = r
        .hover_group_pointer()
        .hover_fill(hover_bg)
        .press_fill(press_bg)
        .press_motion(ease, ease)
        .cursor(Cursor::Pointer)
        .focus_ring(3.0, 1.0, theme.primary.border);

    let built = if has_children {
        attach_popup_trigger(
            cx,
            r,
            &ctx.menu_key,
            &item.key,
            level + 1,
            child_open,
            ctx.open_controlled,
            ctx.trigger_action,
            ctx.open_delay,
            ctx.close_delay,
            &ctx.on_open_change,
        )
    } else {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let mid = ctx.menu_key.clone();
        let k = item.key.clone();
        let selectable = ctx.selectable;
        let sel_ctrl = ctx.sel_controlled;
        let open_ctrl = ctx.open_controlled;
        let mult = ctx.multiple;
        let base_sel = ctx.selected_keys.clone();
        let on_sel = ctx.on_select.clone();
        let on_clk = ctx.on_click.clone();
        r.on_press(TxHandler::from_erased(move |mut s, tx| {
            store.update(&scope, &mid, MenuUiState::default, |st| {
                if selectable && !sel_ctrl {
                    toggle_key_in_selected(st, &k, mult, &base_sel);
                }
                if !open_ctrl {
                    st.popup_path.clear();
                    st.hovered_anchors.clear();
                    st.hovered_popups.clear();
                }
            });
            if selectable && let Some(h) = &on_sel {
                h(s.reborrow(), &k, tx);
            }
            if let Some(h) = &on_clk {
                h(s, &k, tx);
            }
        }))
    };
    ctx.parts.apply_part(part_kind, built, theme)
}

fn build_submenu_card(
    cx: &UiCtx,
    ctx: &PopupMenuCtx,
    sub: &MenuItem,
    sub_key: &str,
    level: usize,
    pop_theme: MenuTheme,
    next_key: Option<&str>,
) -> El {
    let theme = cx.theme();
    let dark = pop_theme == MenuTheme::Dark;
    let mut list = col().w_full().min_w(160.0).gap(4.0);
    for child in &sub.children {
        list = list.child(build_popup_item(
            cx,
            ctx,
            child,
            level,
            pop_theme,
            false,
            next_key,
        ));
    }

    let card_bg = if dark {
        theme.components.menu_dark_bg
    } else {
        theme.color_bg_elevated
    };
    let ease = menu_hover_anim(theme);
    let mut card = col()
        .key(format!("{}/popup-{}", ctx.menu_key, sub_key))
        .role("menu")
        .w_fit()
        .min_w(160.0)
        .py(4.0)
        .radius(theme.border_radius_lg)
        .fill(card_bg)
        .hover_motion_within(ease, ease)
        .child(list.max_h(360.0).scroll(ScrollSpec { stick_bottom: false }));
    if dark {
        card = card.border(1.0, Color::WHITE.alpha(0.08));
    }
    card = theme.apply_shadow(card, &theme.box_shadow_secondary);

    if !ctx.open_controlled {
        let store_esc = cx.store().clone();
        let scope_esc = cx.scope().to_owned();
        let mid_esc = ctx.menu_key.clone();
        card = card.on_escape_handler(TxHandler::any(move |_| {
            store_esc.update(&scope_esc, &mid_esc, MenuUiState::default, |st| {
                st.popup_path.clear();
                st.hovered_anchors.clear();
                st.hovered_popups.clear();
            });
        }));
    }
    ctx.parts.apply_part(MenuPart::Popup, card, theme)
}

fn attach_hover_track(el: El, cx: &UiCtx, ctx: &PopupMenuCtx, sub_key: &str) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let mid = ctx.menu_key.clone();
    let sk = sub_key.to_owned();
    let open_ctrl = ctx.open_controlled;
    let oc = ctx.on_open_change.clone();
    el.hover_delays(
        Duration::ZERO,
        Duration::from_secs_f32(ctx.close_delay.max(0.0)),
    )
    .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
        let mut changed = false;
        let mut close_ctrl = false;
        store.update(&scope, &mid, MenuUiState::default, |st| {
            if inside {
                st.hovered_popups.insert(sk.clone());
            } else {
                st.hovered_popups.remove(&sk);
                changed = if !open_ctrl {
                    let len_before = st.popup_path.len();
                    prune_popup_path(st);
                    st.popup_path.len() != len_before
                } else {
                    false
                };
                close_ctrl = !st.hovered_anchors.contains(&sk);
            }
        });
        let fire_close = open_ctrl && close_ctrl && oc.is_some();
        if !changed && !fire_close {
            tx.live_only();
        }
        if let (true, Some(h)) = (fire_close, &oc) {
            h(s, &sk, tx);
        }
    }))
}

pub(crate) fn build_local_submenu_popups(
    ctx: &PopupMenuCtx,
    root_items: &[MenuItem],
    popup_path: &[String],
    cx: &UiCtx,
) -> Vec<El> {
    let theme = cx.theme();
    let mut out = Vec::new();
    let mut current_theme = ctx.parent_theme;
    for (level, sub_key) in popup_path.iter().enumerate() {
        let Some(sub) = MenuItem::find_item_by_key(root_items, sub_key) else {
            break;
        };
        if sub.children.is_empty() {
            break;
        }
        current_theme = sub.theme.unwrap_or(current_theme);
        let next_key = popup_path.get(level + 1).map(String::as_str);
        let mut card = build_submenu_card(cx, ctx, sub, sub_key, level, current_theme, next_key);
        if ctx.trigger_action == MenuTriggerAction::Hover {
            card = attach_hover_track(card, cx, ctx, sub_key);
        }
        card = if theme.motion {
            card.transition(popup_transition(Side::Right))
        } else {
            card.transition(Transition::none())
        };
        out.push(el().pt(theme.padding_xxs).child(card));
    }
    out
}

pub(crate) fn push_submenu_popups(
    ctx: &PopupMenuCtx,
    root_items: &[MenuItem],
    overflow_item: Option<&MenuItem>,
    popup_path: &[String],
    cx: &UiCtx,
) {
    if popup_path.is_empty() {
        return;
    }
    let theme = cx.theme();

    if ctx.trigger_action == MenuTriggerAction::Click && !ctx.open_controlled {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let mid = ctx.menu_key.clone();
        cx.push_popup(rune_headless::scrim_handler(
            format!("{}/scrim", ctx.menu_key),
            TxHandler::any(move |_| {
                store.update(&scope, &mid, MenuUiState::default, |st| {
                    st.popup_path.clear();
                    st.hovered_anchors.clear();
                    st.hovered_popups.clear();
                });
            }),
        ));
    }

    let mut current_theme = ctx.parent_theme;
    for (level, sub_key) in popup_path.iter().enumerate() {
        let sub_item = if level == 0 && sub_key == OVERFLOW_SUBMENU_KEY {
            overflow_item
        } else {
            MenuItem::find_item_by_key(root_items, sub_key)
        };
        let Some(sub) = sub_item else { break };
        if sub.children.is_empty() {
            break;
        }
        current_theme = sub.theme.unwrap_or(current_theme);
        let next_key = popup_path.get(level + 1).map(String::as_str);
        let card = build_submenu_card(cx, ctx, sub, sub_key, level, current_theme, next_key);

        let (anchor_key, side, bridge_gap) = if level == 0 && ctx.mode == MenuMode::Horizontal {
            let ak = if sub_key == OVERFLOW_SUBMENU_KEY {
                format!("{}/overflow", ctx.menu_key)
            } else {
                format!("{}/h-{}", ctx.menu_key, sub_key)
            };
            (ak, Side::Bottom, 4.0)
        } else {
            (format!("{}/item-{}", ctx.menu_key, sub_key), Side::Right, 4.0)
        };

        let mut popup = if ctx.trigger_action == MenuTriggerAction::Hover {
            let anchored = wrap_hover_bridge(
                format!("{}/pop-shell-{}", ctx.menu_key, sub_key),
                side,
                bridge_gap,
                card,
            )
            .anchored_fit(anchor_key, side, Align::Start, 0.0);
            attach_hover_track(anchored, cx, ctx, sub_key)
        } else {
            card.anchored_fit(anchor_key, side, Align::Start, bridge_gap)
        };

        popup = if theme.motion {
            popup.transition(popup_transition(side))
        } else {
            popup.transition(Transition::none())
        };
        cx.push_popup(popup);
    }
}

pub(crate) fn push_collapsed_tooltip(
    menu_key: &str,
    items: &[MenuItem],
    hovered_key: Option<&str>,
    tooltip_cfg: MenuTooltip,
    cx: &UiCtx,
) {
    if matches!(tooltip_cfg, MenuTooltip::Disabled) {
        return;
    }
    let Some(item_key) = hovered_key else { return };
    let Some(item) = MenuItem::find_item_by_key(items, item_key) else {
        return;
    };
    if item.has_submenu_children() || item.disabled {
        return;
    }
    let tip_text = item.title.as_deref().unwrap_or(&item.label);
    if tip_text.trim().is_empty() {
        return;
    }
    let theme = cx.theme();

    let (side, align) = match tooltip_cfg {
        MenuTooltip::Placement(p) => p.to_side_align(),
        MenuTooltip::Auto | MenuTooltip::Disabled => (Side::Right, Align::Center),
    };
    let mut bubble = el()
        .key(format!("{menu_key}/tip-{item_key}"))
        .role("tooltip")
        .inert()
        .px(8.0)
        .py(6.0)
        .radius(theme.border_radius)
        .fill(theme.color_bg_spotlight)
        .anchored_fit(format!("{menu_key}/item-{item_key}"), side, align, 8.0)
        .child(
            text(tip_text.to_owned())
                .font(theme.font_base())
                .color(theme.color_text_light_solid),
        );
    bubble = theme.apply_shadow(bubble, &theme.box_shadow_secondary);
    bubble = if theme.motion {
        bubble.transition(popup_transition(side))
    } else {
        bubble.transition(Transition::none())
    };
    cx.push_popup(bubble);
}
