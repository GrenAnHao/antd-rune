//! Ant Design `Card`, `Collapse`, `Descriptions`, `Empty`, `Statistic`, and `Countdown` (`Data Display`).

use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Variant};

// ─────────────────────────────────────────────────────────────────────────────
// Card & CardMeta
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Card` container with optional title, extra, cover, actions, and hover elevation.
pub struct Card {
    key: Option<String>,
    title: Option<String>,
    extra: Option<El>,
    cover: Option<El>,
    actions: Vec<El>,
    body: Vec<El>,
    size: ComponentSize,
    variant: Variant,
    hoverable: bool,
    loading: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            key: None,
            title: None,
            extra: None,
            cover: None,
            actions: Vec::new(),
            body: Vec::new(),
            size: ComponentSize::Middle,
            variant: Variant::Outlined,
            hoverable: false,
            loading: false,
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

    pub fn cover(mut self, cover: El) -> Self {
        self.cover = Some(cover);
        self
    }

    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.body.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.body.extend(children);
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let is_sm = self.size == ComponentSize::Small;
        let pad = if is_sm { 12.0 } else { theme.components.card_padding_lg };
        let hdr_h = if is_sm { 38.0 } else { 56.0 };
        let sel_tint = theme.primary.base.alpha(0.22);

        let mut card = col()
            .w_full()
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container);
        if let Some(key) = self.key {
            card = card.key(key);
        }
        if self.variant != Variant::Borderless {
            card = card.border(1.0, theme.color_border_secondary).border_layout();
        } else if !self.hoverable {
            card = theme.apply_shadow(card, &theme.box_shadow_tertiary);
        }
        if self.hoverable {
            card = theme
                .apply_shadow(card, &theme.box_shadow_tertiary)
                .hover_border(Color::TRANSPARENT)
                .cursor(Cursor::Pointer);
        }

        if self.title.is_some() || self.extra.is_some() {
            let mut hdr = row()
                .w_full()
                .min_h(hdr_h)
                .px(pad)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
            if let Some(t) = self.title {
                hdr = hdr.child(
                    text(t)
                        .font(if is_sm { theme.font_strong() } else { theme.font_lg_strong() })
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint),
                );
            } else {
                hdr = hdr.child(rune::spacer());
            }
            if let Some(ex) = self.extra {
                hdr = hdr.child(ex);
            }
            card = card.child(hdr);
        }

        if let Some(cover) = self.cover {
            card = card.child(cover);
        }

        let body_el = if self.loading {
            col()
                .w_full()
                .padding(pad)
                .gap(10.0)
                .child(el().w(140.0).h(16.0).radius(4.0).fill(theme.color_fill_secondary))
                .child(el().w_full().h(14.0).radius(4.0).fill(theme.color_fill_secondary))
                .child(el().w(200.0).h(14.0).radius(4.0).fill(theme.color_fill_secondary))
        } else {
            col().w_full().padding(pad).gap(8.0).children(self.body)
        };
        card = card.child(body_el);

        if !self.actions.is_empty() {
            let len = self.actions.len();
            let mut act_row = row()
                .w_full()
                .h(46.0)
                .py(12.0)
                .fill(theme.color_bg_container)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
            for (idx, act) in self.actions.into_iter().enumerate() {
                let mut cell = el().w(0.0).grow(1.0).min_w(0.0).h_full().center().child(act);
                if idx + 1 < len {
                    cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
                }
                act_row = act_row.child(cell);
            }
            card = card.child(act_row);
        }
        card
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// `Card.Meta` (avatar + title + description block).
pub struct CardMeta {
    avatar: Option<El>,
    title: String,
    description: Option<String>,
}

impl CardMeta {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            avatar: None,
            title: title.into(),
            description: None,
        }
    }

    pub fn avatar(mut self, av: El) -> Self {
        self.avatar = Some(av);
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut info = col().grow(1.0).min_w(0.0).gap(6.0).selection_group(true).child(
            text(self.title)
                .font(theme.font_lg_strong())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint),
        );
        if let Some(d) = self.description {
            info = info.child(
                text(d)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }
        row()
            .w_full()
            .items_start()
            .gap(16.0)
            .children(self.avatar)
            .child(info)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Collapse
// ─────────────────────────────────────────────────────────────────────────────

/// One expandable panel in `Collapse`.
pub struct CollapsePanel {
    pub key: String,
    pub label: String,
    pub content: El,
    pub extra: Option<El>,
    pub disabled: bool,
}

impl CollapsePanel {
    pub fn new(key: impl Into<String>, label: impl Into<String>, content: El) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            content,
            extra: None,
            disabled: false,
        }
    }

    pub fn extra(mut self, extra: El) -> Self {
        self.extra = Some(extra);
        self
    }
}

/// Ant Design `Collapse` accordion / multi-panel disclosure list.
pub struct Collapse {
    key: String,
    active_keys: Vec<String>,
    items: Vec<CollapsePanel>,
    bordered: bool,
    ghost: bool,
    on_toggle: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
}

impl Collapse {
    pub fn new(key: impl Into<String>, active_keys: Vec<String>, items: Vec<CollapsePanel>) -> Self {
        Self {
            key: key.into(),
            active_keys,
            items,
            bordered: true,
            ghost: false,
            on_toggle: None,
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut root = col().key(self.key.clone()).w_full();
        if self.bordered && !self.ghost {
            root = root
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(theme.color_bg_container)
                .clip_x()
                .clip_y();
        }

        let len = self.items.len();
        for (idx, item) in self.items.into_iter().enumerate() {
            let expanded = self.active_keys.iter().any(|k| k == &item.key);
            let k = item.key.clone();
            let toggle_h = self.on_toggle.clone();
            let hdr_fg = if item.disabled { theme.color_text_disabled } else { theme.color_text };
            let arrow_fg = if item.disabled { theme.color_text_disabled } else { theme.color_text_tertiary };

            let mut hdr = row()
                .key(format!("{}/hdr-{}", self.key, item.key))
                .role("button")
                .label(item.label.clone())
                .expanded(expanded)
                .w_full()
                .px(16.0)
                .py(12.0)
                .gap(12.0)
                .center_y()
                .fill(if self.ghost { Color::TRANSPARENT } else { theme.color_fill_alter })
                .cursor(if item.disabled { Cursor::Default } else { Cursor::Pointer })
                .focusable(!item.disabled)
                .keyboard_focus_only()
                .child(
                    AntIcon::new(&crate::icons::RIGHT)
                        .size(12.0)
                        .color(arrow_fg)
                        .rotate(if expanded { 90.0 } else { 0.0 })
                        .build(theme),
                )
                .child(text(item.label).grow(1.0).min_w(0.0).font(theme.font_base()).color(hdr_fg));

            if let Some(ex) = item.extra {
                hdr = hdr.child(ex);
            }
            if !item.disabled {
                hdr = hdr.hover_fill(if self.ghost {
                    theme.color_fill_quaternary
                } else {
                    theme.color_fill_tertiary
                });
                if let Some(h) = toggle_h {
                    hdr = hdr.on_press(rune::TxHandler::from_erased(move |s, tx| h(s, &k, tx)));
                }
            }

            let mut panel = col().w_full().child(hdr);
            if expanded {
                let mut body = col().w_full().child(item.content);
                if self.ghost {
                    body = body.px(16.0).py(12.0);
                } else if self.bordered {
                    body = body
                        .padding(16.0)
                        .fill(theme.color_bg_container)
                        .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary);
                } else {
                    body = body.pt(4.0).px(16.0).pb(16.0);
                }
                panel = panel.child(body);
            }
            if !self.ghost && idx + 1 < len {
                panel = panel.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
            }
            root = root.child(panel);
        }
        root
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Descriptions
// ─────────────────────────────────────────────────────────────────────────────

/// One key-value item inside `Descriptions`.
pub struct DescriptionItem {
    pub label: String,
    pub value: El,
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
        }
    }

    pub fn custom(label: impl Into<String>, value: El) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

/// Key-value summary grid (`Descriptions`).
pub struct Descriptions {
    key: Option<String>,
    title: Option<String>,
    extra: Option<El>,
    column: usize,
    bordered: bool,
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

    pub fn build(self, theme: &AntTheme) -> El {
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
                        .selection_color(theme.primary.base.alpha(0.22)),
                );
            }
            if let Some(ex) = self.extra {
                hdr = hdr.child(ex);
            }
            root = root.child(hdr);
        }

        let mut table = col().w_full();
        if self.bordered {
            table = table
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .border_layout()
                .fill(theme.color_bg_container)
                .clip_x()
                .clip_y();
        }

        let mut iter = self.items.into_iter().peekable();
        while iter.peek().is_some() {
            let mut r = row().w_full().items_stretch();
            for c_idx in 0..self.column {
                let Some(item) = iter.next() else {
                    let mut pad_cell = el().w(0.0).grow(1.0).min_w(0.0);
                    if self.bordered && c_idx > 0 {
                        pad_cell = pad_cell.border_sides([0.0, 0.0, 0.0, 1.0], theme.color_border_secondary);
                    }
                    r = r.child(pad_cell);
                    continue;
                };
                if self.bordered {
                    let lbl_w = if self.column == 1 { 160.0 } else { 132.0 };
                    let lbl = col()
                        .w(lbl_w)
                        .px(16.0)
                        .py(12.0)
                        .fill(theme.color_fill_alter)
                        .border_sides([0.0, 1.0, 0.0, if c_idx > 0 { 1.0 } else { 0.0 }], theme.color_border_secondary)
                        .child(
                            text(item.label)
                                .font(theme.font_base())
                                .color(theme.color_text_secondary)
                                .selectable(true)
                                .selection_color(theme.primary.base.alpha(0.22))
                                .wrap(),
                        );
                    let val = col()
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .px(16.0)
                        .py(12.0)
                        .child(item.value);
                    r = r.child(row().w(0.0).grow(1.0).min_w(0.0).items_stretch().child(lbl).child(val));
                } else {
                    r = r.child(
                        row()
                            .w(0.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .py(8.0)
                            .pr(16.0)
                            .gap(8.0)
                            .items_start()
                            .child(
                                text(format!("{}:", item.label))
                                    .font(theme.font_base())
                                    .color(theme.color_text_tertiary)
                                    .selectable(true)
                                    .selection_color(theme.primary.base.alpha(0.22)),
                            )
                            .child(item.value.w(0.0).grow(1.0).min_w(0.0)),
                    );
                }
            }
            if self.bordered && iter.peek().is_some() {
                r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
            }
            table = table.child(r);
        }

        root.child(table)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Empty
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Empty` state placeholder with crisp vector box illustration.
pub struct Empty {
    key: Option<String>,
    description: String,
    simple: bool,
    footer: Option<El>,
}

