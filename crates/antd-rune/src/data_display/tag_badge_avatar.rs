//! Ant Design `Avatar`, `AvatarGroup`, `Badge`, `BadgeRibbon`, `Tag`, and `CheckableTag` (`Data Display`).

use rune::{Color, Cursor, El, LoopSpec, Tx, el, row, text};
use rune_headless::Acts;

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{PresetColor, mix};

// ─────────────────────────────────────────────────────────────────────────────
// Avatar & AvatarGroup
// ─────────────────────────────────────────────────────────────────────────────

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
}

impl AvatarSize {
    fn resolve(self) -> f32 {
        match self {
            Self::Small => 24.0,
            Self::Default => 32.0,
            Self::Large => 40.0,
            Self::Custom(px) => px.max(16.0),
        }
    }

    fn square_radius(self, theme: &AntTheme) -> f32 {
        match self {
            Self::Small => theme.border_radius_sm,
            Self::Default => theme.border_radius,
            Self::Large => theme.border_radius_lg,
            Self::Custom(_) => theme.border_radius,
        }
    }

    fn icon_size(self) -> f32 {
        match self {
            Self::Small => 14.0,
            Self::Default => 18.0,
            Self::Large => 24.0,
            Self::Custom(px) => (px * 0.54).clamp(12.0, 36.0),
        }
    }
}

/// Circular or square `Avatar` displaying text initials or a vector icon.
pub struct Avatar {
    key: Option<String>,
    text_label: Option<String>,
    icon: Option<&'static rune::Icon>,
    shape: AvatarShape,
    size: AvatarSize,
    bg: Option<Color>,
    fg: Option<Color>,
}

impl Avatar {
    pub fn text(label: impl Into<String>) -> Self {
        Self {
            key: None,
            text_label: Some(label.into()),
            icon: None,
            shape: AvatarShape::Circle,
            size: AvatarSize::Default,
            bg: None,
            fg: None,
        }
    }

