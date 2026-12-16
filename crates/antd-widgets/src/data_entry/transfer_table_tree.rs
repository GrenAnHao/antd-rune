//! Composite Ant Design `Transfer` variants: [`TableTransfer<S>`] (`Table<TransferItem>`
//! panes) and [`TreeTransfer<S>`] (checkable `Tree` source pane) (`Data Entry`).

use std::rc::Rc;

use rune::{Color, El, ScrollSpec, Tx, TxHandler, col, el, row, text};

use super::choice::Checkbox;
use super::transfer_modes::{
    ShuttleBtnCfg, TransferSearchState, build_panel_search_bar, build_shuttle_ops,
};
use super::transfer_upload::{TransferItem, TransferState};
use crate::context::UiCtx;
use crate::data_display::table::{Table, TableColumn};
use crate::data_display::tree::{Tree, TreeNode};
use crate::primitives::PartModifiers;
use crate::types::{ComponentSize, ValidateStatus};

/// Ant Design `TableTransfer` embedding interactive [`Table<TransferItem>`] widgets inside
/// both source and target transfer panes with bidirectional shuttle controls.
pub struct TableTransfer<S: 'static> {
    key: String,
    items: Vec<TransferItem>,
    left_columns: Vec<TableColumn<TransferItem>>,
    right_columns: Vec<TableColumn<TransferItem>>,
    titles: Option<(String, String)>,
    operations: Option<(String, String)>,
    list_width: Option<f32>,
    disabled: bool,
    one_way: bool,
    show_search: bool,
    status: Option<ValidateStatus>,
    on_change: Option<Rc<dyn Fn(&mut S, &TransferState, &mut Tx)>>,
}

