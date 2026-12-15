//! `pageSize` `Select` changer dropdown and keyboard navigation for `Pagination`.

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, Tx, row, text};

use super::pagination_parts::{
    PaginationUiState, compute_next_page_for_size, update_pagination_ui,
};
use super::{PageChangeHandler, PageSizeChangeHandler};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, PopupFrame};
use crate::types::{ComponentSize, Placement, Variant};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_size_changer(
    cx: &UiCtx,
    pg_key: &str,
    ui_snap: &PaginationUiState,
    current: usize,
    page_size: usize,
    total: usize,
    raw_options: &[usize],
    items_per_page_override: Option<&str>,
    size: ComponentSize,
    item_sz: f32,
    disabled: bool,
    size_controlled: bool,
    page_controlled: bool,
    on_page_size_change: Option<PageSizeChangeHandler>,
    on_change: Option<PageChangeHandler>,
) -> El {
    let theme = cx.theme();
    let pg_loc = &cx.locale().pagination;
    let store = cx.store();
    let scope = cx.scope();

    let mut options: Vec<usize> = raw_options.iter().copied().map(|n| n.max(1)).collect();
    if !options.contains(&page_size) {
        options.push(page_size);
    }
    options.sort_unstable();
    options.dedup();
    if options.is_empty() {
        options.push(page_size);
    }

    let format_option = |sz: usize| -> String {
        match items_per_page_override {
            Some(suf) if suf.starts_with(' ') => format!("{sz}{suf}"),
            Some(suf) => format!("{sz} {suf}"),
            None => pg_loc.format_items_per_page(sz),
        }
    };

    let trigger_key = format!("{pg_key}/size-changer");
    let is_open = !disabled && ui_snap.size_open;
    let font = theme.size_font(size);
    let pad_x = if size == ComponentSize::Small { 7.0 } else { 11.0 };

    let mut trig = row()
        .key(trigger_key.clone())
        .role("combobox")
        .label(pg_loc.page_size.clone())
        .expanded(is_open)
        .w_fit()
        .h(item_sz)
        .px(pad_x)
        .gap(6.0)
        .center_y()
        .focusable(!disabled)
        .keyboard_focus_only()
        .child(
            text(format_option(page_size))
                .font(font)
                .color(if disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text
                }),
        )
        .child(
            AntIcon::new(if is_open {
                &crate::icons::UP
            } else {
                &crate::icons::DOWN
            })
            .size(12.0)
            .color(if disabled {
                theme.color_text_disabled
            } else {
                theme.color_text_quaternary
            })
            .build(cx),
        );
    trig = FieldChrome::new(trigger_key.clone())
        .variant(Variant::Outlined)
        .size(size)
        .disabled(disabled)
        .focused(is_open)
        .track_focus_within(false)
        .apply(trig, cx);

    if disabled {
        return trig.disabled(true);
    }

    let store_apply = store.clone();
    let scope_apply = scope.to_owned();
    let k_apply = pg_key.to_owned();
    let emit_size = Rc::new(move |mut s: rune::StateAccess<'_>, next_sz: usize, tx: &mut Tx| {
        let next_cur = compute_next_page_for_size(current, total, next_sz);
        update_pagination_ui(
            &store_apply,
            &scope_apply,
            &k_apply,
            current,
            page_size,
            |st| {
                st.size_open = false;
                st.size_active_idx = None;
                if !size_controlled {
                    st.page_size = next_sz;
                }
                if !page_controlled {
                    st.page = next_cur;
                }
            },
        );
        if let Some(h) = &on_page_size_change {
            h(s.reborrow(), next_cur, next_sz, tx);
        }
        if let Some(h) = &on_change {
            h(s, next_cur, tx);
        }
    });

    let store_tog = store.clone();
    let scope_tog = scope.to_owned();
    let k_tog = pg_key.to_owned();
    let cur_idx_in_opts = options.iter().position(|&v| v == page_size);
    let toggle_h = rune::TxHandler::from_erased(move |_, tx| {
        update_pagination_ui(&store_tog, &scope_tog, &k_tog, current, page_size, |st| {
            st.size_open = !st.size_open;
            st.size_active_idx = if st.size_open { cur_idx_in_opts } else { None };
        });
        tx.instant();
    });

    let store_close = store.clone();
    let scope_close = scope.to_owned();
    let k_close = pg_key.to_owned();
    let ret_key = trigger_key.clone();
    let close_h = rune::TxHandler::from_erased(move |_, tx| {
        update_pagination_ui(
            &store_close,
            &scope_close,
            &k_close,
            current,
            page_size,
            |st| {
                st.size_open = false;
                st.size_active_idx = None;
            },
        );
        tx.focus(&ret_key, false);
    });

    let opt_count = options.len();
    let make_kb = |open_now: bool| {
        let (store_kb, scope_kb, k_kb, opts_kb, em_kb, cl_kb, tog_kb) = (
            store.clone(),
            scope.to_owned(),
            pg_key.to_owned(),
            options.clone(),
            emit_size.clone(),
            close_h.clone(),
            toggle_h.clone(),
        );
        KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match &ev.key {
            Key::Down | Key::Up => {
                if !open_now {
                    tog_kb.call(s, tx);
                    return true;
                }
                let delta: isize = if ev.key == Key::Down { 1 } else { -1 };
                update_pagination_ui(&store_kb, &scope_kb, &k_kb, current, page_size, |st| {
                    let next_i = match st.size_active_idx {
                        Some(i) => (i as isize + delta).rem_euclid(opt_count as isize) as usize,
                        None if delta >= 0 => 0,
                        None => opt_count.saturating_sub(1),
                    };
                    st.size_active_idx = Some(next_i);
                });
                true
            }
            Key::Enter => {
                if !open_now {
                    tog_kb.call(s, tx);
                    return true;
                }
                let pick_i = store_kb
                    .get::<PaginationUiState>(&scope_kb, &k_kb)
                    .and_then(|st| st.size_active_idx)
                    .filter(|&i| i < opts_kb.len())
                    .or(cur_idx_in_opts)
                    .unwrap_or(0);
                if let Some(&opt_sz) = opts_kb.get(pick_i) {
                    em_kb(s, opt_sz, tx);
                }
                true
            }
            Key::Escape if open_now => {
                cl_kb.call(s, tx);
                true
            }
            _ => false,
        })
    };

    trig = trig
        .cursor(Cursor::Pointer)
        .on_press(toggle_h.clone())
        .on_key_handler(make_kb(is_open));

    if is_open {
        trig = trig.on_escape_handler(close_h.clone());

        cx.push_popup(rune_headless::scrim_handler(
            format!("{trigger_key}/scrim"),
            close_h.clone(),
        ));

        let pop_min_w = match size {
            ComponentSize::Small => 92.0,
            ComponentSize::Middle => 104.0,
            ComponentSize::Large => 114.0,
        };
        let active_idx = ui_snap.size_active_idx.filter(|&i| i < options.len());
        let mut opt_rows = Vec::with_capacity(options.len());
        for (i, &opt) in options.iter().enumerate() {
            let sel = opt == page_size;
            let kb_active = active_idx == Some(i);
            let row_bg = if sel && kb_active {
                theme.primary.bg_hover
            } else if sel {
                theme.primary.bg
            } else if kb_active {
                theme.color_fill_tertiary
            } else {
                Color::TRANSPARENT
            };
            let em = emit_size.clone();
            let opt_lbl = format_option(opt);
            let mut opt_row = row()
                .key(format!("{trigger_key}/opt-{i}"))
                .role("option")
                .label(opt_lbl.clone())
                .a11y_selected(sel)
                .w_full()
                .h(theme.control_height)
                .px(12.0)
                .gap(8.0)
                .center_y()
                .justify_between()
                .radius(theme.border_radius_sm)
                .fill(row_bg)
                .hover_fill(if sel {
                    theme.primary.bg_hover
                } else {
                    theme.color_fill_tertiary
                })
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| em(s, opt, tx)))
                .child(
                    text(opt_lbl)
                        .font(if sel {
                            theme.font_strong()
                        } else {
                            theme.font_base()
                        })
                        .color(if sel {
                            theme.primary.base
                        } else {
                            theme.color_text
                        }),
                );
            if sel {
                opt_row = opt_row.child(
                    AntIcon::new(&crate::icons::CHECK)
                        .size(12.0)
                        .color(theme.primary.base)
                        .build(cx),
                );
            }
            opt_rows.push(opt_row);
        }

        let popup = PopupFrame::new(format!("{trigger_key}/popup"), trigger_key)
            .role("listbox")
            .placement(Placement::BottomLeft)
            .gap(4.0)
            .min_width(pop_min_w)
            .padding(4.0)
            .child_gap(2.0)
            .on_close(close_h.clone())
            .children(opt_rows)
            .build(cx)
            .on_key_handler(make_kb(true));
        cx.push_popup(popup);
    }

    trig
}
