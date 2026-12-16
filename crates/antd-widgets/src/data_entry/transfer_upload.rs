//! Ant Design `Transfer` (dual-column shuttle with `FieldScope` cascade, tri-state select-all +
//! selection dropdown menu, live `show_search`, `one_way`, `pagination` & `virtual_scroll`, custom
//! item/footer `Slot`s, custom action icons/loading, `TransferPart`, `TableTransfer`, `TreeTransfer`)
//! and `Upload` (`Data Entry`).

#[path = "upload.rs"]
pub mod upload;

pub use super::transfer_modes::TransferPart;
#[cfg(feature = "data-display")]
pub use super::transfer_table_tree::{TableTransfer, TreeTransfer};
pub use upload::{
    Upload, UploadFile, UploadFilePart, UploadListType, UploadPart, UploadProgressConfig,
    UploadShowListConfig, UploadStatus,
};

use std::rc::Rc;

use rune::{El, Tx, TxHandler, row};

use super::transfer_modes::{
    ShuttleBtnCfg, TransferMenuState, TransferPageState, TransferSearchState, build_shuttle_ops,
};
use super::transfer_panel::{TransferPanelParams, render_transfer_panel};
use crate::context::UiCtx;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::AntTheme;
use crate::types::ValidateStatus;

/// One item in a `Transfer` shuttle control.
#[derive(Clone)]
pub struct TransferItem {
    pub key: String,
    pub title: String,
    pub disabled: bool,
    pub description: Option<String>,
    pub tag: Option<String>,
    pub slot: Option<Slot>,
}

impl std::fmt::Debug for TransferItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransferItem")
            .field("key", &self.key)
            .field("title", &self.title)
            .field("disabled", &self.disabled)
            .field("description", &self.description)
            .field("tag", &self.tag)
            .finish()
    }
}

impl TransferItem {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            disabled: false,
            description: None,
            tag: None,
            slot: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn slot(mut self, slot: impl Into<Slot>) -> Self {
        self.slot = Some(slot.into());
        self
    }
}

/// Owned state for `Transfer` shuttle component.
#[derive(Clone, Debug, Default)]
pub struct TransferState {
    pub target_keys: Vec<String>,
    pub left_checked: Vec<String>,
    pub right_checked: Vec<String>,
}

impl TransferState {
    pub fn toggle_left(&mut self, key: &str) {
        if let Some(pos) = self.left_checked.iter().position(|k| k == key) {
            self.left_checked.remove(pos);
        } else {
            self.left_checked.push(key.to_owned());
        }
    }

    pub fn toggle_right(&mut self, key: &str) {
        if let Some(pos) = self.right_checked.iter().position(|k| k == key) {
            self.right_checked.remove(pos);
        } else {
            self.right_checked.push(key.to_owned());
        }
    }

    /// Tri-state select-all toggle for the left (source) panel.
    pub fn toggle_all_left<K: AsRef<str>>(&mut self, all_left_keys: &[K]) {
        if all_left_keys.is_empty() {
            return;
        }
        let all_selected = all_left_keys
            .iter()
            .all(|k| self.left_checked.iter().any(|c| c == k.as_ref()));
        if all_selected {
            self.left_checked
                .retain(|c| !all_left_keys.iter().any(|k| k.as_ref() == c));
        } else {
            for k in all_left_keys {
                let ks = k.as_ref();
                if !self.left_checked.iter().any(|c| c == ks) {
                    self.left_checked.push(ks.to_owned());
                }
            }
        }
    }

    /// Tri-state select-all toggle for the right (target) panel.
    pub fn toggle_all_right<K: AsRef<str>>(&mut self, all_right_keys: &[K]) {
        if all_right_keys.is_empty() {
            return;
        }
        let all_selected = all_right_keys
            .iter()
            .all(|k| self.right_checked.iter().any(|c| c == k.as_ref()));
        if all_selected {
            self.right_checked
                .retain(|c| !all_right_keys.iter().any(|k| k.as_ref() == c));
        } else {
            for k in all_right_keys {
                let ks = k.as_ref();
                if !self.right_checked.iter().any(|c| c == ks) {
                    self.right_checked.push(ks.to_owned());
                }
            }
        }
    }

    pub fn move_to_right(&mut self) {
        for k in self.left_checked.drain(..) {
            if !self.target_keys.contains(&k) {
                self.target_keys.push(k);
            }
        }
    }

    pub fn move_to_left(&mut self) {
        let moving: Vec<String> = self.right_checked.drain(..).collect();
        self.target_keys.retain(|k| !moving.contains(k));
    }

