//! Ant Design `Transfer` and `Upload` controls (`Data Entry`).

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Tx, col, el, row, text};

use crate::data_entry::choice::Checkbox;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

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

    /// Tri-state select-all toggle for the left (source) panel: selects all `all_left_keys` when
    /// none or only some are checked, and deselects them when all are already checked.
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

    /// Tri-state select-all toggle for the right (target) panel: selects all `all_right_keys` when
    /// none or only some are checked, and deselects them when all are already checked.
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
}

/// Two-column `Transfer` shuttle selector with official Ant Design tri-state select-all headers.
pub struct Transfer {
    key: String,
    items: Vec<TransferItem>,
    titles: (&'static str, &'static str),
    disabled: bool,
    on_toggle_item: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)>>,
    on_toggle_all: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    on_move: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
}

impl Transfer {
    pub fn new(key: impl Into<String>, items: Vec<TransferItem>) -> Self {
        Self {
            key: key.into(),
            items,
            titles: ("Source", "Target"),
            disabled: false,
            on_toggle_item: None,
            on_toggle_all: None,
            on_move: None,
        }
    }

    pub fn titles(mut self, left: &'static str, right: &'static str) -> Self {
        self.titles = (left, right);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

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

    pub fn build(self, state: &TransferState, theme: &AntTheme) -> El {
        let left_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| !state.target_keys.contains(&i.key))
            .collect();
        let right_items: Vec<&TransferItem> = self
            .items
            .iter()
            .filter(|i| state.target_keys.contains(&i.key))
            .collect();
        let all_disabled = self.disabled;

        let render_panel = |side_name: &str, title: &str, is_right: bool, list: &[&TransferItem], checked: &[String]| {
            let enabled_keys: Vec<String> = list
                .iter()
                .filter(|i| !i.disabled && !all_disabled)
                .map(|i| i.key.clone())
                .collect();
            let checked_enabled = enabled_keys.iter().filter(|k| checked.contains(k)).count();
            let all_chk = !enabled_keys.is_empty() && checked_enabled == enabled_keys.len();
            let indet = checked_enabled > 0 && checked_enabled < enabled_keys.len();

            let mut hdr_cb = Checkbox::new(format!("{}/{side_name}-all", self.key), all_chk)
                .indeterminate(indet)
                .disabled(enabled_keys.is_empty())
                .aria_label(format!("Select all {title}"));

            if !enabled_keys.is_empty() {
                if let Some(all_h) = self.on_toggle_all.clone() {
                    hdr_cb = hdr_cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                        all_h(s, is_right, tx);
                    }));
                } else if let Some(item_h) = self.on_toggle_item.clone() {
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

            let count_label = if checked.is_empty() {
                format!("{} items", list.len())
            } else {
                format!("{}/{} items", checked.len(), list.len())
            };

            let hdr = row()
                .w_full()
                .h(40.0)
                .px(12.0)
                .gap(8.0)
                .center_y()
                .justify_between()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
                .border_layout()
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(hdr_cb.build(theme))
                        .child(
                            text(count_label)
                                .font(theme.font_base())
                                .color(if all_disabled { theme.color_text_disabled } else { theme.color_text }),
                        ),
                )
                .child(
                    text(title.to_owned())
                        .truncate()
                        .font(theme.font_base())
                        .color(if all_disabled { theme.color_text_disabled } else { theme.color_text }),
                );

            let mut body = col()
                .key(format!("{}/{side_name}-scroll", self.key))
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .py(4.0)
                .gap(1.0)
                .scroll(ScrollSpec { stick_bottom: false });

