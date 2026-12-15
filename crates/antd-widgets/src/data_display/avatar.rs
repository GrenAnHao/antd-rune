//! Ant Design `Avatar` and `AvatarGroup` (`Data Display`) with responsive sizes, fallback labels,
//! concentric ring overlap, `+N` overflow `Popover`, and `AvatarPart` overrides.

use rune::{Color, Cursor, El, el, row, text};

use crate::context::UiCtx;
use crate::data_display::popover::{Popover, PopoverTrigger};
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::Placement;

/// Semantic sub-part keys for customizing `Avatar` and `AvatarGroup`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AvatarPart {
    Root,
    Content,
    OverflowTrigger,
    OverflowContent,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarShape {
    #[default]
    Circle,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AvatarSize {
    Small,
    Default,
    Large,
    Custom(f32),
    Responsive {
        xs: f32,
        sm: f32,
        md: f32,
        lg: f32,
        xl: f32,
        xxl: f32,
    },
}

impl AvatarSize {
    pub(crate) fn resolve(self, theme: &AntTheme) -> f32 {
        match self {
            Self::Small => 24.0,
            Self::Default => 32.0,
            Self::Large => 40.0,
            Self::Custom(px) => px.max(16.0),
            Self::Responsive {
                xs,
                sm,
                md,
                lg,
                xl,
                xxl,
            } => {
                let w = theme.viewport_width;
                if w >= 1600.0 {
                    xxl
                } else if w >= 1200.0 {
                    xl
                } else if w >= 992.0 {
                    lg
                } else if w >= 768.0 {
                    md
                } else if w >= 576.0 {
                    sm
                } else {
                    xs
                }
                .max(16.0)
            }
        }
    }

    fn square_radius(self, px: f32, theme: &AntTheme) -> f32 {
        match self {
            Self::Small => theme.border_radius_sm,
            Self::Default => theme.border_radius,
            Self::Large => theme.border_radius_lg,
            Self::Custom(_) | Self::Responsive { .. } if px >= 40.0 => theme.border_radius_lg,
            Self::Custom(_) | Self::Responsive { .. } if px <= 24.0 => theme.border_radius_sm,
            Self::Custom(_) | Self::Responsive { .. } => theme.border_radius,
        }
    }

    fn icon_size(self, px: f32) -> f32 {
        match self {
            Self::Small => 14.0,
            Self::Default => 18.0,
            Self::Large => 24.0,
            Self::Custom(_) | Self::Responsive { .. } => (px * 0.54).clamp(12.0, 36.0),
        }
    }
}

/// Circular or square `Avatar` displaying text initials, fallback text, or a vector/custom icon.
pub struct Avatar {
    key: Option<String>,
    text_label: Option<String>,
    fallback_label: Option<String>,
    fallback: bool,
    icon: Option<IconSource>,
    pub(crate) shape: AvatarShape,
    pub(crate) size: AvatarSize,
    gap: f32,
    bg: Option<Color>,
    fg: Option<Color>,
    parts: PartModifiers<AvatarPart>,
}

impl Avatar {
    pub fn text(label: impl Into<String>) -> Self {
        Self {
            key: None,
            text_label: Some(label.into()),
            fallback_label: None,
            fallback: false,
            icon: None,
            shape: AvatarShape::Circle,
            size: AvatarSize::Default,
            gap: 4.0,
            bg: None,
            fg: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn icon(icon: impl Into<IconSource>) -> Self {
        Self {
            key: None,
            text_label: None,
            fallback_label: None,
            fallback: false,
            icon: Some(icon.into()),
            shape: AvatarShape::Circle,
            size: AvatarSize::Default,
            gap: 4.0,
            bg: None,
            fg: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Horizontal inset gap in pixels from avatar edges when auto-scaling text (official `gap`, default `4.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.clamp(0.0, 16.0);
        self
    }

    /// Marks broken-image fallback mode, displaying text initials cleanly (`avatar/demo/fallback.tsx`).
    pub fn fallback(mut self, failed: bool) -> Self {
        self.fallback = failed;
        self
    }

    pub fn fallback_text(mut self, label: impl Into<String>) -> Self {
        self.fallback = true;
        self.fallback_label = Some(label.into());
        self
    }

    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    pub fn fg(mut self, fg: Color) -> Self {
        self.fg = Some(fg);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<AvatarPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: AvatarPart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let px = self.size.resolve(theme);
        let radius = match self.shape {
            AvatarShape::Circle => px * 0.5,
            AvatarShape::Square => self.size.square_radius(px, theme),
        };
        let bg = self.bg.unwrap_or(theme.color_text_quaternary);
        let fg = self.fg.unwrap_or(theme.color_text_light_solid);

        let mut container = el().w(px).h(px).radius(radius).fill(bg).center();
        if let Some(key) = self.key {
            container = container.key(key);
        }

        let content = if !self.fallback && let Some(ic) = self.icon {
            AntIcon::new(ic)
                .size(self.size.icon_size(px))
                .color(fg)
                .build(cx)
        } else {
            let lbl = self
                .fallback_label
                .or(self.text_label)
                .unwrap_or_else(|| "U".into());
            let chars = lbl.chars().count();
            let base_sz = if px <= 24.0 {
                12.0
            } else if px <= 40.0 {
                theme.font_size
            } else {
                (px * 0.42).clamp(14.0, 22.0)
            };
            let avail = (px - self.gap * 2.0).max(8.0);
            let font_sz = if chars <= 1 {
                base_sz.min(avail)
            } else if chars == 2 {
                (base_sz * 0.88).min(avail / 1.25).clamp(9.0, 18.0)
            } else {
                (avail / (chars as f32 * 0.62)).clamp(8.5, base_sz * 0.85)
            };
            text(lbl)
                .font(rune::TextStyle::new(font_sz, 500.0).lh(px))
                .color(fg)
        };
        let content = self.parts.apply_part(AvatarPart::Content, content, theme);
        self.parts.apply_root(container.child(content), theme)
    }
}

/// Overlapping row of `Avatar`s (`Avatar.Group`) with concentric separator rings and `+N` overflow `Popover`.
pub struct AvatarGroup {
    key: Option<String>,
    avatars: Vec<Avatar>,
    max_count: Option<usize>,
    overflow_in_final: bool,
    size: AvatarSize,
    shape: Option<AvatarShape>,
    max_bg: Option<Color>,
    max_fg: Option<Color>,
    max_popover_trigger: PopoverTrigger,
    max_popover_placement: Placement,
    parts: PartModifiers<AvatarPart>,
}

impl AvatarGroup {
    pub fn new(avatars: Vec<Avatar>) -> Self {
        Self {
            key: None,
            avatars,
            max_count: None,
            overflow_in_final: false,
            size: AvatarSize::Default,
            shape: None,
            max_bg: None,
            max_fg: None,
            max_popover_trigger: PopoverTrigger::Hover,
            max_popover_placement: Placement::Top,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn max_count(mut self, max: usize) -> Self {
        self.max_count = Some(max.max(1));
        self
    }

    /// Mirrors Ant Design `max-count.tsx` `overflowInFinal`: keeps total rendered slots capped at `max_count` including `+N`.
    pub fn overflow_in_final(mut self, enabled: bool) -> Self {
        self.overflow_in_final = enabled;
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn max_colors(mut self, bg: Color, fg: Color) -> Self {
        self.max_bg = Some(bg);
        self.max_fg = Some(fg);
        self
    }

    pub fn max_popover_trigger(mut self, trigger: PopoverTrigger) -> Self {
        self.max_popover_trigger = trigger;
        self
    }

    pub fn max_popover_placement(mut self, placement: Placement) -> Self {
        self.max_popover_placement = placement;
        self
    }

    pub fn parts(mut self, parts: PartModifiers<AvatarPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn map_part(
        mut self,
        part: AvatarPart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    fn wrap_separator_ring(
        av_el: El,
        px: f32,
        shape: AvatarShape,
        size: AvatarSize,
        theme: &AntTheme,
    ) -> El {
        match shape {
            AvatarShape::Circle => {
                let outer = px + 3.0;
                el().w(outer)
                    .h(outer)
                    .radius(outer * 0.5)
                    .fill(theme.color_bg_container)
                    .center()
                    .child(av_el)
            }
            AvatarShape::Square => {
                let outer = px + 3.0;
                el().w(outer)
                    .h(outer)
                    .radius(size.square_radius(outer, theme))
                    .fill(theme.color_bg_container)
                    .center()
                    .child(av_el)
            }
        }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let total = self.avatars.len();
        let raw_limit = self.max_count.unwrap_or(total);
        let limit = if self.overflow_in_final && total > raw_limit {
            raw_limit.saturating_sub(1).max(1)
        } else {
            raw_limit
        };
        let visible = total.min(limit);
        let overflow = total.saturating_sub(limit);
        let size = self.size;
        let px = size.resolve(theme);
        let shape_override = self.shape;
        let grp_key = self.key.clone().unwrap_or_else(|| "avatar-group".into());

        let mut r = row().key(grp_key.clone()).w_fit().center_y();
        let mut iter = self.avatars.into_iter();
        for i in 0..visible {
            if let Some(mut av) = iter.next() {
                av.size = size;
                if let Some(sh) = shape_override {
                    av.shape = sh;
                }
                let sh = av.shape;
                let mut item = Self::wrap_separator_ring(av.build(cx), px, sh, size, theme);
                if i > 0 {
                    item = item.ml(-8.0);
                }
                r = r.child(item);
            }
        }

        if overflow > 0 {
            let mut extra = Avatar::text(format!("+{overflow}"))
                .key(format!("{grp_key}/overflow"))
                .size(size)
                .bg(self.max_bg.unwrap_or(theme.warning.bg_hover))
                .fg(self.max_fg.unwrap_or(theme.warning.active));
            let sh = shape_override.unwrap_or(AvatarShape::Circle);
            extra = extra.shape(sh);
            let trig_el = Self::wrap_separator_ring(extra.build(cx), px, sh, size, theme)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .ml(-8.0);
            let trig_el = self
                .parts
                .apply_part(AvatarPart::OverflowTrigger, trig_el, theme);

            let mut pop_row = row().gap(8.0).flex_wrap().center_y();
            for mut hidden in iter {
                hidden.size = size;
                if let Some(sh) = shape_override {
                    hidden.shape = sh;
                }
                pop_row = pop_row.child(hidden.build(cx));
            }
            let pop_content = self
                .parts
                .apply_part(AvatarPart::OverflowContent, pop_row, theme);

            let pop = Popover::new(format!("{grp_key}/pop"), trig_el, pop_content)
                .trigger_mode(self.max_popover_trigger)
                .placement(self.max_popover_placement)
                .build(cx);
            r = r.child(pop);
        }

        self.parts.apply_root(r, theme)
    }
}
