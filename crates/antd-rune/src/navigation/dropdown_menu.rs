//! Internal `Dropdown` popup, hover-bridge, context-menu anchor, and cascading submenu engine.

use std::rc::Rc;
use std::time::Duration;

use rune::{Align, BoolHandler, El, PointerEvent, PointerHandler, Side, StateAccess, Transition, Tx, el};
use rune_headless::StrHandler;

use super::dropdown::{DropdownItem, DropdownOpenSource, DropdownPart, DropdownPopupRenderFn, DropdownTrigger};
use super::dropdown_popup::{
    build_arrow, build_menu_card, build_menu_list, slide_transition, wrap_hover_bridge,
};
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::store::WidgetStore;
use crate::types::Placement;

pub(crate) type OpenChangeHandler =
    Rc<dyn Fn(StateAccess<'_>, bool, DropdownOpenSource, &mut Tx)>;

#[derive(Clone, Debug, Default)]
pub(super) struct DropdownRtState {
    pub(super) open: bool,
    pub(super) opened_by_hover: bool,
    pub(super) trigger_hovered: bool,
    pub(super) menu_hovered: bool,
    pub(super) active_submenu: Option<String>,
    pub(super) submenu_row_hovered: bool,
    pub(super) submenu_card_hovered: bool,
    pub(super) context_point: Option<[f32; 2]>,
    pub(super) trigger_size: [f32; 2],
}

pub(crate) fn dropdown_open_state(cx: &UiCtx, key: &str) -> bool {
    cx.store()
        .get::<DropdownRtState>(cx.scope(), key)
        .is_some_and(|st| st.open)
}

pub(crate) fn set_dropdown_open_state(store: &WidgetStore, scope: &str, key: &str, open: bool) {
    store.update(scope, key, DropdownRtState::default, |st| {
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
    pub(crate) popup_render: Option<DropdownPopupRenderFn>,
    pub(crate) parts: PartModifiers<DropdownPart>,
    pub(crate) on_close: Option<rune::TxHandler>,
    pub(crate) on_open_change: Option<OpenChangeHandler>,
    pub(crate) on_select: Option<StrHandler>,
}

#[allow(clippy::too_many_arguments)]
fn notify_open(
    store: &WidgetStore,
    scope: &str,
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
    store.update(scope, key, DropdownRtState::default, |st| {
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

pub(crate) fn render_dropdown(spec: DropdownRenderSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let controlled = spec.open.is_some();

    let prev_snap = store.get::<DropdownRtState>(scope, &spec.key);
    let is_open = !spec.disabled
        && spec
            .open
            .unwrap_or_else(|| prev_snap.as_ref().is_some_and(|st| st.open));
    let rt_snap = if let Some(mut st) = prev_snap {
        if !is_open
            && (st.opened_by_hover
                || st.menu_hovered
                || st.active_submenu.is_some()
                || st.submenu_row_hovered
                || st.submenu_card_hovered)
        {
            st.opened_by_hover = false;
            st.menu_hovered = false;
            st.active_submenu = None;
            st.submenu_row_hovered = false;
            st.submenu_card_hovered = false;
            store.set(scope, &spec.key, st.clone());
        }
        st
    } else {
        DropdownRtState::default()
    };

    let has_hover = spec.triggers.contains(&DropdownTrigger::Hover);
    let has_click = spec.triggers.contains(&DropdownTrigger::Click);
    let has_context = spec.triggers.contains(&DropdownTrigger::ContextMenu);
    let trigger_key = format!("{}/trigger", spec.key);

    // Click handler (skip chaining when controlled without `on_open_change`, so external button `on_press` does not double-toggle)
    let mut inner_trigger = spec.trigger;
    if has_click && !spec.disabled && (!controlled || spec.on_open_change.is_some()) {
        let store_tog = store.clone();
        let scope_tog = scope.to_owned();
        let k_tog = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        let controlled_open = spec.open;
        inner_trigger = inner_trigger.chain_on_press(rune::TxHandler::from_erased(move |s, tx| {
            let cur = if let Some(ov) = controlled_open {
                ov
            } else {
                store_tog
                    .get::<DropdownRtState>(&scope_tog, &k_tog)
                    .is_some_and(|st| st.open)
            };
            notify_open(
                &store_tog,
                &scope_tog,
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
        let store_lay = store.clone();
        let scope_lay = scope.to_owned();
        let k_lay = spec.key.clone();
        trigger = trigger.on_layout_any(move |rect, tx| {
            store_lay.update(&scope_lay, &k_lay, DropdownRtState::default, |st| {
                st.trigger_size = [rect[2], rect[3]];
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
        let store_hov = store.clone();
        let scope_hov = scope.to_owned();
        let k_hov = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        trigger = trigger
            .hover_delays(enter_dur, leave_dur)
            .chain_on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                let mut action = None;
                store_hov.update(&scope_hov, &k_hov, DropdownRtState::default, |st| {
                    st.trigger_hovered = inside;
                    action = if inside {
                        (!is_open).then_some(true)
                    } else {
                        let any_hover =
                            st.trigger_hovered || st.menu_hovered || st.submenu_card_hovered;
                        (!any_hover && st.opened_by_hover).then_some(false)
                    };
                });
                if let Some(next_open) = action {
                    notify_open(
                        &store_hov,
                        &scope_hov,
                        &k_hov,
                        controlled,
                        next_open,
                        next_open,
                        DropdownOpenSource::Trigger,
                        &oc,
                        &cl,
                        s,
                        tx,
                    );
                } else {
                    tx.live_only();
                }
            }));
    }

    if has_context && !spec.disabled {
        let store_ctx = store.clone();
        let scope_ctx = scope.to_owned();
        let k_ctx = spec.key.clone();
        let oc = spec.on_open_change.clone();
        let cl = spec.on_close.clone();
        trigger = trigger.chain_on_secondary_press_local_handler(PointerHandler::from_erased(
            move |s, ev: PointerEvent, tx| {
                let win = ev.window();
                store_ctx.update(&scope_ctx, &k_ctx, DropdownRtState::default, |st| {
                    st.context_point = Some([win.x, win.y]);
                });
                notify_open(
                    &store_ctx,
                    &scope_ctx,
                    &k_ctx,
                    controlled,
                    true,
                    false,
                    DropdownOpenSource::Trigger,
                    &oc,
                    &cl,
                    s,
                    tx,
                );
            },
        ));
    }

    if is_open {
        let make_close = |src: DropdownOpenSource| {
            let store_c = store.clone();
            let scope_c = scope.to_owned();
            let k_c = spec.key.clone();
            let oc_c = spec.on_open_change.clone();
            let uc_c = spec.on_close.clone();
            rune::TxHandler::from_erased(move |s, tx| {
                notify_open(
                    &store_c,
                    &scope_c,
                    &k_c,
                    controlled,
                    false,
                    false,
                    src,
                    &oc_c,
                    &uc_c,
                    s,
                    tx,
                );
            })
        };
        let close_from_menu = make_close(DropdownOpenSource::Menu);
        let close_from_trigger = make_close(DropdownOpenSource::Trigger);

        let legacy_controlled_click = controlled && spec.on_open_change.is_none();
        let is_hover_session = has_hover && rt_snap.opened_by_hover && !legacy_controlled_click;
        let can_self_close =
            !controlled || spec.on_open_change.is_some() || spec.on_close.is_some();

        // Hover-opened dropdowns omit full-screen scrim so adjacent hover triggers work smoothly.
        if !is_hover_session && can_self_close {
            cx.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", spec.key),
                close_from_trigger.clone(),
            ));
        }

        let ctx_anchor_pt = has_context.then_some(rt_snap.context_point).flatten();
        let anchor_key = if let Some([px, py]) = ctx_anchor_pt {
            let ak = format!("{}/ctx-anchor", spec.key);
            cx.push_popup(el().key(ak.clone()).absolute(px, py).w(1.0).h(1.0));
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
            cx,
            &spec.key,
            spec.items,
            "item",
            rt_snap.active_submenu.as_deref(),
            spec.auto_close,
            spec.mouse_leave_delay,
            &spec.on_select,
            &close_from_menu,
            &spec.parts,
            &mut active_sub_out,
        );

        let mut card = build_menu_card(format!("{}/menu", spec.key), list, theme);
        if let Some(footer) = spec.popup_footer {
            card = card
                .child(el().w_full().h(1.0).my(theme.margin_xxs).fill(theme.color_split))
                .child(
                    el().w_full()
                        .px(theme.padding_xs)
                        .py(theme.padding_xxs)
                        .child(footer),
                );
        }
        card = spec.parts.apply_part(DropdownPart::Popup, card, theme);
        if let Some(ref render_fn) = spec.popup_render {
            card = render_fn(card, cx);
        }
        if spec.arrow && ctx_anchor_pt.is_none() {
            let arrow = spec.parts.apply_part(
                DropdownPart::Arrow,
                build_arrow(
                    side,
                    align,
                    spec.arrow_point_at_center,
                    rt_snap.trigger_size,
                    theme,
                ),
                theme,
            );
            card = card.child(arrow);
        }
        if can_self_close {
            card = card.on_escape_handler(close_from_trigger);
        }

        let mut popup_root = if has_hover && ctx_anchor_pt.is_none() {
            let store_m = store.clone();
            let scope_m = scope.to_owned();
            let k_m = spec.key.clone();
            let oc_m = spec.on_open_change.clone();
            let cl_m = spec.on_close.clone();
            wrap_hover_bridge(format!("{}/menu-shell", spec.key), side, offset_px, card)
                .anchored_fit(anchor_key, side, align, 0.0)
                .focus_return(trigger_key)
                .hover_delays(Duration::ZERO, Duration::from_secs_f32(spec.mouse_leave_delay))
                .on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                    let mut close_now = false;
                    store_m.update(&scope_m, &k_m, DropdownRtState::default, |st| {
                        st.menu_hovered = inside;
                        if !inside {
                            let any_hover = st.trigger_hovered
                                || st.menu_hovered
                                || st.submenu_card_hovered;
                            close_now = !any_hover && st.opened_by_hover;
                        }
                    });
                    if close_now {
                        notify_open(
                            &store_m,
                            &scope_m,
                            &k_m,
                            controlled,
                            false,
                            false,
                            DropdownOpenSource::Trigger,
                            &oc_m,
                            &cl_m,
                            s,
                            tx,
                        );
                    } else {
                        tx.live_only();
                    }
                }))
        } else {
            card.anchored_fit(anchor_key, side, align, offset_px)
                .focus_return(trigger_key)
        };
        popup_root = if theme.motion {
            popup_root.transition(slide_transition(side))
        } else {
            popup_root.transition(Transition::none())
        };
        cx.push_popup(popup_root);

        if let Some((sub_key, sub_children)) = active_sub_out {
            let mut nested = None;
            let sub_list = build_menu_list(
                cx,
                &spec.key,
                sub_children,
                &format!("sub-{sub_key}-item"),
                None,
                spec.auto_close,
                spec.mouse_leave_delay,
                &spec.on_select,
                &close_from_menu,
                &spec.parts,
                &mut nested,
            );
            let sub_card = spec.parts.apply_part(
                DropdownPart::Popup,
                build_menu_card(format!("{}/submenu-{sub_key}", spec.key), sub_list, theme),
                theme,
            );

            let row_key = format!("{}/sub-row-{sub_key}", spec.key);
            let store_s = store.clone();
            let scope_s = scope.to_owned();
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
                let mut changed_sub = false;
                let mut close_root = false;
                store_s.update(&scope_s, &k_s, DropdownRtState::default, |st| {
                    st.submenu_card_hovered = inside;
                    if inside {
                        changed_sub = st.active_submenu.as_deref() != Some(sk_s.as_str());
                        st.active_submenu = Some(sk_s.clone());
                    } else {
                        changed_sub = !st.submenu_row_hovered
                            && st.active_submenu.as_deref() == Some(sk_s.as_str());
                        if changed_sub {
                            st.active_submenu = None;
                        }
                        let any_hover = st.trigger_hovered
                            || st.menu_hovered
                            || st.submenu_card_hovered;
                        close_root = !any_hover && st.opened_by_hover;
                    }
                });
                if close_root {
                    notify_open(
                        &store_s,
                        &scope_s,
                        &k_s,
                        controlled,
                        false,
                        false,
                        DropdownOpenSource::Trigger,
                        &oc_s,
                        &cl_s,
                        s,
                        tx,
                    );
                } else if !changed_sub {
                    tx.live_only();
                }
            }));
            sub_shell = if theme.motion {
                sub_shell.transition(slide_transition(Side::Right))
            } else {
                sub_shell.transition(Transition::none())
            };
            cx.push_popup(sub_shell);
        }
    }

    let trigger = spec.parts.apply_part(DropdownPart::Trigger, trigger, theme);
    let trigger = spec.parts.apply_part(DropdownPart::Root, trigger, theme);
    spec.parts.apply_root(trigger, theme)
}
