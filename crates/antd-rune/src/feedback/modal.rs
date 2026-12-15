//! Ant Design `Modal` dialog (`basic`, `confirm`, `info/success/warning/error`, `centered`,
//! `top`, `loading` skeleton, custom `footer`, `mask`/`maskClosable`, `keyboard`, `focus_return`).

use rune::{Cursor, El, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::feedback::skeleton::Skeleton;
use crate::general::{Button, ButtonType};
use crate::icons::AntIcon;

/// Semantic preset for Ant Design `Modal.confirm` / `Modal.info` / `Modal.success` / `Modal.warning` / `Modal.error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModalConfirmKind {
    Confirm,
    Info,
    Success,
    Warning,
    Error,
}

/// Modal dialog with mask, close button, centered/top positioning, confirm presets, skeleton loading,
/// Escape & focus-return support.
pub struct Modal {
    key: String,
    open: bool,
    title: String,
    width: f32,
    centered: bool,
    top: f32,
    closable: bool,
    keyboard: bool,
    mask: bool,
    mask_closable: bool,
    loading: bool,
    ok_text: Option<String>,
    cancel_text: Option<String>,
    close_aria_label: Option<String>,
    ok_type: ButtonType,
    ok_danger: bool,
    ok_disabled: bool,
    cancel_disabled: bool,
    confirm_loading: bool,
    hide_footer: bool,
    confirm_kind: Option<ModalConfirmKind>,
    custom_icon: Option<El>,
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
            centered: false,
            top: 100.0,
            closable: true,
            keyboard: true,
            mask: true,
            mask_closable: true,
            loading: false,
            ok_text: None,
            cancel_text: None,
            close_aria_label: None,
            ok_type: ButtonType::Primary,
            ok_danger: false,
            ok_disabled: false,
            cancel_disabled: false,
            confirm_loading: false,
            hide_footer: false,
            confirm_kind: None,
            custom_icon: None,
            focus_return_key: None,
            content,
            footer: None,
            on_ok: None,
            on_cancel: None,
        }
    }

    /// Official Ant Design `Modal.confirm` preset (`416px` width, warning icon, Cancel + OK).
    pub fn confirm(key: impl Into<String>, open: bool, title: impl Into<String>, content: El) -> Self {
        Self::new(key, open, title, content)
            .width(416.0)
            .closable(false)
            .mask_closable(false)
            .confirm_kind(ModalConfirmKind::Confirm)
    }

    /// Official Ant Design `Modal.info` / `success` / `warning` / `error` preset (`416px` width, single OK).
    pub fn method(
        kind: ModalConfirmKind,
        key: impl Into<String>,
        open: bool,
        title: impl Into<String>,
        content: El,
    ) -> Self {
        Self::new(key, open, title, content)
            .width(416.0)
            .closable(false)
            .mask_closable(false)
            .confirm_kind(kind)
    }

    pub fn width(mut self, width: f32) -> Self { self.width = width.max(280.0); self }
    pub fn centered(mut self, centered: bool) -> Self { self.centered = centered; self }
    pub fn top(mut self, top_px: f32) -> Self { self.top = top_px.max(0.0); self.centered = false; self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn keyboard(mut self, keyboard: bool) -> Self { self.keyboard = keyboard; self }
    pub fn mask(mut self, mask: bool) -> Self { self.mask = mask; self }
    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn ok_text(mut self, text: impl Into<String>) -> Self { self.ok_text = Some(text.into()); self }
    pub fn cancel_text(mut self, text: impl Into<String>) -> Self { self.cancel_text = Some(text.into()); self }
    pub fn close_aria_label(mut self, label: impl Into<String>) -> Self { self.close_aria_label = Some(label.into()); self }
    pub fn ok_type(mut self, ty: ButtonType) -> Self { self.ok_type = ty; self }
    pub fn ok_danger(mut self, danger: bool) -> Self { self.ok_danger = danger; self }
    pub fn ok_disabled(mut self, disabled: bool) -> Self { self.ok_disabled = disabled; self }
    pub fn cancel_disabled(mut self, disabled: bool) -> Self { self.cancel_disabled = disabled; self }
    pub fn confirm_loading(mut self, loading: bool) -> Self { self.confirm_loading = loading; self }
    pub fn no_footer(mut self) -> Self { self.hide_footer = true; self }
    pub fn hide_footer(mut self, hide: bool) -> Self { self.hide_footer = hide; self }
    pub fn confirm_kind(mut self, kind: ModalConfirmKind) -> Self { self.confirm_kind = Some(kind); self }
    pub fn icon(mut self, icon: El) -> Self { self.custom_icon = Some(icon); self }
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return_key = Some(trigger_key.into());
        self
    }
    pub fn footer(mut self, footer: El) -> Self { self.footer = Some(footer); self.hide_footer = false; self }

    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        if !self.open {
            return el();
        }
        let theme = cx.theme();
        let locale = cx.locale();
        let show_cancel_in_default_footer = match self.confirm_kind {
            Some(ModalConfirmKind::Info | ModalConfirmKind::Success | ModalConfirmKind::Warning | ModalConfirmKind::Error) => false,
            _ => true,
        };
        let default_ok = if show_cancel_in_default_footer {
            locale.modal.ok_text.as_str()
        } else {
            locale.modal.just_ok_text.as_str()
        };
        let ok_label = self.ok_text.unwrap_or_else(|| default_ok.to_owned());
        let cancel_label = self
            .cancel_text
            .unwrap_or_else(|| locale.modal.cancel_text.clone());
        let close_label = self
            .close_aria_label
            .unwrap_or_else(|| locale.modal.close_aria_label.clone());

        let close_h = self.on_cancel.clone();
        let sel_tint = theme.primary.base.alpha(0.22);
        let dialog_motion = if theme.motion {
            Transition::scale(0.95).combined(Transition::opacity())
        } else {
            Transition::none()
        };
        let mask_motion = if theme.motion { Transition::opacity() } else { Transition::none() };

        let close_btn = self.closable.then(|| {
            let mut close_x = el()
                .key(format!("{}/close", self.key))
                .role("button")
                .label(close_label)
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
                        .build(cx),
                );
            if let Some(ch) = close_h.clone() {
                close_x = close_x.on_press(ch);
            }
            close_x
        });

        let body_el = if self.loading {
            Skeleton::new().active(true).rows(3).build(cx)
        } else {
            self.content
        };

        let footer_opt = if self.hide_footer {
            None
        } else {
            Some(self.footer.unwrap_or_else(|| {
                let mut ok_btn = Button::new(ok_label)
                    .key(format!("{}/ok", self.key))
                    .button_type(self.ok_type)
                    .danger(self.ok_danger)
                    .disabled(self.ok_disabled)
                    .loading(self.confirm_loading)
                    .default_button(true);
                if let Some(oh) = self.on_ok {
                    ok_btn = ok_btn.on_press_handler(oh);
                } else if !show_cancel_in_default_footer {
                    if let Some(ch) = close_h.clone() {
                        ok_btn = ok_btn.on_press_handler(ch);
                    }
                }
                let mut ftr = row().w_full().pt(12.0).gap(8.0).justify_end();
                if show_cancel_in_default_footer {
                    let mut cancel_btn = Button::new(cancel_label)
                        .key(format!("{}/cancel", self.key))
                        .disabled(self.cancel_disabled);
                    if let Some(ch) = close_h.clone() {
                        cancel_btn = cancel_btn.on_press_handler(ch);
                    }
                    ftr = ftr.child(cancel_btn.build(cx));
                }
                ftr.child(ok_btn.build(cx))
            }))
        };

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
            .transition(dialog_motion);

        if let Some(kind) = self.confirm_kind {
            let icon_el = self.custom_icon.unwrap_or_else(|| confirm_kind_icon(kind, cx));
            let title_row = row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    text(self.title)
                        .key(format!("{}/title", self.key))
                        .role("heading")
                        .level(2)
                        .grow(1.0)
                        .min_w(0.0)
                        .font(theme.font_lg_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                )
                .children(close_btn);
            dialog = dialog.child(
                row()
                    .w_full()
                    .gap(12.0)
                    .items_start()
                    .child(el().pt(2.0).child(icon_el))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(8.0)
                            .selection_group(true)
                            .child(title_row)
                            .child(body_el),
                    ),
            );
        } else {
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
                        .grow(1.0)
                        .min_w(0.0)
                        .font(theme.font_lg_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                )
                .children(close_btn);
            dialog = dialog
                .child(header)
                .child(col().w_full().selection_group(true).child(body_el));
        }

        if let Some(ftr) = footer_opt {
            dialog = dialog.child(ftr);
        }
        if theme.dark {
            dialog = dialog.border(1.0, theme.color_border_secondary);
        }
        dialog = theme.apply_shadow(dialog, &theme.box_shadow);

        if let Some(ret) = self.focus_return_key {
            dialog = dialog.focus_return(ret);
        }
        if let Some(ch) = close_h {
            if self.keyboard {
                dialog = dialog
                    .modal_handler(self.mask && self.mask_closable, ch.clone())
                    .on_escape_handler(ch);
            } else {
                dialog = dialog.modal_trap();
            }
        } else {
            dialog = dialog.modal_trap();
        }

        let mut backdrop = col()
            .key(format!("{}/mask", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .transition(mask_motion);
        backdrop = if self.centered {
            backdrop.center()
        } else {
            backdrop.items_center().pt(self.top)
        };
        if self.mask {
            backdrop = backdrop.fill(theme.color_bg_mask);
            if self.mask_closable {
                if let Some(ch) = self.on_cancel {
                    backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
                }
            }
        }
        cx.push_modal(backdrop.child(dialog));
        el()
    }
}

