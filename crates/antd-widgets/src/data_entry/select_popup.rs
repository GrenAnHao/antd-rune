//! Dropdown popup, virtualized option list, search field, and custom `popup_render`
//! builder for [`Select`](super::Select).

use std::borrow::Cow;
use std::rc::Rc;

use rune::{
    Color, Cursor, El, GrowthSpec, KeyHandler, ScrollSpec, TextEdit, Tx, VirtualFill, col, el,
    row, text,
};
use rune_headless::EditActs;

use crate::context::UiCtx;
use crate::data_entry::auto_complete_parts::PopupMatchWidth;
use super::select_chrome::{clear_button, popup_frame_placed};
use super::select_parts::{
    SelectMode, SelectOption, SelectOptionRender, SelectPart, SelectPopupRender, SelectPopupRow,
    SelectUiState,
};
use crate::icons::AntIcon;
use crate::primitives::{PartModifiers, Slot};

pub(crate) struct SelectPopupArgs<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_key: &'a str,
    pub(crate) mode: SelectMode,
    pub(crate) placement: crate::types::Placement,
    pub(crate) match_width: PopupMatchWidth,
    pub(crate) search_edit: Option<&'a TextEdit>,
    pub(crate) on_search_edit: Option<EditActs>,
    pub(crate) has_builtin_search: bool,
    pub(crate) query: &'a str,
    pub(crate) search_placeholder: String,
    pub(crate) tags_search_placeholder: String,
    pub(crate) empty_text: String,
    pub(crate) not_found_slot: Option<Slot>,
    pub(crate) rows: Vec<SelectPopupRow>,
    pub(crate) raw_search: &'a str,
    pub(crate) cur_selected: Vec<String>,
    pub(crate) active_idx: Option<usize>,
    pub(crate) at_max: bool,
    pub(crate) is_multi: bool,
    pub(crate) virtual_scroll: Option<bool>,
    pub(crate) emit_choose: rune_headless::StrHandler,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) key_handler_popup: KeyHandler,
    pub(crate) key_handler_search_edit: KeyHandler,
    pub(crate) key_handler_search_builtin: KeyHandler,
    pub(crate) option_render: Option<SelectOptionRender>,
    pub(crate) popup_render: Option<SelectPopupRender>,
    pub(crate) parts: PartModifiers<SelectPart>,
}

#[allow(clippy::too_many_arguments)]
fn build_option_row(
    cx: &UiCtx,
    widget_key: &str,
    idx: usize,
    opt: SelectOption,
    cur_selected: &[String],
    active_idx: Option<usize>,
    at_max: bool,
    is_multi: bool,
    opt_h: f32,
    emit_choose: &rune_headless::StrHandler,
    close_handler: &rune::TxHandler,
    option_render: Option<&SelectOptionRender>,
    parts: &PartModifiers<SelectPart>,
) -> El {
    let theme = cx.theme();
    let sel = cur_selected.iter().any(|s| s == &opt.value);
    let row_dis = opt.disabled || (at_max && !sel);
    let kb_active = active_idx == Some(idx);
    let row_bg = if row_dis && sel {
        theme.color_bg_container_disabled
    } else if sel && kb_active {
        theme.primary.bg_hover
    } else if sel {
        theme.primary.bg
    } else if kb_active {
        theme.color_fill_tertiary
    } else {
        Color::TRANSPARENT
    };
    let indent = if opt.group.is_some() { 20.0 } else { 12.0 };
    let content = if let Some(render) = option_render {
        el().grow(1.0).min_w(0.0).child(render(cx, &opt))
    } else {
        text(opt.label.clone())
            .grow(1.0)
            .truncate()
            .font(if sel {
                theme.font_strong()
            } else {
                theme.font_base()
            })
            .color(if row_dis {
                theme.color_text_disabled
            } else if sel {
                theme.primary.base
            } else {
                theme.color_text
            })
    };

    let mut opt_row = row()
        .key(format!("{widget_key}/opt-{idx}"))
        .role("option")
        .label(opt.label.clone())
        .a11y_selected(sel)
        .w_full()
        .h(opt_h)
        .pl(indent)
        .pr(12.0)
        .gap(8.0)
        .center_y()
        .justify_between()
        .radius(theme.border_radius_sm)
        .fill(row_bg)
        .focusable(!row_dis)
        .preserve_focus_on_press(true)
        .keyboard_focus_only()
        .child(content);
    if sel {
        let ck_c = if row_dis {
            theme.color_text_disabled
        } else {
            theme.primary.base
        };
        opt_row = opt_row.child(AntIcon::new(&crate::icons::CHECK).size(12.0).color(ck_c).build(cx));
    }
    if !row_dis {
        let ch = emit_choose.clone();
        let cl = close_handler.clone();
        let val = opt.value;
        opt_row = opt_row
            .hover_fill(if sel {
                theme.primary.bg_hover
            } else {
                theme.color_fill_tertiary
            })
            .cursor(Cursor::Pointer)
            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                ch(s.reborrow(), &val, tx);
                if !is_multi {
                    cl.call(s, tx);
                }
            }));
    } else {
        opt_row = opt_row.disabled(true).cursor(Cursor::NotAllowed);
    }
    parts.apply_part(SelectPart::OptionRow, opt_row, theme)
}

