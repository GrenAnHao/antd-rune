//! Data rows, `colSpan`/`rowSpan` merge bands, expandable rows, hierarchical `tree-data`,
//! virtualized rows, and summary rows for [`Table`](super::Table).

use std::rc::Rc;

use rune::{Color, Cursor, DragHandler, El, ScrollSpec, TxHandler, col, el, icon, row};
use rune::el::GrowthSpec;

use crate::context::UiCtx;
use crate::data_display::table_column::{TableCellSpan, TablePart, TableSelectionType};
use crate::data_display::tooltip::Tooltip;
use crate::data_entry::{Checkbox, Radio};
use crate::icons;
use crate::primitives::{MotionPrimitives, Slot};
use crate::types::Placement;

use super::table_drag::{make_row_drag_handler, update_table_state};
use super::table_expand::{FlatRowEntry, TableExpandIconProps};
use super::table_header::{TableBodyEnv, slot_sized_el};
use super::table_sticky::{
    ResolvedColumnSlot, TableSlotKind, TableSummaryRow, apply_sticky_cell_chrome,
    build_summary_cell_el,
};

/// Renders one data row (plus optional expandable detail child row right beneath it).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_data_row<T: 'static>(
    cx: &UiCtx,
    entry: &FlatRowEntry<'_, T>,
    row_idx: usize,
    slots: &[ResolvedColumnSlot<T>],
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let rk = entry.key.clone();
    let is_sel = env.selected_keys.iter().any(|k| k == &rk);
    let is_exp = env.expanded_keys.iter().any(|k| k == &rk);
    let row_bg = if is_sel {
        theme.primary.bg
    } else {
        theme.color_bg_container
    };
    let row_disabled = env
        .selection_cfg
        .as_ref()
        .and_then(|s| s.get_disabled.as_ref())
        .is_some_and(|f| f(entry.item));

    let mut row_el = row()
        .key(format!("{}/row-{}", env.key, rk))
        .w_full()
        .min_h(env.row_min_h)
        .fill(row_bg)
        .hover_fill(if is_sel {
            theme.primary.bg_hover
        } else {
            env.row_hover_bg
        })
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary);

    let mut first_data_seen = false;
    let mut c_idx = 0usize;
    while c_idx < slots.len() {
        let slot = &slots[c_idx];
        let mut span = TableCellSpan::default();
        if let TableSlotKind::Data(col_def) = &slot.kind
            && let Some(on_cell) = &col_def.on_cell
        {
            span = on_cell(entry.item, row_idx);
        }
        if span.col_span == 0 || span.row_span == 0 {
            c_idx += 1;
            continue;
        }
        let end_idx = (c_idx + span.col_span).min(slots.len());
        let cell = render_cell_content(
            cx,
            entry,
            row_idx,
            slot,
            &slots[c_idx..end_idx],
            span,
            &mut first_data_seen,
            is_sel,
            is_exp,
            row_disabled,
            row_bg,
            env,
        );
        row_el = row_el.child(cell);
        c_idx = end_idx;
    }

    if env.draggable_rows {
        let st_l = env.store.clone();
        let sc_l = env.scope.clone();
        let tk_l = env.key.clone();
        let rk_l = rk.clone();
        row_el = row_el.on_layout_any(move |rect, _| {
            update_table_state(&st_l, &sc_l, &tk_l, |st| {
                st.row_rects.insert(rk_l.clone(), rect);
            });
        });
        if !env.has_drag_handle_col {
            row_el = row_el.cursor(Cursor::Grab).on_drag_handler(make_row_drag_handler(
                env.store.clone(),
                env.scope.clone(),
                env.key.clone(),
                rk.clone(),
                env.visible_row_keys.clone(),
                env.on_row_reorder.clone(),
            ));
        }
    }

    let styled_row = env.parts.apply_part(TablePart::Row, row_el, theme);

    // Optional expandable detail row (`expandedRowRender`)
    let can_expand_detail = env.expandable.as_ref().is_some_and(|ex| {
        ex.expanded_row_render.is_some()
            && ex.row_expandable.as_ref().is_none_or(|pred| pred(entry.item))
    });
    if can_expand_detail
        && let Some(ex) = &env.expandable
        && let Some(render_fn) = &ex.expanded_row_render
    {
        let detail = if is_exp {
            el().key(format!("{}/exp-row-{}", env.key, rk))
                .w_full()
                .px(env.cell_pad_x + 24.0)
                .py(env.cell_pad_y)
                .fill(theme.color_fill_alter)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                .child(render_fn(entry.item, row_idx, cx))
        } else {
            el().w_full()
        };
        let disc = MotionPrimitives::animated_disclosure_box(detail, is_exp, theme)
            .key(format!("{}/exp-disc-{}", env.key, rk));
        return col().w_full().gap(0.0).child(styled_row).child(disc);
    }

    styled_row
}

