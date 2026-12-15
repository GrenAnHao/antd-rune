//! Ant Design `Descriptions`, `Empty`, `Statistic`, and `Countdown` (`Data Display`).

use rune::{Color, El, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

// ─────────────────────────────────────────────────────────────────────────────
// Descriptions
// ─────────────────────────────────────────────────────────────────────────────

/// Layout direction for `Descriptions` (`Horizontal` or `Vertical`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DescriptionsLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// One key-value item inside `Descriptions` with optional column `span`.
pub struct DescriptionItem {
    pub label: String,
    pub value: El,
    pub span: usize,
}

impl DescriptionItem {
    pub fn text(label: impl Into<String>, val: impl Into<String>, theme: &AntTheme) -> Self {
        Self {
            label: label.into(),
            value: text(val.into())
                .font(theme.font_base())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(theme.primary.base.alpha(0.22))
                .wrap(),
            span: 1,
        }
    }

    /// Context-aware convenience constructor equivalent to [`Self::text`].
    pub fn text_ctx(label: impl Into<String>, val: impl Into<String>, cx: &UiCtx) -> Self {
        Self::text(label, val, cx.theme())
    }

    pub fn custom(label: impl Into<String>, value: El) -> Self {
        Self {
            label: label.into(),
            value,
            span: 1,
        }
    }

    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }
}

/// Key-value summary grid (`Descriptions`) supporting horizontal/vertical layout, bordered grid, sizes, and spans.
pub struct Descriptions {
    key: Option<String>,
    title: Option<String>,
    extra: Option<El>,
    column: usize,
    bordered: bool,
    layout: DescriptionsLayout,
    size: ComponentSize,
    colon: bool,
    items: Vec<DescriptionItem>,
}

