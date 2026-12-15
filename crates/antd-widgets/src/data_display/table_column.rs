//! Column definitions, multi-column sorting models, cell merge spans, grouped headers,
//! special marker columns (`EXPAND_COLUMN`, `SELECTION_COLUMN`), and sub-part contracts for [`Table`](super::Table).

use std::cmp::Ordering;
use std::rc::Rc;

use rune::{Align, El, text};

use crate::context::UiCtx;
use crate::data_display::table_filter::{
    TableFilterDropdownCtx, TableFilterDropdownFn, TableFilterMode, TableFilterOption,
};
use crate::layout::grid::{Breakpoint, ScreenMap};
use crate::primitives::{IconSource, Slot};

/// Special column key constant for reordering the expandable column inside `Table::columns`.
pub const EXPAND_COLUMN: &str = "__antd_expand_column__";

/// Special column key constant for reordering the row selection column inside `Table::columns`.
pub const SELECTION_COLUMN: &str = "__antd_selection_column__";

/// Sub-part identifiers for [`Table`](super::Table) customization via `PartModifiers<TablePart>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TablePart {
    Root,
    Header,
    HeaderCell,
    Body,
    Row,
    Cell,
    Pagination,
    ExpandIcon,
    SelectionCell,
    Summary,
    Empty,
}

/// Column sort direction (`Ascend` or `Descend`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortOrder {
    Ascend,
    Descend,
}

/// Active sort state for one column (supporting multi-column priority ranking).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSortState {
    pub column_key: String,
    pub order: SortOrder,
    pub priority: i32,
}

impl TableSortState {
    pub fn new(column_key: impl Into<String>, order: SortOrder, priority: i32) -> Self {
        Self {
            column_key: column_key.into(),
            order,
            priority,
        }
    }
}

/// Sticky edge for pinned horizontal columns (`table/demo/fixed-columns.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableFixed {
    Left,
    Right,
}

/// Cell span descriptor returned by `TableColumn::on_cell` (`table/demo/colspan-rowspan.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCellSpan {
    pub col_span: usize,
    pub row_span: usize,
}

impl Default for TableCellSpan {
    fn default() -> Self {
        Self {
            col_span: 1,
            row_span: 1,
        }
    }
}

impl TableCellSpan {
    pub const fn new(col_span: usize, row_span: usize) -> Self {
        Self { col_span, row_span }
    }

    pub const fn hidden() -> Self {
        Self {
            col_span: 0,
            row_span: 0,
        }
    }
}

/// Sorter tooltip activation target (`table/demo/order-column` & `Table` `showSorterTooltip`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableSorterTooltipMode {
    #[default]
    FullHeader,
    SorterIcon,
    Disabled,
}

/// Row selection input kind (`Checkbox` or `Radio`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableSelectionType {
    #[default]
    Checkbox,
    Radio,
}

/// Table pagination placement (`top` / `bottom` aligned Left/Center/Right).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TablePaginationPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

/// Column width specification inside [`Table`](super::Table).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnWidth {
    Fixed(f32),
    Flex(f32),
}

/// Shared column defaults applied via `Table::column_defaults` (`table/demo/column-defaults.tsx`).
#[derive(Clone, Debug, Default)]
pub struct TableColumnDefaults {
    pub align: Option<Align>,
    pub ellipsis: Option<bool>,
    pub sort_directions: Option<Vec<SortOrder>>,
    pub filter_multiple: Option<bool>,
    pub sorter_tooltip: Option<TableSorterTooltipMode>,
}

