//! Popup menu list, item rows, arrow, and hover-bridge builders for `Dropdown`.

use std::time::Duration;

use rune::{
    Align, BoolHandler, Color, Cursor, El, ScrollSpec, Side, StateAccess, Transition, Tx, col, el,
    row, text,
};
use rune_headless::StrHandler;

use super::dropdown::{DropdownItem, DropdownPart};
use super::dropdown_menu::DropdownRtState;
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::{AntTheme, AntThemeExt};

fn menu_item_colors(
    item: &DropdownItem,
    theme: &AntTheme,
) -> (Color, Color, Color, Color, Option<Color>) {
    let fg = if item.disabled {
        theme.color_text_disabled
    } else if item.danger {
        theme.error.base
    } else if item.selected {
        theme.primary.base
    } else {
        theme.color_text
    };
    let (bg, hover_bg, press_bg, hover_fg) = if item.disabled {
        (Color::TRANSPARENT, Color::TRANSPARENT, Color::TRANSPARENT, None)
    } else if item.danger {
        (
            Color::TRANSPARENT,
            theme.error.base,
            theme.error.active,
            Some(theme.color_text_light_solid),
        )
    } else if item.selected {
        (theme.primary.bg, theme.primary.bg_hover, theme.primary.border, None)
    } else {
        (
            Color::TRANSPARENT,
            theme.color_fill_tertiary,
            theme.color_fill_secondary,
            None,
        )
    };
    (fg, bg, hover_bg, press_bg, hover_fg)
}

#[allow(clippy::too_many_arguments)]
fn build_leaf_row(
    cx: &UiCtx,
    root_key: &str,
    row_key: String,
    item: DropdownItem,
    auto_close: bool,
    on_select: &Option<StrHandler>,
    effective_close: &rune::TxHandler,
) -> El {
    let theme = cx.theme();
    let item_h = theme.control_height;
    let item_px = theme.padding_sm;
    let icon_sz = if theme.compact { 12.0 } else { 14.0 };
    let (fg, bg, hover_bg, press_bg, hover_fg) = menu_item_colors(&item, theme);

    let a11y_label = if item.label.trim().is_empty() {
        item.key.clone()
    } else {
        item.label.clone()
    };
    let mut row_el = row()
        .key(row_key)
        .role("menuitem")
        .label(a11y_label)
        .w_full()
        .h(item_h)
        .px(item_px)
        .gap(theme.margin_xs)
        .center_y()
        .radius(theme.border_radius_sm)
        .fill(bg)
        .focusable(!item.disabled)
        .keyboard_focus_only();

    if !item.disabled {
        row_el = row_el
            .hover_group_pointer()
            .hover_fill(hover_bg)
            .press_fill(press_bg)
            .cursor(Cursor::Pointer)
            .focus_ring(2.0, 1.0, theme.primary.border);
    } else {
        row_el = row_el.disabled(true).cursor(Cursor::NotAllowed);
    }

    if let Some(ic) = item.icon {
        let mut ic_b = AntIcon::new(ic).size(icon_sz).color(fg);
        if let Some(hfg) = hover_fg {
            ic_b = ic_b.group_color(hfg);
        }
        row_el = row_el.child(ic_b.build(cx));
    }
    let lbl = if let Some(ref slot) = item.label_slot {
        slot.render_styled(cx, theme.font_base(), fg).grow(1.0)
    } else {
        let mut t = text(item.label).grow(1.0).font(theme.font_base()).color(fg);
        if let Some(hfg) = hover_fg {
            t = t.group_color(hfg);
        }
        t
    };
    row_el = row_el.child(lbl);

    if let Some(extra) = item.extra {
        let mut ex = text(extra).font(theme.font_sm()).color(theme.color_text_tertiary);
        if let Some(hfg) = hover_fg {
            ex = ex.group_color(hfg);
        }
        row_el = row_el.child(ex);
    } else if item.selected {
        row_el = row_el.child(
            AntIcon::new(&crate::icons::CHECK)
                .size(12.0)
                .color(theme.primary.base)
                .build(cx),
        );
    }

    if !item.disabled {
        let item_key = item.key.clone();
        let on_sel = on_select.clone();
        let on_close = effective_close.clone();
        let _ = root_key;
        row_el = row_el.on_press(rune::TxHandler::from_erased(
            move |mut s: StateAccess<'_>, tx: &mut Tx| {
                if let Some(sel) = &on_sel {
                    sel(s.reborrow(), &item_key, tx);
                }
                if auto_close {
                    on_close.call(s, tx);
                }
            },
        ));
    }
    row_el
}