    /// Removes a single item from the target (right) list back to source (used in `one_way` mode).
    pub fn remove_from_right(&mut self, key: &str) {
        self.target_keys.retain(|k| k != key);
        self.right_checked.retain(|k| k != key);
    }
}

/// Custom item renderer callback receiving `(&TransferItem, &UiCtx)`.
pub type TransferItemRenderFn = Rc<dyn Fn(&TransferItem, &UiCtx) -> El>;

/// Custom panel footer renderer receiving `(is_right, &UiCtx)`.
pub type TransferFooterRenderFn = Rc<dyn Fn(bool, &UiCtx) -> El>;

/// Two-column `Transfer` shuttle selector with `FieldScope` cascade, tri-state select-all +
/// dropdown menu, `show_search`, `one_way`, `pagination`, `virtual_scroll`, custom `item_render` /
/// `footer_render`, custom action icons/loading, and `PartModifiers<TransferPart>`.
pub struct Transfer {
    key: String,
    items: Vec<TransferItem>,
    titles: Option<(String, String)>,
    operations: Option<(String, String)>,
    right_icon: Option<IconSource>,
    left_icon: Option<IconSource>,
    right_loading: bool,
    left_loading: bool,
    list_size: Option<(f32, f32)>,
    disabled: bool,
    one_way: bool,
    show_search: bool,
    show_select_all: bool,
    pagination: Option<usize>,
    virtual_scroll: bool,
    status: Option<ValidateStatus>,
    item_render: Option<TransferItemRenderFn>,
    footer_render: Option<TransferFooterRenderFn>,
    on_toggle_item: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)>>,
    on_toggle_all: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_replace_checked: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, Vec<String>, &mut Tx)>>,
    on_move: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_remove_target: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    parts: PartModifiers<TransferPart>,
}

impl Transfer {
    pub fn new(key: impl Into<String>, items: Vec<TransferItem>) -> Self {
        Self {
            key: key.into(),
            items,
            titles: None,
            operations: None,
            right_icon: None,
            left_icon: None,
            right_loading: false,
            left_loading: false,
            list_size: None,
            disabled: false,
            one_way: false,
            show_search: false,
            show_select_all: true,
            pagination: None,
            virtual_scroll: false,
            status: None,
            item_render: None,
            footer_render: None,
            on_toggle_item: None,
            on_toggle_all: None,
            on_replace_checked: None,
            on_move: None,
            on_remove_target: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn titles(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.titles = Some((left.into(), right.into()));
        self
    }

    /// Custom text labels for the middle move buttons (e.g. `("to right", "to left")`).
    pub fn operations(mut self, to_right: impl Into<String>, to_left: impl Into<String>) -> Self {
        self.operations = Some((to_right.into(), to_left.into()));
        self
    }

    /// Custom icons for the shuttle operation buttons (`transfer/demo/actions.tsx`).
    pub fn operation_icons(
        mut self,
        to_right: impl Into<IconSource>,
        to_left: impl Into<IconSource>,
    ) -> Self {
        self.right_icon = Some(to_right.into());
        self.left_icon = Some(to_left.into());
        self
    }

    /// Async loading state on right / left shuttle buttons (`transfer/demo/actions.tsx`).
    pub fn operation_loading(mut self, right_loading: bool, left_loading: bool) -> Self {
        self.right_loading = right_loading;
        self.left_loading = left_loading;
        self
    }

    /// Sets custom `(width, height)` for each shuttle list panel.
    pub fn list_size(mut self, width: f32, height: f32) -> Self {
        self.list_size = Some((width.max(160.0), height.max(160.0)));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// One-way mode: only `>` move button; target items have per-row delete icons.
    pub fn one_way(mut self, one_way: bool) -> Self {
        self.one_way = one_way;
        self
    }
    /// Displays live search inputs at the top of both source and target panels.
    pub fn show_search(mut self, show: bool) -> Self {
        self.show_search = show;
        self
    }
    pub fn show_select_all(mut self, show: bool) -> Self {
        self.show_select_all = show;
        self
    }
    /// Enables per-panel pagination (`page_size` items per page, `transfer/demo/large-data.tsx`).
    pub fn pagination(mut self, page_size: usize) -> Self {
        self.pagination = Some(page_size.max(1));
        self
    }
    /// Enables virtualized scrolling windowing in non-paginated panels (`El::virtualize`).
    pub fn virtual_scroll(mut self, enable: bool) -> Self {
        self.virtual_scroll = enable;
        self
    }
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Custom row renderer (`transfer/demo/custom-item.tsx`, `advanced.tsx`).
    pub fn item_render(mut self, f: impl Fn(&TransferItem, &UiCtx) -> El + 'static) -> Self {
        self.item_render = Some(Rc::new(f));
        self
    }

    /// Custom footer renderer for left (`is_right = false`) and right (`is_right = true`) panels.
    pub fn footer_render(mut self, f: impl Fn(bool, &UiCtx) -> El + 'static) -> Self {
        self.footer_render = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_item<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_toggle_item = Some(Rc::new(move |s: rune::StateAccess<'_>, is_right, k, tx| {
            f(s.downcast::<S>(), is_right, k, tx);
        }));
        self
    }

    pub fn on_toggle_all<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_toggle_all = Some(Rc::new(move |s: rune::StateAccess<'_>, is_right, tx| {
            f(s.downcast::<S>(), is_right, tx);
        }));
        self
    }

