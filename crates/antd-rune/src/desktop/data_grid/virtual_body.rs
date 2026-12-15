//! Virtualized grid data source (`GridRows`), display mapping, `El::virtual_rows_erased` body,
//! sticky pinned columns, `SelectionModel` keyboard/pointer handling, and cell overlay portals.

use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{
    Align, Color, Cursor, El, GrowthSpec, Key, KeyHandler, ScrollPos, ScrollSpec, Shadow,
    StateAccess, StateRef, TextStyle, Tx, TxHandler, col, el, row, text,
};

use crate::context::UiCtx;
use crate::desktop::locale::DataGridLocale;
use crate::icons::{AntIcon, INBOX};
use crate::overlay::OverlayCollector;
use crate::primitives::{SelectionKeyOutcome, SelectionMode};
use crate::store::WidgetStore;
use crate::theme::{AntTheme, AntThemeExt};

use super::clipboard;
use super::{
    GridAlign, GridColumn, GridPalette, GridShared, GridSortState, GridStoreState, ResolvedColumn,
    grid_focus_key, grid_row_element_key, grid_viewport_key, is_select_all_shortcut,
    normalized_cell_range, selected_indices_after_sync, update_grid_state,
};

/// Row identity function type returning a stable key for display index `usize`.
pub type GridRowKeyFn = Rc<dyn Fn(usize) -> String>;

/// Result emitted when row or cell selection changes inside [`VirtualDataGrid`](super::VirtualDataGrid).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridSelectionUpdate {
    pub selected_indices: Vec<usize>,
    pub active_cell: Option<(usize, usize)>,
}

/// Zero-copy or lazy backing data source for [`VirtualDataGrid`](super::VirtualDataGrid).
pub enum GridRows<T: 'static> {
    Vec(Rc<Vec<T>>),
    Slice(Rc<[T]>),
    Lazy { len: usize, get: Rc<dyn Fn(usize) -> T> },
}

impl<T: 'static> Clone for GridRows<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Vec(v) => Self::Vec(Rc::clone(v)),
            Self::Slice(s) => Self::Slice(Rc::clone(s)),
            Self::Lazy { len, get } => Self::Lazy { len: *len, get: Rc::clone(get) },
        }
    }
}

impl<T: 'static> From<Rc<Vec<T>>> for GridRows<T> { fn from(v: Rc<Vec<T>>) -> Self { Self::Vec(v) } }
impl<T: 'static> From<Rc<[T]>> for GridRows<T> { fn from(s: Rc<[T]>) -> Self { Self::Slice(s) } }
impl<T: 'static> From<Vec<T>> for GridRows<T> { fn from(v: Vec<T>) -> Self { Self::Vec(Rc::new(v)) } }
impl<T: Clone + 'static> From<&[T]> for GridRows<T> { fn from(s: &[T]) -> Self { Self::Slice(Rc::from(s.to_vec())) } }

impl<T: 'static> GridRows<T> {
    /// Creates a lazily computed virtual row provider for very large datasets.
    pub fn lazy(len: usize, get: impl Fn(usize) -> T + 'static) -> Self {
        Self::Lazy { len, get: Rc::new(get) }
    }

    /// Total row count before filtering.
    pub fn len(&self) -> usize {
        match self {
            Self::Vec(v) => v.len(),
            Self::Slice(s) => s.len(),
            Self::Lazy { len, .. } => *len,
        }
    }

    /// Returns `true` when `self.len() == 0`.
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// Invokes `f` with a reference to row `index` without cloning backing storage when possible.
    pub fn with_row<R>(&self, index: usize, f: impl FnOnce(&T) -> R) -> Option<R> {
        match self {
            Self::Vec(v) => v.get(index).map(f),
            Self::Slice(s) => s.get(index).map(f),
            Self::Lazy { len, get } => (index < *len).then(|| f(&get(index))),
        }
    }

    pub(in crate::desktop::data_grid) fn identity_hash(&self, explicit_version: Option<u64>) -> u64 {
        let mut h = DefaultHasher::new();
        self.len().hash(&mut h);
        if let Some(v) = explicit_version {
            1u8.hash(&mut h);
            v.hash(&mut h);
        } else {
            0u8.hash(&mut h);
            match self {
                Self::Vec(v) => (Rc::as_ptr(v) as usize).hash(&mut h),
                Self::Slice(s) => (Rc::as_ptr(s) as *const () as usize).hash(&mut h),
                Self::Lazy { get, .. } => (Rc::as_ptr(get) as *const () as usize).hash(&mut h),
            }
        }
        h.finish()
    }
}

