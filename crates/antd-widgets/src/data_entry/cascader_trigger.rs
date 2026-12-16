//! Keyboard navigation loop and trigger chip/display construction for [`Cascader`](super::Cascader).

use std::rc::Rc;

use rune::{Cursor, El, Key, KeyEvent, KeyHandler, el, row, text};

use super::cascader_parts::{
    CascaderCheckedStrategy, CascaderDisplayRender, CascaderLoadDataHandler,
    CascaderMultiPathHandler, CascaderNode, CascaderPart, CascaderPathHandler,
    CascaderSearchHandler, CascaderSearchItem, CascaderUiState, collect_leaf_paths,
    format_paths_for_strategy, resolve_path_labels, resolve_path_nodes, step_node_enabled,
    step_search_enabled,
};
use crate::data_entry::select::{MaxTagCount, clear_button_with_icon, compute_responsive_visible_count};
use crate::context::UiCtx;
use crate::data_entry::input::{AffixContent, field_affix_color, field_pad_x, field_text_color};
use crate::icons::AntIcon;
use crate::primitives::{FieldChrome, IconSource, PartModifiers, PopupFrame, Slot};
use crate::types::{ComponentSize, ValidateStatus, Variant};

pub(crate) fn resolve_columns<'a>(
    nodes: &'a [CascaderNode],
    expanded: &[String],
) -> Vec<(Vec<String>, &'a [CascaderNode])> {
    let mut cols = Vec::new();
    let mut level = nodes;
    let mut pref = Vec::new();
    let mut depth = 0usize;
    loop {
        cols.push((pref.clone(), level));
        let Some(seg) = expanded.get(depth) else {
            break;
        };
        let Some(found) = level.iter().find(|n| &n.value == seg && !n.disabled) else {
            break;
        };
        if found.children.is_empty() {
            break;
        }
        pref.push(found.value.clone());
        level = &found.children;
        depth += 1;
    }
    cols
}

pub(crate) struct CascaderKbConfig {
    pub(crate) key: String,
    pub(crate) nodes: Vec<CascaderNode>,
    pub(crate) active_cols_path: Vec<String>,
    pub(crate) checked_leaves: Vec<Vec<String>>,
    pub(crate) search_matches: Vec<CascaderSearchItem>,
    pub(crate) q_nonempty: bool,
    pub(crate) show_search: bool,
    pub(crate) change_on_select: bool,
    pub(crate) is_multi: bool,
    pub(crate) strategy: CascaderCheckedStrategy,
    pub(crate) emit_change: CascaderPathHandler,
    pub(crate) emit_multi: CascaderMultiPathHandler,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) toggle_handler: Option<rune::TxHandler>,
    pub(crate) on_load_data: Option<CascaderLoadDataHandler>,
    pub(crate) on_search: Option<CascaderSearchHandler>,
}

