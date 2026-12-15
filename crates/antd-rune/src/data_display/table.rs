//! Ant Design `Table` (`Data Display`) supporting sort with lazy `cx.locale()` tooltips,
//! column filter dropdowns via `cx.push_popup(...)`, row selection, bordered mode, sizes,
//! responsive columns, horizontal scroll (`scroll_x`), ellipsis tooltips, header title/footer/summary,
//! loading mask, empty state, and pagination.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Align, Cursor, El, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_display::collapse_desc::Empty;
use crate::data_display::table_column::screen_matches;
use crate::data_display::table_filter::{
    TableFilterHandler, TableFilterUiState, build_filter_trigger_and_popup,
};
use crate::data_entry::choice::Checkbox;
use crate::feedback::Spin;
use crate::icons::AntIcon;
use crate::navigation::pagination::{PageChangeHandler, Pagination};
use crate::types::ComponentSize;

pub use crate::data_display::table_column::{ColumnWidth, SortOrder, TableColumn};
pub use crate::data_display::table_filter::TableFilterOption;

/// Ant Design `Table<T>` supporting sorting, column filtering, row selection checkboxes, pagination,
/// bordered/title/footer, loading mask, ellipsis columns, lazy `cx.locale()` labels, and sizes.
pub struct Table<'a, T> {
    key: String,
    columns: Vec<TableColumn<T>>,
    rows: &'a [T],
    row_key: Box<dyn Fn(&T) -> String>,
    size: ComponentSize,
    bordered: bool,
    loading: bool,
    show_sorter_tooltip: bool,
    empty_text: Option<String>,
    scroll_x: Option<f32>,
    title: Option<El>,
    footer: Option<El>,
    summary: Option<El>,
    sort: Option<(&'a str, SortOrder)>,
    filtered_values: Option<&'a HashMap<String, Vec<String>>>,
    selected_keys: Option<&'a [String]>,
    pagination: Option<(usize, usize, usize)>,
    on_sort: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_filter: Option<TableFilterHandler>,
    on_toggle_row: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_toggle_all: Option<rune::TxHandler>,
    on_page_change: Option<PageChangeHandler>,
}

