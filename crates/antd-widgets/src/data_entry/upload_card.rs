//! Picture-card / picture-circle / avatar tile renderer for [`super::upload::Upload`]
//! (`Data Entry`).

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Pixels, SurfaceFit, Tx, TxHandler, col, el, row, text};

use super::upload_parts::{
    DragHoverKind, UploadFile, UploadListType, UploadPart, UploadProgressConfig,
    UploadShowListConfig, UploadStatus, build_progress_track,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::types::rgba;

pub(crate) struct CardUploadCfg<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_btn_key: &'a str,
    pub(crate) list_type: UploadListType,
    pub(crate) disabled: bool,
    pub(crate) show_upload_list: bool,
    pub(crate) show_list_config: &'a UploadShowListConfig,
    pub(crate) progress_config: Option<&'a UploadProgressConfig>,
    pub(crate) max_count: Option<usize>,
    pub(crate) button_text: Option<&'a str>,
    pub(crate) files: &'a [UploadFile],
    pub(crate) thumbs: &'a HashMap<String, Pixels>,
    pub(crate) drag_hover: DragHoverKind,
    pub(crate) notice: Option<&'a str>,
    pub(crate) trigger_h: Option<TxHandler>,
    pub(crate) remove_h: Option<Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>>,
    pub(crate) preview_h: Rc<dyn Fn(rune::StateAccess<'_>, &str, &str, &str, &mut Tx)>,
    pub(crate) parts: &'a PartModifiers<UploadPart>,
}

pub(crate) fn render_picture_card_upload(
    cx: &UiCtx,
    cfg: CardUploadCfg<'_>,
    attach_paste: impl Fn(El) -> El,
    attach_drop: impl Fn(El) -> El,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let card_sz = (theme.control_height_lg * 2.55).round();
    let card_r = if cfg.list_type == UploadListType::PictureCircle {
        card_sz * 0.5
    } else {
        theme.border_radius_lg
    };
    let mut grid = row()
        .key(cfg.key.to_owned())
        .flex_wrap()
        .gap(8.0)
        .center_y();
    grid = if cfg.show_upload_list {
        grid.w_full()
    } else {
        grid.w_fit()
    };

    if !cfg.show_upload_list {
        let lbl = cfg
            .button_text
            .map_or_else(|| locale.upload.upload_text.clone(), str::to_owned);
        let fg = if cfg.disabled {
            theme.color_text_disabled
        } else {
            theme.color_text
        };
        let first = cfg.files.first();
        let inner = if let Some(file) = first {
            match file.status {
                UploadStatus::Uploading(_) => col()
                    .center()
                    .gap(6.0)
                    .child(
                        AntIcon::new(&crate::icons::LOADING)
                            .size(20.0)
                            .color(theme.primary.base)
                            .spin(true)
                            .build(cx),
                    )
                    .child(
                        text(locale.upload.uploading.clone())
                            .font(theme.font_sm())
                            .color(fg),
                    ),
                _ => {
                    if let Some(px) = cfg.thumbs.get(&file.uid) {
                        el().w_full()
                            .h_full()
                            .radius(card_r)
                            .clip_rounded(card_r)
                            .pixels_fit(px, SurfaceFit::Fill)
                    } else {
                        col()
                            .w_full()
                            .h_full()
                            .radius(card_r)
                            .fill(theme.primary.bg)
                            .center()
                            .gap(4.0)
                            .px(6.0)
                            .child(
                                AntIcon::new(&crate::icons::PICTURE)
                                    .size(26.0)
                                    .color(theme.primary.base)
                                    .build(cx),
                            )
                            .child(
                                text(file.name.clone())
                                    .w_full()
                                    .truncate()
                                    .font(theme.font_sm())
                                    .color(theme.color_text_secondary),
                            )
                    }
                }
            }
        } else {
            col()
                .center()
                .gap(6.0)
                .child(AntIcon::new(&crate::icons::PLUS).size(16.0).color(fg).build(cx))
                .child(text(lbl.clone()).font(theme.font_base()).color(fg))
        };
        let (av_bw, av_bc, av_fill) = match cfg.drag_hover {
            DragHoverKind::Accepted if !cfg.disabled => (1.5, theme.primary.base, theme.primary.bg),
            DragHoverKind::Rejected if !cfg.disabled => (1.5, theme.error.base, theme.error.bg),
            _ => (1.0, theme.color_border, theme.color_fill_alter),
        };
        let mut avatar_tile = col()
            .key(cfg.trigger_btn_key.to_owned())
            .role("button")
            .label(lbl)
            .w(card_sz)
            .h(card_sz)
            .padding(if first.is_some() { 6.0 } else { 0.0 })
            .radius(card_r)
            .fill(av_fill)
            .border(av_bw, av_bc)
            .border_dash(4.0, 3.0)
            .border_layout()
            .clip_rounded(card_r)
            .center()
            .focusable(!cfg.disabled)
            .keyboard_focus_only()
            .child(inner);
        if !cfg.disabled {
            avatar_tile = avatar_tile
                .hover_border(theme.primary.base)
                .cursor(Cursor::Pointer);
            if let Some(h) = cfg.trigger_h {
                avatar_tile = avatar_tile.on_press(h);
            }
            avatar_tile = attach_drop(avatar_tile);
        } else {
            avatar_tile = avatar_tile.disabled(true).cursor(Cursor::NotAllowed);
        }
        avatar_tile = attach_paste(avatar_tile);
        let avatar_tile = cfg.parts.apply_part(UploadPart::Trigger, avatar_tile, theme);
        let mut out = grid.child(avatar_tile);
        if let Some(notice) = cfg.notice {
            out = col().w_full().gap(6.0).child(out).child(
                text(notice.to_owned())
                    .key(format!("{}/notice", cfg.key))
                    .font(theme.font_sm())
                    .color(theme.error.base),
            );
        }
        let out = cfg.parts.apply_part(UploadPart::Root, out, theme);
        return cfg.parts.apply_root(out, theme);
    }

    for file in cfg.files {
        let is_err = file.status == UploadStatus::Error;
        let is_up = matches!(file.status, UploadStatus::Uploading(_));
        let border_c = if is_err {
            theme.error.base
        } else {
            theme.color_border
        };
        let mut tile = el()
            .key(format!("{}/file-{}", cfg.key, file.uid))
            .w(card_sz)
            .h(card_sz)
            .padding(8.0)
            .radius(card_r)
            .fill(if is_up {
                theme.color_fill_alter
            } else {
                theme.color_bg_container
            })
            .border(1.0, border_c)
            .border_layout()
            .clip_rounded(card_r)
            .center();
        if is_up {
            tile = tile.border_dash(4.0, 3.0);
        }

        if let UploadStatus::Uploading(pct) = file.status {
            tile = tile.child(
                col().w_full().center().gap(8.0).child(
                    text(locale.upload.uploading.clone())
                        .font(theme.font_base())
                        .color(theme.color_text),
                )
                .child(build_progress_track(pct, cfg.progress_config, theme)),
            );
        } else {
            let thumb_bg = if is_err {
                Color::TRANSPARENT
            } else {
                theme.primary.bg
            };
            let thumb_ic = if is_err {
                theme.error.base
            } else {
                theme.primary.base
            };
            let inner_r = if cfg.list_type == UploadListType::PictureCircle {
                (card_sz - 16.0) * 0.5
            } else {
                theme.border_radius
            };
            let inner = if !is_err && let Some(px) = cfg.thumbs.get(&file.uid) {
                el().w_full()
                    .h_full()
                    .radius(inner_r)
                    .clip_rounded(inner_r)
                    .pixels_fit(px, SurfaceFit::Fill)
            } else {
                col()
                    .w_full()
                    .h_full()
                    .radius(inner_r)
                    .fill(thumb_bg)
                    .center()
                    .gap(6.0)
                    .px(4.0)
                    .child(
                        AntIcon::new(&crate::icons::PICTURE)
                            .size(26.0)
                            .color(thumb_ic)
                            .build(cx),
                    )
                    .child(
                        text(file.name.clone())
                            .w_full()
                            .truncate()
                            .font(theme.font_base())
                            .color(if is_err {
                                theme.error.base
                            } else {
                                theme.color_text_secondary
                            }),
                    )
            };
            tile = tile.hover_group_pointer().child(inner);

            let mut actions = row()
                .pin(Some(8.0), Some(8.0), Some(8.0), Some(8.0))
                .radius(inner_r)
                .fill(theme.color_bg_mask)
                .center()
                .gap(10.0)
                .group_opacity(0.0, 1.0);
            if !is_err && cfg.show_list_config.show_preview_icon {
                let pv = cfg.preview_h.clone();
                let uid = file.uid.clone();
                let fname = file.name.clone();
                let pk = format!("{}/preview-{}", cfg.key, file.uid);
                let pk_c = pk.clone();
                let pv_icon = cfg
                    .show_list_config
                    .preview_icon
                    .clone()
                    .unwrap_or_else(|| IconSource::from(&crate::icons::EYE));
                actions = actions.child(
                    el().key(pk)
                        .role("button")
                        .label(locale.upload.preview_file.clone())
                        .w(24.0)
                        .h(24.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .press_on_return()
                        .focus_ring(3.0, 1.0, theme.primary.border)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            pv(s, &uid, &fname, &pk_c, tx);
                        }))
                        .child(AntIcon::new(pv_icon).size(15.0).color(Color::WHITE).build(cx)),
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
                actions = actions.child(
                    el().key(format!("{}/del-{}", cfg.key, file.uid))
                        .role("button")
                        .label(locale.upload.remove_file.clone())
                        .w(24.0)
                        .h(24.0)
                        .center()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .press_on_return()
                        .focus_ring(3.0, 1.0, theme.primary.border)
                        .on_press(TxHandler::from_erased(move |s, tx| rem(s, &uid, tx)))
                        .child(
                            AntIcon::new(rm_icon)
                                .size(15.0)
                                .color(rgba(255, 255, 255, 0.92))
                                .build(cx),
                        ),
                );
            }
            tile = tile.child(actions);
        }
        grid = grid.child(cfg.parts.apply_part(UploadPart::FileItem, tile, theme));
    }

    let show_add = cfg.max_count.is_none_or(|mc| cfg.files.len() < mc);
    if show_add {
        let lbl = cfg
            .button_text
            .map_or_else(|| locale.upload.upload_text.clone(), str::to_owned);
        let fg = if cfg.disabled {
            theme.color_text_disabled
        } else {
            theme.color_text
        };
        let (add_bw, add_bc, add_fill) = match cfg.drag_hover {
            DragHoverKind::Accepted if !cfg.disabled => (1.5, theme.primary.base, theme.primary.bg),
            DragHoverKind::Rejected if !cfg.disabled => (1.5, theme.error.base, theme.error.bg),
            _ => (1.0, theme.color_border, theme.color_fill_alter),
        };
        let mut add_tile = col()
            .key(cfg.trigger_btn_key.to_owned())
            .role("button")
            .label(lbl.clone())
            .w(card_sz)
            .h(card_sz)
            .radius(card_r)
            .fill(add_fill)
            .border(add_bw, add_bc)
            .border_dash(4.0, 3.0)
            .border_layout()
            .center()
            .gap(6.0)
            .focusable(!cfg.disabled)
            .keyboard_focus_only()
            .child(AntIcon::new(&crate::icons::PLUS).size(16.0).color(fg).build(cx))
            .child(text(lbl).font(theme.font_base()).color(fg));
        if !cfg.disabled {
            add_tile = add_tile
                .hover_border(theme.primary.base)
                .cursor(Cursor::Pointer);
            if let Some(h) = cfg.trigger_h {
                add_tile = add_tile.on_press(h);
            }
            add_tile = attach_drop(add_tile);
        } else {
            add_tile = add_tile.disabled(true).cursor(Cursor::NotAllowed);
        }
        add_tile = attach_paste(add_tile);
        grid = grid.child(cfg.parts.apply_part(UploadPart::Trigger, add_tile, theme));
    }
    let out = if let Some(notice) = cfg.notice {
        col().w_full().gap(6.0).child(grid).child(
            text(notice.to_owned())
                .key(format!("{}/notice", cfg.key))
                .font(theme.font_sm())
                .color(theme.error.base),
        )
    } else {
        grid
    };
    let out = cfg.parts.apply_part(UploadPart::Root, out, theme);
    cfg.parts.apply_root(out, theme)
}
