//! Ant Design `Table<T>` supporting multi-column priority sorting, list/tree/search/custom
//! `filterDropdown` popups via `&UiCtx`, `rowSelection` (`Checkbox`/`Radio`/custom dropdown),
//! expandable rows & nested tables & hierarchical `tree-data`, `sticky` headers & `fixed`
//! left/right columns, `colSpan`/`rowSpan` merging, row & column drag-sorting with Escape
//! rollback, virtualized rows (`virtual_rows_erased`), summary rows, grouped headers, and parts.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{El, StateAccess, Tx, TxHandler};

use crate::context::UiCtx;
use crate::data_display::table_filter::TableFilterHandler;
use crate::navigation::pagination::PageChangeHandler;
use crate::primitives::{PartModifiers, Slot};
use crate::theme::AntTheme;
use crate::types::ComponentSize;

#[path = "table_body.rs"]
mod table_body;
#[path = "table_build.rs"]
mod table_build;
#[path = "table_header.rs"]
mod table_header;
#[path = "table_drag.rs"]
mod table_drag;
#[path = "table_expand.rs"]
mod table_expand;
#[path = "table_sticky.rs"]
mod table_sticky;

use table_drag::TableReorderHandler;
use table_expand::ChildrenSliceFn;

pub use crate::data_display::table_column::{
    ColumnWidth, EXPAND_COLUMN as TABLE_EXPAND_COLUMN, SELECTION_COLUMN as TABLE_SELECTION_COLUMN,
    SortOrder, TableCellSpan, TableColumn, TableColumnDefaults, TableFixed, TablePart,
    TablePaginationPosition, TableSelectionType, TableSortState, TableSorterTooltipMode,
};
pub use crate::data_display::table_filter::{
    TableFilterDropdownCtx, TableFilterMode, TableFilterOption, reset_table_filters_in_store,
};
pub use table_expand::{
    TableExpandIconProps, TableExpandable, TableRowSelection, TableSelectionItem,
    TableSelectionItemKind,
};
pub use table_sticky::{
    TablePaginationConfig, TableSticky, TableSummaryCell, TableSummaryFixed, TableSummaryRow,
};

