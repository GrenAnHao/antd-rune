//! Ant Design `Popconfirm` anchored confirmation popover (`12 placements`, custom `icon`,
//! `okType`/`okDanger`/`okLoading`, `showCancel`, `disabled`, `.anchored_fit`, `.focus_return`,
//! and uncontrolled fallback state).

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Align, Color, El, Side, Transition, Tx, col, el, row, text};

use crate::general::{Button, ButtonType};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement};

thread_local! {
    static POPCONFIRM_OPEN: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Popconfirm` open-state caches (useful for isolated tests).
pub fn clear_popconfirm_cache() {
    POPCONFIRM_OPEN.with(|m| m.borrow_mut().clear());
}

/// Anchored confirmation popover (`Popconfirm`) mounted into `OverlayLayer::popups`.
pub struct Popconfirm {
    key: String,
    open: Option<bool>,
    title: String,
    description: Option<String>,
    placement: Placement,
    ok_text: String,
    cancel_text: String,
    ok_type: ButtonType,
    ok_danger: bool,
    ok_loading: bool,
    show_cancel: bool,
    disabled: bool,
    custom_icon: Option<El>,
    trigger: El,
    on_confirm: Option<rune::TxHandler>,
    on_cancel: Option<rune::TxHandler>,
}

impl Popconfirm {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            open: Some(open),
            title: title.into(),
            description: None,
            placement: Placement::Top,
            ok_text: "Yes".into(),
            cancel_text: "No".into(),
            ok_type: ButtonType::Primary,
            ok_danger: false,
            ok_loading: false,
            show_cancel: true,
            disabled: false,
            custom_icon: None,
            trigger,
            on_confirm: None,
            on_cancel: None,
        }
    }

    /// Creates an uncontrolled `Popconfirm` that automatically opens on trigger click and closes
    /// on confirm, cancel, scrim click, or Escape without requiring app-owned open state.
    pub fn uncontrolled(key: impl Into<String>, title: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            open: None,
            title: title.into(),
            description: None,
            placement: Placement::Top,
            ok_text: "Yes".into(),
            cancel_text: "No".into(),
            ok_type: ButtonType::Primary,
            ok_danger: false,
            ok_loading: false,
            show_cancel: true,
            disabled: false,
            custom_icon: None,
            trigger,
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self { self.description = Some(desc.into()); self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = text.into(); self }
    pub fn cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = text.into(); self }
    pub fn ok_type(mut self, ty: ButtonType) -> Self { self.ok_type = ty; self }
    pub fn ok_danger(mut self, danger: bool) -> Self { self.ok_danger = danger; self }
    pub fn ok_loading(mut self, loading: bool) -> Self { self.ok_loading = loading; self }
    pub fn show_cancel(mut self, show: bool) -> Self { self.show_cancel = show; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self }

    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        let controlled = self.open.is_some();
        let is_open = if self.disabled {
            false
        } else {
            self.open.unwrap_or_else(|| {
                POPCONFIRM_OPEN.with(|m| m.borrow().get(&self.key).copied().unwrap_or(false))
            })
        };

        let inner_trigger = if !controlled && !self.disabled {
            let k_trig = self.key.clone();
            self.trigger
                .chain_on_press(rune::TxHandler::any(move |_| {
                    POPCONFIRM_OPEN.with(|m| {
                        let mut map = m.borrow_mut();
                        let next = !map.get(&k_trig).copied().unwrap_or(false);
                        map.insert(k_trig.clone(), next);
                    });
                }))
        } else {
            self.trigger
        };
        let trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(inner_trigger);

        if is_open {
            let sel_tint = theme.primary.base.alpha(0.22);
            let card_motion = if theme.motion {
                Transition::scale(0.95).combined(Transition::opacity())
            } else {
                Transition::none()
            };

            let close_h: Option<rune::TxHandler> = if controlled {
                self.on_cancel.clone()
            } else {
                let k_cl = self.key.clone();
                let user_cancel = self.on_cancel.clone();
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    POPCONFIRM_OPEN.with(|m| {
                        m.borrow_mut().insert(k_cl.clone(), false);
                    });
                    if let Some(uc) = &user_cancel {
                        uc.call(s, tx);
                    }
                }))
            };

            let confirm_h: Option<rune::TxHandler> = if controlled {
                self.on_confirm
            } else {
                let k_ok = self.key.clone();
                let user_ok = self.on_confirm;
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    POPCONFIRM_OPEN.with(|m| {
                        m.borrow_mut().insert(k_ok.clone(), false);
                    });
                    if let Some(uo) = &user_ok {
                        uo.call(s, tx);
                    }
                }))
            };

            if let Some(ch) = close_h.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

            let mut ok_b = Button::new(self.ok_text)
                .key(format!("{}/yes", self.key))
                .button_type(self.ok_type)
                .danger(self.ok_danger)
                .loading(self.ok_loading)
                .size(ComponentSize::Small);
            if let Some(oh) = confirm_h {
                ok_b = ok_b.on_press_handler(oh);
            }

            let mut footer = row().w_full().justify_end().gap(8.0);
            if self.show_cancel {
                let mut cancel_b = Button::new(self.cancel_text)
                    .key(format!("{}/no", self.key))
                    .size(ComponentSize::Small);
                if let Some(ch) = close_h.clone() {
                    cancel_b = cancel_b.on_press_handler(ch);
                }
                footer = footer.child(cancel_b.build(theme));
            }
            footer = footer.child(ok_b.build(theme));

            let a11y_title = if self.title.trim().is_empty() {
                "Confirm".to_owned()
            } else {
                self.title.clone()
            };
            let has_desc = self.description.is_some();
            // Definite width prevents Taffy intrinsic-height wrap underestimation.
            let card_w = 260.0;
            let text_w = card_w - 24.0 - 16.0 - 8.0 - 2.0;
            let mut msg_col = col().w(text_w).selection_group(true).gap(4.0).child(
                text(self.title)
                    .w_full()
                    .font(if has_desc { theme.font_strong() } else { theme.font_base() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
            if let Some(desc) = self.description {
                msg_col = msg_col.child(
                    text(desc)
                        .w_full()
                        .font(theme.font_base())
                        .color(theme.color_text_secondary)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                );
            }

            let icon_el = self.custom_icon.unwrap_or_else(|| {
                AntIcon::new(&crate::icons::EXCLAMATION_CIRCLE_FILLED)
                    .size(14.0)
                    .color(theme.warning.base)
                    .build(theme)
            });

            let (side, align) = self.placement.to_side_align();
            let arrow = popup_arrow_aligned(
                side,
                align,
                theme.color_bg_elevated,
                theme.dark.then_some(theme.color_border_secondary),
            );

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
                .transition(card_motion)
                .anchored_fit(trigger_key.clone(), side, align, 10.0)
                .focus_return(trigger_key)
                .child(arrow)
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .items_start()
                        .child(el().w(16.0).pt(4.0).child(icon_el))
                        .child(msg_col),
                )
                .child(footer);
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = close_h {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow);
            layer.push_popup(card);
        }
        trigger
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