impl Descriptions {
    pub fn new(items: Vec<DescriptionItem>) -> Self {
        Self {
            key: None,
            title: None,
            extra: None,
            column: 3,
            bordered: false,
            layout: DescriptionsLayout::Horizontal,
            size: ComponentSize::Middle,
            colon: true,
            items,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }

    pub fn column(mut self, col: usize) -> Self {
        self.column = col.clamp(1, 6);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn layout(mut self, layout: DescriptionsLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    pub fn colon(mut self, colon: bool) -> Self {
        self.colon = colon;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let (cell_px, cell_py) = match self.size {
            ComponentSize::Small => (12.0, 8.0),
            ComponentSize::Middle => (16.0, 12.0),
            ComponentSize::Large => (24.0, 16.0),
        };
        let mut root = col().w_full().gap(12.0).selection_group(true);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if self.title.is_some() || self.extra.is_some() {
            let mut hdr = row().w_full().justify_between().center_y();
            if let Some(t) = self.title {
                hdr = hdr.child(
                    text(t)
                        .font(theme.font_lg_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                );
            }
            if let Some(ex) = self.extra {
                hdr = hdr.child(ex);
            }
            root = root.child(hdr);
        }

        let mut rows_vec: Vec<Vec<(DescriptionItem, usize)>> = Vec::new();
        let mut cur_row: Vec<(DescriptionItem, usize)> = Vec::new();
        let mut used = 0usize;
        for item in self.items {
            let sp = item.span.min(self.column);
            if used + sp > self.column && !cur_row.is_empty() {
                if let Some(last) = cur_row.last_mut() {
                    last.1 += self.column - used;
                }
                rows_vec.push(std::mem::take(&mut cur_row));
                used = 0;
            }
            cur_row.push((item, sp));
            used += sp;
            if used >= self.column {
                rows_vec.push(std::mem::take(&mut cur_row));
                used = 0;
            }
        }
        if !cur_row.is_empty() {
            if let Some(last) = cur_row.last_mut() {
                last.1 += self.column - used;
            }
            rows_vec.push(cur_row);
        }

        let mut table = col().w_full();
        if self.bordered {
            table = table
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(theme.color_bg_container)
                .clip_soft(0.0);
        }

        let row_total = rows_vec.len();
        for (ri, r_items) in rows_vec.into_iter().enumerate() {
            let has_next = ri + 1 < row_total;
            if self.layout == DescriptionsLayout::Vertical && self.bordered {
                let mut lbl_row = row()
                    .w_full()
                    .items_stretch()
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                let mut val_row = row().w_full().items_stretch();
                for (ci, (item, sp)) in r_items.into_iter().enumerate() {
                    let left_b = if ci > 0 { 1.0 } else { 0.0 };
                    lbl_row = lbl_row.child(
                        col()
                            .w(0.0)
                            .grow(sp as f32)
                            .min_w(0.0)
                            .px(cell_px)
                            .py(cell_py)
                            .fill(theme.color_fill_alter)
                            .border_sides([0.0, 0.0, 0.0, left_b], theme.color_border_secondary)
                            .child(
                                text(item.label)
                                    .font(theme.font_base())
                                    .color(theme.color_text_secondary)
                                    .selectable(true)
                                    .selection_color(sel_tint)
                                    .wrap(),
                            ),
                    );
                    val_row = val_row.child(
                        col()
                            .w(0.0)
                            .grow(sp as f32)
                            .min_w(0.0)
                            .px(cell_px)
                            .py(cell_py)
                            .border_sides([0.0, 0.0, 0.0, left_b], theme.color_border_secondary)
                            .child(item.value),
                    );
                }
                if has_next {
                    val_row = val_row.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                }
                table = table.child(lbl_row).child(val_row);
            } else {
                let mut r = row().w_full().items_stretch();
                for (ci, (item, sp)) in r_items.into_iter().enumerate() {
                    if self.bordered {
                        let lbl_w = if self.column == 1 { 160.0 } else { 132.0 };
                        let lbl = col()
                            .w(lbl_w)
                            .px(cell_px)
                            .py(cell_py)
                            .fill(theme.color_fill_alter)
                            .border_sides([0.0, 1.0, 0.0, if ci > 0 { 1.0 } else { 0.0 }], theme.color_border_secondary)
                            .child(
                                text(item.label)
                                    .font(theme.font_base())
                                    .color(theme.color_text_secondary)
                                    .selectable(true)
                                    .selection_color(sel_tint)
                                    .wrap(),
                            );
                        let val = col()
                            .w(0.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .px(cell_px)
                            .py(cell_py)
                            .child(item.value);
                        r = r.child(row().w(0.0).grow(sp as f32).min_w(0.0).items_stretch().child(lbl).child(val));
                    } else if self.layout == DescriptionsLayout::Vertical {
                        r = r.child(
                            col()
                                .w(0.0)
                                .grow(sp as f32)
                                .min_w(0.0)
                                .py(cell_py * 0.65)
                                .pr(16.0)
                                .gap(4.0)
                                .child(
                                    text(item.label)
                                        .font(theme.font_base())
                                        .color(theme.color_text_tertiary)
                                        .selectable(true)
                                        .selection_color(sel_tint),
                                )
                                .child(item.value),
                        );
                    } else {
                        let lbl_txt = if self.colon { format!("{}:", item.label) } else { item.label };
                        r = r.child(
                            row()
                                .w(0.0)
                                .grow(sp as f32)
                                .min_w(0.0)
                                .py(cell_py * 0.65)
                                .pr(16.0)
                                .gap(8.0)
                                .items_start()
                                .child(
                                    text(lbl_txt)
                                        .font(theme.font_base())
                                        .color(theme.color_text_tertiary)
                                        .selectable(true)
                                        .selection_color(sel_tint),
                                )
                                .child(item.value.w(0.0).grow(1.0).min_w(0.0)),
                        );
                    }
                }
                if self.bordered && has_next {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                }
                table = table.child(r);
            }
        }

        root.child(table)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Empty
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Empty` state placeholder with official vector illustration, custom image/icon, or no-description mode.
pub struct Empty {
    key: Option<String>,
    description: Option<String>,
    hide_description: bool,
    simple: bool,
    icon: Option<IconSource>,
    custom_image: Option<El>,
    footer: Option<El>,
}

impl Empty {
    pub fn new() -> Self {
        Self {
            key: None,
            description: None,
            hide_description: false,
            simple: false,
            icon: None,
            custom_image: None,
            footer: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self.hide_description = false;
        self
    }

    /// Hides the description line completely (official `Empty description={false}`).
    pub fn no_description(mut self) -> Self {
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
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

        let desc_text = if self.hide_description {
            None
        } else {
            Some(
                self.description
                    .unwrap_or_else(|| cx.locale().empty.description.clone()),
            )
        };

        let mut c = col()
            .w_full()
            .py(if self.simple { 16.0 } else { 32.0 })
            .center()
            .gap(8.0)
            .child(illustration);
        if let Some(desc) = desc_text {
            c = c.child(
                text(desc)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22)),
            );
        }
        if let Some(f) = self.footer {
            c = c.child(el().pt(8.0).child(f));
        }
        if let Some(key) = self.key {
            c = c.key(key);
        }
        c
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

/// KPI numeric display (`Statistic`) with title, formatted value, prefix icon/text, suffix, and loading state.
pub struct Statistic {
    key: Option<String>,
    title: String,
    value: String,
    value_color: Option<Color>,
    prefix: Option<IconSource>,
    prefix_text: Option<String>,
    suffix: Option<String>,
    loading: bool,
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
            suffix: None,
            loading: false,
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

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let fg = self.value_color.unwrap_or(theme.color_text);
        let sel_tint = theme.primary.base.alpha(0.22);
        let val_node = if self.loading {
            el().w(96.0).h(26.0).mt(3.0).radius(theme.border_radius_sm).fill(theme.color_fill_secondary)
        } else {
            let mut val_row = row().center_y().gap(4.0);
            if let Some(ic) = self.prefix {
                val_row = val_row.child(AntIcon::new(ic).size(20.0).color(fg).build(cx));
            }
            if let Some(pt) = self.prefix_text {
                val_row = val_row.child(
                    text(pt)
                        .font(theme.font_lg())
                        .color(fg)
                        .selectable(true)
                        .selection_color(sel_tint),
                );
            }
            val_row = val_row.child(
                text(self.value)
                    .font(rune::TextStyle::new(theme.font_size_heading_3, 600.0).lh(32.0))
                    .color(fg)
                    .selectable(true)
                    .selection_color(sel_tint),
            );
            if let Some(suf) = self.suffix {
                val_row = val_row.child(
                    text(suf)
                        .font(theme.font_lg())
                        .color(fg)
                        .selectable(true)
                        .selection_color(sel_tint),
                );
            }
            val_row
        };

        let mut c = col()
            .gap(4.0)
            .selection_group(true)
            .child(
                text(self.title)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(val_node);
        if let Some(key) = self.key {
            c = c.key(key);
        }
        c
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