pub(crate) fn build_cascader_key_handler(
    cx: &UiCtx,
    cfg: Rc<CascaderKbConfig>,
    open_now: bool,
    capture_text: bool,
) -> KeyHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| match &ev.key {
        Key::Down if !open_now => {
            if let Some(t) = &cfg.toggle_handler {
                t.call(s, tx);
            }
            store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                st.active_cursor = step_node_enabled(&cfg.nodes, None, 1).map(|i| (0, i));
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
            if cfg.q_nonempty {
                store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                    st.search_cursor =
                        step_search_enabled(&cfg.search_matches, st.search_cursor, delta);
                });
            } else {
                let cols = resolve_columns(&cfg.nodes, &cfg.active_cols_path);
                store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                    let (d, cur_i) = st.active_cursor.unwrap_or((0, 0));
                    let d = d.min(cols.len().saturating_sub(1));
                    if let Some(ni) =
                        step_node_enabled(cols[d].1, st.active_cursor.map(|_| cur_i), delta)
                    {
                        st.active_cursor = Some((d, ni));
                    }
                });
            }
            true
        }
        Key::Right if open_now && !cfg.q_nonempty => {
            let cols = resolve_columns(&cfg.nodes, &cfg.active_cols_path);
            let (d, cur_i) = store
                .get::<CascaderUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_cursor)
                .unwrap_or((0, 0));
            let d = d.min(cols.len().saturating_sub(1));
            if let Some(node) = cols[d].1.get(cur_i)
                && !node.disabled
            {
                let mut next_path = cols[d].0.clone();
                next_path.push(node.value.clone());
                if !node.children.is_empty() {
                    let first_c = step_node_enabled(&node.children, None, 1).unwrap_or(0);
                    store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                        st.expanded = Some(next_path);
                        st.active_cursor = Some((d + 1, first_c));
                    });
                } else if node.is_leaf == Some(false) && !node.loading {
                    store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                        st.expanded = Some(next_path.clone());
                    });
                    if let Some(load) = &cfg.on_load_data {
                        load(s, next_path, tx);
                    }
                }
            }
            true
        }
        Key::Left if open_now && !cfg.q_nonempty => {
            let cols = resolve_columns(&cfg.nodes, &cfg.active_cols_path);
            let (d, _) = store
                .get::<CascaderUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_cursor)
                .unwrap_or((0, 0));
            if d > 0 && d < cols.len() {
                let parent_val = cfg.active_cols_path.get(d - 1).cloned();
                let parent_idx = parent_val
                    .as_deref()
                    .and_then(|pv| cols[d - 1].1.iter().position(|n| n.value == pv))
                    .unwrap_or(0);
                let trimmed: Vec<String> = cfg.active_cols_path.iter().take(d - 1).cloned().collect();
                store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                    st.expanded = Some(trimmed);
                    st.active_cursor = Some((d - 1, parent_idx));
                });
            }
            true
        }
        Key::Enter if open_now => {
            if cfg.q_nonempty {
                let pick = store
                    .get::<CascaderUiState>(&scope, &cfg.key)
                    .and_then(|st| st.search_cursor)
                    .and_then(|i| cfg.search_matches.get(i))
                    .or_else(|| cfg.search_matches.iter().find(|item| !item.disabled));
                if let Some(item) = pick
                    && !item.disabled
                {
                    if cfg.is_multi {
                        let mut item_leaves = Vec::new();
                        if let Some(tn) = item.path_nodes.last() {
                            let prefix =
                                &item.path_values[..item.path_values.len().saturating_sub(1)];
                            collect_leaf_paths(tn, prefix, &mut item_leaves);
                        }
                        let mut next = cfg.checked_leaves.clone();
                        let all_c =
                            !item_leaves.is_empty() && item_leaves.iter().all(|lp| next.contains(lp));
                        if all_c {
                            next.retain(|p| !item_leaves.contains(p));
                        } else {
                            for lp in item_leaves {
                                if !next.contains(&lp) {
                                    next.push(lp);
                                }
                            }
                        }
                        let fmt = format_paths_for_strategy(&cfg.nodes, &next, cfg.strategy);
                        (cfg.emit_multi)(s, fmt, tx);
                    } else {
                        (cfg.emit_change)(s.reborrow(), item.path_values.clone(), tx);
                        cfg.close_handler.call(s, tx);
                    }
                }
                return true;
            }
            let cols = resolve_columns(&cfg.nodes, &cfg.active_cols_path);
            let (d, cur_i) = store
                .get::<CascaderUiState>(&scope, &cfg.key)
                .and_then(|st| st.active_cursor)
                .unwrap_or((0, 0));
            let d = d.min(cols.len().saturating_sub(1));
            if let Some(node) = cols[d].1.get(cur_i)
                && !node.disabled
            {
                let mut next_path = cols[d].0.clone();
                next_path.push(node.value.clone());
                if cfg.is_multi {
                    let mut node_leaves = Vec::new();
                    collect_leaf_paths(node, &cols[d].0, &mut node_leaves);
                    let mut next = cfg.checked_leaves.clone();
                    let all_c =
                        !node_leaves.is_empty() && node_leaves.iter().all(|lp| next.contains(lp));
                    if all_c {
                        next.retain(|p| !node_leaves.contains(p));
                    } else {
                        for lp in node_leaves {
                            if !next.contains(&lp) {
                                next.push(lp);
                            }
                        }
                    }
                    let fmt = format_paths_for_strategy(&cfg.nodes, &next, cfg.strategy);
                    (cfg.emit_multi)(s, fmt, tx);
                } else if node.node_is_leaf() {
                    (cfg.emit_change)(s.reborrow(), next_path, tx);
                    cfg.close_handler.call(s, tx);
                } else if cfg.change_on_select {
                    (cfg.emit_change)(s, next_path, tx);
                }
            }
            true
        }
        Key::Text(txt) if capture_text && cfg.show_search && open_now => {
            if !txt.chars().all(char::is_control) {
                let mut next_q = String::new();
                store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                    st.query.push_str(txt);
                    st.search_cursor = None;
                    next_q = st.query.clone();
                });
                if let Some(cb) = &cfg.on_search {
                    cb(s, &next_q, tx);
                }
                tx.instant();
                return true;
            }
            false
        }
        Key::Backspace if capture_text && cfg.show_search && open_now => {
            let mut next_q = String::new();
            store.update(&scope, &cfg.key, CascaderUiState::default, |st| {
                st.query.pop();
                st.search_cursor = None;
                next_q = st.query.clone();
            });
            if let Some(cb) = &cfg.on_search {
                cb(s, &next_q, tx);
            }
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

pub(crate) struct CascaderTriggerArgs<'a> {
    pub(crate) key: &'a str,
    pub(crate) trigger_key: String,
    pub(crate) nodes: &'a [CascaderNode],
    pub(crate) cur_path: &'a [String],
    pub(crate) cur_multi: &'a [Vec<String>],
    pub(crate) placeholder: String,
    pub(crate) size: ComponentSize,
    pub(crate) variant: Variant,
    pub(crate) status: Option<ValidateStatus>,
    pub(crate) radius: f32,
    pub(crate) width: Option<f32>,
    pub(crate) measured_w: Option<f32>,
    pub(crate) disabled: bool,
    pub(crate) allow_clear: bool,
    pub(crate) is_open: bool,
    pub(crate) multiple: bool,
    pub(crate) max_tag_count: Option<MaxTagCount>,
    pub(crate) prefix: Option<AffixContent>,
    pub(crate) prefix_slot: Option<Slot>,
    pub(crate) suffix_icon: Option<IconSource>,
    pub(crate) suffix_slot: Option<Slot>,
    pub(crate) custom_trigger: Option<Slot>,
    pub(crate) display_render: Option<CascaderDisplayRender>,
    pub(crate) emit_change: CascaderPathHandler,
    pub(crate) emit_multi: CascaderMultiPathHandler,
    pub(crate) close_handler: rune::TxHandler,
    pub(crate) toggle_handler: Option<rune::TxHandler>,
    pub(crate) key_handler: KeyHandler,
    pub(crate) parts: &'a PartModifiers<CascaderPart>,
}