#[allow(clippy::too_many_arguments)]
fn render_cell_content<T: 'static>(
    cx: &UiCtx,
    entry: &FlatRowEntry<'_, T>,
    row_idx: usize,
    slot: &ResolvedColumnSlot<T>,
    span_slots: &[ResolvedColumnSlot<T>],
    span: TableCellSpan,
    first_data_seen: &mut bool,
    is_sel: bool,
    is_exp: bool,
    row_disabled: bool,
    row_bg: Color,
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let table_loc = &cx.locale().table;
    let rk = entry.key.clone();

    let mut cell = slot_sized_el(slot, span_slots, env.has_flex_without_scroll)
        .px(env.cell_pad_x)
        .py(env.cell_pad_y)
        .center_y();
    if span.col_span > 1 {
        cell = cell.column_span(span.col_span);
    }
    if span.row_span > 1 {
        cell = cell.row_span(span.row_span);
    }
    if env.bordered {
        cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], theme.color_border_secondary);
    }

    match &slot.kind {
        TableSlotKind::Expand => {
            let can_expand = entry.has_children
                || env.expandable.as_ref().is_some_and(|ex| {
                    ex.expanded_row_render.is_some()
                        && ex.row_expandable.as_ref().is_none_or(|pred| pred(entry.item))
                });
            cell = cell.center();
            if can_expand {
                let btn = build_expand_button(cx, &rk, entry.depth, is_exp, true, env);
                cell = cell.child(btn);
            }
            cell = apply_sticky_cell_chrome(cell, slot, row_bg, theme);
            return env.parts.apply_part(TablePart::Cell, cell, theme);
        }
        TableSlotKind::Selection => {
            let is_radio = env
                .selection_cfg
                .as_ref()
                .is_some_and(|s| s.selection_type == TableSelectionType::Radio);
            let check_strictly = env
                .selection_cfg
                .as_ref()
                .is_none_or(|s| s.check_strictly);
            let indeterminate = if !is_radio && !check_strictly && !entry.descendant_keys.is_empty()
            {
                let any_desc = entry
                    .descendant_keys
                    .iter()
                    .any(|dk| env.selected_keys.iter().any(|sk| sk == dk));
                let all_desc = entry
                    .descendant_keys
                    .iter()
                    .all(|dk| env.selected_keys.iter().any(|sk| sk == dk));
                (!is_sel && any_desc) || (is_sel && !all_desc)
            } else {
                false
            };

            let ctrl = if is_radio {
                let mut rd = Radio::new(format!("{}/sel-{}", env.key, rk), "", is_sel)
                    .disabled(row_disabled);
                if !row_disabled {
                    rd = rd.on_press_handler(make_row_selection_handler(
                        rk.clone(),
                        entry.descendant_keys.clone(),
                        true,
                        env,
                    ));
                }
                rd.build(cx).label(rk)
            } else {
                let mut cb = Checkbox::new(format!("{}/sel-{}", env.key, rk), is_sel)
                    .indeterminate(indeterminate)
                    .disabled(row_disabled)
                    .aria_label(rk);
                if !row_disabled {
                    cb = cb.on_press_handler(make_row_selection_handler(
                        entry.key.clone(),
                        entry.descendant_keys.clone(),
                        false,
                        env,
                    ));
                }
                cb.build(cx)
            };

            cell = cell.center().child(ctrl);
            cell = apply_sticky_cell_chrome(cell, slot, row_bg, theme);
            let c_part = env.parts.apply_part(TablePart::SelectionCell, cell, theme);
            return env.parts.apply_part(TablePart::Cell, c_part, theme);
        }
        TableSlotKind::Data(col_def) => {
            if col_def.drag_handle {
                let handle = el()
                    .key(format!("{}/drag-handle-{}", env.key, rk))
                    .size(24.0, 24.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .cursor(Cursor::Grab)
                    .hover_fill(theme.color_fill_tertiary)
                    .child(icon(&icons::MENU, 14.0).color(theme.color_text_tertiary))
                    .on_drag_handler(make_row_drag_handler(
                        env.store.clone(),
                        env.scope.clone(),
                        env.key.clone(),
                        rk.clone(),
                        env.visible_row_keys.clone(),
                        env.on_row_reorder.clone(),
                    ));
                cell = cell.center().child(handle);
                cell = apply_sticky_cell_chrome(cell, slot, row_bg, theme);
                return env.parts.apply_part(TablePart::Cell, cell, theme);
            }

            let mut content = (col_def.render)(entry.item, row_idx, cx);
            if let Some(tip_fn) = &col_def.ellipsis_tooltip {
                let tip_el = tip_fn(entry.item, row_idx, cx);
                content = Tooltip::new(
                    format!("{}/cell-tip-{}-{}", env.key, col_def.key, rk),
                    Slot::render(move |_| tip_el.clone()),
                    content,
                )
                .placement(Placement::Top)
                .build(cx)
                .grow(1.0)
                .min_w(0.0);
            } else if col_def.ellipsis
                && col_def.ellipsis_show_title
                && let Some(s) = col_def.text_sort_key.as_ref()
            {
                content = Tooltip::new(
                    format!("{}/cell-tip-{}-{}", env.key, col_def.key, rk),
                    s(entry.item),
                    content,
                )
                .placement(Placement::Top)
                .build(cx)
                .grow(1.0)
                .min_w(0.0);
            }

            if !*first_data_seen && env.has_tree_data {
                *first_data_seen = true;
                let indent = el().w(entry.depth as f32 * env.indent_size).h(1.0);
                let tree_exp = if entry.has_children {
                    build_expand_button(cx, &rk, entry.depth, is_exp, true, env)
                } else {
                    el().w(22.0).h(22.0)
                };
                cell = cell
                    .gap(4.0)
                    .child(indent)
                    .child(tree_exp)
                    .child(el().grow(1.0).min_w(0.0).child(content));
            } else {
                cell = cell.child(content);
            }
            let is_sorted_col = env.multi_sorts.iter().any(|s| s.column_key == col_def.key);
            let cell_bg = if is_sorted_col && !is_sel {
                theme.color_fill_alter
            } else {
                row_bg
            };
            if is_sorted_col && !is_sel {
                cell = cell.fill(cell_bg);
            }
            let _ = table_loc;
            cell = apply_sticky_cell_chrome(cell, slot, cell_bg, theme);
            return env.parts.apply_part(TablePart::Cell, cell, theme);
        }
    }
}