            if list.is_empty() {
                body = body.child(
                    col()
                        .w_full()
                        .grow(1.0)
                        .py(32.0)
                        .center()
                        .gap(4.0)
                        .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                        .child(text("No Data").font(theme.font_sm()).color(theme.color_text_disabled)),
                );
            } else {
                for item in list {
                    let row_dis = item.disabled || all_disabled;
                    let is_chk = checked.contains(&item.key);
                    let row_bg = if is_chk { theme.primary.bg } else { Color::TRANSPARENT };
                    let mut cb = Checkbox::new(format!("{}/{side_name}-chk-{}", self.key, item.key), is_chk)
                        .label(item.title.clone())
                        .disabled(row_dis);
                    let mut r = row()
                        .key(format!("{}/{side_name}-row-{}", self.key, item.key))
                        .w_full()
                        .h(32.0)
                        .px(12.0)
                        .center_y()
                        .fill(row_bg);
                    if !row_dis {
                        r = r
                            .hover_fill(if is_chk { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                            .cursor(Cursor::Pointer);
                        if let Some(h) = self.on_toggle_item.clone() {
                            let item_k = item.key.clone();
                            let h_row = h.clone();
                            let item_k_row = item.key.clone();
                            cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
                                h(s, is_right, &item_k, tx);
                            }));
                            r = r.on_background_press(rune::TxHandler::from_erased(move |s, tx| {
                                h_row(s, is_right, &item_k_row, tx);
                            }));
                        }
                    } else {
                        r = r.cursor(Cursor::NotAllowed);
                    }
                    body = body.child(r.child(cb.build(theme)));
                }
            }

            col()
                .key(format!("{}/{side_name}", self.key))
                .w(212.0)
                .h(240.0)
                .radius(theme.border_radius_lg)
                .fill(if all_disabled { theme.color_bg_container_disabled } else { theme.color_bg_container })
                .border(1.0, theme.color_border)
                .border_layout()
                .clip_x()
                .clip_y()
                .child(hdr)
                .child(body)
        };

        let left_panel = render_panel("left", self.titles.0, false, &left_items, &state.left_checked);
        let right_panel = render_panel("right", self.titles.1, true, &right_items, &state.right_checked);

        let can_right = !all_disabled && !state.left_checked.is_empty();
        let can_left = !all_disabled && !state.right_checked.is_empty();

        let mut btn_right = Button::icon_only(&crate::icons::RIGHT)
            .key(format!("{}/to-right", self.key))
            .size(ComponentSize::Small)
            .primary()
            .disabled(!can_right);
        let mut btn_left = Button::icon_only(&crate::icons::LEFT)
            .key(format!("{}/to-left", self.key))
            .size(ComponentSize::Small)
            .primary()
            .disabled(!can_left);

        if can_right {
            if let Some(h) = self.on_move.clone() {
                btn_right = btn_right.on_press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, true, tx)));
            }
        }
        if can_left {
            if let Some(h) = self.on_move.clone() {
                btn_left = btn_left.on_press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, false, tx)));
            }
        }

        row()
            .key(self.key)
            .w_fit()
            .gap(8.0)
            .center_y()
            .child(left_panel)
            .child(
                col()
                    .gap(4.0)
                    .child(btn_right.build(theme).label("Move selected to target"))
                    .child(btn_left.build(theme).label("Move selected to source")),
            )
            .child(right_panel)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Upload & UploadDragger
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Uploading(u8),
    Done,
    Error,
}

/// One uploaded file item rendered under `Upload`.
#[derive(Clone, Debug)]
pub struct UploadFile {
    pub uid: String,
    pub name: String,
    pub status: UploadStatus,
}

/// Ant Design `Upload` button / dragger + file list.
pub struct Upload {
    key: String,
    dragger: bool,
    disabled: bool,
    title: Option<String>,
    hint: Option<String>,
    files: Vec<UploadFile>,
    on_trigger: Option<rune::TxHandler>,
    on_remove: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
}

impl Upload {
    pub fn new(key: impl Into<String>, files: Vec<UploadFile>) -> Self {
        Self {
            key: key.into(),
            dragger: false,
            disabled: false,
            title: None,
            hint: None,
            files,
            on_trigger: None,
            on_remove: None,
        }
    }

    pub fn dragger(mut self, dragger: bool) -> Self { self.dragger = dragger; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn title(mut self, title: impl Into<String>) -> Self { self.title = Some(title.into()); self }
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }

    pub fn on_trigger<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_trigger = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_remove = Some(Rc::new(move |s: rune::StateAccess<'_>, uid, tx| {
            f(s.downcast::<S>(), uid, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let trigger = if self.dragger {
            let drag_title = self
                .title
                .unwrap_or_else(|| "Click or drag file to this area to upload".into());
            let drag_hint = self.hint.unwrap_or_else(|| {
                "Support for a single or bulk upload. Strictly prohibited from uploading company data or other banned files."
                    .into()
            });
            let (icon_c, title_c, hint_c) = if self.disabled {
                (theme.color_text_disabled, theme.color_text_disabled, theme.color_text_disabled)
            } else {
                (theme.primary.base, theme.color_text, theme.color_text_tertiary)
            };
            let mut zone = col()
                .key(format!("{}/dragger", self.key))
                .role("button")
                .label("Click or drag file to upload")
                .w_full()
                .py(20.0)
                .px(16.0)
                .center()
                .gap(4.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_fill_alter)
                .border(1.0, theme.color_border)
                .border_dash(5.0, 4.0)
                .border_layout()
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(
                    el().pb(12.0)
                        .child(AntIcon::new(&crate::icons::INBOX).size(48.0).color(icon_c).build(theme)),
                )
                .child(text(drag_title).font(theme.font_lg()).color(title_c))
                .child(text(drag_hint).font(theme.font_base()).color(hint_c).wrap());
            if !self.disabled {
                zone = zone.hover_border(theme.primary.hover).cursor(Cursor::Pointer);
                if let Some(h) = self.on_trigger {
                    zone = zone.on_press(h);
                }
            } else {
                zone = zone.disabled(true).cursor(Cursor::NotAllowed);
            }
            zone
        } else {
            let mut btn = Button::new("Click to Upload")
                .key(format!("{}/btn", self.key))
                .icon(&crate::icons::UPLOAD)
                .disabled(self.disabled);
            if !self.disabled {
                if let Some(h) = self.on_trigger {
                    btn = btn.on_press_handler(h);
                }
            }
            btn.build(theme)
        };

        let has_files = !self.files.is_empty();
        let mut list = col().w_full().gap(4.0);
        for file in self.files {
            let is_err = file.status == UploadStatus::Error;
            let (fg, icon_c) = if is_err {
                (theme.error.base, theme.error.base)
            } else {
                (theme.color_text, theme.color_text_tertiary)
            };
            let lead_icon = match file.status {
                UploadStatus::Uploading(_) => AntIcon::new(&crate::icons::LOADING)
                    .size(14.0)
                    .color(theme.color_text_tertiary)
                    .spin(true)
                    .build(theme),
                UploadStatus::Done | UploadStatus::Error => AntIcon::new(&crate::icons::PAPER_CLIP)
                    .size(14.0)
                    .color(icon_c)
                    .build(theme),
            };

            let mut item_row = row()
                .w_full()
                .px(6.0)
                .py(3.0)
                .gap(8.0)
                .center_y()
                .radius(theme.border_radius_sm)
                .hover_group_pointer()
                .hover_fill(theme.color_fill_tertiary)
                .child(lead_icon)
                .child(text(file.name).grow(1.0).truncate().font(theme.font_base()).color(fg));

            if let UploadStatus::Uploading(pct) = file.status {
                item_row = item_row.child(
                    text(format!("{pct}%")).font(theme.font_sm()).color(theme.color_text_tertiary),
                );
            }
            if let Some(rem) = self.on_remove.clone() {
                let uid = file.uid.clone();
                let del_c = if is_err { theme.error.base } else { theme.color_text_tertiary };
                let mut del = el()
                    .key(format!("{}/del-{}", self.key, file.uid))
                    .role("button")
                    .label("Remove file")
                    .w(20.0)
                    .h(20.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .hover_fill(theme.color_fill_secondary)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                    .child(AntIcon::new(&crate::icons::DELETE).size(13.0).color(del_c).build(theme));
                if !is_err {
                    del = del.group_opacity(0.0, 1.0);
                }
                item_row = item_row.child(del);
            }

            let mut item_wrap = col()
                .key(format!("{}/file-{}", self.key, file.uid))
                .w_full()
                .gap(2.0)
                .child(item_row);

            if let UploadStatus::Uploading(pct) = file.status {
                let frac = (pct.min(100) as f32) / 100.0;
                item_wrap = item_wrap.child(
                    el().w_full().pl(28.0).pr(6.0).child(
                        row()
                            .w_full()
                            .h(2.0)
                            .radius(1.0)
                            .fill(theme.color_fill_secondary)
                            .child(el().w(0.0).grow(frac).h(2.0).radius(1.0).fill(theme.primary.base))
                            .child(el().w(0.0).grow(1.0 - frac).h(2.0)),
                    ),
                );
            }
            list = list.child(item_wrap);
        }

        let mut root = col().key(self.key).w_full().gap(8.0).items_start().child(trigger);
        if has_files {
            root = root.child(list);
        }
        root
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
