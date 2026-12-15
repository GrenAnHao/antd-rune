//! `TableColumn` filter popups (`List` flat options, `Tree` hierarchical cascade options,
//! inline `filterSearch`, and custom `filterDropdown` builders routed via `&UiCtx`).

use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Cursor, El, Key, KeyHandler, ScrollSpec, StateAccess, Tx, TxHandler, col, el, icon, row,
    spacer, text,
};

use crate::context::UiCtx;
use crate::data_entry::{Checkbox, Radio};
use crate::general::Button;
use crate::icons;
use crate::primitives::{IconSource, PopupFrame};
use crate::store::WidgetStore;
use crate::types::{ComponentSize, Placement};

/// Filter presentation mode inside a column filter popup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableFilterMode {
    #[default]
    List,
    Tree,
}

/// One selectable filter option (or hierarchical parent node in `TableFilterMode::Tree`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableFilterOption {
    pub text: String,
    pub value: String,
    pub children: Vec<TableFilterOption>,
}

impl TableFilterOption {
    /// Creates a flat filter option.
    pub fn new(text: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            value: value.into(),
            children: Vec::new(),
        }
    }

    /// Attaches nested filter options for `TableFilterMode::Tree`.
    pub fn children(mut self, children: Vec<TableFilterOption>) -> Self {
        self.children = children;
        self
    }
}

