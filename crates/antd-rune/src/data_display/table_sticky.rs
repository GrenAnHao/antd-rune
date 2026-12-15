//! Sticky header/summary geometry, left/right pinned column offsets, summary row builders,
//! scroll & pagination configuration, and sticky edge modifiers for [`Table`](super::Table).

use rune::{Align, Color, El, spacer, text};

use crate::data_display::table_column::{
    ColumnWidth, TableColumn, TableFixed, TablePaginationPosition,
};
use crate::primitives::Slot;
use crate::theme::AntTheme;

/// Fixed placement for [`TableSummaryRow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableSummaryFixed {
    Top,
    Bottom,
}

/// One cell inside a [`TableSummaryRow`].
#[derive(Clone)]
pub struct TableSummaryCell {
    pub col_span: usize,
    pub row_span: usize,
    pub align: Align,
    pub fixed: Option<TableFixed>,
    pub content: Slot,
}

impl TableSummaryCell {
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            col_span: 1,
            row_span: 1,
            align: Align::Start,
            fixed: None,
            content: content.into(),
        }
    }

    pub fn col_span(mut self, span: usize) -> Self {
        self.col_span = span;
        self
    }

    pub fn row_span(mut self, span: usize) -> Self {
        self.row_span = span;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn fixed(mut self, fixed: TableFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }
}

/// One typed summary footer/header row (`table/demo/summary.tsx`).
#[derive(Clone, Default)]
pub struct TableSummaryRow {
    pub cells: Vec<TableSummaryCell>,
    pub fixed: Option<TableSummaryFixed>,
}

impl TableSummaryRow {
    pub fn new(cells: Vec<TableSummaryCell>) -> Self {
        Self { cells, fixed: None }
    }

    pub fn fixed(mut self, fixed: TableSummaryFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }
}

/// Sticky header/scrollbar offset configuration (`table/demo/sticky.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableSticky {
    pub offset_header: f32,
    pub offset_scroll: f32,
}

impl TableSticky {
    pub const fn new() -> Self {
        Self {
            offset_header: 0.0,
            offset_scroll: 0.0,
        }
    }

    pub const fn offset_header(mut self, offset: f32) -> Self {
        self.offset_header = offset;
        self
    }

    pub const fn offset_scroll(mut self, offset: f32) -> Self {
        self.offset_scroll = offset;
        self
    }
}

/// Extended pagination configuration (`position`, `pageSize`, `hideOnSinglePage`, etc.).
#[derive(Clone, Debug)]
pub struct TablePaginationConfig {
    pub current: usize,
    pub page_size: usize,
    pub total: usize,
    pub position: Vec<TablePaginationPosition>,
    pub show_size_changer: bool,
    pub show_quick_jumper: bool,
    pub hide_on_single_page: bool,
}

impl TablePaginationConfig {
    pub fn new(current: usize, page_size: usize, total: usize) -> Self {
        Self {
            current,
            page_size,
            total,
            position: vec![TablePaginationPosition::BottomRight],
            show_size_changer: false,
            show_quick_jumper: false,
            hide_on_single_page: false,
        }
    }

    pub fn position(mut self, pos: Vec<TablePaginationPosition>) -> Self {
        self.position = pos;
        self
    }

    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.show_size_changer = show;
        self
    }

    pub fn show_quick_jumper(mut self, show: bool) -> Self {
        self.show_quick_jumper = show;
        self
    }

    pub fn hide_on_single_page(mut self, hide: bool) -> Self {
        self.hide_on_single_page = hide;
        self
    }
}

/// Resolved rendered column slot (special expand/selection or data leaf column) with sticky geometry.
#[derive(Clone)]
pub(crate) enum TableSlotKind<T: 'static> {
    Expand,
    Selection,
    Data(TableColumn<T>),
}

#[derive(Clone)]
pub(crate) struct ResolvedColumnSlot<T: 'static> {
    pub kind: TableSlotKind<T>,
    pub key: String,
    pub width: ColumnWidth,
    pub resolved_px: f32,
    pub fixed: Option<TableFixed>,
    pub sticky_left_offset: Option<f32>,
    pub sticky_right_offset: Option<f32>,
    pub is_last_left_fixed: bool,
    pub is_first_right_fixed: bool,
}

