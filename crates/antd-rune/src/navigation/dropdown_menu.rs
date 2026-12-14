//! Internal `Dropdown` popup, hover-bridge, context-menu anchor, and cascading submenu engine.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use rune::{
    Align, BoolHandler, Color, Cursor, El, PointerEvent, PointerHandler, ScrollSpec, Side,
    StateAccess, Transition, Tx, col, el, row, text,
};
use rune_headless::StrHandler;

use super::dropdown::{DropdownItem, DropdownOpenSource, DropdownTrigger};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::Placement;

pub(crate) type OpenChangeHandler =
    Rc<dyn Fn(StateAccess<'_>, bool, DropdownOpenSource, &mut Tx)>;

#[derive(Clone, Debug, Default)]
struct DropdownRtState {
    open: bool,
    opened_by_hover: bool,
    trigger_hovered: bool,
    menu_hovered: bool,
    active_submenu: Option<String>,
    submenu_row_hovered: bool,
    submenu_card_hovered: bool,
    context_point: Option<[f32; 2]>,
    trigger_size: [f32; 2],
}

thread_local! {
    static DROPDOWN_STATE: RefCell<HashMap<String, DropdownRtState>> = RefCell::new(HashMap::new());
}

pub(crate) fn dropdown_open_state(key: &str) -> bool {
    DROPDOWN_STATE.with(|m| m.borrow().get(key).is_some_and(|st| st.open))
}

pub(crate) fn set_dropdown_open_state(key: &str, open: bool) {
    DROPDOWN_STATE.with(|m| {
        let mut map = m.borrow_mut();
        let st = map.entry(key.to_owned()).or_default();
        st.open = open;
        if !open {
            st.opened_by_hover = false;
            st.active_submenu = None;
            st.submenu_row_hovered = false;
            st.submenu_card_hovered = false;
        }
    });
}

pub(crate) struct DropdownRenderSpec {
    pub(crate) key: String,
    pub(crate) trigger: El,
    pub(crate) items: Vec<DropdownItem>,
    pub(crate) open: Option<bool>,
    pub(crate) placement: Placement,
    pub(crate) arrow: bool,
    pub(crate) arrow_point_at_center: bool,
    pub(crate) disabled: bool,
    pub(crate) auto_close: bool,
    pub(crate) block: bool,
    pub(crate) triggers: Vec<DropdownTrigger>,
    pub(crate) mouse_enter_delay: f32,
    pub(crate) mouse_leave_delay: f32,
    pub(crate) popup_footer: Option<El>,
    pub(crate) on_close: Option<rune::TxHandler>,
    pub(crate) on_open_change: Option<OpenChangeHandler>,
    pub(crate) on_select: Option<StrHandler>,
}

#[allow(clippy::too_many_arguments)]
fn notify_open(
    key: &str,
    controlled: bool,
    next_open: bool,
    by_hover: bool,
    source: DropdownOpenSource,
    on_open_change: &Option<OpenChangeHandler>,
    on_close: &Option<rune::TxHandler>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    DROPDOWN_STATE.with(|m| {
        let mut map = m.borrow_mut();
        let st = map.entry(key.to_owned()).or_default();
        if !controlled {
            st.open = next_open;
            st.opened_by_hover = next_open && by_hover;
        } else if next_open {
            st.opened_by_hover = by_hover;
        }
        if !controlled && !next_open {
            st.active_submenu = None;
            st.submenu_row_hovered = false;
            st.submenu_card_hovered = false;
        }
    });
    if let Some(cb) = on_open_change {
        cb(s.reborrow(), next_open, source, tx);
    }
    if !next_open && let Some(ch) = on_close {
        ch.call(s, tx);
    }
}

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
        (Color::TRANSPARENT, theme.error.base, theme.error.active, Some(theme.color_text_light_solid))
    } else if item.selected {
        (theme.primary.bg, theme.primary.bg_hover, theme.primary.border, None)
    } else {
        (Color::TRANSPARENT, theme.color_fill_tertiary, theme.color_fill_secondary, None)
    };
    (fg, bg, hover_bg, press_bg, hover_fg)
}

