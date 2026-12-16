//! Ant Design `Descriptions`, `Empty`, `Statistic`, and `Countdown` (`Data Display`).

#[path = "empty_stat.rs"]
pub mod empty_stat;
pub use empty_stat::{
    Countdown, Empty, EmptyPart, Statistic, StatisticPart, format_statistic_number,
};

use rune::{El, col, row, text};

use crate::context::UiCtx;
use crate::primitives::PartModifiers;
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

/// Semantic sub-parts of [`Descriptions`] customisable via [`PartModifiers<DescriptionsPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DescriptionsPart {
    Root,
    Header,
    Title,
    Extra,
    Table,
    Row,
    Label,
    Content,
}

/// Column or item span specification supporting fixed counts, `'filled'` row fill (`descriptions/demo/block.tsx`),
/// and viewport-responsive breakpoint overrides (`descriptions/demo/responsive.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescriptionSpan {
    Fixed(usize),
    Filled,
    Responsive {
        xs: Option<usize>,
        sm: Option<usize>,
        md: Option<usize>,
        lg: Option<usize>,
        xl: Option<usize>,
        xxl: Option<usize>,
    },
}

impl DescriptionSpan {
    pub fn responsive(
        xs: Option<usize>,
        sm: Option<usize>,
        md: Option<usize>,
        lg: Option<usize>,
        xl: Option<usize>,
        xxl: Option<usize>,
    ) -> Self {
        Self::Responsive { xs, sm, md, lg, xl, xxl }
    }

    pub fn resolve_cols(self, viewport_w: f32, default_cols: usize) -> usize {
        match self {
            Self::Fixed(n) => n.clamp(1, 12),
            Self::Filled => default_cols.clamp(1, 12),
            Self::Responsive { xs, sm, md, lg, xl, xxl } => {
                resolve_breakpoint_usize(viewport_w, xs, sm, md, lg, xl, xxl)
                    .unwrap_or(default_cols)
                    .clamp(1, 12)
            }
        }
    }

    pub fn resolve_item_span(self, viewport_w: f32, cols: usize, used: usize, fallback: usize) -> usize {
        match self {
            Self::Fixed(n) => n.max(1).min(cols),
            Self::Filled => {
                let rem = cols.saturating_sub(used);
                if rem == 0 { cols } else { rem }
            }
            Self::Responsive { xs, sm, md, lg, xl, xxl } => {
                resolve_breakpoint_usize(viewport_w, xs, sm, md, lg, xl, xxl)
                    .unwrap_or(fallback)
                    .max(1)
                    .min(cols)
            }
        }
    }
}

fn resolve_breakpoint_usize(
    viewport_w: f32,
    xs: Option<usize>,
    sm: Option<usize>,
    md: Option<usize>,
    lg: Option<usize>,
    xl: Option<usize>,
    xxl: Option<usize>,
) -> Option<usize> {
    let w = if viewport_w <= 0.0 { 1280.0 } else { viewport_w };
    let candidates: [(f32, Option<usize>); 6] = [
        (1600.0, xxl),
        (1200.0, xl),
        (992.0, lg),
        (768.0, md),
        (576.0, sm),
        (0.0, xs),
    ];
    for (min_w, val) in candidates {
        if w >= min_w {
            if let Some(v) = val {
                return Some(v);
            }
        }
    }
    None
}

/// One key-value item inside `Descriptions` with optional fixed, `'filled'`, or responsive `span`.
pub struct DescriptionItem {
    pub label: String,
    pub value: El,
    pub span: usize,
    span_spec: Option<DescriptionSpan>,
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
            span_spec: None,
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
            span_spec: None,
        }
    }

    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self.span_spec = None;
        self
    }

    /// Configures fixed, `'filled'`, or responsive breakpoint span (`descriptions/demo/responsive.tsx`).
    pub fn span_spec(mut self, spec: DescriptionSpan) -> Self {
        self.span_spec = Some(spec);
        self
    }

    /// Expands this item to fill all remaining columns in the row (`descriptions/demo/block.tsx`).
    pub fn span_filled(mut self) -> Self {
        self.span_spec = Some(DescriptionSpan::Filled);
        self
    }
}

/// Key-value summary grid (`Descriptions`) supporting horizontal/vertical layout, bordered grid, sizes,
/// responsive breakpoints, and `'filled'` row spans.
pub struct Descriptions {
    key: Option<String>,
    title: Option<String>,
    extra: Option<El>,
    column: usize,
    column_spec: Option<DescriptionSpan>,
    bordered: bool,
    layout: DescriptionsLayout,
    size: ComponentSize,
    colon: bool,
    items: Vec<DescriptionItem>,
    parts: PartModifiers<DescriptionsPart>,
}

