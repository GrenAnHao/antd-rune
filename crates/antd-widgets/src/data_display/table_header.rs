//! Header (grouped headers, priority sort, filter popups, selection menu), body rows
//! (`colSpan`/`rowSpan`, expandable detail rows, hierarchical `tree-data`, drag handles),
//! summary rows, and virtualized body rendering for [`Table`](super::Table).

use std::rc::Rc;

use rune::{
    Color, Cursor, El, Tx, TxHandler, col, el, icon, row, text,
};

use crate::context::UiCtx;
use crate::data_display::table_column::{
    ColumnWidth, SortOrder, TableColumn, TablePart, TableSelectionType,
    TableSortState, TableSorterTooltipMode, leaf_count, max_header_depth,
};
use crate::data_display::table_filter::{
    TableFilterHandler, TableFilterUiState, build_filter_trigger_and_popup,
};
use crate::data_display::tooltip::Tooltip;
use crate::data_entry::Checkbox;
use crate::icons;
use crate::primitives::{PartModifiers, PopupFrame};
use crate::store::WidgetStore;
use crate::types::Placement;

use super::table_drag::{
    TableReorderHandler, TableUiState, make_col_drag_handler,
    update_table_state,
};
use super::table_expand::{
    TableExpandable, TableRowSelection, apply_selection_item,
};
use super::table_sticky::{
    ResolvedColumnSlot, TableSlotKind, apply_sticky_cell_chrome,
};

#[derive(Clone)]
pub(crate) struct TableBodyEnv<T: 'static> {
    pub key: String,
    pub store: WidgetStore,
    pub scope: String,
    pub bordered: bool,
    pub row_hover_bg: Color,
    pub cell_pad_x: f32,
    pub cell_pad_y: f32,
    pub row_min_h: f32,
    pub viewport_w: f32,
    pub has_flex_without_scroll: bool,
    pub sorter_tooltip_mode: TableSorterTooltipMode,
    pub multi_sorts: Vec<TableSortState>,
    pub sort_controlled: bool,
    pub filters_map: std::collections::HashMap<String, Vec<String>>,
    pub filter_ui: TableFilterUiState,
    pub selection_cfg: Option<TableRowSelection<T>>,
    pub selected_keys: Vec<String>,
    pub expanded_keys: Vec<String>,
    pub expandable: Option<TableExpandable<T>>,
    pub has_tree_data: bool,
    pub indent_size: f32,
    pub draggable_rows: bool,
    pub has_drag_handle_col: bool,
    pub draggable_columns: bool,
    pub visible_row_keys: Vec<String>,
    pub visible_col_keys: Vec<String>,
    pub all_enabled_keys: Vec<String>,
    pub on_sort: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    pub on_sort_multi: Option<Rc<dyn Fn(rune::StateAccess<'_>, &[TableSortState], &mut Tx)>>,
    pub on_filter: Option<TableFilterHandler>,
    pub on_toggle_row: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    pub on_toggle_all: Option<TxHandler>,
    pub on_row_reorder: Option<TableReorderHandler>,
    pub on_col_reorder: Option<TableReorderHandler>,
    pub parts: PartModifiers<TablePart>,
}

pub(crate) fn slot_sized_el<T: 'static>(
    slot: &ResolvedColumnSlot<T>,
    span_slots: &[ResolvedColumnSlot<T>],
    has_flex_without_scroll: bool,
) -> El {
    let base = row();
    if span_slots.len() > 1 {
        if !has_flex_without_scroll
            || span_slots
                .iter()
                .all(|s| matches!(s.width, ColumnWidth::Fixed(_)))
        {
            let w: f32 = span_slots.iter().map(|s| s.resolved_px).sum();
            return base.w(w).shrink_by(0.0);
        }
        let fsum: f32 = span_slots
            .iter()
            .map(|s| match s.width {
                ColumnWidth::Flex(f) => f.max(0.1),
                ColumnWidth::Fixed(w) => (w / 120.0).max(0.4),
            })
            .sum();
        return base.grow(fsum.max(0.5)).min_w(0.0).shrink_by(1.0);
    }

    if !has_flex_without_scroll {
        return match slot.width {
            ColumnWidth::Fixed(w) => base.w(w).shrink_by(0.0),
            ColumnWidth::Flex(f) if slot.fixed.is_none() => {
                base.grow(f.max(0.1)).min_w(slot.resolved_px).shrink_by(0.0)
            }
            ColumnWidth::Flex(_) => base.w(slot.resolved_px).shrink_by(0.0),
        };
    }
    match slot.width {
        ColumnWidth::Fixed(w) => base.w(w).shrink_by(0.0),
        ColumnWidth::Flex(f) => base.grow(f.max(0.1)).min_w(0.0).shrink_by(1.0),
    }
}