#[allow(clippy::too_many_arguments)]
fn build_submenu_row(
    cx: &UiCtx,
    root_key: &str,
    sub_key: &str,
    label: &str,
    item: &DropdownItem,
    active_sub: bool,
    leave_delay: f32,
) -> El {
    let theme = cx.theme();
    let item_h = theme.control_height;
    let item_px = theme.padding_sm;
    let icon_sz = if theme.compact { 12.0 } else { 14.0 };
    let fg = if item.disabled {
        theme.color_text_disabled
    } else if active_sub {
        theme.primary.base
    } else {
        theme.color_text
    };
    let bg = if active_sub && !item.disabled {
        theme.color_fill_tertiary
    } else {
        Color::TRANSPARENT
    };

    let mut row_el = row()
        .key(format!("{root_key}/sub-row-{sub_key}"))
        .role("menuitem")
        .label(label.to_owned())
        .w_full()
        .h(item_h)
        .px(item_px)
        .gap(theme.margin_xs)
        .center_y()
        .radius(theme.border_radius_sm)
        .fill(bg)
        .focusable(!item.disabled)
        .keyboard_focus_only();

    if !item.disabled {
        row_el = row_el
            .hover_group_pointer()
            .hover_fill(theme.color_fill_tertiary)
            .press_fill(theme.color_fill_secondary)
            .cursor(Cursor::Pointer)
            .focus_ring(2.0, 1.0, theme.primary.border);
    } else {
        row_el = row_el.disabled(true).cursor(Cursor::NotAllowed);
    }

    if let Some(ref ic) = item.icon {
        row_el = row_el.child(AntIcon::new(ic.clone()).size(icon_sz).color(fg).build(cx));
    }
    row_el = row_el
        .child(text(label.to_owned()).grow(1.0).font(theme.font_base()).color(fg))
        .child(
            AntIcon::new(&crate::icons::RIGHT)
                .size(10.0)
                .color(if item.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text_tertiary
                })
                .build(cx),
        );

    if !item.disabled {
        let store_hov = cx.store().clone();
        let scope_hov = cx.scope().to_owned();
        let k_hov = root_key.to_owned();
        let sk_hov = sub_key.to_owned();

        let store_clk = store_hov.clone();
        let scope_clk = scope_hov.clone();
        let k_clk = k_hov.clone();
        let sk_clk = sk_hov.clone();

        row_el = row_el
            .hover_delays(
                Duration::from_secs_f32(0.04),
                Duration::from_secs_f32(leave_delay.max(0.05)),
            )
            .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                let mut changed = false;
                store_hov.update(&scope_hov, &k_hov, DropdownRtState::default, |st| {
                    if inside {
                        st.submenu_row_hovered = true;
                        changed = st.active_submenu.as_deref() != Some(sk_hov.as_str());
                        st.active_submenu = Some(sk_hov.clone());
                    } else {
                        st.submenu_row_hovered = false;
                        if !st.submenu_card_hovered
                            && st.active_submenu.as_deref() == Some(sk_hov.as_str())
                        {
                            st.active_submenu = None;
                            changed = true;
                        }
                    }
                });
                if !changed {
                    tx.live_only();
                }
            }))
            .on_press(rune::TxHandler::any(move |_| {
                store_clk.update(&scope_clk, &k_clk, DropdownRtState::default, |st| {
                    if st.active_submenu.as_deref() == Some(sk_clk.as_str()) {
                        st.active_submenu = None;
                    } else {
                        st.active_submenu = Some(sk_clk.clone());
                    }
                });
            }));
    }
    row_el
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_menu_list(
    cx: &UiCtx,
    root_key: &str,
    items: Vec<DropdownItem>,
    item_key_prefix: &str,
    active_submenu: Option<&str>,
    auto_close: bool,
    leave_delay: f32,
    on_select: &Option<StrHandler>,
    effective_close: &rune::TxHandler,
    parts: &PartModifiers<DropdownPart>,
    submenu_out: &mut Option<(String, Vec<DropdownItem>)>,
) -> El {
    let theme = cx.theme();
    let mut list = col().w_full().min_w(152.0).gap(2.0);
    for (idx, item) in items.into_iter().enumerate() {
        if item.divider_before {
            let div = parts.apply_part(
                DropdownPart::Divider,
                el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split),
                theme,
            );
            list = list.child(div);
        }
        if item.is_group {
            let gt_inner = if let Some(ref slot) = item.label_slot {
                slot.render_styled(cx, theme.font_base(), theme.color_text_tertiary)
            } else {
                text(item.label)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
            };
            let gt = parts.apply_part(
                DropdownPart::GroupTitle,
                el().w_full()
                    .px(theme.padding_sm)
                    .py(5.0)
                    .child(gt_inner),
                theme,
            );
            list = list.child(gt);
            let mut g_col = col().w_full().pl(theme.margin_xs).gap(2.0);
            for (gidx, child) in item.children.into_iter().enumerate() {
                if child.divider_before {
                    let div = parts.apply_part(
                        DropdownPart::Divider,
                        el().w_full()
                            .h(1.0)
                            .my(theme.margin_xxs)
                            .fill(theme.color_split),
                        theme,
                    );
                    g_col = g_col.child(div);
                }
                let rkey = format!("{root_key}/{item_key_prefix}-{idx}-{gidx}");
                let leaf = build_leaf_row(
                    cx,
                    root_key,
                    rkey,
                    child,
                    auto_close,
                    on_select,
                    effective_close,
                );
                g_col = g_col.child(parts.apply_part(DropdownPart::Item, leaf, theme));
            }
            list = list.child(g_col);
        } else if !item.children.is_empty() {
            let sk = item.key.clone();
            let is_active = active_submenu == Some(sk.as_str()) && !item.disabled;
            let row_el =
                build_submenu_row(cx, root_key, &sk, &item.label, &item, is_active, leave_delay);
            if is_active {
                *submenu_out = Some((sk, item.children));
            }
            list = list.child(parts.apply_part(DropdownPart::Item, row_el, theme));
        } else {
            let rkey = format!("{root_key}/{item_key_prefix}-{idx}");
            let leaf = build_leaf_row(
                cx,
                root_key,
                rkey,
                item,
                auto_close,
                on_select,
                effective_close,
            );
            list = list.child(parts.apply_part(DropdownPart::Item, leaf, theme));
        }
    }
    list
}

