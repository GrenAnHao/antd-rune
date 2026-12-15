//! High-density virtualized desktop data grid ([`VirtualDataGrid`]) supporting 100,000+ rows,
//! sticky headers, left/right pinned columns, zero-drift column resizing with `Escape` rollback,
//! double-click auto-fit, range selection, `Mod+C` TSV clipboard export, context-aware inline
//! cell slots (`&UiCtx`), and lazy [`DesktopLocale`](crate::desktop::locale::DesktopLocale) copy.
//!
//! # Example
//!
//! ```rust
//! use std::rc::Rc;
//! use antd_rune::desktop::data_grid::{GridColumn, GridPin, VirtualDataGrid};
//! use antd_rune::prelude::*;
//!
//! struct OrderRow {
//!     id: String,
//!     amount: f64,
//! }
//!
//! let rows = Rc::new(vec![
//!     OrderRow { id: "ORD-1".into(), amount: 128.50 },
//!     OrderRow { id: "ORD-2".into(), amount: 42.00 },
//! ]);
//! let cols = vec![
//!     GridColumn::text("id", "Order ID", |r: &OrderRow| r.id.clone())
//!         .fixed(GridPin::Left)
//!         .width(120.0),
//!     GridColumn::text("amount", "Amount", |r: &OrderRow| format!("{:.2}", r.amount))
//!         .numeric(true)
//!         .width(110.0),
//! ];
//! let cx = UiCtx::standalone(&AntTheme::desktop_compact());
//! let _grid = VirtualDataGrid::new("orders", cols, rows, |r| r.id.clone()).build(&cx);
//! ```

pub mod clipboard;
pub mod header_resize;
pub mod virtual_body;

pub use clipboard::{copy_selection_to_host, is_copy_shortcut, serialize_selection_tsv};
pub use header_resize::compute_auto_fit_width;
pub use virtual_body::{GridRowKeyFn, GridRows, GridSelectionUpdate};

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use rune::{Color, El, KeyEvent, OverlayTarget, StateAccess, Tx, col, el};

use crate::context::UiCtx;
use crate::desktop::locale::DesktopLocale;
use crate::host::DesktopHost;
use crate::primitives::{SelectionMode, SelectionModel, Slot};
use crate::store::WidgetStore;
use crate::theme::AntTheme;
use crate::types::{alpha_over, rgba};

use virtual_body::{DisplayMap, compute_order_hash, resolve_display_map};

/// Horizontal pinning mode for a [`GridColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridPin {
    #[default]
    None,
    Left,
    Right,
}

/// Sort direction for a [`GridColumn`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridSortOrder {
    Ascend,
    Descend,
}

impl GridSortOrder {
    /// Returns the opposite sort direction.
    pub const fn flip(self) -> Self {
        match self {
            Self::Ascend => Self::Descend,
            Self::Descend => Self::Ascend,
        }
    }

    /// Three-state Ant Design sort cycle (`None -> Ascend -> Descend -> None`).
    pub const fn cycle(current: Option<Self>) -> Option<Self> {
        match current {
            None => Some(Self::Ascend),
            Some(Self::Ascend) => Some(Self::Descend),
            Some(Self::Descend) => None,
        }
    }

    /// `true` when ascending.
    pub const fn is_ascending(self) -> bool {
        matches!(self, Self::Ascend)
    }

    /// Applies this sort direction to an ascending [`Ordering`].
    pub const fn apply(self, ordering: Ordering) -> Ordering {
        match self {
            Self::Ascend => ordering,
            Self::Descend => ordering.reverse(),
        }
    }
}

/// Active sort column and direction for [`VirtualDataGrid`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GridSortState {
    pub column_id: String,
    pub order: GridSortOrder,
}

impl GridSortState {
    pub fn new(column_id: impl Into<String>, order: GridSortOrder) -> Self {
        Self { column_id: column_id.into(), order }
    }
}

