//! Sticky grid header, sort indicators, column filter/pin popup menu, `DragSession` 1:1
//! zero-drift column resize with `Escape` rollback, and double-click column auto-fit.

use std::rc::Rc;

use rune::{
    Align, Anim, Color, Cursor, Drag, DragHandler, El, PointerHandler, Shadow, StateAccess, Tx,
    TxHandler, col, el, row, text,
};

use antd_primitives::context::UiCtx;
use antd_primitives::icons::{AntIcon, CARET_DOWN, CARET_UP, CHECK, FILTER, PUSHPIN};
use antd_primitives::primitives::{DragOutcome, DragSession, PopupFrame, PopupWidthMode};
use antd_tokens::types::Placement;

use crate::locale::DataGridLocale;

use super::{
    GridAlign, GridColumn, GridPalette, GridPin, GridRows, GridShared, GridSortOrder,
    GridSortState, GridStoreState, ResolvedColumn, update_grid_state,
};

/// Estimates the pixel width of `sample` at `font_size` for column auto-fit calculations.
pub fn estimate_text_width(sample: &str, font_size: f32) -> f32 {
    let sz = if font_size.is_finite() && font_size > 0.0 { font_size } else { 14.0 };
    let mut units = 0.0_f32;
    for ch in sample.chars() {
        units += if ch.is_ascii_digit() {
            0.60
        } else if ch.is_ascii() {
            match ch {
                'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '|' => 0.32,
                'W' | 'M' | '@' | '%' => 0.85,
                _ => 0.56,
            }
        } else {
            1.02
        };
    }
    (units * sz).ceil()
}

/// Computes the clamped auto-fit width in logical points for `column` against `rows`.
pub fn compute_auto_fit_width<T: 'static>(
    column: &GridColumn<T>,
    rows: &GridRows<T>,
    font_size: f32,
    cell_pad_x: f32,
) -> f32 {
    let title_text = column.title.search_text().unwrap_or("");
    let icons_w = if column.sortable { 20.0 } else { 0.0 }
        + if column.filterable || !column.filters.is_empty() { 20.0 } else { 0.0 };
    let mut max_w = estimate_text_width(title_text, font_size) + icons_w;
    let total = rows.len();
    let step = if total <= 512 { 1 } else { (total / 512).max(1) };
    let mut idx = 0usize;
    while idx < total {
        if let Some(w) = rows.with_row(idx, |r| estimate_text_width(&column.extract_text(r, idx), font_size)) {
            max_w = max_w.max(w);
        }
        idx = idx.saturating_add(step);
    }
    if total > 0
        && let Some(w) = rows.with_row(total - 1, |r| estimate_text_width(&column.extract_text(r, total - 1), font_size))
    {
        max_w = max_w.max(w);
    }
    (max_w + cell_pad_x * 2.0 + 10.0).ceil().clamp(column.min_width, column.max_width)
}

pub(super) fn compute_resolved_auto_fit_width<T: 'static>(
    shared: &GridShared<T>,
    visual_col: usize,
) -> Option<f32> {
    let col = shared.columns.get(visual_col)?;
    let title_text = col.def.title.search_text().unwrap_or("");
    let icons_w = if col.def.sortable { 20.0 } else { 0.0 }
        + if col.def.filterable || !col.def.filters.is_empty() { 20.0 } else { 0.0 };
    let mut max_w = estimate_text_width(title_text, shared.font_size) + icons_w;
    let total = shared.display.len();
    let step = if total <= 512 { 1 } else { (total / 512).max(1) };
    let mut idx = 0usize;
    while idx < total {
        if let Some(orig) = shared.display.orig_index(idx)
            && let Some(w) = shared.rows.with_row(orig, |r| estimate_text_width(&col.def.extract_text(r, orig), shared.font_size))
        {
            max_w = max_w.max(w);
        }
        idx = idx.saturating_add(step);
    }
    if total > 0
        && let Some(orig) = shared.display.orig_index(total - 1)
        && let Some(w) = shared.rows.with_row(orig, |r| estimate_text_width(&col.def.extract_text(r, orig), shared.font_size))
    {
        max_w = max_w.max(w);
    }
    Some((max_w + shared.cell_pad_x * 2.0 + 10.0).ceil().clamp(col.def.min_width, col.def.max_width))
}