pub(crate) type TableFilterHandler = Rc<dyn Fn(StateAccess<'_>, &str, &[String], &mut Tx)>;
pub(crate) type TableFilterDropdownFn = Rc<dyn Fn(&UiCtx, &TableFilterDropdownCtx) -> El>;

#[derive(Clone, Default, Debug)]
pub(crate) struct TableFilterUiState {
    pub(crate) open_col: Option<String>,
    pub(crate) draft_keys: HashMap<String, Vec<String>>,
    pub(crate) applied_keys: HashMap<String, Vec<String>>,
    pub(crate) tree_expanded: HashMap<String, Vec<String>>,
    pub(crate) search_queries: HashMap<String, String>,
}

/// Context passed into `TableColumn::filter_dropdown` for building custom filter panels.
#[derive(Clone)]
pub struct TableFilterDropdownCtx {
    pub column_key: String,
    pub selected_keys: Vec<String>,
    pub visible: bool,
    pub(crate) store: WidgetStore,
    pub(crate) scope: String,
    pub(crate) table_key: String,
    pub(crate) on_filter: Option<TableFilterHandler>,
}

impl TableFilterDropdownCtx {
    /// Updates draft filter keys inside `WidgetStore` without committing or closing yet.
    pub fn set_selected_keys(&self, keys: Vec<String>) {
        let ck = self.column_key.clone();
        self.store
            .update(&self.scope, &self.table_key, TableFilterUiState::default, |st| {
                st.draft_keys.insert(ck, keys);
            });
    }

    /// Commits the current `draft_keys`, optionally closes the popup, and fires `Table::on_filter`.
    fn commit_inner(&self, s: StateAccess<'_>, tx: &mut Tx, close_dropdown: bool) {
        let ck = self.column_key.clone();
        let mut committed = Vec::new();
        self.store
            .update(&self.scope, &self.table_key, TableFilterUiState::default, |st| {
                if close_dropdown {
                    st.open_col = None;
                }
                committed = st.draft_keys.get(&ck).cloned().unwrap_or_default();
                st.applied_keys.insert(ck.clone(), committed.clone());
            });
        if let Some(cb) = &self.on_filter {
            cb(s, &self.column_key, &committed, tx);
        }
    }

    /// Commits selected filter keys and closes the dropdown (`confirm()`).
    pub fn confirm(&self, s: StateAccess<'_>, tx: &mut Tx) {
        self.commit_inner(s, tx, true);
    }

    /// Commits selected filter keys while keeping the dropdown open (`confirm({ closeDropdown: false })`).
    pub fn confirm_keep_open(&self, s: StateAccess<'_>, tx: &mut Tx) {
        self.commit_inner(s, tx, false);
    }

    /// Clears selected filter keys in draft + applied state and notifies `on_filter`.
    pub fn clear_filters(&self, s: StateAccess<'_>, tx: &mut Tx) {
        let ck = self.column_key.clone();
        self.store
            .update(&self.scope, &self.table_key, TableFilterUiState::default, |st| {
                st.draft_keys.insert(ck.clone(), Vec::new());
                st.applied_keys.insert(ck, Vec::new());
            });
        if let Some(cb) = &self.on_filter {
            cb(s, &self.column_key, &[], tx);
        }
    }

    /// Closes the filter popup without changing applied filters.
    pub fn close(&self) {
        self.store
            .update(&self.scope, &self.table_key, TableFilterUiState::default, |st| {
                st.open_col = None;
            });
    }
}

/// Clears all filter selections for `table_key` inside `WidgetStore`.
pub fn reset_table_filters_in_store(store: &WidgetStore, scope: &str, table_key: &str) {
    store.update(scope, table_key, TableFilterUiState::default, |st| {
        st.open_col = None;
        st.draft_keys.clear();
        st.applied_keys.clear();
    });
}

fn collect_filter_leaf_values(opt: &TableFilterOption, out: &mut Vec<String>) {
    if opt.children.is_empty() {
        out.push(opt.value.clone());
    } else {
        for c in &opt.children {
            collect_filter_leaf_values(c, out);
        }
    }
}

fn compute_filter_check_state(opt: &TableFilterOption, selected: &[String]) -> (bool, bool) {
    if opt.children.is_empty() {
        return (selected.iter().any(|v| v == &opt.value), false);
    }
    let mut checked_cnt = 0usize;
    let mut any_ind = false;
    for child in &opt.children {
        let (c, ind) = compute_filter_check_state(child, selected);
        if c {
            checked_cnt += 1;
        }
        if ind {
            any_ind = true;
        }
    }
    let all = checked_cnt == opt.children.len();
    let some = (checked_cnt > 0 && !all) || any_ind;
    (all, some)
}

fn toggle_filter_tree_option(
    opt: &TableFilterOption,
    selected: &mut Vec<String>,
    multiple: bool,
) {
    if !multiple {
        if selected.as_slice() == [opt.value.as_str()] {
            selected.clear();
        } else {
            *selected = vec![opt.value.clone()];
        }
        return;
    }
    let (is_chk, _) = compute_filter_check_state(opt, selected);
    let mut leaves = Vec::new();
    collect_filter_leaf_values(opt, &mut leaves);
    if is_chk {
        selected.retain(|v| !leaves.iter().any(|l| l == v));
    } else {
        for l in leaves {
            if !selected.iter().any(|v| v == &l) {
                selected.push(l);
            }
        }
    }
}

fn option_matches_query(opt: &TableFilterOption, query_lower: &str) -> bool {
    if query_lower.is_empty() || opt.text.to_lowercase().contains(query_lower) {
        return true;
    }
    opt.children
        .iter()
        .any(|c| option_matches_query(c, query_lower))
}

#[allow(clippy::too_many_arguments)]
fn build_filter_option_rows(
    cx: &UiCtx,
    table_key: &str,
    col_key: &str,
    options: &[TableFilterOption],
    depth: usize,
    mode: TableFilterMode,
    multiple: bool,
    query_lower: &str,
    draft_vals: &[String],
    expanded_vals: &[String],
    out: &mut Vec<El>,
) {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    for opt in options {
        if !option_matches_query(opt, query_lower) {
            continue;
        }
        let has_children = mode == TableFilterMode::Tree && !opt.children.is_empty();
        let is_expanded = expanded_vals.iter().any(|v| v == &opt.value);
        let (is_chk, is_ind) = if mode == TableFilterMode::Tree {
            compute_filter_check_state(opt, draft_vals)
        } else {
            (draft_vals.iter().any(|v| v == &opt.value), false)
        };

        let mut opt_row = row()
            .w_full()
            .min_h(28.0)
            .px(8.0)
            .pl(8.0 + depth as f32 * 16.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .cursor(Cursor::Pointer)
            .hover_fill(theme.color_fill_tertiary);

        if has_children {
            let st_exp = store.clone();
            let sc_exp = scope.to_owned();
            let tk_exp = table_key.to_owned();
            let ck_exp = col_key.to_owned();
            let val_exp = opt.value.clone();
            let exp_btn = el()
                .key(format!("{table_key}/filter-exp-{col_key}-{}", opt.value))
                .size(16.0, 16.0)
                .center()
                .radius(theme.border_radius_sm)
                .cursor(Cursor::Pointer)
                .hover_fill(theme.color_fill_tertiary)
                .child(
                    icon(
                        if is_expanded {
                            &icons::CARET_DOWN
                        } else {
                            &icons::CARET_RIGHT
                        },
                        10.0,
                    )
                    .color(theme.color_text_secondary),
                )
                .on_press(TxHandler::from_erased(move |_, _| {
                    st_exp.update(&sc_exp, &tk_exp, TableFilterUiState::default, |state| {
                        let list = state.tree_expanded.entry(ck_exp.clone()).or_default();
                        if let Some(p) = list.iter().position(|v| v == &val_exp) {
                            list.remove(p);
                        } else {
                            list.push(val_exp.clone());
                        }
                    });
                }));
            opt_row = opt_row.child(exp_btn);
        } else if mode == TableFilterMode::Tree {
            opt_row = opt_row.child(el().w(16.0).h(16.0));
        }

        let opt_clone = opt.clone();
        let st_opt = store.clone();
        let sc_opt = scope.to_owned();
        let tk_opt = table_key.to_owned();
        let ck_opt = col_key.to_owned();
        let opt_key = format!("{table_key}/filter-opt-{col_key}-{}", opt.value);

        if multiple {
            let mut cb = Checkbox::new(format!("{opt_key}/cb"), is_chk)
                .indeterminate(is_ind)
                .label(opt.text.clone());
            cb = cb.on_press_handler(TxHandler::from_erased(move |_, _| {
                st_opt.update(&sc_opt, &tk_opt, TableFilterUiState::default, |state| {
                    let entry = state.draft_keys.entry(ck_opt.clone()).or_default();
                    toggle_filter_tree_option(&opt_clone, entry, true);
                });
            }));
            opt_row = opt_row
                .key(opt_key)
                .child(cb.build(cx))
                .on_press(TxHandler::from_erased({
                    let st_r = store.clone();
                    let sc_r = scope.to_owned();
                    let tk_r = table_key.to_owned();
                    let ck_r = col_key.to_owned();
                    let oc = opt.clone();
                    move |_, _| {
                        st_r.update(&sc_r, &tk_r, TableFilterUiState::default, |state| {
                            let entry = state.draft_keys.entry(ck_r.clone()).or_default();
                            toggle_filter_tree_option(&oc, entry, true);
                        });
                    }
                }));
        } else {
            let oc_rd = opt.clone();
            let st_rd = store.clone();
            let sc_rd = scope.to_owned();
            let tk_rd = table_key.to_owned();
            let ck_rd = col_key.to_owned();
            let rd = Radio::new(format!("{opt_key}/rd"), opt.text.clone(), is_chk)
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    st_rd.update(&sc_rd, &tk_rd, TableFilterUiState::default, |state| {
                        let entry = state.draft_keys.entry(ck_rd.clone()).or_default();
                        toggle_filter_tree_option(&oc_rd, entry, false);
                    });
                }))
                .build(cx);
            let st_r = store.clone();
            let sc_r = scope.to_owned();
            let tk_r = table_key.to_owned();
            let ck_r = col_key.to_owned();
            let oc_r = opt.clone();
            opt_row = opt_row
                .key(opt_key)
                .child(rd)
                .on_press(TxHandler::from_erased(move |_, _| {
                    st_r.update(&sc_r, &tk_r, TableFilterUiState::default, |state| {
                        let entry = state.draft_keys.entry(ck_r.clone()).or_default();
                        toggle_filter_tree_option(&oc_r, entry, false);
                    });
                }));
        }

        out.push(opt_row);

        if has_children && is_expanded {
            build_filter_option_rows(
                cx,
                table_key,
                col_key,
                &opt.children,
                depth + 1,
                mode,
                multiple,
                query_lower,
                draft_vals,
                expanded_vals,
                out,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_filter_trigger_and_popup(
    cx: &UiCtx,
    table_key: &str,
    col_key: &str,
    options: &[TableFilterOption],
    multiple: bool,
    filter_mode: TableFilterMode,
    filter_search: bool,
    custom_dropdown: Option<&TableFilterDropdownFn>,
    filter_icon: Option<&IconSource>,
    active_values: &[String],
    on_filter: Option<&TableFilterHandler>,
    ui_state: &TableFilterUiState,
) -> El {
    let theme = cx.theme();
    let table_loc = &cx.locale().table;
    let is_active = !active_values.is_empty();
    let is_open = ui_state.open_col.as_deref() == Some(col_key);
    let trig_key = format!("{table_key}/filter-trig-{col_key}");

    let fg = if is_active || is_open {
        theme.primary.base
    } else {
        theme.color_text_tertiary
    };
    let ic_el = match filter_icon {
        Some(src) => src.render(cx, 12.0, fg),
        None => icon(&icons::FILTER, 12.0).color(fg),
    };

    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let tk_trig = table_key.to_owned();
    let ck_trig = col_key.to_owned();
    let active_seed = active_values.to_vec();
    let st_trig = store.clone();
    let sc_trig = scope.clone();

    let trig = el()
        .key(trig_key.clone())
        .size(22.0, 22.0)
        .center()
        .radius(theme.border_radius_sm)
        .role("button")
        .label(table_loc.filter_title.clone())
        .expanded(is_open)
        .focusable(true)
        .keyboard_focus_only()
        .cursor(Cursor::Pointer)
        .hover_fill(theme.color_fill_secondary)
        .on_press(TxHandler::from_erased(move |_, tx| {
            let mut now_open = false;
            st_trig.update(&sc_trig, &tk_trig, TableFilterUiState::default, |state| {
                if state.open_col.as_deref() == Some(ck_trig.as_str()) {
                    state.open_col = None;
                } else {
                    state.open_col = Some(ck_trig.clone());
                    state.draft_keys.insert(ck_trig.clone(), active_seed.clone());
                    now_open = true;
                }
            });
            if now_open {
                tx.focus(format!("{tk_trig}/filter-popup-{ck_trig}"), true);
            }
        }))
        .child(ic_el);

    if is_open {
        let draft_vals = ui_state
            .draft_keys
            .get(col_key)
            .cloned()
            .unwrap_or_else(|| active_values.to_vec());
        let expanded_vals = ui_state
            .tree_expanded
            .get(col_key)
            .cloned()
            .unwrap_or_default();

        let st_close = store.clone();
        let sc_close = scope.clone();
        let tk_close = table_key.to_owned();
        let close_fn: Rc<dyn Fn(StateAccess<'_>, &mut Tx)> = Rc::new(move |_, _| {
            st_close.update(&sc_close, &tk_close, TableFilterUiState::default, |state| {
                state.open_col = None;
            });
        });

        let panel_content = if let Some(custom) = custom_dropdown {
            let ctx = TableFilterDropdownCtx {
                column_key: col_key.to_owned(),
                selected_keys: draft_vals.clone(),
                visible: is_open,
                store: store.clone(),
                scope: scope.clone(),
                table_key: table_key.to_owned(),
                on_filter: on_filter.cloned(),
            };
            custom(cx, &ctx)
        } else {
            let mut inner_col = col().w_full().gap(4.0);
            let raw_q = ui_state
                .search_queries
                .get(col_key)
                .cloned()
                .unwrap_or_default();
            let query_lower = raw_q.trim().to_lowercase();
            if filter_search {
                let search_key = format!("{table_key}/filter-search-{col_key}");
                let placeholder = cx.locale().transfer.search_placeholder.clone();
                let st_qs = store.clone();
                let sc_qs = scope.clone();
                let tk_qs = table_key.to_owned();
                let ck_qs = col_key.to_owned();
                let sk_focus = search_key.clone();
                let mut search_box = row()
                    .key(search_key.clone())
                    .w_full()
                    .h(26.0)
                    .px(8.0)
                    .gap(6.0)
                    .center_y()
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border)
                    .focusable(true)
                    .keyboard_focus_only()
                    .cursor(Cursor::Text)
                    .child(icon(&icons::SEARCH, 12.0).color(theme.color_text_tertiary))
                    .child(
                        text(if raw_q.is_empty() {
                            placeholder
                        } else {
                            raw_q.clone()
                        })
                        .font(theme.font_sm())
                        .color(if raw_q.is_empty() {
                            theme.color_text_placeholder
                        } else {
                            theme.color_text
                        })
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                    )
                    .on_press(TxHandler::from_erased(move |_, tx| {
                        tx.focus(&sk_focus, true);
                    }))
                    .on_key_handler(KeyHandler::from_erased(move |_, ev, _| match &ev.key {
                        Key::Text(txt) => {
                            st_qs.update(&sc_qs, &tk_qs, TableFilterUiState::default, |st| {
                                st.search_queries
                                    .entry(ck_qs.clone())
                                    .or_default()
                                    .push_str(txt);
                            });
                            true
                        }
                        Key::Backspace => {
                            st_qs.update(&sc_qs, &tk_qs, TableFilterUiState::default, |st| {
                                if let Some(q) = st.search_queries.get_mut(&ck_qs) {
                                    q.pop();
                                }
                            });
                            true
                        }
                        _ => false,
                    }));
                if !raw_q.is_empty() {
                    let st_clr = store.clone();
                    let sc_clr = scope.clone();
                    let tk_clr = table_key.to_owned();
                    let ck_clr = col_key.to_owned();
                    search_box = search_box.child(
                        el().size(14.0, 14.0)
                            .center()
                            .cursor(Cursor::Pointer)
                            .child(icon(&icons::CLOSE_CIRCLE, 12.0).color(theme.color_text_quaternary))
                            .on_press(TxHandler::from_erased(move |_, _| {
                                st_clr.update(&sc_clr, &tk_clr, TableFilterUiState::default, |st| {
                                    st.search_queries.remove(&ck_clr);
                                });
                            })),
                    );
                }
                inner_col = inner_col.child(el().w_full().px(4.0).pt(4.0).child(search_box));
            }

            let mut list_rows = Vec::new();
            build_filter_option_rows(
                cx,
                table_key,
                col_key,
                options,
                0,
                filter_mode,
                multiple,
                &query_lower,
                &draft_vals,
                &expanded_vals,
                &mut list_rows,
            );

            let opt_list = if list_rows.is_empty() {
                col().w_full().py(10.0).center().child(
                    text(table_loc.filter_empty_text.clone())
                        .font(theme.font_sm())
                        .color(theme.color_text_disabled),
                )
            } else {
                col()
                    .w_full()
                    .max_h(220.0)
                    .gap(2.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .children(list_rows)
            };
            inner_col = inner_col.child(opt_list);

            let st_rst = store.clone();
            let sc_rst = scope.clone();
            let tk_rst = table_key.to_owned();
            let ck_rst = col_key.to_owned();
            let reset_btn = Button::new(table_loc.filter_reset.clone())
                .key(format!("{table_key}/filter-reset-{col_key}"))
                .link_btn()
                .size(ComponentSize::Small)
                .disabled(draft_vals.is_empty())
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    st_rst.update(&sc_rst, &tk_rst, TableFilterUiState::default, |state| {
                        state.draft_keys.insert(ck_rst.clone(), Vec::new());
                    });
                }))
                .build(cx);

            let st_ok = store;
            let sc_ok = scope;
            let tk_ok = table_key.to_owned();
            let ck_ok = col_key.to_owned();
            let user_on_filter = on_filter.cloned();
            let ok_btn = Button::new(table_loc.filter_confirm.clone())
                .key(format!("{table_key}/filter-confirm-{col_key}"))
                .primary()
                .size(ComponentSize::Small)
                .on_press_handler(TxHandler::from_erased(move |s, tx| {
                    let mut committed = Vec::new();
                    st_ok.update(&sc_ok, &tk_ok, TableFilterUiState::default, |state| {
                        state.open_col = None;
                        committed = state.draft_keys.get(&ck_ok).cloned().unwrap_or_default();
                        state.applied_keys.insert(ck_ok.clone(), committed.clone());
                    });
                    if let Some(cb) = &user_on_filter {
                        cb(s, &ck_ok, &committed, tx);
                    }
                }))
                .build(cx);

            let footer = row()
                .w_full()
                .px(8.0)
                .py(6.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
                .child(reset_btn)
                .child(spacer())
                .child(ok_btn);

            inner_col.child(footer)
        };

        let popup = PopupFrame::new(format!("{table_key}/filter-popup-{col_key}"), trig_key)
            .placement(Placement::BottomRight)
            .min_width(160.0)
            .max_width(300.0)
            .padding(4.0)
            .focus_return(format!("{table_key}/filter-trig-{col_key}"))
            .on_close(TxHandler::from_erased(move |s, tx| close_fn(s, tx)))
            .child(panel_content)
            .build(cx);

        cx.push_popup(popup);
    }

    trig
}