#[derive(Clone, Debug)]
pub(in crate::desktop::data_grid) enum DisplayMap {
    Identity(usize),
    Mapped(Rc<Vec<usize>>),
}

impl DisplayMap {
    pub(in crate::desktop::data_grid) fn len(&self) -> usize {
        match self { Self::Identity(n) => *n, Self::Mapped(v) => v.len() }
    }
    pub(in crate::desktop::data_grid) fn is_empty(&self) -> bool { self.len() == 0 }
    pub(in crate::desktop::data_grid) fn orig_index(&self, display_idx: usize) -> Option<usize> {
        match self { Self::Identity(n) => (display_idx < *n).then_some(display_idx), Self::Mapped(v) => v.get(display_idx).copied() }
    }
}

pub(in crate::desktop::data_grid) fn compute_order_hash(
    rows_hash: u64,
    sort: Option<&GridSortState>,
    filters: &HashMap<String, Vec<String>>,
) -> u64 {
    let mut h = DefaultHasher::new();
    rows_hash.hash(&mut h);
    sort.hash(&mut h);
    let mut keys: Vec<&String> = filters.iter().filter(|(_, v)| !v.is_empty()).map(|(k, _)| k).collect();
    keys.sort();
    for k in keys {
        k.hash(&mut h);
        filters[k].hash(&mut h);
    }
    h.finish()
}

#[allow(clippy::too_many_arguments)]
pub(in crate::desktop::data_grid) fn resolve_display_map<T: 'static>(
    store: &WidgetStore,
    scope: &str,
    grid_key: &str,
    order_hash: u64,
    rows: &GridRows<T>,
    columns: &[GridColumn<T>],
    sort: Option<&GridSortState>,
    filters: &HashMap<String, Vec<String>>,
    cached: Option<&(u64, Rc<Vec<usize>>)>,
) -> DisplayMap {
    let active_filters: Vec<(&GridColumn<T>, &Vec<String>)> = columns
        .iter()
        .filter_map(|c| filters.get(&c.id).filter(|v| !v.is_empty()).map(|vals| (c, vals)))
        .collect();
    let active_sorter = sort.and_then(|s| {
        columns.iter().find(|c| c.id == s.column_id).and_then(|c| c.sorter.as_ref().map(|cmp| (s.order, cmp)))
    });
    if active_filters.is_empty() && active_sorter.is_none() {
        return DisplayMap::Identity(rows.len());
    }
    if let Some((prev_hash, prev_vec)) = cached
        && *prev_hash == order_hash
    {
        return DisplayMap::Mapped(Rc::clone(prev_vec));
    }

    let mut indices: Vec<usize> = if active_filters.is_empty() {
        (0..rows.len()).collect()
    } else {
        (0..rows.len())
            .filter(|&i| {
                rows.with_row(i, |row| {
                    active_filters.iter().all(|(col, selected)| {
                        if let Some(pred) = &col.on_filter {
                            selected.iter().any(|val| pred(row, val))
                        } else {
                            let txt = col.extract_text(row, i);
                            selected.iter().any(|val| txt == *val)
                        }
                    })
                })
                .unwrap_or(false)
            })
            .collect()
    };

    if let Some((dir, cmp)) = active_sorter {
        indices.sort_by(|&a, &b| {
            let ord = rows.with_row(a, |ra| rows.with_row(b, |rb| cmp(ra, rb))).flatten().unwrap_or(Ordering::Equal);
            dir.apply(ord)
        });
    }

    let rc = Rc::new(indices);
    store.update(scope, grid_key, || GridStoreState::new(SelectionMode::Multiple), |st| {
        st.cached_order = Some((order_hash, Rc::clone(&rc)));
    });
    DisplayMap::Mapped(rc)
}