    pub fn icon(icon: &'static rune::Icon) -> Self {
        Self {
            key: None,
            text_label: None,
            icon: Some(icon),
            shape: AvatarShape::Circle,
            size: AvatarSize::Default,
            bg: None,
            fg: None,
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

    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    pub fn fg(mut self, fg: Color) -> Self {
        self.fg = Some(fg);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let px = self.size.resolve();
        let radius = match self.shape {
            AvatarShape::Circle => px * 0.5,
            AvatarShape::Square => self.size.square_radius(theme),
        };
        let bg = self.bg.unwrap_or(theme.color_text_quaternary);
        let fg = self.fg.unwrap_or(theme.color_text_light_solid);

        let mut container = el()
            .w(px)
            .h(px)
            .radius(radius)
            .fill(bg)
            .center();
        if let Some(key) = self.key {
            container = container.key(key);
        }

        if let Some(ic) = self.icon {
            container.child(AntIcon::new(ic).size(self.size.icon_size()).color(fg).build(theme))
        } else {
            let lbl = self.text_label.unwrap_or_else(|| "U".into());
            let chars = lbl.chars().count();
            let base_sz = if px <= 24.0 {
                12.0
            } else if px <= 40.0 {
                theme.font_size
            } else {
                (px * 0.42).clamp(14.0, 22.0)
            };
            let font_sz = if chars <= 1 {
                base_sz
            } else if chars == 2 {
                (base_sz * 0.88).clamp(10.0, 18.0)
            } else {
                ((px - 6.0) / (chars as f32 * 0.62)).clamp(9.0, base_sz * 0.82)
            };
            container.child(
                text(lbl)
                    .font(rune::TextStyle::new(font_sz, 500.0).lh(px))
                    .color(fg),
            )
        }
    }
}

/// Overlapping row of `Avatar`s (`Avatar.Group`) with optional `+N` overflow counter.
pub struct AvatarGroup {
    key: Option<String>,
    avatars: Vec<Avatar>,
    max_count: Option<usize>,
    size: AvatarSize,
}

impl AvatarGroup {
    pub fn new(avatars: Vec<Avatar>) -> Self {
        Self {
            key: None,
            avatars,
            max_count: None,
            size: AvatarSize::Default,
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

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let total = self.avatars.len();
        let limit = self.max_count.unwrap_or(total);
        let visible = total.min(limit);
        let overflow = total.saturating_sub(limit);
        let size = self.size;

        let mut r = row().w_fit().center_y();
        if let Some(key) = self.key {
            r = r.key(key);
        }

        for (i, mut av) in self.avatars.into_iter().take(visible).enumerate() {
            av.size = size;
            let mut item = av.build(theme).border(1.5, theme.color_bg_container);
            if i > 0 {
                item = item.ml(-8.0);
            }
            r = r.child(item);
        }

        if overflow > 0 {
            let extra = Avatar::text(format!("+{overflow}"))
                .size(size)
                .bg(theme.warning.bg_hover)
                .fg(theme.warning.active)
                .build(theme)
                .border(1.5, theme.color_bg_container)
                .ml(-8.0);
            r = r.child(extra);
        }
        r
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Badge & BadgeRibbon
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeStatus {
    Success,
    Processing,
    Default,
    Error,
    Warning,
}

impl BadgeStatus {
    fn color(self, theme: &AntTheme) -> Color {
        match self {
            Self::Success => theme.success.base,
            Self::Processing => theme.primary.base,
            Self::Default => theme.color_text_quaternary,
            Self::Error => theme.error.base,
            Self::Warning => theme.warning.base,
        }
    }
}

/// `Badge`: numeric/dot overlay on a child element, or standalone status dot + label.
pub struct Badge {
    key: Option<String>,
    count: Option<u32>,
    overflow_count: u32,
    show_zero: bool,
    dot: bool,
    color: Option<Color>,
    status: Option<BadgeStatus>,
    status_text: Option<String>,
    child: Option<El>,
}

impl Badge {
    pub fn count(count: u32, child: El) -> Self {
        Self {
            key: None,
            count: Some(count),
            overflow_count: 99,
            show_zero: false,
            dot: false,
            color: None,
            status: None,
            status_text: None,
            child: Some(child),
        }
    }

    pub fn dot(child: El) -> Self {
        Self {
            key: None,
            count: None,
            overflow_count: 99,
            show_zero: false,
            dot: true,
            color: None,
            status: None,
            status_text: None,
            child: Some(child),
        }
    }

    pub fn status(status: BadgeStatus, label: impl Into<String>) -> Self {
        Self {
            key: None,
            count: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            color: None,
            status: Some(status),
            status_text: Some(label.into()),
            child: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn overflow_count(mut self, max: u32) -> Self {
        self.overflow_count = max;
        self
    }

    pub fn show_zero(mut self, show: bool) -> Self {
        self.show_zero = show;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        if let Some(status) = self.status {
            let dot_c = self.color.unwrap_or_else(|| status.color(theme));
            let mut r = row().w_fit().center_y().gap(8.0);
            if let Some(key) = self.key {
                r = r.key(key);
            }
            let dot = if status == BadgeStatus::Processing {
                let core = el().w(6.0).h(6.0).radius(3.0).fill(dot_c);
                let mut ring = el()
                    .w(12.0)
                    .h(12.0)
                    .radius(6.0)
                    .fill(dot_c.alpha(0.18))
                    .border(1.0, dot_c)
                    .pin(Some(-3.0), Some(-3.0), None, None);
                if theme.motion {
                    ring = ring.looping(LoopSpec::opacity(1.2, 0.0, 0.05, 0.8));
                }
                el().w(6.0).h(6.0).center().child(ring).child(core)
            } else {
                el().w(6.0).h(6.0).radius(3.0).fill(dot_c)
            };
            r = r.child(dot);
            if let Some(lbl) = self.status_text {
                r = r.child(
                    text(lbl)
                        .font(theme.font_base())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22)),
                );
            }
            return r;
        }

        let badge_bg = self.color.unwrap_or(theme.error.base);
        let child = self.child.unwrap_or_else(el);
        let mut wrap = el().w_fit().h_fit().child(child);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }

        if self.dot {
            let dot_el = el()
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .pin(None, Some(-3.0), Some(-3.0), None);
            return wrap.child(dot_el);
        }

        if let Some(cnt) = self.count {
            if cnt == 0 && !self.show_zero {
                return wrap;
            }
            let display = if cnt > self.overflow_count {
                format!("{}+", self.overflow_count)
            } else {
                cnt.to_string()
            };
            let pill = el()
                .h(20.0)
                .min_w(20.0)
                .px(if display.len() > 1 { 6.0 } else { 0.0 })
                .radius(10.0)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .center()
                .pin(None, Some(-8.0), Some(-8.0), None)
                .child(
                    text(display)
                        .font(rune::TextStyle::new(12.0, 400.0).lh(20.0))
                        .color(theme.color_text_light_solid),
                );
            wrap = wrap.child(pill);
        }
        wrap
    }
}

/// Corner ribbon overlay (`Badge.Ribbon`) wrapping a card or panel.
pub struct BadgeRibbon {
    text: String,
    color: Option<Color>,
    child: El,
}

impl BadgeRibbon {
    pub fn new(text: impl Into<String>, child: El) -> Self {
        Self {
            text: text.into(),
            color: None,
            child,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let bg = self.color.unwrap_or(theme.primary.base);
        let corner = el()
            .w(4.0)
            .h(4.0)
            .corners([0.0, 0.0, 4.0, 0.0])
            .fill(mix(Color::BLACK, bg, 0.35))
            .pin(None, Some(30.0), Some(-4.0), None);
        let ribbon = el()
            .px(8.0)
            .h(22.0)
            .center()
            .corners([theme.border_radius_sm, theme.border_radius_sm, 0.0, theme.border_radius_sm])
            .fill(bg)
            .pin(None, Some(8.0), Some(-4.0), None)
            .child(text(self.text).font(theme.font_sm()).color(theme.color_text_light_solid));
        el().w_full().child(self.child).child(corner).child(ribbon)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tag & CheckableTag
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TagColor {
    #[default]
    Default,
    Success,
    Processing,
    Warning,
    Error,
    Preset(PresetColor),
    Custom(Color),
}

/// Ant Design categorical `Tag` supporting 13 presets, semantic statuses, icons, and close `×`.
pub struct Tag {
    key: Option<String>,
    label: String,
    color: TagColor,
    bordered: bool,
    solid: bool,
    block: bool,
    icon: Option<&'static rune::Icon>,
    on_close: Option<rune::TxHandler>,
}

impl Tag {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            color: TagColor::Default,
            bordered: true,
            solid: false,
            block: false,
            icon: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn color(mut self, color: TagColor) -> Self {
        self.color = color;
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.color = TagColor::Preset(preset);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let ramp_fg = |ramp: &crate::theme::ColorRamp| {
            if theme.dark { ramp.text } else { ramp.steps[6] }
        };
        let (bg, border_c, fg) = match self.color {
            TagColor::Default => {
                if self.solid {
                    (theme.color_text, theme.color_text, theme.color_bg_container)
                } else if self.bordered {
                    (theme.color_fill_quaternary, theme.color_border, theme.color_text)
                } else {
                    (theme.color_fill_tertiary, Color::TRANSPARENT, theme.color_text)
                }
            }
            TagColor::Success => {
                if self.solid {
                    (theme.success.base, theme.success.base, theme.color_text_light_solid)
                } else {
                    (theme.success.bg, theme.success.border, ramp_fg(&theme.success))
                }
            }
            TagColor::Processing => {
                if self.solid {
                    (theme.info.base, theme.info.base, theme.color_text_light_solid)
                } else {
                    (theme.info.bg, theme.info.border, ramp_fg(&theme.info))
                }
            }
            TagColor::Warning => {
                if self.solid {
                    (theme.warning.base, theme.warning.base, theme.color_text_light_solid)
                } else {
                    (theme.warning.bg, theme.warning.border, ramp_fg(&theme.warning))
                }
            }
            TagColor::Error => {
                if self.solid {
                    (theme.error.base, theme.error.base, theme.color_text_light_solid)
                } else {
                    (theme.error.bg, theme.error.border, ramp_fg(&theme.error))
                }
            }
            TagColor::Preset(p) => {
                let ramp = theme.preset(p);
                if self.solid {
                    (ramp.base, ramp.base, theme.color_text_light_solid)
                } else {
                    (ramp.bg, ramp.border, ramp_fg(&ramp))
                }
            }
            TagColor::Custom(c) => (c, c, theme.color_text_light_solid),
        };

        let mut tag = row()
            .px(7.0)
            .h(22.0)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(bg);
        if self.block {
            tag = tag.w_full();
        } else {
            tag = tag.w_fit();
        }
        if let Some(key) = &self.key {
            tag = tag.key(key.clone());
        }
        if self.bordered && !self.solid {
            tag = tag.border(1.0, border_c).border_layout();
        }
        if let Some(ic) = self.icon {
            tag = tag.child(AntIcon::new(ic).size(12.0).color(fg).build(theme));
        }
        tag = tag.child(text(self.label).font(theme.font_sm()).color(fg));

        if let Some(close_h) = self.on_close {
            let is_solid_style = self.solid || matches!(self.color, TagColor::Custom(_));
            let close_fg = if matches!(self.color, TagColor::Default) && !is_solid_style {
                theme.color_text_tertiary
            } else {
                fg.alpha(0.75)
            };
            let close_hover_fg = if matches!(self.color, TagColor::Default) && !is_solid_style {
                theme.color_text
            } else {
                fg
            };
            let close_hover_bg = if is_solid_style {
                Color::WHITE.alpha(0.18)
            } else {
                theme.color_fill_secondary
            };
            let x = el()
                .key(format!("{}-close", self.key.as_deref().unwrap_or("tag")))
                .role("button")
                .label("Close tag")
                .w(14.0)
                .h(14.0)
                .radius(theme.border_radius_xs)
                .center()
                .hover_group_pointer()
                .hover_fill(close_hover_bg)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(close_h)
                .child(
                    AntIcon::new(&crate::icons::CLOSE)
                        .size(10.0)
                        .color(close_fg)
                        .group_color(close_hover_fg)
                        .build(theme),
                );
            tag = tag.child(x);
        }
        tag
    }
}

/// Interactive toggleable pill (`Tag.CheckableTag`).
pub struct CheckableTag {
    key: String,
    label: String,
    checked: bool,
    acts: Acts,
}

impl CheckableTag {
    pub fn new(key: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            checked,
            acts: Acts::new(),
        }
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let (bg, fg) = if self.checked {
            (theme.primary.base, theme.components.button_primary_color)
        } else {
            (Color::TRANSPARENT, theme.color_text)
        };
        let t = el()
            .key(self.key)
            .role("checkbox")
            .label(self.label.clone())
            .checked(self.checked)
            .w_fit()
            .px(7.0)
            .h(22.0)
            .center()
            .radius(theme.border_radius_sm)
            .fill(bg)
            .hover_group_pointer()
            .hover_fill(if self.checked { theme.primary.hover } else { theme.color_fill_secondary })
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(
                text(self.label)
                    .font(theme.font_sm())
                    .color(fg)
                    .group_color(if self.checked { fg } else { theme.primary.base }),
            );
        self.acts.apply(t, true)
    }
}