/// Horizontal text alignment within a [`GridColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Filter menu option attached to a [`GridColumn`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GridFilterOption {
    pub text: String,
    pub value: String,
}

impl GridFilterOption {
    pub fn new(text: impl Into<String>, value: impl Into<String>) -> Self {
        Self { text: text.into(), value: value.into() }
    }
}

/// Context-aware cell renderer closure (`(&T, orig_row_index, &UiCtx) -> El`).
pub type GridCellRender<T> = Rc<dyn Fn(&T, usize, &UiCtx) -> El>;
/// Plain-text extractor used for TSV clipboard copy and column width auto-fit.
pub type GridTextFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Row comparison closure for sortable columns.
pub type GridSorter<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
/// Row filter predicate `(row, selected_filter_value) -> bool`.
pub type GridFilterFn<T> = Rc<dyn Fn(&T, &str) -> bool>;
/// Predicate marking specific rows disabled for selection/navigation.
pub type GridRowDisabledFn<T> = Rc<dyn Fn(&T, usize) -> bool>;

/// State-erased sort change callback.
pub type GridSortChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&GridSortState>, &mut Tx)>;
/// State-erased column width change callback.
pub type GridColumnResizeFn = Rc<dyn Fn(StateAccess<'_>, &str, f32, &mut Tx)>;
/// State-erased row selection change callback (receives sorted displayed indices).
pub type GridSelectionChangeFn = Rc<dyn Fn(StateAccess<'_>, &[usize], &mut Tx)>;
/// State-erased column pin change callback.
pub type GridPinChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, GridPin, &mut Tx)>;
/// State-erased filter change callback.
pub type GridFilterChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &[String], &mut Tx)>;
/// State-erased clipboard copy callback (receives generated TSV payload).
pub type GridCopyFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Column definition for [`VirtualDataGrid`].
pub struct GridColumn<T: 'static> {
    pub id: String,
    pub title: Slot,
    pub width: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub resizable: bool,
    pub fixed: GridPin,
    pub align: Option<GridAlign>,
    pub numeric: bool,
    pub sortable: bool,
    pub sorter: Option<GridSorter<T>>,
    pub filterable: bool,
    pub filters: Vec<GridFilterOption>,
    pub on_filter: Option<GridFilterFn<T>>,
    pub cell_text: Option<GridTextFn<T>>,
    pub render: Option<GridCellRender<T>>,
    pub header_tooltip: Option<String>,
}

impl<T: 'static> Clone for GridColumn<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            title: self.title.clone(),
            width: self.width,
            min_width: self.min_width,
            max_width: self.max_width,
            resizable: self.resizable,
            fixed: self.fixed,
            align: self.align,
            numeric: self.numeric,
            sortable: self.sortable,
            sorter: self.sorter.clone(),
            filterable: self.filterable,
            filters: self.filters.clone(),
            on_filter: self.on_filter.clone(),
            cell_text: self.cell_text.clone(),
            render: self.render.clone(),
            header_tooltip: self.header_tooltip.clone(),
        }
    }
}