pub(in crate::desktop::data_grid) fn total_columns_width<T: 'static>(shared: &GridShared<T>) -> f32 {
    shared.columns.iter().map(|c| c.width).sum::<f32>().max(120.0)
}

#[allow(clippy::too_many_arguments)]
pub(in crate::desktop::data_grid) fn build_virtual_body<T: 'static>(
    cx: &UiCtx,
    shared: &Rc<GridShared<T>>,
    _state: &GridStoreState,
    palette: &GridPalette,
    header_el: Option<El>,
    empty_text_override: Option<&str>,
    dl: &DataGridLocale,
    order_hash: u64,
) -> El {
    let total_cols_w = total_columns_width(shared);
    let scroll_sh = Rc::clone(shared);
    let mut viewport = col()
        .key(grid_viewport_key(&shared.key))
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .scroll(ScrollSpec { stick_bottom: false })
        .scroll_xy()
        .on_scroll_offset(move |pos: ScrollPos| {
            let prev = scroll_sh.store.get::<GridStoreState>(&scroll_sh.scope, &scroll_sh.key)
                .map_or([0.0, 0.0], |st| st.scroll_xy);
            if (prev[0] - pos.offset[0]).abs() > 0.5 || (prev[1] - pos.offset[1]).abs() > 0.5 {
                scroll_sh.store.update(
                    &scroll_sh.scope, &scroll_sh.key,
                    || GridStoreState::new(scroll_sh.selection_mode),
                    |st| st.scroll_xy = pos.offset,
                );
            }
        });

    if let Some(hdr) = header_el {
        viewport = viewport.child(hdr);
    }
    if shared.display.is_empty() {
        return viewport.child(build_empty_view(cx, shared, palette, empty_text_override, dl, total_cols_w));
    }

    let key_sh = Rc::clone(shared);
    let row_sh = Rc::clone(shared);
    let pal = *palette;
    let theme_rc = Rc::clone(cx.theme_rc());
    let locale_rc = Rc::clone(cx.locale_rc());
    let font_base = theme_rc.font_base();
    let font_tabular = theme_rc.font_tabular(shared.font_size);

    viewport.child(
        col()
            .key(format!("{}-rows", shared.key))
            .min_w(total_cols_w)
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows_erased(
                shared.display.len(),
                shared.row_height,
                move |_sr, display_idx| {
                    let row_id = key_sh
                        .display
                        .orig_index(display_idx)
                        .and_then(|orig_idx| key_sh.rows.with_row(orig_idx, |row| (key_sh.row_key)(row)))
                        .unwrap_or_else(|| format!("missing-{display_idx}"));
                    Cow::Owned(grid_row_element_key(&key_sh.key, &row_id))
                },
                move |_sr: StateRef<'_>, display_idx: usize| {
                    build_virtual_row(&row_sh, &pal, &theme_rc, &locale_rc, &font_base, &font_tabular, display_idx, total_cols_w)
                },
            )
            .virtual_rows_version(order_hash)
            .virtual_overscan(0.5, 0.25),
    )
}

fn build_empty_view<T: 'static>(
    cx: &UiCtx,
    shared: &GridShared<T>,
    palette: &GridPalette,
    empty_text_override: Option<&str>,
    dl: &DataGridLocale,
    total_cols_w: f32,
) -> El {
    let theme = cx.theme();
    let custom_empty = empty_text_override.is_none().then(|| theme.try_render_empty("VirtualDataGrid", cx)).flatten();
    let content = custom_empty.unwrap_or_else(|| {
        let label = empty_text_override.unwrap_or(dl.empty_text.as_str()).to_owned();
        col()
            .items_center()
            .justify_center()
            .gap(theme.padding_xs)
            .py(theme.padding_lg)
            .child(AntIcon::new(&INBOX).size(32.0).color(theme.color_text_quaternary).build(cx))
            .child(text(label).font(theme.font_base()).color(theme.color_text_tertiary))
    });
    col()
        .key(format!("{}-empty", shared.key))
        .min_w(total_cols_w)
        .w_full()
        .grow(1.0)
        .min_h(120.0)
        .fill(palette.row_bg)
        .items_center()
        .justify_center()
        .child(content)
}