    pub fn on_move<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_move = Some(Rc::new(move |s: rune::StateAccess<'_>, to_right, tx| {
            f(s.downcast::<S>(), to_right, tx);
        }));
        self
    }

    /// Callback invoked when removing a target item in `one_way(true)` mode.
    pub fn on_remove_target<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_remove_target = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<TransferPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(
        mut self,
        part: TransferPart,
        f: impl Fn(El, &AntTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn build(mut self, state: &TransferState, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        self.status = self.status.or(cx.field_status());

        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let controlled = self.on_toggle_item.is_some()
            || self.on_move.is_some()
            || self.on_remove_target.is_some();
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
        let left_needle = left_q.trim().to_ascii_lowercase();
        let right_needle = right_q.trim().to_ascii_lowercase();

        let matches_query = |i: &TransferItem, needle: &str| {
            needle.is_empty()
                || i.title.to_ascii_lowercase().contains(needle)
                || i.description
                    .as_deref()
                    .is_some_and(|d| d.to_ascii_lowercase().contains(needle))
                || i.tag
                    .as_deref()
                    .is_some_and(|t| t.to_ascii_lowercase().contains(needle))
        };

        let left_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| !cur_state.target_keys.contains(&i.key))
            .filter(|i| matches_query(i, &left_needle))
            .collect();
        let right_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| cur_state.target_keys.contains(&i.key))
            .filter(|i| matches_query(i, &right_needle))
            .collect();

        let all_disabled = self.disabled;
        let panel_border = match self.status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_border,
        };
        let (panel_w, panel_h) = match (self.list_size, self.pagination) {
            (Some((w, h)), _) => (w, Some(h)),
            (None, Some(_)) => (250.0, None),
            (None, None) => (180.0, Some(200.0)),
        };

        let init_st = cur_state.clone();
        let (k_item, st_item, sc_item) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_item = self.on_toggle_item.clone();
        let emit_toggle_item: Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)> =
            Rc::new(move |s, is_r, k, tx| {
                if let Some(h) = &user_item {
                    h(s, is_r, k, tx);
                } else if !controlled {
                    let _ = st_item.update::<TransferState>(
                        &sc_item,
                        &k_item,
                        || init_st.clone(),
                        |st| {
                            if is_r {
                                st.toggle_right(k);
                            } else {
                                st.toggle_left(k);
                            }
                        },
                    );
                }
            });

        let init_rep = cur_state.clone();
        let (k_rep, st_rep, sc_rep) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_rep = self.on_replace_checked.clone();
        let item_rep_fallback = emit_toggle_item.clone();
        let emit_replace_checked: Rc<dyn Fn(rune::StateAccess<'_>, bool, Vec<String>, &mut Tx)> =
            Rc::new(move |mut s, is_r, keys, tx| {
                if let Some(h) = &user_rep {
                    h(s, is_r, keys, tx);
                } else if !controlled {
                    let _ = st_rep.update::<TransferState>(
                        &sc_rep,
                        &k_rep,
                        || init_rep.clone(),
                        |st| {
                            if is_r {
                                st.right_checked = keys.clone();
                            } else {
                                st.left_checked = keys.clone();
                            }
                        },
                    );
                    tx.instant();
                } else {
                    for k in &keys {
                        item_rep_fallback(s.reborrow(), is_r, k, tx);
                    }
                }
            });

        let init_mv = cur_state.clone();
        let (k_mv, st_mv, sc_mv) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_mv = self.on_move.clone();
        let emit_move: Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)> =
            Rc::new(move |s, to_r, tx| {
                if let Some(h) = &user_mv {
                    h(s, to_r, tx);
                } else if !controlled {
                    let _ = st_mv.update::<TransferState>(
                        &sc_mv,
                        &k_mv,
                        || init_mv.clone(),
                        |st| {
                            if to_r {
                                st.move_to_right();
                            } else {
                                st.move_to_left();
                            }
                        },
                    );
                }
            });

        let init_rm = cur_state.clone();
        let (k_rm, st_rm, sc_rm) = (self.key.clone(), store.clone(), scope.to_owned());
        let user_rm = self.on_remove_target.clone();
        let emit_remove_target: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)> =
            Rc::new(move |s, k, tx| {
                if let Some(h) = &user_rm {
                    h(s, k, tx);
                } else if !controlled {
                    let _ = st_rm.update::<TransferState>(
                        &sc_rm,
                        &k_rm,
                        || init_rm.clone(),
                        |st| {
                            st.remove_from_right(k);
                        },
                    );
                }
            });

        let page_st = if self.pagination.is_some() {
            store
                .get::<TransferPageState>(scope, &self.key)
                .unwrap_or_default()
        } else {
            TransferPageState::default()
        };
        let menu_st = store
            .get::<TransferMenuState>(scope, &self.key)
            .unwrap_or_default();

        let (left_title, right_title) = self.titles.unwrap_or_else(|| {
            (
                locale.transfer.titles[0].clone(),
                locale.transfer.titles[1].clone(),
            )
        });

        let left_panel = render_transfer_panel(
            cx,
            TransferPanelParams {
                base_key: &self.key,
                side_name: "left",
                title: &left_title,
                is_right: false,
                list: &left_items,
                checked: &cur_state.left_checked,
                query: &left_q,
                cur_page: page_st.left,
                menu_open: menu_st.left_open,
                all_disabled,
                one_way: self.one_way,
                show_search: self.show_search,
                show_select_all: self.show_select_all,
                pagination: self.pagination,
                virtual_scroll: self.virtual_scroll,
                panel_w,
                panel_h,
                panel_border,
                item_render: self.item_render.as_ref(),
                footer_render: self.footer_render.as_ref(),
                on_toggle_all: self.on_toggle_all.clone(),
                emit_toggle_item: emit_toggle_item.clone(),
                emit_replace_checked: emit_replace_checked.clone(),
                emit_remove_target: emit_remove_target.clone(),
                parts: &self.parts,
            },
        );
        let right_panel = render_transfer_panel(
            cx,
            TransferPanelParams {
                base_key: &self.key,
                side_name: "right",
                title: &right_title,
                is_right: true,
                list: &right_items,
                checked: &cur_state.right_checked,
                query: &right_q,
                cur_page: page_st.right,
                menu_open: menu_st.right_open,
                all_disabled,
                one_way: self.one_way,
                show_search: self.show_search,
                show_select_all: self.show_select_all,
                pagination: self.pagination,
                virtual_scroll: self.virtual_scroll,
                panel_w,
                panel_h,
                panel_border,
                item_render: self.item_render.as_ref(),
                footer_render: self.footer_render.as_ref(),
                on_toggle_all: self.on_toggle_all.clone(),
                emit_toggle_item,
                emit_replace_checked,
                emit_remove_target,
                parts: &self.parts,
            },
        );

        let can_right = !all_disabled && !cur_state.left_checked.is_empty();
        let can_left = !all_disabled && !cur_state.right_checked.is_empty();
        let mv_r = emit_move.clone();
        let mv_l = emit_move;
        let ops_col = build_shuttle_ops(
            cx,
            ShuttleBtnCfg {
                base_key: &self.key,
                can_right,
                can_left,
                one_way: self.one_way,
                operations: self.operations.as_ref(),
                right_icon: self.right_icon.as_ref(),
                left_icon: self.left_icon.as_ref(),
                right_loading: self.right_loading,
                left_loading: self.left_loading,
            },
            Some(TxHandler::from_erased(move |s, tx| mv_r(s, true, tx))),
            Some(TxHandler::from_erased(move |s, tx| mv_l(s, false, tx))),
            &self.parts,
        );

        let root = row()
            .key(self.key)
            .w_fit()
            .flex_wrap()
            .gap(8.0)
            .center_y()
            .child(left_panel)
            .child(ops_col)
            .child(right_panel);
        let root = self.parts.apply_part(TransferPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_state_tri_state_toggle_all_and_shuttle() {
        let mut st = TransferState::default();
        let keys = ["k1", "k2", "k3"];
        st.toggle_left("k1");
        st.toggle_all_left(&keys);
        assert_eq!(st.left_checked.len(), 3);
        st.toggle_all_left(&keys);
        assert!(st.left_checked.is_empty());
        st.toggle_all_left(&keys);
        st.move_to_right();
        assert_eq!(st.target_keys.len(), 3);
        assert!(st.left_checked.is_empty());
        st.toggle_all_right(&keys);
        assert_eq!(st.right_checked.len(), 3);
        st.move_to_left();
        assert!(st.target_keys.is_empty());
    }
}
