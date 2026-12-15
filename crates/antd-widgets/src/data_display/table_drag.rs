//! Persistent `TableUiState` (`WidgetStore`) and 1:1 row/column drag-sorting with
//! monotonic `Phase::Down` slot snapshotting and `Escape` (`Drag::cancelled`) rollback.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Drag, DragHandler, Phase, StateAccess, Tx};

use crate::data_display::table_column::TableSortState;
use crate::store::WidgetStore;

pub(crate) type TableReorderHandler = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;

#[derive(Clone, Debug, Default)]
pub(crate) struct ActiveTableDrag {
    pub key: String,
    pub active: bool,
    pub start_order: Vec<String>,
    pub slot_rects: Vec<[f32; 4]>,
    pub target_index: Option<usize>,
}

/// Persistent uncontrolled UI state stored per `Table` in `WidgetStore`.
#[derive(Clone, Default)]
pub(crate) struct TableUiState {
    pub multi_sorts: Vec<TableSortState>,
    pub seeded_sort: bool,
    pub expanded_keys: Vec<String>,
    pub seeded_expand: bool,
    pub selected_keys: Vec<String>,
    pub seeded_selection: bool,
    pub sel_menu_open: bool,
    pub current_page: usize,
    pub seeded_page: bool,
    pub page_size: usize,
    pub seeded_page_size: bool,
    pub row_order: Option<Vec<String>>,
    pub last_row_sig: u64,
    pub col_order: Option<Vec<String>>,
    pub last_col_sig: u64,
    pub row_rects: HashMap<String, [f32; 4]>,
    pub col_rects: HashMap<String, [f32; 4]>,
    pub drag_row: Option<ActiveTableDrag>,
    pub drag_col: Option<ActiveTableDrag>,
    pub last_scroll_req: Option<(String, u64)>,
}

pub(crate) fn update_table_state<R>(
    store: &WidgetStore,
    scope: &str,
    table_key: &str,
    f: impl FnOnce(&mut TableUiState) -> R,
) -> R {
    let mut out = None;
    store.update::<TableUiState>(scope, table_key, TableUiState::default, |st| {
        out = Some(f(st));
    });
    out.expect("WidgetStore::update always invokes callback")
}

/// Moves `item_key` in `order` to `target_idx` cleanly.
pub(crate) fn reorder_keys_at(order: &mut Vec<String>, item_key: &str, target_idx: usize) {
    let Some(cur_idx) = order.iter().position(|k| k == item_key) else {
        return;
    };
    if cur_idx == target_idx || target_idx >= order.len() {
        return;
    }
    let item = order.remove(cur_idx);
    order.insert(target_idx, item);
}

/// Computes deterministic target slot index from captured `Phase::Down` rects (`axis = 0` X or `1` Y).
fn slot_index_for_coord(slot_rects: &[[f32; 4]], coord: f32, axis: usize) -> usize {
    if slot_rects.is_empty() {
        return 0;
    }
    let size_idx = axis + 2;
    let mut best = 0usize;
    let mut best_dist = f32::INFINITY;
    for (idx, r) in slot_rects.iter().enumerate() {
        let center = r[axis] + r[size_idx] * 0.5;
        let dist = (coord - center).abs();
        if dist < best_dist {
            best_dist = dist;
            best = idx;
        }
    }
    best
}