fn confirm_kind_icon(kind: ModalConfirmKind, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let (glyph, color) = match kind {
        ModalConfirmKind::Confirm | ModalConfirmKind::Warning => {
            (&crate::icons::EXCLAMATION_CIRCLE_FILLED, theme.warning.base)
        }
        ModalConfirmKind::Info => (&crate::icons::INFO_CIRCLE_FILLED, theme.info.base),
        ModalConfirmKind::Success => (&crate::icons::CHECK_CIRCLE_FILLED, theme.success.base),
        ModalConfirmKind::Error => (&crate::icons::CLOSE_CIRCLE_FILLED, theme.error.base),
    };
    AntIcon::new(glyph).size(22.0).color(color).build(cx)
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
    cx: &UiCtx,
) -> El {
    if !open {
        return el();
    }
    let theme = cx.theme();
    let locale = cx.locale();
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
        .label(locale.modal.close_aria_label.clone())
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
                .build(cx),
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
                    text(title.into())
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
                .child(
                    Button::new(locale.modal.cancel_text.clone())
                        .key(format!("{key}/cancel"))
                        .on_press_tx(on_cancel)
                        .build(cx),
                )
                .child(
                    Button::new(locale.modal.ok_text.clone())
                        .key(format!("{key}/ok"))
                        .primary()
                        .default_button(true)
                        .on_press_tx(on_ok)
                        .build(cx),
                ),
        );
    if theme.dark {
        dialog = dialog.border(1.0, theme.color_border_secondary);
    }
    dialog = theme.apply_shadow(dialog, &theme.box_shadow);

    cx.push_modal(
        el().key(format!("{key}/mask"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(theme.color_bg_mask)
            .transition(mask_motion)
            .child(dialog),
    );
    el()
}
