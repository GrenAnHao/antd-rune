//! Text & picture file-list renderer for [`super::upload::Upload`] (`Data Entry`).

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Pixels, SurfaceFit, Tx, TxHandler, col, el, row, text};

use super::upload_parts::{
    UploadFile, UploadListType, UploadPart, UploadProgressConfig, UploadShowListConfig,
    UploadStatus, build_progress_track,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};

pub(crate) struct ListUploadCfg<'a> {
    pub(crate) key: &'a str,
    pub(crate) list_type: UploadListType,
    pub(crate) show_upload_list: bool,
    pub(crate) show_list_config: &'a UploadShowListConfig,
    pub(crate) progress_config: Option<&'a UploadProgressConfig>,
    pub(crate) files: &'a [UploadFile],
    pub(crate) thumbs: &'a HashMap<String, Pixels>,
    pub(crate) remove_h: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    pub(crate) preview_h: Rc<dyn Fn(rune::StateAccess<'_>, &str, &str, &str, &mut Tx)>,
    pub(crate) on_download: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    pub(crate) parts: &'a PartModifiers<UploadPart>,
}

pub(crate) fn render_upload_file_list(cx: &UiCtx, cfg: ListUploadCfg<'_>) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let is_picture = cfg.list_type == UploadListType::Picture;
    let mut list = col().w_full().gap(if is_picture { 8.0 } else { 4.0 });

    if !cfg.show_upload_list {
        return list;
    }

    for file in cfg.files {
        let is_err = file.status == UploadStatus::Error;
        let is_done = file.status == UploadStatus::Done;
        let (fg, icon_c) = if is_err {
            (theme.error.base, theme.error.base)
        } else if is_done {
            (theme.primary.base, theme.color_text_tertiary)
        } else {
            (theme.color_text, theme.color_text_tertiary)
        };
        let extra_str = cfg.show_list_config.extra.as_ref().map(|f| f(file));

        if is_picture {
            let is_up = matches!(file.status, UploadStatus::Uploading(_));
            let name_key = format!("{}/name-{}", cfg.key, file.uid);
            let mut thumb = if !is_up && !is_err && let Some(px) = cfg.thumbs.get(&file.uid) {
                el().w(48.0)
                    .h(48.0)
                    .radius(theme.border_radius_sm)
                    .clip_rounded(theme.border_radius_sm)
                    .pixels_fit(px, SurfaceFit::Fill)
            } else {
                el().w(48.0)
                    .h(48.0)
                    .radius(theme.border_radius_sm)
                    .center()
                    .fill(if is_err || is_up {
                        Color::TRANSPARENT
                    } else {
                        theme.primary.bg
                    })
                    .child(
                        AntIcon::new(if is_up {
                            &crate::icons::LOADING
                        } else {
                            &crate::icons::PICTURE
                        })
                        .size(26.0)
                        .color(if is_err {
                            theme.error.base
                        } else {
                            theme.primary.base
                        })
                        .spin(is_up)
                        .build(cx),
                    )
            };
            let mut name_el = text(file.name.clone())
                .key(name_key.clone())
                .truncate()
                .font(theme.font_base())
                .color(fg);
            if !is_err && file.status == UploadStatus::Done {
                let pv1 = cfg.preview_h.clone();
                let (uid1, fname1, nk1) = (file.uid.clone(), file.name.clone(), name_key.clone());
                thumb = thumb
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        pv1(s, &uid1, &fname1, &nk1, tx);
                    }));
                let pv2 = cfg.preview_h.clone();
                let (uid2, fname2, nk2) = (file.uid.clone(), file.name.clone(), name_key);
                name_el = name_el
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        pv2(s, &uid2, &fname2, &nk2, tx);
                    }));
            }
            let mut mid = col().grow(1.0).min_w(0.0).gap(4.0).child(name_el);
            if let UploadStatus::Uploading(pct) = file.status {
                mid = mid.child(build_progress_track(pct, cfg.progress_config, theme));
            }
            let mut card_row = row()
                .key(format!("{}/file-{}", cfg.key, file.uid))
                .w_full()
                .h(66.0)
                .padding(8.0)
                .gap(10.0)
                .center_y()
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_container)
                .border(
                    1.0,
                    if is_err {
                        theme.error.base
                    } else {
                        theme.color_border
                    },
                )
                .border_layout()
                .child(thumb)
                .child(mid);
            if is_up {
                card_row = card_row.border_dash(4.0, 3.0);
            }
            if let Some(ex) = extra_str {
                card_row = card_row.child(
                    text(ex)
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                );
            }
            if cfg.show_list_config.show_remove_icon
                && let Some(rem) = cfg.remove_h.clone()
            {
                let uid = file.uid.clone();
                let rm_icon = cfg
                    .show_list_config
                    .remove_icon
                    .clone()
                    .unwrap_or_else(|| IconSource::from(&crate::icons::DELETE));
                card_row = card_row.child(
                    el().key(format!("{}/del-{}", cfg.key, file.uid))
                        .role("button")
                        .label(locale.upload.remove_file.clone())
                        .w(22.0)
                        .h(22.0)
                        .center()
                        .radius(theme.border_radius_sm)
                        .hover_fill(theme.color_fill_tertiary)
                        .cursor(Cursor::Pointer)
                        .keyboard_focus_only()
                        .on_press(TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                        .child(AntIcon::new(rm_icon).size(14.0).color(icon_c).build(cx)),
                );
            }
            list = list.child(cfg.parts.apply_part(UploadPart::FileItem, card_row, theme));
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

        let name_key = format!("{}/name-{}", cfg.key, file.uid);
        let mut name_el = text(file.name.clone())
            .key(name_key.clone())
            .truncate()
            .font(theme.font_base())
            .color(fg);
        if !is_err && file.status == UploadStatus::Done {
            let pv = cfg.preview_h.clone();
            let uid = file.uid.clone();
            let fname = file.name.clone();
            let nk_c = name_key;
            name_el = name_el
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |s, tx| {
                    pv(s, &uid, &fname, &nk_c, tx);
                }));
        }

        let mut name_group = row().grow(1.0).min_w(0.0).center_y().gap(2.0).child(name_el);
        if let Some(ex) = extra_str {
            name_group = name_group.child(
                text(ex)
                    .font(theme.font_base())
                    .color(theme.color_text_quaternary),
            );
        }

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
            .child(name_group);

        if let UploadStatus::Uploading(pct) = file.status
            && let Some(fmt) = cfg.progress_config.as_ref().and_then(|c| c.format.as_ref())
        {
            item_row = item_row.child(
                text(fmt(pct))
                    .font(theme.font_tabular(theme.font_size_sm))
                    .color(theme.color_text_tertiary),
            );
        }

        if cfg.show_list_config.show_download_icon && !is_err {
            let dl_icon = cfg
                .show_list_config
                .download_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&crate::icons::DOWNLOAD));
            let dl_h = cfg.on_download.clone();
            let uid = file.uid.clone();
            let mut dl = el()
                .key(format!("{}/dl-{}", cfg.key, file.uid))
                .role("button")
                .label("Download")
                .w(20.0)
                .h(20.0)
                .center()
                .radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_secondary)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .group_opacity(0.0, 1.0)
                .child(
                    AntIcon::new(dl_icon)
                        .size(13.0)
                        .color(theme.color_text_tertiary)
                        .build(cx),
                );
            if let Some(h) = dl_h {
                dl = dl.on_press(TxHandler::from_erased(move |s, tx| h(s, &uid, tx)));
            }
            item_row = item_row.child(dl);
        }

        if cfg.show_list_config.show_remove_icon
            && let Some(rem) = cfg.remove_h.clone()
        {
            let uid = file.uid.clone();
            let del_c = if is_err {
                theme.error.base
            } else {
                theme.color_text_tertiary
            };
            let rm_icon = cfg
                .show_list_config
                .remove_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&crate::icons::DELETE));
            let mut del = el()
                .key(format!("{}/del-{}", cfg.key, file.uid))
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
                .press_on_return()
                .on_press(TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                .child(AntIcon::new(rm_icon).size(13.0).color(del_c).build(cx));
            if !is_err {
                del = del.group_opacity(0.0, 1.0);
            }
            item_row = item_row.child(del);
        }

        let mut item_wrap = col()
            .key(format!("{}/file-{}", cfg.key, file.uid))
            .w_full()
            .gap(2.0)
            .child(item_row);

        if let UploadStatus::Uploading(pct) = file.status {
            item_wrap = item_wrap.child(
                el().w_full().pl(28.0).pr(6.0).child(build_progress_track(
                    pct,
                    cfg.progress_config,
                    theme,
                )),
            );
        }
        list = list.child(cfg.parts.apply_part(UploadPart::FileItem, item_wrap, theme));
    }

    list
}
