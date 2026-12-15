//! Ant Design `Skeleton` placeholder (`Skeleton`, `SkeletonAvatar`, `SkeletonButton`,
//! `SkeletonInput`, `SkeletonImage`, `SkeletonNode`) with 1.4s GPU shimmer animation.

use rune::{Color, Easing, El, LoopSpec, col, el, row};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Skeleton`] customizable via [`PartModifiers<SkeletonPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonPart {
    Root,
    Avatar,
    Title,
    Paragraph,
    Line,
}

/// Shape preset for `SkeletonAvatar` and `SkeletonButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonShape {
    #[default]
    Default,
    Circle,
    Square,
    Round,
}

fn shimmer_block(base: El, active: bool, theme: &AntTheme) -> El {
    let bar_c = theme.color_fill_secondary;
    if !(active && theme.motion) {
        return base.fill(bar_c);
    }
    let highlight_c = if theme.dark {
        Color::WHITE.alpha(0.11)
    } else {
        Color::BLACK.alpha(0.08)
    };
    let sweep = el()
        .w_full()
        .h_full()
        .linear_gradient(
            std::f32::consts::FRAC_PI_2,
            &[
                (0.0, Color::TRANSPARENT),
                (0.37, highlight_c),
                (0.63, Color::TRANSPARENT),
            ],
        )
        .looping(LoopSpec::slide(1.4, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT));
    base.fill(bar_c).clip_soft(0.0).child(sweep)
}

/// Ant Design `Skeleton` loading placeholder (`avatar`, `title`, `paragraph`, `rows`, `round`, `active`, `loading`).
pub struct Skeleton {
    key: Option<String>,
    loading: bool,
    active: bool,
    avatar: bool,
    avatar_shape: SkeletonShape,
    avatar_size: ComponentSize,
    title: bool,
    title_width: f32,
    paragraph: bool,
    rows: usize,
    round: bool,
    content: Option<El>,
    parts: PartModifiers<SkeletonPart>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            key: None,
            loading: true,
            active: true,
            avatar: false,
            avatar_shape: SkeletonShape::Circle,
            avatar_size: ComponentSize::Middle,
            title: true,
            title_width: 0.38,
            paragraph: true,
            rows: 3,
            round: false,
            content: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn avatar(mut self, avatar: bool) -> Self { self.avatar = avatar; self }
    pub fn avatar_shape(mut self, shape: SkeletonShape) -> Self { self.avatar_shape = shape; self }
    pub fn avatar_size(mut self, size: ComponentSize) -> Self { self.avatar_size = size; self }
    pub fn title(mut self, show: bool) -> Self { self.title = show; self }
    pub fn title_width(mut self, frac: f32) -> Self { self.title_width = frac.clamp(0.1, 1.0); self }
    pub fn paragraph(mut self, show: bool) -> Self { self.paragraph = show; self }
    pub fn rows(mut self, rows: usize) -> Self { self.rows = rows.clamp(1, 10); self }
    pub fn round(mut self, round: bool) -> Self { self.round = round; self }
    pub fn child(mut self, content: El) -> Self { self.content = Some(content); self }
    pub fn parts(mut self, parts: PartModifiers<SkeletonPart>) -> Self { self.parts = parts; self }
    pub fn map_part(mut self, part: SkeletonPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        if !self.loading {
            return self.content.unwrap_or_else(el);
        }
        let bar_r = if self.round { 8.0 } else { theme.border_radius_sm };
        let mut lines = col().grow(1.0).min_w(0.0).gap(16.0);
        if self.title {
            let title_bar = shimmer_block(
                el().w_frac(self.title_width).h(16.0).radius(bar_r),
                self.active,
                theme,
            );
            lines = lines.child(
                el().w_full()
                    .pb(8.0)
                    .child(self.parts.apply_part(SkeletonPart::Title, title_bar, theme)),
            );
        }
        if self.paragraph {
            for i in 0..self.rows {
                let bar = if self.rows > 1 && i + 1 == self.rows {
                    shimmer_block(el().w_frac(0.61).h(16.0).radius(bar_r), self.active, theme)
                } else {
                    shimmer_block(el().w_full().h(16.0).radius(bar_r), self.active, theme)
                };
                lines = lines.child(self.parts.apply_part(SkeletonPart::Line, bar, theme));
            }
        }
        let lines = self.parts.apply_part(SkeletonPart::Paragraph, lines, theme);
        let mut r = row().w_full().items_start().gap(16.0);
        if self.avatar {
            let av_sz = match self.avatar_size {
                ComponentSize::Small => 24.0,
                ComponentSize::Middle => 40.0,
                ComponentSize::Large => 48.0,
            };
            let av_r = match self.avatar_shape {
                SkeletonShape::Square => theme.border_radius_sm,
                _ => av_sz * 0.5,
            };
            let av = shimmer_block(el().w(av_sz).h(av_sz).radius(av_r), self.active, theme);
            r = r.child(self.parts.apply_part(SkeletonPart::Avatar, av, theme));
        }
        r = r.child(lines);
        if let Some(key) = self.key {
            r = r.key(key);
        }
        let root = self.parts.apply_part(SkeletonPart::Root, r, theme);
        self.parts.apply_root(root, theme)
    }
}

