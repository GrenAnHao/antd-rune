//! Shared `Transfer` UI parts, search bar, selection dropdown menu, and shuttle operation
//! buttons (`Data Entry`).

use std::collections::HashSet;
use std::rc::Rc;

use rune::{Cursor, El, Key, KeyEvent, KeyHandler, Tx, TxHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, PopupFrame};
use crate::types::{ComponentSize, Placement};

/// Semantic sub-parts of [`super::transfer_upload::Transfer`] customizable via `PartModifiers`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferPart {
    Root,
    LeftPanel,
    RightPanel,
    Header,
    Body,
    Row,
    Footer,
    Operations,
    SearchInput,
    Pagination,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TransferSearchState(pub(crate) String, pub(crate) String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TransferPageState {
    pub(crate) left: usize,
    pub(crate) right: usize,
}

impl Default for TransferPageState {
    fn default() -> Self {
        Self { left: 1, right: 1 }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TransferMenuState {
    pub(crate) left_open: bool,
    pub(crate) right_open: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ShuttleBtnCfg<'a> {
    pub(crate) base_key: &'a str,
    pub(crate) can_right: bool,
    pub(crate) can_left: bool,
    pub(crate) one_way: bool,
    pub(crate) operations: Option<&'a (String, String)>,
    pub(crate) right_icon: Option<&'a IconSource>,
    pub(crate) left_icon: Option<&'a IconSource>,
    pub(crate) right_loading: bool,
    pub(crate) left_loading: bool,
}

pub(crate) fn build_shuttle_ops(
    cx: &UiCtx,
    cfg: ShuttleBtnCfg<'_>,
    on_right: Option<TxHandler>,
    on_left: Option<TxHandler>,
    parts: &PartModifiers<TransferPart>,
) -> El {
    let theme = cx.theme();
    let r_icon = cfg
        .right_icon
        .cloned()
        .unwrap_or_else(|| IconSource::from(&crate::icons::RIGHT));
    let mut btn_right = if let Some((r_lbl, _)) = cfg.operations {
        Button::new(r_lbl.clone()).icon(r_icon)
    } else {
        Button::icon_only(r_icon)
    }
    .key(format!("{}/to-right", cfg.base_key))
    .size(ComponentSize::Small)
    .primary()
    .loading(cfg.right_loading)
    .disabled(!cfg.can_right);
    if cfg.can_right
        && let Some(h) = on_right
    {
        btn_right = btn_right.on_press_handler(h);
    }
    let mut ops_col = col()
        .gap(4.0)
        .child(btn_right.build(cx).label("Move selected to target"));

    if !cfg.one_way {
        let l_icon = cfg
            .left_icon
            .cloned()
            .unwrap_or_else(|| IconSource::from(&crate::icons::LEFT));
        let mut btn_left = if let Some((_, l_lbl)) = cfg.operations {
            Button::new(l_lbl.clone()).icon(l_icon)
        } else {
            Button::icon_only(l_icon)
        }
        .key(format!("{}/to-left", cfg.base_key))
        .size(ComponentSize::Small)
        .primary()
        .loading(cfg.left_loading)
        .disabled(!cfg.can_left);
        if cfg.can_left
            && let Some(h) = on_left
        {
            btn_left = btn_left.on_press_handler(h);
        }
        ops_col = ops_col.child(btn_left.build(cx).label("Move selected to source"));
    }

    parts.apply_part(TransferPart::Operations, ops_col, theme)
}

pub(crate) fn build_panel_search_bar(
    cx: &UiCtx,
    base_key: &str,
    side_name: &str,
    title: &str,
    is_right: bool,
    query: &str,
    all_disabled: bool,
    parts: &PartModifiers<TransferPart>,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let store = cx.store();
    let scope = cx.scope();

    let sk = format!("{base_key}/{side_name}-search");
    let focus_sk = sk.clone();
    let k_q = base_key.to_owned();
    let st_q = store.clone();
    let sc_q = scope.to_owned();
    let search_lbl = if title.is_empty() {
        locale.transfer.search_placeholder.clone()
    } else {
        format!("{} {title}", locale.transfer.search_placeholder)
    };
    let mut sb = row()
        .key(sk)
        .role("textbox")
        .label(search_lbl)
        .w_full()
        .h(28.0)
        .px(8.0)
        .gap(6.0)
        .center_y()
        .radius(theme.border_radius_sm)
        .fill(if all_disabled {
            theme.color_bg_container_disabled
        } else {
            theme.color_bg_container
        })
        .border(1.0, theme.color_border)
        .border_layout()
        .focusable(!all_disabled)
        .focus_on_press()
        .child(
            AntIcon::new(&crate::icons::SEARCH)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .build(cx),
        )
        .child(
            text(if query.is_empty() {
                locale.transfer.search_placeholder.clone()
            } else {
                query.to_owned()
            })
            .grow(1.0)
            .truncate()
            .font(theme.font_sm())
            .color(if query.is_empty() {
                theme.color_text_placeholder
            } else {
                theme.color_text
            }),
        );
    if !all_disabled {
        sb = sb
            .hover_border(theme.primary.hover)
            .focus_border(theme.primary.base)
            .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
            .cursor(Cursor::Text)
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_sk, false);
            }))
            .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| match &ev.key {
                Key::Text(txt) if !txt.chars().all(char::is_control) => {
                    let _ = st_q.update::<TransferSearchState>(
                        &sc_q,
                        &k_q,
                        TransferSearchState::default,
                        |entry| {
                            if is_right {
                                entry.1.push_str(txt);
                            } else {
                                entry.0.push_str(txt);
                            }
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Backspace => {
                    let _ = st_q.update::<TransferSearchState>(
                        &sc_q,
                        &k_q,
                        TransferSearchState::default,
                        |entry| {
                            if is_right {
                                entry.1.pop();
                            } else {
                                entry.0.pop();
                            }
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Escape => {
                    let _ = st_q.update::<TransferSearchState>(
                        &sc_q,
                        &k_q,
                        TransferSearchState::default,
                        |entry| {
                            if is_right {
                                entry.1.clear();
                            } else {
                                entry.0.clear();
                            }
                        },
                    );
                    tx.instant();
                    true
                }
                _ => false,
            }));
        if !query.is_empty() {
            let k_c = base_key.to_owned();
            let st_c = store.clone();
            let sc_c = scope.to_owned();
            sb = sb.child(
                el().key(format!("{base_key}/{side_name}-search-clear"))
                    .role("button")
                    .label("Clear search")
                    .w(16.0)
                    .h(16.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .hover_group_pointer()
                    .keyboard_focus_only()
                    .on_press(TxHandler::from_erased(move |_, tx| {
                        let _ = st_c.update::<TransferSearchState>(
                            &sc_c,
                            &k_c,
                            TransferSearchState::default,
                            |entry| {
                                if is_right {
                                    entry.1.clear();
                                } else {
                                    entry.0.clear();
                                }
                            },
                        );
                        tx.instant();
                    }))
                    .child(
                        AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                            .size(12.0)
                            .color(theme.color_text_quaternary)
                            .group_color(theme.color_text_tertiary)
                            .build(cx),
                    ),
            );
        }
    } else {
        sb = sb.disabled(true).cursor(Cursor::NotAllowed);
    }
    let sb = parts.apply_part(TransferPart::SearchInput, sb, theme);
    el().w_full().px(12.0).pt(10.0).pb(4.0).child(sb)
}

pub(crate) fn build_selection_menu_popup(
    cx: &UiCtx,
    base_key: &str,
    side_name: &str,
    is_right: bool,
    trigger_key: &str,
    all_keys: Vec<String>,
    page_keys: Vec<String>,
    checked: &[String],
    on_replace: Rc<dyn Fn(rune::StateAccess<'_>, bool, Vec<String>, &mut Tx)>,
) {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let menu_key = format!("{base_key}/{side_name}-menu");
    let checked_set: HashSet<&str> = checked.iter().map(String::as_str).collect();

    let close_st = store.clone();
    let close_sc = scope.to_owned();
    let close_k = base_key.to_owned();
    let close_fn = Rc::new(move |tx: &mut Tx| {
        let _ = close_st.update::<TransferMenuState>(
            &close_sc,
            &close_k,
            TransferMenuState::default,
            |m| {
                if is_right {
                    m.right_open = false;
                } else {
                    m.left_open = false;
                }
            },
        );
        tx.instant();
    });

    let item_btn = |lbl: &str, k_suffix: &str, next_keys: Vec<String>| -> El {
        let rep = on_replace.clone();
        let cl = close_fn.clone();
        row()
            .key(format!("{menu_key}/{k_suffix}"))
            .role("menuitem")
            .label(lbl.to_owned())
            .w_full()
            .h(28.0)
            .px(10.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .cursor(Cursor::Pointer)
            .hover_fill(theme.color_fill_tertiary)
            .preserve_focus_on_press(true)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(TxHandler::from_erased(move |s, tx| {
                rep(s, is_right, next_keys.clone(), tx);
                cl(tx);
            }))
            .child(text(lbl.to_owned()).font(theme.font_sm()).color(theme.color_text))
    };

    let mut inverted: Vec<String> = checked
        .iter()
        .filter(|k| !page_keys.contains(k))
        .cloned()
        .collect();
    for pk in &page_keys {
        if !checked_set.contains(pk.as_str()) {
            inverted.push(pk.clone());
        }
    }

    let mut all_merged = checked.to_vec();
    for k in &all_keys {
        if !all_merged.contains(k) {
            all_merged.push(k.clone());
        }
    }

    let mut page_merged = checked.to_vec();
    for k in &page_keys {
        if !page_merged.contains(k) {
            page_merged.push(k.clone());
        }
    }

    let content = col()
        .w(156.0)
        .gap(2.0)
        .child(item_btn("Select all", "all", all_merged))
        .child(item_btn("Select current page", "page", page_merged))
        .child(item_btn("Invert current page", "invert", inverted))
        .child(item_btn("Deselect all", "none", Vec::new()));

    let cl_scrim = close_fn.clone();
    cx.push_popup(rune_headless::scrim_handler(
        format!("{menu_key}/scrim"),
        TxHandler::any(move |tx| cl_scrim(tx)),
    ));
    let cl_esc = close_fn;
    let popup = PopupFrame::new(menu_key, trigger_key)
        .placement(Placement::BottomLeft)
        .gap(4.0)
        .padding(4.0)
        .role("menu")
        .focus_return(trigger_key)
        .on_close(TxHandler::any(move |tx| cl_esc(tx)))
        .child(content)
        .build(cx);
    cx.push_popup(popup);
}