fn cycle_sort_order(current: Option<SortOrder>, directions: &[SortOrder]) -> Option<SortOrder> {
    if directions.is_empty() {
        return match current {
            None => Some(SortOrder::Ascend),
            Some(SortOrder::Ascend) => Some(SortOrder::Descend),
            Some(SortOrder::Descend) => None,
        };
    }
    match current {
        None => Some(directions[0]),
        Some(cur) => {
            if let Some(pos) = directions.iter().position(|d| *d == cur) {
                directions.get(pos + 1).copied()
            } else {
                Some(directions[0])
            }
        }
    }
}

fn sorter_tooltip_label(next_order: Option<SortOrder>, cx: &UiCtx) -> String {
    let loc = &cx.locale().table;
    match next_order {
        Some(SortOrder::Ascend) => loc.trigger_asc.clone(),
        Some(SortOrder::Descend) => loc.trigger_desc.clone(),
        None => loc.cancel_sort.clone(),
    }
}

fn render_leaf_header_cell<T: 'static>(
    cx: &UiCtx,
    slot: &ResolvedColumnSlot<T>,
    span_slots: &[ResolvedColumnSlot<T>],
    col_span_count: usize,
    show_right_split: bool,
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let table_loc = &cx.locale().table;
    let is_sorted_col = match &slot.kind {
        TableSlotKind::Data(c) => env.multi_sorts.iter().any(|s| s.column_key == c.key),
        _ => false,
    };
    let hdr_bg = if is_sorted_col {
        theme.color_fill_secondary
    } else {
        theme.color_fill_alter
    };

    let mut cell = slot_sized_el(slot, span_slots, env.has_flex_without_scroll)
        .px(env.cell_pad_x)
        .py(env.cell_pad_y)
        .gap(6.0)
        .center_y()
        .fill(hdr_bg);

    if col_span_count > 1 {
        cell = cell.column_span(col_span_count);
    }
    if env.bordered {
        cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
    } else if show_right_split && col_span_count == 1 && matches!(slot.kind, TableSlotKind::Data(_)) {
        cell = cell.child(
            el().w(1.0)
                .h(20.0)
                .fill(theme.color_border_secondary)
                .pin(None, None, Some(0.0), None)
                .inert(),
        );
    }

    match &slot.kind {
        TableSlotKind::Expand => {
            let show_all = env
                .expandable
                .as_ref()
                .is_some_and(|ex| ex.show_expand_all && ex.expanded_row_keys.is_none());
            if show_all {
                let all_expanded = !env.visible_row_keys.is_empty()
                    && env
                        .visible_row_keys
                        .iter()
                        .all(|rk| env.expanded_keys.iter().any(|k| k == rk));
                let st_a = env.store.clone();
                let sc_a = env.scope.clone();
                let tk_a = env.key.clone();
                let all_keys = env.visible_row_keys.clone();
                let btn = el()
                    .key(format!("{}/exp-all", env.key))
                    .size(20.0, 20.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .border(1.0, theme.color_border)
                    .fill(theme.color_bg_container)
                    .role("button")
                    .label(if all_expanded {
                        table_loc.collapse.clone()
                    } else {
                        table_loc.expand.clone()
                    })
                    .focusable(true)
                    .keyboard_focus_only()
                    .cursor(Cursor::Pointer)
                    .child(
                        icon(
                            if all_expanded {
                                &icons::MINUS
                            } else {
                                &icons::PLUS
                            },
                            10.0,
                        )
                        .color(theme.color_text_secondary),
                    )
                    .on_press(TxHandler::from_erased(move |_, _| {
                        update_table_state(&st_a, &sc_a, &tk_a, |st| {
                            st.seeded_expand = true;
                            if all_expanded {
                                st.expanded_keys.clear();
                            } else {
                                st.expanded_keys = all_keys.clone();
                            }
                        });
                    }));
                cell = cell.center().child(btn);
            }
            cell = apply_sticky_cell_chrome(cell, slot, hdr_bg, theme);
            return env.parts.apply_part(TablePart::HeaderCell, cell, theme);
        }
        TableSlotKind::Selection => {
            let is_radio = env
                .selection_cfg
                .as_ref()
                .is_some_and(|s| s.selection_type == TableSelectionType::Radio);
            let hide_all = env
                .selection_cfg
                .as_ref()
                .is_some_and(|s| s.hide_select_all);
            cell = cell.center().gap(2.0);
            if let Some(title) = env.selection_cfg.as_ref().and_then(|s| s.column_title.as_ref()) {
                cell = cell.child(title.render_el(cx));
            } else if !is_radio && !hide_all {
                let enabled_cnt = env.all_enabled_keys.len();
                let sel_cnt = env
                    .all_enabled_keys
                    .iter()
                    .filter(|k| env.selected_keys.iter().any(|s| s == *k))
                    .count();
                let all_sel = enabled_cnt > 0 && sel_cnt == enabled_cnt;
                let ind_sel = sel_cnt > 0 && sel_cnt < enabled_cnt;
                let mut cb = Checkbox::new(format!("{}/sel-all", env.key), all_sel)
                    .indeterminate(ind_sel)
                    .aria_label(table_loc.select_all.clone());

                if let Some(h) = &env.on_toggle_all {
                    cb = cb.on_press_handler(h.clone());
                } else {
                    let st_s = env.store.clone();
                    let sc_s = env.scope.clone();
                    let tk_s = env.key.clone();
                    let all_k = env.all_enabled_keys.clone();
                    let on_chg = env.selection_cfg.as_ref().and_then(|c| c.on_change.clone());
                    cb = cb.on_press_handler(TxHandler::from_erased(move |s, tx| {
                        let next = update_table_state(&st_s, &sc_s, &tk_s, |st| {
                            st.seeded_selection = true;
                            if all_sel {
                                st.selected_keys.retain(|k| !all_k.iter().any(|e| e == k));
                            } else {
                                for k in &all_k {
                                    if !st.selected_keys.iter().any(|x| x == k) {
                                        st.selected_keys.push(k.clone());
                                    }
                                }
                            }
                            st.selected_keys.clone()
                        });
                        if let Some(f) = &on_chg {
                            f(s, &next, tx);
                        }
                    }));
                }
                cell = cell.child(cb.build(cx));

                if let Some(cfg) = &env.selection_cfg
                    && !cfg.selections.is_empty()
                {
                    let menu_open = env
                        .store
                        .get::<TableUiState>(&env.scope, &env.key)
                        .is_some_and(|st| st.sel_menu_open);
                    let trig_key = format!("{}/sel-menu-trig", env.key);
                    let st_m = env.store.clone();
                    let sc_m = env.scope.clone();
                    let tk_m = env.key.clone();
                    let down_btn = el()
                        .key(trig_key.clone())
                        .size(16.0, 16.0)
                        .center()
                        .radius(theme.border_radius_sm)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .hover_fill(theme.color_fill_secondary)
                        .child(icon(&icons::DOWN, 10.0).color(theme.color_text_tertiary))
                        .on_press(TxHandler::from_erased(move |_, _| {
                            update_table_state(&st_m, &sc_m, &tk_m, |st| {
                                st.sel_menu_open = !st.sel_menu_open;
                            });
                        }));
                    cell = cell.child(down_btn);

                    if menu_open {
                        let mut items_col = col().w_full().gap(2.0);
                        for item in &cfg.selections {
                            let item_c = item.clone();
                            let st_i = env.store.clone();
                            let sc_i = env.scope.clone();
                            let tk_i = env.key.clone();
                            let all_k = env.all_enabled_keys.clone();
                            let on_chg = cfg.on_change.clone();
                            let row_item = el()
                                .key(format!("{}/sel-opt-{}", env.key, item.key))
                                .w_full()
                                .px(10.0)
                                .py(6.0)
                                .radius(theme.border_radius_sm)
                                .cursor(Cursor::Pointer)
                                .hover_fill(theme.color_fill_tertiary)
                                .child(
                                    text(item.text.clone())
                                        .font(theme.font_sm())
                                        .color(theme.color_text),
                                )
                                .on_press(TxHandler::from_erased(move |s, tx| {
                                    let next = update_table_state(&st_i, &sc_i, &tk_i, |st| {
                                        st.sel_menu_open = false;
                                        st.seeded_selection = true;
                                        let res =
                                            apply_selection_item(&item_c, &st.selected_keys, &all_k);
                                        st.selected_keys = res.clone();
                                        res
                                    });
                                    if let Some(f) = &on_chg {
                                        f(s, &next, tx);
                                    }
                                }));
                            items_col = items_col.child(row_item);
                        }
                        let st_c = env.store.clone();
                        let sc_c = env.scope.clone();
                        let tk_c = env.key.clone();
                        let popup = PopupFrame::new(format!("{}/sel-menu-popup", env.key), trig_key)
                            .placement(Placement::BottomLeft)
                            .min_width(140.0)
                            .padding(4.0)
                            .on_close(TxHandler::from_erased(move |_, _| {
                                update_table_state(&st_c, &sc_c, &tk_c, |st| {
                                    st.sel_menu_open = false;
                                });
                            }))
                            .child(items_col)
                            .build(cx);
                        cx.push_popup(popup);
                    }
                }
            }
            cell = apply_sticky_cell_chrome(cell, slot, hdr_bg, theme);
            return env.parts.apply_part(TablePart::HeaderCell, cell, theme);
        }
        TableSlotKind::Data(col_def) => {
            let ck = col_def.key.clone();
            let sort_pos = env.multi_sorts.iter().position(|s| s.column_key == ck);
            let active_order = sort_pos.map(|i| env.multi_sorts[i].order);
            let multi_count = env.multi_sorts.len();
            let title_el = if let Some(slot_t) = &col_def.title_slot {
                slot_t.render_el(cx)
            } else {
                text(col_def.title.clone())
                    .font(theme.font_strong())
                    .color(theme.color_text)
                    .selectable(!env.draggable_columns && !col_def.sortable)
                    .selection_color(theme.primary.base.alpha(0.22))
                    .align(col_def.align)
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
            };

            cell = cell.key(format!("{}/col-{}", env.key, ck)).child(title_el);

            let tip_mode = col_def.sorter_tooltip.unwrap_or(env.sorter_tooltip_mode);
            let next_order = cycle_sort_order(active_order, &col_def.sort_directions);
            let tip_label = sorter_tooltip_label(next_order, cx);

            if col_def.sortable {
                let up_c = if active_order == Some(SortOrder::Ascend) {
                    theme.primary.base
                } else {
                    theme.color_text_quaternary
                };
                let dn_c = if active_order == Some(SortOrder::Descend) {
                    theme.primary.base
                } else {
                    theme.color_text_quaternary
                };
                let mut carets = row().center_y().gap(2.0).child(
                    col()
                        .gap(0.0)
                        .center()
                        .child(icon(&icons::CARET_UP, 9.0).color(up_c))
                        .child(icon(&icons::CARET_DOWN, 9.0).color(dn_c)),
                );
                if multi_count > 1
                    && let Some(idx) = sort_pos
                {
                    carets = carets.child(
                        text(format!("{}", idx + 1))
                            .font(theme.font_tabular(10.0))
                            .color(theme.primary.base),
                    );
                }
                if tip_mode == TableSorterTooltipMode::SorterIcon {
                    carets = Tooltip::new(
                        format!("{}/sort-tip-{}", env.key, ck),
                        tip_label.clone(),
                        carets,
                    )
                    .placement(Placement::Top)
                    .build(cx);
                }
                cell = cell.child(carets);

                let st_s = env.store.clone();
                let sc_s = env.scope.clone();
                let tk_s = env.key.clone();
                let ck_s = ck.clone();
                let dirs = col_def.sort_directions.clone();
                let col_prio = col_def.sorter_multiple;
                let on_sort = env.on_sort.clone();
                let on_sort_multi = env.on_sort_multi.clone();
                let controlled = env.sort_controlled;

                cell = cell
                    .cursor(Cursor::Pointer)
                    .role("columnheader")
                    .label(col_def.title.clone())
                    .focusable(true)
                    .keyboard_focus_only()
                    .hover_fill(theme.color_fill_secondary)
                    .on_press(TxHandler::from_erased(move |mut s, tx| {
                        let skip_drag = st_s
                            .get::<TableUiState>(&sc_s, &tk_s)
                            .is_some_and(|st| st.drag_col.as_ref().is_some_and(|d| d.active));
                        if skip_drag {
                            return;
                        }
                        let new_sorts = update_table_state(&st_s, &sc_s, &tk_s, |st| {
                            st.seeded_sort = true;
                            let cur = st
                                .multi_sorts
                                .iter()
                                .find(|x| x.column_key == ck_s)
                                .map(|x| x.order)
                                .or(if controlled { active_order } else { None });
                            let next = cycle_sort_order(cur, &dirs);
                            if let Some(prio) = col_prio {
                                st.multi_sorts.retain(|x| x.column_key != ck_s);
                                if let Some(ord) = next {
                                    st.multi_sorts.push(TableSortState::new(&ck_s, ord, prio));
                                }
                                st.multi_sorts.sort_by(|a, b| b.priority.cmp(&a.priority));
                            } else {
                                st.multi_sorts.clear();
                                if let Some(ord) = next {
                                    st.multi_sorts.push(TableSortState::new(&ck_s, ord, 0));
                                }
                            }
                            st.multi_sorts.clone()
                        });
                        if let Some(cb) = &on_sort {
                            cb(s.reborrow(), &ck_s, tx);
                        }
                        if let Some(cb_m) = &on_sort_multi {
                            cb_m(s, &new_sorts, tx);
                        }
                    }));
            }

            if col_def.filterable {
                let active_vals = env.filters_map.get(&ck).map_or(&[][..], Vec::as_slice);
                let trig = build_filter_trigger_and_popup(
                    cx,
                    &env.key,
                    &ck,
                    &col_def.filters,
                    col_def.filter_multiple,
                    col_def.filter_mode,
                    col_def.filter_search,
                    col_def.filter_dropdown.as_ref(),
                    col_def.filter_icon.as_ref(),
                    active_vals,
                    env.on_filter.as_ref(),
                    &env.filter_ui,
                );
                cell = cell.child(trig);
            }

            if env.draggable_columns {
                let st_l = env.store.clone();
                let sc_l = env.scope.clone();
                let tk_l = env.key.clone();
                let ck_l = ck.clone();
                cell = cell
                    .on_layout_any(move |rect, _| {
                        update_table_state(&st_l, &sc_l, &tk_l, |st| {
                            st.col_rects.insert(ck_l.clone(), rect);
                        });
                    })
                    .on_drag_handler(make_col_drag_handler(
                        env.store.clone(),
                        env.scope.clone(),
                        env.key.clone(),
                        ck.clone(),
                        env.visible_col_keys.clone(),
                        env.on_col_reorder.clone(),
                    ));
            }

            cell = apply_sticky_cell_chrome(cell, slot, hdr_bg, theme);
            let built = env.parts.apply_part(TablePart::HeaderCell, cell, theme);
            if col_def.sortable && tip_mode == TableSorterTooltipMode::FullHeader {
                let tip_el = Tooltip::new(
                    format!("{}/hdr-tip-{}", env.key, ck),
                    tip_label,
                    built.w_full(),
                )
                .placement(Placement::Top)
                .build(cx);
                return if !env.has_flex_without_scroll {
                    match slot.width {
                        ColumnWidth::Fixed(w) => tip_el.w(w).shrink_by(0.0),
                        ColumnWidth::Flex(f) if slot.fixed.is_none() => {
                            tip_el.grow(f.max(0.1)).min_w(slot.resolved_px).shrink_by(0.0)
                        }
                        ColumnWidth::Flex(_) => tip_el.w(slot.resolved_px).shrink_by(0.0),
                    }
                } else {
                    match slot.width {
                        ColumnWidth::Fixed(w) => tip_el.w(w).shrink_by(0.0),
                        ColumnWidth::Flex(f) => tip_el.grow(f.max(0.1)).min_w(0.0).shrink_by(1.0),
                    }
                };
            }
            built
        }
    }
}

