//! Rendering, drag-and-drop reorder with Escape rollback, search highlighting, keyboard
//! navigation, virtual rows, and async `loadData` helpers for [`Tree`](super::Tree).

use std::rc::Rc;

use rune::{
    Color, Cursor, Drag, DragHandler, El, Key, KeyHandler, Phase, Span, StateAccess,
    TextHighlight, Tx, TxHandler, el, icon, rich, text,
};

use crate::context::UiCtx;
use crate::icons;
use crate::primitives::{IconSource, PartModifiers};
use crate::store::WidgetStore;
use crate::types::hex;

use super::tree_model::{
    StrHandler, TreeAllowDrop, TreeAllowDropFn, TreeDragHandler, TreeDragInfo,
    TreeDragUiState, TreeDropHandler, TreeDropInfo, TreeDropPosition, TreeExpandAction,
    TreeLoadDataFn, TreeNode, TreeNodeIconFn, TreePart, TreeSwitcherFn,
    TreeUiState, apply_tree_drop, collect_search_expand_keys, find_case_insensitive_ranges, find_tree_node, is_tree_descendant, nodes_prop_signature,
    toggle_tree_node_checked, toggle_tree_node_checked_strict,
};

pub(crate) const INDENT_WIDTH: f32 = 24.0;

#[derive(Clone)]
pub(crate) struct TreeRenderEnv {
    pub tree_key: String,
    pub store: WidgetStore,
    pub scope: String,
    pub effective_nodes: Rc<Vec<TreeNode>>,
    pub visible_order: Rc<Vec<String>>,
    pub checkable: bool,
    pub check_strictly: bool,
    pub multiple: bool,
    pub directory: bool,
    pub expand_action: TreeExpandAction,
    pub show_line: bool,
    pub show_leaf_icon: bool,
    pub show_icon: bool,
    pub block_node: bool,
    pub draggable: bool,
    pub item_height: f32,
    pub search_query: String,
    pub switcher_icon: Option<IconSource>,
    pub switcher_icon_fn: Option<TreeSwitcherFn>,
    pub node_icon_fn: Option<TreeNodeIconFn>,
    pub on_expand: Option<StrHandler>,
    pub on_select: Option<StrHandler>,
    pub on_check: Option<StrHandler>,
    pub on_load_data: Option<TreeLoadDataFn>,
    pub allow_drop: Option<TreeAllowDropFn>,
    pub on_drag_start: Option<TreeDragHandler>,
    pub on_drag_enter: Option<TreeDragHandler>,
    pub on_drag_end: Option<TreeDragHandler>,
    pub on_drop: Option<TreeDropHandler>,
    pub parts: PartModifiers<TreePart>,
}

pub(crate) fn update_tree_state<R>(
    store: &WidgetStore,
    scope: &str,
    tree_key: &str,
    f: impl FnOnce(&mut TreeUiState) -> R,
) -> R {
    let mut out = None;
    store.update::<TreeUiState>(scope, tree_key, TreeUiState::default, |st| {
        out = Some(f(st));
    });
    out.expect("WidgetStore::update always invokes callback")
}

