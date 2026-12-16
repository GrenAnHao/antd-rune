//! Ant Design `Watermark` overlay (`text` single/multi-line, `image` logo stamp via [`IconSource`],
//! `inherit` portal propagation to child `Modal`/`Drawer`, `gap`, `offset`, `rotate`, `opacity`,
//! `font_size`, `WatermarkPart`, strictly pointer-transparent).

use rune::{Color, El, col, el, row, text};

use crate::context::UiCtx;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;

/// Store key used by [`Watermark::build_scoped`] to propagate watermarks into nested portals
/// (`Modal`, `Drawer`) when `inherit == true` (`watermark/demo/portal.tsx`).
pub(crate) const WATERMARK_INHERIT_KEY: &str = "__antd_watermark_inherit";

/// Semantic sub-parts of [`Watermark`] customizable via [`PartModifiers<WatermarkPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WatermarkPart {
    Root,
    Content,
    Overlay,
    Stamp,
}

/// Clonable watermark grid configuration shared between [`Watermark`] and inherited portals.
#[derive(Clone, Debug)]
pub struct WatermarkSpec {
    pub lines: Vec<String>,
    pub image: Option<IconSource>,
    pub image_width: f32,
    pub image_height: f32,
    pub gap_x: f32,
    pub gap_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub rotate_deg: f32,
    pub opacity: f32,
    pub font_size: f32,
    pub color: Option<Color>,
    pub inherit: bool,
}

impl Default for WatermarkSpec {
    fn default() -> Self {
        Self {
            lines: vec!["Ant Design".into()],
            image: None,
            image_width: 120.0,
            image_height: 36.0,
            gap_x: 100.0,
            gap_y: 100.0,
            offset_x: 20.0,
            offset_y: 28.0,
            rotate_deg: -22.0,
            opacity: 0.15,
            font_size: 16.0,
            color: None,
            inherit: true,
        }
    }
}

impl WatermarkSpec {
    /// Builds the pointer-transparent, screen-reader-hidden tiled watermark overlay layer.
    pub fn build_overlay(&self, cx: &UiCtx, parts: &PartModifiers<WatermarkPart>) -> El {
        let theme = cx.theme();
        let fg = self
            .color
            .unwrap_or_else(|| theme.color_text.alpha(self.opacity));
        let tilt = self.rotate_deg.to_radians();
        let font = rune::TextStyle::new(self.font_size, 400.0);

        let mut grid = col()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .gap(self.gap_y)
            .pl(self.offset_x)
            .pt(self.offset_y)
            .clip_soft(0.0);

        for r in 0..6 {
            let mut row_el = row().w_full().gap(self.gap_x);
            if r % 2 == 1 {
                row_el = row_el.pl(self.gap_x * 0.55);
            }
            for _ in 0..6 {
                let stamp = if let Some(ref img) = self.image {
                    let img_sz = self.image_height.max(16.0);
                    let base_fg = self.color.unwrap_or(theme.color_text);
                    let mut st = col().items_center().gap(2.0).rotate(tilt);
                    st = st.child(
                        el().w(self.image_width)
                            .h(self.image_height)
                            .center()
                            .opacity(self.opacity.clamp(0.05, 1.0))
                            .child(img.render(cx, img_sz, base_fg)),
                    );
                    if !self.lines.is_empty() && !(self.lines.len() == 1 && self.lines[0].is_empty()) {
                        for ln in &self.lines {
                            if !ln.is_empty() {
                                st = st.child(
                                    text(ln.clone())
                                        .font(rune::TextStyle::new((self.font_size - 2.0).max(10.0), 400.0))
                                        .color(fg),
                                );
                            }
                        }
                    }
                    st
                } else if self.lines.len() == 1 {
                    text(self.lines[0].clone()).font(font).color(fg).rotate(tilt)
                } else {
                    let mut st = col().items_center().gap(2.0).rotate(tilt);
                    for (idx, ln) in self.lines.iter().enumerate() {
                        let ln_font = if idx == 0 {
                            font
                        } else {
                            rune::TextStyle::new((self.font_size - 2.0).max(10.0), 400.0)
                        };
                        st = st.child(text(ln.clone()).font(ln_font).color(fg));
                    }
                    st
                };
                row_el = row_el.child(parts.apply_part(WatermarkPart::Stamp, stamp, theme));
            }
            grid = grid.child(row_el);
        }
        parts.apply_part(WatermarkPart::Overlay, grid, theme)
    }
}

/// Resolves an inherited [`WatermarkSpec`] registered in the active `UiCtx` scope (if any).
pub(crate) fn inherited_watermark(cx: &UiCtx) -> Option<WatermarkSpec> {
    cx.store()
        .get::<WatermarkSpec>(cx.scope(), WATERMARK_INHERIT_KEY)
        .filter(|spec| spec.inherit)
}

/// Non-interactive tiled `Watermark` overlay (single/multi-line, `image` logo stamp, portal
/// `inherit`, custom `rotate`, `opacity`, `font_size`, `color`, `gap`, `offset`, strictly pointer-transparent).
pub struct Watermark {
    key: Option<String>,
    spec: WatermarkSpec,
    content: El,
    parts: PartModifiers<WatermarkPart>,
}

