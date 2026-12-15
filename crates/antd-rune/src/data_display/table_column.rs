//! Column definitions, width/sort enums, and responsive helpers for `Table<T>` (`Data Display`).

use std::rc::Rc;

use rune::{Align, El, text};

use crate::context::UiCtx;
use crate::data_display::table_filter::TableFilterOption;
use crate::layout::{Breakpoint, ScreenMap};
use crate::primitives::IconSource;

pub(crate) fn screen_matches(screens: ScreenMap, bp: Breakpoint) -> bool {
    match bp {
        Breakpoint::Xs => screens.xs,
        Breakpoint::Sm => screens.sm,
        Breakpoint::Md => screens.md,
        Breakpoint::Lg => screens.lg,
        Breakpoint::Xl => screens.xl,
        Breakpoint::Xxl => screens.xxl,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SortOrder {
    Ascend,
    Descend,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnWidth {
    Fixed(f32),
    Flex(f32),
}

/// Column definition for `Table<T>`.
pub struct TableColumn<T> {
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
}

impl<T> TableColumn<T> {
    pub fn text(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        extract: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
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
            render: Rc::new(move |row, _, cx| {
                let theme = cx.theme();
                text(extract(row))
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22))
                    .truncate()
            }),
        }
    }

    /// Single-line truncated text column with automatic hover tooltip (`table/demo/ellipsis.tsx`).
    pub fn ellipsis_text(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        extract: impl Fn(&T) -> String + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width,
            align: Align::Start,
            sortable: false,
            ellipsis: true,
            responsive: None,
            filters: Vec::new(),
            filterable: false,
            filter_multiple: true,
            filter_icon: None,
            filter_match: None,
            render: Rc::new(move |row, _, cx| {
                let theme = cx.theme();
                let s = extract(row);
                text(s.clone())
                    .w_full()
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22))
                    .help(s)
                    .truncate()
            }),
        }
    }

    /// Custom cell renderer receiving `(&T, row_index, &UiCtx)` so cells can embed any widget
    /// including overlay-bearing controls like `Select` or `Popconfirm`.
    pub fn custom(
        key: impl Into<String>,
        title: impl Into<String>,
        width: ColumnWidth,
        render: impl Fn(&T, usize, &UiCtx) -> El + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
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
            render: Rc::new(render),
        }
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Official Ant Design `column.responsive`: column is displayed only when at least one
    /// configured [`Breakpoint`] is active in `theme.screens()`. Unset (`None`) is always visible.
    pub fn responsive(mut self, breakpoints: impl Into<Vec<Breakpoint>>) -> Self {
        self.responsive = Some(breakpoints.into());
        self
    }

    /// Configures column filter menu options (automatically enables the header filter trigger).
    pub fn filters(mut self, filters: Vec<TableFilterOption>) -> Self {
        self.filters = filters;
        self.filterable = true;
        self
    }

    /// Explicitly shows or hides the header filter menu trigger (even when `filters` is empty).
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Controls multi-select vs single-select inside this column's filter menu (default `true`).
    pub fn filter_multiple(mut self, multiple: bool) -> Self {
        self.filter_multiple = multiple;
        self
    }

    /// Customizes the header filter icon (defaults to `FilterOutlined`).
    pub fn filter_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.filter_icon = Some(icon.into());
        self
    }

    /// Predicate evaluated for uncontrolled filtering when `Table::on_filter` is omitted.
    pub fn on_filter_match(mut self, f: impl Fn(&T, &str) -> bool + 'static) -> Self {
        self.filter_match = Some(Rc::new(f));
        self
    }
}
