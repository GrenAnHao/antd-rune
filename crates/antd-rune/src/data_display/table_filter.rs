//! Ant Design `Table` column filter definitions, `WidgetStore` state, and `cx.push_popup(...)`
//! filter dropdown panel (`Data Display`).

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_display::collapse_desc::Empty;
use crate::data_entry::choice::Checkbox;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PopupFrame};
use crate::types::{ComponentSize, Placement};

/// One selectable filter option inside a `TableColumn`'s filter menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableFilterOption {
    pub text: String,
    pub value: String,
}

impl TableFilterOption {
    pub fn new(text: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            value: value.into(),
        }
    }
}

pub(crate) type TableFilterHandler = Rc<dyn Fn(rune::StateAccess<'_>, &str, &[String], &mut Tx)>;

#[derive(Clone, Default, Debug)]
pub(crate) struct TableFilterUiState {
    pub(crate) open_col: Option<String>,
    pub(crate) draft_keys: HashMap<String, Vec<String>>,
    pub(crate) applied_keys: HashMap<String, Vec<String>>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_filter_trigger_and_popup(
    cx: &UiCtx,
    table_key: &str,
    col_key: &str,
    filters: &[TableFilterOption],
    filter_multiple: bool,
    filter_icon: Option<IconSource>,
    active_applied: &[String],
    controlled: bool,
    on_filter: Option<&TableFilterHandler>,
    ui_state: &TableFilterUiState,
) -> El {
    let theme = cx.theme();
    let table_loc = &cx.locale().table;
    let store = cx.store();
    let scope = cx.scope();

    let trig_key = format!("{table_key}/filter-trig-{col_key}");
    let is_open = ui_state.open_col.as_deref() == Some(col_key);
    let is_filtered = !active_applied.is_empty();

    let ic_src = filter_icon.unwrap_or_else(|| (&crate::icons::FILTER).into());
    let mut ic = AntIcon::new(ic_src)
        .size(12.0)
        .color(if is_filtered {
            theme.primary.base
        } else {
            theme.color_text_quaternary
        });
    if !is_filtered {
        ic = ic.group_color(theme.color_text_secondary);
    }

    let st_trig = store.clone();
    let sc_trig = scope.to_owned();
    let tk_trig = table_key.to_owned();
    let ck_trig = col_key.to_owned();
    let applied_init = active_applied.to_vec();

    let trigger = el()
        .key(trig_key.clone())
        .role("button")
        .label(table_loc.filter_title.clone())
        .help(table_loc.filter_title.clone())
        .help_delay(0.1)
        .w(22.0)
        .h(22.0)
        .radius(theme.border_radius_sm)
        .center()
        .fill(if is_open {
            theme.color_fill_secondary
        } else {
            Color::TRANSPARENT
        })
        .hover_group_pointer()
        .hover_fill(theme.color_fill_tertiary)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(rune::TxHandler::from_erased(move |_, _| {
            st_trig.update(&sc_trig, &tk_trig, TableFilterUiState::default, |state| {
                if state.open_col.as_deref() == Some(ck_trig.as_str()) {
                    state.open_col = None;
                } else {
                    state.open_col = Some(ck_trig.clone());
                    let seed = if controlled {
                        applied_init.clone()
                    } else {
                        state.applied_keys.get(&ck_trig).cloned().unwrap_or_default()
                    };
                    state.draft_keys.insert(ck_trig.clone(), seed);
                }
            });
        }))
        .child(ic.build(cx));

    if !is_open {
        return trigger;
    }

    let st_close = store.clone();
    let sc_close = scope.to_owned();
    let tk_close = table_key.to_owned();
    let close_h = rune::TxHandler::from_erased(move |_, _| {
        st_close.update(&sc_close, &tk_close, TableFilterUiState::default, |state| {
            state.open_col = None;
        });
    });

    cx.push_popup(rune_headless::scrim_handler(
        format!("{table_key}/filter-scrim-{col_key}"),
        close_h.clone(),
    ));

    let draft_selected = ui_state
        .draft_keys
        .get(col_key)
        .cloned()
        .unwrap_or_else(|| active_applied.to_vec());

    let body = if filters.is_empty() {
        el().w_full()
            .px(12.0)
            .py(12.0)
            .center()
            .child(
                Empty::new()
                    .simple(true)
                    .description(table_loc.filter_empty_text.clone())
                    .build(cx),
            )
    } else {
        let mut list = col().w_full().max_h(220.0).padding(4.0).gap(2.0);
        for opt in filters {
            let checked = draft_selected.iter().any(|v| v == &opt.value);
            let st_opt = store.clone();
            let sc_opt = scope.to_owned();
            let tk_opt = table_key.to_owned();
            let ck_opt = col_key.to_owned();
            let val_opt = opt.value.clone();

            let row_el = if filter_multiple {
                let mut cb = Checkbox::new(
                    format!("{table_key}/filter-chk-{col_key}-{}", opt.value),
                    checked,
                )
                .label(opt.text.clone());
                cb = cb.on_press_handler(rune::TxHandler::from_erased(move |_, _| {
                    st_opt.update(&sc_opt, &tk_opt, TableFilterUiState::default, |state| {
                        let entry = state.draft_keys.entry(ck_opt.clone()).or_default();
                        if let Some(pos) = entry.iter().position(|v| v == &val_opt) {
                            entry.remove(pos);
                        } else {
                            entry.push(val_opt.clone());
                        }
                    });
                }));
                row()
                    .key(format!("{table_key}/filter-opt-{col_key}-{}", opt.value))
                    .w_full()
                    .px(8.0)
                    .py(5.0)
                    .radius(theme.border_radius_sm)
                    .hover_fill(theme.color_fill_tertiary)
                    .child(cb.build(cx))
            } else {
                row()
                    .key(format!("{table_key}/filter-opt-{col_key}-{}", opt.value))
                    .role("menuitemradio")
                    .checked(checked)
                    .w_full()
                    .px(10.0)
                    .py(6.0)
                    .gap(8.0)
                    .center_y()
                    .radius(theme.border_radius_sm)
                    .fill(if checked {
                        theme.primary.bg
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover_fill(if checked {
                        theme.primary.bg_hover
                    } else {
                        theme.color_fill_tertiary
                    })
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |_, _| {
                        st_opt.update(&sc_opt, &tk_opt, TableFilterUiState::default, |state| {
                            let entry = state.draft_keys.entry(ck_opt.clone()).or_default();
                            if entry.as_slice() == [val_opt.as_str()] {
                                entry.clear();
                            } else {
                                *entry = vec![val_opt.clone()];
                            }
                        });
                    }))
                    .child(
                        text(opt.text.clone())
                            .font(if checked {
                                theme.font_strong()
                            } else {
                                theme.font_base()
                            })
                            .color(if checked {
                                theme.primary.base
                            } else {
                                theme.color_text
                            }),
                    )
            };
            list = list.child(row_el);
        }
        list
    };

    let st_rst = store.clone();
    let sc_rst = scope.to_owned();
    let tk_rst = table_key.to_owned();
    let ck_rst = col_key.to_owned();
    let reset_btn = Button::new(table_loc.filter_reset.clone())
        .key(format!("{table_key}/filter-reset-{col_key}"))
        .link_btn()
        .size(ComponentSize::Small)
        .disabled(draft_selected.is_empty())
        .on_press_handler(rune::TxHandler::from_erased(move |_, _| {
            st_rst.update(&sc_rst, &tk_rst, TableFilterUiState::default, |state| {
                state.draft_keys.insert(ck_rst.clone(), Vec::new());
            });
        }))
        .build(cx);

    let st_ok = store.clone();
    let sc_ok = scope.to_owned();
    let tk_ok = table_key.to_owned();
    let ck_ok = col_key.to_owned();
    let user_filter = on_filter.cloned();
    let ok_btn = Button::new(table_loc.filter_confirm.clone())
        .key(format!("{table_key}/filter-confirm-{col_key}"))
        .primary()
        .size(ComponentSize::Small)
        .on_press_handler(rune::TxHandler::from_erased(move |s, tx| {
            let mut committed = Vec::new();
            st_ok.update(&sc_ok, &tk_ok, TableFilterUiState::default, |state| {
                state.open_col = None;
                committed = state.draft_keys.get(&ck_ok).cloned().unwrap_or_default();
                state.applied_keys.insert(ck_ok.clone(), committed.clone());
            });
            if let Some(cb) = &user_filter {
                cb(s, &ck_ok, &committed, tx);
            }
        }))
        .build(cx);

    let footer = row()
        .w_full()
        .px(8.0)
        .py(7.0)
        .justify_between()
        .center_y()
        .gap(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_border_secondary)
        .child(reset_btn)
        .child(ok_btn);

    let popup = PopupFrame::new(format!("{table_key}/filter-popup-{col_key}"), trig_key)
        .placement(Placement::BottomRight)
        .min_width(140.0)
        .max_width(260.0)
        .padding(0.0)
        .child_gap(0.0)
        .label(table_loc.filter_title.clone())
        .on_close(close_h)
        .child(body)
        .child(footer)
        .build(cx);

    cx.push_popup(popup);
    trigger
}