impl<T: 'static> GridColumn<T> {
    /// Creates a column with `id` and header [`Slot`].
    pub fn new(id: impl Into<String>, title: impl Into<Slot>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            width: 140.0,
            min_width: 60.0,
            max_width: 640.0,
            resizable: true,
            fixed: GridPin::None,
            align: None,
            numeric: false,
            sortable: false,
            sorter: None,
            filterable: false,
            filters: Vec::new(),
            on_filter: None,
            cell_text: None,
            render: None,
            header_tooltip: None,
        }
    }

    /// Creates a plain-text column supplying display text, TSV copy, and auto-fit measurement.
    pub fn text(id: impl Into<String>, title: impl Into<Slot>, extract: impl Fn(&T) -> String + 'static) -> Self {
        let ext: GridTextFn<T> = Rc::new(move |item, _| extract(item));
        Self::new(id, title).cell_text_rc(ext)
    }

    pub fn width(mut self, width: f32) -> Self { if width.is_finite() && width > 0.0 { self.width = width; } self }
    pub fn min_width(mut self, min_width: f32) -> Self {
        if min_width.is_finite() && min_width > 0.0 {
            self.min_width = min_width;
            self.max_width = self.max_width.max(min_width);
        }
        self
    }
    pub fn max_width(mut self, max_width: f32) -> Self {
        if max_width.is_finite() && max_width > 0.0 { self.max_width = max_width.max(self.min_width); }
        self
    }
    pub fn resizable(mut self, resizable: bool) -> Self { self.resizable = resizable; self }
    pub fn fixed(mut self, fixed: GridPin) -> Self { self.fixed = fixed; self }
    pub fn align(mut self, align: GridAlign) -> Self { self.align = Some(align); self }
    pub fn numeric(mut self, numeric: bool) -> Self { self.numeric = numeric; self }
    pub fn sortable(mut self, sortable: bool) -> Self { self.sortable = sortable; self }
    pub fn sorter(mut self, sorter: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.sortable = true;
        self.sorter = Some(Rc::new(sorter));
        self
    }
    pub fn filterable(mut self, filterable: bool) -> Self { self.filterable = filterable; self }
    pub fn filters(mut self, filters: impl IntoIterator<Item = GridFilterOption>) -> Self {
        self.filters = filters.into_iter().collect();
        if !self.filters.is_empty() { self.filterable = true; }
        self
    }
    pub fn on_filter(mut self, predicate: impl Fn(&T, &str) -> bool + 'static) -> Self {
        self.on_filter = Some(Rc::new(predicate));
        self.filterable = true;
        self
    }
    pub fn cell_text(mut self, extract: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.cell_text = Some(Rc::new(extract));
        self
    }
    fn cell_text_rc(mut self, extract: GridTextFn<T>) -> Self { self.cell_text = Some(extract); self }
    pub fn render(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.render = Some(Rc::new(f));
        self
    }
    pub fn render_rc(mut self, f: GridCellRender<T>) -> Self { self.render = Some(f); self }
    pub fn header_tooltip(mut self, tip: impl Into<String>) -> Self {
        self.header_tooltip = Some(tip.into());
        self
    }

    pub(super) fn effective_align(&self) -> GridAlign {
        self.align.unwrap_or(if self.numeric { GridAlign::Right } else { GridAlign::Left })
    }

    pub(super) fn extract_text(&self, item: &T, orig_index: usize) -> String {
        self.cell_text.as_ref().map_or_else(String::new, |f| f(item, orig_index))
    }
}

/// High-density virtualized desktop data grid component.
pub struct VirtualDataGrid<T: 'static> {
    key: String,
    columns: Vec<GridColumn<T>>,
    rows: GridRows<T>,
    row_key: Rc<dyn Fn(&T) -> String>,
    is_row_disabled: Option<GridRowDisabledFn<T>>,
    selection_mode: SelectionMode,
    selectable: bool,
    cell_selection: bool,
    selected_indices: Option<Vec<usize>>,
    sort_state: Option<Option<GridSortState>>,
    column_widths: Option<HashMap<String, f32>>,
    pinned_columns: Option<HashMap<String, GridPin>>,
    filters: Option<HashMap<String, Vec<String>>>,
    width: Option<f32>,
    height: Option<f32>,
    fill_height: bool,
    row_height: Option<f32>,
    header_height: Option<f32>,
    bordered: bool,
    striped: bool,
    show_header: bool,
    show_footer: Option<bool>,
    copy_enabled: bool,
    empty_text: Option<String>,
    copy_label: Option<String>,
    reset_widths_label: Option<String>,
    rows_version: Option<u64>,
    on_selection_change: Option<GridSelectionChangeFn>,
    on_sort: Option<GridSortChangeFn>,
    on_column_resize: Option<GridColumnResizeFn>,
    on_pin_change: Option<GridPinChangeFn>,
    on_filter_change: Option<GridFilterChangeFn>,
    on_copy: Option<GridCopyFn>,
}