impl Watermark {
    pub fn new(text_label: impl Into<String>, content: El) -> Self {
        let mut spec = WatermarkSpec::default();
        spec.lines = vec![text_label.into()];
        Self {
            key: None,
            spec,
            content,
            parts: PartModifiers::new(),
        }
    }

    pub fn multi_line<I, S>(lines: I, content: El) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let collected: Vec<String> = lines.into_iter().map(Into::into).collect();
        let mut wm = Self::new("", content);
        wm.spec.lines = if collected.is_empty() {
            vec!["Ant Design".into()]
        } else {
            collected
        };
        wm
    }

    /// Creates an image/logo watermark (`watermark/demo/image.tsx`) using an [`IconSource`].
    pub fn with_image(
        image: impl Into<IconSource>,
        width: f32,
        height: f32,
        content: El,
    ) -> Self {
        let mut wm = Self::new("", content);
        wm.spec.image = Some(image.into());
        wm.spec.image_width = width.max(24.0);
        wm.spec.image_height = height.max(16.0);
        wm.spec.lines.clear();
        wm
    }

    /// Creates an image watermark using the official bundled Ant Design logo SVG (`ANT_LOGO`).
    pub fn brand_logo(width: f32, height: f32, content: El) -> Self {
        let logo = IconSource::Custom(std::rc::Rc::new(|_cx, sz, fg| {
            row()
                .gap(6.0)
                .center_y()
                .child(rune::icon(&crate::icons::ANT_LOGO, sz))
                .child(
                    text("Ant Design")
                        .font(rune::TextStyle::new((sz * 0.65).max(12.0), 600.0))
                        .color(fg),
                )
        }));
        Self::with_image(logo, width, height, content)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }

    pub fn lines<I, S>(mut self, lines: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let collected: Vec<String> = lines.into_iter().map(Into::into).collect();
        if !collected.is_empty() {
            self.spec.lines = collected;
        }
        self
    }

    /// Attaches a custom image/logo [`IconSource`] to the watermark stamps.
    pub fn image(mut self, image: impl Into<IconSource>, width: f32, height: f32) -> Self {
        self.spec.image = Some(image.into());
        self.spec.image_width = width.max(24.0);
        self.spec.image_height = height.max(16.0);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        let g = gap.max(40.0);
        self.spec.gap_x = g;
        self.spec.gap_y = g * 0.65;
        self
    }

    pub fn gap_xy(mut self, gx: f32, gy: f32) -> Self {
        self.spec.gap_x = gx.max(32.0);
        self.spec.gap_y = gy.max(32.0);
        self
    }

    pub fn offset(mut self, ox: f32, oy: f32) -> Self {
        self.spec.offset_x = ox.max(0.0);
        self.spec.offset_y = oy.max(0.0);
        self
    }

    pub fn rotate(mut self, degrees: f32) -> Self { self.spec.rotate_deg = degrees.clamp(-180.0, 180.0); self }
    pub fn opacity(mut self, alpha: f32) -> Self { self.spec.opacity = alpha.clamp(0.02, 1.0); self }
    pub fn font_size(mut self, size: f32) -> Self { self.spec.font_size = size.clamp(10.0, 36.0); self }
    pub fn color(mut self, color: Color) -> Self { self.spec.color = Some(color); self }

    /// Controls whether descendant portals (`Modal`, `Drawer`) inherit this watermark (`true` by
    /// default, matching Ant Design `watermark/demo/portal.tsx`).
    pub fn inherit(mut self, inherit: bool) -> Self { self.spec.inherit = inherit; self }

    pub fn parts(mut self, parts: PartModifiers<WatermarkPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_part(mut self, part: WatermarkPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Builds `Watermark` around `build_content(&scoped_cx)`, propagating `inherit` state via
    /// `WidgetStore` so `Modal`/`Drawer` opened inside `build_content` inherit the watermark
    /// when `inherit == true` (`watermark/demo/portal.tsx`).
    pub fn build_scoped(mut self, cx: &UiCtx, build_content: impl FnOnce(&UiCtx) -> El) -> El {
        let scope_name = self
            .key
            .as_deref()
            .map_or_else(|| "wm-scope".to_owned(), |k| format!("{k}/wm"));
        let scoped_cx = cx.with_scope(&scope_name);
        if self.spec.inherit {
            scoped_cx
                .store()
                .set(scoped_cx.scope(), WATERMARK_INHERIT_KEY, self.spec.clone());
        } else {
            scoped_cx
                .store()
                .remove::<WatermarkSpec>(scoped_cx.scope(), WATERMARK_INHERIT_KEY);
        }
        self.content = build_content(&scoped_cx);
        self.build(&scoped_cx)
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let grid = self.spec.build_overlay(cx, &self.parts);
        let content_el = self.parts.apply_part(WatermarkPart::Content, self.content, theme);
        let mut wrap = col()
            .w_full()
            .clip_soft(0.0)
            .child(content_el)
            .child(grid);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        let root = self.parts.apply_part(WatermarkPart::Root, wrap, theme);
        self.parts.apply_root(root, theme)
    }
}
