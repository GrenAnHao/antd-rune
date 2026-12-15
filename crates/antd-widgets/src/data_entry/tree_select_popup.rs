//! Popup tree renderer, keyboard loop, search box, and lazy switcher helpers for [`TreeSelect`](super::TreeSelect).

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, TextEdit, Tx, col, el, row, text};
use rune_headless::{EditActs, StrHandler};

use crate::data_entry::select::{clear_button, popup_frame_placed};
use super::tree_select_parts::{
    TreeSelectLoadDataHandler, TreeSelectNodeRender, TreeSelectPart, TreeSelectPopupRender,
    TreeSelectUiState, VisibleTreeRow, find_parent_key, step_visible_tree,
};
use crate::context::UiCtx;
use crate::data_display::tree::{Tree, TreeNode, compute_node_check_state};
use crate::data_entry::auto_complete_parts::PopupMatchWidth;
use crate::data_entry::choice::Checkbox;
use crate::icons::AntIcon;
use crate::primitives::{PartModifiers, PopupFrame, Slot};
use crate::types::Placement;

pub(crate) struct TreeSelectKbConfig {
    pub(crate) key: String,
    pub(crate) nodes: Vec<TreeNode>,
    pub(crate) visible_rows: Vec<VisibleTreeRow>,
    pub(crate) is_multi: bool,
    pub(crate) emit_select: StrHandler,
    pub(crate) emit_expand: StrHandler,
    pub(crate) on_load_data: Option<TreeSelectLoadDataHandler>,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) toggle_handler: Option<rune::TxHandler>,
}

pub(crate) fn build_tree_select_key_handler(
    cx: &UiCtx,
    cfg: Rc<TreeSelectKbConfig>,
    open_now: bool,
    capture_text: bool,
) -> KeyHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match &ev.key {
        Key::Down | Key::Up if !open_now => {
            if let Some(t) = &cfg.toggle_handler {
                t.call(s, tx);
            }
            let first = step_visible_tree(&cfg.visible_rows, None, 1);
            store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                st.active_key = first;
            });
            true
        }
        Key::Enter if !open_now => {
            if let Some(t) = &cfg.toggle_handler {
                t.call(s, tx);
            }
            true
        }
        Key::Text(t) if !open_now && t == " " => {
            if let Some(t) = &cfg.toggle_handler {
                t.call(s, tx);
            }
            true
        }
        Key::Down | Key::Up if open_now => {
            let delta = if ev.key == Key::Down { 1 } else { -1 };
            store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                st.active_key =
                    step_visible_tree(&cfg.visible_rows, st.active_key.as_deref(), delta);
            });
            true
        }
        Key::Right if open_now => {
            let cur_k = store
                .get::<TreeSelectUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_key);
            if let Some(k) = cur_k
                && let Some(row_info) = cfg.visible_rows.iter().find(|r| r.key == k && !r.disabled)
                && row_info.can_expand
            {
                if !row_info.is_expanded {
                    (cfg.emit_expand)(s.reborrow(), &k, tx);
                    if row_info.is_unloaded_lazy
                        && let Some(load) = &cfg.on_load_data
                    {
                        load(s, &k, tx);
                    }
                } else if let Some(first_c) = &row_info.first_child {
                    store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                        st.active_key = Some(first_c.clone());
                    });
                }
            }
            true
        }
        Key::Left if open_now => {
            let cur_k = store
                .get::<TreeSelectUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_key);
            if let Some(k) = cur_k
                && let Some(row_info) = cfg.visible_rows.iter().find(|r| r.key == k)
            {
                if row_info.can_expand && row_info.is_expanded {
                    (cfg.emit_expand)(s, &k, tx);
                } else if let Some(parent) = find_parent_key(&cfg.nodes, &k) {
                    store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                        st.active_key = Some(parent);
                    });
                }
            }
            true
        }
        Key::Enter if open_now => {
            let cur_k = store
                .get::<TreeSelectUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_key)
                .or_else(|| cfg.visible_rows.iter().find(|r| !r.disabled).map(|r| r.key.clone()));
            if let Some(k) = cur_k
                && cfg.visible_rows.iter().any(|r| r.key == k && !r.disabled)
            {
                (cfg.emit_select)(s.reborrow(), &k, tx);
                if !cfg.is_multi {
                    cfg.close_handler.call(s, tx);
                }
            }
            true
        }
        Key::Text(txt) if capture_text && open_now => {
            if !txt.chars().all(char::is_control) {
                store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                    st.query.push_str(txt);
                });
                tx.instant();
                return true;
            }
            false
        }
        Key::Backspace if capture_text && open_now => {
            store.update(&scope, &cfg.key, TreeSelectUiState::default, |st| {
                st.query.pop();
            });
            tx.instant();
            true
        }
        Key::Escape if open_now => {
            cfg.close_handler.call(s, tx);
            true
        }
        _ => false,
    })
}

