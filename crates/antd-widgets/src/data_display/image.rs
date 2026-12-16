//! Ant Design `Image` (`AntImage`) and `ImagePreviewGroup` with hover preview masks,
//! progressive placeholders, interactive lightbox (prev/next, zoom, wheel zoom, drag pan,
//! rotate, flip X/Y, reset), focus return, and semantic `ImagePart` customization (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{PartModifiers, Slot};
use crate::types::rgba;

#[path = "image_modal.rs"]
mod image_modal;
#[path = "image_preview.rs"]
pub mod image_preview;
pub use image_preview::{ImageGroupUiState, ImagePreviewGroup, PreviewImageItem};
use image_modal::build_preview_modal;

/// Semantic sub-part keys for customizing `AntImage` and `ImagePreviewGroup`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImagePart {
    Root,
    Thumb,
    Mask,
    Cover,
    Modal,
    Canvas,
    Toolbar,
    Counter,
}

/// Vertical alignment of custom preview cover content inside the thumbnail mask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageCoverPlacement {
    #[default]
    Center,
    Top,
    Bottom,
}

/// Transform state active inside the image preview lightbox.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageTransform {
    pub scale: f32,
    pub rotate: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub x: f32,
    pub y: f32,
}

impl Default for ImageTransform {
    fn default() -> Self {
        Self {
            scale: 1.0,
            rotate: 0.0,
            flip_x: false,
            flip_y: false,
            x: 0.0,
            y: 0.0,
        }
    }
}

/// Snapshot & action handles passed into custom `image_render` / `toolbar_render` callbacks.
#[derive(Clone)]
pub struct ImagePreviewCtx {
    pub current: usize,
    pub total: usize,
    pub title: String,
    pub src: String,
    pub alt: String,
    pub width: f32,
    pub height: f32,
    pub accent: Color,
    pub accent_end: Color,
    pub transform: ImageTransform,
    pub min_scale: f32,
    pub max_scale: f32,
    pub can_prev: bool,
    pub can_next: bool,
    pub on_prev: Option<rune::TxHandler>,
    pub on_next: Option<rune::TxHandler>,
    pub on_flip_x: rune::TxHandler,
    pub on_flip_y: rune::TxHandler,
    pub on_rotate_left: rune::TxHandler,
    pub on_rotate_right: rune::TxHandler,
    pub on_zoom_out: rune::TxHandler,
    pub on_zoom_in: rune::TxHandler,
    pub on_reset: rune::TxHandler,
    pub on_close: rune::TxHandler,
}

pub type ImageRenderFn = Rc<dyn Fn(&ImagePreviewCtx, &UiCtx) -> El>;

/// Placeholder configuration for loading / progressive `AntImage` surfaces (`image/demo/placeholder.tsx`).
#[derive(Clone)]
pub enum ImagePlaceholder {
    /// Circular or custom progress indicator while loading/generating.
    Progress {
        percent: Option<f32>,
        label: Option<String>,
    },
    /// Arbitrary custom placeholder element (`Slot`).
    Custom(Slot),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ImageUiState {
    pub(crate) open: bool,
    pub(crate) transform: ImageTransform,
    pub(crate) interacted: bool,
}

impl Default for ImageUiState {
    fn default() -> Self {
        Self {
            open: false,
            transform: ImageTransform::default(),
            interacted: false,
        }
    }
}

/// Previewable `Image` frame (`AntImage`) with hover preview veil, cover placement,
/// progressive placeholders, fallback state, lazy `cx.locale()` preview copy, and interactive
/// lightbox modal emitted via `cx.push_modal(...)`.
pub struct AntImage {
    pub(crate) key: String,
    pub(crate) title: String,
    pub(crate) src: String,
    pub(crate) alt: String,
    pub(crate) preview_src: Option<String>,
    pub(crate) blur_thumb: bool,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) preview_enabled: bool,
    pub(crate) preview_text: Option<String>,
    pub(crate) preview_open: Option<bool>,
    pub(crate) zoom: f32,
    pub(crate) rotation: f32,
    pub(crate) scale_step: f32,
    pub(crate) min_scale: f32,
    pub(crate) max_scale: f32,
    pub(crate) loading: bool,
    pub(crate) placeholder: Option<ImagePlaceholder>,
    pub(crate) fallback: bool,
    pub(crate) fallback_label: String,
    pub(crate) accent: Option<Color>,
    pub(crate) accent_end: Option<Color>,
    pub(crate) mask_enabled: bool,
    pub(crate) mask_blur: bool,
    pub(crate) cover: Option<Slot>,
    pub(crate) cover_placement: ImageCoverPlacement,
    pub(crate) custom_content: Option<Slot>,
    pub(crate) show_actions: bool,
    pub(crate) image_render: Option<ImageRenderFn>,
    pub(crate) toolbar_render: Option<ImageRenderFn>,
    pub(crate) on_open: Option<rune::TxHandler>,
    pub(crate) on_close: Option<rune::TxHandler>,
    pub(crate) on_open_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    pub(crate) on_zoom: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    pub(crate) on_rotate: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    pub(crate) parts: PartModifiers<ImagePart>,
}