#[allow(clippy::too_many_arguments)]
fn build_virtual_row<T: 'static>(
    shared: &Rc<GridShared<T>>,
    palette: &GridPalette,
    theme_rc: &Rc<AntTheme>,
    locale_rc: &Rc<crate::locale::AntLocale>,
    font_base: &TextStyle,
    font_tabular: &TextStyle,
    display_idx: usize,
    total_cols_w: f32,
) -> El {
    let Some(orig_idx) = shared.display.orig_index(display_idx) else {
        return el().h(shared.row_height).w_full();
    };
    let row_id = shared.rows.with_row(orig_idx, |r| (shared.row_key)(r)).unwrap_or_else(|| format!("row-{orig_idx}"));
    let st = shared.store.get::<GridStoreState>(&shared.scope, &shared.key)
        .unwrap_or_else(|| GridStoreState::new(shared.selection_mode));
    let is_disabled = shared.is_display_row_disabled(display_idx);
    let is_selected = shared.selectable && st.selection.is_selected(display_idx);

    let base_bg = if is_disabled {
        palette.row_disabled_bg
    } else if is_selected {
        palette.row_selected_bg
    } else if shared.striped && display_idx % 2 == 1 {
        palette.row_striped_bg
    } else {
        palette.row_bg
    };
    let hover_bg = if is_disabled { base_bg } else if is_selected { palette.row_selected_hover_bg } else { palette.row_hover_bg };

    let row_h = shared.row_height;
    let row_cx = shared.columns.iter().any(|c| c.def.render.is_some()).then(|| {
        UiCtx::from_parts(
            Rc::clone(theme_rc),
            Rc::clone(locale_rc),
            Rc::new(RefCell::new(OverlayCollector::new())),
            shared.store.clone(),
            Rc::clone(&shared.host),
            format!("{}/row-{}", shared.scope, row_id),
        )
    });

    let mut row_el = row()
        .key(grid_row_element_key(&shared.key, &row_id))
        .min_w(total_cols_w)
        .w_full()
        .h(row_h)
        .shrink_by(0.0)
        .fill(base_bg)
        .hover_group_pointer()
        .role("row")
        .label(shared.row_label(display_idx))
        .row_index(display_idx)
        .a11y_selected(is_selected)
        .disabled(is_disabled);
    if !is_disabled { row_el = row_el.hover_fill(hover_bg); }
    if shared.bordered { row_el = row_el.border_sides([0.0, 0.0, 1.0, 0.0], palette.border_color); }

    let build_section = |cols: &[ResolvedColumn<T>]| -> Vec<El> {
        cols.iter()
            .map(|c| build_body_cell(
                shared, palette, theme_rc, font_base, font_tabular,
                row_cx.as_ref(), &row_id, display_idx, orig_idx, c, &st, is_disabled,
            ))
            .collect()
    };

    let left_cols = shared.left_columns();
    if !left_cols.is_empty() {
        row_el = row_el.child(build_pinned_row_group(
            shared, palette, &row_id, base_bg, hover_bg, is_disabled, true, build_section(left_cols),
        ));
    }
    let center_cols = shared.center_columns();
    if !center_cols.is_empty() {
        let mut center_group = row().key(format!("{}-r-{row_id}-center", shared.key)).h(row_h).shrink_by(0.0);
        for cell in build_section(center_cols) { center_group = center_group.child(cell); }
        row_el = row_el.child(center_group);
    }
    row_el = row_el.child(el().key(format!("{}-r-{row_id}-spacer", shared.key)).grow(1.0).min_w(0.0).h(row_h));
    let right_cols = shared.right_columns();
    if !right_cols.is_empty() {
        row_el = row_el.child(build_pinned_row_group(
            shared, palette, &row_id, base_bg, hover_bg, is_disabled, false, build_section(right_cols),
        ));
    }
    row_el
}

