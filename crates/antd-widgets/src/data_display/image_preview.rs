//! Multi-image `ImagePreviewGroup` gallery (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, row, text};

use super::image_modal::build_preview_modal;
use super::{
    AntImage, ImagePart, ImageRenderFn, ImageTransform, build_thumb_surface,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{PartModifiers, Slot};
use crate::types::rgba;

/// Single media entry inside [`ImagePreviewGroup`].
#[derive(Clone)]
pub struct PreviewImageItem {
    pub title: String,
    pub src: String,
    pub alt: String,
    pub width: f32,
    pub height: f32,
    pub accent: Color,
    pub accent_end: Color,
    pub custom_content: Option<Slot>,
}

impl PreviewImageItem {
    pub fn new(title: impl Into<String>) -> Self {
        let t = title.into();
        Self {
            src: t.clone(),
            alt: t.clone(),
            title: t,
            width: 150.0,
            height: 150.0,
            accent: rgba(22, 119, 255, 1.0),
            accent_end: rgba(105, 177, 255, 1.0),
            custom_content: None,
        }
    }

    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.src = src.into();
        self
    }

    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.width = w.max(24.0);
        self.height = h.max(24.0);
        self
    }

    pub fn gradient(mut self, start: Color, end: Color) -> Self {
        self.accent = start;
        self.accent_end = end;
        self
    }

    pub fn custom_content(mut self, content: impl Into<Slot>) -> Self {
        self.custom_content = Some(content.into());
        self
    }
}