pub(crate) struct TreeNodeRenderCtx<'a> {
    pub(crate) tree_key: &'a str,
    pub(crate) expanded: &'a [String],
    pub(crate) checked_leaves: &'a [String],
    pub(crate) selected_display: &'a [String],
    pub(crate) active_key: Option<&'a str>,
    pub(crate) is_multi: bool,
    pub(crate) checkable: bool,
    pub(crate) check_strictly: bool,
    pub(crate) show_line: bool,
    pub(crate) at_max: bool,
    pub(crate) loading_keys: &'a [String],
    pub(crate) non_leaf_keys: &'a [String],
    pub(crate) node_render: Option<&'a TreeSelectNodeRender>,
    pub(crate) parts: &'a PartModifiers<TreeSelectPart>,
    pub(crate) emit_expand: &'a StrHandler,
    pub(crate) emit_pick: &'a StrHandler,
    pub(crate) on_load_data: Option<&'a TreeSelectLoadDataHandler>,
    pub(crate) close_on_pick: Option<&'a rune::TxHandler>,
}

pub(crate) fn render_tree_node(
    cx: &UiCtx,
    ctx: &TreeNodeRenderCtx<'_>,
    node: &TreeNode,
    depth: usize,
) -> El {
    let theme = cx.theme();
    let has_children = !node.children.is_empty();
    let is_lazy_non_leaf = !has_children && ctx.non_leaf_keys.iter().any(|k| k == &node.key);
    let is_loading = ctx.loading_keys.iter().any(|k| k == &node.key);
    let can_expand = has_children || is_lazy_non_leaf || is_loading;
    let is_expanded = ctx.expanded.iter().any(|k| k == &node.key);
    let is_selected = ctx.selected_display.iter().any(|k| k == &node.key)
        || (ctx.checkable && !ctx.check_strictly && ctx.checked_leaves.iter().any(|k| k == &node.key));
    let is_kb = ctx.active_key == Some(node.key.as_str());
    let row_dis = node.disabled || (ctx.is_multi && !ctx.checkable && ctx.at_max && !is_selected);

    let row_bg = if is_selected && !ctx.checkable {
        theme.primary.bg
    } else if is_kb && !row_dis {
        theme.color_fill_tertiary
    } else {
        Color::TRANSPARENT
    };
    let fg = if row_dis {
        theme.color_text_disabled
    } else if is_selected && !ctx.checkable {
        theme.primary.base
    } else {
        theme.color_text
    };

    let mut r = row()
        .key(format!("{}/node-{}", ctx.tree_key, node.key))
        .role("treeitem")
        .label(node.title.clone())
        .a11y_selected(is_selected)
        .w_full()
        .h(28.0)
        .pl(depth as f32 * 20.0 + 4.0)
        .pr(8.0)
        .gap(4.0)
        .center_y()
        .radius(theme.border_radius_sm)
        .fill(row_bg);
    if !row_dis {
        r = r.hover_fill(if is_selected && !ctx.checkable {
            theme.primary.bg_hover
        } else {
            theme.color_fill_tertiary
        });
    }

    if is_loading {
        let spin = el()
            .key(format!("{}/exp-{}", ctx.tree_key, node.key))
            .w(22.0)
            .h(22.0)
            .center()
            .child(
                AntIcon::new(&crate::icons::LOADING)
                    .size(11.0)
                    .color(theme.primary.base)
                    .spin(true)
                    .build(cx),
            );
        r = r.child(spin);
    } else if can_expand {
        let caret = if is_expanded {
            &crate::icons::CARET_DOWN
        } else {
            &crate::icons::CARET_RIGHT
        };
        let eh = ctx.emit_expand.clone();
        let lh = ctx.on_load_data.cloned();
        let need_load = is_lazy_non_leaf && !is_expanded;
        let k = node.key.clone();
        let sw = el()
            .key(format!("{}/exp-{}", ctx.tree_key, node.key))
            .role("button")
            .label(if is_expanded { "Collapse" } else { "Expand" })
            .w(22.0)
            .h(22.0)
            .radius(theme.border_radius_sm)
            .center()
            .hover_group_pointer()
            .hover_fill(theme.color_bg_text_hover)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .preserve_focus_on_press(true)
            .keyboard_focus_only()
            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                eh(s.reborrow(), &k, tx);
                if need_load && let Some(load) = &lh {
                    load(s, &k, tx);
                }
            }))
            .child(
                AntIcon::new(caret)
                    .size(11.0)
                    .color(theme.color_text_tertiary)
                    .group_color(theme.color_text)
                    .build(cx),
            );
        r = r.child(sw);
    } else if ctx.show_line && depth > 0 {
        r = r.child(
            el().w(22.0)
                .h(22.0)
                .center()
                .child(el().w(10.0).h(1.0).fill(theme.color_border_secondary)),
        );
    } else {
        r = r.child(el().w(22.0).h(22.0));
    }

    if ctx.checkable {
        let (chk, ind) = if ctx.check_strictly {
            (ctx.checked_leaves.iter().any(|k| k == &node.key), false)
        } else {
            compute_node_check_state(node, ctx.checked_leaves)
        };
        let ph = ctx.emit_pick.clone();
        let k = node.key.clone();
        let cb_dis = node.disabled || node.disable_checkbox || (ctx.at_max && !chk);
        let mut cb = Checkbox::new(format!("{}/chk-{}", ctx.tree_key, node.key), chk)
            .indeterminate(ind)
            .disabled(cb_dis)
            .aria_label(node.title.clone());
        if !cb_dis {
            cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| ph(s, &k, tx)));
        }
        let cb_el = el()
            .preserve_focus_on_press(true)
            .child(cb.build(cx));
        r = r.child(ctx.parts.apply_part(TreeSelectPart::Checkbox, cb_el, theme));
    }

    let label_body = if let Some(render_fn) = ctx.node_render {
        el().grow(1.0).min_w(0.0).child(render_fn(cx, node))
    } else {
        text(node.title.clone())
            .grow(1.0)
            .truncate()
            .font(if is_selected && !ctx.checkable {
                theme.font_strong()
            } else {
                theme.font_base()
            })
            .color(fg)
    };
    let mut lbl = row()
        .key(format!("{}/title-{}", ctx.tree_key, node.key))
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .center_y()
        .gap(6.0)
        .child(label_body);
    if is_selected && ctx.is_multi && !ctx.checkable {
        lbl = lbl.child(
            AntIcon::new(&crate::icons::CHECK)
                .size(12.0)
                .color(theme.primary.base)
                .build(cx),
        );
    }
    if !row_dis {
        let ph = ctx.emit_pick.clone();
        let cl = ctx.close_on_pick.cloned();
        let k = node.key.clone();
        lbl = lbl
            .cursor(Cursor::Pointer)
            .focusable(true)
            .preserve_focus_on_press(true)
            .keyboard_focus_only()
            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                ph(s.reborrow(), &k, tx);
                if let Some(c) = &cl {
                    c.call(s, tx);
                }
            }));
    } else {
        lbl = lbl.cursor(Cursor::NotAllowed);
    }
    r = r.child(lbl);
    r = ctx.parts.apply_part(TreeSelectPart::NodeRow, r, theme);

    if has_children && is_expanded {
        let branch = col().w_full().gap(2.0).child(r);
        let mut children_col = col().w_full().gap(2.0);
        for ch in &node.children {
            children_col = children_col.child(render_tree_node(cx, ctx, ch, depth + 1));
        }
        if ctx.show_line {
            children_col = el()
                .w_full()
                .pl(depth as f32 * 20.0 + 14.0)
                .child(
                    el().w_full()
                        .border_sides([0.0, 0.0, 0.0, 1.0], theme.color_border_secondary)
                        .child(children_col),
                );
        }
        branch.child(children_col)
    } else {
        r
    }
}