/// Builds the sticky top header row with left-pinned, scrollable center, and right-pinned groups.
pub(super) fn build_header_row<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    state: &GridStoreState,
    palette: &GridPalette,
    dl: &DataGridLocale,
) -> El {
    let h = shared.header_height;
    let total_cols_w = super::virtual_body::total_columns_width(shared);
    let mut hdr = row()
        .key(format!("{}-header", shared.key))
        .min_w(total_cols_w)
        .w_full()
        .h(h)
        .shrink_by(0.0)
        .fill(palette.header_bg)
        .sticky_top(0.0)
        .stuck_shadow(Shadow { y: 2.0, blur: 6.0, color: palette.pin_shadow_color, ..Shadow::default() })
        .border_sides([0.0, 0.0, 1.0, 0.0], palette.border_color);

    let left_cols = shared.left_columns();
    if !left_cols.is_empty() {
        hdr = hdr.child(build_pinned_hdr_group(cx, shared, state, palette, dl, left_cols, true));
    }
    let center_cols = shared.center_columns();
    if !center_cols.is_empty() {
        let mut center_group = row().key(format!("{}-hdr-center", shared.key)).h(h).shrink_by(0.0);
        for c in center_cols {
            center_group = center_group.child(build_header_cell(cx, shared, state, c, palette, dl));
        }
        hdr = hdr.child(center_group);
    }
    hdr = hdr.child(el().key(format!("{}-hdr-spacer", shared.key)).grow(1.0).min_w(0.0).h(h));
    let right_cols = shared.right_columns();
    if !right_cols.is_empty() {
        hdr = hdr.child(build_pinned_hdr_group(cx, shared, state, palette, dl, right_cols, false));
    }
    hdr
}

fn build_pinned_hdr_group<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    state: &GridStoreState,
    palette: &GridPalette,
    dl: &DataGridLocale,
    cols: &[ResolvedColumn<T>],
    left: bool,
) -> El {
    let h = shared.header_height;
    let tag = if left { "left" } else { "right" };
    let mut group = row()
        .key(format!("{}-hdr-{tag}", shared.key))
        .h(h)
        .shrink_by(0.0)
        .fill(palette.header_bg)
        .stuck_shadow(Shadow {
            x: if left { 4.0 } else { -4.0 },
            blur: 8.0,
            color: palette.pin_shadow_color,
            ..Shadow::default()
        });
    group = if left {
        group.sticky_left(0.0).border_sides([0.0, 1.0, 0.0, 0.0], palette.border_color)
    } else {
        group.sticky_right(0.0).border_sides([0.0, 0.0, 0.0, 1.0], palette.border_color)
    };
    for c in cols {
        group = group.child(build_header_cell(cx, shared, state, c, palette, dl));
    }
    group
}

