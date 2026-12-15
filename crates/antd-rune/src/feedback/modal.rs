//! Ant Design `Modal` dialog (`basic`, `confirm`, `info/success/warning/error`, `centered`,
//! `top`, `loading` skeleton, custom `footer` / `footerRender`, `modalRender` & draggable header,
//! `MaskStyle` blur/dimmed/none, `MotionPrimitives::modal_transition`, `ModalPart`, `keyboard`,
//! and `focus_return`).

use std::rc::Rc;

use rune::{Anim, Color, Cursor, El, Phase, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::feedback::skeleton::Skeleton;
use crate::feedback::watermark::inherited_watermark;
use crate::general::{Button, ButtonType};
use crate::icons::AntIcon;
use crate::primitives::{IconSource, MotionPrimitives, PartModifiers, Slot};
use crate::theme::{AntTheme, AntThemeExt};

/// Semantic sub-parts of [`Modal`] customizable via [`PartModifiers<ModalPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModalPart {
    Mask,
    Dialog,
    Header,
    Title,
    CloseButton,
    Body,
    Footer,
    OkButton,
    CancelButton,
}

/// Backdrop mask style for [`Modal`] and [`super::Drawer`] (`Dimmed`, `Blur(sigma)`, or `None`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ModalMaskStyle {
    #[default]
    Dimmed,
    Blur(f32),
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ModalDragState {
    dx: f32,
    dy: f32,
    dragging: bool,
    rest_rect: Option<[f32; 4]>,
    viewport: Option<[f32; 2]>,
}

/// Custom modal container wrapper callback receiving `(modal_el, cx)`.
pub type ModalRenderFn = Rc<dyn Fn(El, &UiCtx) -> El>;

/// Custom modal footer renderer receiving `(cancel_btn, ok_btn, cx)` (`modal/demo/footer-render.tsx`).
pub type ModalFooterRenderFn = Rc<dyn Fn(El, El, &UiCtx) -> El>;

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
/// draggable header, `modalRender`, `footerRender`, backdrop blur, Escape & focus-return support.
pub struct Modal {
    key: String,
    open: bool,
    title: Slot,
    width: f32,
    centered: bool,
    top: f32,
    closable: bool,
    keyboard: bool,
    mask_style: ModalMaskStyle,
    mask_closable: bool,
    loading: bool,
    draggable: bool,
    reset_drag_on_close: bool,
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
    icon_source: Option<IconSource>,
    focus_return_key: Option<String>,
    content: El,
    footer: Option<El>,
    footer_render: Option<ModalFooterRenderFn>,
    modal_render: Option<ModalRenderFn>,
    on_ok: Option<rune::TxHandler>,
    on_cancel: Option<rune::TxHandler>,
    parts: PartModifiers<ModalPart>,
}

impl Modal {
    pub fn new(key: impl Into<String>, open: bool, title: impl Into<Slot>, content: El) -> Self {
        Self {
            key: key.into(),
            open,
            title: title.into(),
            width: 520.0,
            centered: false,
            top: 100.0,
            closable: true,
            keyboard: true,
            mask_style: ModalMaskStyle::Dimmed,
            mask_closable: true,
            loading: false,
            draggable: false,
            reset_drag_on_close: true,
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
            icon_source: None,
            focus_return_key: None,
            content,
            footer: None,
            footer_render: None,
            modal_render: None,
            on_ok: None,
            on_cancel: None,
            parts: PartModifiers::new(),
        }
    }

    /// Official Ant Design `Modal.confirm` preset (`416px` width, warning icon, Cancel + OK).
    pub fn confirm(key: impl Into<String>, open: bool, title: impl Into<Slot>, content: El) -> Self {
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
        title: impl Into<Slot>,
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

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask_style = if mask {
            if matches!(self.mask_style, ModalMaskStyle::Blur(_)) {
                self.mask_style
            } else {
                ModalMaskStyle::Dimmed
            }
        } else {
            ModalMaskStyle::None
        };
        self
    }

    /// Enables frosted Gaussian backdrop blur (`mask={{ blur: true }}` -> `Blur(8.0)`).
    pub fn mask_blur(mut self, blur: bool) -> Self {
        self.mask_style = if blur {
            ModalMaskStyle::Blur(8.0)
        } else {
            ModalMaskStyle::Dimmed
        };
        self
    }