/// Builds the full header section (single flat row or recursive grouped multi-row header).
pub(crate) fn render_table_header<T: 'static>(
    cx: &UiCtx,
    raw_columns: &[TableColumn<T>],
    slots: &[ResolvedColumnSlot<T>],
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let depth = max_header_depth(raw_columns, env.viewport_w);

    if depth <= 1 {
        let mut hdr = row()
            .key(format!("{}/hdr", env.key))
            .w_full()
            .fill(theme.color_fill_alter)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

        let mut i = 0usize;
        while i < slots.len() {
            let span_cnt = match &slots[i].kind {
                TableSlotKind::Data(c) => c.header_col_span.unwrap_or(1),
                _ => 1,
            };
            if span_cnt == 0 {
                i += 1;
                continue;
            }
            let end = (i + span_cnt).min(slots.len());
            let show_split = end < slots.len();
            let cell = render_leaf_header_cell(cx, &slots[i], &slots[i..end], span_cnt, show_split, env);
            hdr = hdr.child(cell);
            i = end;
        }
        let hdr = if !env.bordered {
            hdr.radius(theme.border_radius_lg).clip_rounded(theme.border_radius_lg)
        } else {
            hdr
        };
        return env.parts.apply_part(TablePart::Header, hdr, theme);
    }

    let mut leaf_cursor = 0usize;
    let hdr = render_grouped_header_level(
        cx,
        raw_columns,
        slots,
        &mut leaf_cursor,
        env,
    )
    .key(format!("{}/hdr", env.key))
    .fill(theme.color_fill_alter)
    .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

    env.parts.apply_part(TablePart::Header, hdr, theme)
}

