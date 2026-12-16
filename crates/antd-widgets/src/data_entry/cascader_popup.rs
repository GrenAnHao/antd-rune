//! Shared multi-column list, search list, search input, and anchored popup builders
//! for [`Cascader`](super::Cascader) and [`CascaderPanel`](super::CascaderPanel).

use rune::{Color, Cursor, El, KeyHandler, ScrollSpec, Tx, TxHandler, col, el, row, text};

use super::cascader_parts::{
    CascaderCheckedStrategy, CascaderExpandTrigger, CascaderLoadDataHandler,
    CascaderMultiPathHandler, CascaderNode, CascaderOptionRender, CascaderPart,
    CascaderPathHandler, CascaderPopupRender, CascaderSearchHandler,
    CascaderSearchItem, CascaderSearchRender, CascaderUiState, cascader_check_box,
    collect_leaf_paths, format_paths_for_strategy, render_cascader_empty,
    render_highlighted_search_path,
};
use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::data_entry::select::clear_button;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, MotionPrimitives, PartModifiers, Slot};
use crate::types::Placement;

pub(crate) struct CascaderColumnsArgs<'a> {
    pub(crate) widget_key: &'a str,
    pub(crate) nodes: &'a [CascaderNode],
    pub(crate) active_cols_path: &'a [String],
    pub(crate) active_cursor: Option<(usize, usize)>,
    pub(crate) checked_leaves: &'a [Vec<String>],
    pub(crate) multiple: bool,
    pub(crate) change_on_select: bool,
    pub(crate) expand_trigger: CascaderExpandTrigger,
    pub(crate) strategy: CascaderCheckedStrategy,
    pub(crate) expand_icon: Option<&'a IconSource>,
    pub(crate) expand_slot: Option<&'a Slot>,
    pub(crate) option_render: Option<&'a CascaderOptionRender>,
    pub(crate) in_popup: bool,
    pub(crate) empty_text: String,
    pub(crate) not_found_slot: Option<Slot>,
    pub(crate) parts: &'a PartModifiers<CascaderPart>,
    pub(crate) emit_change: &'a CascaderPathHandler,
    pub(crate) emit_multi: &'a CascaderMultiPathHandler,
    pub(crate) on_load_data: Option<&'a CascaderLoadDataHandler>,
    pub(crate) close_handler: Option<&'a TxHandler>,
}