pub(super) fn build_arrow(
    side: Side,
    align: Align,
    point_at_center: bool,
    trigger_size: [f32; 2],
    theme: &AntTheme,
) -> El {
    let mut diamond = el()
        .w(8.0)
        .h(8.0)
        .radius(1.5)
        .fill(theme.color_bg_elevated)
        .rotate(std::f32::consts::FRAC_PI_4);
    if theme.dark {
        diamond = diamond.border(1.0, theme.color_border_secondary);
    }
    let edge_inset = |sz: f32| {
        if point_at_center && sz > 8.0 {
            (sz * 0.5 - 4.0).clamp(10.0, 128.0)
        } else {
            16.0
        }
    };
    let horiz = matches!(side, Side::Top | Side::Bottom);
    let cross_px = edge_inset(trigger_size[if horiz { 0 } else { 1 }]);
    let (l, t, r, b) = match (side, align) {
        (Side::Bottom, Align::Start) => (Some(cross_px), Some(-4.0), None, None),
        (Side::Bottom, Align::End) => (None, Some(-4.0), Some(cross_px), None),
        (Side::Bottom, Align::Center) => (Some(0.0), Some(-4.0), Some(0.0), None),
        (Side::Top, Align::Start) => (Some(cross_px), None, None, Some(-4.0)),
        (Side::Top, Align::End) => (None, None, Some(cross_px), Some(-4.0)),
        (Side::Top, Align::Center) => (Some(0.0), None, Some(0.0), Some(-4.0)),
        (Side::Right, Align::Start) => (Some(-4.0), Some(cross_px), None, None),
        (Side::Right, Align::End) => (Some(-4.0), None, None, Some(cross_px)),
        (Side::Right, Align::Center) => (Some(-4.0), Some(0.0), None, Some(0.0)),
        (Side::Left, Align::Start) => (None, Some(cross_px), Some(-4.0), None),
        (Side::Left, Align::End) => (None, None, Some(-4.0), Some(cross_px)),
        (Side::Left, Align::Center) => (None, Some(0.0), Some(-4.0), Some(0.0)),
    };
    let mut wrap = el().pin(l, t, r, b);
    wrap = match (horiz, align) {
        (true, Align::Center) => wrap.h(8.0).center(),
        (false, Align::Center) => wrap.w(8.0).center(),
        _ => wrap.w(8.0).h(8.0),
    };
    wrap.child(diamond)
}

pub(super) fn build_menu_card(key: String, list: El, theme: &AntTheme) -> El {
    let mut card = col()
        .key(key)
        .role("menu")
        .padding(theme.padding_xxs)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .child(list.max_h(312.0).scroll(ScrollSpec { stick_bottom: false }));
    if theme.dark {
        card = card.border(1.0, theme.color_border_secondary);
    }
    theme.apply_shadow(card, &theme.box_shadow_secondary)
}

pub(super) fn wrap_hover_bridge(shell_key: String, side: Side, gap: f32, child: El) -> El {
    let s = el().key(shell_key).child(child);
    match side {
        Side::Bottom => s.pt(gap),
        Side::Top => s.pb(gap),
        Side::Right => s.pl(gap),
        Side::Left => s.pr(gap),
    }
}

pub(super) fn slide_transition(side: Side) -> Transition {
    let (ox, oy) = match side {
        Side::Bottom => (0.0, -4.0),
        Side::Top => (0.0, 4.0),
        Side::Right => (-4.0, 0.0),
        Side::Left => (4.0, 0.0),
    };
    Transition::offset(ox, oy).combined(Transition::opacity())
}