fn build_header_cell<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    state: &GridStoreState,
    col_res: &ResolvedColumn<T>,
    palette: &GridPalette,
    dl: &DataGridLocale,
) -> El {
    let theme = cx.theme();
    let col_id = col_res.def.id.clone();
    let active_sort = state.sort.as_ref().filter(|s| s.column_id == col_id).map(|s| s.order);
    let active_filters = state.filters.get(&col_id).cloned().unwrap_or_default();
    let has_filter = col_res.def.filterable || !col_res.def.filters.is_empty();
    let menu_open = state.open_column_menu.as_deref() == Some(col_id.as_str());
    let menu_trig = if has_filter {
        format!("{}-col-menu-trig-{}", shared.key, col_id)
    } else {
        format!("{}-hdr-content-{}", shared.key, col_id)
    };

    let mut title_style = theme.font_strong();
    title_style.size = theme.font_size;
    let mut title_el = col_res
        .def
        .title
        .render_styled(cx, title_style, theme.color_text)
        .truncate()
        .shrink_by(0.0)
        .clip_x()
        .grow(1.0)
        .min_w(0.0);
    match col_res.def.effective_align() {
        GridAlign::Left => {}
        GridAlign::Center => title_el = title_el.align(Align::Center),
        GridAlign::Right => title_el = title_el.align(Align::End),
    }

    let col_label = col_res.def.title.search_text().unwrap_or(&col_id).to_owned();
    let mut content = row()
        .key(format!("{}-hdr-content-{}", shared.key, col_id))
        .w_full()
        .h_full()
        .items_center()
        .gap(4.0)
        .pl(shared.cell_pad_x)
        .pr(shared.cell_pad_x + if col_res.def.resizable { 4.0 } else { 0.0 })
        .role("columnheader")
        .label(col_label)
        .child(title_el);

    if col_res.def.sortable {
        let up_c = if active_sort == Some(GridSortOrder::Ascend) { theme.primary.base } else { theme.color_text_quaternary };
        let down_c = if active_sort == Some(GridSortOrder::Descend) { theme.primary.base } else { theme.color_text_quaternary };
        content = content.child(
            col()
                .key(format!("{}-sort-icons-{}", shared.key, col_id))
                .items_center()
                .justify_center()
                .shrink_by(0.0)
                .child(AntIcon::new(&CARET_UP).size(9.0).color(up_c).build(cx))
                .child(AntIcon::new(&CARET_DOWN).size(9.0).color(down_c).build(cx)),
        );
        let tip = col_res.def.header_tooltip.clone().unwrap_or_else(|| match active_sort {
            None => dl.sort_asc.clone(),
            Some(GridSortOrder::Ascend) => dl.sort_desc.clone(),
            Some(GridSortOrder::Descend) => dl.cancel_sort.clone(),
        });
        let sh = Rc::clone(shared);
        let cid = col_id.clone();
        content = content
            .sorted(active_sort.map(GridSortOrder::is_ascending))
            .help(tip)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .hover_fill(theme.color_bg_text_hover)
            .on_press(TxHandler::from_erased(move |sa, tx| toggle_sort(&sh, &cid, sa, tx)));
    }

    if has_filter {
        let icon_c = if active_filters.is_empty() { theme.color_text_tertiary } else { theme.primary.base };
        let sh = Rc::clone(shared);
        let cid = col_id.clone();
        content = content.child(
            row()
                .key(menu_trig.clone())
                .size(20.0, 20.0)
                .center()
                .shrink_by(0.0)
                .radius(theme.border_radius_xs)
                .hover_fill(theme.color_bg_text_hover)
                .help(dl.filter_title.clone())
                .label(dl.filter_title.clone())
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .on_press(TxHandler::from_erased(move |_, _| {
                    update_grid_state(&sh.store, &sh.scope, &sh.key, sh.selection_mode, |st| {
                        st.open_column_menu = if st.open_column_menu.as_deref() == Some(cid.as_str()) {
                            None
                        } else {
                            Some(cid.clone())
                        };
                    });
                }))
                .child(AntIcon::new(&FILTER).size(12.0).color(icon_c).build(cx)),
        );
    }

    let mut cell = row()
        .key(format!("{}-hdr-cell-{}", shared.key, col_id))
        .w(col_res.width)
        .h_full()
        .shrink_by(0.0)
        .frame_motion(Anim::INSTANT)
        .clip_x();
    if shared.bordered {
        cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], palette.border_color);
    }
    cell = cell.child(content);

    let sh_ctx = Rc::clone(shared);
    let cid_ctx = col_id.clone();
    cell = cell.on_secondary_press_local_handler(PointerHandler::from_erased(move |_, _, _| {
        update_grid_state(&sh_ctx.store, &sh_ctx.scope, &sh_ctx.key, sh_ctx.selection_mode, |st| {
            st.open_column_menu = Some(cid_ctx.clone());
        });
    }));

    if col_res.def.resizable {
        cell = cell.child(build_resize_handle(shared, col_res, theme.primary.base, theme.color_border));
    }
    if menu_open {
        push_column_menu_popup(cx, shared, col_res, &active_filters, &menu_trig, dl);
    }
    cell
}