fn build_expand_button<T: 'static>(
    cx: &UiCtx,
    rk: &str,
    depth: usize,
    is_exp: bool,
    expandable: bool,
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let table_loc = &cx.locale().table;
    let base = if let Some(custom_fn) = env.expandable.as_ref().and_then(|ex| ex.expand_icon.as_ref()) {
        custom_fn(
            &TableExpandIconProps {
                expanded: is_exp,
                expandable,
                row_key: rk.to_owned(),
                depth,
            },
            cx,
        )
    } else {
        el().size(18.0, 18.0)
            .center()
            .radius(theme.border_radius_sm)
            .border(1.0, theme.color_border)
            .fill(theme.color_bg_container)
            .child(
                icon(
                    if is_exp { &icons::MINUS } else { &icons::PLUS },
                    10.0,
                )
                .color(theme.color_text_secondary),
            )
    };

    let st_e = env.store.clone();
    let sc_e = env.scope.clone();
    let tk_e = env.key.clone();
    let rk_e = rk.to_owned();
    let on_exp = env.expandable.as_ref().and_then(|ex| ex.on_expand.clone());
    let on_chg = env
        .expandable
        .as_ref()
        .and_then(|ex| ex.on_expanded_rows_change.clone());
    let controlled = env
        .expandable
        .as_ref()
        .is_some_and(|ex| ex.expanded_row_keys.is_some());

    let btn = base
        .key(format!("{}/exp-btn-{}", env.key, rk))
        .role("button")
        .label(if is_exp {
            table_loc.collapse.clone()
        } else {
            table_loc.expand.clone()
        })
        .expanded(is_exp)
        .focusable(true)
        .keyboard_focus_only()
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            let next_keys = update_table_state(&st_e, &sc_e, &tk_e, |st| {
                st.seeded_expand = true;
                if !controlled {
                    if let Some(pos) = st.expanded_keys.iter().position(|k| k == &rk_e) {
                        st.expanded_keys.remove(pos);
                    } else {
                        st.expanded_keys.push(rk_e.clone());
                    }
                }
                st.expanded_keys.clone()
            });
            if let Some(f) = &on_exp {
                f(s.reborrow(), !is_exp, &rk_e, tx);
            }
            if let Some(f) = &on_chg {
                f(s, &next_keys, tx);
            }
        }));
    env.parts.apply_part(TablePart::ExpandIcon, btn, theme)
}