impl<T: 'static> VirtualDataGrid<T> {
    /// Creates a new [`VirtualDataGrid`] keyed by `key`.
    pub fn new(
        key: impl Into<String>,
        columns: Vec<GridColumn<T>>,
        rows: impl Into<GridRows<T>>,
        row_key: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            columns,
            rows: rows.into(),
            row_key: Rc::new(row_key),
            is_row_disabled: None,
            selection_mode: SelectionMode::Multiple,
            selectable: true,
            cell_selection: false,
            selected_indices: None,
            sort_state: None,
            column_widths: None,
            pinned_columns: None,
            filters: None,
            width: None,
            height: None,
            fill_height: false,
            row_height: None,
            header_height: None,
            bordered: true,
            striped: false,
            show_header: true,
            show_footer: None,
            copy_enabled: true,
            empty_text: None,
            copy_label: None,
            reset_widths_label: None,
            rows_version: None,
            on_selection_change: None,
            on_sort: None,
            on_column_resize: None,
            on_pin_change: None,
            on_filter_change: None,
            on_copy: None,
        }
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self { self.selection_mode = mode; self.selectable = true; self }
    pub fn selectable(mut self, selectable: bool) -> Self { self.selectable = selectable; self }
    pub fn cell_selection(mut self, enabled: bool) -> Self { self.cell_selection = enabled; self }
    pub fn selected_indices(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.selected_indices = Some(indices.into_iter().collect());
        self
    }
    pub fn sort_state(mut self, sort: Option<GridSortState>) -> Self { self.sort_state = Some(sort); self }
    pub fn column_widths(mut self, widths: HashMap<String, f32>) -> Self { self.column_widths = Some(widths); self }
    pub fn pinned_columns(mut self, pins: HashMap<String, GridPin>) -> Self { self.pinned_columns = Some(pins); self }
    pub fn filters(mut self, filters: HashMap<String, Vec<String>>) -> Self { self.filters = Some(filters); self }
    pub fn is_row_disabled(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.is_row_disabled = Some(Rc::new(f));
        self
    }
    pub fn width(mut self, width: f32) -> Self { if width.is_finite() && width > 0.0 { self.width = Some(width); } self }
    pub fn height(mut self, height: f32) -> Self { if height.is_finite() && height > 0.0 { self.height = Some(height); } self }
    pub fn fill_height(mut self, fill: bool) -> Self { self.fill_height = fill; self }
    pub fn row_height(mut self, row_height: f32) -> Self {
        if row_height.is_finite() && row_height >= 16.0 { self.row_height = Some(row_height); }
        self
    }
    pub fn header_height(mut self, header_height: f32) -> Self {
        if header_height.is_finite() && header_height >= 20.0 { self.header_height = Some(header_height); }
        self
    }
    pub fn bordered(mut self, bordered: bool) -> Self { self.bordered = bordered; self }
    pub fn striped(mut self, striped: bool) -> Self { self.striped = striped; self }
    pub fn show_header(mut self, show: bool) -> Self { self.show_header = show; self }
    pub fn show_footer(mut self, show: bool) -> Self { self.show_footer = Some(show); self }
    pub fn copy_enabled(mut self, enabled: bool) -> Self { self.copy_enabled = enabled; self }
    pub fn empty_text(mut self, text: impl Into<String>) -> Self { self.empty_text = Some(text.into()); self }
    pub fn copy_label(mut self, label: impl Into<String>) -> Self { self.copy_label = Some(label.into()); self }
    pub fn reset_widths_label(mut self, label: impl Into<String>) -> Self { self.reset_widths_label = Some(label.into()); self }
    pub fn rows_version(mut self, version: u64) -> Self { self.rows_version = Some(version); self }

    pub fn on_selection_change<S: 'static>(mut self, f: impl Fn(&mut S, &[usize], &mut Tx) + 'static) -> Self {
        self.on_selection_change = Some(Rc::new(move |s, indices, tx| f(s.downcast::<S>(), indices, tx)));
        self
    }
    pub fn on_selection_change_erased(mut self, f: GridSelectionChangeFn) -> Self { self.on_selection_change = Some(f); self }
    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, Option<&GridSortState>, &mut Tx) + 'static) -> Self {
        self.on_sort = Some(Rc::new(move |s, sort, tx| f(s.downcast::<S>(), sort, tx)));
        self
    }
    pub fn on_sort_erased(mut self, f: GridSortChangeFn) -> Self { self.on_sort = Some(f); self }
    pub fn on_column_resize<S: 'static>(mut self, f: impl Fn(&mut S, &str, f32, &mut Tx) + 'static) -> Self {
        self.on_column_resize = Some(Rc::new(move |s, id, w, tx| f(s.downcast::<S>(), id, w, tx)));
        self
    }
    pub fn on_column_resize_erased(mut self, f: GridColumnResizeFn) -> Self { self.on_column_resize = Some(f); self }
    pub fn on_pin_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, GridPin, &mut Tx) + 'static) -> Self {
        self.on_pin_change = Some(Rc::new(move |s, id, pin, tx| f(s.downcast::<S>(), id, pin, tx)));
        self
    }
    pub fn on_filter_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &[String], &mut Tx) + 'static) -> Self {
        self.on_filter_change = Some(Rc::new(move |s, id, vals, tx| f(s.downcast::<S>(), id, vals, tx)));
        self
    }
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_copy = Some(Rc::new(move |s, tsv, tx| f(s.downcast::<S>(), tsv, tx)));
        self
    }
    pub fn on_copy_erased(mut self, f: GridCopyFn) -> Self { self.on_copy = Some(f); self }

    /// Builds the virtual data grid subtree against `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let desktop_locale = cx.locale_ext::<DesktopLocale>();
        let dl = &desktop_locale.data_grid;
        let palette = GridPalette::from_theme(theme);

        let header_h = self.header_height.unwrap_or_else(|| (theme.control_height + theme.padding_xs).max(28.0));
        let row_h = self.row_height.unwrap_or_else(|| (theme.control_height + theme.padding_xxs).max(24.0));
        let cell_pad_x = theme.padding_sm.max(6.0);
        let scope = cx.scope().to_owned();
        let store = cx.store().clone();
        let grid_key = self.key.clone();

        let state = store.update(&scope, &grid_key, || GridStoreState::new(self.selection_mode), |st| {
            st.selection.set_mode(self.selection_mode);
            if let Some(widths) = &self.column_widths {
                for (id, w) in widths { st.column_widths.insert(id.clone(), *w); }
            }
            if let Some(sort) = &self.sort_state { st.sort = sort.clone(); }
            if let Some(pins) = &self.pinned_columns {
                for (id, pin) in pins { st.pins.insert(id.clone(), *pin); }
            }
            if let Some(filters) = &self.filters {
                for (id, vals) in filters { st.filters.insert(id.clone(), vals.clone()); }
            }
            if let Some(selected) = &self.selected_indices {
                st.selection.set_selected(selected.iter().copied());
            }
        });

        let rows_hash = self.rows.identity_hash(self.rows_version);
        let order_hash = compute_order_hash(rows_hash, state.sort.as_ref(), &state.filters);
        let display = resolve_display_map(
            &store, &scope, &grid_key, order_hash, &self.rows, &self.columns,
            state.sort.as_ref(), &state.filters, state.cached_order.as_ref(),
        );
        let (resolved_cols, left_count, center_count, right_count) = resolve_columns(&self.columns, &state);
        let overlay_target = OverlayTarget::owned(cx.scoped_key(&format!("{grid_key}-cell-overlays")));
        let shared = Rc::new(GridShared {
            key: grid_key.clone(),
            scope,
            store,
            host: Rc::clone(cx.host()),
            overlay_target: overlay_target.clone(),
            rows: self.rows,
            display,
            row_key: self.row_key,
            is_row_disabled: self.is_row_disabled,
            columns: resolved_cols,
            left_count,
            center_count,
            right_count,
            selectable: self.selectable,
            selection_mode: self.selection_mode,
            cell_selection: self.cell_selection,
            bordered: self.bordered,
            striped: self.striped,
            row_height: row_h,
            header_height: header_h,
            font_size: theme.font_size,
            font_size_sm: theme.font_size_sm,
            cell_pad_x,
            callbacks: GridCallbacks {
                on_selection_change: self.on_selection_change,
                on_sort: self.on_sort,
                on_column_resize: self.on_column_resize,
                on_pin_change: self.on_pin_change,
                on_filter_change: self.on_filter_change,
                on_copy: self.on_copy,
            },
        });

        let show_footer = self.show_footer.unwrap_or(self.selectable);
        let footer_h = if show_footer { (theme.control_height + theme.padding_xs).max(28.0) } else { 0.0 };
        let header_el = self.show_header.then(|| header_resize::build_header_row(cx, &shared, &state, &palette, dl));
        let body_el = virtual_body::build_virtual_body(
            cx, &shared, &state, &palette, header_el, self.empty_text.as_deref(), dl, order_hash,
        );
        let footer_el = show_footer.then(|| {
            clipboard::build_grid_footer(
                cx, &shared, &state, &palette, footer_h, self.copy_enabled,
                self.copy_label.as_deref(), self.reset_widths_label.as_deref(), dl,
            )
        });

        let mut frame = col()
            .key(grid_focus_key(&grid_key))
            .fill(palette.surface_bg)
            .radius(theme.border_radius)
            .clip_rounded(theme.border_radius)
            .role("grid")
            .row_count(shared.display.len())
            .column_count(shared.columns.len())
            .focusable(self.selectable || self.copy_enabled)
            .keyboard_focus_only()
            .on_key_handler(virtual_body::build_grid_key_handler(Rc::clone(&shared), self.copy_enabled));

        if self.bordered { frame = frame.border(1.0, palette.border_color); }
        frame = match self.width { Some(w) => frame.w(w), None => frame.w_full() };
        frame = frame.child(body_el);
        if let Some(footer) = footer_el { frame = frame.child(footer); }

        let mut outer = col().key(grid_key.clone());
        outer = match self.width { Some(w) => outer.w(w), None => outer.w_full() };
        if self.fill_height {
            outer = outer.grow(1.0).min_h(0.0);
        } else {
            outer = outer.h(self.height.unwrap_or(400.0));
        }

        outer
            .child(frame.grow(1.0).min_h(0.0).w_full())
            .child(
                el().key(format!("{grid_key}-overlay-host"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .overlay_target(overlay_target),
            )
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::desktop::data_grid) struct GridPalette {
    pub surface_bg: Color,
    pub header_bg: Color,
    pub row_bg: Color,
    pub row_striped_bg: Color,
    pub row_hover_bg: Color,
    pub row_selected_bg: Color,
    pub row_selected_hover_bg: Color,
    pub row_disabled_bg: Color,
    pub cell_active_border: Color,
    pub border_color: Color,
    pub footer_bg: Color,
    pub pin_shadow_color: Color,
}

impl GridPalette {
    pub(in crate::desktop::data_grid) fn from_theme(theme: &AntTheme) -> Self {
        let base = theme.color_bg_container;
        Self {
            surface_bg: base,
            header_bg: alpha_over(theme.components.table_header_bg, base),
            row_bg: base,
            row_striped_bg: alpha_over(theme.color_fill_alter, base),
            row_hover_bg: alpha_over(theme.components.table_row_hover_bg, base),
            row_selected_bg: alpha_over(theme.primary.bg, base),
            row_selected_hover_bg: alpha_over(theme.primary.bg_hover, base),
            row_disabled_bg: alpha_over(theme.color_bg_container_disabled, base),
            cell_active_border: theme.primary.base,
            border_color: theme.color_border_secondary,
            footer_bg: alpha_over(theme.color_fill_alter, base),
            pin_shadow_color: if theme.dark { rgba(0, 0, 0, 0.45) } else { rgba(0, 0, 0, 0.08) },
        }
    }
}

#[derive(Clone)]
pub(in crate::desktop::data_grid) struct GridCallbacks {
    pub on_selection_change: Option<GridSelectionChangeFn>,
    pub on_sort: Option<GridSortChangeFn>,
    pub on_column_resize: Option<GridColumnResizeFn>,
    pub on_pin_change: Option<GridPinChangeFn>,
    pub on_filter_change: Option<GridFilterChangeFn>,
    pub on_copy: Option<GridCopyFn>,
}

#[derive(Clone, Debug)]
pub(in crate::desktop::data_grid) struct GridStoreState {
    pub column_widths: HashMap<String, f32>,
    pub sort: Option<GridSortState>,
    pub pins: HashMap<String, GridPin>,
    pub filters: HashMap<String, Vec<String>>,
    pub open_column_menu: Option<String>,
    pub selection: SelectionModel,
    pub active_cell: Option<(usize, usize)>,
    pub cell_range: Option<((usize, usize), (usize, usize))>,
    pub scroll_xy: [f32; 2],
    pub cached_order: Option<(u64, Rc<Vec<usize>>)>,
}

impl GridStoreState {
    pub(in crate::desktop::data_grid) fn new(mode: SelectionMode) -> Self {
        Self {
            column_widths: HashMap::new(),
            sort: None,
            pins: HashMap::new(),
            filters: HashMap::new(),
            open_column_menu: None,
            selection: SelectionModel::new(mode),
            active_cell: None,
            cell_range: None,
            scroll_xy: [0.0, 0.0],
            cached_order: None,
        }
    }
}

pub(in crate::desktop::data_grid) struct ResolvedColumn<T: 'static> {
    pub def: GridColumn<T>,
    pub width: f32,
    pub pin: GridPin,
    pub visual_col: usize,
}