fn build_resize_handle<T: 'static>(
    shared: &Rc<GridShared<T>>,
    col_res: &ResolvedColumn<T>,
    active_color: Color,
    rest_color: Color,
) -> El {
    let col_id = col_res.def.id.clone();
    let default_w = col_res.def.width;
    let session = DragSession::horizontal().range(col_res.def.min_width, col_res.def.max_width);

    let sh_drag = Rc::clone(shared);
    let cid_drag = col_id.clone();
    let drag_handler = DragHandler::from_erased(move |mut sa, d: &mut Drag, tx: &mut Tx| {
        let start_w = if d.phase == rune::Phase::Down {
            sh_drag
                .store
                .get::<GridStoreState>(&sh_drag.scope, &sh_drag.key)
                .and_then(|st| st.column_widths.get(&cid_drag).copied())
                .unwrap_or(default_w)
        } else {
            d.data
        };
        match session.step_delta(d, start_w, 1.0) {
            DragOutcome::Start(_) => tx.live_only(),
            DragOutcome::Move(next_w) => {
                if (next_w - start_w).abs() > 0.05 || d.dx.abs() > 0.5 {
                    update_grid_state(&sh_drag.store, &sh_drag.scope, &sh_drag.key, sh_drag.selection_mode, |st| {
                        st.column_widths.insert(cid_drag.clone(), next_w);
                    });
                    tx.instant();
                    if let Some(cb) = &sh_drag.callbacks.on_column_resize {
                        cb(sa.reborrow(), &cid_drag, next_w, tx);
                    }
                } else {
                    tx.live_only();
                }
            }
            DragOutcome::Cancelled(saved_start) => {
                update_grid_state(&sh_drag.store, &sh_drag.scope, &sh_drag.key, sh_drag.selection_mode, |st| {
                    st.column_widths.insert(cid_drag.clone(), saved_start);
                });
                tx.instant();
                if let Some(cb) = &sh_drag.callbacks.on_column_resize {
                    cb(sa, &cid_drag, saved_start, tx);
                }
            }
            DragOutcome::Commit(final_w) => {
                let cur_w = sh_drag
                    .store
                    .get::<GridStoreState>(&sh_drag.scope, &sh_drag.key)
                    .and_then(|st| st.column_widths.get(&cid_drag).copied())
                    .unwrap_or(default_w);
                if d.dx.abs() > 0.5 || (cur_w - final_w).abs() > 0.05 {
                    update_grid_state(&sh_drag.store, &sh_drag.scope, &sh_drag.key, sh_drag.selection_mode, |st| {
                        st.column_widths.insert(cid_drag.clone(), final_w);
                    });
                    tx.instant();
                    if let Some(cb) = &sh_drag.callbacks.on_column_resize {
                        cb(sa, &cid_drag, final_w, tx);
                    }
                } else {
                    tx.live_only();
                }
            }
        }
    });

    let sh_dbl = Rc::clone(shared);
    let cid_dbl = col_id.clone();
    let visual_col = col_res.visual_col;
    let dbl_handler = TxHandler::from_erased(move |sa, tx| {
        if let Some(fitted) = compute_resolved_auto_fit_width(&sh_dbl, visual_col) {
            update_grid_state(&sh_dbl.store, &sh_dbl.scope, &sh_dbl.key, sh_dbl.selection_mode, |st| {
                st.column_widths.insert(cid_dbl.clone(), fitted);
            });
            tx.instant();
            if let Some(cb) = &sh_dbl.callbacks.on_column_resize {
                cb(sa, &cid_dbl, fitted, tx);
            }
        }
    });

    let sep_label = col_res.def.title.search_text().unwrap_or(&col_id).to_owned();
    el().key(format!("{}-resize-{}", shared.key, col_id))
        .role("separator")
        .label(sep_label)
        .pin(None, Some(0.0), Some(0.0), Some(0.0))
        .w(8.0)
        .h_full()
        .center()
        .cursor(Cursor::ResizeColumn)
        .hover_group_pointer()
        .on_drag_handler(drag_handler)
        .on_double_press(dbl_handler)
        .child(
            el().key(format!("{}-resize-bar-{}", shared.key, col_id))
                .w(2.0)
                .h((shared.header_height * 0.5).max(12.0))
                .radius(1.0)
                .fill(rest_color)
                .group_fill(active_color),
        )
}

fn toggle_sort<T: 'static>(
    shared: &GridShared<T>,
    col_id: &str,
    sa: StateAccess<'_>,
    tx: &mut Tx,
) {
    let next_sort = update_grid_state(&shared.store, &shared.scope, &shared.key, shared.selection_mode, |st| {
        let cur_dir = st.sort.as_ref().filter(|s| s.column_id == col_id).map(|s| s.order);
        st.sort = GridSortOrder::cycle(cur_dir).map(|order| GridSortState::new(col_id, order));
        st.cached_order = None;
    })
    .sort;
    if let Some(cb) = &shared.callbacks.on_sort {
        cb(sa, next_sort.as_ref(), tx);
    }
}

