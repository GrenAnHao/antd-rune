//! Ant Design `Empty`, `Statistic`, and `Countdown` (`Data Display`).

use rune::{Color, El, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};

/// Semantic sub-parts of [`Empty`] customisable via [`PartModifiers<EmptyPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmptyPart {
    Root,
    Image,
    Description,
    Footer,
}

/// Ant Design `Empty` state placeholder with official vector illustration, custom image/icon,
/// `ConfigProvider::render_empty` support, and no-description mode.
pub struct Empty {
    key: Option<String>,
    description: Option<String>,
    description_el: Option<El>,
    hide_description: bool,
    simple: bool,
    icon: Option<IconSource>,
    custom_image: Option<El>,
    footer: Option<El>,
    component_name: Option<String>,
    parts: PartModifiers<EmptyPart>,
}

impl Empty {
    pub fn new() -> Self {
        Self {
            key: None,
            description: None,
            description_el: None,
            hide_description: false,
            simple: false,
            icon: None,
            custom_image: None,
            footer: None,
            component_name: None,
            parts: PartModifiers::default(),
        }
    }

    /// Resolves through `ConfigProvider::render_empty` if configured, otherwise renders default [`Empty`].
    pub fn for_component(component_name: impl Into<String>) -> Self {
        let mut e = Self::new();
        e.component_name = Some(component_name.into());
        e
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self.description_el = None;
        self.hide_description = false;
        self
    }

    /// Sets a custom element as the description (`empty/demo/customize.tsx`).
    pub fn description_el(mut self, el: El) -> Self {
        self.description_el = Some(el);
        self.description = None;
        self.hide_description = false;
        self
    }

    /// Hides the description line completely (official `Empty description={false}`).
    pub fn no_description(mut self) -> Self {
        self.description_el = None;
        self.hide_description = true;
        self
    }

    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    /// Overrides the built-in vector illustration with a custom [`IconSource`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Overrides the built-in vector illustration with a custom element (`empty/demo/customize.tsx`).
    pub fn image(mut self, custom: El) -> Self {
        self.custom_image = Some(custom);
        self
    }

    pub fn footer(mut self, el: El) -> Self {
        self.footer = Some(el);
        self
    }

    /// Customises semantic sub-parts (`Root`, `Image`, `Description`, `Footer`).
    pub fn parts(mut self, parts: PartModifiers<EmptyPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        if let Some(comp) = self.component_name.as_deref() {
            if let Some(rendered) = theme.try_render_empty(comp, cx) {
                return if let Some(key) = self.key {
                    rendered.key(key)
                } else {
                    rendered
                };
            }
        }

        let illustration = if let Some(custom) = self.custom_image {
            custom
        } else if let Some(ic) = self.icon {
            let sz = if self.simple { 40.0 } else { 64.0 };
            AntIcon::new(ic)
                .size(sz)
                .color(theme.color_text_quaternary)
                .build(cx)
        } else {
            let svg_icon = if self.simple {
                crate::icons::empty_simple(theme.dark)
            } else {
                crate::icons::empty_default(theme.dark)
            };
            let (box_w, box_h, icon_sz) = if self.simple { (64.0, 41.0, 64.0) } else { (120.0, 100.0, 116.0) };
            el().w(box_w).h(box_h).center().child(rune::icon(svg_icon, icon_sz))
        };
        let illustration = self.parts.apply_part(EmptyPart::Image, illustration, theme);

        let mut c = col()
            .w_full()
            .py(if self.simple { 32.0 } else { 0.0 })
            .center()
            .gap(8.0)
            .child(illustration);
        if !self.hide_description {
            let d_el = if let Some(custom_desc) = self.description_el {
                custom_desc
            } else {
                let desc = self
                    .description
                    .unwrap_or_else(|| cx.locale().empty.description.clone());
                text(desc)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22))
            };
            c = c.child(self.parts.apply_part(EmptyPart::Description, d_el, theme));
        }
        if let Some(f) = self.footer {
            c = c.child(self.parts.apply_part(EmptyPart::Footer, el().pt(8.0).child(f), theme));
        }
        if let Some(key) = self.key {
            c = c.key(key);
        }
        let c = self.parts.apply_part(EmptyPart::Root, c, theme);
        self.parts.apply_root(c, theme)
    }
}

impl Default for Empty {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Statistic & Countdown
// ─────────────────────────────────────────────────────────────────────────────

/// Semantic sub-parts of [`Statistic`] customisable via [`PartModifiers<StatisticPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatisticPart {
    Root,
    Title,
    Content,
    Prefix,
    Suffix,
}