pub(in crate::desktop::data_grid) struct GridShared<T: 'static> {
    pub key: String,
    pub scope: String,
    pub store: WidgetStore,
    pub host: Rc<dyn DesktopHost>,
    pub overlay_target: OverlayTarget,
    pub rows: GridRows<T>,
    pub display: DisplayMap,
    pub row_key: Rc<dyn Fn(&T) -> String>,
    pub is_row_disabled: Option<GridRowDisabledFn<T>>,
    pub columns: Vec<ResolvedColumn<T>>,
    pub left_count: usize,
    pub center_count: usize,
    pub right_count: usize,
    pub selectable: bool,
    pub selection_mode: SelectionMode,
    pub cell_selection: bool,
    pub bordered: bool,
    pub striped: bool,
    pub row_height: f32,
    pub header_height: f32,
    pub font_size: f32,
    pub font_size_sm: f32,
    pub cell_pad_x: f32,
    pub callbacks: GridCallbacks,
}

impl<T: 'static> GridShared<T> {
    pub(in crate::desktop::data_grid) fn left_columns(&self) -> &[ResolvedColumn<T>] { &self.columns[..self.left_count] }
    pub(in crate::desktop::data_grid) fn center_columns(&self) -> &[ResolvedColumn<T>] {
        let s = self.left_count;
        &self.columns[s..s + self.center_count]
    }
    pub(in crate::desktop::data_grid) fn right_columns(&self) -> &[ResolvedColumn<T>] {
        let s = self.left_count + self.center_count;
        &self.columns[s..s + self.right_count]
    }
    pub(in crate::desktop::data_grid) fn is_display_row_disabled(&self, display_idx: usize) -> bool {
        let Some(pred) = &self.is_row_disabled else { return false; };
        let Some(orig_idx) = self.display.orig_index(display_idx) else { return true; };
        self.rows.with_row(orig_idx, |row| pred(row, orig_idx)).unwrap_or(true)
    }
    pub(in crate::desktop::data_grid) fn row_label(&self, display_idx: usize) -> String {
        let Some(orig_idx) = self.display.orig_index(display_idx) else { return String::new(); };
        let Some(col0) = self.columns.first() else { return String::new(); };
        self.rows.with_row(orig_idx, |r| col0.def.extract_text(r, orig_idx)).unwrap_or_default()
    }
}