fn make_row_selection_handler<T: 'static>(
    rk: String,
    descendants: Vec<String>,
    is_radio: bool,
    env: &TableBodyEnv<T>,
) -> TxHandler {
    if let Some(th) = &env.on_toggle_row {
        let th = th.clone();
        let rk_cb = rk;
        return TxHandler::from_erased(move |s, tx| th(s, &rk_cb, tx));
    }
    let st_s = env.store.clone();
    let sc_s = env.scope.clone();
    let tk_s = env.key.clone();
    let check_strictly = env.selection_cfg.as_ref().is_none_or(|c| c.check_strictly);
    let on_chg = env.selection_cfg.as_ref().and_then(|c| c.on_change.clone());

    TxHandler::from_erased(move |s, tx| {
        let next = update_table_state(&st_s, &sc_s, &tk_s, |st| {
            st.seeded_selection = true;
            if is_radio {
                st.selected_keys = vec![rk.clone()];
            } else if !check_strictly && !descendants.is_empty() {
                let currently_on = st.selected_keys.iter().any(|k| k == &rk);
                let mut group = vec![rk.clone()];
                group.extend(descendants.iter().cloned());
                if currently_on {
                    st.selected_keys.retain(|k| !group.iter().any(|g| g == k));
                } else {
                    for g in group {
                        if !st.selected_keys.iter().any(|k| k == &g) {
                            st.selected_keys.push(g);
                        }
                    }
                }
            } else if let Some(pos) = st.selected_keys.iter().position(|k| k == &rk) {
                st.selected_keys.remove(pos);
            } else {
                st.selected_keys.push(rk.clone());
            }
            st.selected_keys.clone()
        });
        if let Some(f) = &on_chg {
            f(s, &next, tx);
        }
    })
}

/// Checks if any cell across `entries` requests `row_span > 1` so we know whether span-band layout is needed.
pub(crate) fn body_has_row_spans<T: 'static>(
    entries: &[FlatRowEntry<'_, T>],
    slots: &[ResolvedColumnSlot<T>],
) -> bool {
    for (r_idx, e) in entries.iter().enumerate() {
        for slot in slots {
            if let TableSlotKind::Data(col_def) = &slot.kind
                && let Some(on_cell) = &col_def.on_cell
                && on_cell(e.item, r_idx).row_span > 1
            {
                return true;
            }
        }
    }
    false
}

/// Renders rows supporting arbitrary `colSpan` and `rowSpan` merging (`colspan-rowspan.tsx`).
pub(crate) fn render_spanned_body<T: 'static>(
    cx: &UiCtx,
    entries: &[FlatRowEntry<'_, T>],
    slots: &[ResolvedColumnSlot<T>],
    env: &TableBodyEnv<T>,
) -> El {
    let theme = cx.theme();
    let n_rows = entries.len();
    let band_h = (env.row_min_h * n_rows as f32).max(env.row_min_h);
    let total_w: f32 = slots.iter().map(|s| s.resolved_px).sum();
    let mut canvas = el().w(total_w).h(band_h).fill(theme.color_bg_container);

    let mut x_acc = Vec::with_capacity(slots.len());
    let mut cur_x = 0.0f32;
    for s in slots {
        x_acc.push(cur_x);
        cur_x += s.resolved_px;
    }

    for (r_idx, entry) in entries.iter().enumerate() {
        let rk = &entry.key;
        let y_pos = r_idx as f32 * env.row_min_h;
        canvas = canvas.child(
            el().key(format!("{}/row-{}", env.key, rk))
                .pin(Some(0.0), Some(y_pos), None, None)
                .w(total_w)
                .h(env.row_min_h),
        );

        let mut first_data_seen = false;
        let is_sel = env.selected_keys.iter().any(|k| k == rk);
        let is_exp = env.expanded_keys.iter().any(|k| k == rk);
        let row_bg = if is_sel {
            theme.primary.bg
        } else {
            theme.color_bg_container
        };

        let mut c_idx = 0usize;
        while c_idx < slots.len() {
            let slot = &slots[c_idx];
            let mut span = TableCellSpan::default();
            if let TableSlotKind::Data(col_def) = &slot.kind
                && let Some(on_cell) = &col_def.on_cell
            {
                span = on_cell(entry.item, r_idx);
            }
            if span.col_span == 0 || span.row_span == 0 {
                c_idx += 1;
                continue;
            }
            let end_c = (c_idx + span.col_span).min(slots.len());
            let span_w: f32 = slots[c_idx..end_c].iter().map(|s| s.resolved_px).sum();
            let eff_rs = span.row_span.min(n_rows - r_idx);
            let span_h = eff_rs as f32 * env.row_min_h;

            let cell = render_cell_content(
                cx,
                entry,
                r_idx,
                slot,
                &slots[c_idx..end_c],
                TableCellSpan::new(span.col_span, eff_rs),
                &mut first_data_seen,
                is_sel,
                is_exp,
                false,
                row_bg,
                env,
            )
            .pin(Some(x_acc[c_idx]), Some(y_pos), None, None)
            .w(span_w)
            .h(span_h)
            .fill(row_bg)
            .border_sides(
                [0.0, if env.bordered { 1.0 } else { 0.0 }, 1.0, 0.0],
                theme.color_border_secondary,
            );
            canvas = canvas.child(cell);
            c_idx = end_c;
        }
    }
    canvas
}