impl<S: 'static> TableTransfer<S> {
    pub fn new(
        key: impl Into<String>,
        items: Vec<TransferItem>,
        left_columns: Vec<TableColumn<TransferItem>>,
        right_columns: Vec<TableColumn<TransferItem>>,
    ) -> Self {
        Self {
            key: key.into(),
            items,
            left_columns,
            right_columns,
            titles: None,
            operations: None,
            list_width: None,
            disabled: false,
            one_way: false,
            show_search: false,
            status: None,
            on_change: None,
        }
    }

    pub fn titles(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.titles = Some((left.into(), right.into()));
        self
    }

    pub fn operations(mut self, to_right: impl Into<String>, to_left: impl Into<String>) -> Self {
        self.operations = Some((to_right.into(), to_left.into()));
        self
    }

    pub fn list_width(mut self, width: f32) -> Self {
        self.list_width = Some(width.max(220.0));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn one_way(mut self, one_way: bool) -> Self {
        self.one_way = one_way;
        self
    }

    pub fn show_search(mut self, show: bool) -> Self {
        self.show_search = show;
        self
    }

    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, &TransferState, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, state: &TransferState, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let all_disabled = self.disabled || cx.field_disabled();
        let eff_status = self.status.or(cx.field_status());
        let border_c = match eff_status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_border,
        };

        let controlled = self.on_change.is_some();
        let cur_state = if controlled {
            state.clone()
        } else {
            store
                .get::<TransferState>(scope, &self.key)
                .unwrap_or_else(|| state.clone())
        };

        let (left_q, right_q) = if self.show_search {
            let TransferSearchState(l, r) = store
                .get::<TransferSearchState>(scope, &self.key)
                .unwrap_or_default();
            (l, r)
        } else {
            (String::new(), String::new())
        };
        let lq = left_q.trim().to_ascii_lowercase();
        let rq = right_q.trim().to_ascii_lowercase();

        let left_rows: Vec<TransferItem> = self
            .items
            .iter()
            .filter(|i| !cur_state.target_keys.contains(&i.key))
            .filter(|i| {
                lq.is_empty()
                    || i.title.to_ascii_lowercase().contains(&lq)
                    || i.tag
                        .as_deref()
                        .is_some_and(|t| t.to_ascii_lowercase().contains(&lq))
            })
            .cloned()
            .collect();
        let right_rows: Vec<TransferItem> = self
            .items
            .iter()
            .filter(|i| cur_state.target_keys.contains(&i.key))
            .filter(|i| {
                rq.is_empty()
                    || i.title.to_ascii_lowercase().contains(&rq)
                    || i.tag
                        .as_deref()
                        .is_some_and(|t| t.to_ascii_lowercase().contains(&rq))
            })
            .cloned()
            .collect();

        let left_keys: Vec<String> = left_rows
            .iter()
            .filter(|i| !i.disabled)
            .map(|i| i.key.clone())
            .collect();
        let right_keys: Vec<String> = right_rows
            .iter()
            .filter(|i| !i.disabled)
            .map(|i| i.key.clone())
            .collect();

        let (l_title, r_title) = self.titles.unwrap_or_else(|| {
            (
                locale.transfer.titles[0].clone(),
                locale.transfer.titles[1].clone(),
            )
        });
        let parts = PartModifiers::new();

        let build_pane = |side_name: &str,
                          title: &str,
                          is_right: bool,
                          rows: Vec<TransferItem>,
                          cols: Vec<TableColumn<TransferItem>>,
                          checked: Vec<String>,
                          all_keys: Vec<String>,
                          query: &str| {
            let row_count = rows.len();
            let mut tbl = Table::new(
                format!("{}/{side_name}-table", self.key),
                cols,
                &rows,
                |r| r.key.clone(),
            )
            .size(ComponentSize::Small);
            let checked_ref = checked;
            let (st_t, sc_t, k_t) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_t = cur_state.clone();
            let cb_t = self.on_change.clone();
            tbl = tbl.on_toggle_row::<S>(move |s, rk, tx| {
                if all_disabled {
                    return;
                }
                let mut next = base_t.clone();
                if let Some(cb) = &cb_t {
                    if is_right {
                        next.toggle_right(rk);
                    } else {
                        next.toggle_left(rk);
                    }
                    cb(s, &next, tx);
                } else {
                    let _ = st_t.update::<TransferState>(&sc_t, &k_t, || next.clone(), |st| {
                        if is_right {
                            st.toggle_right(rk);
                        } else {
                            st.toggle_left(rk);
                        }
                    });
                }
                tx.instant();
            });

            let (st_a, sc_a, k_a) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_a = cur_state.clone();
            let cb_a = self.on_change.clone();
            let keys_a = all_keys;
            tbl = tbl.on_toggle_all::<S>(move |s, tx| {
                if all_disabled {
                    return;
                }
                let mut next = base_a.clone();
                if let Some(cb) = &cb_a {
                    if is_right {
                        next.toggle_all_right(&keys_a);
                    } else {
                        next.toggle_all_left(&keys_a);
                    }
                    cb(s, &next, tx);
                } else {
                    let _ = st_a.update::<TransferState>(&sc_a, &k_a, || next.clone(), |st| {
                        if is_right {
                            st.toggle_all_right(&keys_a);
                        } else {
                            st.toggle_all_left(&keys_a);
                        }
                    });
                }
                tx.instant();
            });

            let mut hdr = row()
                .w_full()
                .h(40.0)
                .px(12.0)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
                .border_layout()
                .child(
                    text(if checked_ref.is_empty() {
                        locale.transfer.format_total_count(row_count)
                    } else {
                        locale.transfer.format_count(checked_ref.len(), row_count)
                    })
                    .font(theme.font_base())
                    .color(theme.color_text),
                );
            if !title.is_empty() {
                hdr = hdr.child(
                    text(title.to_owned())
                        .font(theme.font_base())
                        .color(theme.color_text),
                );
            }

            let mut pane = col()
                .key(format!("{}/{side_name}", self.key))
                .min_h(200.0)
                .radius(theme.border_radius_lg)
                .fill(if all_disabled {
                    theme.color_bg_container_disabled
                } else {
                    theme.color_bg_container
                })
                .border(1.0, border_c)
                .border_layout()
                .clip_soft(0.0)
                .child(hdr);
            pane = if let Some(w) = self.list_width {
                pane.w(w)
            } else {
                pane.grow(1.0).min_w(0.0)
            };
            if self.show_search {
                pane = pane.child(build_panel_search_bar(
                    cx,
                    &self.key,
                    side_name,
                    title,
                    is_right,
                    query,
                    all_disabled,
                    &parts,
                ));
            }
            let tbl_el = tbl.row_selection(&checked_ref).build(cx);
            pane.child(el().w_full().child(tbl_el))
        };

        let left_pane = build_pane(
            "left",
            &l_title,
            false,
            left_rows,
            self.left_columns,
            cur_state.left_checked.clone(),
            left_keys,
            &left_q,
        );
        let right_pane = build_pane(
            "right",
            &r_title,
            true,
            right_rows,
            self.right_columns,
            cur_state.right_checked.clone(),
            right_keys,
            &right_q,
        );

        let can_right = !all_disabled && !cur_state.left_checked.is_empty();
        let can_left = !all_disabled && !cur_state.right_checked.is_empty();

        let on_r = {
            let (st_m, sc_m, k_m) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_m = cur_state.clone();
            let cb_m = self.on_change.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let mut next = base_m.clone();
                if let Some(cb) = &cb_m {
                    next.move_to_right();
                    cb(s, &next, tx);
                } else {
                    let _ = st_m.update::<TransferState>(&sc_m, &k_m, || next.clone(), |st| {
                        st.move_to_right();
                    });
                }
                tx.instant();
            })
        };
        let on_l = {
            let (st_m, sc_m, k_m) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_m = cur_state;
            let cb_m = self.on_change;
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let mut next = base_m.clone();
                if let Some(cb) = &cb_m {
                    next.move_to_left();
                    cb(s, &next, tx);
                } else {
                    let _ = st_m.update::<TransferState>(&sc_m, &k_m, || next.clone(), |st| {
                        st.move_to_left();
                    });
                }
                tx.instant();
            })
        };

        let ops = build_shuttle_ops(
            cx,
            ShuttleBtnCfg {
                base_key: &self.key,
                can_right,
                can_left,
                one_way: self.one_way,
                operations: self.operations.as_ref(),
                right_icon: None,
                left_icon: None,
                right_loading: false,
                left_loading: false,
            },
            Some(on_r),
            Some(on_l),
            &parts,
        );

        row()
            .key(self.key)
            .w_full()
            .gap(8.0)
            .items_stretch()
            .child(left_pane)
            .child(col().justify_center().child(ops))
            .child(right_pane)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// TreeTransfer<S> (`transfer/demo/tree-transfer.tsx`)