pub(in crate::desktop::data_grid) fn grid_focus_key(grid_key: &str) -> String { format!("{grid_key}-frame") }
pub(in crate::desktop::data_grid) fn grid_viewport_key(grid_key: &str) -> String { format!("{grid_key}-viewport") }
pub(in crate::desktop::data_grid) fn grid_row_element_key(grid_key: &str, row_id: &str) -> String { format!("{grid_key}-row-{row_id}") }

pub(in crate::desktop::data_grid) fn update_grid_state(
    store: &WidgetStore,
    scope: &str,
    grid_key: &str,
    mode: SelectionMode,
    f: impl FnOnce(&mut GridStoreState),
) -> GridStoreState {
    store.update(scope, grid_key, || GridStoreState::new(mode), f)
}

fn resolve_columns<T: 'static>(
    columns: &[GridColumn<T>],
    state: &GridStoreState,
) -> (Vec<ResolvedColumn<T>>, usize, usize, usize) {
    let mut left = Vec::new();
    let mut center = Vec::new();
    let mut right = Vec::new();
    for col in columns {
        let pin = state.pins.get(&col.id).copied().unwrap_or(col.fixed);
        let raw_w = state.column_widths.get(&col.id).copied().unwrap_or(col.width);
        let entry = ResolvedColumn {
            def: col.clone(),
            width: raw_w.clamp(col.min_width, col.max_width),
            pin,
            visual_col: 0,
        };
        match pin {
            GridPin::Left => left.push(entry),
            GridPin::None => center.push(entry),
            GridPin::Right => right.push(entry),
        }
    }
    let (lc, cc, rc) = (left.len(), center.len(), right.len());
    let mut ordered = Vec::with_capacity(lc + cc + rc);
    ordered.extend(left);
    ordered.extend(center);
    ordered.extend(right);
    for (idx, col) in ordered.iter_mut().enumerate() { col.visual_col = idx; }
    (ordered, lc, cc, rc)
}

pub(in crate::desktop::data_grid) fn is_select_all_shortcut(ev: &KeyEvent) -> bool {
    let primary = ev.mods.cmd || ev.mods.ctrl;
    (ev.is_command('a') && !ev.mods.shift && !ev.mods.alt)
        || (primary && !ev.mods.shift && !ev.mods.alt && matches!(&ev.key, rune::Key::Text(t) if t.eq_ignore_ascii_case("a")))
}

pub(in crate::desktop::data_grid) fn selected_cell_count(state: &GridStoreState) -> usize {
    if let Some(((r0, c0), (r1, c1))) = state.cell_range {
        (r0.abs_diff(r1) + 1) * (c0.abs_diff(c1) + 1)
    } else {
        usize::from(state.active_cell.is_some())
    }
}

pub(in crate::desktop::data_grid) fn normalized_cell_range(a: (usize, usize), b: (usize, usize)) -> ((usize, usize), (usize, usize)) {
    ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
}

pub(in crate::desktop::data_grid) fn selected_indices_after_sync<T: 'static>(shared: &GridShared<T>, selected: &BTreeSet<usize>) -> Vec<usize> {
    selected.iter().copied().filter(|&i| i < shared.display.len()).collect()
}