impl Default for Skeleton {
    fn default() -> Self { Self::new() }
}

/// Official `Skeleton.Avatar` standalone element placeholder.
pub struct SkeletonAvatar {
    key: Option<String>,
    active: bool,
    size: f32,
    shape: SkeletonShape,
}

impl SkeletonAvatar {
    pub fn new() -> Self {
        Self { key: None, active: false, size: 32.0, shape: SkeletonShape::Circle }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = match size {
            ComponentSize::Small => 24.0,
            ComponentSize::Middle => 32.0,
            ComponentSize::Large => 40.0,
        };
        self
    }
    pub fn size_px(mut self, px: f32) -> Self { self.size = px.max(16.0); self }
    pub fn shape(mut self, shape: SkeletonShape) -> Self { self.shape = shape; self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let r = match self.shape {
            SkeletonShape::Square => theme.border_radius_sm,
            _ => self.size * 0.5,
        };
        let mut out = shimmer_block(el().w(self.size).h(self.size).radius(r), self.active, theme);
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for SkeletonAvatar {
    fn default() -> Self { Self::new() }
}

/// Official `Skeleton.Button` standalone element placeholder.
pub struct SkeletonButton {
    key: Option<String>,
    active: bool,
    block: bool,
    size: ComponentSize,
    shape: SkeletonShape,
}

impl SkeletonButton {
    pub fn new() -> Self {
        Self {
            key: None,
            active: false,
            block: false,
            size: ComponentSize::Middle,
            shape: SkeletonShape::Default,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn shape(mut self, shape: SkeletonShape) -> Self { self.shape = shape; self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let h = theme.size_height(self.size);
        let r = match self.shape {
            SkeletonShape::Circle | SkeletonShape::Round => h * 0.5,
            SkeletonShape::Square | SkeletonShape::Default => theme.border_radius_sm,
        };
        let base = if self.block {
            el().w_full().h(h).radius(r)
        } else {
            let w = match self.shape {
                SkeletonShape::Circle | SkeletonShape::Square => h,
                _ => h * 2.0,
            };
            el().w(w).h(h).radius(r)
        };
        let mut out = shimmer_block(base, self.active, theme);
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for SkeletonButton {
    fn default() -> Self { Self::new() }
}

/// Official `Skeleton.Input` standalone element placeholder.
pub struct SkeletonInput {
    key: Option<String>,
    active: bool,
    block: bool,
    size: ComponentSize,
}

impl SkeletonInput {
    pub fn new() -> Self {
        Self { key: None, active: false, block: false, size: ComponentSize::Middle }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let h = theme.size_height(self.size);
        let base = if self.block {
            el().w_full().h(h).radius(theme.border_radius_sm)
        } else {
            el().w(h * 5.0).h(h).radius(theme.border_radius_sm)
        };
        let mut out = shimmer_block(base, self.active, theme);
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for SkeletonInput {
    fn default() -> Self { Self::new() }
}

/// Official `Skeleton.Image` standalone image placeholder (96×96 default with centered Picture glyph).
pub struct SkeletonImage {
    key: Option<String>,
    active: bool,
    width: f32,
    height: f32,
}

impl SkeletonImage {
    pub fn new() -> Self {
        Self { key: None, active: false, width: 96.0, height: 96.0 }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn size(mut self, w: f32, h: f32) -> Self { self.width = w.max(32.0); self.height = h.max(32.0); self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let ic_sz = (self.width.min(self.height) * 0.42).clamp(18.0, 48.0);
        let glyph = AntIcon::new(&crate::icons::PICTURE)
            .size(ic_sz)
            .color(theme.color_text_quaternary)
            .build(cx);
        let mut out = shimmer_block(
            el().w(self.width).h(self.height).radius(theme.border_radius_sm).center(),
            self.active,
            theme,
        )
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(glyph));
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for SkeletonImage {
    fn default() -> Self { Self::new() }
}

/// Official `Skeleton.Node` custom placeholder box.
pub struct SkeletonNode {
    key: Option<String>,
    active: bool,
    width: f32,
    height: f32,
    child: Option<El>,
}

impl SkeletonNode {
    pub fn new() -> Self {
        Self { key: None, active: false, width: 96.0, height: 96.0, child: None }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn size(mut self, w: f32, h: f32) -> Self { self.width = w.max(32.0); self.height = h.max(32.0); self }
    pub fn child(mut self, child: El) -> Self { self.child = Some(child); self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut out = shimmer_block(
            el().w(self.width).h(self.height).radius(theme.border_radius_sm).center(),
            self.active,
            theme,
        );
        if let Some(c) = self.child {
            out = out.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(c));
        }
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }
}

impl Default for SkeletonNode {
    fn default() -> Self { Self::new() }
}
