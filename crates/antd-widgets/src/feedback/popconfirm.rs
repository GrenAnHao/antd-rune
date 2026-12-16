//! Ant Design `Popconfirm` anchored confirmation popover (`12 placements`, custom `IconSource`,
//! `okType`/`okDanger`/`okLoading`, async confirmation lifecycle, `showCancel`, `disabled`,
//! `PopupTriggerController`, `MotionPrimitives::popup_transition`, `PopconfirmPart`, and
//! uncontrolled fallback state).

use std::rc::Rc;

use rune::{Align, AnimExt, Color, Curve, Easing, El, Side, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::general::{Button, ButtonType};
use crate::icons::AntIcon;
use crate::primitives::{
    IconSource, MotionPrimitives, OpenChangeFn, PartModifiers, PopupTriggerController,
    PopupTriggerMode, Slot,
};
use crate::types::{ComponentSize, Placement};

/// Semantic sub-parts of [`Popconfirm`] customizable via [`PartModifiers<PopconfirmPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PopconfirmPart {
    Root,
    Trigger,
    Card,
    Arrow,
    Icon,
    Title,
    Description,
    Footer,
    OkButton,
    CancelButton,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PopconfirmAsyncState {
    pending: bool,
    seq: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PopconfirmPlaceState {
    trigger_rect: Option<[f32; 4]>,
    placed_side: Option<Side>,
}

/// Anchored confirmation popover (`Popconfirm`) mounted into `UiCtx` popup overlay tier.
pub struct Popconfirm {
    key: String,
    open: Option<bool>,
    title: Slot,
    description: Option<Slot>,
    placement: Placement,
    arrow: bool,
    arrow_point_at_center: bool,
    auto_adjust_overflow: bool,
    boundary_key: Option<String>,
    ok_text: Option<String>,
    cancel_text: Option<String>,
    ok_type: ButtonType,
    ok_danger: bool,
    ok_loading: bool,
    async_confirm_secs: Option<f32>,
    show_cancel: bool,
    disabled: bool,
    custom_icon: Option<El>,
    icon_source: Option<IconSource>,
    trigger_mode: PopupTriggerMode,
    mouse_enter_delay: f32,
    mouse_leave_delay: f32,
    trigger: El,
    on_confirm: Option<rune::TxHandler>,
    on_cancel: Option<rune::TxHandler>,
    on_open_change: Option<OpenChangeFn>,
    parts: PartModifiers<PopconfirmPart>,
}

impl Popconfirm {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<Slot>, trigger: El) -> Self {
        Self {
            key: key.into(),
            open: Some(open),
            title: title.into(),
            description: None,
            placement: Placement::Top,
            arrow: true,
            arrow_point_at_center: false,
            auto_adjust_overflow: true,
            boundary_key: None,
            ok_text: None,
            cancel_text: None,
            ok_type: ButtonType::Primary,
            ok_danger: false,
            ok_loading: false,
            async_confirm_secs: None,
            show_cancel: true,
            disabled: false,
            custom_icon: None,
            icon_source: None,
            trigger_mode: PopupTriggerMode::Click,
            mouse_enter_delay: 0.10,
            mouse_leave_delay: 0.10,
            trigger,
            on_confirm: None,
            on_cancel: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates an uncontrolled `Popconfirm` that automatically opens on trigger click and closes
    /// on confirm, cancel, scrim click, or Escape without requiring app-owned open state.
    pub fn uncontrolled(key: impl Into<String>, title: impl Into<Slot>, trigger: El) -> Self {
        let mut p = Self::new(key, false, title, trigger);
        p.open = None;
        p
    }

    pub fn description(mut self, desc: impl Into<Slot>) -> Self { self.description = Some(desc.into()); self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn arrow(mut self, show: bool) -> Self { self.arrow = show; self }
    pub fn arrow_point_at_center(mut self, center: bool) -> Self { self.arrow_point_at_center = center; self }
    pub fn auto_adjust_overflow(mut self, adjust: bool) -> Self { self.auto_adjust_overflow = adjust; self }
    pub fn boundary_key(mut self, key: impl Into<String>) -> Self { self.boundary_key = Some(key.into()); self }
    pub fn ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = Some(text.into()); self }
    pub fn cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = Some(text.into()); self }
    pub fn ok_type(mut self, ty: ButtonType) -> Self { self.ok_type = ty; self }
    pub fn ok_danger(mut self, danger: bool) -> Self { self.ok_danger = danger; self }
    pub fn ok_loading(mut self, loading: bool) -> Self { self.ok_loading = loading; self }

    /// Enables self-contained async confirm loading (`secs` seconds) before auto-closing an
    /// uncontrolled `Popconfirm` (`popconfirm/demo/promise.tsx`).
    pub fn async_confirm(mut self, secs: f32) -> Self {
        self.async_confirm_secs = (secs.is_finite() && secs > 0.0).then_some(secs);
        self
    }

    pub fn show_cancel(mut self, show: bool) -> Self { self.show_cancel = show; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self }
    pub fn icon_source(mut self, icon: impl Into<IconSource>) -> Self { self.icon_source = Some(icon.into()); self }

    pub fn trigger_mode(mut self, mode: PopupTriggerMode) -> Self {
        self.trigger_mode = mode;
        self
    }

    pub fn mouse_enter_delay(mut self, secs: f32) -> Self {
        self.mouse_enter_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    pub fn mouse_leave_delay(mut self, secs: f32) -> Self {
        self.mouse_leave_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    /// Typed callback invoked when interaction attempts to open or close the `Popconfirm`
    /// (`popconfirm/demo/dynamic-trigger.tsx`).
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// Attaches a [`PartModifiers<PopconfirmPart>`] collection for customizing root and sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<PopconfirmPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a modifier targeting a specific [`PopconfirmPart`].
    pub fn map_part(mut self, part: PopconfirmPart, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let trigger_key = format!("{}/trigger", self.key);
        let async_key = format!("{}/async", self.key);
        let place_key = format!("{}/place", self.key);
        let controlled = self.open.is_some();

        let mut ctrl = PopupTriggerController::new(self.key.clone())
            .mode(self.trigger_mode)
            .mouse_enter_delay(self.mouse_enter_delay)
            .mouse_leave_delay(self.mouse_leave_delay)
            .disabled(self.disabled);
        if let Some(oc) = self.on_open_change.clone() {
            ctrl = ctrl.on_open_change_erased(oc);
        }

        let is_open = ctrl.is_open(cx, self.open);
        let async_st = store
            .get::<PopconfirmAsyncState>(scope, &async_key)
            .unwrap_or_default();
        let place_st = store
            .get::<PopconfirmPlaceState>(scope, &place_key)
            .unwrap_or_default();
        let eff_loading = self.ok_loading || async_st.pending;

        // Wire trigger directly on `self.trigger` when uncontrolled or `on_open_change` is provided,
        // preserving caller-owned `on_press` buttons when controlled without `on_open_change`.
        let inner_trigger = if !self.disabled && (!controlled || self.on_open_change.is_some()) {
            ctrl.attach_trigger(cx, self.trigger, is_open, controlled)
        } else {
            self.trigger
        };
        let st_trig = store.clone();
        let sc_trig = scope.to_owned();
        let pk_trig = place_key.clone();
        let trigger = self.parts.apply_part(
            PopconfirmPart::Trigger,
            el().key(trigger_key.clone())
                .w_fit()
                .h_fit()
                .on_layout_any(move |rect, tx| {
                    st_trig.update(&sc_trig, &pk_trig, PopconfirmPlaceState::default, |st| {
                        st.trigger_rect = Some(rect);
                    });
                    tx.live_only();
                })
                .child(inner_trigger),
            theme,
        );

        if is_open {
            let sel_tint = theme.primary.base.alpha(0.22);
            let close_h: Option<rune::TxHandler> = if eff_loading {
                None
            } else if controlled {
                if self.on_cancel.is_some() || self.on_open_change.is_some() {
                    let user_cancel = self.on_cancel.clone();
                    let oc = self.on_open_change.clone();
                    Some(rune::TxHandler::from_erased(move |mut s, tx| {
                        if let Some(cb) = &oc {
                            cb(s.reborrow(), false, tx);
                        }
                        if let Some(uc) = &user_cancel {
                            uc.call(s, tx);
                        }
                    }))
                } else {
                    None
                }
            } else {
                let store_cl = store.clone();
                let scope_cl = scope.to_owned();
                let ak = async_key.clone();
                let user_cancel = self.on_cancel.clone();
                let ctrl_close = ctrl.close_handler(cx, false, None);
                Some(rune::TxHandler::from_erased(move |mut s, tx| {
                    store_cl.set(&scope_cl, &ak, PopconfirmAsyncState { pending: false, seq: 0 });
                    ctrl_close.call(s.reborrow(), tx);
                    if let Some(uc) = &user_cancel {
                        uc.call(s, tx);
                    }
                }))
            };

            let confirm_h: Option<rune::TxHandler> = if eff_loading {
                None
            } else if controlled {
                self.on_confirm
            } else if let Some(delay_secs) = self.async_confirm_secs {
                let store_ok = store.clone();
                let scope_ok = scope.to_owned();
                let ak = async_key.clone();
                let user_ok = self.on_confirm;
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    store_ok.update(&scope_ok, &ak, PopconfirmAsyncState::default, |st| {
                        st.pending = true;
                        st.seq = st.seq.wrapping_add(1);
                    });
                    tx.animated();
                    if let Some(uo) = &user_ok {
                        uo.call(s, tx);
                    }
                    let _ = delay_secs;
                }))
            } else {
                let user_ok = self.on_confirm;
                let ctrl_close = ctrl.close_handler(cx, false, None);
                Some(rune::TxHandler::from_erased(move |mut s, tx| {
                    ctrl_close.call(s.reborrow(), tx);
                    if let Some(uo) = &user_ok {
                        uo.call(s, tx);
                    }
                }))
            };

            if let Some(ch) = close_h.clone()
                && self.trigger_mode != PopupTriggerMode::Hover
            {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

            let ok_label = self
                .ok_text
                .unwrap_or_else(|| locale.popconfirm.ok_text.clone());
            let cancel_label = self
                .cancel_text
                .unwrap_or_else(|| locale.popconfirm.cancel_text.clone());

            let mut ok_b = Button::new(ok_label)
                .key(format!("{}/yes", self.key))
                .button_type(self.ok_type)
                .danger(self.ok_danger)
                .loading(eff_loading)
                .size(ComponentSize::Small);
            if let Some(oh) = confirm_h {
                ok_b = ok_b.on_press_handler(oh);
            }
            let ok_el = self
                .parts
                .apply_part(PopconfirmPart::OkButton, ok_b.build(cx), theme);

            let mut footer = row().w_full().justify_end().gap(8.0);
            if self.show_cancel {
                let mut cancel_b = Button::new(cancel_label)
                    .key(format!("{}/no", self.key))
                    .disabled(eff_loading)
                    .size(ComponentSize::Small);
                if let Some(ch) = close_h.clone() {
                    cancel_b = cancel_b.on_press_handler(ch);
                }
                let cancel_el = self
                    .parts
                    .apply_part(PopconfirmPart::CancelButton, cancel_b.build(cx), theme);
                footer = footer.child(cancel_el);
            }
            footer = self
                .parts
                .apply_part(PopconfirmPart::Footer, footer.child(ok_el), theme);

            let a11y_title = self
                .title
                .search_text()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&locale.common.confirm)
                .to_owned();
            let has_desc = self.description.is_some();
            // Definite width prevents Taffy intrinsic-height wrap underestimation.
            let card_w = 260.0;
            let text_w = card_w - 24.0 - 16.0 - 8.0 - 2.0;

            let title_el = match self.title {
                Slot::Text(s) => text(s)
                    .w_full()
                    .font(if has_desc { theme.font_strong() } else { theme.font_base() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
                Slot::Custom { render, .. } => render(cx),
            };
            let mut msg_col = col()
                .w(text_w)
                .selection_group(true)
                .gap(4.0)
                .child(self.parts.apply_part(PopconfirmPart::Title, title_el, theme));

            if let Some(desc_slot) = self.description {
                let desc_el = match desc_slot {
                    Slot::Text(desc) => text(desc)
                        .w_full()
                        .font(theme.font_base())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                    Slot::Custom { render, .. } => render(cx),
                };
                msg_col = msg_col.child(self.parts.apply_part(
                    PopconfirmPart::Description,
                    desc_el,
                    theme,
                ));
            }

            let icon_el = if let Some(src) = self.icon_source {
                src.render(cx, 14.0, theme.warning.base)
            } else if let Some(custom) = self.custom_icon {
                custom
            } else {
                AntIcon::new(&crate::icons::EXCLAMATION_CIRCLE_FILLED)
                    .size(14.0)
                    .color(theme.warning.base)
                    .build(cx)
            };
            let icon_wrap = self.parts.apply_part(
                PopconfirmPart::Icon,
                el().w(16.0).pt(4.0).child(icon_el),
                theme,
            );

            let (side, align) = self.placement.to_side_align();
            let arrow_side = if self.auto_adjust_overflow {
                if let Some(ps) = place_st.placed_side {
                    ps
                } else if let Some(tr) = place_st.trigger_rect {
                    match side {
                        Side::Top if tr[1] < 115.0 => Side::Bottom,
                        Side::Left if tr[0] < card_w + 16.0 => Side::Right,
                        _ => side,
                    }
                } else {
                    side
                }
            } else {
                side
            };
            let mut card = col()
                .key(format!("{}/card", self.key))
                .role("dialog")
                .label(a11y_title)
                .w(card_w)
                .h_fit()
                .padding(12.0)
                .gap(10.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .focus_return(trigger_key.clone());

            if self.arrow {
                let arrow_align = if self.arrow_point_at_center {
                    Align::Center
                } else {
                    align
                };
                let arrow = popup_arrow_aligned(
                    arrow_side,
                    arrow_align,
                    theme.color_bg_elevated,
                    theme.dark.then_some(theme.color_border_secondary),
                );
                card = card.child(self.parts.apply_part(PopconfirmPart::Arrow, arrow, theme));
            }
            if self.auto_adjust_overflow && self.arrow {
                let st_card = store.clone();
                let sc_card = scope.to_owned();
                let pk_card = place_key;
                card = card.on_layout_any(move |rect, tx| {
                    let mut changed = false;
                    st_card.update(&sc_card, &pk_card, PopconfirmPlaceState::default, |st| {
                        if let Some(tr) = st.trigger_rect {
                            let resolved = match side {
                                Side::Top | Side::Bottom => {
                                    if rect[1] >= tr[3] - 4.0 {
                                        Side::Bottom
                                    } else if rect[3] <= tr[1] + 4.0 {
                                        Side::Top
                                    } else {
                                        side
                                    }
                                }
                                Side::Left | Side::Right => {
                                    if rect[0] >= tr[2] - 4.0 {
                                        Side::Right
                                    } else if rect[2] <= tr[0] + 4.0 {
                                        Side::Left
                                    } else {
                                        side
                                    }
                                }
                            };
                            if st.placed_side != Some(resolved) {
                                st.placed_side = Some(resolved);
                                changed = true;
                            }
                        }
                    });
                    if !changed {
                        tx.live_only();
                    }
                });
            }
            card = card
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .items_start()
                        .child(icon_wrap)
                        .child(msg_col),
                )
                .child(footer);

            if !controlled && self.async_confirm_secs.is_some() {
                let token = if async_st.pending {
                    async_st.seq.max(1)
                } else {
                    0
                };
                let store_done = store.clone();
                let scope_done = scope.to_owned();
                let ak_done = async_key.clone();
                let key_done = self.key.clone();
                let delay_secs = self.async_confirm_secs.unwrap_or(0.5);
                // Single-shot completion sentinel drives async confirm to 0-FPS idle once done.
                let mut timer = el()
                    .key(format!("{}/async-timer", self.key))
                    .pin(Some(0.0), Some(0.0), None, None)
                    .w(0.0)
                    .h(0.0)
                    .inert()
                    .transition(Transition::none())
                    .animated_changes()
                    .opacity(if async_st.pending { 1.0 } else { 0.0 });
                if async_st.pending {
                    timer = timer
                        .opacity_motion(Curve::tween(delay_secs, Easing::LINEAR).completion(token))
                        .on_anim_complete_handler(move |_, tok, finished, tx| {
                            if tok == token && finished {
                                store_done.set(
                                    &scope_done,
                                    &ak_done,
                                    PopconfirmAsyncState {
                                        pending: false,
                                        seq: token,
                                    },
                                );
                                store_done.update(
                                    &scope_done,
                                    &key_done,
                                    crate::primitives::PopupTriggerState::default,
                                    |st| {
                                        st.open = false;
                                        st.opened_by_hover = false;
                                    },
                                );
                                tx.animated();
                            }
                        });
                }
                card = card.child(timer);
            }

            if self.trigger_mode != PopupTriggerMode::Hover {
                card = if self.auto_adjust_overflow {
                    card.anchored_fit(trigger_key.clone(), side, align, 10.0)
                } else {
                    card.anchored(trigger_key.clone(), side, align, 10.0)
                };
                if let Some(bk) = &self.boundary_key {
                    card = card.anchored_in(bk.clone());
                }
            }
            card = MotionPrimitives::popup_transition(card, self.placement, theme);
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = close_h {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow);
            card = self.parts.apply_part(PopconfirmPart::Card, card, theme);

            if self.trigger_mode == PopupTriggerMode::Hover {
                let mut bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    format!("{}/bridge", self.key),
                    trigger_key,
                    side,
                    align,
                    10.0,
                    controlled,
                    card,
                );
                if let Some(bk) = &self.boundary_key {
                    bridged = bridged.anchored_in(bk.clone());
                }
                cx.push_popup(bridged);
            } else {
                cx.push_popup(card);
            }
        }

        let root = self.parts.apply_part(PopconfirmPart::Root, trigger, theme);
        self.parts.apply_root(root, theme)
    }
}

/// Official Ant Design 8×8 rotated 45° diamond popup arrow aligned to all 12 placements.
pub(crate) fn popup_arrow_aligned(side: Side, align: Align, fill: Color, border: Option<Color>) -> El {
    let mut diamond = el()
        .w(8.0)
        .h(8.0)
        .radius(1.5)
        .fill(fill)
        .rotate(std::f32::consts::FRAC_PI_4);
    if let Some(bc) = border {
        let sides = match side {
            Side::Top => [0.0, 1.0, 1.0, 0.0],
            Side::Bottom => [1.0, 0.0, 0.0, 1.0],
            Side::Left => [1.0, 1.0, 0.0, 0.0],
            Side::Right => [0.0, 0.0, 1.0, 1.0],
        };
        diamond = diamond.border_sides(sides, bc);
    }
    match side {
        Side::Top | Side::Bottom => {
            let (top_p, bot_p) = if side == Side::Top { (None, Some(-4.0)) } else { (Some(-4.0), None) };
            let wrap = row().pin(Some(0.0), top_p, Some(0.0), bot_p).h(8.0).center_y();
            match align {
                Align::Start => wrap.pl(14.0).child(diamond),
                Align::End => wrap.justify_end().pr(14.0).child(diamond),
                _ => wrap.justify_center().child(diamond),
            }
        }
        Side::Left | Side::Right => {
            let (left_p, right_p) = if side == Side::Left { (None, Some(-4.0)) } else { (Some(-4.0), None) };
            let wrap = col().pin(left_p, Some(0.0), right_p, Some(0.0)).w(8.0).items_center();
            match align {
                Align::Start => wrap.pt(10.0).child(diamond),
                Align::End => wrap.justify_end().pb(10.0).child(diamond),
                _ => wrap.justify_center().child(diamond),
            }
        }
    }
}
