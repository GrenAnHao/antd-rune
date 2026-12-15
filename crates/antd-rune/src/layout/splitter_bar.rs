//! Internal split-bar layout, hover/collapse state, and 1:1 drag/lazy-preview engine
//! for Ant Design `Splitter` (`.ref/ant-design/components/splitter/`).

use rune::{Anim, Cursor, Curve, Drag, DragHandler, Easing, El, StateAccess, Tx, col, el, row};
use rune_headless::Lens;

use super::splitter::{ShowCollapsibleIcon, SplitterLayout};
use super::splitter_state::{
    ResizeHandler, SplitterMultiState, SplitterRect, SplitterRenderSpec,
    apply_collapse, bar_capabilities, controlled_fractions, default_fractions,
};
use crate::context::UiCtx;
use crate::icons::{self, AntIcon};

#[derive(Clone, Copy)]
struct CollapseCtx<'a> {
    key: &'a str,
    bar_idx: usize,
    is_start: bool,
    horizontal: bool,
    half_trigger: f32,
    collapse_w: f32,
    collapse_h: f32,
    show_mode: ShowCollapsibleIcon,
    mins: &'a [f32],
    maxs: &'a [f32],
    live_sizes: &'a [f32],
    ratio_lens: &'a Option<Lens<f32>>,
    on_resize: &'a Option<ResizeHandler>,
    use_motion: bool,
}

fn emit_sizes(
    mut s: StateAccess<'_>,
    tx: &mut Tx,
    ratio_lens: &Option<Lens<f32>>,
    on_resize: &Option<ResizeHandler>,
    sizes: Vec<f32>,
) {
    if let Some(lens) = ratio_lens {
        if let Some(&first) = sizes.first() {
            *lens(s.reborrow()) = first;
        }
    }
    if let Some(cb) = on_resize {
        cb(s, sizes, tx);
    }
}

fn bar_suffix_key(root: &str, base: &str, idx: usize) -> String {
    if idx == 0 {
        format!("{root}/{base}")
    } else {
        format!("{root}/{base}-{idx}")
    }
}

fn build_collapse_button(ctx: CollapseCtx<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let icon_ref = match (ctx.horizontal, ctx.is_start) {
        (true, true) => &icons::LEFT,
        (true, false) => &icons::RIGHT,
        (false, true) => &icons::UP,
        (false, false) => &icons::DOWN,
    };
    let mut btn = el()
        .key(bar_suffix_key(
            ctx.key,
            if ctx.is_start { "collapse-start" } else { "collapse-end" },
            ctx.bar_idx,
        ))
        .role("button")
        .label(if ctx.is_start {
            "Collapse first pane"
        } else {
            "Collapse second pane"
        })
        .w(ctx.collapse_w)
        .h(ctx.collapse_h)
        .radius(theme.border_radius_xs)
        .fill(theme.color_bg_text_hover)
        .hover_fill(theme.primary.bg)
        .press_fill(theme.primary.bg_hover)
        .center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .transition(rune::Transition::none());

    if ctx.show_mode == ShowCollapsibleIcon::Auto {
        btn = btn.group_opacity(0.0, 1.0);
    }

    let store_col = cx.store().clone();
    let scope_col = cx.scope().to_owned();
    let k_col = ctx.key.to_owned();
    let idx = ctx.bar_idx;
    let is_start = ctx.is_start;
    let mins = ctx.mins.to_vec();
    let maxs = ctx.maxs.to_vec();
    let live = ctx.live_sizes.to_vec();
    let lens_c = ctx.ratio_lens.clone();
    let resize_c = ctx.on_resize.clone();
    let animate_collapse = ctx.use_motion;

    btn = btn
        .on_press(rune::TxHandler::from_erased(move |s, tx| {
            if animate_collapse {
                tx.motion_curve(Curve::tween(0.3, Easing::EASE_IN_OUT));
            } else {
                tx.instant();
            }
            let next = apply_collapse(&store_col, &scope_col, &k_col, idx, is_start, &mins, &maxs, &live);
            emit_sizes(s, tx, &lens_c, &resize_c, next);
        }))
        .child(AntIcon::new(icon_ref).size(10.0).color(theme.color_text).build(cx));

    let wrap_key = bar_suffix_key(
        ctx.key,
        if ctx.is_start { "collapse-start-wrap" } else { "collapse-end-wrap" },
        ctx.bar_idx,
    );
    if ctx.horizontal {
        let left_pin = if ctx.is_start {
            -(ctx.half_trigger + ctx.collapse_w)
        } else {
            ctx.half_trigger
        };
        el().key(wrap_key)
            .pin(Some(left_pin), Some(0.0), None, Some(0.0))
            .w(ctx.collapse_w)
            .center()
            .transition(rune::Transition::none())
            .child(btn)
    } else {
        let top_pin = if ctx.is_start {
            -(ctx.half_trigger + ctx.collapse_h)
        } else {
            ctx.half_trigger
        };
        el().key(wrap_key)
            .pin(Some(0.0), Some(top_pin), Some(0.0), None)
            .h(ctx.collapse_h)
            .center()
            .transition(rune::Transition::none())
            .child(btn)
    }
}