    /// Configures backdrop mask presentation (`Dimmed`, `Blur(sigma)`, or `None`).
    pub fn mask_style(mut self, style: ModalMaskStyle) -> Self {
        self.mask_style = style;
        self
    }

    pub fn mask_closable(mut self, closable: bool) -> Self { self.mask_closable = closable; self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }

    /// Enables viewport-bounded 1:1 header dragging with `Escape` rollback (`modal/demo/modal-render.tsx`).
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Resets header drag offset when the modal closes (default `true`).
    pub fn reset_drag_on_close(mut self, reset: bool) -> Self {
        self.reset_drag_on_close = reset;
        self
    }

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
    pub fn icon_source(mut self, icon: impl Into<IconSource>) -> Self { self.icon_source = Some(icon.into()); self }
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return_key = Some(trigger_key.into());
        self
    }
    pub fn footer(mut self, footer: El) -> Self { self.footer = Some(footer); self.hide_footer = false; self }

    /// Custom footer builder receiving `(cancel_btn_el, ok_btn_el, cx)` (`modal/demo/footer-render.tsx`).
    pub fn footer_render(mut self, f: impl Fn(El, El, &UiCtx) -> El + 'static) -> Self {
        self.footer_render = Some(Rc::new(f));
        self.hide_footer = false;
        self
    }

    /// Custom modal dialog wrapper transform (`modal/demo/modal-render.tsx`).
    pub fn modal_render(mut self, f: impl Fn(El, &UiCtx) -> El + 'static) -> Self {
        self.modal_render = Some(Rc::new(f));
        self
    }

    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_ok_handler(mut self, handler: rune::TxHandler) -> Self {
        self.on_ok = Some(handler);
        self
    }

    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_cancel_handler(mut self, handler: rune::TxHandler) -> Self {
        self.on_cancel = Some(handler);
        self
    }

    /// Attaches a [`PartModifiers<ModalPart>`] collection for customizing sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<ModalPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a modifier targeting a specific [`ModalPart`].
    pub fn map_part(mut self, part: ModalPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store();
        let scope = cx.scope();
        let drag_key = format!("{}/drag", self.key);
        if !self.open {
            if self.draggable && self.reset_drag_on_close {
                store.remove::<ModalDragState>(scope, &drag_key);
            }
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
        let modal_tr = MotionPrimitives::modal_transition(theme);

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
            self.parts.apply_part(ModalPart::CloseButton, close_x, theme)
        });

        let body_el = if self.loading {
            Skeleton::new().active(true).rows(3).build(cx)
        } else {
            self.content
        };
        let wrapped_body = self.parts.apply_part(
            ModalPart::Body,
            col().w_full().selection_group(true).child(body_el),
            theme,
        );

        let build_ok = || {
            let mut ok_btn = Button::new(ok_label.clone())
                .key(format!("{}/ok", self.key))
                .button_type(self.ok_type)
                .danger(self.ok_danger)
                .disabled(self.ok_disabled)
                .loading(self.confirm_loading)
                .default_button(true);
            if let Some(oh) = self.on_ok.clone() {
                ok_btn = ok_btn.on_press_handler(oh);
            } else if !show_cancel_in_default_footer
                && let Some(ch) = close_h.clone()
            {
                ok_btn = ok_btn.on_press_handler(ch);
            }
            self.parts.apply_part(ModalPart::OkButton, ok_btn.build(cx), theme)
        };
        let build_cancel = || {
            let mut cancel_btn = Button::new(cancel_label.clone())
                .key(format!("{}/cancel", self.key))
                .disabled(self.cancel_disabled);
            if let Some(ch) = close_h.clone() {
                cancel_btn = cancel_btn.on_press_handler(ch);
            }
            self.parts
                .apply_part(ModalPart::CancelButton, cancel_btn.build(cx), theme)
        };

        let footer_opt = if self.hide_footer {
            None
        } else if let Some(fr) = self.footer_render {
            let ftr = fr(build_cancel(), build_ok(), cx);
            Some(self.parts.apply_part(ModalPart::Footer, ftr, theme))
        } else if let Some(explicit) = self.footer {
            Some(self.parts.apply_part(ModalPart::Footer, explicit, theme))
        } else {
            let mut ftr = row().w_full().pt(12.0).gap(8.0).justify_end();
            if show_cancel_in_default_footer {
                ftr = ftr.child(build_cancel());
            }
            ftr = ftr.child(build_ok());
            Some(self.parts.apply_part(ModalPart::Footer, ftr, theme))
        };

        let modal_w = self.width.min((theme.viewport_width - 32.0).max(260.0));
        let title_el = match self.title {
            Slot::Text(s) => text(s)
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
            Slot::Custom { render, .. } => render(cx).key(format!("{}/title", self.key)),
        };
        let title_el = self.parts.apply_part(ModalPart::Title, title_el, theme);

        let attach_header_drag = |hdr: El| {
            if !self.draggable {
                return hdr;
            }
            let st_drag = store.clone();
            let sc_drag = scope.to_owned();
            let dk_drag = drag_key.clone();
            let vp_w_fallback = theme.viewport_width;
            let vp_h_fallback = (theme.viewport_width * 0.75).max(480.0);
            let fallback_top = if self.centered {
                (vp_h_fallback * 0.5 - 120.0).max(16.0)
            } else {
                self.top
            };
            hdr.cursor(Cursor::Move).on_drag_any(move |d, tx| match d.phase {
                Phase::Down => {
                    let cur = st_drag
                        .get::<ModalDragState>(&sc_drag, &dk_drag)
                        .unwrap_or_default();
                    d.set_data_rect([cur.dx, cur.dy, 0.0, 0.0]);
                    st_drag.update(&sc_drag, &dk_drag, ModalDragState::default, |st| {
                        st.dragging = true;
                    });
                    tx.live_only();
                }
                Phase::Move | Phase::Up => {
                    let [saved_dx, saved_dy, _, _] = d.data_rect();
                    let cur = st_drag
                        .get::<ModalDragState>(&sc_drag, &dk_drag)
                        .unwrap_or_default();
                    let [vp_w, vp_h] = cur.viewport.unwrap_or([vp_w_fallback, vp_h_fallback]);
                    let (min_dx, max_dx, min_dy, max_dy) = if let Some(rest) = cur.rest_rect {
                        (
                            (-rest[0]).min(0.0),
                            (vp_w - rest[2]).max(0.0),
                            (-rest[1]).min(0.0),
                            (vp_h - rest[3]).max(0.0),
                        )
                    } else {
                        let hx = ((vp_w - modal_w) * 0.5).max(0.0);
                        (-hx, hx, -fallback_top, (vp_h - fallback_top - 140.0).max(0.0))
                    };
                    let (next_dx, next_dy) = if d.phase == Phase::Up && d.cancelled() {
                        (saved_dx, saved_dy)
                    } else {
                        (
                            (saved_dx + d.dx).clamp(min_dx, max_dx),
                            (saved_dy + d.dy).clamp(min_dy, max_dy),
                        )
                    };
                    let still_dragging = d.phase == Phase::Move;
                    st_drag.update(&sc_drag, &dk_drag, ModalDragState::default, |st| {
                        st.dx = next_dx;
                        st.dy = next_dy;
                        st.dragging = still_dragging;
                    });
                }
            })
        };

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
            .fill(theme.color_bg_elevated);

        if let Some(kind) = self.confirm_kind {
            let icon_el = if let Some(src) = self.icon_source {
                src.render(cx, 22.0, confirm_kind_color(kind, theme))
            } else if let Some(custom) = self.custom_icon {
                custom
            } else {
                confirm_kind_icon(kind, cx)
            };
            let title_row = attach_header_drag(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(title_el)
                    .children(close_btn),
            );
            let title_row = self.parts.apply_part(ModalPart::Header, title_row, theme);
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
                            .child(wrapped_body),
                    ),
            );
        } else {
            let header = attach_header_drag(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .pb(8.0)
                    .child(title_el)
                    .children(close_btn),
            );
            let header = self.parts.apply_part(ModalPart::Header, header, theme);
            dialog = dialog.child(header).child(wrapped_body);
        }

        if let Some(ftr) = footer_opt {
            dialog = dialog.child(ftr);
        }
        if let Some(wm) = inherited_watermark(cx) {
            dialog = dialog
                .clip_soft(0.0)
                .child(wm.build_overlay(cx, &PartModifiers::new()));
        }
        if theme.dark {
            dialog = dialog.border(1.0, theme.color_border_secondary);
        }
        dialog = theme.apply_shadow(dialog, &theme.box_shadow);
        dialog = modal_tr.apply_dialog(dialog);

        if self.draggable {
            let drag = store
                .get::<ModalDragState>(scope, &drag_key)
                .unwrap_or_default();
            let st_layout = store.clone();
            let sc_layout = scope.to_owned();
            let dk_layout = drag_key.clone();
            dialog = dialog
                .offset(drag.dx, drag.dy)
                .offset_motion(Anim::INSTANT)
                .on_layout_any(move |rect, tx| {
                    let cur = st_layout
                        .get::<ModalDragState>(&sc_layout, &dk_layout)
                        .unwrap_or_default();
                    if !cur.dragging {
                        let next_rest = [
                            rect[0] - cur.dx,
                            rect[1] - cur.dy,
                            rect[2] - cur.dx,
                            rect[3] - cur.dy,
                        ];
                        let diff = cur.rest_rect.map_or(f32::INFINITY, |prev| {
                            (prev[0] - next_rest[0])
                                .abs()
                                .max((prev[1] - next_rest[1]).abs())
                                .max((prev[2] - next_rest[2]).abs())
                                .max((prev[3] - next_rest[3]).abs())
                        });
                        if diff > 0.5 {
                            st_layout.update(&sc_layout, &dk_layout, ModalDragState::default, |st| {
                                st.rest_rect = Some(next_rest);
                            });
                        }
                    }
                    tx.live_only();
                });
        }

        if let Some(ret) = self.focus_return_key {
            dialog = dialog.focus_return(ret);
        }
        let has_mask = !matches!(self.mask_style, ModalMaskStyle::None);
        if let Some(ch) = close_h {
            if self.keyboard {
                dialog = dialog
                    .modal_handler(has_mask && self.mask_closable, ch.clone())
                    .on_escape_handler(ch);
            } else {
                dialog = dialog.modal_trap();
            }
        } else {
            dialog = dialog.modal_trap();
        }
        if let Some(mr) = self.modal_render {
            dialog = mr(dialog, cx);
        }
        dialog = self.parts.apply_part(ModalPart::Dialog, dialog, theme);

        let mut backdrop = col()
            .key(format!("{}/mask", self.key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
        if self.draggable {
            let st_vp = store.clone();
            let sc_vp = scope.to_owned();
            let dk_vp = drag_key;
            backdrop = backdrop.on_layout_any(move |rect, tx| {
                let w = (rect[2] - rect[0]).max(0.0);
                let h = (rect[3] - rect[1]).max(0.0);
                if w > 0.0 && h > 0.0 {
                    st_vp.update(&sc_vp, &dk_vp, ModalDragState::default, |st| {
                        st.viewport = Some([w, h]);
                    });
                }
                tx.live_only();
            });
        }
        backdrop = if self.centered {
            backdrop.center()
        } else {
            backdrop.items_center().pt(self.top)
        };
        match self.mask_style {
            ModalMaskStyle::Dimmed => {
                backdrop = backdrop.fill(theme.color_bg_mask);
            }
            ModalMaskStyle::Blur(sigma) => {
                backdrop = backdrop
                    .fill(theme.color_bg_mask)
                    .backdrop_blur(sigma.max(1.0));
            }
            ModalMaskStyle::None => {
                backdrop = backdrop.fill(Color::TRANSPARENT);
            }
        }
        if has_mask
            && self.mask_closable
            && let Some(ch) = self.on_cancel
        {
            backdrop = backdrop.child(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
        }
        backdrop = modal_tr.apply_scrim(backdrop);
        backdrop = self.parts.apply_part(ModalPart::Mask, backdrop, theme);
        cx.push_modal(backdrop.child(dialog));
        el()
    }
}

fn confirm_kind_color(kind: ModalConfirmKind, theme: &AntTheme) -> Color {
    match kind {
        ModalConfirmKind::Confirm | ModalConfirmKind::Warning => theme.warning.base,
        ModalConfirmKind::Info => theme.info.base,
        ModalConfirmKind::Success => theme.success.base,
        ModalConfirmKind::Error => theme.error.base,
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
    let modal_tr = MotionPrimitives::modal_transition(theme);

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
    dialog = modal_tr.apply_dialog(theme.apply_shadow(dialog, &theme.box_shadow));

    let backdrop = modal_tr.apply_scrim(
        el().key(format!("{key}/mask"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(theme.color_bg_mask)
            .child(dialog),
    );
    cx.push_modal(backdrop);
    el()
}