#[allow(clippy::too_many_arguments)]
fn build_pinned_row_group<T: 'static>(
    shared: &GridShared<T>,
    palette: &GridPalette,
    row_id: &str,
    base_bg: Color,
    hover_bg: Color,
    is_disabled: bool,
    left: bool,
    cells: Vec<El>,
) -> El {
    let tag = if left { "left" } else { "right" };
    let mut group = row()
        .key(format!("{}-r-{row_id}-{tag}", shared.key))
        .h(shared.row_height)
        .shrink_by(0.0)
        .fill(base_bg)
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
    if !is_disabled { group = group.group_fill(hover_bg); }
    for cell in cells { group = group.child(cell); }
    group
}

#[allow(clippy::too_many_arguments)]
fn build_body_cell<T: 'static>(
    shared: &Rc<GridShared<T>>,
    palette: &GridPalette,
    theme: &AntTheme,
    font_base: &TextStyle,
    font_tabular: &TextStyle,
    row_cx: Option<&UiCtx>,
    row_id: &str,
    display_idx: usize,
    orig_idx: usize,
    col_res: &ResolvedColumn<T>,
    state: &GridStoreState,
    is_disabled: bool,
) -> El {
    let visual_col = col_res.visual_col;
    let is_active = shared.cell_selection && state.active_cell == Some((display_idx, visual_col));
    let in_range = shared.cell_selection && state.cell_range.is_some_and(|(a, b)| {
        let ((r0, c0), (r1, c1)) = normalized_cell_range(a, b);
        (r0..=r1).contains(&display_idx) && (c0..=c1).contains(&visual_col)
    });

    let mut cell = row()
        .key(format!("{}-c-{}-{}", shared.key, row_id, col_res.def.id))
        .w(col_res.width)
        .h(shared.row_height)
        .shrink_by(0.0)
        .px(shared.cell_pad_x)
        .items_center()
        .clip_x()
        .role("gridcell")
        .column_index(visual_col);
    if shared.bordered { cell = cell.border_sides([0.0, 1.0, 0.0, 0.0], palette.border_color); }
    if in_range && !is_active { cell = cell.fill(theme.primary.bg); }
    if is_active { cell = cell.border(1.5, palette.cell_active_border); }

    let text_align = match col_res.def.effective_align() {
        GridAlign::Left => { cell = cell.justify_start(); Align::Start }
        GridAlign::Center => { cell = cell.justify_center(); Align::Center }
        GridAlign::Right => { cell = cell.justify_end(); Align::End }
    };

    let mut overlays = Vec::new();
    if let (Some(render), Some(rcx)) = (&col_res.def.render, row_cx) {
        let cell_cx = rcx.with_scope(&col_res.def.id);
        let child = shared.rows.with_row(orig_idx, |item| render(item, orig_idx, &cell_cx)).unwrap_or_else(el);
        overlays = cell_cx.drain_overlay_elements();
        cell = cell.child(child);
    } else {
        let value = shared.rows.with_row(orig_idx, |item| col_res.def.extract_text(item, orig_idx)).unwrap_or_default();
        let font = if col_res.def.numeric { font_tabular.clone() } else { font_base.clone() };
        let color = if is_disabled { theme.color_text_disabled } else { theme.color_text };
        cell = cell.child(text(value).font(font).color(color).align(text_align).truncate().grow(1.0).min_w(0.0));
    }

    for ov in overlays { cell = cell.portal(shared.overlay_target.clone(), ov); }

    if !is_disabled && (shared.selectable || shared.cell_selection) {
        let sh = Rc::clone(shared);
        cell = cell.cursor(Cursor::Pointer).on_press(TxHandler::from_erased(move |sa, tx| {
            handle_cell_click(&sh, display_idx, visual_col, tx.mods(), sa, tx);
        }));
    }
    cell
}

fn update_cell_selection(st: &mut GridStoreState, row: usize, col: usize, shift: bool, collapse: bool) {
    if shift {
        let anchor = st.cell_range.map_or_else(|| st.active_cell.unwrap_or((row, col)), |(a, _)| a);
        st.cell_range = Some((anchor, (row, col)));
    } else if collapse {
        st.cell_range = Some(((row, col), (row, col)));
    } else {
        st.cell_range = None;
    }
    st.active_cell = Some((row, col));
}