impl AntImage {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        let title_str = title.into();
        Self {
            key: key.into(),
            src: String::new(),
            alt: title_str.clone(),
            title: title_str,
            preview_src: None,
            blur_thumb: false,
            width: 180.0,
            height: 120.0,
            preview_enabled: true,
            preview_text: None,
            preview_open: None,
            zoom: 1.0,
            rotation: 0.0,
            scale_step: 0.25,
            min_scale: 0.5,
            max_scale: 3.0,
            loading: false,
            placeholder: None,
            fallback: false,
            fallback_label: "Image Load Failed".into(),
            accent: None,
            accent_end: None,
            mask_enabled: true,
            mask_blur: false,
            cover: None,
            cover_placement: ImageCoverPlacement::Center,
            custom_content: None,
            show_actions: true,
            image_render: None,
            toolbar_render: None,
            on_open: None,
            on_close: None,
            on_open_change: None,
            on_zoom: None,
            on_rotate: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.width = w.max(24.0);
        self.height = h.max(24.0);
        self
    }

    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.src = src.into();
        self
    }

    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }

    /// Sets a separate high-res preview image label/source shown in the lightbox modal.
    pub fn preview_src(mut self, src: impl Into<String>) -> Self {
        self.preview_src = Some(src.into());
        self.blur_thumb = true;
        self
    }

    /// Toggles blurred low-res thumbnail styling.
    pub fn blur_thumb(mut self, blurred: bool) -> Self {
        self.blur_thumb = blurred;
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

    /// Sets controlled open state and initial zoom factor.
    pub fn preview_open(mut self, open: bool, zoom: f32) -> Self {
        self.preview_open = Some(open);
        self.zoom = zoom.clamp(self.min_scale, self.max_scale);
        self
    }

    /// Controlled preview modal open flag (`preview.open`).
    pub fn open(mut self, open: bool) -> Self {
        self.preview_open = Some(open);
        self
    }

    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }

    /// Zoom step increment for `+` / `-` and mouse wheel zoom (`preview.scaleStep`, default `0.25`).
    pub fn scale_step(mut self, step: f32) -> Self {
        self.scale_step = step.clamp(0.05, 2.0);
        self
    }

    /// Minimum and maximum scale bounds (default `0.5..=3.0`).
    pub fn scale_range(mut self, min_scale: f32, max_scale: f32) -> Self {
        let min_s = min_scale.max(0.1);
        let max_s = max_scale.max(min_s + 0.1);
        self.min_scale = min_s;
        self.max_scale = max_s;
        self.zoom = self.zoom.clamp(min_s, max_s);
        self
    }

    /// Toggles active placeholder/loading presentation (`placeholder`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Configures progressive or custom loading placeholder (`image/demo/placeholder.tsx`).
    pub fn placeholder(mut self, placeholder: ImagePlaceholder) -> Self {
        self.placeholder = Some(placeholder);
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

    /// Controls visibility of the hover mask veil (`preview.mask: false` disables dimming).
    pub fn mask_enabled(mut self, enabled: bool) -> Self {
        self.mask_enabled = enabled;
        self
    }

    /// Applies backdrop blur onto the hover mask veil (`preview.mask: { blur: true }`).
    pub fn mask_blur(mut self, blur: bool) -> Self {
        self.mask_blur = blur;
        self
    }

    /// Custom cover element displayed on hover (`preview.cover`).
    pub fn cover(mut self, cover: impl Into<Slot>) -> Self {
        self.cover = Some(cover.into());
        self
    }

    /// Vertical alignment of custom cover inside the thumbnail (`preview.cover.placement`).
    pub fn cover_placement(mut self, placement: ImageCoverPlacement) -> Self {
        self.cover_placement = placement;
        self
    }

    /// Custom visual artwork inside the thumbnail frame (e.g. brand SVG or vector card).
    pub fn custom_content(mut self, content: impl Into<Slot>) -> Self {
        self.custom_content = Some(content.into());
        self
    }

    /// Hides the bottom action toolbar (`actionsRender: () => null`).
    pub fn no_actions(mut self) -> Self {
        self.show_actions = false;
        self
    }

    /// Custom lightbox media renderer (`preview.imageRender`).
    pub fn image_render(mut self, f: impl Fn(&ImagePreviewCtx, &UiCtx) -> El + 'static) -> Self {
        self.image_render = Some(Rc::new(f));
        self
    }

    /// Custom lightbox bottom toolbar renderer (`preview.actionsRender` / `toolbarRender`).
    pub fn toolbar_render(mut self, f: impl Fn(&ImagePreviewCtx, &UiCtx) -> El + 'static) -> Self {
        self.toolbar_render = Some(Rc::new(f));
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

    /// Controlled preview visibility callback (`preview.onOpenChange`).
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s: rune::StateAccess<'_>, open, tx| {
            f(s.downcast::<S>(), open, tx)
        }));
        self
    }

    pub fn on_zoom<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(move |s: rune::StateAccess<'_>, z, tx| {
            f(s.downcast::<S>(), z, tx)
        }));
        self
    }

    pub fn on_rotate<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_rotate = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| {
            f(s.downcast::<S>(), d, tx)
        }));
        self
    }

    /// Replaces semantic part modifiers for this `AntImage`.
    pub fn parts(mut self, parts: PartModifiers<ImagePart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a root-level modifier on this `AntImage`.
    pub fn map_root(mut self, f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Appends a modifier targeting a specific [`ImagePart`].
    pub fn map_part(
        mut self,
        part: ImagePart,
        f: impl Fn(El, &crate::theme::AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();
        let thumb_key = format!("{}/thumb", self.key);

        if self.fallback {
            let thumb = col()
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
            let thumb = self.parts.apply_part(ImagePart::Thumb, thumb, theme);
            return self.parts.apply_root(thumb, theme);
        }

        if self.loading {
            if let Some(ph) = self.placeholder.take() {
                return self.build_placeholder_box(cx, &thumb_key, ph);
            }
        } else if let Some(ImagePlaceholder::Progress { percent, label }) = &self.placeholder {
            if self.src.is_empty() && self.title.is_empty() {
                return self.build_placeholder_box(
                    cx,
                    &thumb_key,
                    ImagePlaceholder::Progress {
                        percent: *percent,
                        label: label.clone(),
                    },
                );
            }
        }

        let snap = store
            .get::<ImageUiState>(scope, &self.key)
            .unwrap_or_default();
        let controlled_open =
            self.preview_open.is_some() || self.on_open.is_some() || self.on_open_change.is_some();
        let is_open = self.preview_enabled && self.preview_open.unwrap_or(snap.open);
        let mut transform = snap.transform;
        if self.on_zoom.is_some() || (!snap.interacted && (self.zoom - 1.0).abs() > 1e-4) {
            transform.scale = self.zoom;
        }
        if self.on_rotate.is_some() || (!snap.interacted && self.rotation.abs() > 1e-4) {
            transform.rotate = self.rotation;
        }

        let c1 = self.accent.unwrap_or(theme.primary.base);
        let c2 = self.accent_end.unwrap_or(theme.info.hover);
        let preview_lbl = self
            .preview_text
            .clone()
            .unwrap_or_else(|| locale.image.preview.clone());

        let mut thumb = build_thumb_surface(
            cx,
            &thumb_key,
            &self.title,
            &preview_lbl,
            self.width,
            self.height,
            c1,
            c2,
            self.preview_enabled,
            self.blur_thumb,
            self.custom_content.clone(),
        );

        if self.preview_enabled {
            if self.mask_enabled || self.cover.is_some() {
                let mut mask = match self.cover_placement {
                    ImageCoverPlacement::Center => col()
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center(),
                    ImageCoverPlacement::Top => col()
                        .pin(Some(0.0), Some(0.0), Some(0.0), None)
                        .py(8.0)
                        .center(),
                    ImageCoverPlacement::Bottom => col()
                        .pin(Some(0.0), None, Some(0.0), Some(0.0))
                        .py(8.0)
                        .center(),
                }
                .group_opacity(0.0, 1.0);
                if self.mask_enabled {
                    mask = mask.fill(rgba(0, 0, 0, if self.mask_blur { 0.36 } else { 0.30 }));
                    if self.mask_blur {
                        mask = mask.backdrop_blur(8.0);
                    }
                }
                let cover_el = match self.cover.clone() {
                    Some(slot) => slot.render_styled(cx, theme.font_base(), Color::WHITE),
                    None => row()
                        .center_y()
                        .gap(6.0)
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
                        ),
                };
                let cover_el = self.parts.apply_part(ImagePart::Cover, cover_el, theme);
                let mask = self.parts.apply_part(ImagePart::Mask, mask.child(cover_el), theme);
                thumb = thumb.child(mask);
            }
            thumb = thumb
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return();

            let open_change = self.on_open_change.clone();
            let user_open = self.on_open.clone();
            let st = store.clone();
            let sc = scope.to_owned();
            let k = self.key.clone();
            let init_zoom = self.zoom;
            let init_rot = self.rotation;
            thumb = thumb.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                if !controlled_open {
                    st.update(&sc, &k, ImageUiState::default, |state| {
                        state.open = true;
                        state.interacted = false;
                        state.transform = ImageTransform {
                            scale: init_zoom,
                            rotate: init_rot,
                            ..ImageTransform::default()
                        };
                    });
                }
                if let Some(oc) = &open_change {
                    oc(s.reborrow(), true, tx);
                }
                if let Some(oh) = &user_open {
                    oh.call(s, tx);
                }
            }));
        }

        if is_open {
            let st_cl = store.clone();
            let sc_cl = scope.to_owned();
            let k_cl = self.key.clone();
            let user_close = self.on_close.clone();
            let open_change = self.on_open_change.clone();
            let close_h = rune::TxHandler::from_erased(move |mut s, tx| {
                st_cl.update(&sc_cl, &k_cl, ImageUiState::default, |state| {
                    state.open = false;
                });
                if let Some(oc) = &open_change {
                    oc(s.reborrow(), false, tx);
                }
                if let Some(ch) = &user_close {
                    ch.call(s, tx);
                }
            });

            let item = PreviewImageItem {
                title: self.title.clone(),
                src: if self.src.is_empty() {
                    self.preview_src.clone().unwrap_or_else(|| self.title.clone())
                } else {
                    self.preview_src.clone().unwrap_or(self.src.clone())
                },
                alt: self.alt.clone(),
                width: self.width,
                height: self.height,
                accent: c1,
                accent_end: c2,
                custom_content: self.custom_content.clone(),
            };

            let modal = build_preview_modal(
                cx,
                &self.key,
                &thumb_key,
                &[item],
                0,
                transform,
                self.scale_step,
                self.min_scale,
                self.max_scale,
                self.show_actions,
                None,
                self.image_render.as_ref(),
                self.toolbar_render.as_ref(),
                None,
                None,
                self.on_zoom.clone(),
                self.on_rotate.clone(),
                close_h,
                None,
                &self.parts,
            );
            cx.push_modal(modal);
        }

        let thumb = self.parts.apply_part(ImagePart::Thumb, thumb, theme);
        self.parts.apply_root(thumb, theme)
    }

    fn build_placeholder_box(
        &self,
        cx: &UiCtx,
        thumb_key: &str,
        placeholder: ImagePlaceholder,
    ) -> El {
        let theme = cx.theme();
        let inner = match placeholder {
            ImagePlaceholder::Progress { percent, label } => {
                let p = percent.unwrap_or(0.0).clamp(0.0, 100.0);
                let ring = antd_primitives::circular_arc::build_circular_arc(
                    antd_primitives::circular_arc::CircularArcSpec {
                        size: 52.0,
                        stroke_width: 4.0,
                        start_rad: -std::f32::consts::FRAC_PI_2,
                        sweep_rad: std::f32::consts::TAU,
                        frac: p / 100.0,
                        success_frac: None,
                        cap: antd_primitives::circular_arc::ArcCap::Round,
                        steps: None,
                        trail_color: theme.color_fill_secondary,
                        active_color: theme.primary.base,
                        success_color: theme.success.base,
                        gradient_stops: None,
                    },
                );
                let mut box_el = col()
                    .center()
                    .gap(8.0)
                    .child(
                        el().size(52.0, 52.0)
                            .center()
                            .child(ring.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
                            .child(
                                text(format!("{:.0}%", p))
                                    .font(theme.font_sm())
                                    .color(theme.color_text),
                            ),
                    );
                if let Some(lbl) = label {
                    box_el = box_el.child(
                        text(lbl)
                            .font(theme.font_sm())
                            .color(theme.color_text_secondary),
                    );
                }
                box_el
            }
            ImagePlaceholder::Custom(slot) => slot.render_el(cx),
        };
        let box_el = col()
            .key(thumb_key)
            .role("status")
            .w(self.width)
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .fill(theme.color_fill_quaternary)
            .border(1.0, theme.color_border_secondary)
            .center()
            .child(inner);
        let box_el = self.parts.apply_part(ImagePart::Thumb, box_el, theme);
        self.parts.apply_root(box_el, theme)
    }
}

