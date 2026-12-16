//! Single-row and virtualized row builders for [`Tree`](super::Tree).

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, TxHandler, col, el, row};
use rune::el::GrowthSpec;

use crate::context::UiCtx;
use crate::data_entry::Checkbox;

use super::tree_dnd::{
    INDENT_WIDTH, TreeRenderEnv, make_node_drag_handler, make_node_key_handler, render_node_icon,
    render_node_title, render_switcher, trigger_check, trigger_select, update_tree_state,
};
use super::tree_model::{
    FlatTreeRow, TreeDragUiState, TreeDropPosition, TreePart, TreeScrollAlign, TreeUiState,
    compute_node_check_state,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_tree_row(
    flat: &FlatTreeRow,
    is_expanded: bool,
    is_loading: bool,
    selected_keys: &[String],
    checked_keys: &[String],
    drag_state: Option<&TreeDragUiState>,
    cx: &UiCtx,
    env: &TreeRenderEnv,
) -> El {
    let theme = cx.theme();
    let node = &flat.node;
    let is_selected = selected_keys.iter().any(|k| k == &node.key);
    let is_leaf = node.effective_is_leaf(env.on_load_data.is_some());
    let is_dir_sel = env.directory && is_selected && !node.disabled;

    let fg = if node.disabled {
        theme.color_text_disabled
    } else if is_dir_sel {
        Color::WHITE
    } else {
        theme.color_text
    };
    let fg_muted = if node.disabled {
        theme.color_text_disabled
    } else if is_dir_sel {
        Color::WHITE
    } else {
        theme.color_text_secondary
    };

    let mut row_el = row().min_h(env.item_height).center_y().gap(0.0);
    if env.block_node {
        row_el = row_el.w_full();
    } else {
        row_el = row_el.w_fit();
    }

    for &anc_is_last in &flat.ancestor_last {
        let mut unit = el().w(INDENT_WIDTH).h(env.item_height);
        if env.show_line && !anc_is_last {
            unit = unit.child(
                el().w(1.0)
                    .h(env.item_height)
                    .fill(theme.color_border)
                    .pin(Some(INDENT_WIDTH * 0.5), Some(0.0), None, Some(0.0)),
            );
        }
        row_el = row_el.child(unit);
    }

    row_el = row_el.child(render_switcher(
        node,
        is_leaf,
        is_expanded,
        is_loading,
        flat.is_last,
        fg_muted,
        cx,
        env,
    ));

    let show_chk = node.checkable.unwrap_or(env.checkable);
    let chk_enabled = show_chk && !node.disabled && !node.disable_checkbox;
    if show_chk {
        let (chk, ind) = if env.check_strictly {
            (checked_keys.iter().any(|k| k == &node.key), false)
        } else {
            compute_node_check_state(node, checked_keys)
        };
        let env_c = env.clone();
        let nk = node.key.clone();
        let mut cb = Checkbox::new(format!("{}/chk-{}", env.tree_key, node.key), chk)
            .indeterminate(ind)
            .disabled(node.disabled || node.disable_checkbox)
            .aria_label(node.title.clone());
        if chk_enabled {
            cb = cb.on_press_handler(TxHandler::from_erased(move |s, tx| {
                trigger_check(&env_c, &nk, s, tx);
            }));
        }
        let chk_el = env.parts.apply_part(
            TreePart::Checkbox,
            el().px(4.0).child(cb.build(cx)),
            theme,
        );
        row_el = row_el.child(chk_el);
    }

    let mut content_row = row()
        .center_y()
        .gap(6.0)
        .px(6.0)
        .py(2.0)
        .radius(theme.border_radius_sm);
    if env.block_node {
        content_row = content_row.grow(1.0).min_w(0.0);
    }
    if !env.directory {
        let content_bg = if is_selected && !node.disabled {
            theme.primary.bg
        } else {
            Color::TRANSPARENT
        };
        content_row = content_row.fill(content_bg);
        if !node.disabled {
            content_row = content_row.hover_fill(if is_selected {
                theme.primary.bg
            } else {
                theme.color_fill_tertiary
            });
        }
    }
    if let Some(ic) = render_node_icon(node, is_leaf, is_expanded, is_selected, fg_muted, cx, env) {
        content_row = content_row.child(ic);
    }
    content_row = content_row.child(render_node_title(node, fg, cx, env));
    row_el = row_el.child(content_row);

    let bg = if is_dir_sel {
        theme.primary.base
    } else {
        Color::TRANSPARENT
    };

    let can_select = node.selectable && !node.disabled;
    let first_child = node.children.first().map(|c| c.key.clone());
    let mut node_box = el()
        .key(format!("{}/node-{}", env.tree_key, node.key))
        .w_full()
        .min_h(env.item_height)
        .radius(theme.border_radius_sm)
        .fill(bg)
        .label(node.title.clone())
        .role("treeitem")
        .disabled(node.disabled)
        .focusable(!node.disabled)
        .keyboard_focus_only();

    if env.directory && !node.disabled {
        node_box = node_box.hover_fill(if is_dir_sel {
            theme.primary.hover
        } else {
            theme.color_fill_tertiary
        });
    }
    if !node.disabled {
        node_box = node_box.cursor(Cursor::Pointer);
        let env_s = env.clone();
        let nk = node.key.clone();
        let has_children = !is_leaf;
        node_box = node_box.on_press(TxHandler::from_erased(move |s, tx| {
            let skip_for_drag = env_s
                .store
                .get::<TreeUiState>(&env_s.scope, &env_s.tree_key)
                .is_some_and(|st| st.drag.as_ref().is_some_and(|d| d.active));
            if !skip_for_drag {
                trigger_select(&env_s, &nk, can_select, has_children, s, tx);
            }
        }));
        node_box = node_box.on_key_handler(make_node_key_handler(
            env.clone(),
            node.key.clone(),
            flat.parent_key.clone(),
            first_child,
            is_leaf,
            is_expanded,
            can_select,
            chk_enabled,
        ));
        if env.draggable {
            node_box = node_box.on_drag_handler(make_node_drag_handler(env.clone(), node.key.clone()));
        }
    }

    if env.draggable {
        let store_l = env.store.clone();
        let scope_l = env.scope.clone();
        let tk_l = env.tree_key.clone();
        let nk_l = node.key.clone();
        node_box = node_box.on_layout_any(move |rect, _| {
            update_tree_state(&store_l, &scope_l, &tk_l, |st| {
                st.node_rects.insert(nk_l.clone(), rect);
            });
        });
    }

    node_box = node_box.child(row_el);

    if let Some(drag) = drag_state
        && drag.active
        && drag.valid
        && drag.drop_key.as_deref() == Some(node.key.as_str())
        && let Some(pos) = drag.drop_pos
    {
        let indent_x = (flat.depth as f32 + 1.0) * INDENT_WIDTH;
        let indicator = match pos {
            TreeDropPosition::Before => row()
                .key(format!("{}/drop-indicator", env.tree_key))
                .h(6.0)
                .center_y()
                .pin(Some(indent_x), Some(0.0), Some(0.0), None)
                .child(el().size(6.0, 6.0).radius(3.0).fill(theme.primary.base))
                .child(el().grow(1.0).h(2.0).fill(theme.primary.base)),
            TreeDropPosition::After => row()
                .key(format!("{}/drop-indicator", env.tree_key))
                .h(6.0)
                .center_y()
                .pin(Some(indent_x), None, Some(0.0), Some(0.0))
                .child(el().size(6.0, 6.0).radius(3.0).fill(theme.primary.base))
                .child(el().grow(1.0).h(2.0).fill(theme.primary.base)),
            TreeDropPosition::Inside => el()
                .key(format!("{}/drop-indicator", env.tree_key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(theme.border_radius_sm)
                .border(1.5, theme.primary.base)
                .fill(theme.primary.bg.alpha(0.35)),
        };
        node_box = node_box.child(env.parts.apply_part(TreePart::DropIndicator, indicator, theme));
    }

    env.parts.apply_part(TreePart::Node, node_box, theme)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_virtual_tree(
    flat_rows: Vec<FlatTreeRow>,
    expanded_keys: Vec<String>,
    selected_keys: Vec<String>,
    checked_keys: Vec<String>,
    loading_keys: Vec<String>,
    drag_state: Option<TreeDragUiState>,
    scroll_height: f32,
    scroll_to_req: Option<(String, TreeScrollAlign, u64)>,
    cx: &UiCtx,
    env: &TreeRenderEnv,
) -> El {
    let rows_rc = Rc::new(flat_rows);
    let len = rows_rc.len();
    let item_h = env.item_height.max(20.0);
    let rows_for_key = rows_rc.clone();
    let rows_for_build = rows_rc.clone();

    let tk = env.tree_key.clone();
    let env_rc = Rc::new(env.clone());
    let v_cx = cx.clone();
    let exp_rc = Rc::new(expanded_keys);
    let sel_rc = Rc::new(selected_keys);
    let chk_rc = Rc::new(checked_keys);
    let load_rc = Rc::new(loading_keys);
    let drag_rc = Rc::new(drag_state);

    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    len.hash(&mut hasher);
    env.search_query.hash(&mut hasher);
    exp_rc.hash(&mut hasher);
    sel_rc.hash(&mut hasher);
    chk_rc.hash(&mut hasher);
    load_rc.hash(&mut hasher);
    if let Some(d) = drag_rc.as_ref() {
        d.active.hash(&mut hasher);
        d.drop_key.hash(&mut hasher);
        d.drop_pos.hash(&mut hasher);
    }
    let version = hasher.finish();

    let vlist = col()
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows_erased(
            len,
            item_h,
            move |_, i| {
                let k = rows_for_key.get(i).map_or("", |r| r.node.key.as_str());
                std::borrow::Cow::Owned(format!("{tk}/node-{k}"))
            },
            move |_, i| {
                let Some(flat) = rows_for_build.get(i) else {
                    return el().w_full().h(item_h);
                };
                let is_exp = exp_rc.iter().any(|k| k == &flat.node.key);
                let is_ld = load_rc.iter().any(|k| k == &flat.node.key);
                render_tree_row(
                    flat,
                    is_exp,
                    is_ld,
                    &sel_rc,
                    &chk_rc,
                    drag_rc.as_ref().as_ref(),
                    &v_cx,
                    &env_rc,
                )
            },
        )
        .virtual_rows_version(version)
        .virtual_overscan(0.5, 0.25);

    let mut scroller = col()
        .key(format!("{}/virtual-scroll", env.tree_key))
        .w_full()
        .h(scroll_height)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(vlist);

    if let Some((target_key, align, seq)) = scroll_to_req
        && !target_key.is_empty()
    {
        let store_s = env.store.clone();
        let scope_s = env.scope.clone();
        let tk_s = env.tree_key.clone();
        scroller = scroller.on_layout_any(move |rect, tx| {
            let should_jump = update_tree_state(&store_s, &scope_s, &tk_s, |st| {
                let next_req = Some((target_key.clone(), seq));
                if st.last_scroll_req != next_req {
                    st.last_scroll_req = next_req;
                    true
                } else {
                    false
                }
            });
            if should_jump {
                let offset = match align {
                    TreeScrollAlign::Top => 0.0,
                    TreeScrollAlign::Center => ((rect[3] - item_h) * 0.5).max(0.0),
                    TreeScrollAlign::Bottom => (rect[3] - item_h).max(0.0),
                };
                tx.scroll_key_to(format!("{tk_s}/node-{target_key}"), offset);
            }
        });
    }

    scroller
}