pub(crate) struct TreeSelectPopupArgs<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_key: String,
    pub(crate) placement: Placement,
    pub(crate) match_width: PopupMatchWidth,
    pub(crate) width: Option<f32>,
    pub(crate) search_edit: Option<&'a TextEdit>,
    pub(crate) on_search_edit: Option<EditActs>,
    pub(crate) has_builtin_search: bool,
    pub(crate) query: &'a str,
    pub(crate) search_placeholder: String,
    pub(crate) empty_text: String,
    pub(crate) not_found_slot: Option<Slot>,
    pub(crate) visible_nodes: Vec<TreeNode>,
    pub(crate) expanded: Vec<String>,
    pub(crate) checked_leaves: Vec<String>,
    pub(crate) cur_selected: Vec<String>,
    pub(crate) active_key: Option<String>,
    pub(crate) is_multi: bool,
    pub(crate) checkable: bool,
    pub(crate) check_strictly: bool,
    pub(crate) show_line: bool,
    pub(crate) at_max: bool,
    pub(crate) loading_keys: &'a [String],
    pub(crate) non_leaf_keys: &'a [String],
    pub(crate) node_render: Option<&'a TreeSelectNodeRender>,
    pub(crate) popup_render: Option<TreeSelectPopupRender>,
    pub(crate) parts: &'a PartModifiers<TreeSelectPart>,
    pub(crate) emit_expand: StrHandler,
    pub(crate) emit_select: StrHandler,
    pub(crate) on_load_data: Option<&'a TreeSelectLoadDataHandler>,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) key_handler_popup: KeyHandler,
    pub(crate) key_handler_search_edit: KeyHandler,
    pub(crate) key_handler_search_builtin: KeyHandler,
}