/// Synchronizes uncontrolled `WidgetStore` state, search auto-expand, and async loading status.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_tree_state(
    env: &TreeRenderEnv,
    nodes_prop: &[TreeNode],
    expanded_prop: &[String],
    selected_prop: &[String],
    checked_prop: &[String],
    auto_expand_parent: bool,
) -> (Vec<TreeNode>, Vec<String>, Vec<String>, Vec<String>, Vec<String>, Option<TreeDragUiState>) {
    let prop_sig = nodes_prop_signature(nodes_prop);
    update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
        if st.has_prop_sig && st.last_prop_sig != prop_sig && st.drag.is_none() {
            st.nodes_override = None;
        }
        st.last_prop_sig = prop_sig;
        st.has_prop_sig = true;

        let nodes = st
            .nodes_override
            .clone()
            .unwrap_or_else(|| nodes_prop.to_vec());

        if env.on_expand.is_some() || !st.seeded_expanded {
            let first_seed = !st.seeded_expanded;
            st.expanded_keys = expanded_prop.to_vec();
            if first_seed && auto_expand_parent && !expanded_prop.is_empty() {
                fn collect_ancestors(nodes: &[TreeNode], targets: &[String], out: &mut Vec<String>) -> bool {
                    let mut any = false;
                    for n in nodes {
                        let self_hit = targets.iter().any(|t| t == &n.key);
                        let child_hit = collect_ancestors(&n.children, targets, out);
                        if child_hit && !out.iter().any(|k| k == &n.key) {
                            out.push(n.key.clone());
                        }
                        if self_hit || child_hit {
                            any = true;
                        }
                    }
                    any
                }
                collect_ancestors(&nodes, expanded_prop, &mut st.expanded_keys);
            }
            st.seeded_expanded = true;
        }

        if auto_expand_parent
            && !env.search_query.is_empty()
            && env.search_query != st.last_search_query
        {
            for k in collect_search_expand_keys(&nodes, &env.search_query) {
                if !st.expanded_keys.iter().any(|x| x == &k) {
                    st.expanded_keys.push(k);
                }
            }
        }
        st.last_search_query = env.search_query.clone();

        if env.on_select.is_some() || !st.seeded_selected {
            st.selected_keys = selected_prop.to_vec();
            st.seeded_selected = true;
        }

        if env.on_check.is_some() || !st.seeded_checked {
            st.checked_keys = checked_prop.to_vec();
            st.seeded_checked = true;
        }

        st.loading_keys.retain(|k| {
            let loaded = find_tree_node(&nodes, k)
                .is_some_and(|n| !n.children.is_empty() || n.is_leaf == Some(true));
            if loaded && !st.loaded_keys.iter().any(|x| x == k) {
                st.loaded_keys.push(k.clone());
            }
            !loaded
        });

        (
            nodes,
            st.expanded_keys.clone(),
            st.selected_keys.clone(),
            st.checked_keys.clone(),
            st.loading_keys.clone(),
            st.drag.clone(),
        )
    })
}

pub(crate) fn trigger_expand_toggle(
    env: &TreeRenderEnv,
    node_key: &str,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    let should_load = update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
        let was_expanded = st.expanded_keys.iter().any(|x| x == node_key);
        if env.on_expand.is_none() {
            if let Some(pos) = st.expanded_keys.iter().position(|x| x == node_key) {
                st.expanded_keys.remove(pos);
            } else {
                st.expanded_keys.push(node_key.to_owned());
            }
        }
        let now_expanding = !was_expanded;
        if now_expanding && env.on_load_data.is_some() {
            let already_loaded = st.loaded_keys.iter().any(|x| x == node_key);
            let already_loading = st.loading_keys.iter().any(|x| x == node_key);
            let node_needs_load = find_tree_node(&env.effective_nodes, node_key)
                .is_some_and(|n| n.children.is_empty() && !n.effective_is_leaf(true));
            if !already_loaded && !already_loading && node_needs_load {
                st.loading_keys.push(node_key.to_owned());
                return true;
            }
        }
        false
    });

    if let Some(cb) = &env.on_expand {
        cb(s.reborrow(), node_key, tx);
    }
    if should_load && let Some(loader) = &env.on_load_data {
        loader(s, node_key, tx);
    }
}

pub(crate) fn trigger_select(
    env: &TreeRenderEnv,
    node_key: &str,
    can_select: bool,
    has_children: bool,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    let toggled_dir_expand = env.directory
        && has_children
        && matches!(env.expand_action, TreeExpandAction::Click);

    if can_select {
        if env.on_select.is_none() {
            update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
                st.active_key = Some(node_key.to_owned());
                if env.multiple {
                    if let Some(pos) = st.selected_keys.iter().position(|x| x == node_key) {
                        st.selected_keys.remove(pos);
                    } else {
                        st.selected_keys.push(node_key.to_owned());
                    }
                } else {
                    st.selected_keys = vec![node_key.to_owned()];
                }
            });
        }
        if let Some(cb) = &env.on_select {
            cb(s.reborrow(), node_key, tx);
        }
    }

    if toggled_dir_expand {
        trigger_expand_toggle(env, node_key, s, tx);
    }
}

pub(crate) fn trigger_check(
    env: &TreeRenderEnv,
    node_key: &str,
    s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if env.on_check.is_none() {
        let strict = env.check_strictly;
        let nodes = env.effective_nodes.clone();
        update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
            if strict {
                toggle_tree_node_checked_strict(node_key, &mut st.checked_keys);
            } else {
                toggle_tree_node_checked(&nodes, node_key, &mut st.checked_keys);
            }
        });
    }
    if let Some(cb) = &env.on_check {
        cb(s, node_key, tx);
    }
}

