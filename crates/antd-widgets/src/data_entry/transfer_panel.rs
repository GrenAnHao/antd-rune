//! Panel renderer helper for [`super::transfer_upload::Transfer`] (`Data Entry`).

use std::rc::Rc;

use rune::{Color, Cursor, El, GrowthSpec, ScrollSpec, Tx, TxHandler, col, el, row, text};

use super::choice::Checkbox;
use super::transfer_modes::{
    TransferMenuState, TransferPageState, TransferPart, build_panel_search_bar,
    build_selection_menu_popup,
};
use super::transfer_upload::{TransferFooterRenderFn, TransferItem, TransferItemRenderFn};
use crate::context::UiCtx;
use crate::data_display::tag::Tag;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::types::ComponentSize;

pub(crate) struct TransferPanelParams<'a> {
    pub(crate) base_key: &'a str,
    pub(crate) side_name: &'a str,
    pub(crate) title: &'a str,
    pub(crate) is_right: bool,
    pub(crate) list: &'a [&'a TransferItem],
    pub(crate) checked: &'a [String],
    pub(crate) query: &'a str,
    pub(crate) cur_page: usize,
    pub(crate) menu_open: bool,
    pub(crate) all_disabled: bool,
    pub(crate) one_way: bool,
    pub(crate) show_search: bool,
    pub(crate) show_select_all: bool,
    pub(crate) pagination: Option<usize>,
    pub(crate) virtual_scroll: bool,
    pub(crate) panel_w: f32,
    pub(crate) panel_h: Option<f32>,
    pub(crate) panel_border: Color,
    pub(crate) item_render: Option<&'a TransferItemRenderFn>,
    pub(crate) footer_render: Option<&'a TransferFooterRenderFn>,
    pub(crate) on_toggle_all: Option<Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>>,
    pub(crate) emit_toggle_item: Rc<dyn Fn(rune::StateAccess<'_>, bool, &str, &mut Tx)>,
    pub(crate) emit_replace_checked: Rc<dyn Fn(rune::StateAccess<'_>, bool, Vec<String>, &mut Tx)>,
    pub(crate) emit_remove_target: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)>,
    pub(crate) parts: &'a PartModifiers<TransferPart>,
}