pub(crate) fn build_cascader_trigger(cx: &UiCtx, args: CascaderTriggerArgs<'_>) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let h = theme.size_height(args.size);
    let font = theme.size_font(args.size);
    let fg = field_text_color(theme, args.variant, args.status, args.disabled);
    let affix_c = field_affix_color(theme, args.status, args.disabled);

    let trigger = if let Some(custom) = args.custom_trigger {
        let mut trig = el()
            .key(args.trigger_key.clone())
            .role("combobox")
            .label(args.placeholder)
            .expanded(args.is_open)
            .w_fit()
            .focusable(!args.disabled)
            .keyboard_focus_only()
            .child(custom.render_el(cx));
        trig = PopupFrame::attach_trigger_width_observer(
            trig,
            cx,
            args.trigger_key,
            args.is_open,
        );
        if args.disabled {
            trig = trig.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            trig = trig
                .cursor(Cursor::Pointer)
                .on_key_handler(args.key_handler);
            if let Some(t) = args.toggle_handler {
                trig = trig.on_press(t);
            }
        }
        trig
    } else {
        let display = if args.multiple {
            if args.cur_multi.is_empty() {
                text(args.placeholder.clone())
                    .grow(1.0)
                    .truncate()
                    .font(font)
                    .color(theme.color_text_placeholder)
            } else {
                let mut tags = row().grow(1.0).min_w(0.0).flex_wrap().gap(4.0).py(2.0).center_y();
                let tag_labels: Vec<String> = args
                    .cur_multi
                    .iter()
                    .map(|p| {
                        resolve_path_labels(args.nodes, p)
                            .last()
                            .copied()
                            .unwrap_or_else(|| p.last().map_or("", String::as_str))
                            .to_owned()
                    })
                    .collect();
                let max_show = match args.max_tag_count {
                    Some(MaxTagCount::Count(m)) => m.min(args.cur_multi.len()),
                    Some(MaxTagCount::Responsive) => {
                        let avail =
                            (args.measured_w.or(args.width).unwrap_or(240.0) - 52.0).max(40.0);
                        compute_responsive_visible_count(avail, &tag_labels, theme.font_sm().size)
                    }
                    None => 3usize.min(args.cur_multi.len()),
                };
                let tag_h = (h - 8.0).clamp(18.0, 26.0);
                for (ti, _p) in args.cur_multi.iter().take(max_show).enumerate() {
                    let tag_lbl = tag_labels[ti].clone();
                    let mut next_paths = args.cur_multi.to_vec();
                    next_paths.remove(ti);
                    let em = args.emit_multi.clone();
                    let mut chip = row()
                        .key(format!("{}/tag-{ti}", args.key))
                        .h(tag_h)
                        .px(6.0)
                        .gap(4.0)
                        .center_y()
                        .radius(theme.border_radius_sm)
                        .fill(if args.disabled {
                            theme.color_fill_quaternary
                        } else {
                            theme.color_fill_secondary
                        })
                        .child(text(tag_lbl.clone()).font(theme.font_sm()).color(fg));
                    if !args.disabled {
                        chip = chip.child(
                            el().key(format!("{}/tag-x-{ti}", args.key))
                                .role("button")
                                .label(format!("Remove {tag_lbl}"))
                                .w(14.0)
                                .h(14.0)
                                .center()
                                .cursor(Cursor::Pointer)
                                .hover_group_pointer()
                                .preserve_focus_on_press(true)
                                .keyboard_focus_only()
                                .on_press(rune::TxHandler::from_erased(move |s, tx| {
                                    em(s, next_paths.clone(), tx)
                                }))
                                .child(
                                    AntIcon::new(&crate::icons::CLOSE)
                                        .size(9.0)
                                        .color(theme.color_text_tertiary)
                                        .group_color(theme.color_text)
                                        .build(cx),
                                ),
                        );
                    }
                    tags = tags.child(args.parts.apply_part(CascaderPart::Tag, chip, theme));
                }
                if args.cur_multi.len() > max_show {
                    let rem = args.cur_multi.len() - max_show;
                    let rest = el()
                        .key(format!("{}/tag-rest", args.key))
                        .h(tag_h)
                        .px(6.0)
                        .center()
                        .radius(theme.border_radius_sm)
                        .fill(theme.color_fill_secondary)
                        .child(
                            text(format!("+{rem} ..."))
                                .font(theme.font_sm())
                                .color(theme.color_text_secondary),
                        );
                    tags = tags.child(args.parts.apply_part(CascaderPart::Tag, rest, theme));
                }
                tags
            }
        } else {
            let path_nodes = resolve_path_nodes(args.nodes, args.cur_path);
            let labels: Vec<&str> = path_nodes.iter().map(|n| n.label.as_str()).collect();
            if labels.is_empty() {
                text(args.placeholder.clone())
                    .grow(1.0)
                    .truncate()
                    .font(font)
                    .color(theme.color_text_placeholder)
            } else if let Some(dr) = &args.display_render {
                el().grow(1.0)
                    .min_w(0.0)
                    .clip_x()
                    .child(dr(cx, &labels, &path_nodes))
            } else {
                text(labels.join(" / "))
                    .grow(1.0)
                    .truncate()
                    .font(font)
                    .color(fg)
            }
        };

        let mut trig = row()
            .key(args.trigger_key.clone())
            .role("combobox")
            .label(args.placeholder)
            .expanded(args.is_open)
            .min_w(120.0)
            .shrink()
            .px(field_pad_x(args.size))
            .gap(theme.padding_xxs)
            .center_y()
            .radius(args.radius)
            .focusable(!args.disabled)
            .keyboard_focus_only();
        trig = if let Some(w) = args.width {
            trig.w(w)
        } else {
            trig.w_full()
        };
        trig = PopupFrame::attach_trigger_width_observer(
            trig,
            cx,
            args.trigger_key.clone(),
            args.is_open,
        );
        trig = if args.multiple { trig.min_h(h) } else { trig.h(h) };
        if let Some(pre) = args.prefix_slot {
            let pre_el = el().color(affix_c).child(pre.render_styled(cx, font, affix_c));
            trig = trig.child(args.parts.apply_part(CascaderPart::Prefix, pre_el, theme));
        } else if let Some(pre) = args.prefix {
            trig = trig.child(args.parts.apply_part(
                CascaderPart::Prefix,
                pre.render(cx, 14.0, affix_c),
                theme,
            ));
        }
        trig = trig.child(display);

        let has_val = if args.multiple {
            !args.cur_multi.is_empty()
        } else {
            !args.cur_path.is_empty()
        };
        if args.allow_clear && !args.disabled && has_val {
            let k_clr = args.key.to_owned();
            let chg_h = args.emit_change;
            let mchg_h = args.emit_multi;
            let is_multi = args.multiple;
            let store_c = store.clone();
            let scope_c = scope.to_owned();
            let clr = clear_button_with_icon(
                cx,
                format!("{}/clear", args.key),
                "Clear selection",
                &crate::icons::CLOSE_CIRCLE_FILLED,
                true,
                Some(rune::TxHandler::from_erased(move |s, tx| {
                    store_c.update(&scope_c, &k_clr, CascaderUiState::default, |st| {
                        st.expanded = Some(Vec::new());
                        st.active_cursor = None;
                    });
                    if is_multi {
                        mchg_h(s, Vec::new(), tx);
                    } else {
                        chg_h(s, Vec::new(), tx);
                    }
                })),
            );
            trig = trig.child(args.parts.apply_part(CascaderPart::ClearButton, clr, theme));
        }

        let suf_el = if let Some(slot) = args.suffix_slot {
            el().color(affix_c).child(slot.render_styled(cx, font, affix_c))
        } else if let Some(icon) = args.suffix_icon {
            AntIcon::new(icon).size(12.0).color(affix_c).build(cx)
        } else {
            AntIcon::new(if args.is_open {
                &crate::icons::UP
            } else {
                &crate::icons::DOWN
            })
            .size(12.0)
            .color(affix_c)
            .build(cx)
        };
        trig = trig.child(args.parts.apply_part(CascaderPart::Suffix, suf_el, theme));

        trig = FieldChrome::new(args.trigger_key)
            .variant(args.variant)
            .size(args.size)
            .status(args.status)
            .disabled(args.disabled)
            .focused(args.is_open)
            .track_focus_within(false)
            .radius(args.radius)
            .apply(trig, cx);
        if args.disabled {
            trig = trig.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            trig = trig
                .cursor(Cursor::Pointer)
                .on_key_handler(args.key_handler);
            if let Some(t) = args.toggle_handler {
                trig = trig.on_press(t);
            }
            if args.is_open {
                trig = trig.on_escape_handler(args.close_handler);
            }
        }
        trig
    };
    args.parts.apply_part(CascaderPart::Trigger, trigger, theme)
}