pub(crate) fn render_splitter(spec: SplitterRenderSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let horizontal = spec.layout == SplitterLayout::Horizontal;
    let n = spec.panels.len();
    let defaults = default_fractions(&spec.panels);
    let mins: Vec<f32> = spec.panels.iter().map(|p| p.min.clamp(0.0, 1.0)).collect();
    let maxs: Vec<f32> = spec
        .panels
        .iter()
        .enumerate()
        .map(|(i, p)| p.max.clamp(mins[i], 1.0))
        .collect();

    // Keep laid-out rect entry alive in WidgetStore across static frames while mounted.
    let _ = store.contains::<SplitterRect>(scope, &spec.key);
    let snap = store.get::<SplitterMultiState>(scope, &spec.key);
    let live_sizes = if let Some(ctrl) = controlled_fractions(&spec.panels) {
        ctrl
    } else if let Some(st) = snap.as_ref().filter(|st| st.sizes.len() == n) {
        st.sizes.clone()
    } else {
        defaults
    };

    let dragging_bar = snap.as_ref().and_then(|st| st.dragging_bar);
    let lazy_preview = snap.as_ref().and_then(|st| st.lazy_preview);
    let use_collapse_motion = spec.collapsible_motion && theme.motion;
    let caps = bar_capabilities(&spec.panels, &live_sizes);

    let bar_size = spec.bar_size.max(1.0);
    let trigger_size = spec.trigger_size.max(bar_size);
    let half_trigger = trigger_size * 0.5;
    let draggable_size = spec.draggable_size.max(4.0);
    let collapse_short = 12.0;
    let collapse_long = 24.0;
    let (collapse_w, collapse_h) = if horizontal {
        (collapse_short, collapse_long)
    } else {
        (collapse_long, collapse_short)
    };

    let mut children = Vec::with_capacity(n * 2);
    for (i, panel) in spec.panels.into_iter().enumerate() {
        let s_frac = live_sizes[i].clamp(0.0, 1.0);
        let is_collapsed = s_frac <= 1e-4;
        let destroy = panel.destroy_on_hidden.unwrap_or(spec.destroy_on_hidden);
        let pkey = if spec.legacy_two_pane && i < 2 {
            format!("{}/{}", spec.key, if i == 0 { "a" } else { "b" })
        } else {
            format!("{}/panel-{i}", spec.key)
        };
        let mut pane = col()
            .key(pkey)
            .grow(s_frac)
            .shrink()
            .clip_soft(0.0);
        if use_collapse_motion {
            pane = pane.animated_changes();
        }
        pane = if horizontal {
            pane.w(0.0).min_w(0.0).h_full()
        } else {
            pane.h(0.0).min_h(0.0).w_full()
        };
        if !(destroy && is_collapsed) {
            pane = pane.child(panel.content);
        }
        children.push(pane);

        if i + 1 >= n {
            continue;
        }
        let cap = caps[i];
        let active = dragging_bar == Some(i);

        let mut bar_slot = if horizontal {
            el().w(0.0).h_full()
        } else {
            el().w_full().h(0.0)
        }
        .key(format!("{}/bar-slot-{i}", spec.key))
        .paint_order(10)
        .hover_group()
        .child_exit(rune::Transition::none());
        if use_collapse_motion {
            bar_slot = bar_slot.animated_changes();
        }

        if spec.lazy {
            if let Some((pv_idx, px_off)) = lazy_preview {
                if pv_idx == i && px_off.abs() > 0.5 {
                    let pv = if horizontal {
                        el().key(format!("{}/preview-{i}", spec.key))
                            .pin(Some(-bar_size * 0.5), Some(0.0), None, Some(0.0))
                            .w(bar_size)
                            .offset(px_off, 0.0)
                    } else {
                        el().key(format!("{}/preview-{i}", spec.key))
                            .pin(Some(0.0), Some(-bar_size * 0.5), Some(0.0), None)
                            .h(bar_size)
                            .offset(0.0, px_off)
                    }
                    .fill(theme.primary.base.alpha(0.2))
                    .transition(rune::Transition::none())
                    .frame_motion(Anim::INSTANT);
                    bar_slot = bar_slot.child(pv);
                }
            }
        }

        // Centered visual rail (`::before`, 2px)
        let mut rail = if horizontal {
            el().w(bar_size).h_full()
        } else {
            el().w_full().h(bar_size)
        };
        rail = if active {
            rail.fill(theme.primary.bg_hover)
        } else if cap.resizable {
            rail.fill(theme.color_bg_text_hover).group_fill(theme.primary.bg)
        } else {
            rail.fill(theme.color_bg_text_hover)
        };

        let mut dragger = if horizontal {
            el().pin(Some(-half_trigger), Some(0.0), None, Some(0.0)).w(trigger_size)
        } else {
            el().pin(Some(0.0), Some(-half_trigger), Some(0.0), None).h(trigger_size)
        }
        .key(bar_suffix_key(&spec.key, "bar", i))
        .role("separator")
        .label("Resize split pane")
        .center()
        .child(rail);

        // Centered neutral grip pill (`::after`, 2x20 or 20x2) when resizable
        if cap.resizable {
            let grip = el()
                .w(if horizontal { bar_size } else { draggable_size })
                .h(if horizontal { draggable_size } else { bar_size })
                .radius(bar_size * 0.5)
                .fill(theme.color_fill);
            let grip_layer = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .child(grip);
            dragger = dragger
                .child(grip_layer)
                .hover_group_pointer()
                .cursor(if horizontal { Cursor::ResizeColumn } else { Cursor::ResizeRow });

            let store_drag = store.clone();
            let scope_drag = scope.to_owned();
            let key_drag = spec.key.clone();
            let live_for_drag = live_sizes.clone();
            let mins_d = mins.clone();
            let maxs_d = maxs.clone();
            let lens_d = spec.ratio_lens.clone();
            let resize_d = spec.on_resize.clone();
            let is_lazy = spec.lazy;

            dragger = dragger.on_drag_handler(DragHandler::from_erased(
                move |s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                    if d.phase == rune::Phase::Down {
                        let start_sizes = live_for_drag.clone();
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterMultiState::with_sizes(start_sizes.clone()),
                            |entry| {
                                entry.drag_start_sizes = Some(start_sizes.clone());
                                entry.dragging_bar = Some(i);
                                entry.lazy_preview = None;
                            },
                        );
                        let total_len = store_drag
                            .get::<SplitterRect>(&scope_drag, &key_drag)
                            .map(|r| if horizontal { r.0[2] } else { r.0[3] })
                            .filter(|&v| v > 1.0)
                            .unwrap_or(600.0);
                        d.set_data_xy([start_sizes[i], total_len]);
                        return;
                    }

                    let [start_a, total_len] = d.data_xy();
                    let delta_px = if horizontal { d.dx } else { d.dy };
                    let start_snap = store_drag
                        .get::<SplitterMultiState>(&scope_drag, &key_drag)
                        .and_then(|u| u.drag_start_sizes)
                        .unwrap_or_else(|| live_for_drag.clone());
                    let pair_sum = start_a + start_snap[i + 1];
                    let lo = mins_d[i].max(pair_sum - maxs_d[i + 1]);
                    let hi = maxs_d[i].min(pair_sum - mins_d[i + 1]).max(lo);
                    let next_a = (start_a + delta_px / total_len.max(1.0)).clamp(lo, hi);

                    if d.phase == rune::Phase::Move {
                        if delta_px.abs() < 0.01 {
                            return;
                        }
                        if is_lazy {
                            let preview_off = (next_a - start_a) * total_len;
                            store_drag.update(
                                &scope_drag,
                                &key_drag,
                                || SplitterMultiState::with_sizes(start_snap.clone()),
                                |entry| {
                                    entry.lazy_preview = Some((i, preview_off));
                                },
                            );
                            tx.instant();
                            return;
                        }
                        let mut next = start_snap;
                        next[i] = next_a;
                        next[i + 1] = (pair_sum - next_a).max(0.0);
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterMultiState::with_sizes(next.clone()),
                            |entry| {
                                entry.sizes = next.clone();
                                entry.collapsed_saved.remove(&i);
                            },
                        );
                        tx.instant();
                        emit_sizes(s, tx, &lens_d, &resize_d, next);
                        return;
                    }

                    // Phase::Up
                    let cancelled = d.cancelled();
                    let moved = d.dx.abs() > 0.5 || d.dy.abs() > 0.5;
                    if cancelled {
                        let mut restored = None;
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterMultiState::with_sizes(start_snap.clone()),
                            |entry| {
                                entry.dragging_bar = None;
                                entry.lazy_preview = None;
                                if let Some(orig) = entry.drag_start_sizes.take() {
                                    entry.sizes = orig.clone();
                                    restored = Some(orig);
                                }
                            },
                        );
                        if let Some(orig) = restored {
                            tx.instant();
                            emit_sizes(s, tx, &lens_d, &resize_d, orig);
                        }
                    } else if is_lazy && moved {
                        let mut next = start_snap;
                        next[i] = next_a;
                        next[i + 1] = (pair_sum - next_a).max(0.0);
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterMultiState::with_sizes(next.clone()),
                            |entry| {
                                entry.dragging_bar = None;
                                entry.lazy_preview = None;
                                entry.drag_start_sizes = None;
                                entry.sizes = next.clone();
                                entry.collapsed_saved.remove(&i);
                            },
                        );
                        tx.instant();
                        emit_sizes(s, tx, &lens_d, &resize_d, next);
                    } else {
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterMultiState::with_sizes(start_snap.clone()),
                            |entry| {
                                entry.dragging_bar = None;
                                entry.lazy_preview = None;
                                entry.drag_start_sizes = None;
                            },
                        );
                    }
                },
            ));
        }

        if let Some(dbl) = &spec.on_dragger_double_click {
            let dbl_c = dbl.clone();
            dragger = dragger.on_double_press(rune::TxHandler::from_erased(move |s, tx| {
                if use_collapse_motion {
                    tx.motion_curve(Curve::tween(0.3, Easing::EASE_IN_OUT));
                } else {
                    tx.instant();
                }
                dbl_c(s, i, tx);
            }));
        }

        bar_slot = bar_slot.child(dragger);

        if cap.start_collapsible && cap.show_start_icon != ShowCollapsibleIcon::Never {
            bar_slot = bar_slot.child(build_collapse_button(
                CollapseCtx {
                    key: &spec.key,
                    bar_idx: i,
                    is_start: true,
                    horizontal,
                    half_trigger,
                    collapse_w,
                    collapse_h,
                    show_mode: cap.show_start_icon,
                    mins: &mins,
                    maxs: &maxs,
                    live_sizes: &live_sizes,
                    ratio_lens: &spec.ratio_lens,
                    on_resize: &spec.on_resize,
                    use_motion: use_collapse_motion,
                },
                cx,
            ));
        }
        if cap.end_collapsible && cap.show_end_icon != ShowCollapsibleIcon::Never {
            bar_slot = bar_slot.child(build_collapse_button(
                CollapseCtx {
                    key: &spec.key,
                    bar_idx: i,
                    is_start: false,
                    horizontal,
                    half_trigger,
                    collapse_w,
                    collapse_h,
                    show_mode: cap.show_end_icon,
                    mins: &mins,
                    maxs: &maxs,
                    live_sizes: &live_sizes,
                    ratio_lens: &spec.ratio_lens,
                    on_resize: &spec.on_resize,
                    use_motion: use_collapse_motion,
                },
                cx,
            ));
        }
        children.push(bar_slot);
    }

    let store_layout = store.clone();
    let scope_layout = scope.to_owned();
    let key_layout = spec.key.clone();
    let outer = if horizontal {
        row().w_full().h_full().min_w(0.0).min_h(0.0)
    } else {
        col().w_full().h_full().min_w(0.0).min_h(0.0)
    };
    outer
        .key(spec.key)
        .on_layout_any(move |rect, tx| {
            store_layout.set(&scope_layout, &key_layout, SplitterRect(rect));
            tx.live_only();
        })
        .children(children)
}