pub(crate) fn render_node_title(node: &TreeNode, fg: Color, cx: &UiCtx, env: &TreeRenderEnv) -> El {
    let theme = cx.theme();
    let title_el = if let Some(slot) = &node.title_slot {
        slot.render_el(cx)
    } else if !env.search_query.is_empty() {
        let ranges = find_case_insensitive_ranges(&node.title, &env.search_query);
        if ranges.is_empty() {
            text(node.title.clone())
                .font(theme.font_base())
                .color(fg)
                .truncate()
        } else {
            let hl_color = if env.directory && fg == Color::WHITE {
                hex(0xFFE58F)
            } else {
                hex(0xFF5500)
            };
            let hl_bg = hl_color.alpha(0.14);
            let spans: Vec<Span> = ranges
                .iter()
                .map(|r| Span::new(r.start, r.end).color(hl_color).weight(600.0))
                .collect();
            let q = env.search_query.clone();
            rich(node.title.clone(), spans)
                .font(theme.font_base())
                .color(fg)
                .truncate()
                .highlight_texts(move |s| {
                    find_case_insensitive_ranges(s, &q)
                        .into_iter()
                        .map(|r| TextHighlight::new(r, hl_bg))
                        .collect::<Vec<_>>()
                })
        }
    } else {
        text(node.title.clone())
            .font(theme.font_base())
            .color(fg)
            .truncate()
    };
    env.parts.apply_part(
        TreePart::Title,
        el()
            .key(format!("{}/title-{}", env.tree_key, node.key))
            .min_w(0.0)
            .shrink_by(1.0)
            .child(title_el),
        theme,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_switcher(
    node: &TreeNode,
    is_leaf: bool,
    is_expanded: bool,
    is_loading: bool,
    is_last: bool,
    fg_muted: Color,
    cx: &UiCtx,
    env: &TreeRenderEnv,
) -> El {
    let theme = cx.theme();
    let loc = cx.locale();
    if is_leaf {
        if env.show_line {
            if env.show_leaf_icon {
                return el()
                    .w(INDENT_WIDTH)
                    .h(env.item_height)
                    .center()
                    .child(icon(&icons::FILE_TEXT, 12.0).color(theme.color_text_tertiary));
            }
            return el()
                .w(INDENT_WIDTH)
                .h(env.item_height)
                .child(
                    el()
                        .w(1.0)
                        .h(if is_last {
                            env.item_height * 0.5
                        } else {
                            env.item_height
                        })
                        .fill(theme.color_border)
                        .pin(Some(INDENT_WIDTH * 0.5), Some(0.0), None, None),
                )
                .child(
                    el()
                        .w(INDENT_WIDTH * 0.5)
                        .h(1.0)
                        .fill(theme.color_border)
                        .pin(Some(INDENT_WIDTH * 0.5), Some(env.item_height * 0.5), None, None),
                );
        }
        return el().w(INDENT_WIDTH).h(env.item_height);
    }

    let glyph = if is_loading {
        let mut spin = icon(&icons::LOADING, 12.0)
            .key(format!("{}/spin-{}", env.tree_key, node.key))
            .transition(rune::Transition::none())
            .color(theme.primary.base);
        if theme.motion {
            spin = spin.looping(rune::LoopSpec::rotation(1.2));
        }
        spin
    } else if let Some(custom_fn) = &env.switcher_icon_fn {
        custom_fn(is_expanded, cx)
    } else if let Some(ic) = node.switcher_icon.as_ref().or(env.switcher_icon.as_ref()) {
        let angle = if is_expanded { 0.0 } else { -90.0 };
        ic.render(cx, 10.0, fg_muted).rotate(angle)
    } else if env.show_line {
        el()
            .size(14.0, 14.0)
            .center()
            .radius(2.0)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border)
            .child(
                icon(
                    if is_expanded {
                        &icons::MINUS
                    } else {
                        &icons::PLUS
                    },
                    10.0,
                )
                .color(fg_muted),
            )
    } else {
        icon(
            if is_expanded {
                &icons::CARET_DOWN
            } else {
                &icons::CARET_RIGHT
            },
            10.0,
        )
        .key(format!("{}/caret-{}", env.tree_key, node.key))
        .transition(rune::Transition::none())
        .color(fg_muted)
    };

    let exp_btn = el()
        .key(format!("{}/exp-{}", env.tree_key, node.key))
        .w(INDENT_WIDTH)
        .h(env.item_height)
        .center()
        .radius(theme.border_radius_sm)
        .label(if is_expanded {
            loc.typography.collapse.clone()
        } else {
            loc.typography.expand.clone()
        })
        .role("button")
        .expanded(is_expanded)
        .disabled(node.disabled)
        .focusable(!node.disabled)
        .keyboard_focus_only()
        .cursor(if node.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .hover_fill(theme.color_fill_tertiary)
        .child(glyph);

    let env_c = env.clone();
    let nk = node.key.clone();
    let exp_btn = if !node.disabled {
        exp_btn.on_press(TxHandler::from_erased(move |s, tx| {
            trigger_expand_toggle(&env_c, &nk, s, tx);
        }))
    } else {
        exp_btn
    };
    env.parts.apply_part(TreePart::Switcher, exp_btn, theme)
}

pub(crate) fn render_node_icon(
    node: &TreeNode,
    is_leaf: bool,
    is_expanded: bool,
    is_selected: bool,
    fg_muted: Color,
    cx: &UiCtx,
    env: &TreeRenderEnv,
) -> Option<El> {
    if !env.show_icon && !env.directory {
        return None;
    }
    let theme = cx.theme();
    let ic_el = if let Some(src) = &node.icon {
        Some(src.render(cx, 14.0, fg_muted))
    } else if let Some(ic_fn) = &env.node_icon_fn {
        Some(ic_fn(is_selected, is_expanded, cx))
    } else if env.directory {
        let cat = if is_leaf {
            &icons::FILE_TEXT
        } else if is_expanded {
            &icons::FOLDER_OPEN
        } else {
            &icons::FOLDER
        };
        Some(icon(cat, 14.0).color(fg_muted))
    } else {
        None
    }?;
    Some(env.parts.apply_part(
        TreePart::Icon,
        el().w(16.0).h(env.item_height).center().child(ic_el),
        theme,
    ))
}

pub(crate) fn make_node_drag_handler(env: TreeRenderEnv, node_key: String) -> DragHandler {
    DragHandler::from_erased(move |mut s, d: &mut Drag, tx| match d.phase {
        Phase::Down => {
            let nodes_snap = (*env.effective_nodes).clone();
            let ordered_snap = (*env.visible_order).clone();
            update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
                st.drag = Some(TreeDragUiState {
                    drag_key: node_key.clone(),
                    active: false,
                    drop_key: None,
                    drop_pos: None,
                    valid: false,
                    backup_nodes: nodes_snap,
                    backup_expanded: st.expanded_keys.clone(),
                    backup_ordered: ordered_snap,
                });
            });
            if let Some(cb) = &env.on_drag_start {
                cb(s, &TreeDragInfo { key: node_key.clone() }, tx);
            }
        }
        Phase::Move => {
            let moved_far = d.dx.abs() >= 4.0 || d.dy.abs() >= 4.0;
            let [_, wy] = d.window_point();
            let newly_entered = update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
                let Some(drag) = &mut st.drag else {
                    return None;
                };
                if !drag.active && moved_far {
                    drag.active = true;
                }
                if !drag.active {
                    return None;
                }

                let mut candidates: Vec<(&String, [f32; 4])> = drag
                    .backup_ordered
                    .iter()
                    .filter_map(|k| st.node_rects.get(k).map(|r| (k, *r)))
                    .collect();
                candidates.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));

                let mut picked: Option<(String, TreeDropPosition)> = None;
                if let Some((first_k, first_r)) = candidates.first()
                    && wy < first_r[1]
                {
                    picked = Some(((*first_k).clone(), TreeDropPosition::Before));
                } else if let Some((last_k, last_r)) = candidates.last()
                    && wy > last_r[1] + last_r[3]
                {
                    picked = Some(((*last_k).clone(), TreeDropPosition::After));
                } else {
                    for (k, r) in &candidates {
                        if wy >= r[1] && wy <= r[1] + r[3] {
                            let ratio = ((wy - r[1]) / r[3].max(1.0)).clamp(0.0, 1.0);
                            let pos = if ratio < 0.25 {
                                TreeDropPosition::Before
                            } else if ratio > 0.75 {
                                TreeDropPosition::After
                            } else {
                                TreeDropPosition::Inside
                            };
                            picked = Some(((*k).clone(), pos));
                            break;
                        }
                    }
                }

                let prev_key = drag.drop_key.clone();
                if let Some((dk, dp)) = picked {
                    let same_or_desc = dk == drag.drag_key
                        || is_tree_descendant(&drag.backup_nodes, &drag.drag_key, &dk);
                    let allowed = if same_or_desc {
                        false
                    } else if let Some(allow_fn) = &env.allow_drop {
                        let drag_node = find_tree_node(&drag.backup_nodes, &drag.drag_key).cloned();
                        let drop_node = find_tree_node(&drag.backup_nodes, &dk).cloned();
                        match (drag_node, drop_node) {
                            (Some(dn), Some(tn)) => allow_fn(&TreeAllowDrop {
                                drag_node: dn,
                                drop_node: tn,
                                drop_position: dp,
                            }),
                            _ => false,
                        }
                    } else {
                        true
                    };
                    let entered = if prev_key.as_deref() != Some(dk.as_str()) {
                        Some(dk.clone())
                    } else {
                        None
                    };
                    drag.drop_key = Some(dk);
                    drag.drop_pos = Some(dp);
                    drag.valid = allowed;
                    entered
                } else {
                    drag.drop_key = None;
                    drag.drop_pos = None;
                    drag.valid = false;
                    None
                }
            });
            if let Some(dk) = newly_entered
                && let Some(cb) = &env.on_drag_enter
            {
                cb(s, &TreeDragInfo { key: dk }, tx);
            }
        }
        Phase::Up => {
            if let Some(cb) = &env.on_drag_end {
                cb(s.reborrow(), &TreeDragInfo { key: node_key.clone() }, tx);
            }
            let drop_action = update_tree_state(&env.store, &env.scope, &env.tree_key, |st| {
                let Some(drag) = st.drag.take() else {
                    return None;
                };
                if d.cancelled() || !drag.active || !drag.valid {
                    if d.cancelled() {
                        st.expanded_keys = drag.backup_expanded;
                        st.nodes_override = Some(drag.backup_nodes);
                    }
                    return None;
                }
                let dk = drag.drop_key?;
                let dp = drag.drop_pos?;
                let next_nodes = apply_tree_drop(drag.backup_nodes, &drag.drag_key, &dk, dp)?;
                st.nodes_override = Some(next_nodes.clone());
                if dp == TreeDropPosition::Inside && !st.expanded_keys.iter().any(|x| x == &dk) {
                    st.expanded_keys.push(dk.clone());
                }
                Some(TreeDropInfo {
                    drag_key: drag.drag_key,
                    drop_key: dk,
                    drop_position: dp,
                    drop_to_gap: dp != TreeDropPosition::Inside,
                    nodes: next_nodes,
                })
            });
            if let Some(info) = drop_action
                && let Some(cb) = &env.on_drop
            {
                cb(s, &info, tx);
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_node_key_handler(
    env: TreeRenderEnv,
    node_key: String,
    parent_key: Option<String>,
    first_child_key: Option<String>,
    is_leaf: bool,
    is_expanded: bool,
    can_select: bool,
    checkbox_enabled: bool,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev, tx| match &ev.key {
        Key::Down => {
            if let Some(idx) = env.visible_order.iter().position(|k| k == &node_key)
                && let Some(next) = env.visible_order.get(idx + 1)
            {
                tx.focus(format!("{}/node-{}", env.tree_key, next), true);
            }
            true
        }
        Key::Up => {
            if let Some(idx) = env.visible_order.iter().position(|k| k == &node_key)
                && idx > 0
                && let Some(prev) = env.visible_order.get(idx - 1)
            {
                tx.focus(format!("{}/node-{}", env.tree_key, prev), true);
            }
            true
        }
        Key::Home => {
            if let Some(first) = env.visible_order.first() {
                tx.focus(format!("{}/node-{}", env.tree_key, first), true);
            }
            true
        }
        Key::End => {
            if let Some(last) = env.visible_order.last() {
                tx.focus(format!("{}/node-{}", env.tree_key, last), true);
            }
            true
        }
        Key::Right => {
            if !is_leaf && !is_expanded {
                trigger_expand_toggle(&env, &node_key, s, tx);
            } else if is_expanded && let Some(fc) = &first_child_key {
                tx.focus(format!("{}/node-{}", env.tree_key, fc), true);
            }
            true
        }
        Key::Left => {
            if !is_leaf && is_expanded {
                trigger_expand_toggle(&env, &node_key, s, tx);
            } else if let Some(pk) = &parent_key {
                tx.focus(format!("{}/node-{}", env.tree_key, pk), true);
            }
            true
        }
        Key::Enter => {
            trigger_select(&env, &node_key, can_select, !is_leaf, s, tx);
            true
        }
        Key::Text(t) if t == " " => {
            if checkbox_enabled {
                trigger_check(&env, &node_key, s, tx);
            } else {
                trigger_select(&env, &node_key, can_select, !is_leaf, s, tx);
            }
            true
        }
        _ => false,
    })
}

