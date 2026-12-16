//! Ant Design `Upload` (`Data Entry`): click button, `Dragger` drop zone with drag-over active
//! states, `directory` mode (`cx.host().pick_folder`), clipboard `pastable` upload, `accept` /
//! `before_upload` / `transform_name` / `manual` upload, `text` / `picture` / `picture-card` /
//! `picture-circle` / `avatar` (`show_upload_list(false)`), preview & crop `Modal`, custom
//! progress/action icons (`UploadShowListConfig` / `UploadProgressConfig`), and `UploadPart`.

#[path = "upload_card.rs"]
pub mod upload_card;
#[path = "upload_ingest.rs"]
mod upload_ingest;
#[path = "upload_list.rs"]
pub mod upload_list;
#[path = "upload_parts.rs"]
pub mod upload_parts;

pub use upload_parts::{
    UploadFile, UploadFilePart, UploadListType, UploadPart, UploadProgressConfig,
    UploadShowListConfig, UploadStatus,
};

use std::rc::Rc;

use rune::{Cursor, El, Tx, TxHandler, col, el, row, text};

use upload_card::{CardUploadCfg, render_picture_card_upload};
use upload_ingest::{
    AcceptFilterFn, DropAttachCfg, DropWireFn, IngestCfg, OnChangeFn, TransformNameFn,
    attach_upload_drop, attach_upload_paste, build_ingest_fn, clipboard_to_items,
};
use upload_list::{ListUploadCfg, render_upload_file_list};
use upload_parts::{
    DragHoverKind, IngestItem, UploadPreviewState, UploadUiState, accept_to_extensions,
    build_file_filter, collect_folder_entries, make_upload_drop_wire, path_display_name,
    push_preview_modal,
};

use crate::context::UiCtx;
use crate::general::Button;
use crate::host::{ClipboardData, DesktopHost, FileDialogOptions, HostState};
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;