#[allow(clippy::too_many_arguments)]
fn build_leaf_row(
    root_key: &str,
    row_key: String,
    item: DropdownItem,
    auto_close: bool,
    on_select: &Option<StrHandler>,
    effective_close: &rune::TxHandler,
    theme: &AntTheme,
) -> El {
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
        row_el = row_el.child(ic_b.build(theme));
    }
    let mut lbl = text(item.label).grow(1.0).font(theme.font_base()).color(fg);
    if let Some(hfg) = hover_fg {
        lbl = lbl.group_color(hfg);
    }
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
                .build(theme),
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
    root_key: &str,
    sub_key: &str,
    label: &str,
    item: &DropdownItem,
    active_sub: bool,
    leave_delay: f32,
    theme: &AntTheme,
) -> El {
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

    if let Some(ic) = item.icon {
        row_el = row_el.child(AntIcon::new(ic).size(icon_sz).color(fg).build(theme));
    }
    row_el = row_el
        .child(text(label.to_owned()).grow(1.0).font(theme.font_base()).color(fg))
        .child(
            AntIcon::new(&crate::icons::RIGHT)
                .size(10.0)
                .color(if item.disabled { theme.color_text_disabled } else { theme.color_text_tertiary })
                .build(theme),
        );

    if !item.disabled {
        let k_hov = root_key.to_owned();
        let sk_hov = sub_key.to_owned();
        let k_clk = k_hov.clone();
        let sk_clk = sk_hov.clone();
        row_el = row_el
            .hover_delays(Duration::from_secs_f32(0.04), Duration::from_secs_f32(leave_delay.max(0.05)))
            .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                let changed = DROPDOWN_STATE.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_hov.clone()).or_default();
                    if inside {
                        st.submenu_row_hovered = true;
                        let diff = st.active_submenu.as_deref() != Some(sk_hov.as_str());
                        st.active_submenu = Some(sk_hov.clone());
                        diff
                    } else {
                        st.submenu_row_hovered = false;
                        if !st.submenu_card_hovered && st.active_submenu.as_deref() == Some(sk_hov.as_str()) {
                            st.active_submenu = None;
                            true
                        } else {
                            false
                        }
                    }
                });
                if !changed {
                    tx.live_only();
                }
            }))
            .on_press(rune::TxHandler::any(move |_| {
                DROPDOWN_STATE.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_clk.clone()).or_default();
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
fn build_menu_list(
    root_key: &str,
    items: Vec<DropdownItem>,
    item_key_prefix: &str,
    active_submenu: Option<&str>,
    auto_close: bool,
    leave_delay: f32,
    on_select: &Option<StrHandler>,
    effective_close: &rune::TxHandler,
    theme: &AntTheme,
    submenu_out: &mut Option<(String, Vec<DropdownItem>)>,
) -> El {
    let mut list = col().w_full().min_w(152.0).gap(2.0);
    for (idx, item) in items.into_iter().enumerate() {
        if item.divider_before {
            list = list.child(el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split));
        }
        if item.is_group {
            list = list.child(
                el().w_full()
                    .px(theme.padding_sm)
                    .py(5.0)
                    .child(text(item.label).font(theme.font_base()).color(theme.color_text_tertiary)),
            );
            let mut g_col = col().w_full().pl(theme.margin_xs).gap(2.0);
            for (gidx, child) in item.children.into_iter().enumerate() {
                if child.divider_before {
                    g_col = g_col.child(el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split));
                }
                let rkey = format!("{root_key}/{item_key_prefix}-{idx}-{gidx}");
                g_col = g_col.child(build_leaf_row(
                    root_key,
                    rkey,
                    child,
                    auto_close,
                    on_select,
                    effective_close,
                    theme,
                ));
            }
            list = list.child(g_col);
        } else if !item.children.is_empty() {
            let sk = item.key.clone();
            let is_active = active_submenu == Some(sk.as_str()) && !item.disabled;
            let row_el = build_submenu_row(root_key, &sk, &item.label, &item, is_active, leave_delay, theme);
            if is_active {
                *submenu_out = Some((sk, item.children));
            }
            list = list.child(row_el);
        } else {
            let rkey = format!("{root_key}/{item_key_prefix}-{idx}");
            list = list.child(build_leaf_row(
                root_key,
                rkey,
                item,
                auto_close,
                on_select,
                effective_close,
                theme,
            ));
        }
    }
    list
}