fn push_column_menu_popup<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    col_res: &ResolvedColumn<T>,
    active_filters: &[String],
    trigger_key: &str,
    dl: &DataGridLocale,
) {
    let theme = cx.theme();
    let col_id = col_res.def.id.clone();
    let close_sh = Rc::clone(shared);
    let close_handler = TxHandler::from_erased(move |_, _| {
        update_grid_state(&close_sh.store, &close_sh.scope, &close_sh.key, close_sh.selection_mode, |st| {
            st.open_column_menu = None;
        });
    });
    cx.push_popup(rune_headless::scrim_handler(
        format!("{}-col-menu-scrim-{}", shared.key, col_id),
        close_handler.clone(),
    ));

    let mut frame = PopupFrame::new(format!("{}-col-menu-{}", shared.key, col_id), trigger_key.to_owned())
        .placement(Placement::BottomRight)
        .width_mode(PopupWidthMode::FitContent)
        .min_width(172.0)
        .role("menu")
        .focus_return(trigger_key.to_owned())
        .on_close(close_handler);

    if !col_res.def.filters.is_empty() {
        frame = frame.child(
            row().w_full().px(8.0).py(4.0).child(
                text(dl.filter_title.clone()).font(theme.font_sm()).color(theme.color_text_tertiary),
            ),
        );
        for opt in &col_res.def.filters {
            let checked = active_filters.iter().any(|v| v == &opt.value);
            let (sh, cid, val) = (Rc::clone(shared), col_id.clone(), opt.value.clone());
            frame = frame.child(menu_item_row(
                cx,
                format!("{}-flt-{}-{}", shared.key, col_id, opt.value),
                opt.text.clone(),
                checked,
                false,
                TxHandler::from_erased(move |sa, tx| {
                    let st = update_grid_state(&sh.store, &sh.scope, &sh.key, sh.selection_mode, |st| {
                        let entry = st.filters.entry(cid.clone()).or_default();
                        if let Some(pos) = entry.iter().position(|x| x == &val) {
                            entry.remove(pos);
                        } else {
                            entry.push(val.clone());
                        }
                        st.cached_order = None;
                    });
                    if let Some(cb) = &sh.callbacks.on_filter_change {
                        cb(sa, &cid, st.filters.get(&cid).map_or(&[], Vec::as_slice), tx);
                    }
                }),
            ));
        }
        frame = frame.child(el().w_full().h(1.0).fill(theme.color_split));
    }

    for (target_pin, label, tag) in [
        (GridPin::Left, dl.pin_left.clone(), "pin-left"),
        (GridPin::Right, dl.pin_right.clone(), "pin-right"),
        (GridPin::None, dl.unpin.clone(), "unpin"),
    ] {
        if col_res.pin == target_pin {
            continue;
        }
        let (sh, cid) = (Rc::clone(shared), col_id.clone());
        frame = frame.child(menu_item_row(
            cx,
            format!("{}-{tag}-{}", shared.key, col_id),
            label,
            false,
            true,
            TxHandler::from_erased(move |sa, tx| {
                update_grid_state(&sh.store, &sh.scope, &sh.key, sh.selection_mode, |st| {
                    st.pins.insert(cid.clone(), target_pin);
                    st.open_column_menu = None;
                });
                if let Some(cb) = &sh.callbacks.on_pin_change {
                    cb(sa, &cid, target_pin, tx);
                }
            }),
        ));
    }

    let (sh_fit, cid_fit, visual_col) = (Rc::clone(shared), col_id.clone(), col_res.visual_col);
    frame = frame.child(menu_item_row(
        cx,
        format!("{}-autofit-{}", shared.key, col_id),
        dl.auto_fit_column.clone(),
        false,
        false,
        TxHandler::from_erased(move |sa, tx| {
            if let Some(w) = compute_resolved_auto_fit_width(&sh_fit, visual_col) {
                update_grid_state(&sh_fit.store, &sh_fit.scope, &sh_fit.key, sh_fit.selection_mode, |st| {
                    st.column_widths.insert(cid_fit.clone(), w);
                    st.open_column_menu = None;
                });
                tx.instant();
                if let Some(cb) = &sh_fit.callbacks.on_column_resize {
                    cb(sa, &cid_fit, w, tx);
                }
            }
        }),
    ));

    let sh_rst = Rc::clone(shared);
    frame = frame.child(menu_item_row(
        cx,
        format!("{}-reset-widths-{}", shared.key, col_id),
        dl.reset_column_widths.clone(),
        false,
        false,
        TxHandler::from_erased(move |_, tx| {
            update_grid_state(&sh_rst.store, &sh_rst.scope, &sh_rst.key, sh_rst.selection_mode, |st| {
                st.column_widths.clear();
                st.open_column_menu = None;
            });
            tx.instant();
        }),
    ));

    frame.push(cx);
}

