//! Ant Design `Avatar`, `AvatarGroup`, `Badge`, and `BadgeRibbon` (`Data Display`).

use rune::{Color, El, LoopSpec, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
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
            Self::Custom(px) if px >= 40.0 => theme.border_radius_lg,
            Self::Custom(px) if px <= 24.0 => theme.border_radius_sm,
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

/// Circular or square `Avatar` displaying text initials or a vector/custom icon.
pub struct Avatar {
    key: Option<String>,
    text_label: Option<String>,
    icon: Option<IconSource>,
    shape: AvatarShape,
    size: AvatarSize,
    gap: f32,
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
            gap: 4.0,
            bg: None,
            fg: None,
        }
    }

    pub fn icon(icon: impl Into<IconSource>) -> Self {
        Self {
            key: None,
            text_label: None,
            icon: Some(icon.into()),
            shape: AvatarShape::Circle,
            size: AvatarSize::Default,
            gap: 4.0,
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

    /// Horizontal inset gap in pixels from avatar edges when auto-scaling text (official `gap`, default `4.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.clamp(0.0, 16.0);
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let px = self.size.resolve();
        let radius = match self.shape {
            AvatarShape::Circle => px * 0.5,
            AvatarShape::Square => self.size.square_radius(theme),
        };
        let bg = self.bg.unwrap_or(theme.color_text_quaternary);
        let fg = self.fg.unwrap_or(theme.color_text_light_solid);

        let mut container = el().w(px).h(px).radius(radius).fill(bg).center();
        if let Some(key) = self.key {
            container = container.key(key);
        }

        if let Some(ic) = self.icon {
            container.child(AntIcon::new(ic).size(self.size.icon_size()).color(fg).build(cx))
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
            let avail = (px - self.gap * 2.0).max(8.0);
            let font_sz = if chars <= 1 {
                base_sz.min(avail)
            } else if chars == 2 {
                (base_sz * 0.88).min(avail / 1.25).clamp(9.0, 18.0)
            } else {
                (avail / (chars as f32 * 0.62)).clamp(8.5, base_sz * 0.85)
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
    shape: Option<AvatarShape>,
    max_bg: Option<Color>,
    max_fg: Option<Color>,
}

impl AvatarGroup {
    pub fn new(avatars: Vec<Avatar>) -> Self {
        Self {
            key: None,
            avatars,
            max_count: None,
            size: AvatarSize::Default,
            shape: None,
            max_bg: None,
            max_fg: None,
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

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    pub fn max_colors(mut self, bg: Color, fg: Color) -> Self {
        self.max_bg = Some(bg);
        self.max_fg = Some(fg);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let total = self.avatars.len();
        let limit = self.max_count.unwrap_or(total);
        let visible = total.min(limit);
        let overflow = total.saturating_sub(limit);
        let size = self.size;
        let shape_override = self.shape;

        let mut r = row().w_fit().center_y();
        if let Some(key) = self.key {
            r = r.key(key);
        }

        for (i, mut av) in self.avatars.into_iter().take(visible).enumerate() {
            av.size = size;
            if let Some(sh) = shape_override {
                av.shape = sh;
            }
            let mut item = av.build(cx).border(1.5, theme.color_bg_container);
            if i > 0 {
                item = item.ml(-8.0);
            }
            r = r.child(item);
        }

        if overflow > 0 {
            let mut extra = Avatar::text(format!("+{overflow}"))
                .size(size)
                .bg(self.max_bg.unwrap_or(theme.warning.bg_hover))
                .fg(self.max_fg.unwrap_or(theme.warning.active));
            if let Some(sh) = shape_override {
                extra = extra.shape(sh);
            }
            let extra_el = extra
                .build(cx)
                .border(1.5, theme.color_bg_container)
                .ml(-8.0);
            r = r.child(extra_el);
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

/// Ant Design `Badge` count pill size (`Default` = 20px, `Small` = 14px).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeSize {
    #[default]
    Default,
    Small,
}

/// `Badge`: numeric/dot/icon overlay on a child element, standalone count badge, or status dot + label.
pub struct Badge {
    key: Option<String>,
    count: Option<u32>,
    count_icon: Option<IconSource>,
    overflow_count: u32,
    show_zero: bool,
    dot: bool,
    size: BadgeSize,
    offset: (f32, f32),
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
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: None,
            status_text: None,
            child: Some(child),
        }
    }

    /// Standalone numeric badge with no wrapped child (`badge/demo/no-wrapper.tsx`).
    pub fn standalone(count: u32) -> Self {
        Self {
            key: None,
            count: Some(count),
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: None,
            status_text: None,
            child: None,
        }
    }

    pub fn dot(child: El) -> Self {
        Self {
            key: None,
            count: None,
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: true,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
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
            count_icon: None,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            size: BadgeSize::Default,
            offset: (0.0, 0.0),
            color: None,
            status: Some(status),
            status_text: Some(label.into()),
            child: None,
        }
    }

    /// Colorful preset status dot + label (`badge/demo/colorful.tsx`).
    pub fn preset_status(preset: PresetColor, label: impl Into<String>) -> Self {
        Self::status(BadgeStatus::Default, label).color(preset.seed())
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Renders a custom icon in place of the numeric badge count (e.g., `ClockCircleOutlined`).
    pub fn count_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.count_icon = Some(icon.into());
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

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    /// Custom `(dx, dy)` offset for overlaid count/dot indicator (`badge/demo/offset.tsx`).
    pub fn offset(mut self, dx: f32, dy: f32) -> Self {
        self.offset = (dx, dy);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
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
                    .fill(dot_c.alpha(0.28))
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
        let (pill_h, pill_font, pill_px) = match self.size {
            BadgeSize::Default => (20.0, 12.0, 6.0),
            BadgeSize::Small => (14.0, 11.0, 4.0),
        };

        // Standalone count badge (no wrapped child)
        if self.child.is_none() {
            let Some(cnt) = self.count else {
                return el().w_fit().h_fit();
            };
            if cnt == 0 && !self.show_zero {
                return el().w_fit().h_fit();
            }
            let display = if cnt > self.overflow_count {
                format!("{}+", self.overflow_count)
            } else {
                cnt.to_string()
            };
            let mut pill = el()
                .w_fit()
                .h(pill_h)
                .min_w(pill_h)
                .px(if display.len() > 1 { pill_px } else { 0.0 })
                .radius(pill_h * 0.5)
                .fill(badge_bg)
                .center()
                .child(
                    text(display)
                        .font(rune::TextStyle::new(pill_font, 400.0).lh(pill_h))
                        .color(theme.color_text_light_solid),
                );
            if let Some(key) = self.key {
                pill = pill.key(key);
            }
            return pill;
        }

        let child = self.child.unwrap_or_else(el);
        let mut wrap = el().w_fit().h_fit().child(child);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }

        let (dx, dy) = self.offset;
        if let Some(ic) = self.count_icon {
            let ic_sz = match self.size {
                BadgeSize::Default => 16.0,
                BadgeSize::Small => 12.0,
            };
            let pin_off = -(ic_sz * 0.45);
            let badge_ic = AntIcon::new(ic)
                .size(ic_sz)
                .color(badge_bg)
                .build(cx)
                .pin(None, Some(pin_off + dy), Some(pin_off - dx), None);
            return wrap.child(badge_ic);
        }
        if self.dot {
            let dot_el = el()
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .pin(None, Some(-3.0 + dy), Some(-3.0 - dx), None);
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
            let pin_off = -(pill_h * 0.4);
            let pill = el()
                .h(pill_h)
                .min_w(pill_h)
                .px(if display.len() > 1 { pill_px } else { 0.0 })
                .radius(pill_h * 0.5)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .center()
                .pin(None, Some(pin_off + dy), Some(pin_off - dx), None)
                .child(
                    text(display)
                        .font(rune::TextStyle::new(pill_font, 400.0).lh(pill_h))
                        .color(theme.color_text_light_solid),
                );
            wrap = wrap.child(pill);
        }
        wrap
    }
}

/// Horizontal placement for `BadgeRibbon` (`Start` = top-left, `End` = top-right).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RibbonPlacement {
    Start,
    #[default]
    End,
}

/// Corner ribbon overlay (`Badge.Ribbon`) wrapping a card or panel.
pub struct BadgeRibbon {
    text: String,
    color: Option<Color>,
    placement: RibbonPlacement,
    child: El,
}

impl BadgeRibbon {
    pub fn new(text: impl Into<String>, child: El) -> Self {
        Self {
            text: text.into(),
            color: None,
            placement: RibbonPlacement::End,
            child,
        }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.color = Some(preset.seed());
        self
    }

    pub fn placement(mut self, placement: RibbonPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let bg = self.color.unwrap_or(theme.primary.base);
        let fold_c = mix(Color::BLACK, bg, 0.35);
        let r = theme.border_radius_sm;
        let (corner, ribbon) = match self.placement {
            RibbonPlacement::End => (
                el().w(4.0)
                    .h(4.0)
                    .corners([0.0, 0.0, 4.0, 0.0])
                    .fill(fold_c)
                    .pin(None, Some(30.0), Some(-4.0), None),
                el().px(8.0)
                    .h(22.0)
                    .center()
                    .corners([r, r, 0.0, r])
                    .fill(bg)
                    .pin(None, Some(8.0), Some(-4.0), None)
                    .child(text(self.text).font(theme.font_sm()).color(theme.color_text_light_solid)),
            ),
            RibbonPlacement::Start => (
                el().w(4.0)
                    .h(4.0)
                    .corners([0.0, 0.0, 0.0, 4.0])
                    .fill(fold_c)
                    .pin(Some(-4.0), Some(30.0), None, None),
                el().px(8.0)
                    .h(22.0)
                    .center()
                    .corners([r, r, r, 0.0])
                    .fill(bg)
                    .pin(Some(-4.0), Some(8.0), None, None)
                    .child(text(self.text).font(theme.font_sm()).color(theme.color_text_light_solid)),
            ),
        };
        el().w_full().child(self.child).child(corner).child(ribbon)
    }
}
