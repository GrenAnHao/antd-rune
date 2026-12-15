//! Ant Design `Transfer` (dual-column shuttle with tri-state select-all, live `show_search`,
//! `one_way`, `status`, custom `operations`, and uncontrolled fallback) and `Upload` (`Data Entry`).

#[path = "upload.rs"]
mod upload;

pub use upload::{Upload, UploadFile, UploadListType, UploadStatus};

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_entry::choice::Checkbox;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::types::{ComponentSize, ValidateStatus};

#[derive(Clone, Debug, Default)]
struct TransferSearchState(String, String);

// ─────────────────────────────────────────────────────────────────────────────
// Transfer
// ─────────────────────────────────────────────────────────────────────────────

/// One item in a `Transfer` shuttle control.
#[derive(Clone, Debug)]
pub struct TransferItem {
    pub key: String,
    pub title: String,
    pub disabled: bool,
}

impl TransferItem {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self { key: key.into(), title: title.into(), disabled: false }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

/// Two-column `Transfer` shuttle selector with tri-state select-all headers, `show_search`,
/// `one_way`, `status`, custom `operations`, and uncontrolled fallback.
pub struct Transfer {
    key: String,
    items: Vec<TransferItem>,
    titles: Option<(String, String)>,
    operations: Option<(String, String)>,
    list_size: (f32, f32),
    disabled: bool,
    one_way: bool,
    show_search: bool,
    show_select_all: bool,
    status: Option<ValidateStatus>,
    on_toggle_item: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)>>,
    on_toggle_all: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_move: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_remove_target: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
}

impl Transfer {
    pub fn new(key: impl Into<String>, items: Vec<TransferItem>) -> Self {
        Self {
            key: key.into(),
            items,
            titles: None,
            operations: None,
            list_size: (212.0, 240.0),
            disabled: false,
            one_way: false,
            show_search: false,
            show_select_all: true,
            status: None,
            on_toggle_item: None,
            on_toggle_all: None,
            on_move: None,
            on_remove_target: None,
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

    /// Sets custom `(width, height)` for each shuttle list panel.
    pub fn list_size(mut self, width: f32, height: f32) -> Self {
        self.list_size = (width.max(160.0), height.max(160.0));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    /// One-way mode: only `>` move button; target items have per-row delete icons.
    pub fn one_way(mut self, one_way: bool) -> Self { self.one_way = one_way; self }
    /// Displays live search inputs at the top of both source and target panels.
    pub fn show_search(mut self, show: bool) -> Self { self.show_search = show; self }
    pub fn show_select_all(mut self, show: bool) -> Self { self.show_select_all = show; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }

    pub fn on_toggle_item<S: 'static>(mut self, f: impl Fn(&mut S, bool, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle_item = Some(Rc::new(move |s: rune::StateAccess<'_>, is_right, k, tx| {
            f(s.downcast::<S>(), is_right, k, tx);
        }));
        self
    }

    pub fn on_toggle_all<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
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
    pub fn on_remove_target<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_remove_target = Some(Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    pub fn build(self, state: &TransferState, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let controlled = self.on_toggle_item.is_some() || self.on_move.is_some() || self.on_remove_target.is_some();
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

        let left_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| !cur_state.target_keys.contains(&i.key))
            .filter(|i| left_needle.is_empty() || i.title.to_ascii_lowercase().contains(&left_needle))
            .collect();
        let right_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| cur_state.target_keys.contains(&i.key))
            .filter(|i| right_needle.is_empty() || i.title.to_ascii_lowercase().contains(&right_needle))
            .collect();