/// Typed column specification for [`Table`](super::Table).
pub struct TableColumn<T: 'static> {
    pub key: String,
    pub title: String,
    pub width: ColumnWidth,
    pub align: Align,
    pub sortable: bool,
    pub ellipsis: bool,
    pub responsive: Option<Vec<Breakpoint>>,
    pub filters: Vec<TableFilterOption>,
    pub filterable: bool,
    pub filter_multiple: bool,
    pub filter_icon: Option<IconSource>,
    pub filter_match: Option<Rc<dyn Fn(&T, &str) -> bool>>,
    pub render: Rc<dyn Fn(&T, usize, &UiCtx) -> El>,
    pub title_slot: Option<Slot>,
    pub hidden: bool,
    pub fixed: Option<TableFixed>,
    pub sort_directions: Vec<SortOrder>,
    pub default_sort_order: Option<SortOrder>,
    pub sorter_multiple: Option<i32>,
    pub comparator: Option<Rc<dyn Fn(&T, &T) -> Ordering>>,
    pub text_sort_key: Option<Rc<dyn Fn(&T) -> String>>,
    pub sorter_tooltip: Option<TableSorterTooltipMode>,
    pub filter_mode: TableFilterMode,
    pub filter_search: bool,
    pub default_filtered_values: Vec<String>,
    pub filter_dropdown: Option<TableFilterDropdownFn>,
    pub on_cell: Option<Rc<dyn Fn(&T, usize) -> TableCellSpan>>,
    pub header_col_span: Option<usize>,
    pub ellipsis_tooltip: Option<Rc<dyn Fn(&T, usize, &UiCtx) -> El>>,
    pub ellipsis_show_title: bool,
    pub children: Vec<TableColumn<T>>,
    pub drag_handle: bool,
    pub align_explicit: bool,
    pub ellipsis_explicit: bool,
}

impl<T: 'static> Clone for TableColumn<T> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            title: self.title.clone(),
            width: self.width,
            align: self.align,
            sortable: self.sortable,
            ellipsis: self.ellipsis,
            responsive: self.responsive.clone(),
            filters: self.filters.clone(),
            filterable: self.filterable,
            filter_multiple: self.filter_multiple,
            filter_icon: self.filter_icon.clone(),
            filter_match: self.filter_match.clone(),
            render: self.render.clone(),
            title_slot: self.title_slot.clone(),
            hidden: self.hidden,
            fixed: self.fixed,
            sort_directions: self.sort_directions.clone(),
            default_sort_order: self.default_sort_order,
            sorter_multiple: self.sorter_multiple,
            comparator: self.comparator.clone(),
            text_sort_key: self.text_sort_key.clone(),
            sorter_tooltip: self.sorter_tooltip,
            filter_mode: self.filter_mode,
            filter_search: self.filter_search,
            default_filtered_values: self.default_filtered_values.clone(),
            filter_dropdown: self.filter_dropdown.clone(),
            on_cell: self.on_cell.clone(),
            header_col_span: self.header_col_span,
            ellipsis_tooltip: self.ellipsis_tooltip.clone(),
            ellipsis_show_title: self.ellipsis_show_title,
            children: self.children.clone(),
            drag_handle: self.drag_handle,
            align_explicit: self.align_explicit,
            ellipsis_explicit: self.ellipsis_explicit,
        }
    }
}