pub(crate) fn render_tree_select_popup(cx: &UiCtx, args: TreeSelectPopupArgs<'_>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let min_w = match args.match_width {
        PopupMatchWidth::MatchTrigger => {
            PopupFrame::measured_or_width(cx, &args.trigger_key, args.width, 240.0).max(220.0)
        }
        PopupMatchWidth::MinTrigger => {
            PopupFrame::measured_or_width(cx, &args.trigger_key, None, 220.0).max(220.0)
        }
        PopupMatchWidth::Fixed(w) => w,
    };
    let mut popup = popup_frame_placed(
        cx,
        format!("{}/popup", args.key),
        args.trigger_key,
        args.placement,
        Some(min_w),
        Some(args.close_handler.clone()),
    )
    .py(theme.padding_xs)
    .px(theme.padding_xxs)
    .gap(4.0)
    .on_key_handler(args.key_handler_popup);
    if let PopupMatchWidth::Fixed(w) = args.match_width {
        popup = popup.w(w);
    }

    if let (Some(edit), Some(acts)) = (args.search_edit, args.on_search_edit) {
        let mut si = rune::text_input(edit, theme.font_sm())
            .key(format!("{}/search", args.key))
            .label("Search tree")
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .align_y(Align::Center)
            .color(theme.color_text)
            .caret(theme.primary.base, theme.primary.base.alpha(0.22))
            .placeholder(args.search_placeholder, theme.color_text_placeholder);
        si = acts
            .apply(si, false)
            .on_escape_handler(args.close_handler.clone())
            .on_key_handler(args.key_handler_search_edit);
        let sb = row()
            .w_full()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
            .child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(12.0)
                    .color(theme.color_text_tertiary)
                    .build(cx),
            )
            .child(si);
        popup = popup.child(args.parts.apply_part(TreeSelectPart::SearchInput, sb, theme));
    } else if args.has_builtin_search {
        let sk = format!("{}/search", args.key);
        let focus_sk = sk.clone();
        let mut sb = row()
            .key(sk)
            .role("textbox")
            .label("Search tree")
            .w_full()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .border_layout()
            .hover_border(theme.primary.hover)
            .focus_border(theme.primary.base)
            .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.18))
            .cursor(Cursor::Text)
            .focusable(true)
            .preserve_focus_on_press(true)
            .focus_on_press()
            .on_press(rune::TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_sk, false)))
            .on_escape_handler(args.close_handler.clone())
            .on_key_handler(args.key_handler_search_builtin)
            .child(
                AntIcon::new(&crate::icons::SEARCH)
                    .size(12.0)
                    .color(theme.color_text_tertiary)
                    .build(cx),
            )
            .child(
                text(if args.query.is_empty() {
                    args.search_placeholder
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
            let k_clr = args.key.to_owned();
            let store_qc = store.clone();
            let scope_qc = scope.to_owned();
            sb = sb.child(clear_button(
                cx,
                format!("{}/search-clear", args.key),
                "Clear search",
                Some(rune::TxHandler::from_erased(move |_, tx| {
                    store_qc.update(&scope_qc, &k_clr, TreeSelectUiState::default, |st| {
                        st.query.clear();
                    });
                    tx.instant();
                })),
            ));
        }
        popup = popup.child(args.parts.apply_part(TreeSelectPart::SearchInput, sb, theme));
    }

    let tree_key = format!("{}/tree", args.key);
    let use_custom_nodes = args.is_multi
        || args.checkable
        || args.show_line
        || args.on_load_data.is_some()
        || !args.loading_keys.is_empty()
        || !args.non_leaf_keys.is_empty()
        || args.node_render.is_some()
        || args.active_key.is_some();

    let content = if args.visible_nodes.is_empty() {
        let emp = if let Some(slot) = args.not_found_slot {
            col().w_full().py(16.0).center().child(slot.render_el(cx))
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
        args.parts.apply_part(TreeSelectPart::Empty, emp, theme)
    } else if !use_custom_nodes {
        let mut tree = Tree::new(tree_key, args.visible_nodes).expanded(args.expanded);
        if let Some(sel) = args.cur_selected.first() {
            tree = tree.selected(sel.clone());
        }
        tree.on_expand_raw(args.emit_expand);
        let cl_pick = args.close_handler.clone();
        let es = args.emit_select;
        tree.on_select_raw(Rc::new(move |mut s, k, tx| {
            es(s.reborrow(), k, tx);
            cl_pick.call(s, tx);
        }));
        let tree_el = args.parts.apply_part(TreeSelectPart::Tree, tree.build(cx), theme);
        col()
            .w_full()
            .max_h(260.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(tree_el)
    } else {
        let cl_opt = (!args.is_multi).then_some(&args.close_handler);
        let render_ctx = TreeNodeRenderCtx {
            tree_key: &tree_key,
            expanded: &args.expanded,
            checked_leaves: &args.checked_leaves,
            selected_display: &args.cur_selected,
            active_key: args.active_key.as_deref(),
            is_multi: args.is_multi,
            checkable: args.checkable,
            check_strictly: args.check_strictly,
            show_line: args.show_line,
            at_max: args.at_max,
            loading_keys: args.loading_keys,
            non_leaf_keys: args.non_leaf_keys,
            node_render: args.node_render,
            parts: args.parts,
            emit_expand: &args.emit_expand,
            emit_pick: &args.emit_select,
            on_load_data: args.on_load_data,
            close_on_pick: cl_opt,
        };
        let mut list = col().key(tree_key.clone()).role("tree").w_full().gap(2.0);
        for n in &args.visible_nodes {
            list = list.child(render_tree_node(cx, &render_ctx, n, 0));
        }
        let tree_el = args.parts.apply_part(TreeSelectPart::Tree, list, theme);
        col()
            .w_full()
            .max_h(260.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(tree_el)
    };

    let body = if let Some(render_p) = args.popup_render {
        render_p(cx, content)
    } else {
        content
    };
    args.parts.apply_part(TreeSelectPart::Popup, popup.child(body), theme)
}