/// Computes `sticky_left_offset` and `sticky_right_offset` across ordered rendered slots.
pub(crate) fn compute_sticky_offsets<T: 'static>(
    slots: &mut [ResolvedColumnSlot<T>],
    scroll_x: Option<f32>,
    table_avail_w: f32,
) {
    // Assign deterministic pixel widths when sticky/fixed or explicit scroll_x is active.
    let mut fixed_sum = 0.0f32;
    let mut flex_sum = 0.0f32;
    for s in slots.iter() {
        match s.width {
            ColumnWidth::Fixed(w) => fixed_sum += w,
            ColumnWidth::Flex(f) => flex_sum += f.max(0.1),
        }
    }
    let total_target = scroll_x.unwrap_or(table_avail_w).max(fixed_sum + flex_sum * 120.0);
    let rem_flex = (total_target - fixed_sum).max(flex_sum * 96.0);
    for s in slots.iter_mut() {
        s.resolved_px = match s.width {
            ColumnWidth::Fixed(w) => w,
            ColumnWidth::Flex(f) => {
                if flex_sum > 0.0 {
                    (rem_flex * (f.max(0.1) / flex_sum)).round()
                } else {
                    120.0
                }
            }
        };
    }

    let mut left_acc = 0.0f32;
    let mut last_left = None;
    for (idx, s) in slots.iter_mut().enumerate() {
        if s.fixed == Some(TableFixed::Left) {
            s.sticky_left_offset = Some(left_acc);
            left_acc += s.resolved_px;
            last_left = Some(idx);
        }
    }
    if let Some(i) = last_left {
        slots[i].is_last_left_fixed = true;
    }

    let mut right_acc = 0.0f32;
    let mut first_right = None;
    for (idx, s) in slots.iter_mut().enumerate().rev() {
        if s.fixed == Some(TableFixed::Right) {
            s.sticky_right_offset = Some(right_acc);
            right_acc += s.resolved_px;
            first_right = Some(idx);
        }
    }
    if let Some(i) = first_right {
        slots[i].is_first_right_fixed = true;
    }
}

/// Applies `sticky_left` / `sticky_right`, opaque background fill, and fixed-column shadow divider.
pub(crate) fn apply_sticky_cell_chrome<T: 'static>(
    mut cell: El,
    slot: &ResolvedColumnSlot<T>,
    bg: Color,
    theme: &AntTheme,
) -> El {
    let is_sticky = slot.sticky_left_offset.is_some() || slot.sticky_right_offset.is_some();
    if is_sticky {
        cell = cell.fill(bg);
    }
    if let Some(left) = slot.sticky_left_offset {
        cell = cell.sticky_left(left);
        if slot.is_last_left_fixed {
            cell = cell.border_sides([0.0, 1.5, 0.0, 0.0], theme.color_border_secondary);
        }
    }
    if let Some(right) = slot.sticky_right_offset {
        cell = cell.sticky_right(right);
        if slot.is_first_right_fixed {
            cell = cell.border_sides([0.0, 0.0, 0.0, 1.5], theme.color_border_secondary);
        }
    }
    cell
}

/// Builds a summary cell element with span widths and sticky offsets.
pub(crate) fn build_summary_cell_el<T: 'static>(
    cell_spec: &TableSummaryCell,
    start_slot_idx: usize,
    slots: &[ResolvedColumnSlot<T>],
    has_flex_without_scroll: bool,
    cell_pad_x: f32,
    cell_pad_y: f32,
    bordered: bool,
    bg: Color,
    cx: &crate::context::UiCtx,
) -> El {
    let theme = cx.theme();
    let span = cell_spec.col_span.max(1);
    let end_idx = (start_slot_idx + span).min(slots.len());
    let span_slots = &slots[start_slot_idx.min(slots.len())..end_idx];

    let mut el_cell = rune::row()
        .px(cell_pad_x)
        .py(cell_pad_y)
        .min_w(0.0)
        .center_y()
        .fill(bg)
        .border_sides(
            [1.0, if bordered { 1.0 } else { 0.0 }, 0.0, 0.0],
            theme.color_border_secondary,
        );

    if !has_flex_without_scroll || span_slots.iter().all(|s| matches!(s.width, ColumnWidth::Fixed(_))) {
        let sum_w: f32 = span_slots.iter().map(|s| s.resolved_px).sum();
        el_cell = el_cell.w(sum_w.max(48.0)).shrink_by(0.0);
    } else {
        let flex_sum: f32 = span_slots
            .iter()
            .map(|s| match s.width {
                ColumnWidth::Flex(f) => f.max(0.1),
                ColumnWidth::Fixed(w) => (w / 120.0).max(0.4),
            })
            .sum();
        el_cell = el_cell.grow(flex_sum.max(0.5)).shrink_by(1.0);
    }

    let rendered = match &cell_spec.content {
        Slot::Text(s) => text(s.clone())
            .font(theme.font_strong())
            .color(theme.color_text)
            .selectable(true)
            .selection_color(theme.primary.base.alpha(0.22)),
        Slot::Custom { .. } => cell_spec.content.render_el(cx),
    };
    el_cell = match cell_spec.align {
        Align::Start => el_cell.child(rendered),
        Align::Center => el_cell.center().child(rendered),
        Align::End => el_cell.child(spacer()).child(rendered),
    };
    if let Some(first) = span_slots.first() {
        el_cell = apply_sticky_cell_chrome(el_cell, first, bg, theme);
    }
    el_cell
}
