//! Ant Design `Timeline` (vertical/horizontal orientation, `Outlined`/`Filled` variant,
//! `Left`/`Right`/`Alternate`/`START`/`END` modes, `title_span`, pending spinner, reverse,
//! custom dot/slot/parts) (`Data Display`).

use rune::{Color, El, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;

/// Semantic sub-parts of [`Timeline`] customisable via [`PartModifiers<TimelinePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimelinePart {
    Root,
    Item,
    Rail,
    Dot,
    Title,
    Content,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TimelineColor {
    #[default]
    Blue,
    Green,
    Red,
    Gray,
    Custom(Color),
}

/// Alignment mode for `Timeline` (`Left` default, `Right`, or `Alternate`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineMode {
    #[default]
    Left,
    Right,
    Alternate,
}

impl TimelineMode {
    /// Ant Design v6 `start` alias (equivalent to `Left` in LTR).
    pub const START: Self = Self::Left;
    /// Ant Design v6 `end` alias (equivalent to `Right` in LTR).
    pub const END: Self = Self::Right;
}

/// Axis orientation for `Timeline` (`Vertical` default, or `Horizontal`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Dot indicator visual style (`Outlined` ring or `Filled` solid disk).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineVariant {
    #[default]
    Outlined,
    Filled,
}

/// Width specification for the opposite title/label column (`timeline/demo/title-span.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TimelineTitleSpan {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
    Cols(u8),
}

/// One node in `Timeline`.
pub struct TimelineItem {
    pub label: Option<String>,
    pub content: String,
    pub color: TimelineColor,
    pub dot: Option<El>,
    dashed_rail: bool,
    dot_container_bg: Option<Color>,
    content_el: Option<El>,
    title_el: Option<El>,
}

impl TimelineItem {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            label: None,
            content: content.into(),
            color: TimelineColor::Blue,
            dot: None,
            dashed_rail: false,
            dot_container_bg: None,
            content_el: None,
            title_el: None,
        }
    }

    /// Creates an item with a custom `El` content body.
    pub fn with_content(content: El) -> Self {
        Self {
            label: None,
            content: String::new(),
            color: TimelineColor::Blue,
            dot: None,
            dashed_rail: false,
            dot_container_bg: None,
            content_el: Some(content),
            title_el: None,
        }
    }

    pub fn label(mut self, lbl: impl Into<String>) -> Self {
        self.label = Some(lbl.into());
        self
    }

    /// Ant Design v6 `title` alias for `label`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.label = Some(title.into());
        self
    }

    /// Sets a custom element as the title/label for this item.
    pub fn title_el(mut self, el: El) -> Self {
        self.title_el = Some(el);
        self
    }

    /// Overrides the content text with a custom Rune `El`.
    pub fn content_slot(mut self, el: El) -> Self {
        self.content_el = Some(el);
        self
    }

    pub fn color(mut self, color: TimelineColor) -> Self {
        self.color = color;
        self
    }

    pub fn dot(mut self, dot: El) -> Self {
        self.dot = Some(dot);
        self
    }

    /// Sets inner circle cutout color for `Outlined` dots on non-default surfaces.
    pub fn dot_container_bg(mut self, bg: Color) -> Self {
        self.dot_container_bg = Some(bg);
        self
    }

    /// Draws the outgoing connector rail for this item as dashed (`timeline/demo/custom.tsx`).
    pub fn dashed_rail(mut self, dashed: bool) -> Self {
        self.dashed_rail = dashed;
        self
    }
}

/// `Timeline` sequence supporting `Vertical`/`Horizontal` orientations, `Outlined`/`Filled` dots,
/// `Left`/`Right`/`Alternate` modes, `title_span` columns, `pending` spinner, and `reverse` ordering.
pub struct Timeline {
    key: Option<String>,
    items: Vec<TimelineItem>,
    pending: Option<String>,
    pending_dot: Option<El>,
    mode: TimelineMode,
    orientation: TimelineOrientation,
    variant: TimelineVariant,
    reverse: bool,
    label_column: bool,
    title_span: Option<TimelineTitleSpan>,
    parts: PartModifiers<TimelinePart>,
}

