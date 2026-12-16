//! `Table::build` orchestration, state resolution, sorting/filtering, sticky slots, and pagination.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{El, ScrollSpec, col, el, row, spacer};

use crate::context::UiCtx;
use crate::types::ComponentSize;
use crate::data_display::collapse_desc::Empty;
use crate::data_display::table_column::{
    ColumnWidth, EXPAND_COLUMN, SELECTION_COLUMN, SortOrder, TableColumn, TableColumnDefaults,
    TableFixed, TablePaginationPosition, TablePart, TableSortState, collect_visible_leaves,
};
use crate::data_display::table_filter::TableFilterUiState;
use crate::feedback::spin::Spin;
use crate::navigation::pagination::Pagination;

use super::Table;
use super::table_body::{
    body_has_row_spans, render_data_row, render_spanned_body, render_summary_rows,
    render_virtual_body,
};
use super::table_drag::update_table_state;
use super::table_expand::{collect_all_expandable_keys, flatten_visible_rows};
use super::table_header::{TableBodyEnv, render_table_header};
use super::table_sticky::{
    TablePaginationConfig, TableSlotKind, TableSummaryFixed, TableSummaryRow,
    ResolvedColumnSlot, compute_sticky_offsets,
};

#[allow(clippy::too_many_lines)]
pub(crate) fn build_table<'a, T: 'static>(t: Table<'a, T>, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let table_loc = &cx.locale().table;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let filter_ui = store
            .get::<TableFilterUiState>(&scope, &t.key)
            .unwrap_or_default();
        let vp_w = theme.viewport_width;

        let mut raw_columns = t.columns;
        if let Some(defs) = &t.column_defaults {
            apply_column_defaults_recursive(&mut raw_columns, defs);
        }

        let mut leaf_cols = Vec::new();
        collect_visible_leaves(&raw_columns, vp_w, &mut leaf_cols);

        // Column drag-sorting override when enabled.
        let leaf_keys: Vec<String> = leaf_cols
            .iter()
            .filter(|c| c.key != EXPAND_COLUMN && c.key != SELECTION_COLUMN)
            .map(|c| c.key.clone())
            .collect();
        let col_sig = keys_hash(&leaf_keys);

        let mut ui_state = update_table_state(&store, &scope, &t.key, |st| {
            if st.last_col_sig != col_sig && st.drag_col.is_none() {
                st.col_order = None;
                st.last_col_sig = col_sig;
            }
            if !st.seeded_sort {
                st.seeded_sort = true;
                for c in &leaf_cols {
                    if let Some(ord) = c.default_sort_order {
                        st.multi_sorts.push(TableSortState::new(
                            &c.key,
                            ord,
                            c.sorter_multiple.unwrap_or(0),
                        ));
                    }
                }
                st.multi_sorts.sort_by(|a, b| b.priority.cmp(&a.priority));
            }
            if !st.seeded_expand {
                st.seeded_expand = true;
                if let Some(ex) = &t.expandable {
                    if ex.default_expand_all_rows {
                        let mut all = Vec::new();
                        collect_all_expandable_keys(
                            t.rows,
                            t.row_key.as_ref(),
                            t.children_column.as_ref(),
                            t.expandable.as_ref(),
                            &mut all,
                        );
                        st.expanded_keys = all;
                    } else if !ex.default_expanded_row_keys.is_empty() {
                        st.expanded_keys = ex.default_expanded_row_keys.clone();
                    }
                }
            }
            if !st.seeded_selection {
                st.seeded_selection = true;
                if let Some(cfg) = &t.row_selection_cfg {
                    st.selected_keys = cfg.default_selected_row_keys.clone();
                }
            }
            st.clone()
        });

        if t.draggable_columns
            && let Some(order) = &ui_state.col_order
        {
            leaf_cols.sort_by_key(|c| {
                order
                    .iter()
                    .position(|k| k == &c.key)
                    .unwrap_or(usize::MAX)
            });
        }

        let has_selection = t.selected_keys.is_some()
            || t.row_selection_cfg.is_some()
            || leaf_cols.iter().any(|c| c.key == SELECTION_COLUMN);
        let has_expand_col = leaf_cols.iter().any(|c| c.key == EXPAND_COLUMN)
            || (t.expandable.as_ref().is_some_and(|e| e.expanded_row_render.is_some())
                && t.children_column.is_none());

        let sel_width = t
            .row_selection_cfg
            .as_ref()
            .map_or(48.0, |s| s.column_width);
        let exp_width = t.expandable.as_ref().map_or(48.0, |e| e.column_width);

        let mut slots: Vec<ResolvedColumnSlot<T>> = Vec::new();
        let has_explicit_sel = leaf_cols.iter().any(|c| c.key == SELECTION_COLUMN);
        let has_explicit_exp = leaf_cols.iter().any(|c| c.key == EXPAND_COLUMN);
        if has_selection && !has_explicit_sel {
            let fixed = leaf_cols.first().and_then(|c| c.fixed).filter(|f| *f == TableFixed::Left);
            slots.push(ResolvedColumnSlot {
                kind: TableSlotKind::Selection,
                key: SELECTION_COLUMN.to_owned(),
                width: ColumnWidth::Fixed(sel_width),
                resolved_px: sel_width,
                fixed,
                sticky_left_offset: None,
                sticky_right_offset: None,
                is_last_left_fixed: false,
                is_first_right_fixed: false,
            });
        }
        if has_expand_col && !has_explicit_exp {
            let fixed = leaf_cols.first().and_then(|c| c.fixed).filter(|f| *f == TableFixed::Left);
            slots.push(ResolvedColumnSlot {
                kind: TableSlotKind::Expand,
                key: EXPAND_COLUMN.to_owned(),
                width: ColumnWidth::Fixed(exp_width),
                resolved_px: exp_width,
                fixed,
                sticky_left_offset: None,
                sticky_right_offset: None,
                is_last_left_fixed: false,
                is_first_right_fixed: false,
            });
        }
        for c in &leaf_cols {
            if c.key == SELECTION_COLUMN {
                slots.push(ResolvedColumnSlot {
                    kind: TableSlotKind::Selection,
                    key: SELECTION_COLUMN.to_owned(),
                    width: ColumnWidth::Fixed(sel_width),
                    resolved_px: sel_width,
                    fixed: c.fixed,
                    sticky_left_offset: None,
                    sticky_right_offset: None,
                    is_last_left_fixed: false,
                    is_first_right_fixed: false,
                });
            } else if c.key == EXPAND_COLUMN {
                slots.push(ResolvedColumnSlot {
                    kind: TableSlotKind::Expand,
                    key: EXPAND_COLUMN.to_owned(),
                    width: ColumnWidth::Fixed(exp_width),
                    resolved_px: exp_width,
                    fixed: c.fixed,
                    sticky_left_offset: None,
                    sticky_right_offset: None,
                    is_last_left_fixed: false,
                    is_first_right_fixed: false,
                });
            } else {
                slots.push(ResolvedColumnSlot {
                    kind: TableSlotKind::Data(c.clone()),
                    key: c.key.clone(),
                    width: c.width,
                    resolved_px: 120.0,
                    fixed: c.fixed,
                    sticky_left_offset: None,
                    sticky_right_offset: None,
                    is_last_left_fixed: false,
                    is_first_right_fixed: false,
                });
            }
        }

        let any_fixed = slots.iter().any(|s| s.fixed.is_some());
        let effective_scroll_x = t.scroll_x.or_else(|| {
            any_fixed.then(|| slots.iter().map(|s| match s.width {
                ColumnWidth::Fixed(w) => w,
                ColumnWidth::Flex(f) => f * 150.0,
            }).sum::<f32>().max(680.0))
        });
        compute_sticky_offsets(&mut slots, effective_scroll_x, (vp_w - 64.0).max(480.0));
        let has_flex_without_scroll = effective_scroll_x.is_none()
            && slots.iter().any(|s| matches!(s.width, ColumnWidth::Flex(_)));

        // Active filters & uncontrolled row filtering
        let mut active_filters: HashMap<String, Vec<String>> = if let Some(ext) = t.filtered_values {
            ext.clone()
        } else {
            let mut merged = filter_ui.applied_keys.clone();
            for c in &leaf_cols {
                if !c.default_filtered_values.is_empty() && !merged.contains_key(&c.key) {
                    merged.insert(c.key.clone(), c.default_filtered_values.clone());
                }
            }
            merged
        };
        active_filters.retain(|_, v| !v.is_empty());

        let mut row_refs: Vec<&T> = t.rows.iter().collect();
        if t.on_filter.is_none() && !active_filters.is_empty() {
            row_refs.retain(|row| {
                leaf_cols.iter().all(|c| {
                    let Some(vals) = active_filters.get(&c.key) else {
                        return true;
                    };
                    if let Some(matcher) = &c.filter_match {
                        vals.iter().any(|v| matcher(row, v))
                    } else {
                        true
                    }
                })
            });
        }

        // Active sorts & uncontrolled sorting
        let sort_controlled = t.on_sort.is_some()
            || t.on_sort_multi.is_some()
            || t.sort.is_some()
            || t.multi_sorts.is_some();
        let active_sorts: Vec<TableSortState> = if let Some(ms) = t.multi_sorts.clone() {
            ms
        } else if let Some((col_k, ord)) = t.sort {
            vec![TableSortState::new(col_k, ord, 0)]
        } else if t.on_sort.is_none() && t.on_sort_multi.is_none() {
            ui_state.multi_sorts.clone()
        } else {
            Vec::new()
        };

        if t.on_sort.is_none() && t.on_sort_multi.is_none() && !active_sorts.is_empty() {
            row_refs.sort_by(|&a, &b| compare_rows_by_sorts(a, b, &leaf_cols, &active_sorts));
        }

        // Uncontrolled row drag-sorting order
        let top_keys: Vec<String> = row_refs.iter().map(|r| (t.row_key)(r)).collect();
        let row_sig = keys_hash(&top_keys);
        if ui_state.last_row_sig != row_sig && ui_state.drag_row.is_none() {
            ui_state.row_order = None;
            update_table_state(&store, &scope, &t.key, |st| {
                st.row_order = None;
                st.last_row_sig = row_sig;
            });
        }
        if t.draggable_rows
            && let Some(order) = &ui_state.row_order
        {
            row_refs.sort_by_key(|r| {
                let k = (t.row_key)(r);
                order.iter().position(|x| x == &k).unwrap_or(usize::MAX)
            });
        }

        // Pagination resolution & local slicing when rows exceed page_size
        let mut pg_cfg = t.pagination_cfg.clone().or_else(|| {
            t.pagination
                .map(|(c, ps, t)| TablePaginationConfig::new(c, ps, t))
        });
        if let Some(cfg) = &mut pg_cfg {
            if t.on_page_change.is_none() {
                if !ui_state.seeded_page {
                    update_table_state(&store, &scope, &t.key, |st| {
                        st.seeded_page = true;
                        st.current_page = cfg.current.max(1);
                        st.seeded_page_size = true;
                        st.page_size = cfg.page_size.max(1);
                    });
                } else {
                    cfg.current = ui_state.current_page.max(1);
                    if ui_state.seeded_page_size && ui_state.page_size > 0 {
                        cfg.page_size = ui_state.page_size;
                    }
                }
            }
            if row_refs.len() > cfg.page_size && cfg.total >= row_refs.len() {
                let start = (cfg.current.saturating_sub(1)) * cfg.page_size;
                if start < row_refs.len() {
                    let end = (start + cfg.page_size).min(row_refs.len());
                    row_refs = row_refs[start..end].to_vec();
                }
            }
        }

        let effective_expanded = t
            .expandable
            .as_ref()
            .and_then(|ex| ex.expanded_row_keys.clone())
            .unwrap_or_else(|| ui_state.expanded_keys.clone());
        let effective_selected = t
            .selected_keys
            .map(<[String]>::to_vec)
            .or_else(|| {
                t.row_selection_cfg
                    .as_ref()
                    .and_then(|cfg| cfg.selected_row_keys.clone())
            })
            .unwrap_or_else(|| ui_state.selected_keys.clone());

        let flat_entries = flatten_visible_rows(
            &row_refs,
            t.row_key.as_ref(),
            t.children_column.as_ref(),
            &effective_expanded,
        );

        let all_enabled_keys: Vec<String> = flat_entries
            .iter()
            .filter(|e| {
                !t
                    .row_selection_cfg
                    .as_ref()
                    .and_then(|s| s.get_disabled.as_ref())
                    .is_some_and(|f| f(e.item))
            })
            .map(|e| e.key.clone())
            .collect();
        let visible_row_keys: Vec<String> = flat_entries.iter().map(|e| e.key.clone()).collect();
        let visible_col_keys: Vec<String> = slots
            .iter()
            .filter(|s| matches!(s.kind, TableSlotKind::Data(_)))
            .map(|s| s.key.clone())
            .collect();
        let has_drag_handle_col = leaf_cols.iter().any(|c| c.drag_handle);

        let (pad_y, pad_x) = match t.size {
            ComponentSize::Small => (8.0, 8.0),
            ComponentSize::Middle => (12.0, 8.0),
            ComponentSize::Large => (16.0, 16.0),
        };
        let row_min_h = (theme.density.base_control_height() + pad_y).max(36.0);
        let row_hover_bg = if theme.dark {
            theme.color_fill_secondary
        } else {
            theme.color_fill_alter
        };

        let env = TableBodyEnv {
            key: t.key.clone(),
            store: store.clone(),
            scope: scope.clone(),
            bordered: t.bordered,
            row_hover_bg,
            cell_pad_x: pad_x,
            cell_pad_y: pad_y,
            row_min_h: t.virtual_row_height.unwrap_or(row_min_h),
            viewport_w: vp_w,
            has_flex_without_scroll,
            sorter_tooltip_mode: t.sorter_tooltip_mode,
            multi_sorts: active_sorts,
            sort_controlled,
            filters_map: active_filters,
            filter_ui,
            selection_cfg: t.row_selection_cfg,
            selected_keys: effective_selected,
            expanded_keys: effective_expanded,
            expandable: t.expandable,
            has_tree_data: t.children_column.is_some(),
            indent_size: t.indent_size,
            draggable_rows: t.draggable_rows,
            has_drag_handle_col,
            draggable_columns: t.draggable_columns,
            visible_row_keys: visible_row_keys.clone(),
            visible_col_keys,
            all_enabled_keys,
            on_sort: t.on_sort,
            on_sort_multi: t.on_sort_multi,
            on_filter: t.on_filter,
            on_toggle_row: t.on_toggle_row,
            on_toggle_all: t.on_toggle_all,
            on_row_reorder: t.on_row_reorder,
            on_col_reorder: t.on_col_reorder,
            parts: t.parts.clone(),
        };

        let mut hdr_el = render_table_header(cx, &raw_columns, &slots, &env);
        if let Some(st_cfg) = t.sticky {
            hdr_el = hdr_el.sticky_top(st_cfg.offset_header);
        } else if t.scroll_y.is_some() && t.virtual_height.is_none() {
            hdr_el = hdr_el.sticky_top(0.0);
        }

        let empty_el = if flat_entries.is_empty() {
            let empty_inner = if let Some(slot_e) = &t.empty_slot {
                slot_e.render_el(cx)
            } else {
                let desc = t
                    .empty_text
                    .unwrap_or_else(|| table_loc.empty_text.clone());
                Empty::new().simple(true).description(desc).build(cx)
            };
            Some(env.parts.apply_part(
                TablePart::Empty,
                el().key(format!("{}/empty", t.key))
                    .w_full()
                    .py(32.0)
                    .center()
                    .child(empty_inner),
                theme,
            ))
        } else {
            None
        };

        let body_el = if let Some(empty_node) = empty_el {
            empty_node
        } else if let Some(vh) = t.virtual_height {
            let rendered_rows: Vec<El> = flat_entries
                .iter()
                .enumerate()
                .map(|(i, e)| render_data_row(cx, e, i, &slots, &env))
                .collect();
            render_virtual_body(
                cx,
                visible_row_keys,
                rendered_rows,
                vh,
                t.scroll_to_row,
                &env,
            )
        } else if body_has_row_spans(&flat_entries, &slots) {
            env.parts.apply_part(
                TablePart::Body,
                render_spanned_body(cx, &flat_entries, &slots, &env),
                theme,
            )
        } else {
            let rows_els: Vec<El> = flat_entries
                .iter()
                .enumerate()
                .map(|(i, e)| render_data_row(cx, e, i, &slots, &env))
                .collect();
            env.parts.apply_part(
                TablePart::Body,
                col().w_full().gap(0.0).children(rows_els),
                theme,
            )
        };

        let top_summaries: Vec<TableSummaryRow> = t
            .summary_rows
            .iter()
            .filter(|r| r.fixed == Some(TableSummaryFixed::Top))
            .cloned()
            .collect();
        let bottom_summaries: Vec<TableSummaryRow> = t
            .summary_rows
            .iter()
            .filter(|r| r.fixed != Some(TableSummaryFixed::Top))
            .cloned()
            .collect();

        let mut table_content = col().w_full().gap(0.0);
        if t.show_header {
            table_content = table_content.child(hdr_el);
        }
        if !top_summaries.is_empty() {
            table_content = table_content.children(render_summary_rows(cx, &top_summaries, &slots, &env));
        }
        table_content = table_content.child(body_el);
        if !bottom_summaries.is_empty() {
            let mut sum_els = render_summary_rows(cx, &bottom_summaries, &slots, &env);
            if let Some(st_cfg) = t.sticky {
                sum_els = sum_els
                    .into_iter()
                    .map(|e| e.sticky_bottom(st_cfg.offset_scroll))
                    .collect();
            }
            table_content = table_content.children(sum_els);
        }
        if let Some(sum_el) = t.summary {
            table_content = table_content.child(env.parts.apply_part(
                TablePart::Summary,
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .fill(theme.color_fill_alter)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(sum_el),
                theme,
            ));
        }

        let inner_frame = if let Some(min_x) = effective_scroll_x {
            let total_w: f32 = slots.iter().map(|s| s.resolved_px).sum::<f32>().max(min_x);
            let inner_box = table_content
                .key(format!("{}/scroll-inner", t.key))
                .w_full()
                .min_w(total_w);
            let mut scroller = el()
                .key(format!("{}/scroll-x", t.key))
                .w_full()
                .scroll(ScrollSpec { stick_bottom: false });
            if let Some(sy) = t.scroll_y
                && t.virtual_height.is_none()
            {
                if t.auto_height {
                    scroller = scroller.max_h(sy);
                } else {
                    scroller = scroller.h(sy);
                }
            }
            scroller.child(inner_box)
        } else if let Some(sy) = t.scroll_y
            && t.virtual_height.is_none()
        {
            let mut sy_box = col()
                .key(format!("{}/scroll-y", t.key))
                .w_full()
                .scroll(ScrollSpec { stick_bottom: false })
                .child(table_content);
            if t.auto_height {
                sy_box = sy_box.max_h(sy);
            } else {
                sy_box = sy_box.h(sy);
            }
            sy_box
        } else {
            table_content
        };

        let mut table_card = col()
            .w_full()
            .selection_group(!t.draggable_rows)
            .fill(theme.color_bg_container);
        if t.bordered {
            table_card = table_card
                .radius(theme.border_radius_lg)
                .border(1.0, theme.color_border_secondary)
                .clip_rounded(theme.border_radius_lg);
        }

        if let Some(t) = t.title {
            table_card = table_card.child(
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                    .child(t),
            );
        }
        table_card = table_card.child(inner_frame);
        if let Some(f) = t.footer {
            table_card = table_card.child(
                el().w_full()
                    .px(pad_x)
                    .py(pad_y)
                    .fill(theme.color_fill_alter)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                    .child(f),
            );
        }

        let main_el = if t.loading {
            el().w_full()
                .child(table_card)
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .fill(theme.color_bg_container.alpha(0.65))
                        .center()
                        .child(Spin::new().key(format!("{}/spin", t.key)).build(cx)),
                )
        } else {
            table_card
        };

        // Pagination header / footer bars
        let mut root_col = col().key(t.key.clone()).w_full().gap(12.0);
        if let Some(cfg) = pg_cfg
            && !(cfg.hide_on_single_page && cfg.total <= cfg.page_size.max(1))
        {
            let build_pager = |pos: TablePaginationPosition| {
                let pager_size = match t.size {
                    ComponentSize::Small => ComponentSize::Small,
                    _ => ComponentSize::Middle,
                };
                let mut pager = Pagination::new(format!("{}/pager", t.key), cfg.current, cfg.total)
                    .page_size(cfg.page_size)
                    .size(pager_size);
                if cfg.show_size_changer {
                    pager = pager.show_size_changer(true);
                }
                if cfg.show_quick_jumper {
                    pager = pager.show_quick_jumper(true);
                }
                if let Some(ph) = t.on_page_change.clone() {
                    pager = pager.on_change_raw(ph);
                } else {
                    let st_p = store.clone();
                    let sc_p = scope.clone();
                    let tk_p = t.key.clone();
                    pager = pager.on_change_raw(Rc::new(move |_, next_p, _| {
                        update_table_state(&st_p, &sc_p, &tk_p, |st| {
                            st.seeded_page = true;
                            st.current_page = next_p;
                        });
                    }));
                }
                let p_el = env
                    .parts
                    .apply_part(TablePart::Pagination, pager.build(cx), theme)
                    .w_fit();
                let bar = row().w_full().center_y();
                match pos {
                    TablePaginationPosition::TopLeft | TablePaginationPosition::BottomLeft => {
                        bar.child(p_el)
                    }
                    TablePaginationPosition::TopCenter | TablePaginationPosition::BottomCenter => {
                        bar.child(spacer()).child(p_el).child(spacer())
                    }
                    TablePaginationPosition::TopRight | TablePaginationPosition::BottomRight => {
                        bar.child(spacer()).child(p_el)
                    }
                }
            };

            let top_pos = cfg.position.iter().copied().find(|p| {
                matches!(
                    p,
                    TablePaginationPosition::TopLeft
                        | TablePaginationPosition::TopCenter
                        | TablePaginationPosition::TopRight
                )
            });
            let bot_pos = cfg.position.iter().copied().find(|p| {
                matches!(
                    p,
                    TablePaginationPosition::BottomLeft
                        | TablePaginationPosition::BottomCenter
                        | TablePaginationPosition::BottomRight
                )
            });
            if let Some(tp) = top_pos {
                root_col = root_col.child(build_pager(tp));
            }
            root_col = root_col.child(main_el);
            if let Some(bp) = bot_pos {
                root_col = root_col.child(build_pager(bp));
            }
            return env.parts.apply_part(TablePart::Root, root_col, theme);
        }

        root_col = root_col.child(main_el);
        env.parts.apply_part(TablePart::Root, root_col, theme)
    }

