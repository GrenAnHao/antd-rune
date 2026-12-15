//! Ant Design `Upload` (`Data Entry`): click button, `Dragger` drop zone, `text` / `picture` /
//! `picture-card` / `picture-circle` list types, `max_count`, upload progress, and uncontrolled fallback.

use std::path::Path;
use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::general::Button;
use crate::host::{DesktopHost, FileDialogOptions};
use crate::icons::AntIcon;
use crate::types::rgba;

#[derive(Clone, Debug, Default)]
struct UploadUiState {
    files: Option<Vec<UploadFile>>,
    next_seq: usize,
}

fn path_display_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string())
}

fn next_unique_uid(next_seq: &mut usize, existing: &[UploadFile]) -> String {
    loop {
        *next_seq += 1;
        let candidate = format!("u-{}", *next_seq);
        if !existing.iter().any(|f| f.uid == candidate) {
            return candidate;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Uploading(u8),
    Done,
    Error,
}

/// Built-in upload list presentation matching Ant Design `listType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UploadListType {
    #[default]
    Text,
    Picture,
    PictureCard,
    PictureCircle,
}

/// One uploaded file item rendered under `Upload`.
#[derive(Clone, Debug)]
pub struct UploadFile {
    pub uid: String,
    pub name: String,
    pub status: UploadStatus,
}

/// Ant Design `Upload` supporting button, `Dragger`, `text`/`picture`/`picture-card`/`picture-circle`
/// list types, `max_count`, preview & remove actions, and uncontrolled fallback.
pub struct Upload {
    key: String,
    dragger: bool,
    list_type: UploadListType,
    disabled: bool,
    max_count: Option<usize>,
    button_text: Option<String>,
    title: Option<String>,
    hint: Option<String>,
    files: Vec<UploadFile>,
    on_trigger: Option<rune::TxHandler>,
    on_remove: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_preview: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
}

impl Upload {
    pub fn new(key: impl Into<String>, files: Vec<UploadFile>) -> Self {
        Self {
            key: key.into(),
            dragger: false,
            list_type: UploadListType::Text,
            disabled: false,
            max_count: None,
            button_text: None,
            title: None,
            hint: None,
            files,
            on_trigger: None,
            on_remove: None,
            on_preview: None,
        }
    }

    pub fn dragger(mut self, dragger: bool) -> Self { self.dragger = dragger; self }
    pub fn list_type(mut self, list_type: UploadListType) -> Self { self.list_type = list_type; self }
    pub fn picture(mut self) -> Self { self.list_type = UploadListType::Picture; self }
    pub fn picture_card(mut self) -> Self { self.list_type = UploadListType::PictureCard; self }
    pub fn picture_circle(mut self) -> Self { self.list_type = UploadListType::PictureCircle; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    pub fn button_text(mut self, label: impl Into<String>) -> Self { self.button_text = Some(label.into()); self }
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

    pub fn on_preview<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_preview = Some(Rc::new(move |s: rune::StateAccess<'_>, uid, tx| {
            f(s.downcast::<S>(), uid, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();
        let controlled = self.on_trigger.is_some() || self.on_remove.is_some();
        let files = if controlled {
            self.files
        } else {
            store
                .get::<UploadUiState>(scope, &self.key)
                .and_then(|st| st.files)
                .unwrap_or(self.files)
        };

        let max_c = self.max_count;
        let is_card = matches!(self.list_type, UploadListType::PictureCard | UploadListType::PictureCircle);
        let init_files = files.clone();
        let k_trig = self.key.clone();
        let dialog_title = self
            .button_text
            .clone()
            .or_else(|| self.title.clone())
            .unwrap_or_else(|| {
                if self.dragger {
                    locale.upload.dragger_title.clone()
                } else if is_card {
                    locale.upload.upload_text.clone()
                } else {
                    locale.upload.click_to_upload.clone()
                }
            });
        let trigger_h = if let Some(h) = self.on_trigger {
            Some(h)
        } else if !controlled {
            let host: Rc<dyn DesktopHost> = Rc::clone(cx.host());
            let st_trig = store.clone();
            let sc_trig = scope.to_owned();
            let opts = FileDialogOptions::new()
                .title(dialog_title)
                .multiple(max_c != Some(1));
            Some(rune::TxHandler::from_erased(move |_, tx| {
                let picked = host.pick_files(&opts);
                if picked.is_empty() {
                    return;
                }
                let _ = st_trig.update::<UploadUiState>(&sc_trig, &k_trig, UploadUiState::default, |st| {
                    let next_seq = &mut st.next_seq;
                    let list = st.files.get_or_insert_with(|| init_files.clone());
                    if max_c == Some(1) {
                        if let Some(path) = picked.into_iter().next() {
                            let uid = next_unique_uid(next_seq, list);
                            *list = vec![UploadFile {
                                uid,
                                name: path_display_name(&path),
                                status: UploadStatus::Done,
                            }];
                        }
                    } else {
                        for path in picked {
                            if max_c.is_some_and(|mc| list.len() >= mc) {
                                break;
                            }
                            let uid = next_unique_uid(next_seq, list);
                            list.push(UploadFile {
                                uid,
                                name: path_display_name(&path),
                                status: UploadStatus::Done,
                            });
                        }
                    }
                });
                tx.instant();
            }))
        } else {
            None
        };

        let init_rem = files.clone();
        let k_rem = self.key.clone();
        let remove_h: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>> = if let Some(h) = self.on_remove {
            Some(h)
        } else if !controlled {
            let st_rem = store.clone();
            let sc_rem = scope.to_owned();
            Some(Rc::new(move |_, uid: &str, _| {
                let _ = st_rem.update::<UploadUiState>(&sc_rem, &k_rem, UploadUiState::default, |st| {
                    let list = st.files.get_or_insert_with(|| init_rem.clone());
                    list.retain(|f| f.uid != uid);
                });
            }))
        } else {
            None
        };

        // Official Ant Design picture-card / picture-circle (`pictureCardSize = controlHeightLG * 2.55 = 102px`)
        if is_card {
            let card_sz = (theme.control_height_lg * 2.55).round();
            let card_r = if self.list_type == UploadListType::PictureCircle {
                card_sz * 0.5
            } else {
                theme.border_radius_lg
            };
            let mut grid = row().key(self.key.clone()).w_full().flex_wrap().gap(8.0).center_y();

            for file in &files {
                let is_err = file.status == UploadStatus::Error;
                let is_up = matches!(file.status, UploadStatus::Uploading(_));
                let border_c = if is_err { theme.error.base } else { theme.color_border };
                let mut tile = el()
                    .key(format!("{}/file-{}", self.key, file.uid))
                    .w(card_sz)
                    .h(card_sz)
                    .padding(8.0)
                    .radius(card_r)
                    .fill(if is_up { theme.color_fill_alter } else { theme.color_bg_container })
                    .border(1.0, border_c)
                    .border_layout()
                    .clip_rounded(card_r)
                    .center();
                if is_up {
                    tile = tile.border_dash(4.0, 3.0);
                }

                if let UploadStatus::Uploading(pct) = file.status {
                    let frac = (pct.min(100) as f32) / 100.0;
                    tile = tile.child(
                        col().w_full().center().gap(8.0)
                            .child(text(locale.upload.uploading.clone()).font(theme.font_sm()).color(theme.color_text_tertiary))
                            .child(
                                row().w_full().h(2.0).radius(1.0).fill(theme.color_fill_secondary)
                                    .child(el().w(0.0).grow(frac).h(2.0).radius(1.0).fill(theme.primary.base))
                                    .child(el().w(0.0).grow(1.0 - frac).h(2.0)),
                            ),
                    );
                } else {
                    let thumb_bg = if is_err { theme.error.bg } else { theme.primary.bg };
                    let thumb_ic = if is_err { theme.error.base } else { theme.primary.base };
                    let inner_r = if self.list_type == UploadListType::PictureCircle {
                        (card_sz - 16.0) * 0.5
                    } else {
                        theme.border_radius
                    };
                    let inner = col()
                        .w_full().h_full().radius(inner_r).fill(thumb_bg).center().gap(4.0).px(4.0)
                        .child(AntIcon::new(&crate::icons::PICTURE).size(24.0).color(thumb_ic).build(cx))
                        .child(
                            text(file.name.clone()).w_full().truncate()
                                .font(theme.font_sm())
                                .color(if is_err { theme.error.base } else { theme.color_text_secondary }),
                        );
                    tile = tile.hover_group_pointer().child(inner);

                    let mut actions = row()
                        .pin(Some(8.0), Some(8.0), Some(8.0), Some(8.0))
                        .radius(inner_r)
                        .fill(theme.color_bg_mask)
                        .center()
                        .gap(10.0)
                        .group_opacity(0.0, 1.0);
                    if !is_err && let Some(prev) = self.on_preview.clone() {
                        let uid = file.uid.clone();
                        actions = actions.child(
                            el().key(format!("{}/preview-{}", self.key, file.uid)).role("button").label(locale.upload.preview_file.clone())
                                .w(24.0).h(24.0).center().cursor(Cursor::Pointer).keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |s, tx| prev(s, &uid, tx)))
                                .child(AntIcon::new(&crate::icons::EYE).size(15.0).color(Color::WHITE).build(cx)),
                        );
                    }
                    if let Some(rem) = remove_h.clone() {
                        let uid = file.uid.clone();
                        actions = actions.child(
                            el().key(format!("{}/del-{}", self.key, file.uid)).role("button").label(locale.upload.remove_file.clone())
                                .w(24.0).h(24.0).center().cursor(Cursor::Pointer).keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                                .child(AntIcon::new(&crate::icons::DELETE).size(15.0).color(rgba(255, 255, 255, 0.92)).build(cx)),
                        );
                    }
                    tile = tile.child(actions);
                }
                grid = grid.child(tile);
            }

            let show_add = max_c.is_none_or(|mc| files.len() < mc);
            if show_add {
                let lbl = self.button_text.unwrap_or_else(|| locale.upload.upload_text.clone());
                let fg = if self.disabled { theme.color_text_disabled } else { theme.color_text };
                let mut add_tile = col()
                    .key(format!("{}/card-trigger", self.key))
                    .role("button")
                    .label(lbl.clone())
                    .w(card_sz)
                    .h(card_sz)
                    .radius(card_r)
                    .fill(theme.color_fill_alter)
                    .border(1.0, theme.color_border)
                    .border_dash(4.0, 3.0)
                    .border_layout()
                    .center()
                    .gap(6.0)
                    .focusable(!self.disabled)
                    .keyboard_focus_only()
                    .child(AntIcon::new(&crate::icons::PLUS).size(16.0).color(fg).build(cx))
                    .child(text(lbl).font(theme.font_base()).color(fg));
                if !self.disabled {
                    add_tile = add_tile.hover_border(theme.primary.base).cursor(Cursor::Pointer);
                    if let Some(h) = trigger_h {
                        add_tile = add_tile.on_press(h);
                    }
                } else {
                    add_tile = add_tile.disabled(true).cursor(Cursor::NotAllowed);
                }
                grid = grid.child(add_tile);
            }
            return grid;
        }

        // Standard Click Button or Dragger Trigger
        let trigger = if self.dragger {
            let drag_title = self
                .title
                .unwrap_or_else(|| locale.upload.dragger_title.clone());
            let drag_hint = self
                .hint
                .unwrap_or_else(|| locale.upload.dragger_hint.clone());
            let (icon_c, title_c, hint_c) = if self.disabled {
                (theme.color_text_disabled, theme.color_text_disabled, theme.color_text_disabled)
            } else {
                (theme.primary.base, theme.color_text, theme.color_text_tertiary)
            };
            let mut zone = col()
                .key(format!("{}/dragger", self.key))
                .role("button")
                .label(drag_title.clone())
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
                        .child(AntIcon::new(&crate::icons::INBOX).size(48.0).color(icon_c).build(cx)),
                )
                .child(text(drag_title).font(theme.font_lg()).color(title_c))
                .child(text(drag_hint).font(theme.font_base()).color(hint_c).wrap());
            if !self.disabled {
                zone = zone.hover_border(theme.primary.hover).cursor(Cursor::Pointer);
                if let Some(h) = trigger_h {
                    zone = zone.on_press(h);
                }
            } else {
                zone = zone.disabled(true).cursor(Cursor::NotAllowed);
            }
            zone
        } else {
            let btn_lbl = self
                .button_text
                .unwrap_or_else(|| locale.upload.click_to_upload.clone());
            let mut btn = Button::new(btn_lbl)
                .key(format!("{}/btn", self.key))
                .icon(&crate::icons::UPLOAD)
                .disabled(self.disabled);
            if !self.disabled && let Some(h) = trigger_h {
                btn = btn.on_press_handler(h);
            }
            btn.build(cx)
        };

        let has_files = !files.is_empty();
        let is_picture = self.list_type == UploadListType::Picture;
        let mut list = col().w_full().gap(if is_picture { 8.0 } else { 4.0 });

        for file in files {
            let is_err = file.status == UploadStatus::Error;
            let (fg, icon_c) = if is_err {
                (theme.error.base, theme.error.base)
            } else {
                (theme.color_text, theme.color_text_tertiary)
            };

            if is_picture {
                let is_up = matches!(file.status, UploadStatus::Uploading(_));
                let thumb = el()
                    .w(48.0).h(48.0).radius(theme.border_radius_sm).center()
                    .fill(if is_err { theme.error.bg } else { theme.primary.bg })
                    .child(AntIcon::new(if is_up { &crate::icons::LOADING } else { &crate::icons::PICTURE })
                        .size(22.0)
                        .color(if is_err { theme.error.base } else { theme.primary.base })
                        .spin(is_up)
                        .build(cx));
                let mut mid = col().grow(1.0).min_w(0.0).gap(4.0)
                    .child(text(file.name).truncate().font(theme.font_base()).color(fg));
                if let UploadStatus::Uploading(pct) = file.status {
                    let frac = (pct.min(100) as f32) / 100.0;
                    mid = mid.child(
                        row().w_full().h(2.0).radius(1.0).fill(theme.color_fill_secondary)
                            .child(el().w(0.0).grow(frac).h(2.0).radius(1.0).fill(theme.primary.base))
                            .child(el().w(0.0).grow(1.0 - frac).h(2.0)),
                    );
                }
                let mut card_row = row()
                    .key(format!("{}/file-{}", self.key, file.uid))
                    .w_full().h(66.0).padding(8.0).gap(10.0).center_y()
                    .radius(theme.border_radius_lg).fill(theme.color_bg_container)
                    .border(1.0, if is_err { theme.error.base } else { theme.color_border })
                    .border_layout()
                    .child(thumb)
                    .child(mid);
                if is_up { card_row = card_row.border_dash(4.0, 3.0); }
                if let Some(rem) = remove_h.clone() {
                    let uid = file.uid.clone();
                    card_row = card_row.child(
                        el().key(format!("{}/del-{}", self.key, file.uid)).role("button").label(locale.upload.remove_file.clone())
                            .w(22.0).h(22.0).center().radius(theme.border_radius_sm)
                            .hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
                            .on_press(rune::TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                            .child(AntIcon::new(&crate::icons::DELETE).size(14.0).color(icon_c).build(cx)),
                    );
                }
                list = list.child(card_row);
                continue;
            }

            let lead_icon = match file.status {
                UploadStatus::Uploading(_) => AntIcon::new(&crate::icons::LOADING)
                    .size(14.0)
                    .color(theme.color_text_tertiary)
                    .spin(true)
                    .build(cx),
                UploadStatus::Done | UploadStatus::Error => AntIcon::new(&crate::icons::PAPER_CLIP)
                    .size(14.0)
                    .color(icon_c)
                    .build(cx),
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
            if let Some(rem) = remove_h.clone() {
                let uid = file.uid.clone();
                let del_c = if is_err { theme.error.base } else { theme.color_text_tertiary };
                let mut del = el()
                    .key(format!("{}/del-{}", self.key, file.uid))
                    .role("button")
                    .label(locale.upload.remove_file.clone())
                    .w(20.0)
                    .h(20.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .hover_fill(theme.color_fill_secondary)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                    .child(AntIcon::new(&crate::icons::DELETE).size(13.0).color(del_c).build(cx));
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