impl Timeline {
    pub fn new(items: Vec<TimelineItem>) -> Self {
        Self {
            key: None,
            items,
            pending: None,
            pending_dot: None,
            mode: TimelineMode::Left,
            orientation: TimelineOrientation::Vertical,
            variant: TimelineVariant::Outlined,
            reverse: false,
            label_column: false,
            title_span: None,
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn pending(mut self, pending: impl Into<String>) -> Self {
        self.pending = Some(pending.into());
        self
    }

    pub fn pending_dot(mut self, dot: El) -> Self {
        self.pending_dot = Some(dot);
        self
    }

    pub fn mode(mut self, mode: TimelineMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn orientation(mut self, orientation: TimelineOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn variant(mut self, variant: TimelineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Reverses timeline item order (matching official `timeline/demo/pending.tsx`).
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Places item labels in a dedicated left column opposite the content (`timeline/demo/title.tsx`).
    pub fn label_column(mut self, enabled: bool) -> Self {
        self.label_column = enabled;
        self
    }

    /// Configures width/ratio for the dedicated title column (`timeline/demo/title-span.tsx`).
    pub fn title_span(mut self, span: TimelineTitleSpan) -> Self {
        self.title_span = Some(span);
        self
    }

    /// Customises semantic sub-parts (`Root`, `Item`, `Rail`, `Dot`, `Title`, `Content`).
    pub fn parts(mut self, parts: PartModifiers<TimelinePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let mut items = std::mem::take(&mut self.items);
        if let Some(pend) = self.pending.take() {
            let spin_dot = self.pending_dot.take().unwrap_or_else(|| {
                AntIcon::new(&crate::icons::LOADING)
                    .size(12.0)
                    .color(theme.primary.base)
                    .spin(true)
                    .build(cx)
            });
            items.push(
                TimelineItem::new(pend)
                    .color(TimelineColor::Blue)
                    .dot(spin_dot)
                    .dashed_rail(true),
            );
        }
        if self.reverse {
            items.reverse();
        }

        let out = match self.orientation {
            TimelineOrientation::Vertical => self.build_vertical(items, cx, sel_tint),
            TimelineOrientation::Horizontal => self.build_horizontal(items, cx, sel_tint),
        };
        let out = if let Some(key) = &self.key {
            out.key(key.clone())
        } else {
            out
        };
        let out = self.parts.apply_part(TimelinePart::Root, out, theme);
        self.parts.apply_root(out, theme)
    }

    fn resolve_dot(
        item: &mut TimelineItem,
        variant: TimelineVariant,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dot_c = match item.color {
            TimelineColor::Blue => theme.primary.base,
            TimelineColor::Green => theme.success.base,
            TimelineColor::Red => theme.error.base,
            TimelineColor::Gray => theme.color_text_quaternary,
            TimelineColor::Custom(c) => c,
        };
        item.dot.take().unwrap_or_else(|| {
            let inner_bg = item.dot_container_bg.unwrap_or(theme.color_bg_container);
            match variant {
                TimelineVariant::Outlined => el()
                    .w(10.0)
                    .h(10.0)
                    .radius(5.0)
                    .fill(dot_c)
                    .center()
                    .child(el().w(6.0).h(6.0).radius(3.0).fill(inner_bg)),
                TimelineVariant::Filled => el().w(10.0).h(10.0).radius(5.0).fill(dot_c),
            }
        })
    }

    fn build_title_el(
        title_el: Option<El>,
        label: Option<String>,
        cx: &UiCtx,
        sel_tint: Color,
    ) -> Option<El> {
        let theme = cx.theme();
        title_el.or_else(|| {
            label.map(|l| {
                text(l)
                    .font(theme.font_sm())
                    .color(theme.color_text_tertiary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap()
            })
        })
    }

    fn build_body_el(
        content_el: Option<El>,
        content_str: String,
        cx: &UiCtx,
        sel_tint: Color,
    ) -> El {
        let theme = cx.theme();
        content_el.unwrap_or_else(|| {
            text(content_str)
                .font(theme.font_base())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap()
        })
    }

    fn build_vertical(&self, items: Vec<TimelineItem>, cx: &UiCtx, sel_tint: Color) -> El {
        let theme = cx.theme();
        let mut list = col().w_full().selection_group(true);
        let len = items.len();
        let use_title_col = self.label_column || self.title_span.is_some();

        for (i, mut item) in items.into_iter().enumerate() {
            let is_custom = item.dot.is_some();
            let top_off = if is_custom { 5.0 } else { 6.0 };
            let dot_el = self.parts.apply_part(
                TimelinePart::Dot,
                Self::resolve_dot(&mut item, self.variant, cx),
                theme,
            );

            let top_seg = if i > 0 {
                el().w(2.0).h(top_off).fill(theme.color_split)
            } else {
                el().w(2.0).h(top_off)
            };
            let bottom_seg = if i + 1 < len {
                let seg = if item.dashed_rail {
                    el().w(2.0)
                        .min_h(16.0)
                        .grow(1.0)
                        .border_sides([0.0, 0.0, 0.0, 2.0], theme.color_split)
                        .border_dash(3.0, 3.0)
                } else {
                    el().w(2.0).min_h(16.0).grow(1.0).fill(theme.color_split)
                };
                Some(self.parts.apply_part(TimelinePart::Rail, seg, theme))
            } else {
                None
            };
            let rail = col()
                .w(16.0)
                .items_center()
                .child(top_seg)
                .child(dot_el)
                .children(bottom_seg);

            let pb = if i + 1 < len { 20.0 } else { 0.0 };
            let title_node = Self::build_title_el(item.title_el, item.label, cx, sel_tint)
                .map(|t| self.parts.apply_part(TimelinePart::Title, t, theme));
            let body_node = self.parts.apply_part(
                TimelinePart::Content,
                Self::build_body_el(item.content_el, item.content, cx, sel_tint),
                theme,
            );

            let make_content = |align_end: bool, lbl: Option<El>, body: El, grow_w: f32| {
                let mut c = col().w(0.0).grow(grow_w).min_w(0.0).pb(pb).gap(2.0);
                if align_end {
                    c = c.items_end();
                }
                c.children(lbl).child(body)
            };

            let row_el = match self.mode {
                TimelineMode::Alternate => {
                    let on_right = i % 2 == 0;
                    if on_right {
                        let left_slot = col().w(0.0).grow(1.0).min_w(0.0).items_end().pb(pb).children(title_node);
                        let right_slot = make_content(false, None, body_node, 1.0);
                        row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail).child(right_slot)
                    } else {
                        let left_slot = make_content(true, None, body_node, 1.0);
                        let right_slot = col().w(0.0).grow(1.0).min_w(0.0).items_start().pb(pb).children(title_node);
                        row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail).child(right_slot)
                    }
                }
                TimelineMode::Right if use_title_col => {
                    let (left_el, right_lbl_slot) = self.build_title_col_pair(
                        true,
                        pb,
                        title_node,
                        body_node,
                    );
                    row().w_full().items_stretch().gap(12.0).child(left_el).child(rail).child(right_lbl_slot)
                }
                TimelineMode::Right => {
                    let left_slot = make_content(true, title_node, body_node, 1.0);
                    row().w_full().items_stretch().gap(12.0).child(left_slot).child(rail)
                }
                TimelineMode::Left if use_title_col => {
                    let (lbl_slot, right_slot) = self.build_title_col_pair(
                        false,
                        pb,
                        title_node,
                        body_node,
                    );
                    row().w_full().items_stretch().gap(12.0).child(lbl_slot).child(rail).child(right_slot)
                }
                TimelineMode::Left => {
                    let body = make_content(false, title_node, body_node, 1.0);
                    row().w_full().items_stretch().gap(12.0).child(rail).child(body)
                }
            };

            list = list.child(self.parts.apply_part(TimelinePart::Item, row_el, theme));
        }
        list
    }

    fn build_title_col_pair(
        &self,
        right_mode: bool,
        pb: f32,
        title_node: Option<El>,
        body_node: El,
    ) -> (El, El) {
        let span = self.title_span.unwrap_or(TimelineTitleSpan::Auto);
        let (lbl_grow, body_grow, fixed_lbl_w) = match span {
            TimelineTitleSpan::Auto => (0.0, 1.0, Some(112.0)),
            TimelineTitleSpan::Px(w) => (0.0, 1.0, Some(w.max(24.0))),
            TimelineTitleSpan::Percent(pct) => {
                let p = pct.clamp(5.0, 90.0);
                (p, 100.0 - p, None)
            }
            TimelineTitleSpan::Cols(c) => {
                let cols = c.clamp(1, 23) as f32;
                (cols, 24.0 - cols, None)
            }
        };

        let mut lbl_slot = col().pb(pb);
        lbl_slot = if right_mode { lbl_slot.items_start() } else { lbl_slot.items_end() };
        if let Some(w) = fixed_lbl_w {
            lbl_slot = lbl_slot.w(w);
        } else {
            lbl_slot = lbl_slot.w(0.0).grow(lbl_grow).min_w(0.0);
        }
        let lbl_slot = lbl_slot.children(title_node);

        let mut body_slot = col().w(0.0).grow(body_grow).min_w(0.0).pb(pb).gap(2.0);
        if right_mode {
            body_slot = body_slot.items_end();
        }
        let body_slot = body_slot.child(body_node);

        if right_mode {
            (body_slot, lbl_slot)
        } else {
            (lbl_slot, body_slot)
        }
    }

    fn build_horizontal(&self, items: Vec<TimelineItem>, cx: &UiCtx, sel_tint: Color) -> El {
        let theme = cx.theme();
        let mut h_row = row().w_full().items_stretch().selection_group(true);
        let len = items.len();
        let dashed_flags: Vec<bool> = items.iter().map(|it| it.dashed_rail).collect();

        for (i, mut item) in items.into_iter().enumerate() {
            let dot_el = self.parts.apply_part(
                TimelinePart::Dot,
                Self::resolve_dot(&mut item, self.variant, cx),
                theme,
            );
            let title_node = Self::build_title_el(item.title_el, item.label, cx, sel_tint)
                .map(|t| self.parts.apply_part(TimelinePart::Title, t, theme));
            let body_node = self.parts.apply_part(
                TimelinePart::Content,
                Self::build_body_el(item.content_el, item.content, cx, sel_tint),
                theme,
            );

            let make_h_rail = |dashed: bool, visible: bool| -> El {
                if !visible {
                    return el().w(0.0).grow(1.0).h(2.0);
                }
                let seg = if dashed {
                    el().w(0.0)
                        .grow(1.0)
                        .h(2.0)
                        .border_sides([2.0, 0.0, 0.0, 0.0], theme.color_split)
                        .border_dash(3.0, 3.0)
                } else {
                    el().w(0.0).grow(1.0).h(2.0).fill(theme.color_split)
                };
                self.parts.apply_part(TimelinePart::Rail, seg, theme)
            };

            let prev_dashed = i > 0 && dashed_flags[i - 1];
            let rail_row = row()
                .w_full()
                .h(16.0)
                .center_y()
                .child(make_h_rail(prev_dashed, i > 0))
                .child(el().w(4.0).h(1.0))
                .child(dot_el)
                .child(el().w(4.0).h(1.0))
                .child(make_h_rail(item.dashed_rail, i + 1 < len));

            let cell = match self.mode {
                TimelineMode::Left => {
                    let content_col = col()
                        .w_full()
                        .px(6.0)
                        .items_center()
                        .gap(2.0)
                        .children(title_node)
                        .child(body_node);
                    col()
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .items_center()
                        .gap(8.0)
                        .child(rail_row)
                        .child(content_col)
                }
                TimelineMode::Right => {
                    let content_col = col()
                        .w_full()
                        .px(6.0)
                        .items_center()
                        .gap(2.0)
                        .children(title_node)
                        .child(body_node);
                    col()
                        .w(0.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .justify_end()
                        .items_center()
                        .gap(8.0)
                        .child(content_col)
                        .child(rail_row)
                }
                TimelineMode::Alternate => {
                    let top_slot = col().w_full().min_h(40.0).justify_end().items_center().px(6.0).gap(2.0);
                    let bot_slot = col().w_full().min_h(40.0).items_center().px(6.0).gap(2.0);
                    if i % 2 == 0 {
                        col()
                            .w(0.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .items_center()
                            .gap(8.0)
                            .child(top_slot.children(title_node))
                            .child(rail_row)
                            .child(bot_slot.child(body_node))
                    } else {
                        col()
                            .w(0.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .items_center()
                            .gap(8.0)
                            .child(top_slot.child(body_node))
                            .child(rail_row)
                            .child(bot_slot.children(title_node))
                    }
                }
            };
            h_row = h_row.child(self.parts.apply_part(TimelinePart::Item, cell, theme));
        }
        h_row
    }
}