        let all_disabled = self.disabled;
        let one_way = self.one_way;
        let panel_border = match self.status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_border,
        };
        let (panel_w, base_h) = self.list_size;
        let panel_h = if self.show_search { base_h.max(264.0) } else { base_h };

        // Unified controlled / uncontrolled emitters
        let init_st = cur_state.clone();
        let k_item = self.key.clone();
        let st_item = store.clone();
        let sc_item = scope.to_owned();
        let user_item = self.on_toggle_item.clone();
        let emit_toggle_item: Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)> = Rc::new(move |s, is_r, k, tx| {
            if let Some(h) = &user_item {
                h(s, is_r, k, tx);
            } else if !controlled {
                let _ = st_item.update::<TransferState>(&sc_item, &k_item, || init_st.clone(), |st| {
                    if is_r { st.toggle_right(k); } else { st.toggle_left(k); }
                });
            }
        });

        let init_mv = cur_state.clone();
        let k_mv = self.key.clone();
        let st_mv = store.clone();
        let sc_mv = scope.to_owned();
        let user_mv = self.on_move.clone();
        let emit_move: Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)> = Rc::new(move |s, to_r, tx| {
            if let Some(h) = &user_mv {
                h(s, to_r, tx);
            } else if !controlled {
                let _ = st_mv.update::<TransferState>(&sc_mv, &k_mv, || init_mv.clone(), |st| {
                    if to_r { st.move_to_right(); } else { st.move_to_left(); }
                });
            }
        });

        let init_rm = cur_state.clone();
        let k_rm = self.key.clone();
        let st_rm = store.clone();
        let sc_rm = scope.to_owned();
        let user_rm = self.on_remove_target.clone();
        let emit_remove_target: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)> = Rc::new(move |s, k, tx| {
            if let Some(h) = &user_rm {
                h(s, k, tx);
            } else if !controlled {
                let _ = st_rm.update::<TransferState>(&sc_rm, &k_rm, || init_rm.clone(), |st| {
                    st.remove_from_right(k);
                });
            }
        });

        let (left_title, right_title) = self.titles.unwrap_or_else(|| {
            (
                locale.transfer.titles[0].clone(),
                locale.transfer.titles[1].clone(),
            )
        });

        let render_panel = |side_name: &str,
                            title: &str,
                            is_right: bool,
                            list: &[&TransferItem],
                            checked: &[String],
                            query: &str| {
            let hide_checks = is_right && one_way;
            let enabled_keys: Vec<String> = list
                .iter()
                .filter(|i| !i.disabled && !all_disabled)
                .map(|i| i.key.clone())
                .collect();
            let checked_enabled = enabled_keys.iter().filter(|k| checked.contains(k)).count();
            let all_chk = !enabled_keys.is_empty() && checked_enabled == enabled_keys.len();
            let indet = checked_enabled > 0 && checked_enabled < enabled_keys.len();

            let count_label = if hide_checks || checked.is_empty() {
                locale.transfer.format_total_count(list.len())
            } else {
                locale.transfer.format_count(checked.len(), list.len())
            };

            let mut hdr_left = row().gap(8.0).center_y();
            if self.show_select_all && !hide_checks {
                let select_all_lbl = if title.is_empty() {
                    locale.transfer.select_all.clone()
                } else {
                    format!("{} {title}", locale.transfer.select_all)
                };
                let mut hdr_cb = Checkbox::new(format!("{}/{side_name}-all", self.key), all_chk)
                    .indeterminate(indet)
                    .disabled(enabled_keys.is_empty())
                    .aria_label(select_all_lbl);
                if !enabled_keys.is_empty() {
                    if let Some(all_h) = self.on_toggle_all.clone() {
                        hdr_cb = hdr_cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                            all_h(s, is_right, tx);
                        }));
                    } else {
                        let item_h = emit_toggle_item.clone();
                        let keys_to_flip: Vec<String> = if all_chk {
                            enabled_keys.into_iter().filter(|k| checked.contains(k)).collect()
                        } else {
                            enabled_keys.into_iter().filter(|k| !checked.contains(k)).collect()
                        };
                        hdr_cb = hdr_cb.on_press_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                            for k in &keys_to_flip {
                                item_h(s.reborrow(), is_right, k, tx);
                            }
                        }));
                    }
                }
                hdr_left = hdr_left.child(hdr_cb.build(cx));
            }
            hdr_left = hdr_left.child(
                text(count_label)
                    .font(theme.font_base())
                    .color(if all_disabled { theme.color_text_disabled } else { theme.color_text }),
            );

            let mut hdr = row()
                .w_full().h(40.0).px(12.0).gap(8.0).center_y().justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split).border_layout()
                .child(hdr_left);
            if !title.is_empty() {
                hdr = hdr.child(
                    text(title.to_owned()).truncate().font(theme.font_base())
                        .color(if all_disabled { theme.color_text_disabled } else { theme.color_text }),
                );
            }

            let mut body = col()
                .key(format!("{}/{side_name}-scroll", self.key))
                .w_full().grow(1.0).min_h(0.0).py(4.0).gap(1.0)
                .scroll(ScrollSpec { stick_bottom: false });

            if list.is_empty() {
                body = body.child(
                    col().w_full().grow(1.0).py(24.0).center().gap(4.0)
                        .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                        .child(text(locale.select.not_found.clone()).font(theme.font_sm()).color(theme.color_text_disabled)),
                );
            } else {
                for item in list {
                    let row_dis = item.disabled || all_disabled;
                    let is_chk = !hide_checks && checked.contains(&item.key);
                    let row_bg = if is_chk { theme.primary.bg } else { Color::TRANSPARENT };
                    let mut r = row()
                        .key(format!("{}/{side_name}-row-{}", self.key, item.key))
                        .w_full().h(32.0).px(12.0).gap(8.0).center_y().justify_between()
                        .fill(row_bg);

                    if hide_checks {
                        r = r.child(
                            text(item.title.clone()).grow(1.0).truncate().font(theme.font_base())
                                .color(if row_dis { theme.color_text_disabled } else { theme.color_text }),
                        );
                        if !row_dis {
                            let rm = emit_remove_target.clone();
                            let k = item.key.clone();
                            r = r.hover_fill(theme.color_fill_tertiary).child(
                                el().key(format!("{}/right-del-{}", self.key, item.key))
                                    .role("button").label(format!("{} {}", locale.transfer.remove, item.title))
                                    .w(20.0).h(20.0).center().radius(theme.border_radius_sm)
                                    .hover_group_pointer().hover_fill(theme.color_fill_secondary)
                                    .cursor(Cursor::Pointer).focusable(true).keyboard_focus_only()
                                    .on_press(rune::TxHandler::from_erased(move |s, tx| rm(s, &k, tx)))
                                    .child(AntIcon::new(&crate::icons::DELETE).size(12.0).color(theme.color_text_tertiary).group_color(theme.error.base).build(cx)),
                            );
                        } else {
                            r = r.cursor(Cursor::NotAllowed);
                        }
                    } else {
                        let mut cb = Checkbox::new(format!("{}/{side_name}-chk-{}", self.key, item.key), is_chk)
                            .label(item.title.clone())
                            .disabled(row_dis);
                        if !row_dis {
                            let item_k = item.key.clone();
                            let item_k_row = item.key.clone();
                            let h = emit_toggle_item.clone();
                            let h_row = emit_toggle_item.clone();
                            cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                                h(s, is_right, &item_k, tx);
                            }));
                            r = r
                                .hover_fill(if is_chk { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                                .cursor(Cursor::Pointer)
                                .on_background_press(rune::TxHandler::from_erased(move |s, tx| {
                                    h_row(s, is_right, &item_k_row, tx);
                                }));
                        } else {
                            r = r.cursor(Cursor::NotAllowed);
                        }
                        r = r.child(cb.build(cx));
                    }
                    body = body.child(r);
                }
            }

            let mut panel = col()
                .key(format!("{}/{side_name}", self.key))
                .w(panel_w).h(panel_h).radius(theme.border_radius_lg)
                .fill(if all_disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .border(1.0, panel_border).border_layout().clip_soft(0.0)
                .child(hdr);

            if self.show_search {
                let sk = format!("{}/{side_name}-search", self.key);
                let focus_sk = sk.clone();
                let k_q = self.key.clone();
                let st_q = store.clone();
                let sc_q = scope.to_owned();
                let search_lbl = if title.is_empty() {
                    locale.transfer.search_placeholder.clone()
                } else {
                    format!("{} {title}", locale.transfer.search_placeholder)
                };
                let mut sb = row()
                    .key(sk).role("textbox").label(search_lbl)
                    .w_full().h(28.0).px(8.0).gap(6.0).center_y().radius(theme.border_radius_sm)
                    .fill(if all_disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                    .border(1.0, theme.color_border).border_layout()
                    .focusable(!all_disabled)
                    .focus_on_press()
                    .child(AntIcon::new(&crate::icons::SEARCH).size(12.0).color(theme.color_text_quaternary).build(cx))
                    .child(
                        text(if query.is_empty() { locale.transfer.search_placeholder.clone() } else { query.to_owned() })
                            .grow(1.0).truncate().font(theme.font_sm())
                            .color(if query.is_empty() { theme.color_text_placeholder } else { theme.color_text }),
                    );
                if !all_disabled {
                    sb = sb
                        .hover_border(theme.primary.hover).focus_border(theme.primary.base)
                        .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
                        .cursor(Cursor::Text)
                        .on_press(rune::TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_sk, false)))
                        .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| match &ev.key {
                            Key::Text(txt) if !txt.chars().all(char::is_control) => {
                                let _ = st_q.update::<TransferSearchState>(&sc_q, &k_q, TransferSearchState::default, |entry| {
                                    if is_right { entry.1.push_str(txt); } else { entry.0.push_str(txt); }
                                });
                                tx.instant();
                                true
                            }
                            Key::Backspace => {
                                let _ = st_q.update::<TransferSearchState>(&sc_q, &k_q, TransferSearchState::default, |entry| {
                                    if is_right { entry.1.pop(); } else { entry.0.pop(); }
                                });
                                tx.instant();
                                true
                            }
                            Key::Escape => {
                                let _ = st_q.update::<TransferSearchState>(&sc_q, &k_q, TransferSearchState::default, |entry| {
                                    if is_right { entry.1.clear(); } else { entry.0.clear(); }
                                });
                                tx.instant();
                                true
                            }
                            _ => false,
                        }));
                    if !query.is_empty() {
                        let k_c = self.key.clone();
                        let st_c = store.clone();
                        let sc_c = scope.to_owned();
                        sb = sb.child(
                            el().key(format!("{}/{side_name}-search-clear", self.key)).role("button").label("Clear search")
                                .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |_, tx| {
                                    let _ = st_c.update::<TransferSearchState>(&sc_c, &k_c, TransferSearchState::default, |entry| {
                                        if is_right { entry.1.clear(); } else { entry.0.clear(); }
                                    });
                                    tx.instant();
                                }))
                                .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(cx)),
                        );
                    }
                } else {
                    sb = sb.disabled(true).cursor(Cursor::NotAllowed);
                }
                panel = panel.child(el().w_full().px(12.0).pt(10.0).pb(4.0).child(sb));
            }
            panel.child(body)
        };

        let left_panel = render_panel("left", &left_title, false, &left_items, &cur_state.left_checked, &left_q);
        let right_panel = render_panel("right", &right_title, true, &right_items, &cur_state.right_checked, &right_q);

        let can_right = !all_disabled && !cur_state.left_checked.is_empty();
        let can_left = !all_disabled && !cur_state.right_checked.is_empty();

        let mut btn_right = if let Some((ref r_lbl, _)) = self.operations {
            Button::new(r_lbl.clone()).icon(&crate::icons::RIGHT)
        } else {
            Button::icon_only(&crate::icons::RIGHT)
        }
        .key(format!("{}/to-right", self.key))
        .size(ComponentSize::Small)
        .primary()
        .disabled(!can_right);
        if can_right {
            let mv = emit_move.clone();
            btn_right = btn_right.on_press_handler(rune::TxHandler::from_erased(move |s, tx| mv(s, true, tx)));
        }

        let mut ops_col = col().gap(4.0).child(btn_right.build(cx).label("Move selected to target"));
        if !one_way {
            let mut btn_left = if let Some((_, ref l_lbl)) = self.operations {
                Button::new(l_lbl.clone()).icon(&crate::icons::LEFT)
            } else {
                Button::icon_only(&crate::icons::LEFT)
            }
            .key(format!("{}/to-left", self.key))
            .size(ComponentSize::Small)
            .primary()
            .disabled(!can_left);
            if can_left {
                let mv = emit_move;
                btn_left = btn_left.on_press_handler(rune::TxHandler::from_erased(move |s, tx| mv(s, false, tx)));
            }
            ops_col = ops_col.child(btn_left.build(cx).label("Move selected to source"));
        }

        row()
            .key(self.key)
            .w_fit()
            .flex_wrap()
            .gap(8.0)
            .center_y()
            .child(left_panel)
            .child(ops_col)
            .child(right_panel)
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