pub(crate) fn build_thumb_surface(
    cx: &UiCtx,
    thumb_key: &str,
    title: &str,
    preview_lbl: &str,
    width: f32,
    height: f32,
    c1: Color,
    c2: Color,
    preview_enabled: bool,
    blur_thumb: bool,
    custom_content: Option<Slot>,
) -> El {
    let theme = cx.theme();
    let mut thumb = col()
        .key(thumb_key)
        .role(if preview_enabled { "button" } else { "img" })
        .label(format!("{preview_lbl} {title}"))
        .w(width)
        .h(height)
        .radius(theme.border_radius_lg)
        .clip_rounded(theme.border_radius_lg)
        .linear_gradient(0.8, &[(0.0, c1), (1.0, c2)])
        .center()
        .gap(6.0);
    if let Some(content) = custom_content {
        thumb = thumb.child(content.render_el(cx));
    } else {
        thumb = thumb
            .child(
                AntIcon::new(&crate::icons::PICTURE)
                    .size(26.0)
                    .color(Color::WHITE)
                    .build(cx),
            )
            .child(text(title.to_owned()).font(theme.font_sm()).color(Color::WHITE));
    }
    if blur_thumb {
        thumb = thumb.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(rgba(255, 255, 255, 0.14))
                .backdrop_blur(6.0)
                .inert(),
        );
    }
    thumb
}
