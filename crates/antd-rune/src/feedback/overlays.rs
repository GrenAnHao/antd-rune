//! Ant Design `Modal`, `Drawer`, and `Popconfirm` (`Feedback` overlays).

use rune::{Color, Cursor, Edge, El, ScrollSpec, Transition, Tx, col, el, row, text};

use crate::general::Button;
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement};

// ─────────────────────────────────────────────────────────────────────────────
// Modal
// ─────────────────────────────────────────────────────────────────────────────

/// Centered `Modal` dialog with mask, close button, Escape & focus-return support.
pub struct Modal {
    key: String,
    open: bool,
    title: String,
    width: f32,
    ok_text: String,
    cancel_text: String,
    ok_danger: bool,
    confirm_loading: bool,
    mask_closable: bool,
    focus_return_key: Option<String>,
    content: El,
    footer: Option<El>,
    on_ok: Option<rune::TxHandler>,
    on_cancel: Option<rune::TxHandler>,
}

impl Modal {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            open,
            title: title.into(),
            width: 520.0,
            ok_text: "OK".into(),
            cancel_text: "Cancel".into(),
            ok_danger: false,
            confirm_loading: false,
            mask_closable: true,
            focus_return_key: None,
            content,
            footer: None,
            on_ok: None,
            on_cancel: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self { self.width = width.max(280.0); self }
    pub fn ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = text.into(); self }
    pub fn cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = text.into(); self }
    pub fn ok_danger(mut self, danger: bool) -> Self { self.ok_danger = danger; self }
    pub fn confirm_loading(mut self, loading: bool) -> Self { self.confirm_loading = loading; self }
    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return_key = Some(trigger_key.into());
        self
    }
    pub fn footer(mut self, footer: El) -> Self { self.footer = Some(footer); self }

    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) {
        if !self.open {
            return;
        }
        let close_h = self.on_cancel.clone();
        let sel_tint = theme.primary.base.alpha(0.22);
        let dialog_motion = if theme.motion {
            Transition::scale(0.95).combined(Transition::opacity())
        } else {
            Transition::none()
        };
        let mask_motion = if theme.motion { Transition::opacity() } else { Transition::none() };

        let mut close_x = el()
            .key(format!("{}/close", self.key))
            .role("button")
            .label("Close modal")
            .w(24.0)
            .h(24.0)
            .center()
            .radius(theme.border_radius_sm)
            .hover_group_pointer()
            .hover_fill(theme.color_bg_text_hover)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(
                AntIcon::new(&crate::icons::CLOSE)
                    .size(14.0)
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
                    .build(theme),
            );
        if let Some(ch) = close_h.clone() {
            close_x = close_x.on_press(ch);
        }

        let header = row()
            .w_full()
            .justify_between()
            .center_y()
            .pb(8.0)
            .child(
                text(self.title)
                    .key(format!("{}/title", self.key))
                    .role("heading")
                    .level(2)
                    .font(theme.font_lg_strong())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(close_x);

        let footer_el = self.footer.unwrap_or_else(|| {
            let mut cancel_btn = Button::new(self.cancel_text).key(format!("{}/cancel", self.key));
            if let Some(ch) = close_h.clone() {
                cancel_btn = cancel_btn.on_press_handler(ch);
            }
            let mut ok_btn = Button::new(self.ok_text)
                .key(format!("{}/ok", self.key))
                .primary()
                .danger(self.ok_danger)
                .loading(self.confirm_loading)
                .default_button(true);
            if let Some(oh) = self.on_ok {
                ok_btn = ok_btn.on_press_handler(oh);
            }
            row()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .justify_end()
                .child(cancel_btn.build(theme))
                .child(ok_btn.build(theme))
        });

        let modal_w = self.width.min((theme.viewport_width - 32.0).max(260.0));
        let mut dialog = col()
            .key(self.key.clone())
            .role("dialog")
            .labelled_by(format!("{}/title", self.key))
            .w(modal_w)
            .max_w(modal_w)
            .px(24.0)
            .py(20.0)
            .gap(4.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_elevated)
            .transition(dialog_motion)
            .child(header)
            .child(col().w_full().selection_group(true).child(self.content))
            .child(footer_el);
        if theme.dark {
            dialog = dialog.border(1.0, theme.color_border_secondary);
        }
        dialog = theme.apply_shadow(dialog, &theme.box_shadow);

        if let Some(ret) = self.focus_return_key {
            dialog = dialog.focus_return(ret);
        }
        if let Some(ch) = close_h {
            dialog = dialog
                .modal_handler(self.mask_closable, ch.clone())
                .on_escape_handler(ch);
        } else {
            dialog = dialog.modal_trap();
        }

        let mut backdrop = el()
            .key(format!("{}/mask", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(theme.color_bg_mask)
            .transition(mask_motion);
        if self.mask_closable {
            if let Some(ch) = self.on_cancel {
                backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }
        }
        layer.push_modal(backdrop.child(dialog));
    }
}

/// Helper that wires typed `modal_tx` & `on_escape` directly when the caller holds `S`.
pub fn modal_with_typed_dismiss<S: 'static>(
    key: impl Into<String>,
    open: bool,
    title: impl Into<String>,
    content: El,
    focus_return: impl Into<String>,
    on_cancel: fn(&mut S, &mut Tx),
    on_ok: fn(&mut S, &mut Tx),
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) {
    if !open {
        return;
    }
    let key = key.into();
    let sel_tint = theme.primary.base.alpha(0.22);
    let dialog_motion = if theme.motion {
        Transition::scale(0.95).combined(Transition::opacity())
    } else {
        Transition::none()
    };
    let mask_motion = if theme.motion { Transition::opacity() } else { Transition::none() };

    let close_x = el()
        .key(format!("{key}/close"))
        .role("button")
        .label("Close modal")
        .w(24.0)
        .h(24.0)
        .center()
        .radius(theme.border_radius_sm)
        .hover_group_pointer()
        .hover_fill(theme.color_bg_text_hover)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(on_cancel)
        .child(
            AntIcon::new(&crate::icons::CLOSE)
                .size(14.0)
                .color(theme.color_text_tertiary)
                .group_color(theme.color_text)
                .build(theme),
        );

    let modal_w = 520.0_f32.min((theme.viewport_width - 32.0).max(260.0));
    let mut dialog = col()
        .key(key.clone())
        .role("dialog")
        .labelled_by(format!("{key}/title"))
        .w(modal_w)
        .px(24.0)
        .py(20.0)
        .gap(4.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .transition(dialog_motion)
        .modal_tx(true, on_cancel)
        .on_escape(on_cancel)
        .focus_return(focus_return)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .pb(8.0)
                .child(
                    text(title)
                        .key(format!("{key}/title"))
                        .role("heading")
                        .level(2)
                        .font(theme.font_lg_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(close_x),
        )
        .child(col().w_full().selection_group(true).child(content))
        .child(
            row()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .justify_end()
                .child(Button::new("Cancel").key(format!("{key}/cancel")).on_press_tx(on_cancel).build(theme))
                .child(
                    Button::new("OK")
                        .key(format!("{key}/ok"))
                        .primary()
                        .default_button(true)
                        .on_press_tx(on_ok)
                        .build(theme),
                ),
        );
    if theme.dark {
        dialog = dialog.border(1.0, theme.color_border_secondary);
    }
    dialog = theme.apply_shadow(dialog, &theme.box_shadow);

    layer.push_modal(
        el().key(format!("{key}/mask"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(theme.color_bg_mask)
            .transition(mask_motion)
            .child(dialog),
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Drawer
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerPlacement {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}

/// Edge-docked `Drawer` panel mounted into `OverlayLayer::modals`.
pub struct Drawer {
    key: String,
    open: bool,
    title: String,
    placement: DrawerPlacement,
    size: f32,
    body_padding: f32,
    extra: Option<El>,
    footer: Option<El>,
    focus_return_key: Option<String>,
    content: El,
    on_close: Option<rune::TxHandler>,
}

impl Drawer {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            open,
            title: title.into(),
            placement: DrawerPlacement::Right,
            size: 378.0,
            body_padding: 24.0,
            extra: None,
            footer: None,
            focus_return_key: None,
            content,
            on_close: None,
        }
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self { self.placement = placement; self }
    pub fn size(mut self, px: f32) -> Self { self.size = px.max(240.0); self }
    pub fn body_padding(mut self, px: f32) -> Self { self.body_padding = px.max(0.0); self }
    pub fn extra(mut self, extra: El) -> Self { self.extra = Some(extra); self }
    pub fn footer(mut self, footer: El) -> Self { self.footer = Some(footer); self }
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return_key = Some(trigger_key.into());
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) {
        if !self.open {
            return;
        }
        let sel_tint = theme.primary.base.alpha(0.22);
        let mask_motion = if theme.motion { Transition::opacity() } else { Transition::none() };
        let slide_edge = match self.placement {
            DrawerPlacement::Right => Edge::Trailing,
            DrawerPlacement::Left => Edge::Leading,
            DrawerPlacement::Top => Edge::Top,
            DrawerPlacement::Bottom => Edge::Bottom,
        };
        let panel_motion = if theme.motion {
            Transition::move_edge(slide_edge).fade_last(0.05)
        } else {
            Transition::none()
        };

        let mut close_btn = el()
            .key(format!("{}/close", self.key))
            .role("button")
            .label("Close drawer")
            .w(24.0)
            .h(24.0)
            .center()
            .radius(theme.border_radius_sm)
            .hover_group_pointer()
            .hover_fill(theme.color_bg_text_hover)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(
                AntIcon::new(&crate::icons::CLOSE)
                    .size(14.0)
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
                    .build(theme),
            );
        if let Some(ch) = self.on_close.clone() {
            close_btn = close_btn.on_press(ch);
        }

        let header = row()
            .w_full()
            .px(24.0)
            .py(16.0)
            .gap(8.0)
            .center_y()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
            .child(close_btn)
            .child(
                text(self.title)
                    .key(format!("{}/title", self.key))
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_lg_strong())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .children(self.extra);

        let body = col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(self.body_padding)
            .selection_group(true)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(self.content);

        let mut panel = col()
            .key(self.key.clone())
            .role("dialog")
            .labelled_by(format!("{}/title", self.key))
            .fill(theme.color_bg_elevated)
            .transition(panel_motion)
            .child(header)
            .child(body);
        if let Some(ftr) = self.footer {
            panel = panel.child(
                el().w_full()
                    .px(16.0)
                    .py(10.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
                    .child(ftr),
            );
        }
        if theme.dark {
            let sides = match self.placement {
                DrawerPlacement::Right => [0.0, 0.0, 0.0, 1.0],
                DrawerPlacement::Left => [0.0, 1.0, 0.0, 0.0],
                DrawerPlacement::Top => [0.0, 0.0, 1.0, 0.0],
                DrawerPlacement::Bottom => [1.0, 0.0, 0.0, 0.0],
            };
            panel = panel.border_sides(sides, theme.color_border_secondary);
        }
        panel = theme.apply_shadow(panel, &theme.box_shadow);

        let horiz_w = self.size.min((theme.viewport_width - 24.0).max(240.0));
        panel = match self.placement {
            DrawerPlacement::Right => panel.w(horiz_w).h_full().pin(None, Some(0.0), Some(0.0), Some(0.0)),
            DrawerPlacement::Left => panel.w(horiz_w).h_full().pin(Some(0.0), Some(0.0), None, Some(0.0)),
            DrawerPlacement::Top => panel.w_full().h(self.size).pin(Some(0.0), Some(0.0), Some(0.0), None),
            DrawerPlacement::Bottom => panel.w_full().h(self.size).pin(Some(0.0), None, Some(0.0), Some(0.0)),
        };

        if let Some(ret) = self.focus_return_key {
            panel = panel.focus_return(ret);
        }
        if let Some(ch) = self.on_close.clone() {
            panel = panel.modal_handler(true, ch.clone()).on_escape_handler(ch);
        } else {
            panel = panel.modal_trap();
        }

        let mut backdrop = el()
            .key(format!("{}/mask", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.color_bg_mask)
            .transition(mask_motion);
        if let Some(ch) = self.on_close {
            backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
        }
        layer.push_modal(backdrop.child(panel));
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Popconfirm
// ─────────────────────────────────────────────────────────────────────────────

/// Anchored confirmation popover (`Popconfirm`) mounted into `OverlayLayer::popups`.
pub struct Popconfirm {
    key: String,
    open: bool,
    title: String,
    description: Option<String>,
    placement: Placement,
    ok_text: String,
    cancel_text: String,
    trigger: El,
    on_confirm: Option<rune::TxHandler>,
    on_cancel: Option<rune::TxHandler>,
}

impl Popconfirm {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            open,
            title: title.into(),
            description: None,
            placement: Placement::Top,
            ok_text: "Yes".into(),
            cancel_text: "No".into(),
            trigger,
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self { self.description = Some(desc.into()); self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = text.into(); self }
    pub fn cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = text.into(); self }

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
        let trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);

        if self.open {
            let sel_tint = theme.primary.base.alpha(0.22);
            let card_motion = if theme.motion {
                Transition::scale(0.95).combined(Transition::opacity())
            } else {
                Transition::none()
            };
            if let Some(ch) = self.on_cancel.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }
            let mut cancel_b = Button::new(self.cancel_text)
                .key(format!("{}/no", self.key))
                .size(ComponentSize::Small);
            if let Some(ch) = self.on_cancel.clone() {
                cancel_b = cancel_b.on_press_handler(ch);
            }
            let mut ok_b = Button::new(self.ok_text)
                .key(format!("{}/yes", self.key))
                .primary()
                .size(ComponentSize::Small);
            if let Some(oh) = self.on_confirm {
                ok_b = ok_b.on_press_handler(oh);
            }

            let a11y_title = if self.title.trim().is_empty() {
                "Confirm".to_owned()
            } else {
                self.title.clone()
            };
            let has_desc = self.description.is_some();
            // Definite width prevents Taffy intrinsic-height wrap underestimation (keeps footer buttons strictly inside card).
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

            let (side, align) = self.placement.to_side_align();
            let arrow = popup_arrow(
                side,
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
                .anchored(trigger_key, side, align, 10.0)
                .child(arrow)
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .items_start()
                        .child(
                            el().w(16.0)
                                .pt(4.0)
                                .child(
                                    AntIcon::new(&crate::icons::EXCLAMATION_CIRCLE_FILLED)
                                        .size(14.0)
                                        .color(theme.warning.base)
                                        .build(theme),
                                ),
                        )
                        .child(msg_col),
                )
                .child(
                    row()
                        .w_full()
                        .justify_end()
                        .gap(8.0)
                        .child(cancel_b.build(theme))
                        .child(ok_b.build(theme)),
                );
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = self.on_cancel {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow);
            layer.push_popup(card);
        }
        trigger
    }
}

/// Official Ant Design 8×8 rotated 45° diamond popup arrow anchored to the trigger-facing edge.
pub(crate) fn popup_arrow(side: rune::Side, fill: Color, border: Option<Color>) -> El {
    let mut diamond = el()
        .w(8.0)
        .h(8.0)
        .radius(1.5)
        .fill(fill)
        .rotate(std::f32::consts::FRAC_PI_4);
    if let Some(bc) = border {
        // Only paint the two outward-facing edges of the rotated 45° diamond (no seam inside the card).
        let sides = match side {
            rune::Side::Top => [0.0, 1.0, 1.0, 0.0],
            rune::Side::Bottom => [1.0, 0.0, 0.0, 1.0],
            rune::Side::Left => [1.0, 1.0, 0.0, 0.0],
            rune::Side::Right => [0.0, 0.0, 1.0, 1.0],
        };
        diamond = diamond.border_sides(sides, bc);
    }
    match side {
        rune::Side::Top => el()
            .pin(Some(0.0), None, Some(0.0), Some(-4.0))
            .h(8.0)
            .center()
            .child(diamond),
        rune::Side::Bottom => el()
            .pin(Some(0.0), Some(-4.0), Some(0.0), None)
            .h(8.0)
            .center()
            .child(diamond),
        rune::Side::Left => el()
            .pin(None, Some(0.0), Some(-4.0), Some(0.0))
            .w(8.0)
            .center()
            .child(diamond),
        rune::Side::Right => el()
            .pin(Some(-4.0), Some(0.0), None, Some(0.0))
            .w(8.0)
            .center()
            .child(diamond),
    }
}