type KeyHandler<T> = Rc<dyn Fn(&T) -> String>;
type SortHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
type MultiSortHandler = Rc<dyn Fn(StateAccess<'_>, &[TableSortState], &mut Tx)>;
type ToggleRowHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Ant Design `Table<T>` component (`data_display::table`).
pub struct Table<'a, T: 'static> {
    pub(crate) key: String,
    pub(crate) columns: Vec<TableColumn<T>>,
    pub(crate) rows: &'a [T],
    pub(crate) row_key: KeyHandler<T>,
    pub(crate) size: ComponentSize,
    pub(crate) bordered: bool,
    pub(crate) loading: bool,
    pub(crate) show_header: bool,
    pub(crate) show_sorter_tooltip: bool,
    pub(crate) sorter_tooltip_mode: TableSorterTooltipMode,
    pub(crate) empty_text: Option<String>,
    pub(crate) empty_slot: Option<Slot>,
    pub(crate) scroll_x: Option<f32>,
    pub(crate) scroll_y: Option<f32>,
    pub(crate) auto_height: bool,
    pub(crate) sticky: Option<TableSticky>,
    pub(crate) virtual_height: Option<f32>,
    pub(crate) virtual_row_height: Option<f32>,
    pub(crate) scroll_to_row: Option<(String, u64)>,
    pub(crate) title: Option<El>,
    pub(crate) footer: Option<El>,
    pub(crate) summary: Option<El>,
    pub(crate) summary_rows: Vec<TableSummaryRow>,
    pub(crate) sort: Option<(&'a str, SortOrder)>,
    pub(crate) multi_sorts: Option<Vec<TableSortState>>,
    pub(crate) filtered_values: Option<&'a HashMap<String, Vec<String>>>,
    pub(crate) selected_keys: Option<&'a [String]>,
    pub(crate) row_selection_cfg: Option<TableRowSelection<T>>,
    pub(crate) expandable: Option<TableExpandable<T>>,
    pub(crate) children_column: Option<ChildrenSliceFn<T>>,
    pub(crate) indent_size: f32,
    pub(crate) pagination: Option<(usize, usize, usize)>,
    pub(crate) pagination_cfg: Option<TablePaginationConfig>,
    pub(crate) column_defaults: Option<TableColumnDefaults>,
    pub(crate) draggable_rows: bool,
    pub(crate) draggable_columns: bool,
    pub(crate) on_sort: Option<SortHandler>,
    pub(crate) on_sort_multi: Option<MultiSortHandler>,
    pub(crate) on_filter: Option<TableFilterHandler>,
    pub(crate) on_toggle_row: Option<ToggleRowHandler>,
    pub(crate) on_toggle_all: Option<TxHandler>,
    pub(crate) on_page_change: Option<PageChangeHandler>,
    pub(crate) on_row_reorder: Option<TableReorderHandler>,
    pub(crate) on_col_reorder: Option<TableReorderHandler>,
    pub(crate) parts: PartModifiers<TablePart>,
}


impl<'a, T: 'static> Table<'a, T> {
    /// Creates a new `Table` with explicit `key`, columns, row slice, and row-key extractor.
    pub fn new(
        key: impl Into<String>,
        columns: Vec<TableColumn<T>>,
        rows: &'a [T],
        row_key: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            columns,
            rows,
            row_key: Rc::new(row_key),
            size: ComponentSize::Middle,
            bordered: false,
            loading: false,
            show_header: true,
            show_sorter_tooltip: true,
            sorter_tooltip_mode: TableSorterTooltipMode::FullHeader,
            empty_text: None,
            empty_slot: None,
            scroll_x: None,
            scroll_y: None,
            auto_height: false,
            sticky: None,
            virtual_height: None,
            virtual_row_height: None,
            scroll_to_row: None,
            title: None,
            footer: None,
            summary: None,
            summary_rows: Vec::new(),
            sort: None,
            multi_sorts: None,
            filtered_values: None,
            selected_keys: None,
            row_selection_cfg: None,
            expandable: None,
            children_column: None,
            indent_size: 15.0,
            pagination: None,
            pagination_cfg: None,
            column_defaults: None,
            draggable_rows: false,
            draggable_columns: false,
            on_sort: None,
            on_sort_multi: None,
            on_filter: None,
            on_toggle_row: None,
            on_toggle_all: None,
            on_page_change: None,
            on_row_reorder: None,
            on_col_reorder: None,
            parts: PartModifiers::new(),
        }
    }

    /// Programmatically scrolls a virtual or scrollable table to `row_key`.
    pub fn scroll_to_tx(tx: &mut Tx, table_key: &str, row_key: &str, offset: f32) {
        tx.scroll_key_to(format!("{table_key}/row-{row_key}"), offset);
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn show_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn show_sorter_tooltip(mut self, show: bool) -> Self {
        self.show_sorter_tooltip = show;
        self.sorter_tooltip_mode = if show {
            TableSorterTooltipMode::FullHeader
        } else {
            TableSorterTooltipMode::Disabled
        };
        self
    }

    pub fn sorter_tooltip_mode(mut self, mode: TableSorterTooltipMode) -> Self {
        self.sorter_tooltip_mode = mode;
        self.show_sorter_tooltip = mode != TableSorterTooltipMode::Disabled;
        self
    }

    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    pub fn empty_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.empty_slot = Some(slot.into());
        self
    }

    pub fn scroll_x(mut self, min_width: f32) -> Self {
        self.scroll_x = Some(min_width.max(200.0));
        self
    }

    pub fn scroll_y(mut self, height: f32) -> Self {
        self.scroll_y = Some(height.max(80.0));
        self
    }

    pub fn auto_height(mut self, auto_h: bool) -> Self {
        self.auto_height = auto_h;
        self
    }

    /// Enables sticky header / bottom summary behavior (`table/demo/sticky.tsx`).
    pub fn sticky(mut self, sticky: bool) -> Self {
        self.sticky = sticky.then(TableSticky::new);
        self
    }

    /// Configures sticky header & scrollbar offsets (`table/demo/sticky.tsx`).
    pub fn sticky_config(mut self, cfg: TableSticky) -> Self {
        self.sticky = Some(cfg);
        self
    }

    /// Enables virtualized body rendering (`El::virtual_rows_erased`) with fixed scroll height.
    pub fn virtual_scroll(mut self, height: f32) -> Self {
        self.virtual_height = Some(height.max(80.0));
        self
    }

    pub fn virtual_row_height(mut self, row_h: f32) -> Self {
        self.virtual_row_height = Some(row_h.max(24.0));
        self
    }

    pub fn scroll_to(mut self, row_key: impl Into<String>, seq: u64) -> Self {
        self.scroll_to_row = Some((row_key.into(), seq));
        self
    }

    pub fn title(mut self, title: El) -> Self {
        self.title = Some(title);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn summary(mut self, summary: El) -> Self {
        self.summary = Some(summary);
        self
    }

    pub fn summary_rows(mut self, rows: Vec<TableSummaryRow>) -> Self {
        self.summary_rows = rows;
        self
    }

    pub fn sort(mut self, col_key: &'a str, order: SortOrder) -> Self {
        self.sort = Some((col_key, order));
        self
    }

    pub fn sort_opt(mut self, sort: Option<(&'a str, SortOrder)>) -> Self {
        self.sort = sort;
        self
    }

    pub fn sort_multi(mut self, sorts: Vec<TableSortState>) -> Self {
        self.multi_sorts = Some(sorts);
        self
    }

    pub fn filtered_values(mut self, values: &'a HashMap<String, Vec<String>>) -> Self {
        self.filtered_values = Some(values);
        self
    }

    pub fn row_selection(mut self, selected: &'a [String]) -> Self {
        self.selected_keys = Some(selected);
        self
    }

    pub fn row_selection_config(mut self, cfg: TableRowSelection<T>) -> Self {
        self.row_selection_cfg = Some(cfg);
        self
    }

    pub fn expandable(mut self, exp: TableExpandable<T>) -> Self {
        self.expandable = Some(exp);
        self
    }

    /// Hierarchical `tree-data` children extractor (`table/demo/tree-data.tsx`).
    pub fn children_column<F>(mut self, f: F) -> Self
    where
        F: for<'r> Fn(&'r T) -> &'r [T] + 'static,
    {
        self.children_column = Some(Rc::new(f));
        self
    }

    pub fn indent_size(mut self, indent: f32) -> Self {
        self.indent_size = indent.max(0.0);
        self
    }

    pub fn pagination(mut self, current: usize, page_size: usize, total: usize) -> Self {
        self.pagination = Some((current, page_size, total));
        self
    }

    pub fn pagination_config(mut self, cfg: TablePaginationConfig) -> Self {
        self.pagination_cfg = Some(cfg);
        self
    }

    pub fn column_defaults(mut self, defaults: TableColumnDefaults) -> Self {
        self.column_defaults = Some(defaults);
        self
    }

    pub fn draggable_rows(mut self, enable: bool) -> Self {
        self.draggable_rows = enable;
        self
    }

    pub fn draggable_columns(mut self, enable: bool) -> Self {
        self.draggable_columns = enable;
        self
    }

    pub fn parts(mut self, parts: PartModifiers<TablePart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn part(mut self, part: TablePart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_sort = Some(Rc::new(move |s: StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_sort_multi<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[TableSortState], &mut Tx) + 'static,
    ) -> Self {
        self.on_sort_multi = Some(Rc::new(move |s: StateAccess<'_>, sorts, tx| {
            f(s.downcast::<S>(), sorts, tx);
        }));
        self
    }

    pub fn on_filter<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_filter = Some(Rc::new(move |s: StateAccess<'_>, ck, vals, tx| {
            f(s.downcast::<S>(), ck, vals, tx);
        }));
        self
    }

    pub fn on_toggle_row<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle_row = Some(Rc::new(move |s: StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_toggle_all<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_all = Some(TxHandler::new(f));
        self
    }

    pub fn on_page_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_page_change = Some(Rc::new(move |s: StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub fn on_row_reorder<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_row_reorder = Some(Rc::new(move |s: StateAccess<'_>, order, tx| {
            f(s.downcast::<S>(), order, tx);
        }));
        self
    }

    pub fn on_col_reorder<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_col_reorder = Some(Rc::new(move |s: StateAccess<'_>, order, tx| {
            f(s.downcast::<S>(), order, tx);
        }));
        self
    }

    /// Builds the `Table` element under `&UiCtx`.
    #[allow(clippy::too_many_lines)]
    pub fn build(self, cx: &UiCtx) -> El {
        table_build::build_table(self, cx)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, text};

    use super::*;
    use crate::data_display::Tag;
    use crate::theme::{AntTheme, ThemeConfig};

    #[test]
    fn table_cells_wrap_within_fixed_and_flex_columns_without_collision() {
        struct R {
            prop: &'static str,
            desc: &'static str,
            tag: &'static str,
        }
        let rows = vec![R {
            prop: "default_open",
            desc: "Very long explanatory description across flex column width without any clipping or collision.",
            tag: "Boolean",
        }];
        let view = |rows: &Vec<R>, _cx: &mut Cx<Vec<R>>| {
            let ui = UiCtx::standalone(&AntTheme::from_config(&ThemeConfig::default()));
            let tbl = Table::new(
                "u-tbl",
                vec![
                    TableColumn::custom("prop", "属性", ColumnWidth::Fixed(196.0), |r: &R, _, cx| {
                        text(r.prop).font(cx.theme().font_base()).color(cx.theme().color_text).w_full().min_w(0.0).wrap()
                    }),
                    TableColumn::text("desc", "说明", ColumnWidth::Flex(2.0), |r: &R| r.desc.into()),
                    TableColumn::custom("tag", "标签", ColumnWidth::Fixed(120.0), |r: &R, _, cx| {
                        Tag::new(r.tag).build(cx)
                    }),
                ],
                rows,
                |r| r.prop.into(),
            )
            .build(&ui);
            col().w(680.0).child(tbl)
        };
        let mut rt = Runtime::new(rows, view, (720.0, 420.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let row_box = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("u-tbl/row-default_open"))
            .unwrap();
        assert!(row_box.rect[3] >= 36.0);
    }
}