pub(crate) fn render_cascader_columns(cx: &UiCtx, args: CascaderColumnsArgs<'_>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    if args.nodes.is_empty() {
        let emp = render_cascader_empty(cx, args.empty_text, args.not_found_slot);
        return args.parts.apply_part(CascaderPart::Empty, emp, theme);
    }

    let mut cols_row = row().gap(0.0);
    let mut level_nodes: &[CascaderNode] = args.nodes;
    let mut prefix_path = Vec::new();
    let mut depth = 0usize;

    loop {
        let active_val = args.active_cols_path.get(depth).cloned();
        let mut col_list = col()
            .key(format!("{}/col-{depth}", args.widget_key))
            .min_w(120.0)
            .hit()
            .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()))
            .padding(theme.padding_xxs)
            .gap(2.0)
            .scroll(ScrollSpec { stick_bottom: false });
        col_list = if args.in_popup {
            col_list.h(180.0)
        } else {
            col_list.max_h(180.0)
        };
        if depth > 0 {
            col_list = col_list
                .border_sides([0.0, 0.0, 0.0, 1.0], theme.color_split)
                .border_layout();
        }

        let mut next_nodes: Option<&[CascaderNode]> = None;
        for (i, node) in level_nodes.iter().enumerate() {
            let is_active = active_val.as_deref() == Some(node.value.as_str());
            let is_kb = args.active_cursor == Some((depth, i));
            if is_active && !node.disabled && !node.children.is_empty() {
                next_nodes = Some(&node.children);
            }
            let mut new_path = prefix_path.clone();
            new_path.push(node.value.clone());
            let is_leaf = node.node_is_leaf();

            let row_bg = if node.disabled {
                Color::TRANSPARENT
            } else if is_active {
                theme.primary.bg
            } else if is_kb {
                theme.color_fill_tertiary
            } else {
                Color::TRANSPARENT
            };

            let mut item = row()
                .key(format!("{}/col-{depth}-item-{i}", args.widget_key))
                .role("menuitem")
                .label(node.label.clone())
                .w_full()
                .h(32.0)
                .px(12.0)
                .gap(8.0)
                .center_y()
                .radius(theme.border_radius_sm)
                .fill(row_bg)
                .preserve_focus_on_press(true)
                .keyboard_focus_only();

            if args.multiple {
                let mut node_leaves = Vec::new();
                collect_leaf_paths(node, &prefix_path, &mut node_leaves);
                let sel_cnt = node_leaves
                    .iter()
                    .filter(|lp| args.checked_leaves.contains(lp))
                    .count();
                let all_checked = !node_leaves.is_empty() && sel_cnt == node_leaves.len();
                let indet = sel_cnt > 0 && sel_cnt < node_leaves.len();
                let mut chk_el = el()
                    .key(format!("{}/col-{depth}-chk-{i}", args.widget_key))
                    .w(18.0)
                    .h(18.0)
                    .center()
                    .preserve_focus_on_press(true)
                    .keyboard_focus_only()
                    .child(cascader_check_box(cx, all_checked, indet, node.disabled));
                if !node.disabled {
                    let cur_leaves = args.checked_leaves.to_vec();
                    let em = args.emit_multi.clone();
                    let all_nodes_s = args.nodes.to_vec();
                    let strat = args.strategy;
                    chk_el = chk_el
                        .cursor(Cursor::Pointer)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            let mut next = cur_leaves.clone();
                            if all_checked {
                                next.retain(|p| !node_leaves.contains(p));
                            } else {
                                for lp in &node_leaves {
                                    if !next.contains(lp) {
                                        next.push(lp.clone());
                                    }
                                }
                            }
                            let formatted = format_paths_for_strategy(&all_nodes_s, &next, strat);
                            em(s, formatted, tx);
                        }));
                }
                chk_el = args.parts.apply_part(CascaderPart::Checkbox, chk_el, theme);
                item = item.child(chk_el);
            }

            let lbl_color = if node.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text
            };
            let lbl_node = if let Some(render_opt) = args.option_render {
                el().grow(1.0).min_w(0.0).child(render_opt(cx, node))
            } else {
                text(node.label.clone())
                    .grow(1.0)
                    .truncate()
                    .font(if is_active && !node.disabled {
                        theme.font_strong()
                    } else {
                        theme.font_base()
                    })
                    .color(lbl_color)
            };

            let trailing = if node.loading {
                Some(
                    AntIcon::new(&crate::icons::LOADING)
                        .size(11.0)
                        .color(theme.color_text_tertiary)
                        .spin(true)
                        .build(cx),
                )
            } else if !is_leaf {
                let ic_c = if node.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text_tertiary
                };
                if let Some(slot) = args.expand_slot {
                    Some(el().color(ic_c).child(slot.render_styled(cx, theme.font_sm(), ic_c)))
                } else {
                    let glyph = args
                        .expand_icon
                        .cloned()
                        .unwrap_or_else(|| IconSource::from(&crate::icons::RIGHT));
                    Some(AntIcon::new(glyph).size(11.0).color(ic_c).build(cx))
                }
            } else {
                None
            };

            let mut action_area = row().grow(1.0).min_w(0.0).h_full().gap(8.0).center_y().child(lbl_node);
            if let Some(tr) = trailing {
                action_area = action_area.child(tr);
            }

            if node.disabled {
                item = item.disabled(true).cursor(Cursor::NotAllowed).child(action_area);
            } else {
                let k_exp = args.widget_key.to_owned();
                let store_exp = store.clone();
                let scope_exp = scope.to_owned();
                let path_press = new_path.clone();
                let chg_h = args.emit_change.clone();
                let em_m = args.emit_multi.clone();
                let cl_h = args.close_handler.cloned();
                let load_h = args.on_load_data.cloned();
                let need_lazy = node.children.is_empty() && node.is_leaf == Some(false) && !node.loading;
                let cos = args.change_on_select;
                let is_multi = args.multiple;
                let cur_leaves = args.checked_leaves.to_vec();
                let all_nodes_s = args.nodes.to_vec();
                let strat = args.strategy;

                if args.expand_trigger == CascaderExpandTrigger::Hover {
                    let path_hov = new_path.clone();
                    let k_hov = k_exp.clone();
                    let store_hov = store.clone();
                    let scope_hov = scope.to_owned();
                    let act_path_snap = args.active_cols_path.to_vec();
                    let load_hov = load_h.clone();
                    item = item.on_hover_change_any(move |hovered, tx| {
                        if hovered && act_path_snap != path_hov {
                            store_hov.update(&scope_hov, &k_hov, CascaderUiState::default, |st| {
                                st.expanded = Some(path_hov.clone());
                                st.active_cursor = Some((depth, i));
                            });
                            let _ = &load_hov;
                        } else if !hovered {
                            tx.live_only();
                        }
                    });
                }

                let press_h = TxHandler::from_erased(move |mut s, tx| {
                    store_exp.update(&scope_exp, &k_exp, CascaderUiState::default, |st| {
                        st.expanded = Some(path_press.clone());
                        st.active_cursor = Some((depth, i));
                    });
                    if need_lazy && let Some(lh) = &load_h {
                        lh(s.reborrow(), path_press.clone(), tx);
                    }
                    if is_multi {
                        if is_leaf {
                            let mut next = cur_leaves.clone();
                            if let Some(pos) = next.iter().position(|p| p == &path_press) {
                                next.remove(pos);
                            } else {
                                next.push(path_press.clone());
                            }
                            let formatted = format_paths_for_strategy(&all_nodes_s, &next, strat);
                            em_m(s, formatted, tx);
                        }
                    } else if is_leaf {
                        chg_h(s.reborrow(), path_press.clone(), tx);
                        if let Some(cl) = &cl_h {
                            cl.call(s, tx);
                        }
                    } else if cos {
                        chg_h(s, path_press.clone(), tx);
                    }
                });

                item = item
                    .hover_fill(if is_active {
                        theme.primary.bg
                    } else {
                        theme.color_fill_tertiary
                    })
                    .cursor(Cursor::Pointer);
                if args.multiple {
                    action_area = action_area.preserve_focus_on_press(true).on_press(press_h);
                    item = item.child(action_area);
                } else {
                    item = item.on_press(press_h).child(action_area);
                }
            }
            col_list = col_list.child(args.parts.apply_part(CascaderPart::OptionItem, item, theme));
        }

        col_list = args.parts.apply_part(CascaderPart::Column, col_list, theme);
        cols_row = cols_row.child(col_list);
        if let Some(val) = active_val {
            prefix_path.push(val);
        }
        match next_nodes {
            Some(nn) => {
                level_nodes = nn;
                depth += 1;
            }
            None => break,
        }
    }

    cols_row
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_cascader_search_list(
    cx: &UiCtx,
    widget_key: &str,
    all_nodes: &[CascaderNode],
    matches: &[CascaderSearchItem],
    query: &str,
    checked_leaves: &[Vec<String>],
    search_cursor: Option<usize>,
    multiple: bool,
    strategy: CascaderCheckedStrategy,
    empty_text: String,
    not_found_slot: Option<Slot>,
    search_render: Option<&CascaderSearchRender>,
    parts: &PartModifiers<CascaderPart>,
    emit_change: &CascaderPathHandler,
    emit_multi: &CascaderMultiPathHandler,
    close_handler: &TxHandler,
) -> El {
    let theme = cx.theme();
    if matches.is_empty() {
        let emp = render_cascader_empty(cx, empty_text, not_found_slot);
        return parts.apply_part(CascaderPart::Empty, emp, theme);
    }

    let mut list = col()
        .key(format!("{widget_key}/search-list"))
        .min_w(220.0)
        .max_h(220.0)
        .padding(theme.padding_xxs)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false });

    for (idx, item) in matches.iter().enumerate() {
        let kb_hi = search_cursor == Some(idx) && !item.disabled;
        let path_vals = item.path_values.clone();
        let node_refs: Vec<&CascaderNode> = item.path_nodes.iter().collect();

        let label_el = if let Some(sr) = search_render {
            sr(cx, query, &node_refs)
        } else {
            render_highlighted_search_path(cx, &item.path_nodes, query, item.disabled)
        };

        let mut row_el = row()
            .key(format!("{widget_key}/search-item-{idx}"))
            .role("option")
            .label(
                item.path_nodes
                    .iter()
                    .map(|n| n.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" / "),
            )
            .w_full()
            .h(32.0)
            .px(12.0)
            .gap(8.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(if kb_hi {
                theme.color_fill_tertiary
            } else {
                Color::TRANSPARENT
            })
            .preserve_focus_on_press(true)
            .keyboard_focus_only();

        if multiple {
            let mut item_leaves = Vec::new();
            if let Some(target_node) = item.path_nodes.last() {
                let prefix = &path_vals[..path_vals.len().saturating_sub(1)];
                collect_leaf_paths(target_node, prefix, &mut item_leaves);
            }
            let all_checked =
                !item_leaves.is_empty() && item_leaves.iter().all(|lp| checked_leaves.contains(lp));
            let any_checked = item_leaves.iter().any(|lp| checked_leaves.contains(lp));
            let chk = cascader_check_box(
                cx,
                all_checked,
                any_checked && !all_checked,
                item.disabled,
            );
            row_el = row_el.child(parts.apply_part(CascaderPart::Checkbox, chk, theme));
        }

        row_el = row_el.child(el().grow(1.0).min_w(0.0).child(label_el));

        if item.disabled {
            row_el = row_el.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let chg_h = emit_change.clone();
            let em_m = emit_multi.clone();
            let cl_h = close_handler.clone();
            let cur_leaves = checked_leaves.to_vec();
            let nodes_s = all_nodes.to_vec();
            let target_node = item.path_nodes.last().cloned();
            row_el = row_el
                .hover_fill(theme.color_fill_tertiary)
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    if multiple {
                        let mut item_leaves = Vec::new();
                        if let Some(tn) = &target_node {
                            let prefix = &path_vals[..path_vals.len().saturating_sub(1)];
                            collect_leaf_paths(tn, prefix, &mut item_leaves);
                        }
                        let mut next = cur_leaves.clone();
                        let all_checked = !item_leaves.is_empty()
                            && item_leaves.iter().all(|lp| next.contains(lp));
                        if all_checked {
                            next.retain(|p| !item_leaves.contains(p));
                        } else {
                            for lp in item_leaves {
                                if !next.contains(&lp) {
                                    next.push(lp);
                                }
                            }
                        }
                        let formatted = format_paths_for_strategy(&nodes_s, &next, strategy);
                        em_m(s, formatted, tx);
                    } else {
                        chg_h(s.reborrow(), path_vals.clone(), tx);
                        cl_h.call(s, tx);
                    }
                }));
        }
        list = list.child(parts.apply_part(CascaderPart::OptionItem, row_el, theme));
    }
    list
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_cascader_popup(
    cx: &UiCtx,
    widget_key: &str,
    trigger_key: String,
    placement: Placement,
    show_search: bool,
    query: &str,
    search_placeholder: String,
    search_key_handler: KeyHandler,
    popup_key_handler: KeyHandler,
    on_search: Option<CascaderSearchHandler>,
    popup_render: Option<CascaderPopupRender>,
    parts: &PartModifiers<CascaderPart>,
    body_list: El,
    close_handler: TxHandler,
) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let (side, align) = placement.to_side_align();
    let mut popup = col()
        .key(format!("{widget_key}/popup"))
        .hit()
        .preserve_focus_on_press(true)
        .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()))
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .anchored_fit(trigger_key.clone(), side, align, 4.0)
        .focus_return(trigger_key)
        .on_escape_handler(close_handler.clone())
        .on_key_handler(popup_key_handler);
    popup = MotionPrimitives::popup_transition(popup, placement, theme);
    if theme.dark {
        popup = popup.border(1.0, theme.color_border_secondary);
    }
    popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);

    if show_search {
        let sk = format!("{widget_key}/search");
        let focus_sk = sk.clone();
        let mut sb = row()
            .key(sk)
            .role("textbox")
            .label("Search cascader")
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
            .on_press(TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_sk, false)))
            .on_key_handler(search_key_handler)
            .on_escape_handler(close_handler)
            .child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(12.0)
                    .color(theme.color_text_quaternary)
                    .build(cx),
            )
            .child(
                text(if query.is_empty() {
                    search_placeholder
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
        if !query.is_empty() {
            let k_q = widget_key.to_owned();
            let store_q = store.clone();
            let scope_q = scope.to_owned();
            sb = sb.child(clear_button(
                cx,
                format!("{widget_key}/search-clear"),
                "Clear search",
                Some(TxHandler::from_erased(move |s, tx| {
                    store_q.update(&scope_q, &k_q, CascaderUiState::default, |st| {
                        st.query.clear();
                        st.search_cursor = None;
                    });
                    if let Some(cb) = &on_search {
                        cb(s, "", tx);
                    }
                    tx.instant();
                })),
            ));
        }
        let sb = parts.apply_part(CascaderPart::SearchInput, sb, theme);
        popup = popup.child(el().w_full().padding(4.0).child(sb));
    }

    let rendered_body = if let Some(render_p) = popup_render {
        render_p(cx, body_list)
    } else {
        body_list
    };
    parts.apply_part(CascaderPart::Popup, popup.child(rendered_body), theme)
}