/// Builds a 1:1 row drag handler (for drag handle or whole-row drag) with `Escape` rollback.
pub(crate) fn make_row_drag_handler(
    store: WidgetStore,
    scope: String,
    table_key: String,
    row_key: String,
    visible_row_keys: Vec<String>,
    on_reorder: Option<TableReorderHandler>,
) -> DragHandler {
    DragHandler::from_erased(move |s, d: &mut Drag, tx| match d.phase {
        Phase::Down => {
            update_table_state(&store, &scope, &table_key, |st| {
                let start_order = st
                    .row_order
                    .clone()
                    .unwrap_or_else(|| visible_row_keys.clone());
                let slot_rects: Vec<[f32; 4]> = start_order
                    .iter()
                    .filter_map(|k| st.row_rects.get(k).copied())
                    .collect();
                st.drag_row = Some(ActiveTableDrag {
                    key: row_key.clone(),
                    active: false,
                    start_order,
                    slot_rects,
                    target_index: None,
                });
            });
        }
        Phase::Move => {
            let moved = d.dx.abs() >= 4.0 || d.dy.abs() >= 4.0;
            let [_, wy] = d.window_point();
            update_table_state(&store, &scope, &table_key, |st| {
                let Some(drag) = &mut st.drag_row else {
                    return;
                };
                if !drag.active && moved {
                    drag.active = true;
                }
                if !drag.active {
                    return;
                }
                let target_idx = if drag.slot_rects.len() == drag.start_order.len() {
                    slot_index_for_coord(&drag.slot_rects, wy, 1)
                } else {
                    let mut list: Vec<(usize, [f32; 4])> = drag
                        .start_order
                        .iter()
                        .enumerate()
                        .filter_map(|(i, k)| st.row_rects.get(k).map(|r| (i, *r)))
                        .collect();
                    list.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
                    list.into_iter()
                        .min_by(|a, b| {
                            (wy - (a.1[1] + a.1[3] * 0.5))
                                .abs()
                                .total_cmp(&(wy - (b.1[1] + b.1[3] * 0.5)).abs())
                        })
                        .map_or(0, |(i, _)| i)
                };
                drag.target_index = Some(target_idx);
                let mut next = drag.start_order.clone();
                reorder_keys_at(&mut next, &drag.key, target_idx);
                st.row_order = Some(next);
            });
        }
        Phase::Up => {
            let committed = update_table_state(&store, &scope, &table_key, |st| {
                let Some(drag) = st.drag_row.take() else {
                    return None;
                };
                if d.cancelled() || !drag.active {
                    if d.cancelled() {
                        st.row_order = Some(drag.start_order);
                    }
                    return None;
                }
                let order = st.row_order.clone().unwrap_or(drag.start_order);
                Some(order)
            });
            if let Some(new_order) = committed
                && let Some(cb) = &on_reorder
            {
                cb(s, &new_order, tx);
            }
        }
    })
}

/// Builds a 1:1 header column drag-reorder handler with `Escape` rollback.
pub(crate) fn make_col_drag_handler(
    store: WidgetStore,
    scope: String,
    table_key: String,
    col_key: String,
    visible_col_keys: Vec<String>,
    on_reorder: Option<TableReorderHandler>,
) -> DragHandler {
    DragHandler::from_erased(move |s, d: &mut Drag, tx| match d.phase {
        Phase::Down => {
            update_table_state(&store, &scope, &table_key, |st| {
                let start_order = st
                    .col_order
                    .clone()
                    .unwrap_or_else(|| visible_col_keys.clone());
                let slot_rects: Vec<[f32; 4]> = start_order
                    .iter()
                    .filter_map(|k| st.col_rects.get(k).copied())
                    .collect();
                st.drag_col = Some(ActiveTableDrag {
                    key: col_key.clone(),
                    active: false,
                    start_order,
                    slot_rects,
                    target_index: None,
                });
            });
        }
        Phase::Move => {
            let moved = d.dx.abs() >= 4.0 || d.dy.abs() >= 4.0;
            let [wx, _] = d.window_point();
            update_table_state(&store, &scope, &table_key, |st| {
                let Some(drag) = &mut st.drag_col else {
                    return;
                };
                if !drag.active && moved {
                    drag.active = true;
                }
                if !drag.active {
                    return;
                }
                let target_idx = if drag.slot_rects.len() == drag.start_order.len() {
                    slot_index_for_coord(&drag.slot_rects, wx, 0)
                } else {
                    let mut list: Vec<(usize, [f32; 4])> = drag
                        .start_order
                        .iter()
                        .enumerate()
                        .filter_map(|(i, k)| st.col_rects.get(k).map(|r| (i, *r)))
                        .collect();
                    list.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
                    list.into_iter()
                        .min_by(|a, b| {
                            (wx - (a.1[0] + a.1[2] * 0.5))
                                .abs()
                                .total_cmp(&(wx - (b.1[0] + b.1[2] * 0.5)).abs())
                        })
                        .map_or(0, |(i, _)| i)
                };
                drag.target_index = Some(target_idx);
                let mut next = drag.start_order.clone();
                reorder_keys_at(&mut next, &drag.key, target_idx);
                st.col_order = Some(next);
            });
        }
        Phase::Up => {
            let committed = update_table_state(&store, &scope, &table_key, |st| {
                let Some(drag) = st.drag_col.take() else {
                    return None;
                };
                if d.cancelled() || !drag.active {
                    if d.cancelled() {
                        st.col_order = Some(drag.start_order);
                    }
                    return None;
                }
                let order = st.col_order.clone().unwrap_or(drag.start_order);
                Some(order)
            });
            if let Some(new_order) = committed
                && let Some(cb) = &on_reorder
            {
                cb(s, &new_order, tx);
            }
        }
    })
}