impl<'a, T> Table<'a, T> {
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
            row_key: Box::new(row_key),
            size: ComponentSize::Middle,
            bordered: false,
            loading: false,
            show_sorter_tooltip: true,
            empty_text: None,
            scroll_x: None,
            title: None,
            footer: None,
            summary: None,
            sort: None,
            filtered_values: None,
            selected_keys: None,
            pagination: None,
            on_sort: None,
            on_filter: None,
            on_toggle_row: None,
            on_toggle_all: None,
            on_page_change: None,
        }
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

    /// Controls hover sort hint tooltips on sortable headers (default `true`).
    pub fn show_sorter_tooltip(mut self, show: bool) -> Self {
        self.show_sorter_tooltip = show;
        self
    }

    /// Overrides the empty-data description (defaults to `cx.locale().table.empty_text`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// Official Ant Design `scroll={{ x: min_width }}`: enables horizontal scrolling when the
    /// container becomes narrower than `min_width`, preventing fixed/flex columns from crushing.
    pub fn scroll_x(mut self, min_width: f32) -> Self {
        self.scroll_x = if min_width.is_finite() && min_width > 0.0 { Some(min_width) } else { None };
        self
    }

    /// Top caption header bar (`table/demo/bordered.tsx`).
    pub fn title(mut self, title: El) -> Self {
        self.title = Some(title);
        self
    }

    /// Bottom footer bar inside the table frame (`table/demo/bordered.tsx`).
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Summary row rendered below body rows (`table/demo/summary.tsx`).
    pub fn summary(mut self, summary: El) -> Self {
        self.summary = Some(summary);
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

    /// Controlled map of active filter values keyed by column key.
    pub fn filtered_values(mut self, values: &'a HashMap<String, Vec<String>>) -> Self {
        self.filtered_values = Some(values);
        self
    }

    pub fn row_selection(mut self, selected: &'a [String]) -> Self {
        self.selected_keys = Some(selected);
        self
    }

    pub fn pagination(mut self, current: usize, page_size: usize, total: usize) -> Self {
        self.pagination = Some((current, page_size, total));
        self
    }

    pub fn on_sort<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_sort = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Callback invoked when a column filter dropdown confirms selected filter values.
    pub fn on_filter<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_filter = Some(Rc::new(move |s: rune::StateAccess<'_>, col_k, vals, tx| {
            f(s.downcast::<S>(), col_k, vals, tx);
        }));
        self
    }

    pub fn on_toggle_row<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle_row = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn on_toggle_all<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_all = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_page_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_page_change = Some(Rc::new(move |s: rune::StateAccess<'_>, p, tx| {
            f(s.downcast::<S>(), p, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let table_loc = &cx.locale().table;
        let filter_ui = cx
            .store()
            .get::<TableFilterUiState>(cx.scope(), &self.key)
            .unwrap_or_default();
        let filter_controlled = self.filtered_values.is_some() || self.on_filter.is_some();

        let (pad_x, pad_y) = match self.size {
            ComponentSize::Small => (8.0, 8.0),
            ComponentSize::Middle => (16.0, 12.0),
            ComponentSize::Large => (16.0, 16.0),
        };
        let sel_tint = theme.primary.base.alpha(0.22);
        let sort_hover_bg = crate::types::mix(
            theme.color_text_base,
            theme.color_bg_container,
            if theme.dark { 0.16 } else { 0.09 },
        );

        let apply_width = |cell: El, w: ColumnWidth| -> El {
            match w {
                ColumnWidth::Fixed(px) => cell.w(px),
                ColumnWidth::Flex(fr) => cell.w(0.0).grow(fr).min_w(0.0),
            }
        };

        let apply_row_align = |cell: El, align: Align| -> El {
            match align {
                Align::Center => cell.justify_center(),
                Align::End => cell.justify_end(),
                _ => cell,
            }
        };

        let apply_col_align = |cell: El, align: Align| -> El {
            match align {
                Align::Center => cell.items_center(),
                Align::End => cell.items_end(),
                _ => cell.items_start(),
            }
        };

        let header_split = || {
            row()
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .center_y()
                .child(el().w(1.0).h(16.0).fill(theme.color_border_secondary))
        };

        // Header row
        let hdr_corners = if self.title.is_some() {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            [theme.border_radius_lg, theme.border_radius_lg, 0.0, 0.0]
        };
        let mut hdr = row()
            .key(format!("{}/hdr", self.key))
            .role("row")
            .w_full()
            .items_stretch()
            .corners(hdr_corners)
            .fill(theme.components.table_header_bg)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

        let screens = theme.screens();
        let visible_cols: Vec<&TableColumn<T>> = self
            .columns
            .iter()
            .filter(|c| match &c.responsive {
                None => true,
                Some(bps) => bps.iter().any(|&bp| screen_matches(screens, bp)),
            })
            .collect();
        let col_len = visible_cols.len();

        let effective_rows: Vec<(usize, &T)> = if self.on_filter.is_none() {
            self.rows
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.columns.iter().all(|c| {
                        let Some(matcher) = &c.filter_match else {
                            return true;
                        };
                        let active = self
                            .filtered_values
                            .and_then(|m| m.get(&c.key))
                            .or_else(|| filter_ui.applied_keys.get(&c.key));
                        match active {
                            Some(vals) if !vals.is_empty() => vals.iter().any(|v| matcher(item, v)),
                            _ => true,
                        }
                    })
                })
                .collect()
        } else {
            self.rows.iter().enumerate().collect()
        };

        if let Some(sel_keys) = self.selected_keys {
            let total_rows = effective_rows.len();
            let visible_row_keys: Vec<String> = effective_rows
                .iter()
                .map(|(_, r)| (self.row_key)(r))
                .collect();
            let selected_visible = visible_row_keys.iter().filter(|rk| sel_keys.contains(rk)).count();
            let all_chk = total_rows > 0 && selected_visible == total_rows;
            let indet = selected_visible > 0 && selected_visible < total_rows;

            let mut cb = Checkbox::new(format!("{}/sel-all", self.key), all_chk)
                .indeterminate(indet)
                .aria_label(table_loc.select_all.clone());
            if let Some(h) = self.on_toggle_all {
                cb = cb.on_press_handler(h);
            } else if let Some(row_h) = self.on_toggle_row.clone() {
                let keys_to_flip: Vec<String> = if all_chk {
                    visible_row_keys.into_iter().filter(|rk| sel_keys.contains(rk)).collect()
                } else {
                    visible_row_keys.into_iter().filter(|rk| !sel_keys.contains(rk)).collect()
                };
                cb = cb.on_press_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                    for rk in &keys_to_flip {
                        row_h(s.reborrow(), rk, tx);
                    }
                }));
            }

            let mut sel_hdr_cell = col()
                .w(48.0)
                .py(pad_y)
                .center()
                .help(table_loc.selection_all.clone())
                .help_delay(0.1)
                .child(cb.build(cx));
            if self.bordered && col_len > 0 {
                sel_hdr_cell = sel_hdr_cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
            }
            hdr = hdr.child(sel_hdr_cell);
        }

        for (ci, c) in visible_cols.iter().enumerate() {
            let active_sort = self.sort.filter(|(k, _)| *k == c.key.as_str()).map(|(_, o)| o);
            let has_filter = c.filterable || !c.filters.is_empty();
            let mut title_el = text(c.title.clone())
                .font(theme.font_strong())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel_tint);
            if c.ellipsis {
                title_el = title_el.help(c.title.clone()).truncate();
                if c.sortable {
                    title_el = title_el.grow(1.0).min_w(0.0);
                } else {
                    title_el = title_el.w_full();
                }
            }
            let mut title_row = if (c.sortable || has_filter) && c.align == Align::Start {
                row().w_full().min_w(0.0).justify_between().center_y().gap(6.0).child(title_el)
            } else if c.ellipsis {
                row().w_full().min_w(0.0).gap(6.0).center_y().child(title_el)
            } else {
                row().min_w(0.0).gap(6.0).center_y().child(title_el)
            };
            if c.sortable {
                let up_active = active_sort == Some(SortOrder::Ascend);
                let dn_active = active_sort == Some(SortOrder::Descend);
                let mut up_ic = AntIcon::new(&crate::icons::CARET_UP)
                    .size(10.0)
                    .color(if up_active { theme.primary.base } else { theme.color_text_quaternary });
                let mut dn_ic = AntIcon::new(&crate::icons::CARET_DOWN)
                    .size(10.0)
                    .color(if dn_active { theme.primary.base } else { theme.color_text_quaternary });
                if !up_active {
                    up_ic = up_ic.group_color(theme.color_text_secondary);
                }
                if !dn_active {
                    dn_ic = dn_ic.group_color(theme.color_text_secondary);
                }
                title_row = title_row.child(
                    col()
                        .center_y()
                        .child(el().w(10.0).h(5.5).center().child(up_ic.build(cx)))
                        .child(el().w(10.0).h(5.5).center().child(dn_ic.build(cx))),
                );
            }

            let sort_tip = match active_sort {
                None => table_loc.trigger_asc.clone(),
                Some(SortOrder::Ascend) => table_loc.trigger_desc.clone(),
                Some(SortOrder::Descend) => table_loc.cancel_sort.clone(),
            };

            let mut cell = row()
                .key(format!("{}/col-{}", self.key, c.key))
                .role("columnheader")
                .px(pad_x)
                .py(pad_y)
                .gap(4.0)
                .center_y()
                .clip_x();

            if has_filter {
                let active_applied = self
                    .filtered_values
                    .and_then(|m| m.get(&c.key))
                    .or_else(|| filter_ui.applied_keys.get(&c.key))
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                let filter_el = build_filter_trigger_and_popup(
                    cx,
                    &self.key,
                    &c.key,
                    &c.filters,
                    c.filter_multiple,
                    c.filter_icon.clone(),
                    active_applied,
                    filter_controlled,
                    self.on_filter.as_ref(),
                    &filter_ui,
                );
                let mut sort_part = title_row.grow(1.0).min_w(0.0);
                if c.sortable {
                    sort_part = sort_part
                        .label(format!("{}, {}", c.title, table_loc.sort_title))
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only();
                    if self.show_sorter_tooltip {
                        sort_part = sort_part.help(sort_tip).help_delay(0.1);
                    }
                    if let Some(sh) = self.on_sort.clone() {
                        let ck = c.key.clone();
                        sort_part = sort_part.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, &ck, tx)));
                    }
                }
                cell = cell.child(sort_part).child(filter_el);
            } else {
                cell = cell.child(title_row);
                if c.sortable {
                    if active_sort.is_some() {
                        cell = cell.fill(theme.color_fill_secondary).hover_fill(sort_hover_bg);
                    } else {
                        cell = cell.hover_fill(theme.color_fill_secondary);
                    }
                    cell = cell
                        .label(format!("{}, {}", c.title, table_loc.sort_title))
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only();
                    if self.show_sorter_tooltip {
                        cell = cell.help(sort_tip).help_delay(0.1);
                    }
                    if let Some(sh) = self.on_sort.clone() {
                        let ck = c.key.clone();
                        cell = cell.on_press(rune::TxHandler::from_erased(move |s, tx| sh(s, &ck, tx)));
                    }
                }
            }

            cell = apply_width(cell, c.width);
            cell = apply_row_align(cell, c.align);
            if self.bordered && ci + 1 < col_len {
                cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
            } else if !self.bordered && ci + 1 < col_len {
                cell = cell.child(header_split());
            }
            hdr = hdr.child(cell);
        }

        let mut table_box = col()
            .w_full()
            .selection_group(true)
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary);

        if let Some(title_el) = self.title {
            table_box = table_box.child(
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                    .child(title_el),
            );
        }
        let mut body_rows = Vec::with_capacity(effective_rows.len());
        if !effective_rows.is_empty() {
            let row_count = effective_rows.len();
            for (pos, (ri, item)) in effective_rows.into_iter().enumerate() {
                let rk = (self.row_key)(item);
                let is_sel = self.selected_keys.is_some_and(|keys| keys.contains(&rk));
                let row_bg = if is_sel { theme.primary.bg } else { theme.color_bg_container };
                let row_hover_bg = if is_sel {
                    theme.primary.bg_hover
                } else {
                    theme.components.table_row_hover_bg
                };
                let mut r_el = row()
                    .key(format!("{}/row-{rk}", self.key))
                    .role("row")
                    .w_full()
                    .items_stretch()
                    .hover_group_pointer()
                    .fill(row_bg)
                    .hover_fill(row_hover_bg);

                if self.selected_keys.is_some() {
                    let rk_cb = rk.clone();
                    let mut cb = Checkbox::new(format!("{}/sel-{rk}", self.key), is_sel)
                        .aria_label(format!("Select row {rk}"));
                    if let Some(th) = self.on_toggle_row.clone() {
                        cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| th(s, &rk_cb, tx)));
                    }
                    let mut sel_cell = col().w(48.0).py(pad_y).center().child(cb.build(cx));
                    if self.bordered && col_len > 0 {
                        sel_cell = sel_cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
                    }
                    r_el = r_el.child(sel_cell);
                }

                for (ci, c) in visible_cols.iter().enumerate() {
                    let is_sorted_col = self.sort.is_some_and(|(k, _)| k == c.key.as_str());
                    let mut cell = col()
                        .px(pad_x)
                        .py(pad_y)
                        .justify_center()
                        .clip_x()
                        .child((c.render)(item, ri, cx));
                    if is_sorted_col && !is_sel {
                        cell = cell
                            .fill(theme.components.table_header_bg)
                            .group_fill(row_hover_bg);
                    }
                    cell = apply_width(cell, c.width);
                    cell = apply_col_align(cell, c.align);
                    if self.bordered && ci + 1 < col_len {
                        cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
                    }
                    r_el = r_el.child(cell);
                }

                if pos + 1 < row_count {
                    r_el = r_el.border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);
                }
                body_rows.push(r_el);
            }
        }

        let empty_desc = self
            .empty_text
            .unwrap_or_else(|| table_loc.empty_text.clone());
        let has_rows = !body_rows.is_empty();

        if let Some(sx) = self.scroll_x {
            // Keep `scroll-inner` on `w_full()` without overriding `min_w`, so Rune's `scroll_x`
            // applies `width: max-content; min-width: 100%` while the 0-height strut enforces `>= sx`.
            let mut inner = col()
                .key(format!("{}/scroll-inner", self.key))
                .w_full()
                .child(el().w(sx).h(0.0))
                .child(hdr);
            if has_rows {
                inner = inner.children(body_rows);
            }
            table_box = table_box.child(
                el().key(format!("{}/scroll-x", self.key))
                    .w_full()
                    .scroll_x()
                    .scroll_edge_fade(16.0)
                    .child(inner),
            );
            if !has_rows {
                table_box = table_box.child(
                    el().w_full()
                        .py(32.0)
                        .center()
                        .child(Empty::new().simple(true).description(empty_desc).build(cx)),
                );
            }
        } else {
            table_box = table_box.child(hdr);
            if !has_rows {
                table_box = table_box.child(
                    el().w_full()
                        .py(32.0)
                        .center()
                        .child(Empty::new().simple(true).description(empty_desc).build(cx)),
                );
            } else {
                table_box = table_box.children(body_rows);
            }
        }

        if let Some(summary_el) = self.summary {
            table_box = table_box.child(
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .fill(theme.color_fill_alter)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(summary_el),
            );
        }

        if let Some(footer_el) = self.footer {
            table_box = table_box.child(
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .fill(theme.components.table_header_bg)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(footer_el),
            );
        }

        if self.loading {
            table_box = table_box.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(theme.color_bg_container.alpha(0.65))
                    .center()
                    .child(Spin::new().key(format!("{}/spin", self.key)).build(cx)),
            );
        }

        let Some((cur, ps, total)) = self.pagination else {
            return col().key(self.key).w_full().child(table_box);
        };

        let mut pager = Pagination::new(format!("{}/pager", self.key), cur, total)
            .page_size(ps)
            .size(self.size);
        if let Some(ph) = self.on_page_change {
            pager = pager.on_change_raw(ph);
        }

        col()
            .key(self.key)
            .w_full()
            .child(table_box)
            .child(row().w_full().pt(16.0).justify_end().child(pager.build(cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_display::Tag;
    use crate::theme::AntTheme;
    use rune::{Cx, Env, Runtime, TextStyle};

    #[test]
    fn table_cells_wrap_within_fixed_and_flex_columns_without_collision() {
        #[derive(Clone)]
        struct R { id: &'static str, prop: &'static str, desc: &'static str, tag: &'static str }

        fn view(_: &(), _cx: &mut Cx<()>) -> El {
            let ui = UiCtx::standalone(&AntTheme::light());
            let rows = vec![R {
                id: "r1",
                prop: "FormItem::error / warning / extra",
                desc: "校验错误、警告与辅助文案，支持长文本自动换行而不挤压邻列。",
                tag: "OK",
            }];
            Table::new(
                "t",
                vec![
                    TableColumn::custom("prop", "属性", ColumnWidth::Fixed(196.0), |r: &R, _, cx| {
                        text(r.prop)
                            .key("c-prop")
                            .font(TextStyle::new(13.0, 600.0).mono())
                            .color(cx.theme().color_text)
                            .wrap()
                    }),
                    TableColumn::text("desc", "说明", ColumnWidth::Flex(2.0), |r: &R| r.desc.into()),
                    TableColumn::custom("tag", "标签", ColumnWidth::Fixed(120.0), |r: &R, _, cx| {
                        Tag::new(r.tag).key("c-tag").build(cx)
                    }),
                ],
                &rows,
                |r| r.id.into(),
            )
            .build(&ui)
        }

        let mut rt = Runtime::new((), view, (720.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let find = |k: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(k)).expect(k).rect;
        let h_prop = find("t/col-prop");
        let h_desc = find("t/col-desc");
        let c_prop = find("c-prop");
        let c_tag = find("c-tag");
        assert!((h_prop[2] - 196.0).abs() <= 1.0, "fixed col width: {h_prop:?}");
        assert!(c_prop[2] <= 196.0 - 31.0, "wrapped prop overflowed cell: {c_prop:?}");
        assert!(c_prop[3] > 24.0, "long prop text must wrap to >=2 lines: {c_prop:?}");
        assert!(c_prop[0] + c_prop[2] <= h_desc[0], "prop collided with col 2: prop={c_prop:?} desc={h_desc:?}");
        assert!(c_tag[2] < 60.0, "Tag must keep intrinsic width inside col cell: {c_tag:?}");
    }
}