/// Renders virtualized rows via `El::virtual_rows_erased` with optional `scroll_to`.
pub(crate) fn render_virtual_body<T: 'static>(
    _cx: &UiCtx,
    row_keys: Vec<String>,
    row_els: Vec<El>,
    scroll_height: f32,
    scroll_to_req: Option<(String, u64)>,
    env: &TableBodyEnv<T>,
) -> El {
    let keys_rc = Rc::new(row_keys);
    let els_rc = Rc::new(row_els);
    let len = els_rc.len();
    let row_h = env.row_min_h.max(32.0);
    let tk = env.key.clone();
    let keys_k = keys_rc.clone();
    let els_b = els_rc.clone();

    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    keys_rc.hash(&mut h);
    env.selected_keys.hash(&mut h);
    env.expanded_keys.hash(&mut h);
    let ver = h.finish();

    let vlist = col()
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows_erased(
            len,
            row_h,
            move |_, i| {
                let rk = keys_k.get(i).map_or("", String::as_str);
                std::borrow::Cow::Owned(format!("{tk}/row-{rk}"))
            },
            move |_, i| els_b.get(i).cloned().unwrap_or_else(|| el().w_full().h(row_h)),
        )
        .virtual_rows_version(ver)
        .virtual_overscan(0.5, 0.25);

    let mut scroller = col()
        .key(format!("{}/virtual-body", env.key))
        .w_full()
        .h(scroll_height)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(vlist);

    if let Some((target, seq)) = scroll_to_req
        && !target.is_empty()
    {
        let st_s = env.store.clone();
        let sc_s = env.scope.clone();
        let tk_s = env.key.clone();
        scroller = scroller.on_layout_any(move |_, tx| {
            let jump = update_table_state(&st_s, &sc_s, &tk_s, |st| {
                let req = Some((target.clone(), seq));
                if st.last_scroll_req != req {
                    st.last_scroll_req = req;
                    true
                } else {
                    false
                }
            });
            if jump {
                tx.scroll_key_to(format!("{tk_s}/row-{target}"), 0.0);
            }
        });
    }

    scroller
}

/// Builds summary rows (`TableSummaryRow`).
pub(crate) fn render_summary_rows<T: 'static>(
    cx: &UiCtx,
    rows: &[TableSummaryRow],
    slots: &[ResolvedColumnSlot<T>],
    env: &TableBodyEnv<T>,
) -> Vec<El> {
    let theme = cx.theme();
    let bg = theme.color_fill_alter;
    let mut out = Vec::with_capacity(rows.len());
    for srow in rows {
        let mut r = row().w_full().fill(bg);
        let mut col_cursor = 0usize;
        for c in &srow.cells {
            if col_cursor >= slots.len() {
                break;
            }
            let el_c = build_summary_cell_el(
                c,
                col_cursor,
                slots,
                !env.has_flex_without_scroll,
                env.cell_pad_x,
                env.cell_pad_y,
                env.bordered,
                bg,
                cx,
            );
            col_cursor += c.col_span.max(1);
            r = r.child(el_c);
        }
        out.push(env.parts.apply_part(TablePart::Summary, r, theme));
    }
    out
}

/// Unused-import guard for `DragHandler`.
#[allow(dead_code)]
fn _touch_drag_handler(_: DragHandler) {}