impl<T: 'static> TableColumn<T> {
    fn base_empty(key: String, title: String, width: ColumnWidth, render: Rc<dyn Fn(&T, usize, &UiCtx) -> El>) -> Self {
        Self {
            key,
            title,
            width,
            align: Align::Start,
            sortable: false,
            ellipsis: false,
            responsive: None,
            filters: Vec::new(),
            filterable: false,
            filter_multiple: true,
            filter_icon: None,
            filter_match: None,
            render,
            title_slot: None,
            hidden: false,
            fixed: None,
            sort_directions: vec![SortOrder::Ascend, SortOrder::Descend],
            default_sort_order: None,
            sorter_multiple: None,
            comparator: None,
            text_sort_key: None,
            sorter_tooltip: None,
            filter_mode: TableFilterMode::List,
            filter_search: false,
            default_filtered_values: Vec::new(),
            filter_dropdown: None,
            on_cell: None,
            header_col_span: None,
            ellipsis_tooltip: None,
            ellipsis_show_title: true,
            children: Vec::new(),
            drag_handle: false,
            align_explicit: false,
            ellipsis_explicit: false,
        }
    }

    /// Plain text column displaying `extract(row)` (`min_w(0.0)` and wrapping when not ellipsis).
    pub fn text(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        extract: impl Fn(&T) -> String + 'static,
    ) -> Self {
        let ext = Rc::new(extract);
        let ext_r = ext.clone();
        let ext_s = ext.clone();
        let ext_f = ext.clone();
        let mut col = Self::base_empty(
            key.into(),
            title.into(),
            width,
            Rc::new(move |item, _, cx| {
                let theme = cx.theme();
                text(ext_r(item))
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22))
                    .w_full()
                    .min_w(0.0)
                    .wrap()
            }),
        );
        col.text_sort_key = Some(ext_s);
        col.filter_match = Some(Rc::new(move |item, val| ext_f(item).contains(val)));
        col
    }

    /// Single-line truncated text column (`ellipsis: true`).
    pub fn ellipsis_text(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        extract: impl Fn(&T) -> String + 'static,
    ) -> Self {
        let ext = Rc::new(extract);
        let ext_r = ext.clone();
        let ext_s = ext.clone();
        let ext_f = ext.clone();
        let mut col = Self::base_empty(
            key.into(),
            title.into(),
            width,
            Rc::new(move |item, _, cx| {
                let theme = cx.theme();
                text(ext_r(item))
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22))
                    .w_full()
                    .min_w(0.0)
                    .truncate()
            }),
        );
        col.ellipsis = true;
        col.ellipsis_explicit = true;
        col.text_sort_key = Some(ext_s);
        col.filter_match = Some(Rc::new(move |item, val| ext_f(item).contains(val)));
        col
    }

    /// Custom element cell renderer column.
    pub fn custom(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        render: impl Fn(&T, usize, &UiCtx) -> El + 'static,
    ) -> Self {
        Self::base_empty(key.into(), title.into(), width, Rc::new(render))
    }

    /// Grouped column header containing nested child columns (`table/demo/grouping-columns.tsx`).
    pub fn group(
        key: impl Into<String>,
        title: impl Into<String>,
        children: Vec<TableColumn<T>>,
    ) -> Self {
        let mut col = Self::base_empty(
            key.into(),
            title.into(),
            ColumnWidth::Flex(1.0),
            Rc::new(|_, _, _| rune::el()),
        );
        col.children = children;
        col
    }

    /// Marker column placing the expandable control column at this exact position (`order-column`).
    pub fn expand_column() -> Self {
        Self::base_empty(
            EXPAND_COLUMN.to_owned(),
            String::new(),
            ColumnWidth::Fixed(48.0),
            Rc::new(|_, _, _| rune::el()),
        )
    }

    /// Marker column placing the row-selection control column at this exact position (`order-column`).
    pub fn selection_column() -> Self {
        Self::base_empty(
            SELECTION_COLUMN.to_owned(),
            String::new(),
            ColumnWidth::Fixed(48.0),
            Rc::new(|_, _, _| rune::el()),
        )
    }

    /// Dedicated drag-handle column (`table/demo/drag-sorting-handler.tsx`).
    pub fn drag_handle_column(key: impl Into<String>, title: impl Into<String>) -> Self {
        let mut col = Self::base_empty(
            key.into(),
            title.into(),
            ColumnWidth::Fixed(48.0),
            Rc::new(|_, _, _| rune::el()),
        );
        col.drag_handle = true;
        col.align = Align::Center;
        col.align_explicit = true;
        col
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self.ellipsis_explicit = true;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self.align_explicit = true;
        self
    }

    pub fn responsive(mut self, breakpoints: impl Into<Vec<Breakpoint>>) -> Self {
        self.responsive = Some(breakpoints.into());
        self
    }

    pub fn filters(mut self, filters: Vec<TableFilterOption>) -> Self {
        self.filters = filters;
        self.filterable = true;
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn filter_multiple(mut self, multiple: bool) -> Self {
        self.filter_multiple = multiple;
        self
    }

    pub fn filter_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.filter_icon = Some(icon.into());
        self
    }

    pub fn on_filter_match(mut self, f: impl Fn(&T, &str) -> bool + 'static) -> Self {
        self.filter_match = Some(Rc::new(f));
        self
    }

    pub fn title_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.title_slot = Some(slot.into());
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn fixed(mut self, fixed: TableFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }

    pub fn sort_directions(mut self, dirs: Vec<SortOrder>) -> Self {
        if !dirs.is_empty() {
            self.sort_directions = dirs;
        }
        self
    }

    pub fn default_sort_order(mut self, order: SortOrder) -> Self {
        self.default_sort_order = Some(order);
        self.sortable = true;
        self
    }

    /// Assigns multi-column priority rank (`sorter: { multiple: rank }`, `multiple-sorter.tsx`).
    pub fn sorter_multiple(mut self, priority: i32) -> Self {
        self.sorter_multiple = Some(priority);
        self.sortable = true;
        self
    }

    /// Configures a typed row comparator for automatic sorting (`sortable(true)` enabled).
    pub fn comparator(mut self, f: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.comparator = Some(Rc::new(f));
        self.sortable = true;
        self
    }

    pub fn sorter_tooltip(mut self, mode: TableSorterTooltipMode) -> Self {
        self.sorter_tooltip = Some(mode);
        self
    }

    pub fn filter_mode(mut self, mode: TableFilterMode) -> Self {
        self.filter_mode = mode;
        self
    }

    pub fn filter_search(mut self, enable: bool) -> Self {
        self.filter_search = enable;
        self
    }

    pub fn default_filtered_values(mut self, values: Vec<String>) -> Self {
        self.default_filtered_values = values;
        self
    }

    /// Custom filter popup panel (`table/demo/custom-filter-panel.tsx`).
    pub fn filter_dropdown(
        mut self,
        f: impl Fn(&UiCtx, &TableFilterDropdownCtx) -> El + 'static,
    ) -> Self {
        self.filter_dropdown = Some(Rc::new(f));
        self.filterable = true;
        self
    }

    /// Per-cell `colSpan`/`rowSpan` merge descriptor (`table/demo/colspan-rowspan.tsx`).
    pub fn on_cell(mut self, f: impl Fn(&T, usize) -> TableCellSpan + 'static) -> Self {
        self.on_cell = Some(Rc::new(f));
        self
    }

    /// Merged header `colSpan` (`0` skips cell, `>1` spans subsequent sibling headers).
    pub fn header_col_span(mut self, span: usize) -> Self {
        self.header_col_span = Some(span);
        self
    }

    /// Custom hover tooltip content for truncated `ellipsis` cells (`ellipsis-custom-tooltip.tsx`).
    pub fn ellipsis_tooltip(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.ellipsis_tooltip = Some(Rc::new(f));
        self.ellipsis = true;
        self.ellipsis_explicit = true;
        self
    }

    pub fn ellipsis_show_title(mut self, show: bool) -> Self {
        self.ellipsis_show_title = show;
        self
    }

    pub fn children(mut self, children: Vec<TableColumn<T>>) -> Self {
        self.children = children;
        self
    }
}

