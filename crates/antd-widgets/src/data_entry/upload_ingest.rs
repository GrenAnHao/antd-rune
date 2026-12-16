//! Shared file ingestion, OS file-drop wiring, and clipboard paste helpers for `Upload`.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use rune::{El, InputPasteHandler, Key, KeyEvent, KeyHandler, Tx};

use super::upload_parts::{
    DragHoverKind, IngestItem, UploadFile, UploadPreviewState, UploadStatus, UploadUiState,
    collect_folder_entries, matches_accept, next_unique_uid, path_display_name,
};
use crate::host::{ClipboardData, DesktopHost, FileDropHooks, HostState};
use crate::store::WidgetStore;

pub(super) type DropWireFn = Rc<dyn Fn(El, FileDropHooks) -> El>;
pub(super) type OnChangeFn = Rc<dyn Fn(HostState<'_>, &[UploadFile], &mut Tx)>;
pub(super) type IngestFn = Rc<dyn Fn(HostState<'_>, Vec<IngestItem>, &str, &mut Tx)>;
pub(super) type AcceptFilterFn = Rc<dyn Fn(&str) -> Result<(), String>>;
pub(super) type TransformNameFn = Rc<dyn Fn(&str) -> String>;

pub(super) struct IngestCfg {
    pub store: WidgetStore,
    pub scope: String,
    pub key: String,
    pub init_files: Vec<UploadFile>,
    pub controlled: bool,
    pub crop_image: bool,
    pub manual: bool,
    pub max_count: Option<usize>,
    pub accept: Option<String>,
    pub before_upload: Option<AcceptFilterFn>,
    pub transform_name: Option<TransformNameFn>,
    pub on_change: Option<OnChangeFn>,
    pub host: Rc<dyn DesktopHost>,
}

pub(super) struct DropAttachCfg {
    pub store: WidgetStore,
    pub scope: String,
    pub key: String,
    pub trigger_btn_key: String,
    pub directory: bool,
    pub accept: Option<String>,
    pub accept_exts: Vec<String>,
    pub drop_wire: Option<DropWireFn>,
    pub ingest: IngestFn,
    pub host: Rc<dyn DesktopHost>,
}

/// Builds a type-erased file ingestion handler shared by picker, drag-drop, and paste triggers.
pub(super) fn build_ingest_fn(cfg: IngestCfg) -> IngestFn {
    let IngestCfg {
        store,
        scope,
        key,
        init_files,
        controlled,
        crop_image,
        manual,
        max_count,
        accept,
        before_upload,
        transform_name,
        on_change,
        host,
    } = cfg;
    Rc::new(
        move |state: HostState<'_>, items: Vec<IngestItem>, trigger_key: &str, tx: &mut Tx| {
            if items.is_empty() {
                return;
            }
            let trig_k = trigger_key.to_owned();
            let mut controlled_next: Option<Vec<UploadFile>> = None;
            let mut changed = false;
            let _ = store.update::<UploadUiState>(&scope, &key, UploadUiState::default, |st| {
                st.notice = None;
                let next_seq = &mut st.next_seq;
                let mut ctrl_buf = controlled.then(|| init_files.clone());
                let list: &mut Vec<UploadFile> = if let Some(ref mut buf) = ctrl_buf {
                    buf
                } else {
                    st.files.get_or_insert_with(|| init_files.clone())
                };
                let mut last_added: Option<(String, String)> = None;
                for item in items {
                    if let Some(ref acc) = accept
                        && !matches_accept(&item.name, acc)
                    {
                        st.notice = Some(format!(
                            "{} does not match accepted type ({acc})",
                            item.name
                        ));
                        continue;
                    }
                    if let Some(ref bf) = before_upload
                        && let Err(msg) = bf(&item.name)
                    {
                        st.notice = Some(msg);
                        continue;
                    }
                    let final_name = transform_name
                        .as_ref()
                        .map_or_else(|| item.name.clone(), |tf| tf(&item.name));
                    let status = if manual {
                        UploadStatus::Uploading(0)
                    } else {
                        UploadStatus::Done
                    };
                    let uid = next_unique_uid(next_seq, list);
                    let px = item
                        .path
                        .as_deref()
                        .and_then(|p| host.load_image_file(p))
                        .or_else(|| {
                            item.png_bytes
                                .as_deref()
                                .and_then(|b| host.load_image_bytes(b))
                        });
                    let upload_item = UploadFile {
                        uid: uid.clone(),
                        name: final_name.clone(),
                        status,
                    };
                    if max_count == Some(1) {
                        for old in list.iter() {
                            st.thumbs.remove(&old.uid);
                            st.paths.remove(&old.uid);
                        }
                        *list = vec![upload_item];
                        if let Some(px) = px {
                            st.thumbs.insert(uid.clone(), px);
                        }
                        if let Some(p) = item.path {
                            st.paths.insert(uid.clone(), p);
                        }
                        last_added = Some((uid, final_name));
                        changed = true;
                        break;
                    }
                    if max_count.is_some_and(|mc| list.len() >= mc) {
                        break;
                    }
                    if let Some(px) = px {
                        st.thumbs.insert(uid.clone(), px);
                    }
                    if let Some(p) = item.path {
                        st.paths.insert(uid.clone(), p);
                    }
                    list.push(upload_item);
                    last_added = Some((uid, final_name));
                    changed = true;
                }
                if crop_image && let Some((uid, name)) = last_added {
                    let pixels = st.thumbs.get(&uid).cloned();
                    st.preview = Some(UploadPreviewState {
                        name,
                        trigger_key: trig_k.clone(),
                        zoom: 1.0,
                        rotation_deg: 0.0,
                        aspect: "1:1".to_owned(),
                        pixels,
                    });
                }
                controlled_next = ctrl_buf;
            });
            if changed
                && let (Some(oc), Some(next_list)) = (&on_change, controlled_next.as_deref())
            {
                oc(state, next_list, tx);
            }
            tx.instant();
        },
    )
}

/// Converts clipboard text/image/file payloads into upload ingestion items.
pub(super) fn clipboard_to_items(data: &ClipboardData) -> Vec<IngestItem> {
    if !data.files.is_empty() {
        return data
            .files
            .iter()
            .map(|p| IngestItem {
                name: path_display_name(p),
                path: Some(p.clone()),
                png_bytes: None,
            })
            .collect();
    }
    if let Some(png) = &data.image_png {
        return vec![IngestItem {
            name: "pasted-image.png".to_owned(),
            path: None,
            png_bytes: Some(png.clone()),
        }];
    }
    if let Some(txt) = &data.text {
        let first = txt.lines().next().unwrap_or("").trim();
        if !first.is_empty() {
            let p = PathBuf::from(first);
            return vec![IngestItem {
                name: first.to_owned(),
                path: p.is_file().then_some(p),
                png_bytes: None,
            }];
        }
    }
    Vec::new()
}

/// Attaches clipboard paste + `Ctrl/Cmd+V` handling to a `pastable` upload trigger.
pub(super) fn attach_upload_paste(
    el_in: El,
    trigger_btn_key: String,
    ingest_items: IngestFn,
    ingest_clipboard: Rc<dyn Fn(HostState<'_>, ClipboardData, &mut Tx)>,
    host: Rc<dyn DesktopHost>,
) -> El {
    let ing_p = ingest_items;
    let tk_p = trigger_btn_key;
    el_in
        .focus_on_press()
        .on_input_paste_handler(InputPasteHandler::from_erased(move |sa, content, tx| {
            let mut items = Vec::new();
            if !content.files().is_empty() {
                for p in content.files() {
                    items.push(IngestItem {
                        name: path_display_name(p),
                        path: Some(p.clone()),
                        png_bytes: None,
                    });
                }
            } else if let Some(img) = content.image() {
                items.push(IngestItem {
                    name: "pasted-image.png".to_owned(),
                    path: None,
                    png_bytes: Some(img.png().to_vec()),
                });
            } else {
                let raw = content.text().trim();
                if !raw.is_empty() {
                    let first = raw.lines().next().unwrap_or("");
                    let p = PathBuf::from(first);
                    items.push(IngestItem {
                        name: first.to_owned(),
                        path: p.is_file().then_some(p),
                        png_bytes: None,
                    });
                }
            }
            if items.is_empty() {
                items.push(IngestItem {
                    name: "pasted-image.png".to_owned(),
                    path: None,
                    png_bytes: None,
                });
            }
            ing_p(HostState::Access(sa), items, &tk_p, tx);
            true
        }))
        .chain_on_key_handler(KeyHandler::from_erased(move |sa, ev: &KeyEvent, tx| {
            if (ev.mods.ctrl || ev.mods.cmd)
                && matches!(&ev.key, Key::Text(t) if t.eq_ignore_ascii_case("v"))
            {
                let ic = ingest_clipboard.clone();
                let handled = Rc::new(Cell::new(false));
                let handled_c = Rc::clone(&handled);
                host.request_clipboard(
                    HostState::Access(sa),
                    tx,
                    Box::new(move |st, data, tx| {
                        if data.text.is_some()
                            || !data.files.is_empty()
                            || data.image_png.is_some()
                        {
                            handled_c.set(true);
                            ic(st, data, tx);
                        }
                    }),
                );
                return handled.get() || host.read_clipboard_text().is_none();
            }
            false
        }))
}

/// Attaches OS file-drop and drag-hover listeners to an upload zone or tile.
pub(super) fn attach_upload_drop(el_in: El, cfg: DropAttachCfg) -> El {
    let DropAttachCfg {
        store,
        scope,
        key,
        trigger_btn_key,
        directory,
        accept,
        accept_exts,
        drop_wire,
        ingest,
        host,
    } = cfg;

    let (st_d, sc_d, k_d, tk_d) = (store.clone(), scope.clone(), key.clone(), trigger_btn_key);
    let on_drop: Rc<dyn Fn(HostState<'_>, &[PathBuf], &mut Tx)> =
        Rc::new(move |state, paths, tx| {
            let _ = st_d.update::<UploadUiState>(&sc_d, &k_d, UploadUiState::default, |s| {
                s.drag_hover = DragHoverKind::None;
            });
            let mut items = Vec::new();
            for p in paths {
                if directory && p.is_dir() {
                    items.extend(collect_folder_entries(p));
                } else {
                    items.push(IngestItem {
                        name: path_display_name(p),
                        path: Some(p.clone()),
                        png_bytes: None,
                    });
                }
            }
            ingest(state, items, &tk_d, tx);
        });

    let (st_r, sc_r, k_r) = (store.clone(), scope.clone(), key.clone());
    let on_rejected: Rc<dyn Fn(HostState<'_>, &[PathBuf], &mut Tx)> =
        Rc::new(move |_, rejected, tx| {
            let names = rejected
                .iter()
                .map(|p| path_display_name(p))
                .collect::<Vec<_>>()
                .join(", ");
            let msg = match &accept {
                Some(acc) => format!("{names} does not match accepted type ({acc})"),
                None => format!("{names} cannot be dropped here"),
            };
            let _ = st_r.update::<UploadUiState>(&sc_r, &k_r, UploadUiState::default, |s| {
                s.drag_hover = DragHoverKind::None;
                s.notice = Some(msg);
            });
            tx.instant();
        });

    let (st_h1, sc_h1, k_h1) = (store.clone(), scope.clone(), key.clone());
    let on_hover: Rc<dyn Fn(HostState<'_>, bool, &mut Tx)> =
        Rc::new(move |_, over, tx| {
            let next = if over {
                DragHoverKind::Accepted
            } else {
                DragHoverKind::None
            };
            let _ = st_h1.update::<UploadUiState>(&sc_h1, &k_h1, UploadUiState::default, |s| {
                s.drag_hover = next;
            });
            tx.instant();
        });

    let (st_h2, sc_h2, k_h2) = (store, scope, key);
    let on_rejected_hover: Rc<dyn Fn(HostState<'_>, bool, &mut Tx)> =
        Rc::new(move |_, over, tx| {
            let next = if over {
                DragHoverKind::Rejected
            } else {
                DragHoverKind::None
            };
            let _ = st_h2.update::<UploadUiState>(&sc_h2, &k_h2, UploadUiState::default, |s| {
                s.drag_hover = next;
            });
            tx.instant();
        });

    let hooks = FileDropHooks {
        accept_extensions: accept_exts,
        on_drop,
        on_rejected: Some(on_rejected),
        on_hover: Some(on_hover),
        on_rejected_hover: Some(on_rejected_hover),
    };
    if let Some(wire) = &drop_wire {
        wire(el_in, hooks)
    } else {
        host.attach_file_drop(el_in, hooks)
    }
}