impl Descriptions {
    pub fn new(items: Vec<DescriptionItem>) -> Self {
        Self {
            key: None,
            title: None,
            extra: None,
            column: 3,
            column_spec: Some(DescriptionSpan::responsive(
                Some(1),
                Some(2),
                Some(3),
                Some(3),
                Some(3),
                Some(3),
            )),
            bordered: false,
            layout: DescriptionsLayout::Horizontal,
            size: ComponentSize::Large,
            colon: true,
            items,
            parts: PartModifiers::default(),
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
        self.column = col.clamp(1, 12);
        self.column_spec = None;
        self
    }

    /// Configures responsive column count per breakpoint (`descriptions/demo/responsive.tsx`).
    pub fn column_responsive(mut self, spec: DescriptionSpan) -> Self {
        self.column_spec = Some(spec);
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

    /// Customises semantic sub-parts (`Root`, `Header`, `Title`, `Extra`, `Table`, `Row`, `Label`, `Content`).
    pub fn parts(mut self, parts: PartModifiers<DescriptionsPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sel_tint = theme.primary.base.alpha(0.22);
        let cols = self
            .column_spec
            .map(|spec| spec.resolve_cols(theme.viewport_width, self.column))
            .unwrap_or(self.column);

        let (cell_px, cell_py, borderless_pb) = match self.size {
            ComponentSize::Small => (16.0, 8.0, 8.0),
            ComponentSize::Middle => (24.0, 12.0, 12.0),
            ComponentSize::Large => (24.0, 16.0, 16.0),
        };
        let mut root = col().w_full().gap(0.0).selection_group(true);
        if let Some(key) = self.key {
            root = root.key(key);
        }
        if self.title.is_some() || self.extra.is_some() {
            let mut hdr = row().w_full().pb(20.0).justify_between().center_y();
            if let Some(t) = self.title {
                let t_el = text(t)
                    .font(theme.font_lg_strong())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint);
                hdr = hdr.child(self.parts.apply_part(DescriptionsPart::Title, t_el, theme));
            }
            if let Some(ex) = self.extra {
                hdr = hdr.child(self.parts.apply_part(DescriptionsPart::Extra, ex, theme));
            }
            root = root.child(self.parts.apply_part(DescriptionsPart::Header, hdr, theme));
        }

        let mut rows_vec: Vec<Vec<(DescriptionItem, usize)>> = Vec::new();
        let mut cur_row: Vec<(DescriptionItem, usize)> = Vec::new();
        let mut used = 0usize;
        for item in self.items {
            let spec = item.span_spec.unwrap_or(DescriptionSpan::Fixed(item.span));
            let is_filled = matches!(spec, DescriptionSpan::Filled);
            if is_filled && used >= cols && !cur_row.is_empty() {
                rows_vec.push(std::mem::take(&mut cur_row));
                used = 0;
            }
            let sp = spec.resolve_item_span(theme.viewport_width, cols, used, item.span);
            if !is_filled && used + sp > cols && !cur_row.is_empty() {
                if let Some(last) = cur_row.last_mut() {
                    last.1 += cols - used;
                }
                rows_vec.push(std::mem::take(&mut cur_row));
                used = 0;
            }
            cur_row.push((item, sp));
            used += sp;
            if used >= cols {
                rows_vec.push(std::mem::take(&mut cur_row));
                used = 0;
            }
        }
        if !cur_row.is_empty() {
            if let Some(last) = cur_row.last_mut() {
                last.1 += cols - used;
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
            let row_len = r_items.len();
            if self.layout == DescriptionsLayout::Vertical && self.bordered {
                let mut lbl_row = row()
                    .w_full()
                    .items_stretch()
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                let mut val_row = row().w_full().items_stretch();
                for (ci, (item, sp)) in r_items.into_iter().enumerate() {
                    let left_b = if ci > 0 { 1.0 } else { 0.0 };
                    let lbl_cell = col()
                        .w(0.0)
                        .grow(sp as f32)
                        .min_w(0.0)
                        .justify_center()
                        .fill(theme.color_fill_alter)
                        .border_sides([0.0, 0.0, 0.0, left_b], theme.color_border_secondary)
                        .child(
                            col().w_full().px(cell_px).py(cell_py).child(
                                text(item.label)
                                    .font(theme.font_base())
                                    .color(theme.color_text_secondary)
                                    .selectable(true)
                                    .selection_color(sel_tint)
                                    .wrap(),
                            ),
                        );
                    let val_cell = col()
                        .w(0.0)
                        .grow(sp as f32)
                        .min_w(0.0)
                        .justify_center()
                        .border_sides([0.0, 0.0, 0.0, left_b], theme.color_border_secondary)
                        .child(col().w_full().px(cell_px).py(cell_py).child(item.value));
                    lbl_row = lbl_row.child(self.parts.apply_part(DescriptionsPart::Label, lbl_cell, theme));
                    val_row = val_row.child(self.parts.apply_part(DescriptionsPart::Content, val_cell, theme));
                }
                if has_next {
                    val_row = val_row.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                }
                table = table
                    .child(self.parts.apply_part(DescriptionsPart::Row, lbl_row, theme))
                    .child(self.parts.apply_part(DescriptionsPart::Row, val_row, theme));
            } else if self.layout == DescriptionsLayout::Vertical {
                let mut lbl_row = row().w_full().items_start();
                let mut val_row = row().w_full().items_start();
                for (ci, (item, sp)) in r_items.into_iter().enumerate() {
                    let item_pr = if ci + 1 < row_len { 16.0 } else { 0.0 };
                    let lbl_txt = if self.colon { format!("{}:", item.label) } else { item.label };
                    let lbl_cell = col()
                        .w(0.0)
                        .grow(sp as f32)
                        .min_w(0.0)
                        .clip_x()
                        .pb(borderless_pb)
                        .pr(item_pr)
                        .child(
                            text(lbl_txt)
                                .font(theme.font_base())
                                .color(theme.color_text_tertiary)
                                .selectable(true)
                                .selection_color(sel_tint),
                        );
                    let val_cell = col()
                        .w(0.0)
                        .grow(sp as f32)
                        .min_w(0.0)
                        .clip_x()
                        .pb(if has_next { borderless_pb } else { 0.0 })
                        .pr(item_pr)
                        .child(item.value.w_full().min_w(0.0));
                    lbl_row = lbl_row.child(self.parts.apply_part(DescriptionsPart::Label, lbl_cell, theme));
                    val_row = val_row.child(self.parts.apply_part(DescriptionsPart::Content, val_cell, theme));
                }
                table = table
                    .child(self.parts.apply_part(DescriptionsPart::Row, lbl_row, theme))
                    .child(self.parts.apply_part(DescriptionsPart::Row, val_row, theme));
            } else {
                let mut r = row().w_full().items_stretch();
                for (ci, (item, sp)) in r_items.into_iter().enumerate() {
                    if self.bordered {
                        let val_grow = (sp.saturating_mul(2).saturating_sub(1)).max(1) as f32;
                        let lbl = col()
                            .w(0.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .clip_x()
                            .justify_center()
                            .fill(theme.color_fill_alter)
                            .border_sides([0.0, 1.0, 0.0, if ci > 0 { 1.0 } else { 0.0 }], theme.color_border_secondary)
                            .child(
                                col().w_full().px(cell_px).py(cell_py).child(
                                    text(item.label)
                                        .font(theme.font_base())
                                        .color(theme.color_text_secondary)
                                        .selectable(true)
                                        .selection_color(sel_tint)
                                        .wrap(),
                                ),
                            );
                        let val = col()
                            .w(0.0)
                            .grow(val_grow)
                            .min_w(0.0)
                            .clip_x()
                            .justify_center()
                            .child(
                                col()
                                    .w_full()
                                    .px(cell_px)
                                    .py(cell_py)
                                    .child(item.value.w_full().min_w(0.0)),
                            );
                        r = r.child(
                            row()
                                .w(0.0)
                                .grow(sp as f32)
                                .min_w(0.0)
                                .items_stretch()
                                .child(self.parts.apply_part(DescriptionsPart::Label, lbl, theme))
                                .child(self.parts.apply_part(DescriptionsPart::Content, val, theme)),
                        );
                    } else {
                        let lbl_txt = if self.colon { format!("{}:", item.label) } else { item.label };
                        let lbl = text(lbl_txt)
                            .font(theme.font_base())
                            .color(theme.color_text_tertiary)
                            .selectable(true)
                            .selection_color(sel_tint);
                        let item_pr = if ci + 1 < row_len { 16.0 } else { 0.0 };
                        r = r.child(
                            row()
                                .w(0.0)
                                .grow(sp as f32)
                                .min_w(0.0)
                                .clip_x()
                                .pb(if has_next { borderless_pb } else { 0.0 })
                                .pr(item_pr)
                                .gap(8.0)
                                .items_start()
                                .child(self.parts.apply_part(DescriptionsPart::Label, lbl, theme))
                                .child(self.parts.apply_part(DescriptionsPart::Content, item.value.w(0.0).grow(1.0).min_w(0.0), theme)),
                        );
                    }
                }
                if self.bordered && has_next {
                    r = r.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                }
                table = table.child(self.parts.apply_part(DescriptionsPart::Row, r, theme));
            }
        }

        let table = self.parts.apply_part(DescriptionsPart::Table, table, theme);
        let root = self.parts.apply_part(DescriptionsPart::Root, root.child(table), theme);
        self.parts.apply_root(root, theme)
    }
}