impl Empty {
    pub fn new() -> Self {
        Self {
            key: None,
            description: "No Data".into(),
            simple: false,
            footer: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = desc.into();
        self
    }

    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    pub fn footer(mut self, el: El) -> Self {
        self.footer = Some(el);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let svg_icon = if self.simple {
            crate::icons::empty_simple(theme.dark)
        } else {
            crate::icons::empty_default(theme.dark)
        };
        let (box_w, box_h, icon_sz) = if self.simple { (64.0, 41.0, 64.0) } else { (120.0, 100.0, 116.0) };
        let illustration = el().w(box_w).h(box_h).center().child(rune::icon(svg_icon, icon_sz));

        let mut c = col()
            .w_full()
            .py(if self.simple { 16.0 } else { 32.0 })
            .center()
            .gap(8.0)
            .child(illustration)
            .child(
                text(self.description)
                    .font(theme.font_base())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22)),
            );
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

/// KPI numeric display (`Statistic`) with title, formatted value, prefix icon, and suffix.
pub struct Statistic {
    key: Option<String>,
    title: String,
    value: String,
    value_color: Option<Color>,
    prefix: Option<&'static rune::Icon>,
    suffix: Option<String>,
}

impl Statistic {
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: None,
            title: title.into(),
            value: value.into(),
            value_color: None,
            prefix: None,
            suffix: None,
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