fn apply_column_defaults_recursive<T: 'static>(
    cols: &mut [TableColumn<T>],
    defs: &TableColumnDefaults,
) {
    for c in cols {
        if !c.align_explicit && let Some(a) = defs.align {
            c.align = a;
        }
        if !c.ellipsis_explicit && let Some(e) = defs.ellipsis {
            c.ellipsis = e;
        }
        if let Some(dirs) = &defs.sort_directions
            && !dirs.is_empty()
        {
            c.sort_directions = dirs.clone();
        }
        if let Some(fm) = defs.filter_multiple {
            c.filter_multiple = fm;
        }
        if c.sorter_tooltip.is_none() {
            c.sorter_tooltip = defs.sorter_tooltip;
        }
        if !c.children.is_empty() {
            apply_column_defaults_recursive(&mut c.children, defs);
        }
    }
}

fn compare_rows_by_sorts<T: 'static>(
    a: &T,
    b: &T,
    cols: &[TableColumn<T>],
    sorts: &[TableSortState],
) -> std::cmp::Ordering {
    for st in sorts {
        let Some(col) = cols.iter().find(|c| c.key == st.column_key) else {
            continue;
        };
        let ord = if let Some(cmp) = &col.comparator {
            cmp(a, b)
        } else if let Some(ext) = &col.text_sort_key {
            let sa = ext(a);
            let sb = ext(b);
            match (sa.trim().parse::<f64>(), sb.trim().parse::<f64>()) {
                (Ok(na), Ok(nb)) => na.total_cmp(&nb),
                _ => sa.cmp(&sb),
            }
        } else {
            std::cmp::Ordering::Equal
        };
        let directed = match st.order {
            SortOrder::Ascend => ord,
            SortOrder::Descend => ord.reverse(),
        };
        if directed != std::cmp::Ordering::Equal {
            return directed;
        }
    }
    std::cmp::Ordering::Equal
}

fn keys_hash(keys: &[String]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    keys.hash(&mut h);
    h.finish()
}