fn build_group_header(
    cx: &UiCtx,
    key: String,
    label: String,
    h: f32,
    parts: &PartModifiers<SelectPart>,
) -> El {
    let theme = cx.theme();
    let hdr = el().key(key).w_full().h(h).px(12.0).center_y().child(
        text(label)
            .font(theme.font_sm())
            .color(theme.color_text_tertiary),
    );
    parts.apply_part(SelectPart::GroupHeader, hdr, theme)
}

pub(crate) fn render_select_popup(cx: &UiCtx, args: SelectPopupArgs<'_>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let explicit_min_w = match args.match_width {
        PopupMatchWidth::MatchTrigger => None,
        PopupMatchWidth::MinTrigger => Some(120.0),
        PopupMatchWidth::Fixed(w) => Some(w),
    };
    let mut popup = popup_frame_placed(
        cx,
        format!("{}/popup", args.key),
        args.trigger_key.to_owned(),
        args.placement,
        explicit_min_w,
        Some(args.close_handler.clone()),
    )
    .on_key_handler(args.key_handler_popup);
    if let PopupMatchWidth::Fixed(w) = args.match_width {
        popup = popup.w(w);
    }

    if let (Some(edit), Some(acts)) = (args.search_edit, args.on_search_edit) {
        let mut si = rune::text_input(edit, theme.font_sm())
            .key(format!("{}/search", args.key))
            .label("Search options")
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .align_y(rune::Align::Center)
            .color(theme.color_text)
            .caret(theme.primary.base, theme.primary.base.alpha(0.22))
            .placeholder(args.search_placeholder, theme.color_text_placeholder);
        si = acts
            .apply(si, false)
            .on_escape_handler(args.close_handler.clone())
            .on_key_handler(args.key_handler_search_edit);
        let search_box = row()
            .w_full()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .hover_border(theme.primary.hover)
            .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
            .radius(theme.border_radius_sm)
            .child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(12.0)
                    .color(theme.color_text_quaternary)
                    .build(cx),
            )
            .child(si);
        let search_box = args.parts.apply_part(SelectPart::SearchInput, search_box, theme);
        popup = popup.child(el().w_full().padding(4.0).child(search_box));
    } else if args.has_builtin_search {
        let search_key = format!("{}/search", args.key);
        let focus_sk = search_key.clone();
        let placeholder_txt = if args.mode == SelectMode::Tags {
            args.tags_search_placeholder
        } else {
            args.search_placeholder
        };
        let mut search_box = row()
            .key(search_key)
            .role("textbox")
            .label("Search options")
            .w_full()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .hover_border(theme.primary.hover)
            .focus_border(theme.primary.base)
            .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.20))
            .radius(theme.border_radius_sm)
            .cursor(Cursor::Text)
            .focusable(true)
            .preserve_focus_on_press(true)
            .focus_on_press()
            .on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_sk, false);
            }))
            .on_key_handler(args.key_handler_search_builtin)
            .on_escape_handler(args.close_handler.clone())
            .child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(12.0)
                    .color(theme.color_text_quaternary)
                    .build(cx),
            )
            .child(
                text(if args.query.is_empty() {
                    placeholder_txt
                } else {
                    args.query.to_owned()
                })
                .grow(1.0)
                .truncate()
                .font(theme.font_sm())
                .color(if args.query.is_empty() {
                    theme.color_text_placeholder
                } else {
                    theme.color_text
                }),
            );
        if !args.query.is_empty() {
            let k_q = args.key.to_owned();
            let store_q = store.clone();
            let scope_q = scope.to_owned();
            search_box = search_box.child(clear_button(
                cx,
                format!("{}/search-clear", args.key),
                "Clear search",
                Some(rune::TxHandler::from_erased(move |_, tx| {
                    store_q.update(&scope_q, &k_q, SelectUiState::default, |st| {
                        st.query.clear();
                    });
                    tx.instant();
                })),
            ));
        }
        let search_box = args.parts.apply_part(SelectPart::SearchInput, search_box, theme);
        popup = popup.child(el().w_full().padding(4.0).child(search_box));
    }

    let opt_h = theme.control_height;
    let use_virtual = args.virtual_scroll.unwrap_or(args.rows.len() > 64);

    let list = if args.rows.is_empty() {
        let empty = if let Some(slot) = args.not_found_slot {
            el().w_full().py(16.0).center().child(slot.render_el(cx))
        } else {
            col()
                .w_full()
                .py(16.0)
                .center()
                .gap(4.0)
                .child(rune::icon(crate::icons::empty_simple(theme.dark), 40.0))
                .child(
                    text(args.empty_text)
                        .font(theme.font_sm())
                        .color(theme.color_text_disabled),
                )
        };
        let empty = args.parts.apply_part(SelectPart::Empty, empty, theme);
        col().w_full().child(empty)
    } else if use_virtual {
        let row_count = args.rows.len();
        let vp_h = ((row_count as f32) * (opt_h + 2.0)).min(256.0).max(opt_h);
        let rows_rc = Rc::new(args.rows);
        let rows_k = Rc::clone(&rows_rc);
        let rows_b = Rc::clone(&rows_rc);
        let k_str = args.key.to_owned();
        let k_row = k_str.clone();
        let row_cx = cx.clone();
        let cur_sel = args.cur_selected;
        let act_idx = args.active_idx;
        let at_max = args.at_max;
        let is_multi = args.is_multi;
        let emit_ch = args.emit_choose;
        let close_h = args.close_handler;
        let opt_r = args.option_render;
        let parts_v = args.parts.clone();
        let ver = (
            args.raw_search.to_owned(),
            row_count,
            act_idx,
            cur_sel.clone(),
        );
        let selected_key = act_idx.map(|idx| format!("{k_str}/opt-{idx}"));

        let mut vrows = col()
            .key(format!("{k_str}/vrows"))
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows_erased(
                row_count,
                opt_h,
                move |_, i| match &rows_k[i] {
                    SelectPopupRow::Group(g) => Cow::Owned(format!("{k_str}/grp-{i}-{g}")),
                    SelectPopupRow::Option { idx, .. } => Cow::Owned(format!("{k_str}/opt-{idx}")),
                },
                move |_, i| match &rows_b[i] {
                    SelectPopupRow::Group(g) => build_group_header(
                        &row_cx,
                        format!("{k_row}/grp-{i}-{g}"),
                        g.clone(),
                        opt_h,
                        &parts_v,
                    ),
                    SelectPopupRow::Option { idx, opt } => build_option_row(
                        &row_cx,
                        &k_row,
                        *idx,
                        opt.clone(),
                        &cur_sel,
                        act_idx,
                        at_max,
                        is_multi,
                        opt_h,
                        &emit_ch,
                        &close_h,
                        opt_r.as_ref(),
                        &parts_v,
                    ),
                },
            )
            .virtual_rows_version(ver)
            .virtual_overscan(0.5, 0.25)
            .virtual_fill(VirtualFill::Eager);
        if let Some(sel_k) = selected_key {
            vrows = vrows.virtual_selected_row(Some(sel_k.as_str()));
        }
        col()
            .w_full()
            .h(vp_h)
            .min_h(0.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(vrows)
    } else {
        let mut col_list = col()
            .w_full()
            .max_h(256.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .gap(2.0);
        for (row_i, row_entry) in args.rows.into_iter().enumerate() {
            let child = match row_entry {
                SelectPopupRow::Group(g) => build_group_header(
                    cx,
                    format!("{}/grp-{row_i}-{g}", args.key),
                    g,
                    28.0,
                    &args.parts,
                ),
                SelectPopupRow::Option { idx, opt } => build_option_row(
                    cx,
                    args.key,
                    idx,
                    opt,
                    &args.cur_selected,
                    args.active_idx,
                    args.at_max,
                    args.is_multi,
                    opt_h,
                    &args.emit_choose,
                    &args.close_handler,
                    args.option_render.as_ref(),
                    &args.parts,
                ),
            };
            col_list = col_list.child(child);
        }
        col_list
    };

    let body = if let Some(render_popup) = args.popup_render {
        render_popup(cx, list)
    } else {
        list
    };

    args.parts.apply_part(SelectPart::Popup, popup.child(body), theme)
}