pub(crate) fn render_transfer_panel(cx: &UiCtx, p: TransferPanelParams<'_>) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let store = cx.store();
    let scope = cx.scope();

    let hide_checks = p.is_right && p.one_way;
    let enabled_keys: Vec<String> = p
        .list
        .iter()
        .filter(|i| !i.disabled && !p.all_disabled)
        .map(|i| i.key.clone())
        .collect();
    let checked_enabled = enabled_keys.iter().filter(|k| p.checked.contains(k)).count();
    let all_chk = !enabled_keys.is_empty() && checked_enabled == enabled_keys.len();
    let indet = checked_enabled > 0 && checked_enabled < enabled_keys.len();

    let (page_items, total_pages, safe_page): (Vec<&TransferItem>, usize, usize) =
        if let Some(ps) = p.pagination {
            let tp = p.list.len().div_ceil(ps).max(1);
            let sp = p.cur_page.clamp(1, tp);
            let start = (sp - 1) * ps;
            (p.list.iter().copied().skip(start).take(ps).collect(), tp, sp)
        } else {
            (p.list.to_vec(), 1, 1)
        };
    let page_enabled_keys: Vec<String> = page_items
        .iter()
        .filter(|i| !i.disabled && !p.all_disabled)
        .map(|i| i.key.clone())
        .collect();

    let count_label = if hide_checks || p.checked.is_empty() {
        locale.transfer.format_total_count(p.list.len())
    } else {
        locale.transfer.format_count(p.checked.len(), p.list.len())
    };

    let mut hdr_left = row().gap(4.0).center_y();
    let show_checkbox_in_hdr = p.show_select_all && !hide_checks && p.pagination.is_none();
    if p.show_select_all && !hide_checks {
        if show_checkbox_in_hdr {
            let select_all_lbl = if p.title.is_empty() {
                locale.transfer.select_all.clone()
            } else {
                format!("{} {}", locale.transfer.select_all, p.title)
            };
            let mut hdr_cb = Checkbox::new(format!("{}/{}-all", p.base_key, p.side_name), all_chk)
                .indeterminate(indet)
                .disabled(enabled_keys.is_empty())
                .aria_label(select_all_lbl);
            if !enabled_keys.is_empty() {
                let is_r = p.is_right;
                if let Some(all_h) = p.on_toggle_all {
                    hdr_cb = hdr_cb.on_press_handler(TxHandler::from_erased(move |s, tx| {
                        all_h(s, is_r, tx);
                    }));
                } else {
                    let item_h = p.emit_toggle_item.clone();
                    let keys_to_flip: Vec<String> = if all_chk {
                        enabled_keys
                            .iter()
                            .filter(|k| p.checked.contains(k))
                            .cloned()
                            .collect()
                    } else {
                        enabled_keys
                            .iter()
                            .filter(|k| !p.checked.contains(k))
                            .cloned()
                            .collect()
                    };
                    hdr_cb = hdr_cb.on_press_handler(TxHandler::from_erased(move |mut s, tx| {
                        for k in &keys_to_flip {
                            item_h(s.reborrow(), is_r, k, tx);
                        }
                    }));
                }
            }
            hdr_left = hdr_left.child(hdr_cb.build(cx));
        }

        if !enabled_keys.is_empty() {
            let menu_btn_key = format!("{}/{}-menu-btn", p.base_key, p.side_name);
            let (st_m, sc_m, k_m) = (store.clone(), scope.to_owned(), p.base_key.to_owned());
            let is_r = p.is_right;
            let menu_btn = el()
                .key(menu_btn_key.clone())
                .role("button")
                .label("Selection options")
                .w(18.0)
                .h(18.0)
                .center()
                .radius(theme.border_radius_sm)
                .hover_fill(theme.color_fill_tertiary)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(TxHandler::from_erased(move |_, tx| {
                    let _ = st_m.update::<TransferMenuState>(
                        &sc_m,
                        &k_m,
                        TransferMenuState::default,
                        |m| {
                            if is_r {
                                m.right_open = !m.right_open;
                                m.left_open = false;
                            } else {
                                m.left_open = !m.left_open;
                                m.right_open = false;
                            }
                        },
                    );
                    tx.instant();
                }))
                .child(
                    AntIcon::new(&crate::icons::DOWN)
                        .size(10.0)
                        .color(theme.color_text_tertiary)
                        .build(cx),
                );
            hdr_left = hdr_left.child(menu_btn);
            if p.menu_open {
                build_selection_menu_popup(
                    cx,
                    p.base_key,
                    p.side_name,
                    p.is_right,
                    &menu_btn_key,
                    enabled_keys,
                    page_enabled_keys,
                    p.checked,
                    p.emit_replace_checked,
                );
            }
        }
    }
    hdr_left = hdr_left.child(
        text(count_label)
            .font(theme.font_base())
            .color(if p.all_disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            }),
    );

    let mut hdr = row()
        .w_full()
        .h(40.0)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
        .border_layout()
        .child(hdr_left);
    if !p.title.is_empty() {
        hdr = hdr.child(
            text(p.title.to_owned())
                .truncate()
                .font(theme.font_base())
                .color(if p.all_disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                }),
        );
    }
    hdr = p.parts.apply_part(TransferPart::Header, hdr, theme);

    let mut row_els: Vec<El> = Vec::with_capacity(page_items.len());
    for item in &page_items {
        let row_dis = item.disabled || p.all_disabled;
        let is_chk = !hide_checks && p.checked.contains(&item.key);
        let row_bg = if is_chk {
            theme.primary.bg
        } else {
            Color::TRANSPARENT
        };
        let mut r = row()
            .key(format!("{}/{}-row-{}", p.base_key, p.side_name, item.key))
            .w_full()
            .min_h(32.0)
            .px(12.0)
            .py(4.0)
            .gap(8.0)
            .center_y()
            .justify_between()
            .fill(row_bg);

        let label_el = if let Some(renderer) = p.item_render {
            renderer(item, cx)
        } else if let Some(ref slot) = item.slot {
            slot.render_el(cx)
        } else if item.description.is_some() || item.tag.is_some() {
            let mut line = row().gap(6.0).center_y().child(
                text(item.title.clone()).font(theme.font_base()).color(if row_dis {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                }),
            );
            if let Some(ref desc) = item.description {
                line = line.child(
                    text(format!("- {desc}"))
                        .truncate()
                        .font(theme.font_sm())
                        .color(theme.color_text_tertiary),
                );
            }
            if let Some(ref tg) = item.tag {
                line = line.child(Tag::new(tg.clone()).build(cx));
            }
            line
        } else {
            text(item.title.clone())
                .grow(1.0)
                .truncate()
                .font(theme.font_base())
                .color(if row_dis {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                })
        };

        if hide_checks {
            r = r.child(el().grow(1.0).min_w(0.0).child(label_el));
            if !row_dis {
                let rm = p.emit_remove_target.clone();
                let k = item.key.clone();
                r = r.child(
                    el().key(format!("{}/right-del-{}", p.base_key, item.key))
                        .role("button")
                        .label(format!("{} {}", locale.transfer.remove, item.title))
                        .w(20.0)
                        .h(20.0)
                        .center()
                        .radius(theme.border_radius_sm)
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(TxHandler::from_erased(move |s, tx| rm(s, &k, tx)))
                        .child(
                            AntIcon::new(&crate::icons::DELETE)
                                .size(14.0)
                                .color(theme.color_border)
                                .group_color(theme.color_text_secondary)
                                .build(cx),
                        ),
                );
            } else {
                r = r.cursor(Cursor::NotAllowed);
            }
        } else {
            let use_text_lbl = p.item_render.is_none()
                && item.slot.is_none()
                && item.description.is_none()
                && item.tag.is_none();
            let mut cb = Checkbox::new(
                format!("{}/{}-chk-{}", p.base_key, p.side_name, item.key),
                is_chk,
            )
            .disabled(row_dis);
            if use_text_lbl {
                cb = cb.label(item.title.clone());
            } else {
                cb = cb.aria_label(item.title.clone());
            }
            if !row_dis {
                let is_r = p.is_right;
                let item_k = item.key.clone();
                let item_k_row = item.key.clone();
                let h = p.emit_toggle_item.clone();
                let h_row = p.emit_toggle_item.clone();
                cb = cb.on_press_handler(TxHandler::from_erased(move |s, tx| {
                    h(s, is_r, &item_k, tx);
                }));
                r = r
                    .hover_fill(if is_chk {
                        theme.primary.bg_hover
                    } else {
                        theme.color_fill_tertiary
                    })
                    .cursor(Cursor::Pointer)
                    .on_background_press(TxHandler::from_erased(move |s, tx| {
                        h_row(s, is_r, &item_k_row, tx);
                    }));
            } else {
                r = r.cursor(Cursor::NotAllowed);
            }
            r = r.child(cb.build(cx));
            if !use_text_lbl {
                r = r.child(el().grow(1.0).min_w(0.0).child(label_el));
            }
        }
        row_els.push(p.parts.apply_part(TransferPart::Row, r, theme));
    }

    let mut body = col()
        .key(format!("{}/{}-scroll", p.base_key, p.side_name))
        .w_full()
        .py(0.0)
        .gap(0.0);
    if p.panel_h.is_some() {
        body = body
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec { stick_bottom: false });
    }
    if row_els.is_empty() {
        body = body.child(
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
    } else if p.virtual_scroll && p.pagination.is_none() {
        body = body.child(
            col().key(format!("{}/{}-vrows", p.base_key, p.side_name))
                .w_full()
                .growth(GrowthSpec::default())
                .virtualize(32.0)
                .children(row_els),
        );
    } else {
        body = body.children(row_els);
    }
    let body = p.parts.apply_part(TransferPart::Body, body, theme);

    let mut panel = col()
        .key(format!("{}/{}", p.base_key, p.side_name))
        .w(p.panel_w)
        .radius(theme.border_radius_lg)
        .fill(if p.all_disabled {
            theme.color_bg_container_disabled
        } else {
            theme.color_bg_container
        })
        .border(1.0, p.panel_border)
        .border_layout()
        .clip_soft(0.0)
        .child(hdr);
    if let Some(h) = p.panel_h {
        panel = panel.h(h);
    }
    if p.show_search {
        panel = panel.child(build_panel_search_bar(
            cx,
            p.base_key,
            p.side_name,
            p.title,
            p.is_right,
            p.query,
            p.all_disabled,
            p.parts,
        ));
    }
    panel = panel.child(body);

    if p.pagination.is_some() && total_pages > 1 {
        let is_r = p.is_right;
        let (st_p, sc_p, k_p) = (store.clone(), scope.to_owned(), p.base_key.to_owned());
        let (st_n, sc_n, k_n) = (store.clone(), scope.to_owned(), p.base_key.to_owned());
        let pager = row()
            .w_full()
            .h(40.0)
            .px(8.0)
            .center_y()
            .justify_start()
            .gap(6.0)
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
            .border_layout()
            .child(
                Button::icon_only(&crate::icons::LEFT)
                    .key(format!("{}/{}-prev", p.base_key, p.side_name))
                    .text_btn()
                    .size(ComponentSize::Small)
                    .disabled(safe_page <= 1)
                    .on_press_handler(TxHandler::from_erased(move |_, tx| {
                        let _ = st_p.update::<TransferPageState>(
                            &sc_p,
                            &k_p,
                            TransferPageState::default,
                            |pg| {
                                if is_r {
                                    pg.right = pg.right.saturating_sub(1).max(1);
                                } else {
                                    pg.left = pg.left.saturating_sub(1).max(1);
                                }
                            },
                        );
                        tx.instant();
                    }))
                    .build(cx),
            )
            .child(
                el().min_w(44.0)
                    .h(24.0)
                    .px(6.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_bg_container)
                    .border(1.0, theme.color_border)
                    .border_layout()
                    .child(
                        text(format!("{safe_page}"))
                            .font(theme.font_tabular(theme.font_size))
                            .color(theme.color_text),
                    ),
            )
            .child(
                text(format!("/  {total_pages}"))
                    .font(theme.font_tabular(theme.font_size))
                    .color(theme.color_text),
            )
            .child(
                Button::icon_only(&crate::icons::RIGHT)
                    .key(format!("{}/{}-next", p.base_key, p.side_name))
                    .text_btn()
                    .size(ComponentSize::Small)
                    .disabled(safe_page >= total_pages)
                    .on_press_handler(TxHandler::from_erased(move |_, tx| {
                        let _ = st_n.update::<TransferPageState>(
                            &sc_n,
                            &k_n,
                            TransferPageState::default,
                            |pg| {
                                if is_r {
                                    pg.right = (pg.right + 1).min(total_pages);
                                } else {
                                    pg.left = (pg.left + 1).min(total_pages);
                                }
                            },
                        );
                        tx.instant();
                    }))
                    .build(cx),
            );
        panel = panel.child(p.parts.apply_part(TransferPart::Pagination, pager, theme));
    }
    if let Some(ftr_fn) = p.footer_render {
        let ftr = el()
            .w_full()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split)
            .child(ftr_fn(p.is_right, cx));
        panel = panel.child(p.parts.apply_part(TransferPart::Footer, ftr, theme));
    }
    let part = if p.is_right {
        TransferPart::RightPanel
    } else {
        TransferPart::LeftPanel
    };
    p.parts.apply_part(part, panel, theme)
}