/// Checks if `col` is visible at `viewport_w` given `.hidden` and `.responsive`.
pub(crate) fn is_column_visible_at<T: 'static>(col: &TableColumn<T>, viewport_w: f32) -> bool {
    if col.hidden {
        return false;
    }
    let Some(bps) = &col.responsive else {
        return true;
    };
    if bps.is_empty() {
        return true;
    }
    let scr = ScreenMap::from_width(viewport_w);
    bps.iter().any(|bp| match bp {
        Breakpoint::Xs => scr.xs,
        Breakpoint::Sm => scr.sm,
        Breakpoint::Md => scr.md,
        Breakpoint::Lg => scr.lg,
        Breakpoint::Xl => scr.xl,
        Breakpoint::Xxl => scr.xxl,
    })
}

/// Flattens grouped columns into visible leaf columns in visual order.
pub(crate) fn collect_visible_leaves<T: 'static>(
    cols: &[TableColumn<T>],
    viewport_w: f32,
    out: &mut Vec<TableColumn<T>>,
) {
    for c in cols {
        if !is_column_visible_at(c, viewport_w) {
            continue;
        }
        if c.children.is_empty() {
            out.push(c.clone());
        } else {
            collect_visible_leaves(&c.children, viewport_w, out);
        }
    }
}

/// Computes maximum nesting depth of a visible column forest (1 for flat headers).
pub(crate) fn max_header_depth<T: 'static>(cols: &[TableColumn<T>], viewport_w: f32) -> usize {
    let mut max_d = 1usize;
    for c in cols {
        if !is_column_visible_at(c, viewport_w) {
            continue;
        }
        if !c.children.is_empty() {
            let sub = max_header_depth(&c.children, viewport_w);
            max_d = max_d.max(1 + sub);
        }
    }
    max_d
}

/// Counts visible leaf descendants under `col` (`>= 1` if leaf).
pub(crate) fn leaf_count<T: 'static>(col: &TableColumn<T>, viewport_w: f32) -> usize {
    if !is_column_visible_at(col, viewport_w) {
        return 0;
    }
    if col.children.is_empty() {
        return 1;
    }
    col.children
        .iter()
        .map(|c| leaf_count(c, viewport_w))
        .sum()
}