impl From<AntImage> for PreviewImageItem {
    fn from(img: AntImage) -> Self {
        Self {
            title: img.title,
            src: img.src,
            alt: img.alt,
            width: img.width,
            height: img.height,
            accent: img.accent.unwrap_or_else(|| rgba(22, 119, 255, 1.0)),
            accent_end: img.accent_end.unwrap_or_else(|| rgba(105, 177, 255, 1.0)),
            custom_content: img.custom_content,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageGroupUiState {
    pub open: bool,
    pub current: usize,
    pub transform: ImageTransform,
}

impl Default for ImageGroupUiState {
    fn default() -> Self {
        Self {
            open: false,
            current: 0,
            transform: ImageTransform::default(),
        }
    }
}

/// Multi-image preview gallery (`Image.PreviewGroup`) supporting prev/next cycling,
/// `1 / N` count indicator, keyboard arrows, zoom/wheel zoom, mouse drag pan, rotate, flip X/Y,
/// custom `countRender`/`imageRender`/`actionsRender`, and controlled or uncontrolled state.
pub struct ImagePreviewGroup {
    key: String,
    items: Vec<PreviewImageItem>,
    visible_count: Option<usize>,
    gap: f32,
    preview_enabled: bool,
    open: Option<bool>,
    current: Option<usize>,
    scale_step: f32,
    min_scale: f32,
    max_scale: f32,
    show_actions: bool,
    count_render: Option<Rc<dyn Fn(usize, usize) -> String>>,
    image_render: Option<ImageRenderFn>,
    toolbar_render: Option<ImageRenderFn>,
    on_open_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, usize, &mut Tx)>>,
    parts: PartModifiers<ImagePart>,
}

impl ImagePreviewGroup {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            items: Vec::new(),
            visible_count: None,
            gap: 12.0,
            preview_enabled: true,
            open: None,
            current: None,
            scale_step: 0.25,
            min_scale: 0.5,
            max_scale: 5.0,
            show_actions: true,
            count_render: None,
            image_render: None,
            toolbar_render: None,
            on_open_change: None,
            on_change: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn item(mut self, item: impl Into<PreviewImageItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<PreviewImageItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    /// Limits rendered thumbnail frames (e.g. `1` when passing `items` array with 1 cover image).
    pub fn visible_count(mut self, count: usize) -> Self {
        self.visible_count = Some(count.max(1));
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    pub fn preview(mut self, enabled: bool) -> Self {
        self.preview_enabled = enabled;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn current(mut self, index: usize) -> Self {
        self.current = Some(index);
        self
    }

    pub fn scale_step(mut self, step: f32) -> Self {
        self.scale_step = step.clamp(0.05, 2.0);
        self
    }

    pub fn scale_range(mut self, min_scale: f32, max_scale: f32) -> Self {
        let min_s = min_scale.max(0.1);
        let max_s = max_scale.max(min_s + 0.1);
        self.min_scale = min_s;
        self.max_scale = max_s;
        self
    }

    pub fn no_actions(mut self) -> Self {
        self.show_actions = false;
        self
    }

    /// Customises top count text (`(current_1_based, total) -> String`).
    pub fn count_render(mut self, f: impl Fn(usize, usize) -> String + 'static) -> Self {
        self.count_render = Some(Rc::new(f));
        self
    }

    pub fn image_render(mut self, f: impl Fn(&super::ImagePreviewCtx, &UiCtx) -> El + 'static) -> Self {
        self.image_render = Some(Rc::new(f));
        self
    }

    pub fn toolbar_render(
        mut self,
        f: impl Fn(&super::ImagePreviewCtx, &UiCtx) -> El + 'static,
    ) -> Self {
        self.toolbar_render = Some(Rc::new(f));
        self
    }

    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s: rune::StateAccess<'_>, open, tx| {
            f(s.downcast::<S>(), open, tx)
        }));
        self
    }

    /// Invoked when active index changes (`(state, current, prev, tx)`).
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, cur, prev, tx| {
            f(s.downcast::<S>(), cur, prev, tx)
        }));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<ImagePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: ImagePart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let total = self.items.len();
        if total == 0 {
            return self.parts.apply_root(row().key(self.key).gap(self.gap), theme);
        }

        let snap = store
            .get::<ImageGroupUiState>(scope, &self.key)
            .unwrap_or_default();
        let is_open = self.preview_enabled && self.open.unwrap_or(snap.open);
        let cur_idx = self.current.unwrap_or(snap.current).min(total - 1);
        let preview_lbl = locale.image.preview.clone();
        let visible_n = self.visible_count.unwrap_or(total).min(total);

        let mut thumbs = row().key(self.key.clone()).gap(self.gap).flex_wrap().center_y();
        for (idx, item) in self.items.iter().take(visible_n).enumerate() {
            let thumb_key = format!("{}/item/{}", self.key, idx);
            let mut thumb = build_thumb_surface(
                cx,
                &thumb_key,
                &item.title,
                &preview_lbl,
                item.width,
                item.height,
                item.accent,
                item.accent_end,
                self.preview_enabled,
                false,
                item.custom_content.clone(),
            );
            if self.preview_enabled {
                let mask = row()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(theme.border_radius_lg)
                    .fill(rgba(0, 0, 0, 0.5))
                    .center()
                    .gap(6.0)
                    .group_opacity(0.0, 1.0)
                    .child(
                        AntIcon::new(&crate::icons::EYE)
                            .size(15.0)
                            .color(Color::WHITE)
                            .build(cx),
                    )
                    .child(
                        text(preview_lbl.clone())
                            .font(theme.font_base())
                            .color(Color::WHITE),
                    );
                thumb = thumb
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .child(self.parts.apply_part(ImagePart::Mask, mask, theme));

                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                let open_ctrl = self.open.is_some();
                let idx_ctrl = self.current.is_some();
                let on_open_change = self.on_open_change.clone();
                let on_change = self.on_change.clone();
                thumb = thumb.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    let prev = st
                        .get::<ImageGroupUiState>(&sc, &k)
                        .unwrap_or_default()
                        .current;
                    st.update(&sc, &k, ImageGroupUiState::default, |state| {
                        if !open_ctrl {
                            state.open = true;
                        }
                        if !idx_ctrl {
                            state.current = idx;
                        }
                        state.transform = ImageTransform::default();
                    });
                    if prev != idx {
                        if let Some(oc) = &on_change {
                            oc(s.reborrow(), idx, prev, tx);
                        }
                    }
                    if let Some(oo) = &on_open_change {
                        oo(s, true, tx);
                    }
                }));
            }
            thumbs = thumbs.child(self.parts.apply_part(ImagePart::Thumb, thumb, theme));
        }

        if is_open {
            let return_key = format!("{}/item/{}", self.key, cur_idx.min(visible_n - 1));
            let st_cl = store.clone();
            let sc_cl = scope.to_owned();
            let k_cl = self.key.clone();
            let open_change = self.on_open_change.clone();
            let open_ctrl = self.open.is_some();
            let close_h = rune::TxHandler::from_erased(move |s, tx| {
                if !open_ctrl {
                    st_cl.update(&sc_cl, &k_cl, ImageGroupUiState::default, |state| {
                        state.open = false;
                    });
                }
                if let Some(oc) = &open_change {
                    oc(s, false, tx);
                }
            });

            let on_step_index = {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                let idx_ctrl = self.current.is_some();
                let on_change = self.on_change.clone();
                Rc::new(move |mut s: rune::StateAccess<'_>, delta: isize, tx: &mut Tx| {
                    let next = (cur_idx as isize + delta).clamp(0, (total - 1) as isize) as usize;
                    if next != cur_idx {
                        st.update(&sc, &k, ImageGroupUiState::default, |state| {
                            if !idx_ctrl {
                                state.current = next;
                            }
                            state.transform = ImageTransform::default();
                        });
                        if let Some(oc) = &on_change {
                            oc(s.reborrow(), next, cur_idx, tx);
                        }
                    }
                })
            };

            let modal = build_preview_modal(
                cx,
                &self.key,
                &return_key,
                &self.items,
                cur_idx,
                snap.transform,
                self.scale_step,
                self.min_scale,
                self.max_scale,
                self.show_actions,
                self.count_render.as_ref(),
                self.image_render.as_ref(),
                self.toolbar_render.as_ref(),
                Some(on_step_index),
                None,
                None,
                None,
                close_h,
                Some(self.key.clone()),
                &self.parts,
            );
            cx.push_modal(modal);
        }

        self.parts.apply_root(thumbs, theme)
    }
}