// ─────────────────────────────────────────────────────────────────────────────

fn flatten_tree_items(nodes: &[TreeNode], out: &mut Vec<TransferItem>, expanded: &mut Vec<String>) {
    for n in nodes {
        out.push(TransferItem::new(n.key.clone(), n.title.clone()).disabled(n.disabled));
        if !n.children.is_empty() {
            expanded.push(n.key.clone());
            flatten_tree_items(&n.children, out, expanded);
        }
    }
}

fn mark_target_disabled(nodes: &[TreeNode], targets: &[String]) -> Vec<TreeNode> {
    nodes
        .iter()
        .map(|n| {
            let mut copy = n.clone();
            copy.disabled = n.disabled || targets.contains(&n.key);
            copy.children = mark_target_disabled(&n.children, targets);
            copy
        })
        .collect()
}

/// Ant Design `TreeTransfer` rendering a checkable [`Tree`] in the left source panel and
/// transferred items in the right target panel (`transfer/demo/tree-transfer.tsx`).
pub struct TreeTransfer<S: 'static> {
    key: String,
    nodes: Vec<TreeNode>,
    titles: Option<(String, String)>,
    list_size: (f32, f32),
    disabled: bool,
    status: Option<ValidateStatus>,
    on_change: Option<Rc<dyn Fn(&mut S, &TransferState, &mut Tx)>>,
}