fn build_arrow(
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

fn build_menu_card(key: String, list: El, theme: &AntTheme) -> El {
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

fn wrap_hover_bridge(shell_key: String, side: Side, gap: f32, child: El) -> El {
    let s = el().key(shell_key).child(child);
    match side {
        Side::Bottom => s.pt(gap),
        Side::Top => s.pb(gap),
        Side::Right => s.pl(gap),
        Side::Left => s.pr(gap),
    }
}

fn slide_transition(side: Side) -> Transition {
    let (ox, oy) = match side {
        Side::Bottom => (0.0, -4.0),
        Side::Top => (0.0, 4.0),
        Side::Right => (-4.0, 0.0),
        Side::Left => (4.0, 0.0),
    };
    Transition::offset(ox, oy).combined(Transition::opacity())
}

pub(crate) fn render_dropdown(
    spec: DropdownRenderSpec,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let controlled = spec.open.is_some();
    let rt_snap = DROPDOWN_STATE.with(|m| {
        let mut map = m.borrow_mut();
        let st = map.entry(spec.key.clone()).or_default();
        let open_now = !spec.disabled && spec.open.unwrap_or(st.open);
        if !open_now {
            st.opened_by_hover = false;
            st.menu_hovered = false;
            st.active_submenu = None;
            st.submenu_row_hovered = false;
            st.submenu_card_hovered = false;
        }
        (st.clone(), open_now)
    });
    let (rt_snap, is_open) = rt_snap;

    let has_hover = spec.triggers.contains(&DropdownTrigger::Hover);
    let has_click = spec.triggers.contains(&DropdownTrigger::Click);
    let has_context = spec.triggers.contains(&DropdownTrigger::ContextMenu);

    let trigger_key = format!("{}/trigger", spec.key);

    // Click handler (skip chaining when controlled without `on_open_change`, so external button `on_press` does not double-toggle)
    let mut inner_trigger = spec.trigger;
    if has_click && !spec.disabled && (!controlled || spec.on_open_change.is_some()) {
        let k_tog = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        inner_trigger = inner_trigger.chain_on_press(rune::TxHandler::from_erased(move |s, tx| {
            let cur = if let Some(ov) = spec.open {
                ov
            } else {
                DROPDOWN_STATE.with(|m| m.borrow().get(&k_tog).is_some_and(|st| st.open))
            };
            notify_open(
                &k_tog,
                controlled,
                !cur,
                false,
                DropdownOpenSource::Trigger,
                &oc,
                &cl,
                s,
                tx,
            );
        }));
    }

    // Inline triggers use `.w_fit()` so anchored popups never drift; full-width targets opt into `.block(true)`.
    let trigger_base = el().key(trigger_key.clone()).h_fit();
    let mut trigger = if spec.block {
        trigger_base.w_full()
    } else {
        trigger_base.w_fit()
    }
    .child(inner_trigger);

    if spec.arrow && spec.arrow_point_at_center {
        let k_lay = spec.key.clone();
        trigger = trigger.on_layout_any(move |rect, tx| {
            DROPDOWN_STATE.with(|m| {
                m.borrow_mut().entry(k_lay.clone()).or_default().trigger_size = [rect[2], rect[3]];
            });
            tx.live_only();
        });
    }

    if has_hover && !spec.disabled {
        // Re-entering an already-open trigger uses 0ms delay so returning from menu never flickers closed.
        let enter_dur = if is_open {
            Duration::ZERO
        } else {
            Duration::from_secs_f32(spec.mouse_enter_delay)
        };
        let leave_dur = Duration::from_secs_f32(spec.mouse_leave_delay);
        let k_hov = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        trigger = trigger
            .hover_delays(enter_dur, leave_dur)
            .chain_on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                let action = DROPDOWN_STATE.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_hov.clone()).or_default();
                    st.trigger_hovered = inside;
                    if inside {
                        (!is_open).then_some(true)
                    } else {
                let any_hover = st.trigger_hovered || st.menu_hovered || st.submenu_card_hovered;
                (!any_hover && st.opened_by_hover).then_some(false)
            }
        });
        if let Some(next_open) = action {
            notify_open(&k_hov, controlled, next_open, next_open, DropdownOpenSource::Trigger, &oc, &cl, s, tx);
        } else {
            tx.live_only();
        }
            }));
    }

    if has_context && !spec.disabled {
        let k_ctx = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        trigger = trigger.chain_on_secondary_press_local_handler(PointerHandler::from_erased(
            move |s, ev: PointerEvent, tx| {
                let win = ev.window();
                DROPDOWN_STATE.with(|m| {
                    m.borrow_mut().entry(k_ctx.clone()).or_default().context_point = Some([win.x, win.y]);
                });
                notify_open(&k_ctx, controlled, true, false, DropdownOpenSource::Trigger, &oc, &cl, s, tx);
            },
        ));
    }

    if is_open {
        let k_close = spec.key.clone();
        let oc_close = spec.on_open_change.clone();
        let uc_close = spec.on_close.clone();
        let make_close = move |src: DropdownOpenSource| {
            let k_c = k_close.clone();
            let oc_c = oc_close.clone();
            let uc_c = uc_close.clone();
            rune::TxHandler::from_erased(move |s, tx| {
                notify_open(&k_c, controlled, false, false, src, &oc_c, &uc_c, s, tx);
            })
        };
        let close_from_menu = make_close(DropdownOpenSource::Menu);
        let close_from_trigger = make_close(DropdownOpenSource::Trigger);

        let legacy_controlled_click = controlled && spec.on_open_change.is_none();
        let is_hover_session = has_hover && rt_snap.opened_by_hover && !legacy_controlled_click;
        let can_self_close = !controlled || spec.on_open_change.is_some() || spec.on_close.is_some();

        // Hover-opened dropdowns omit full-screen scrim so adjacent hover triggers work smoothly.
        if !is_hover_session && can_self_close {
            layer.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", spec.key),
                close_from_trigger.clone(),
            ));
        }

        let ctx_anchor_pt = has_context.then_some(rt_snap.context_point).flatten();
        let anchor_key = if let Some([px, py]) = ctx_anchor_pt {
            let ak = format!("{}/ctx-anchor", spec.key);
            layer.push_popup(el().key(ak.clone()).absolute(px, py).w(1.0).h(1.0));
            ak
        } else {
            trigger_key.clone()
        };

        let (side, align) = if ctx_anchor_pt.is_some() {
            (Side::Bottom, Align::Start)
        } else {
            spec.placement.to_side_align()
        };
        let offset_px = if spec.arrow { 8.0 } else { 4.0 };

        let mut active_sub_out = None;
        let list = build_menu_list(
            &spec.key,
            spec.items,
            "item",
            rt_snap.active_submenu.as_deref(),
            spec.auto_close,
            spec.mouse_leave_delay,
            &spec.on_select,
            &close_from_menu,
            theme,
            &mut active_sub_out,
        );

        let mut card = build_menu_card(format!("{}/menu", spec.key), list, theme);
        if let Some(footer) = spec.popup_footer {
            card = card
                .child(el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split))
                .child(el().w_full().px(theme.padding_xs).py(theme.padding_xxs).child(footer));
        }
        if spec.arrow && ctx_anchor_pt.is_none() {
            card = card.child(build_arrow(
                side,
                align,
                spec.arrow_point_at_center,
                rt_snap.trigger_size,
                theme,
            ));
        }
        if can_self_close {
            card = card.on_escape_handler(close_from_trigger.clone());
        }

        let mut popup_root = if has_hover && ctx_anchor_pt.is_none() {
            let k_m = spec.key.clone();
            let oc_m = spec.on_open_change.clone();
            let cl_m = spec.on_close.clone();
            wrap_hover_bridge(format!("{}/menu-shell", spec.key), side, offset_px, card)
                .anchored_fit(anchor_key, side, align, 0.0)
                .focus_return(trigger_key)
                .hover_delays(Duration::ZERO, Duration::from_secs_f32(spec.mouse_leave_delay))
                .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                    let close_now = DROPDOWN_STATE.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(k_m.clone()).or_default();
                        st.menu_hovered = inside;
                        if inside {
                            false
                        } else {
                            let any_hover =
                                st.trigger_hovered || st.menu_hovered || st.submenu_card_hovered;
                            !any_hover && st.opened_by_hover
                        }
                    });
                    if close_now {
                        notify_open(&k_m, controlled, false, false, DropdownOpenSource::Trigger, &oc_m, &cl_m, s, tx);
                    } else {
                        tx.live_only();
                    }
                }))
        } else {
            card.anchored_fit(anchor_key, side, align, offset_px)
                .focus_return(trigger_key)
        };
        if theme.motion {
            popup_root = popup_root.transition(slide_transition(side));
        }
        layer.push_popup(popup_root);

        if let Some((sub_key, sub_children)) = active_sub_out {
            let mut nested = None;
            let sub_list = build_menu_list(
                &spec.key,
                sub_children,
                &format!("sub-{sub_key}-item"),
                None,
                spec.auto_close,
                spec.mouse_leave_delay,
                &spec.on_select,
                &close_from_menu,
                theme,
                &mut nested,
            );
            let sub_card = build_menu_card(format!("{}/submenu-{sub_key}", spec.key), sub_list, theme);

            let row_key = format!("{}/sub-row-{sub_key}", spec.key);
            let k_s = spec.key.clone();
            let sk_s = sub_key.clone();
            let oc_s = spec.on_open_change.clone();
            let cl_s = spec.on_close.clone();
            let mut sub_shell = wrap_hover_bridge(
                format!("{}/submenu-shell-{sub_key}", spec.key),
                Side::Right,
                4.0,
                sub_card,
            )
            .anchored_fit(row_key, Side::Right, Align::Start, 0.0)
            .hover_delays(Duration::ZERO, Duration::from_secs_f32(spec.mouse_leave_delay))
            .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                let (changed_sub, close_root) = DROPDOWN_STATE.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_s.clone()).or_default();
                    st.submenu_card_hovered = inside;
                    if inside {
                        let diff = st.active_submenu.as_deref() != Some(sk_s.as_str());
                        st.active_submenu = Some(sk_s.clone());
                        (diff, false)
                    } else {
                        let cleared = if !st.submenu_row_hovered
                            && st.active_submenu.as_deref() == Some(sk_s.as_str())
                        {
                            st.active_submenu = None;
                            true
                        } else {
                            false
                        };
                        let any_hover =
                            st.trigger_hovered || st.menu_hovered || st.submenu_card_hovered;
                        (cleared, !any_hover && st.opened_by_hover)
                    }
                });
                if close_root {
                    notify_open(&k_s, controlled, false, false, DropdownOpenSource::Trigger, &oc_s, &cl_s, s, tx);
                } else if !changed_sub {
                    tx.live_only();
                }
            }));
            if theme.motion {
                sub_shell = sub_shell.transition(slide_transition(Side::Right));
            }
            layer.push_popup(sub_shell);
        }
    }

    trigger
}