fn menu_item_row(
    cx: &UiCtx,
    key: String,
    label: String,
    checked: bool,
    show_pin_icon: bool,
    on_press: TxHandler,
) -> El {
    let theme = cx.theme();
    let mut item = row()
        .key(key)
        .w_full()
        .h(theme.control_height_sm.max(24.0))
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(theme.border_radius_xs)
        .role("menuitem")
        .label(label.clone())
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .preserve_focus_on_press(true)
        .press_on_return()
        .hover_fill(theme.color_bg_text_hover)
        .on_press(on_press);
    if checked {
        item = item.child(AntIcon::new(&CHECK).size(12.0).color(theme.primary.base).build(cx));
    } else if show_pin_icon {
        item = item.child(AntIcon::new(&PUSHPIN).size(12.0).color(theme.color_text_tertiary).build(cx));
    }
    item.child(
        text(label)
            .font(theme.font_sm())
            .color(theme.color_text)
            .truncate()
            .grow(1.0)
            .min_w(0.0),
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use rune::Key;

    use antd_primitives::testing::RuneTestHarness;
    use antd_primitives::testing::drivers::key_center;
    use antd_tokens::locale::AntLocale;
    use antd_tokens::theme::ThemeConfig;

    use super::compute_auto_fit_width;
    use crate::data_grid::{
        GridColumn, GridRows, GridSortOrder, GridSortState, VirtualDataGrid,
    };
    use crate::locale::DesktopLocale;

    #[derive(Clone)]
    struct Item {
        id: String,
        name: String,
        score: i32,
    }

    fn sample_rows() -> GridRows<Item> {
        GridRows::from(vec![
            Item { id: "r0".into(), name: "VeryLongServiceEndpointIdentifierNameForAutoFitCheck".into(), score: 20 },
            Item { id: "r1".into(), name: "Beta".into(), score: 5 },
            Item { id: "r2".into(), name: "Gamma".into(), score: 50 },
        ])
    }

    #[test]
    fn auto_fit_width_respects_content_and_clamp() {
        let rows = sample_rows();
        let col = GridColumn::text("name", "Name", |r: &Item| r.name.clone())
            .sortable(true)
            .min_width(60.0)
            .max_width(360.0);
        let fitted = compute_auto_fit_width(&col, &rows, 14.0, 8.0);
        assert!(fitted > 240.0 && fitted <= 360.0, "unexpected auto-fit {fitted}");

        let tight = GridColumn::text("id", "ID", |r: &Item| r.id.clone()).min_width(80.0).max_width(90.0);
        assert_eq!(compute_auto_fit_width(&tight, &rows, 14.0, 8.0), 80.0);
    }

    #[test]
    fn drag_resize_escape_rollback_and_double_click_autofit() {
        #[derive(Default)]
        struct State {
            events: Rc<RefCell<Vec<(String, f32)>>>,
        }
        let events = Rc::new(RefCell::new(Vec::new()));
        let mut h = RuneTestHarness::with_config(
            State { events: Rc::clone(&events) },
            |_, cx| {
                let cols = vec![
                    GridColumn::text("name", "Name", |r: &Item| r.name.clone())
                        .width(100.0)
                        .min_width(60.0)
                        .max_width(420.0),
                    GridColumn::text("score", "Score", |r: &Item| r.score.to_string()).width(90.0),
                ];
                VirtualDataGrid::new("dg", cols, sample_rows(), |r| r.id.clone())
                    .on_column_resize::<State>(|s, id, w, _| {
                        s.events.borrow_mut().push((id.to_owned(), w));
                    })
                    .build(cx)
            },
            (600.0, 320.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        h.pump_frames(2, 0.016);

        let w0 = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-hdr-cell-name")).unwrap().rect[2];
        assert!((w0 - 100.0).abs() < 0.5);

        let (hx, hy) = key_center(h.runtime(), "dg-resize-name");
        h.runtime_mut().pointer_move(hx, hy);
        h.step(0.016);
        h.runtime_mut().pointer_down(hx, hy);
        h.step(0.016);
        h.runtime_mut().pointer_move(hx + 65.0, hy);
        h.step(0.016);
        let mid_w = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-hdr-cell-name")).unwrap().rect[2];
        assert!(mid_w > 155.0, "expected live drag > 155, got {mid_w}");

        h.press_key(Key::Escape);
        h.step(0.016);
        h.runtime_mut().pointer_up(hx + 65.0, hy);
        h.pump_frames(2, 0.016);
        let rolled_w = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-hdr-cell-name")).unwrap().rect[2];
        assert!((rolled_w - 100.0).abs() < 0.5, "expected rollback to 100.0, got {rolled_w}");

        h.drag_key("dg-resize-name", (70.0, 0.0), 4);
        h.pump_frames(2, 0.016);
        let dragged_w = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-hdr-cell-name")).unwrap().rect[2];
        assert!(dragged_w > 160.0, "expected committed drag > 160, got {dragged_w}");

        h.click_key("dg-resize-name");
        h.click_key("dg-resize-name");
        h.pump_frames(2, 0.016);
        let fitted_w = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-hdr-cell-name")).unwrap().rect[2];
        assert!(fitted_w > 240.0, "expected double-click auto-fit > 240, got {fitted_w}");
        assert!(!events.borrow().is_empty());
    }

    #[test]
    fn sort_cycle_and_localized_column_menu() {
        #[derive(Default)]
        struct State {
            sorts: Rc<RefCell<Vec<Option<GridSortState>>>>,
        }
        let sorts = Rc::new(RefCell::new(Vec::new()));
        let mut h = RuneTestHarness::with_config(
            State { sorts: Rc::clone(&sorts) },
            |_, cx| {
                let cols = vec![
                    GridColumn::text("name", "Name", |r: &Item| r.name.clone()).width(140.0),
                    GridColumn::text("score", "Score", |r: &Item| r.score.to_string())
                        .sorter(|a, b| a.score.cmp(&b.score))
                        .width(120.0),
                ];
                VirtualDataGrid::new("dg", cols, sample_rows(), |r| r.id.clone())
                    .on_sort::<State>(|s, sort, _| s.sorts.borrow_mut().push(sort.cloned()))
                    .build(cx)
            },
            (500.0, 320.0),
            ThemeConfig::default(),
            AntLocale::zh_cn(),
        );
        h.pump_frames(2, 0.016);

        h.click_key("dg-hdr-content-score");
        h.pump_frames(2, 0.016);
        let top_asc = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-row-r1")).unwrap().rect[1];
        let bot_asc = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-row-r2")).unwrap().rect[1];
        assert!(top_asc < bot_asc, "ascending sort must place score 5 before 50");

        h.click_key("dg-hdr-content-score");
        h.pump_frames(2, 0.016);
        let top_desc = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-row-r2")).unwrap().rect[1];
        let bot_desc = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("dg-row-r1")).unwrap().rect[1];
        assert!(top_desc < bot_desc, "descending sort must place score 50 before 5");

        h.click_key("dg-hdr-content-score");
        h.pump_frames(2, 0.016);
        assert_eq!(
            sorts.borrow().as_slice(),
            &[
                Some(GridSortState::new("score", GridSortOrder::Ascend)),
                Some(GridSortState::new("score", GridSortOrder::Descend)),
                None,
            ]
        );

        h.right_click_key("dg-hdr-cell-score");
        h.pump_frames(2, 0.016);
        let zh = AntLocale::zh_cn();
        let zh_dl = &zh.ext::<DesktopLocale>().data_grid;
        let texts: Vec<String> = h.runtime().elements().into_iter().filter_map(|e| e.text).collect();
        assert!(texts.iter().any(|t| t == &zh_dl.pin_left), "missing zh pin_left in {texts:?}");
    }
}