fn handle_cell_click<T: 'static>(
    shared: &Rc<GridShared<T>>,
    display_idx: usize,
    visual_col: usize,
    mods: rune::Mods,
    sa: StateAccess<'_>,
    tx: &mut Tx,
) {
    let total = shared.display.len();
    if display_idx >= total || shared.is_display_row_disabled(display_idx) {
        return;
    }
    let primary = mods.cmd || mods.ctrl;
    let mut next_selected = None;
    update_grid_state(&shared.store, &shared.scope, &shared.key, shared.selection_mode, |st| {
        let sel_changed = shared.selectable && st.selection.click(display_idx, mods, |i| shared.is_display_row_disabled(i));
        if shared.cell_selection {
            let collapse = !(primary && shared.selection_mode == SelectionMode::Multiple);
            update_cell_selection(st, display_idx, visual_col, mods.shift, collapse);
        }
        if sel_changed {
            next_selected = Some(selected_indices_after_sync(shared, st.selection.selected()));
        }
    });
    tx.focus(grid_focus_key(&shared.key), false);
    if let (Some(sel), Some(cb)) = (next_selected, &shared.callbacks.on_selection_change) {
        cb(sa, &sel, tx);
    }
}

/// Builds the frame-level keyboard handler (`Mod+C`, `Mod+A`, arrow/Shift/Space/Home/End navigation).
pub(in crate::desktop::data_grid) fn build_grid_key_handler<T: 'static>(
    shared: Rc<GridShared<T>>,
    copy_enabled: bool,
) -> KeyHandler {
    KeyHandler::from_erased(move |sa, ev, tx| {
        if copy_enabled && clipboard::is_copy_shortcut(ev) {
            clipboard::perform_copy(&shared, sa, tx);
            return true;
        }
        let total = shared.display.len();
        if !shared.selectable || total == 0 {
            return false;
        }
        if is_select_all_shortcut(ev) {
            let mut sel = Vec::new();
            update_grid_state(&shared.store, &shared.scope, &shared.key, shared.selection_mode, |st| {
                let indices: Vec<usize> = (0..total).filter(|&i| !shared.is_display_row_disabled(i)).collect();
                if shared.selection_mode == SelectionMode::Multiple {
                    st.selection.set_selected(indices.iter().copied());
                } else if let Some(&first) = indices.first() {
                    st.selection.set_selected([first]);
                }
                st.cell_range = None;
                sel = selected_indices_after_sync(&shared, st.selection.selected());
            });
            if let Some(cb) = &shared.callbacks.on_selection_change { cb(sa, &sel, tx); }
            return true;
        }
        if shared.cell_selection
            && matches!(ev.key, Key::Left | Key::Right)
            && !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.alt && !shared.columns.is_empty()
        {
            let max_c = shared.columns.len() - 1;
            update_grid_state(&shared.store, &shared.scope, &shared.key, shared.selection_mode, |st| {
                let (r, c) = st.active_cell.unwrap_or((0, 0));
                let next_c = if matches!(ev.key, Key::Left) { c.saturating_sub(1) } else { (c + 1).min(max_c) };
                update_cell_selection(st, r, next_c, ev.mods.shift, true);
            });
            return true;
        }

        let (mut outcome, mut focused_row, mut next_sel) = (SelectionKeyOutcome::Ignored, None, None);
        update_grid_state(&shared.store, &shared.scope, &shared.key, shared.selection_mode, |st| {
            outcome = st.selection.handle_key(ev, total, 10, 0.0, true, |_| "", |i| shared.is_display_row_disabled(i));
            if let SelectionKeyOutcome::SelectionChanged(idx) | SelectionKeyOutcome::Toggled(idx) = outcome {
                if shared.cell_selection {
                    let c = st.active_cell.map_or(0, |(_, c)| c);
                    update_cell_selection(st, idx, c, ev.mods.shift, true);
                }
                next_sel = Some(selected_indices_after_sync(&shared, st.selection.selected()));
            }
            focused_row = st.selection.cursor();
        });
        if outcome == SelectionKeyOutcome::Ignored {
            return false;
        }
        if let Some(row_idx) = focused_row
            && let Some(orig_idx) = shared.display.orig_index(row_idx)
            && let Some(row_id) = shared.rows.with_row(orig_idx, |r| (shared.row_key)(r))
        {
            tx.scroll_into_view(grid_row_element_key(&shared.key, &row_id));
        }
        if let (Some(sel), Some(cb)) = (next_sel, &shared.callbacks.on_selection_change) { cb(sa, &sel, tx); }
        true
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use rune::{Key, Mods, PhysicalInput};

    use super::GridRows;
    use crate::data_entry::{Select, SelectOption};
    use crate::desktop::data_grid::{GridColumn, GridPin, VirtualDataGrid};
    use crate::locale::AntLocale;
    use crate::primitives::SelectionMode;
    use crate::testing::RuneTestHarness;
    use crate::theme::ThemeConfig;

    #[derive(Clone)]
    struct RowData { id: String, name: String, amount: f64, tier: String }

    fn make_cols() -> Vec<GridColumn<RowData>> {
        vec![
            GridColumn::text("id", "ID", |r: &RowData| r.id.clone()).fixed(GridPin::Left).width(90.0),
            GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(180.0),
            GridColumn::text("tier", "Tier", |r: &RowData| r.tier.clone()).width(180.0),
            GridColumn::text("amt", "Amount", |r: &RowData| format!("{:.2}", r.amount)).numeric(true).width(140.0),
            GridColumn::text("act", "Action", |r: &RowData| format!("Act-{}", r.id)).fixed(GridPin::Right).width(90.0),
        ]
    }

    #[test]
    fn virtual_100k_rows_bounded_mount_and_pinned_sync() {
        let rows = GridRows::lazy(100_000, |i| RowData {
            id: format!("r{i}"),
            name: format!("Service {i}"),
            amount: (i as f64) * 1.25,
            tier: "pro".into(),
        });
        let mut h = RuneTestHarness::with_config(
            (),
            move |_, cx| {
                VirtualDataGrid::new("g100k", make_cols(), rows.clone(), |r| r.id.clone())
                    .height(320.0)
                    .row_height(28.0)
                    .build(cx)
            },
            (500.0, 360.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        h.pump_frames(2, 0.016);

        let count_mounted = |h: &RuneTestHarness<()>| -> usize {
            h.runtime().elements().into_iter()
                .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("g100k-row-")))
                .count()
        };
        let initial_rows = count_mounted(&h);
        assert!(initial_rows > 0 && initial_rows < 100, "mounted={initial_rows}");

        h.update_state(|_, tx| tx.scroll_to_instant_f64("g100k-viewport", 0.0, 1_400_000.0));
        h.pump_frames(3, 0.016);
        let mid_rows = count_mounted(&h);
        assert!(mid_rows > 0 && mid_rows < 100, "mid mounted={mid_rows}");
        assert!(h.runtime().elements().iter().any(|e| e.key.as_deref() == Some("g100k-row-r50000")));

        h.update_state(|_, tx| tx.scroll_to_x("g100k-viewport", 180.0));
        h.pump_frames(3, 0.016);
        let elems = h.runtime().elements();
        let vp = elems.iter().find(|e| e.key.as_deref() == Some("g100k-viewport")).unwrap().rect;
        let hdr_left = elems.iter().find(|e| e.key.as_deref() == Some("g100k-hdr-left")).unwrap().rect;
        let row_left = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-left")).unwrap().rect;
        let row_center = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-center")).unwrap().rect;
        let row_right = elems.iter().find(|e| e.key.as_deref() == Some("g100k-r-r50000-right")).unwrap().rect;
        assert!((hdr_left[0] - vp[0]).abs() < 1.5 && (row_left[0] - vp[0]).abs() < 1.5);
        assert!((row_left[1] - row_center[1]).abs() < 0.5 && (row_right[1] - row_center[1]).abs() < 0.5);
        assert!((row_right[0] + row_right[2] - (vp[0] + vp[2])).abs() < 1.5);
    }

    #[test]
    fn selection_shift_range_ctrl_toggle_disabled_and_keyboard() {
        #[derive(Default)]
        struct State { sel: Rc<RefCell<Vec<usize>>> }
        let sel = Rc::new(RefCell::new(Vec::new()));
        let rows = GridRows::from((0..8).map(|i| RowData {
            id: format!("r{i}"), name: format!("Row {i}"), amount: i as f64, tier: "free".into(),
        }).collect::<Vec<_>>());
        let mut h = RuneTestHarness::with_config(
            State { sel: Rc::clone(&sel) },
            move |_, cx| {
                let cols = vec![
                    GridColumn::text("id", "ID", |r: &RowData| r.id.clone()).width(80.0),
                    GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(180.0),
                ];
                VirtualDataGrid::new("gsel", cols, rows.clone(), |r| r.id.clone())
                    .selection_mode(SelectionMode::Multiple)
                    .is_row_disabled(|_, orig| orig == 2)
                    .on_selection_change::<State>(|s, v, _| *s.sel.borrow_mut() = v.to_vec())
                    .build(cx)
            },
            (460.0, 360.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        h.pump_frames(2, 0.016);

        h.click_key("gsel-c-r1-name");
        h.pump_frames(2, 0.016);
        assert_eq!(sel.borrow().as_slice(), &[1]);
        let frame = h.runtime().elements().into_iter().find(|e| e.key.as_deref() == Some("gsel-frame")).unwrap();
        assert!(frame.focused && !frame.focus_visible, "click must focus without sticky ring");

        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::SHIFT));
        h.click_key("gsel-c-r4-name");
        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::NONE));
        h.pump_frames(2, 0.016);
        assert_eq!(sel.borrow().as_slice(), &[1, 3, 4], "disabled row 2 must be skipped");

        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::CTRL));
        h.click_key("gsel-c-r6-name");
        h.click_key("gsel-c-r3-name");
        h.runtime_mut().physical_input(PhysicalInput::Modifiers(Mods::NONE));
        h.pump_frames(2, 0.016);
        assert_eq!(sel.borrow().as_slice(), &[1, 4, 6]);

        h.press_key(Key::End);
        h.pump_frames(2, 0.016);
        assert_eq!(sel.borrow().as_slice(), &[7]);
    }

    #[test]
    fn nested_uictx_select_popup_inside_virtual_cell() {
        #[derive(Default)]
        struct State { picked: Rc<RefCell<String>> }
        let picked = Rc::new(RefCell::new(String::from("free")));
        let p_cb = Rc::clone(&picked);
        let mut h = RuneTestHarness::with_config(
            State { picked },
            move |s, cx| {
                let rows = GridRows::from(vec![
                    RowData { id: "r0".into(), name: "Zero".into(), amount: 1.0, tier: "free".into() },
                    RowData { id: "r1".into(), name: "One".into(), amount: 2.0, tier: s.picked.borrow().clone() },
                ]);
                let cols = vec![
                    GridColumn::text("name", "Name", |r: &RowData| r.name.clone()).width(120.0),
                    GridColumn::new("tier", "Tier").width(180.0).render(move |r: &RowData, i, cell_cx| {
                        let mut sel = Select::new(
                            format!("cell-sel-{i}"),
                            vec![SelectOption::new("free", "Free"), SelectOption::new("pro", "Pro")],
                        )
                        .value(Some(r.tier.as_str()))
                        .width(130.0);
                        if i == 1 {
                            sel = sel.on_change_values::<State>(|st, vals, _| {
                                if let Some(v) = vals.first() { *st.picked.borrow_mut() = v.clone(); }
                            });
                        }
                        sel.build(cell_cx)
                    }),
                ];
                VirtualDataGrid::new("gpop", cols, rows, |r| r.id.clone()).row_height(36.0).build(cx)
            },
            (460.0, 320.0),
            ThemeConfig::default(),
            AntLocale::en_us(),
        );
        h.pump_frames(2, 0.016);
        h.click_key("cell-sel-1/trigger");
        h.pump_frames(3, 0.016);

        let opt_pos = h.runtime().elements().into_iter()
            .find(|e| e.text.as_deref() == Some("Pro"))
            .map(|e| (e.rect[0] + e.rect[2] * 0.5, e.rect[1] + e.rect[3] * 0.5))
            .expect("Select popup option `Pro` should mount via grid overlay portal");
        h.click_at(opt_pos.0, opt_pos.1);
        h.pump_frames(3, 0.016);
        assert_eq!(p_cb.borrow().as_str(), "pro");
        h.assert_no_duplicate_keys();
    }
}