    pub fn prefix(mut self, icon: &'static rune::Icon) -> Self {
        self.prefix = Some(icon);
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let fg = self.value_color.unwrap_or(theme.color_text);
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut val_row = row().center_y().gap(4.0);
        if let Some(ic) = self.prefix {
            val_row = val_row.child(AntIcon::new(ic).size(20.0).color(fg).build(theme));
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
            .child(val_row);
        if let Some(key) = self.key {
            c = c.key(key);
        }
        c
    }
}

/// `Statistic.Countdown`: formats `remaining_secs` as `HH:MM:SS` (or `D days HH:MM:SS`).
pub struct Countdown {
    title: String,
    remaining_secs: u64,
}

impl Countdown {
    pub fn new(title: impl Into<String>, remaining_secs: u64) -> Self {
        Self {
            title: title.into(),
            remaining_secs,
        }
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let days = self.remaining_secs / 86_400;
        let hrs = (self.remaining_secs % 86_400) / 3600;
        let mins = (self.remaining_secs % 3600) / 60;
        let secs = self.remaining_secs % 60;
        let formatted = if days > 0 {
            format!("{days}d {hrs:02}:{mins:02}:{secs:02}")
        } else {
            format!("{hrs:02}:{mins:02}:{secs:02}")
        };
        Statistic::new(self.title, formatted).build(theme)
    }
}
