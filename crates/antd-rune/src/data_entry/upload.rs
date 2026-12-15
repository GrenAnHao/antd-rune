//! Ant Design `Upload` (`Data Entry`): click button, `Dragger` drop zone with drag-over active
//! states, `directory` mode (`cx.host().pick_folder`), clipboard `pastable` upload, `accept` /
//! `before_upload` / `transform_name` / `manual` upload, `text` / `picture` / `picture-card` /
//! `picture-circle` / `avatar` (`show_upload_list(false)`), preview & crop `Modal`, custom
//! progress/action icons (`UploadShowListConfig` / `UploadProgressConfig`), and `UploadPart`.

#[path = "upload_card.rs"]
pub mod upload_card;
#[path = "upload_list.rs"]
pub mod upload_list;
#[path = "upload_parts.rs"]
pub mod upload_parts;

pub use upload_parts::{
    UploadFile, UploadFilePart, UploadListType, UploadPart, UploadProgressConfig,
    UploadShowListConfig, UploadStatus,
};

use std::path::PathBuf;
use std::rc::Rc;

use rune::{
    Cursor, El, InputPasteHandler, Key, KeyEvent, KeyHandler, Tx, TxHandler, col, el, row, text,
};

use upload_card::{CardUploadCfg, render_picture_card_upload};
use upload_list::{ListUploadCfg, render_upload_file_list};
use upload_parts::{
    UploadPreviewState, UploadUiState, matches_accept, next_unique_uid, path_display_name,
    push_preview_modal,
};

use crate::context::UiCtx;
use crate::general::Button;
use crate::host::{DesktopHost, FileDialogOptions};
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

/// Ant Design `Upload` supporting button, `Dragger`, `directory`, `pastable`, `avatar` mode,
/// `accept` / `before_upload`, preview/crop `Modal`, custom icons/progress, and uncontrolled fallback.
pub struct Upload {
    key: String,
    dragger: bool,
    list_type: UploadListType,
    disabled: bool,
    directory: bool,
    pastable: bool,
    manual: bool,
    crop_image: bool,
    drag_over: bool,
    show_upload_list: bool,
    show_list_config: UploadShowListConfig,
    progress_config: Option<UploadProgressConfig>,
    accept: Option<String>,
    max_count: Option<usize>,
    button_text: Option<String>,
    title: Option<String>,
    hint: Option<String>,
    files: Vec<UploadFile>,
    before_upload: Option<Rc<dyn Fn(&str) -> Result<(), String>>>,
    transform_name: Option<Rc<dyn Fn(&str) -> String>>,
    on_trigger: Option<TxHandler>,
    on_remove: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_preview: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_download: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    on_start_upload: Option<TxHandler>,
    parts: PartModifiers<UploadPart>,
}