impl<S: 'static> TreeTransfer<S> {
    pub fn new(key: impl Into<String>, nodes: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            nodes,
            titles: None,
            list_size: (300.0, 260.0),
            disabled: false,
            status: None,
            on_change: None,
        }
    }

    pub fn titles(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.titles = Some((left.into(), right.into()));
        self
    }

    pub fn list_size(mut self, w: f32, h: f32) -> Self {
        self.list_size = (w.max(180.0), h.max(160.0));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, &TransferState, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, state: &TransferState, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let all_disabled = self.disabled || cx.field_disabled();
        let eff_status = self.status.or(cx.field_status());
        let border_c = match eff_status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_border,
        };

        let controlled = self.on_change.is_some();
        let cur_state = if controlled {
            state.clone()
        } else {
            store
                .get::<TransferState>(scope, &self.key)
                .unwrap_or_else(|| state.clone())
        };

        let mut flat = Vec::new();
        let mut expanded = Vec::new();
        flatten_tree_items(&self.nodes, &mut flat, &mut expanded);
        let right_items: Vec<&TransferItem> = flat
            .iter()
            .filter(|i| cur_state.target_keys.contains(&i.key))
            .collect();

        let mut tree_checked = cur_state.left_checked.clone();
        for tk in &cur_state.target_keys {
            if !tree_checked.contains(tk) {
                tree_checked.push(tk.clone());
            }
        }
        let tree_nodes = mark_target_disabled(&self.nodes, &cur_state.target_keys);

        let (st_ck, sc_ck, k_ck) = (store.clone(), scope.to_owned(), self.key.clone());
        let base_ck = cur_state.clone();
        let cb_ck = self.on_change.clone();
        let left_tree = Tree::new(format!("{}/left-tree", self.key), tree_nodes)
            .checkable(true)
            .block_node(true)
            .expanded(expanded)
            .checked(tree_checked)
            .on_check_tx::<S>(move |s, nk, _, tx| {
                if all_disabled {
                    return;
                }
                let mut next = base_ck.clone();
                if next.target_keys.iter().any(|t| t == nk) {
                    return;
                }
                if let Some(cb) = &cb_ck {
                    next.toggle_left(nk);
                    cb(s, &next, tx);
                } else {
                    let _ = st_ck.update::<TransferState>(&sc_ck, &k_ck, || next.clone(), |st| {
                        st.toggle_left(nk);
                    });
                }
                tx.instant();
            })
            .build(cx);

        let (l_title, r_title) = self.titles.unwrap_or_else(|| {
            (
                locale.transfer.titles[0].clone(),
                locale.transfer.titles[1].clone(),
            )
        });
        let (pw, ph) = self.list_size;

        let left_count = if cur_state.left_checked.is_empty() {
            locale.transfer.format_total_count(flat.len())
        } else {
            locale
                .transfer
                .format_count(cur_state.left_checked.len(), flat.len())
        };
        let mut left_hdr = row()
            .w_full()
            .h(40.0)
            .px(12.0)
            .center_y()
            .justify_between()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
            .border_layout()
            .child(text(left_count).font(theme.font_base()).color(theme.color_text));
        if !l_title.is_empty() {
            left_hdr = left_hdr.child(text(l_title).font(theme.font_base()).color(theme.color_text));
        }

        let left_panel = col()
            .key(format!("{}/left", self.key))
            .w(pw)
            .min_h(ph)
            .radius(theme.border_radius_lg)
            .fill(if all_disabled {
                theme.color_bg_container_disabled
            } else {
                theme.color_bg_container
            })
            .border(1.0, border_c)
            .border_layout()
            .child(left_hdr)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .padding(8.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(left_tree),
            );

        let mut right_body = col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .py(4.0)
            .gap(1.0)
            .scroll(ScrollSpec { stick_bottom: false });
        if right_items.is_empty() {
            right_body = right_body.child(
                col().w_full()
                    .grow(1.0)
                    .py(24.0)
                    .center()
                    .gap(4.0)
                    .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                    .child(
                        text(locale.select.not_found.clone())
                            .font(theme.font_sm())
                            .color(theme.color_text_disabled),
                    ),
            );
        } else {
            for item in &right_items {
                let is_chk = cur_state.right_checked.contains(&item.key);
                let ik = item.key.clone();
                let (st_r, sc_r, k_r) = (store.clone(), scope.to_owned(), self.key.clone());
                let base_r = cur_state.clone();
                let cb_r = self.on_change.clone();
                let cb = Checkbox::new(format!("{}/right-chk-{}", self.key, item.key), is_chk)
                    .label(item.title.clone())
                    .disabled(all_disabled || item.disabled)
                    .on_change_tx::<S>(move |s, tx| {
                        let mut next = base_r.clone();
                        if let Some(cb_fn) = &cb_r {
                            next.toggle_right(&ik);
                            cb_fn(s, &next, tx);
                        } else {
                            let _ = st_r.update::<TransferState>(&sc_r, &k_r, || next.clone(), |st| {
                                st.toggle_right(&ik);
                            });
                        }
                        tx.instant();
                    });
                right_body = right_body.child(
                    row()
                        .key(format!("{}/right-row-{}", self.key, item.key))
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .center_y()
                        .fill(if is_chk {
                            theme.primary.bg
                        } else {
                            Color::TRANSPARENT
                        })
                        .child(cb.build(cx)),
                );
            }
        }

        let right_count = if cur_state.right_checked.is_empty() {
            locale.transfer.format_total_count(right_items.len())
        } else {
            locale
                .transfer
                .format_count(cur_state.right_checked.len(), right_items.len())
        };
        let mut right_hdr = row()
            .w_full()
            .h(40.0)
            .px(12.0)
            .center_y()
            .justify_between()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
            .border_layout()
            .child(text(right_count).font(theme.font_base()).color(theme.color_text));
        if !r_title.is_empty() {
            right_hdr = right_hdr.child(text(r_title).font(theme.font_base()).color(theme.color_text));
        }

        let right_panel = col()
            .key(format!("{}/right", self.key))
            .w(pw)
            .h(ph)
            .radius(theme.border_radius_lg)
            .fill(if all_disabled {
                theme.color_bg_container_disabled
            } else {
                theme.color_bg_container
            })
            .border(1.0, border_c)
            .border_layout()
            .child(right_hdr)
            .child(right_body);

        let can_right = !all_disabled && !cur_state.left_checked.is_empty();
        let can_left = !all_disabled && !cur_state.right_checked.is_empty();
        let parts = PartModifiers::new();

        let on_r = {
            let (st_m, sc_m, k_m) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_m = cur_state.clone();
            let cb_m = self.on_change.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let mut next = base_m.clone();
                if let Some(cb) = &cb_m {
                    next.move_to_right();
                    cb(s, &next, tx);
                } else {
                    let _ = st_m.update::<TransferState>(&sc_m, &k_m, || next.clone(), |st| {
                        st.move_to_right();
                    });
                }
                tx.instant();
            })
        };
        let on_l = {
            let (st_m, sc_m, k_m) = (store.clone(), scope.to_owned(), self.key.clone());
            let base_m = cur_state;
            let cb_m = self.on_change;
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                let mut next = base_m.clone();
                if let Some(cb) = &cb_m {
                    next.move_to_left();
                    cb(s, &next, tx);
                } else {
                    let _ = st_m.update::<TransferState>(&sc_m, &k_m, || next.clone(), |st| {
                        st.move_to_left();
                    });
                }
                tx.instant();
            })
        };

        let ops = build_shuttle_ops(
            cx,
            ShuttleBtnCfg {
                base_key: &self.key,
                can_right,
                can_left,
                one_way: false,
                operations: None,
                right_icon: None,
                left_icon: None,
                right_loading: false,
                left_loading: false,
            },
            Some(on_r),
            Some(on_l),
            &parts,
        );

        row()
            .key(self.key)
            .w_fit()
            .flex_wrap()
            .gap(8.0)
            .center_y()
            .child(left_panel)
            .child(ops)
            .child(right_panel)
    }
}
