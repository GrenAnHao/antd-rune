//! Ant Design `Image` (`AntImage`) with hover preview mask, full-screen lightbox (zoom/rotate/reset),
//! error fallback placeholder, preview disable, focus return, and uncontrolled fallback (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::rgba;

#[derive(Clone, Copy, Debug)]
struct ImageUiState {
    open: bool,
    zoom: f32,
    rotation: f32,
}

impl Default for ImageUiState {
    fn default() -> Self {
        Self {
            open: false,
            zoom: 1.0,
            rotation: 0.0,
        }
    }
}

/// Previewable `Image` frame (`AntImage`) with hover preview veil, fallback error state,
/// lazy `cx.locale()` preview copy, and lightbox modal emitted via `cx.push_modal(...)`.
pub struct AntImage {
    key: String,
    title: String,
    width: f32,
    height: f32,
    preview_enabled: bool,
    preview_text: Option<String>,
    preview_open: Option<bool>,
    zoom: f32,
    rotation: f32,
    fallback: bool,
    fallback_label: String,
    accent: Option<Color>,
    accent_end: Option<Color>,
    on_open: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_zoom: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_rotate: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
}

impl AntImage {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: 180.0,
            height: 120.0,
            preview_enabled: true,
            preview_text: None,
            preview_open: None,
            zoom: 1.0,
            rotation: 0.0,
            fallback: false,
            fallback_label: "Image Load Failed".into(),
            accent: None,
            accent_end: None,
            on_open: None,
            on_close: None,
            on_zoom: None,
            on_rotate: None,
        }
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.width = w;
        self.height = h;
        self
    }

    /// Enables or disables click-to-preview lightbox (`Image preview={false}`).
    pub fn preview(mut self, enabled: bool) -> Self {
        self.preview_enabled = enabled;
        self
    }

    /// Overrides the hover veil preview copy (defaults to `cx.locale().image.preview`).
    pub fn preview_text(mut self, label: impl Into<String>) -> Self {
        self.preview_text = Some(label.into());
        self
    }

    pub fn preview_open(mut self, open: bool, zoom: f32) -> Self {
        self.preview_open = Some(open);
        self.zoom = zoom.clamp(0.5, 3.0);
        self
    }

    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }

    /// Renders official broken-image fallback surface (`image/demo/fallback.tsx`).
    pub fn fallback(mut self, failed: bool) -> Self {
        self.fallback = failed;
        self
    }

    pub fn fallback_label(mut self, label: impl Into<String>) -> Self {
        self.fallback_label = label.into();
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn gradient(mut self, start: Color, end: Color) -> Self {
        self.accent = Some(start);
        self.accent_end = Some(end);
        self
    }

    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_open = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_zoom<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(move |s: rune::StateAccess<'_>, z, tx| f(s.downcast::<S>(), z, tx)));
        self
    }

    pub fn on_rotate<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_rotate = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();
        let thumb_key = format!("{}/thumb", self.key);

        if self.fallback {
            return col()
                .key(thumb_key)
                .role("img")
                .label(self.fallback_label.clone())
                .w(self.width)
                .h(self.height)
                .radius(theme.border_radius_lg)
                .fill(theme.color_fill_tertiary)
                .border(1.0, theme.color_border_secondary)
                .center()
                .gap(8.0)
                .child(
                    AntIcon::new(&crate::icons::PICTURE)
                        .size(28.0)
                        .color(theme.color_text_quaternary)
                        .build(cx),
                )
                .child(
                    text(self.fallback_label)
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                );
        }

        let snap = store
            .get::<ImageUiState>(scope, &self.key)
            .unwrap_or_default();
        let controlled_open = self.preview_open.is_some() || self.on_open.is_some();
        let is_open = self.preview_enabled && self.preview_open.unwrap_or(snap.open);
        let cur_zoom = if self.on_zoom.is_some() { self.zoom } else { snap.zoom };
        let cur_rot = if self.on_rotate.is_some() { self.rotation } else { snap.rotation };

        let c1 = self.accent.unwrap_or(theme.primary.base);
        let c2 = self.accent_end.unwrap_or(theme.info.hover);
        let preview_lbl = self
            .preview_text
            .unwrap_or_else(|| locale.image.preview.clone());

        let mut thumb = col()
            .key(thumb_key.clone())
            .role(if self.preview_enabled { "button" } else { "img" })
            .label(format!("{preview_lbl} {}", self.title))
            .w(self.width)
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .linear_gradient(0.8, &[(0.0, c1), (1.0, c2)])
            .center()
            .gap(6.0)
            .child(AntIcon::new(&crate::icons::PICTURE).size(26.0).color(Color::WHITE).build(cx))
            .child(text(self.title.clone()).font(theme.font_sm()).color(Color::WHITE));

        if self.preview_enabled {
            let hover_mask = row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(theme.border_radius_lg)
                .fill(rgba(0, 0, 0, 0.5))
                .center()
                .gap(6.0)
                .group_opacity(0.0, 1.0)
                .child(AntIcon::new(&crate::icons::EYE).size(15.0).color(Color::WHITE).build(cx))
                .child(text(preview_lbl.clone()).font(theme.font_base()).color(Color::WHITE));
            thumb = thumb
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(hover_mask);
            if let Some(oh) = self.on_open {
                thumb = thumb.on_press(oh);
            } else if !controlled_open {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                thumb = thumb.on_press(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.open = true;
                        state.zoom = 1.0;
                        state.rotation = 0.0;
                    });
                }));
            }
        }

        if is_open {
            let st_cl = store.clone();
            let sc_cl = scope.to_owned();
            let k_cl = self.key.clone();
            let user_close = self.on_close;
            let close_h = rune::TxHandler::from_erased(move |s, tx| {
                st_cl.update(&sc_cl, &k_cl, ImageUiState::default, |state| {
                    state.open = false;
                });
                if let Some(ch) = &user_close {
                    ch.call(s, tx);
                }
            });

            let op_btn = |key: String, lbl: &'static str, glyph: IconSource, disabled: bool, h: Option<rune::TxHandler>| {
                let mut ic = AntIcon::new(glyph)
                    .size(18.0)
                    .color(rgba(255, 255, 255, if disabled { 0.25 } else { 0.75 }));
                if !disabled {
                    ic = ic.group_color(Color::WHITE);
                }
                let mut b = el()
                    .key(key)
                    .role("button")
                    .label(lbl)
                    .w(36.0)
                    .h(36.0)
                    .radius(18.0)
                    .center()
                    .focusable(!disabled)
                    .keyboard_focus_only()
                    .child(ic.build(cx));
                if disabled {
                    b.disabled(true).cursor(Cursor::NotAllowed)
                } else {
                    b = b.hover_group_pointer().hover_fill(rgba(255, 255, 255, 0.14)).cursor(Cursor::Pointer);
                    if let Some(cb) = h {
                        b = b.on_press(cb);
                    }
                    b
                }
            };

            let rot_l = if let Some(rh) = self.on_rotate.clone() {
                let d = cur_rot - 90.0;
                Some(rune::TxHandler::from_erased(move |s, tx| rh(s, d, tx)))
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.rotation -= 90.0;
                    });
                }))
            };
            let rot_r = if let Some(rh) = self.on_rotate {
                let d = cur_rot + 90.0;
                Some(rune::TxHandler::from_erased(move |s, tx| rh(s, d, tx)))
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.rotation += 90.0;
                    });
                }))
            };
            let z_out = if let Some(zh) = self.on_zoom.clone() {
                let z = (cur_zoom - 0.25).max(0.5);
                Some(rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx)))
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.zoom = (state.zoom - 0.25).max(0.5);
                    });
                }))
            };
            let z_in = if let Some(zh) = self.on_zoom {
                let z = (cur_zoom + 0.25).min(3.0);
                Some(rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx)))
            } else {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.zoom = (state.zoom + 0.25).min(3.0);
                    });
                }))
            };

            let close_btn = el()
                .key(format!("{}/close", self.key))
                .role("button")
                .label(locale.common.close.clone())
                .pin(None, Some(16.0), Some(16.0), None)
                .w(40.0)
                .h(40.0)
                .radius(20.0)
                .fill(rgba(0, 0, 0, 0.28))
                .hover_group_pointer()
                .hover_fill(rgba(0, 0, 0, 0.48))
                .center()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(close_h.clone())
                .child(
                    AntIcon::new(&crate::icons::CLOSE)
                        .size(16.0)
                        .color(rgba(255, 255, 255, 0.85))
                        .group_color(Color::WHITE)
                        .build(cx),
                );

            let mut canvas = col()
                .w(self.width * 2.2 * cur_zoom)
                .h(self.height * 2.2 * cur_zoom)
                .radius(theme.border_radius_lg)
                .linear_gradient(0.8, &[(0.0, c1), (1.0, c2)])
                .rotate(cur_rot.to_radians())
                .center()
                .gap(10.0)
                .child(AntIcon::new(&crate::icons::PICTURE).size(48.0).color(Color::WHITE).build(cx))
                .child(
                    text(format!("{} ({:.0}%)", self.title, cur_zoom * 100.0))
                        .font(theme.font_lg_strong())
                        .color(Color::WHITE),
                );
            if theme.motion {
                canvas = canvas.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }

            let toolbar = row()
                .px(20.0)
                .py(6.0)
                .gap(8.0)
                .center_y()
                .radius(100.0)
                .fill(rgba(0, 0, 0, 0.45))
                .child(op_btn(format!("{}/rotl", self.key), "Rotate left", (&crate::icons::ROTATE_LEFT).into(), false, rot_l))
                .child(op_btn(format!("{}/rotr", self.key), "Rotate right", (&crate::icons::ROTATE_RIGHT).into(), false, rot_r))
                .child(op_btn(format!("{}/zout", self.key), "Zoom out", (&crate::icons::ZOOM_OUT).into(), cur_zoom <= 0.501, z_out))
                .child(op_btn(format!("{}/zin", self.key), "Zoom in", (&crate::icons::ZOOM_IN).into(), cur_zoom >= 2.999, z_in));

            let mut modal = col()
                .key(format!("{}/modal", self.key))
                .role("dialog")
                .label(format!("{} {preview_lbl}", self.title))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(rgba(0, 0, 0, 0.65))
                .center()
                .gap(24.0)
                .focus_return(thumb_key)
                .child(canvas)
                .child(toolbar)
                .child(close_btn);
            if theme.motion {
                modal = modal.transition(Transition::opacity());
            }
            modal = modal.modal_handler(true, close_h.clone()).on_escape_handler(close_h);
            cx.push_modal(modal);
        }

        thumb
    }
}