impl Upload {
    pub fn new(key: impl Into<String>, files: Vec<UploadFile>) -> Self {
        Self {
            key: key.into(),
            dragger: false,
            list_type: UploadListType::Text,
            disabled: false,
            directory: false,
            pastable: false,
            manual: false,
            crop_image: false,
            drag_over: false,
            show_upload_list: true,
            show_list_config: UploadShowListConfig::default(),
            progress_config: None,
            accept: None,
            max_count: None,
            button_text: None,
            title: None,
            hint: None,
            files,
            before_upload: None,
            transform_name: None,
            on_trigger: None,
            on_remove: None,
            on_preview: None,
            on_download: None,
            on_start_upload: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn dragger(mut self, dragger: bool) -> Self { self.dragger = dragger; self }
    pub fn list_type(mut self, list_type: UploadListType) -> Self { self.list_type = list_type; self }
    pub fn picture(mut self) -> Self { self.list_type = UploadListType::Picture; self }
    pub fn picture_card(mut self) -> Self { self.list_type = UploadListType::PictureCard; self }
    pub fn picture_circle(mut self) -> Self { self.list_type = UploadListType::PictureCircle; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    /// Uploads folders via `cx.host().pick_folder` (`upload/demo/directory.tsx`).
    pub fn directory(mut self, directory: bool) -> Self { self.directory = directory; self }
    /// Accepts `Ctrl/Cmd+V` clipboard paste uploads (`upload/demo/paste.tsx`).
    pub fn pastable(mut self, pastable: bool) -> Self { self.pastable = pastable; self }
    /// Queues picked files with `Uploading(0)` until manual start (`upload/demo/upload-manually.tsx`).
    pub fn manual(mut self, manual: bool) -> Self { self.manual = manual; self }
    /// Enables image crop controls inside the built-in preview `Modal` (`upload/demo/crop-image.tsx`).
    pub fn crop_image(mut self, crop: bool) -> Self { self.crop_image = crop; self }
    /// Forces active drag-over visual border/tint on the drop zone.
    pub fn drag_over(mut self, active: bool) -> Self { self.drag_over = active; self }
    /// Controls file list visibility (`false` renders `avatar` single-tile upload inside `picture-card`/`picture-circle`).
    pub fn show_upload_list(mut self, show: bool) -> Self { self.show_upload_list = show; self }
    pub fn show_upload_list_config(mut self, cfg: UploadShowListConfig) -> Self {
        self.show_upload_list = true;
        self.show_list_config = cfg;
        self
    }
    pub fn progress_config(mut self, cfg: UploadProgressConfig) -> Self {
        self.progress_config = Some(cfg);
        self
    }
    pub fn accept(mut self, accept: impl Into<String>) -> Self { self.accept = Some(accept.into()); self }
    pub fn max_count(mut self, max: usize) -> Self { self.max_count = Some(max.max(1)); self }
    pub fn button_text(mut self, label: impl Into<String>) -> Self { self.button_text = Some(label.into()); self }
    pub fn title(mut self, title: impl Into<String>) -> Self { self.title = Some(title.into()); self }
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }

    pub fn before_upload(mut self, f: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        self.before_upload = Some(Rc::new(f));
        self
    }
    pub fn transform_name(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.transform_name = Some(Rc::new(f));
        self
    }

    pub fn on_trigger<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_trigger = Some(TxHandler::new(f));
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
    pub fn on_download<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_download = Some(Rc::new(move |s: rune::StateAccess<'_>, uid, tx| {
            f(s.downcast::<S>(), uid, tx);
        }));
        self
    }
    pub fn on_start_upload<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_start_upload = Some(TxHandler::new(f));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<UploadPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(mut self, part: UploadPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store();
        let scope = cx.scope();

        let ui_state = store
            .get::<UploadUiState>(scope, &self.key)
            .unwrap_or_default();
        if let Some(ref preview) = ui_state.preview {
            push_preview_modal(cx, &self.key, self.crop_image, preview);
        }

        let controlled = self.on_trigger.is_some() || self.on_remove.is_some();
        let files = if controlled {
            self.files
        } else {
            ui_state.files.unwrap_or(self.files)
        };

        let max_c = self.max_count;
        let is_card = matches!(
            self.list_type,
            UploadListType::PictureCard | UploadListType::PictureCircle
        );
        let init_files = files.clone();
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

        let accept_opt = self.accept.clone();
        let before_fn = self.before_upload.clone();
        let transform_fn = self.transform_name.clone();
        let manual_mode = self.manual;
        let add_names_to_store = {
            let st_a = store.clone();
            let sc_a = scope.to_owned();
            let k_a = self.key.clone();
            let init_a = init_files.clone();
            let crop_on = self.crop_image;
            Rc::new(move |raw_names: Vec<String>, trigger_key: &str, tx: &mut Tx| {
                if raw_names.is_empty() {
                    return;
                }
                let trig_k = trigger_key.to_owned();
                let _ = st_a.update::<UploadUiState>(&sc_a, &k_a, UploadUiState::default, |st| {
                    st.notice = None;
                    let next_seq = &mut st.next_seq;
                    let list = st.files.get_or_insert_with(|| init_a.clone());
                    let mut last_added: Option<(String, String)> = None;
                    for raw_name in raw_names {
                        if let Some(ref acc) = accept_opt
                            && !matches_accept(&raw_name, acc)
                        {
                            st.notice =
                                Some(format!("{raw_name} does not match accepted type ({acc})"));
                            continue;
                        }
                        if let Some(ref bf) = before_fn
                            && let Err(msg) = bf(&raw_name)
                        {
                            st.notice = Some(msg);
                            continue;
                        }
                        let final_name = transform_fn
                            .as_ref()
                            .map_or_else(|| raw_name.clone(), |tf| tf(&raw_name));
                        let status = if manual_mode {
                            UploadStatus::Uploading(0)
                        } else {
                            UploadStatus::Done
                        };
                        let uid = next_unique_uid(next_seq, list);
                        let item = UploadFile {
                            uid: uid.clone(),
                            name: final_name.clone(),
                            status,
                        };
                        if max_c == Some(1) {
                            *list = vec![item];
                            last_added = Some((uid, final_name));
                            break;
                        }
                        if max_c.is_some_and(|mc| list.len() >= mc) {
                            break;
                        }
                        list.push(item);
                        last_added = Some((uid, final_name));
                    }
                    if crop_on && let Some((uid, name)) = last_added {
                        st.preview = Some(UploadPreviewState {
                            uid,
                            name,
                            trigger_key: trig_k.clone(),
                            zoom: 1.0,
                            rotation_deg: 0.0,
                            aspect: "1:1".to_owned(),
                        });
                    }
                });
                tx.instant();
            })
        };

        let trigger_btn_key = if is_card {
            format!("{}/card-trigger", self.key)
        } else if self.dragger {
            format!("{}/dragger", self.key)
        } else {
            format!("{}/btn", self.key)
        };

        let trigger_h = if let Some(h) = self.on_trigger {
            Some(h)
        } else if !controlled {
            let host: Rc<dyn DesktopHost> = Rc::clone(cx.host());
            let opts = FileDialogOptions::new()
                .title(dialog_title)
                .multiple(max_c != Some(1));
            let is_dir = self.directory;
            let adder = add_names_to_store.clone();
            let tk = trigger_btn_key.clone();
            Some(TxHandler::from_erased(move |_, tx| {
                let names: Vec<String> = if is_dir {
                    match host.pick_folder(&opts) {
                        Some(folder) => collect_folder_names(&folder),
                        None => Vec::new(),
                    }
                } else {
                    host.pick_files(&opts)
                        .into_iter()
                        .map(|p| path_display_name(&p))
                        .collect()
                };
                adder(names, &tk, tx);
            }))
        } else {
            None
        };

        let init_rem = files.clone();
        let k_rem = self.key.clone();
        let remove_h: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>> =
            if let Some(h) = self.on_remove {
                Some(h)
            } else if !controlled {
                let st_rem = store.clone();
                let sc_rem = scope.to_owned();
                Some(Rc::new(move |_, uid: &str, _| {
                    let _ = st_rem.update::<UploadUiState>(
                        &sc_rem,
                        &k_rem,
                        UploadUiState::default,
                        |st| {
                            let list = st.files.get_or_insert_with(|| init_rem.clone());
                            list.retain(|f| f.uid != uid);
                        },
                    );
                }))
            } else {
                None
            };

        let preview_h: Rc<dyn Fn(rune::StateAccess<'_>, &str, &str, &str, &mut Tx)> =
            if let Some(h) = self.on_preview {
                Rc::new(move |s, uid, _, _, tx| h(s, uid, tx))
            } else {
                let st_pv = store.clone();
                let sc_pv = scope.to_owned();
                let k_pv = self.key.clone();
                Rc::new(move |_, uid: &str, name: &str, trig_k: &str, tx| {
                    let _ = st_pv.update::<UploadUiState>(
                        &sc_pv,
                        &k_pv,
                        UploadUiState::default,
                        |st| {
                            st.preview = Some(UploadPreviewState {
                                uid: uid.to_owned(),
                                name: name.to_owned(),
                                trigger_key: trig_k.to_owned(),
                                zoom: 1.0,
                                rotation_deg: 0.0,
                                aspect: "1:1".to_owned(),
                            });
                        },
                    );
                    tx.instant();
                })
            };

        let paste_adder = add_names_to_store;
        let paste_host = Rc::clone(cx.host());
        let paste_tk = trigger_btn_key.clone();
        let attach_paste = |el_in: El| -> El {
            if !self.pastable || self.disabled {
                return el_in;
            }
            let a1 = paste_adder.clone();
            let tk1 = paste_tk.clone();
            let a2 = paste_adder.clone();
            let h2 = paste_host.clone();
            let tk2 = paste_tk.clone();
            el_in
                .focus_on_press()
                .on_input_paste_handler(InputPasteHandler::from_erased(move |_, content, tx| {
                    let raw = content.text().trim();
                    let name = if raw.is_empty() {
                        "pasted-image.png".to_owned()
                    } else {
                        raw.lines().next().unwrap_or("pasted-image.png").to_owned()
                    };
                    a1(vec![name], &tk1, tx);
                    true
                }))
                .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
                    if (ev.mods.ctrl || ev.mods.cmd)
                        && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("v"))
                        && let Some(clip) = h2.read_clipboard_text()
                    {
                        let trimmed = clip.trim();
                        if !trimmed.is_empty() {
                            let name = trimmed.lines().next().unwrap_or("pasted-file.png").to_owned();
                            a2(vec![name], &tk2, tx);
                            return true;
                        }
                    }
                    false
                }))
        };

        if is_card {
            return render_picture_card_upload(
                cx,
                CardUploadCfg {
                    key: &self.key,
                    trigger_btn_key: &trigger_btn_key,
                    list_type: self.list_type,
                    disabled: self.disabled,
                    show_upload_list: self.show_upload_list,
                    show_list_config: &self.show_list_config,
                    progress_config: self.progress_config.as_ref(),
                    max_count: max_c,
                    button_text: self.button_text.as_deref(),
                    files: &files,
                    trigger_h,
                    remove_h,
                    preview_h,
                    parts: &self.parts,
                },
                attach_paste,
            );
        }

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
            let is_active = !self.disabled && (self.drag_over || ui_state.drag_over);
            let st_hv = store.clone();
            let sc_hv = scope.to_owned();
            let k_hv = self.key.clone();
            let mut zone = col()
                .key(trigger_btn_key)
                .role("button")
                .label(drag_title.clone())
                .w_full()
                .py(20.0)
                .px(16.0)
                .center()
                .gap(4.0)
                .radius(theme.border_radius_lg)
                .fill(if is_active {
                    theme.primary.bg
                } else {
                    theme.color_fill_alter
                })
                .border(
                    if is_active { 1.5 } else { 1.0 },
                    if is_active { theme.primary.base } else { theme.color_border },
                )
                .border_dash(5.0, 4.0)
                .border_layout()
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(
                    el().pb(12.0).child(
                        AntIcon::new(&crate::icons::INBOX)
                            .size(48.0)
                            .color(icon_c)
                            .build(cx),
                    ),
                )
                .child(text(drag_title).font(theme.font_lg()).color(title_c))
                .child(text(drag_hint).font(theme.font_base()).color(hint_c).wrap());
            if !self.disabled {
                zone = zone
                    .hover_border(theme.primary.hover)
                    .cursor(Cursor::Pointer)
                    .on_hover_change_any(move |hovered, tx| {
                        let _ = st_hv.update::<UploadUiState>(
                            &sc_hv,
                            &k_hv,
                            UploadUiState::default,
                            |s| {
                                s.drag_over = hovered;
                            },
                        );
                        tx.instant();
                    });
                if let Some(h) = trigger_h {
                    zone = zone.on_press(h);
                }
            } else {
                zone = zone.disabled(true).cursor(Cursor::NotAllowed);
            }
            let zone = attach_paste(zone);
            self.parts.apply_part(UploadPart::Dragger, zone, theme)
        } else {
            let btn_lbl = self
                .button_text
                .unwrap_or_else(|| locale.upload.click_to_upload.clone());
            let mut btn = Button::new(btn_lbl)
                .key(trigger_btn_key)
                .icon(if self.directory {
                    &crate::icons::FOLDER_OPEN
                } else {
                    &crate::icons::UPLOAD
                })
                .disabled(self.disabled);
            if !self.disabled
                && let Some(h) = trigger_h
            {
                btn = btn.on_press_handler(h);
            }
            let btn_el = attach_paste(btn.build(cx));
            self.parts.apply_part(UploadPart::Trigger, btn_el, theme)
        };

        let mut header_row = row()
            .key(format!("{}/header", self.key))
            .w_full()
            .flex_wrap()
            .gap(8.0)
            .center_y()
            .child(trigger);
        if self.manual && !files.is_empty() {
            let has_pending = files
                .iter()
                .any(|f| matches!(f.status, UploadStatus::Uploading(0)));
            let mut start_btn = Button::new("Start Upload")
                .key(format!("{}/start-upload", self.key))
                .primary()
                .disabled(self.disabled || !has_pending);
            if let Some(sh) = self.on_start_upload {
                start_btn = start_btn.on_press_handler(sh);
            } else if !controlled {
                let (st_u, sc_u, k_u) = (store.clone(), scope.to_owned(), self.key.clone());
                let init_u = files.clone();
                start_btn = start_btn.on_press_handler(TxHandler::from_erased(move |_, tx| {
                    let _ = st_u.update::<UploadUiState>(&sc_u, &k_u, UploadUiState::default, |s| {
                        let list = s.files.get_or_insert_with(|| init_u.clone());
                        for f in list.iter_mut() {
                            if matches!(f.status, UploadStatus::Uploading(_)) {
                                f.status = UploadStatus::Done;
                            }
                        }
                    });
                    tx.instant();
                }));
            }
            header_row = header_row.child(start_btn.build(cx));
        }

        let has_files = !files.is_empty() && self.show_upload_list;
        let list = render_upload_file_list(
            cx,
            ListUploadCfg {
                key: &self.key,
                list_type: self.list_type,
                show_upload_list: self.show_upload_list,
                show_list_config: &self.show_list_config,
                progress_config: self.progress_config.as_ref(),
                files: &files,
                remove_h,
                preview_h,
                on_download: self.on_download,
                parts: &self.parts,
            },
        )
        .key(format!("{}/list", self.key));

        let notice_key = format!("{}/notice", self.key);
        let mut root = col()
            .key(self.key)
            .w_full()
            .gap(8.0)
            .items_start()
            .child(header_row);
        if let Some(notice) = ui_state.notice {
            root = root.child(
                text(notice)
                    .key(notice_key)
                    .font(theme.font_sm())
                    .color(theme.error.base),
            );
        }
        if has_files {
            root = root.child(self.parts.apply_part(UploadPart::FileList, list, theme));
        }
        let root = self.parts.apply_part(UploadPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

fn collect_folder_names(folder: &std::path::Path) -> Vec<String> {
    let base = path_display_name(folder);
    if folder.is_dir()
        && let Ok(entries) = std::fs::read_dir(folder)
    {
        let mut names = Vec::new();
        for ent in entries.flatten().take(40) {
            let p: PathBuf = ent.path();
            if p.is_file() {
                names.push(format!("{base}/{}", path_display_name(&p)));
            }
        }
        if !names.is_empty() {
            return names;
        }
    }
    vec![base]
}