/// Ant Design `Upload` supporting button, `Dragger`, `directory`, `pastable`, `avatar` mode,
/// real OS file/folder dialogs, drag-and-drop, clipboard paste, `accept` / `before_upload`,
/// GPU image thumbnails, preview/crop `Modal`, custom icons/progress, and uncontrolled fallback.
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
    button_primary: bool,
    title: Option<String>,
    hint: Option<String>,
    files: Vec<UploadFile>,
    before_upload: Option<AcceptFilterFn>,
    transform_name: Option<TransformNameFn>,
    on_trigger: Option<TxHandler>,
    on_change: Option<OnChangeFn>,
    drop_wire: Option<DropWireFn>,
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
            button_primary: false,
            title: None,
            hint: None,
            files,
            before_upload: None,
            transform_name: None,
            on_trigger: None,
            on_change: None,
            drop_wire: None,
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
    pub fn button_primary(mut self, primary: bool) -> Self { self.button_primary = primary; self }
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
    /// Controlled callback invoked with the updated file list after file pick, drop, paste,
    /// removal, or manual start.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[UploadFile], &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |state, files, tx| {
            if let Some(s) = state.cast::<S>() {
                f(s, files, tx);
            }
        }));
        self
    }
    /// Binds typed Rune file-drop listeners directly onto this `Upload` element (useful in
    /// headless drop tests without `RuneNativeHost`).
    pub fn for_state<S: 'static>(mut self) -> Self {
        self.drop_wire = Some(make_upload_drop_wire::<S>());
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

        let controlled = self.on_trigger.is_some() || self.on_change.is_some();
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

        let host_rc: Rc<dyn DesktopHost> = Rc::clone(cx.host());
        let on_chg_cb = self.on_change.clone();
        let ingest_items = build_ingest_fn(IngestCfg {
            store: store.clone(),
            scope: scope.to_owned(),
            key: self.key.clone(),
            init_files,
            controlled,
            crop_image: self.crop_image,
            manual: self.manual,
            max_count: max_c,
            accept: self.accept.clone(),
            before_upload: self.before_upload.clone(),
            transform_name: self.transform_name.clone(),
            on_change: on_chg_cb.clone(),
            host: Rc::clone(&host_rc),
        });

        let trigger_btn_key = if is_card {
            format!("{}/card-trigger", self.key)
        } else if self.dragger {
            format!("{}/dragger", self.key)
        } else {
            format!("{}/btn", self.key)
        };

        let trigger_h = if let Some(h) = self.on_trigger {
            Some(h)
        } else {
            let mut opts = FileDialogOptions::new()
                .title(dialog_title)
                .multiple(max_c != Some(1));
            if !self.directory
                && let Some(filter) = self.accept.as_deref().and_then(build_file_filter)
            {
                opts = opts.filter(filter);
            }
            let host_t = Rc::clone(&host_rc);
            let is_dir = self.directory;
            let adder = ingest_items.clone();
            let tk = trigger_btn_key.clone();
            Some(TxHandler::from_erased(move |state, tx| {
                let adder_c = adder.clone();
                let tk_c = tk.clone();
                if is_dir {
                    host_t.request_folder(
                        HostState::Access(state),
                        &opts,
                        tx,
                        Box::new(move |st, opt_dir, tx| {
                            if let Some(folder) = opt_dir {
                                adder_c(st, collect_folder_entries(&folder), &tk_c, tx);
                            }
                        }),
                    );
                } else {
                    host_t.request_files(
                        HostState::Access(state),
                        &opts,
                        tx,
                        Box::new(move |st, paths, tx| {
                            let items = paths
                                .into_iter()
                                .map(|p| IngestItem {
                                    name: path_display_name(&p),
                                    path: Some(p),
                                    png_bytes: None,
                                })
                                .collect();
                            adder_c(st, items, &tk_c, tx);
                        }),
                    );
                }
            }))
        };

        let init_rem = files.clone();
        let k_rem = self.key.clone();
        let remove_h: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>> =
            if controlled && self.on_change.is_none() && self.on_remove.is_none() {
                None
            } else {
                let st_rem = store.clone();
                let sc_rem = scope.to_owned();
                let oc_rem = self.on_change.clone();
                let or_rem = self.on_remove;
                Some(Rc::new(move |mut s: rune::StateAccess<'_>, uid: &str, tx| {
                    let next: Vec<UploadFile> =
                        init_rem.iter().filter(|f| f.uid != uid).cloned().collect();
                    let _ = st_rem.update::<UploadUiState>(
                        &sc_rem,
                        &k_rem,
                        UploadUiState::default,
                        |st| {
                            st.thumbs.remove(uid);
                            st.paths.remove(uid);
                            if !controlled {
                                let list = st.files.get_or_insert_with(|| init_rem.clone());
                                list.retain(|f| f.uid != uid);
                            }
                        },
                    );
                    if let Some(oc) = &oc_rem {
                        oc(HostState::Access(s.reborrow()), &next, tx);
                    }
                    if let Some(or) = &or_rem {
                        or(s, uid, tx);
                    }
                    tx.instant();
                }))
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
                            let pixels = st.thumbs.get(uid).cloned();
                            st.preview = Some(UploadPreviewState {
                                name: name.to_owned(),
                                trigger_key: trig_k.to_owned(),
                                zoom: 1.0,
                                rotation_deg: 0.0,
                                aspect: "1:1".to_owned(),
                                pixels,
                            });
                        },
                    );
                    tx.instant();
                })
            };

        let ingest_clipboard = {
            let ing = ingest_items.clone();
            let tk = trigger_btn_key.clone();
            Rc::new(move |state: HostState<'_>, data: ClipboardData, tx: &mut Tx| {
                let items = clipboard_to_items(&data);
                ing(state, items, &tk, tx);
            })
        };

        if self.pastable && !self.disabled {
            let ic = ingest_clipboard.clone();
            cx.register_paste_handler(move |state, data, tx| {
                ic(state, data.clone(), tx);
            });
        }

        let attach_paste = |el_in: El| -> El {
            if !self.pastable || self.disabled {
                return el_in;
            }
            attach_upload_paste(
                el_in,
                trigger_btn_key.clone(),
                ingest_items.clone(),
                ingest_clipboard.clone(),
                Rc::clone(&host_rc),
            )
        };

        let drop_wire = self.drop_wire;
        let accept_opt_drop = self.accept.clone();
        let accept_exts = accept_opt_drop
            .as_deref()
            .map(accept_to_extensions)
            .unwrap_or_default();
        let attach_drop = |el_in: El| -> El {
            if self.disabled {
                return el_in;
            }
            attach_upload_drop(
                el_in,
                DropAttachCfg {
                    store: store.clone(),
                    scope: scope.to_owned(),
                    key: self.key.clone(),
                    trigger_btn_key: trigger_btn_key.clone(),
                    directory: self.directory,
                    accept: accept_opt_drop.clone(),
                    accept_exts: accept_exts.clone(),
                    drop_wire: drop_wire.clone(),
                    ingest: ingest_items.clone(),
                    host: Rc::clone(&host_rc),
                },
            )
        };

        let drag_hover = if self.disabled {
            DragHoverKind::None
        } else if self.drag_over {
            DragHoverKind::Accepted
        } else {
            ui_state.drag_hover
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
                    thumbs: &ui_state.thumbs,
                    drag_hover,
                    notice: ui_state.notice.as_deref(),
                    trigger_h,
                    remove_h,
                    preview_h,
                    parts: &self.parts,
                },
                attach_paste,
                attach_drop,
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
            let (bw, bc, fill_c) = match drag_hover {
                DragHoverKind::Accepted => (1.5, theme.primary.base, theme.primary.bg),
                DragHoverKind::Rejected => (1.5, theme.error.base, theme.error.bg),
                DragHoverKind::None => (1.0, theme.color_border, theme.color_fill_alter),
            };
            let mut zone = col()
                .key(trigger_btn_key.clone())
                .role("button")
                .label(drag_title.clone())
                .w_full()
                .min_h(208.0)
                .py(28.0)
                .px(16.0)
                .center()
                .gap(4.0)
                .radius(theme.border_radius_lg)
                .fill(fill_c)
                .border(bw, bc)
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
                zone = zone.hover_border(theme.primary.hover).cursor(Cursor::Pointer);
                if let Some(h) = trigger_h {
                    zone = zone.on_press(h);
                }
                zone = attach_drop(zone);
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
                .key(trigger_btn_key.clone())
                .icon(if self.directory {
                    &crate::icons::FOLDER_OPEN
                } else {
                    &crate::icons::UPLOAD
                })
                .disabled(self.disabled);
            if self.button_primary {
                btn = btn.primary();
            }
            if !self.disabled
                && let Some(h) = trigger_h
            {
                btn = btn.on_press_handler(h);
            }
            let mut btn_el = attach_paste(btn.build(cx));
            if !self.disabled {
                btn_el = attach_drop(btn_el);
            }
            self.parts.apply_part(UploadPart::Trigger, btn_el, theme)
        };

        let header_row = row()
            .key(format!("{}/header", self.key))
            .w_full()
            .flex_wrap()
            .gap(8.0)
            .center_y()
            .child(trigger);
        let manual_btn = if self.manual {
            let has_pending = files
                .iter()
                .any(|f| matches!(f.status, UploadStatus::Uploading(0)));
            let mut start_btn = Button::new("Start Upload")
                .key(format!("{}/start-upload", self.key))
                .primary()
                .disabled(self.disabled || !has_pending);
            if let Some(sh) = self.on_start_upload {
                start_btn = start_btn.on_press_handler(sh);
            } else {
                let (st_u, sc_u, k_u) = (store.clone(), scope.to_owned(), self.key.clone());
                let init_u = files.clone();
                let oc_u = on_chg_cb;
                start_btn = start_btn.on_press_handler(TxHandler::from_erased(move |s, tx| {
                    let mut ctrl_done: Option<Vec<UploadFile>> = None;
                    let _ = st_u.update::<UploadUiState>(&sc_u, &k_u, UploadUiState::default, |st| {
                        let mut buf = controlled.then(|| init_u.clone());
                        let list: &mut Vec<UploadFile> = if let Some(ref mut b) = buf {
                            b
                        } else {
                            st.files.get_or_insert_with(|| init_u.clone())
                        };
                        for f in list.iter_mut() {
                            if matches!(f.status, UploadStatus::Uploading(_)) {
                                f.status = UploadStatus::Done;
                            }
                        }
                        ctrl_done = buf;
                    });
                    if let (Some(oc), Some(next)) = (&oc_u, ctrl_done.as_deref()) {
                        oc(HostState::Access(s), next, tx);
                    }
                    tx.instant();
                }));
            }
            Some(start_btn.build(cx))
        } else {
            None
        };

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
                thumbs: &ui_state.thumbs,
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
        if let Some(sb) = manual_btn {
            root = root.child(el().pt(8.0).child(sb));
        }
        let root = self.parts.apply_part(UploadPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