/// Formats a floating-point value with thousands grouping and decimal precision.
pub fn format_statistic_number(val: f64, precision: usize) -> String {
    let neg = val.is_sign_negative() && val != 0.0;
    let abs = val.abs();
    let formatted = format!("{abs:.precision$}");
    let (int_part, frac_part) = match formatted.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (formatted.as_str(), None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let grouped_int: String = grouped.chars().rev().collect();
    let sign = if neg { "-" } else { "" };
    match frac_part {
        Some(f) if precision > 0 => format!("{sign}{grouped_int}.{f}"),
        _ => format!("{sign}{grouped_int}"),
    }
}

/// KPI numeric display (`Statistic`) with title, formatted value, prefix icon/text/element, suffix, and loading state.
pub struct Statistic {
    key: Option<String>,
    title: String,
    value: String,
    value_color: Option<Color>,
    prefix: Option<IconSource>,
    prefix_text: Option<String>,
    prefix_el: Option<El>,
    suffix: Option<String>,
    suffix_el: Option<El>,
    loading: bool,
    parts: PartModifiers<StatisticPart>,
}

impl Statistic {
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: None,
            title: title.into(),
            value: value.into(),
            value_color: None,
            prefix: None,
            prefix_text: None,
            prefix_el: None,
            suffix: None,
            suffix_el: None,
            loading: false,
            parts: PartModifiers::default(),
        }
    }

    pub fn number(title: impl Into<String>, value: f64, precision: usize) -> Self {
        Self::new(title, format_statistic_number(value, precision))
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn value_color(mut self, c: Color) -> Self {
        self.value_color = Some(c);
        self
    }

    pub fn prefix(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix = Some(icon.into());
        self
    }

    pub fn prefix_text(mut self, prefix: impl Into<String>) -> Self {
        self.prefix_text = Some(prefix.into());
        self
    }

    /// Sets a custom element as prefix before the value (`statistic/demo/unit.tsx`).
    pub fn prefix_el(mut self, el: El) -> Self {
        self.prefix_el = Some(el);
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Sets a custom element as suffix after the value.
    pub fn suffix_el(mut self, el: El) -> Self {
        self.suffix_el = Some(el);
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Customises semantic sub-parts (`Root`, `Title`, `Content`, `Prefix`, `Suffix`).
    pub fn parts(mut self, parts: PartModifiers<StatisticPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let fg = self.value_color.unwrap_or(theme.color_text);
        let sel_tint = theme.primary.base.alpha(0.22);
        let content_font = theme.font_tabular(theme.font_size_heading_3).lh(32.0);
        let val_node = if self.loading {
            el().w_full().h(16.0).mt(16.0).radius(theme.border_radius_sm).fill(theme.color_fill_secondary)
        } else {
            let mut val_row = row().center_y().gap(4.0);
            if let Some(pel) = self.prefix_el {
                val_row = val_row.child(self.parts.apply_part(StatisticPart::Prefix, pel, theme));
            } else if let Some(ic) = self.prefix {
                val_row = val_row.child(self.parts.apply_part(
                    StatisticPart::Prefix,
                    AntIcon::new(ic).size(theme.font_size_heading_3).color(fg).build(cx),
                    theme,
                ));
            }
            if let Some(pt) = self.prefix_text {
                val_row = val_row.child(self.parts.apply_part(
                    StatisticPart::Prefix,
                    text(pt)
                        .font(content_font.clone())
                        .color(fg)
                        .selectable(true)
                        .selection_color(sel_tint),
                    theme,
                ));
            }
            val_row = val_row.child(
                text(self.value)
                    .font(content_font.clone())
                    .color(fg)
                    .selectable(true)
                    .selection_color(sel_tint),
            );
            if let Some(sel) = self.suffix_el {
                val_row = val_row.child(self.parts.apply_part(StatisticPart::Suffix, sel, theme));
            } else if let Some(suf) = self.suffix {
                val_row = val_row.child(self.parts.apply_part(
                    StatisticPart::Suffix,
                    text(suf)
                        .font(content_font)
                        .color(fg)
                        .selectable(true)
                        .selection_color(sel_tint),
                    theme,
                ));
            }
            self.parts.apply_part(StatisticPart::Content, val_row, theme)
        };

        let title_el = self.parts.apply_part(
            StatisticPart::Title,
            text(self.title)
                .font(theme.font_base())
                .color(theme.color_text_tertiary)
                .selectable(true)
                .selection_color(sel_tint),
            theme,
        );

        let mut c = col()
            .gap(4.0)
            .selection_group(true)
            .child(title_el)
            .child(val_node);
        if let Some(key) = self.key {
            c = c.key(key);
        }
        let c = self.parts.apply_part(StatisticPart::Root, c, theme);
        self.parts.apply_root(c, theme)
    }
}

/// `Statistic.Countdown`: formats `remaining_secs` as `HH:MM:SS` or `D 天 HH 时 mm 分 ss 秒`.
pub struct Countdown {
    key: Option<String>,
    title: String,
    remaining_secs: u64,
    value_color: Option<Color>,
    prefix: Option<IconSource>,
    suffix: Option<String>,
    day_format: bool,
}

impl Countdown {
    pub fn new(title: impl Into<String>, remaining_secs: u64) -> Self {
        Self {
            key: None,
            title: title.into(),
            remaining_secs,
            value_color: None,
            prefix: None,
            suffix: None,
            day_format: false,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn value_color(mut self, c: Color) -> Self {
        self.value_color = Some(c);
        self
    }

    pub fn prefix(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix = Some(icon.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Formats duration with explicit `D 天 HH 时 mm 分 ss 秒` labels.
    pub fn day_format(mut self, day_format: bool) -> Self {
        self.day_format = day_format;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let days = self.remaining_secs / 86_400;
        let hrs = (self.remaining_secs % 86_400) / 3600;
        let mins = (self.remaining_secs % 3600) / 60;
        let secs = self.remaining_secs % 60;
        let formatted = if self.day_format {
            format!("{days} 天 {hrs:02} 时 {mins:02} 分 {secs:02} 秒")
        } else if days > 0 {
            format!("{days}d {hrs:02}:{mins:02}:{secs:02}")
        } else {
            format!("{hrs:02}:{mins:02}:{secs:02}")
        };
        let mut st = Statistic::new(self.title, formatted);
        if let Some(k) = self.key {
            st = st.key(k);
        }
        if let Some(c) = self.value_color {
            st = st.value_color(c);
        }
        if let Some(ic) = self.prefix {
            st = st.prefix(ic);
        }
        if let Some(s) = self.suffix {
            st = st.suffix(s);
        }
        st.build(cx)
    }
}