fn render_grouped_header_level<T: 'static>(
    cx: &UiCtx,
    cols: &[TableColumn<T>],
    slots: &[ResolvedColumnSlot<T>],
    leaf_cursor: &mut usize,
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let mut strip = row().w_full();

    // Prepend any leading special Expand/Selection slots on outermost call if present at cursor.
    while *leaf_cursor < slots.len()
        && !matches!(slots[*leaf_cursor].kind, TableSlotKind::Data(_))
    {
        let i = *leaf_cursor;
        *leaf_cursor += 1;
        strip = strip.child(render_leaf_header_cell(cx, &slots[i], &slots[i..=i], 1, false, env));
    }

    for col_def in cols {
        let count = leaf_count(col_def, env.viewport_w);
        if count == 0 {
            continue;
        }
        if col_def.children.is_empty() {
            if let Some(slot) = slots.get(*leaf_cursor) {
                let idx = *leaf_cursor;
                *leaf_cursor += 1;
                let cell = render_leaf_header_cell(cx, slot, &slots[idx..=idx], 1, idx + 1 < slots.len(), env).h_full();
                strip = strip.child(cell);
            }
        } else {
            let start = *leaf_cursor;
            let sub = render_grouped_header_level(cx, &col_def.children, slots, leaf_cursor, env);
            let end = (*leaf_cursor).min(slots.len());
            let span_slots = &slots[start.min(end)..end];
            let group_hdr = row()
                .w_full()
                .center()
                .px(env.cell_pad_x)
                .py(env.cell_pad_y)
                .border_sides(
                    [0.0, if env.bordered { 1.0 } else { 0.0 }, 1.0, 0.0],
                    theme.color_border_secondary,
                )
                .child(
                    text(col_def.title.clone())
                        .font(theme.font_strong())
                        .color(theme.color_text),
                );
            let mut group_col = col().child(group_hdr).child(sub);
            if !env.has_flex_without_scroll
                || span_slots
                    .iter()
                    .all(|s| matches!(s.width, ColumnWidth::Fixed(_)))
            {
                let sum_w: f32 = span_slots.iter().map(|s| s.resolved_px).sum();
                group_col = group_col.w(sum_w).shrink_by(0.0);
            } else {
                let fsum: f32 = span_slots
                    .iter()
                    .map(|s| match s.width {
                        ColumnWidth::Flex(f) => f.max(0.1),
                        ColumnWidth::Fixed(w) => (w / 120.0).max(0.4),
                    })
                    .sum();
                group_col = group_col.grow(fsum.max(0.5)).min_w(0.0).shrink_by(1.0);
            }
            strip = strip.child(group_col);
        }
    }
    strip
}

