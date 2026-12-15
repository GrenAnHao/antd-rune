//! Internal split-bar layout, hover/collapse state, and 1:1 drag/lazy-preview engine
//! for Ant Design `Splitter` (`.ref/ant-design/components/splitter/`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Anim, Cursor, Curve, Drag, DragHandler, Easing, El, StateAccess, Tx, col, el, row};
use rune_headless::Lens;

use super::splitter::{ShowCollapsibleIcon, SplitterLayout, SplitterPanel};
use crate::icons::{self, AntIcon};
use crate::theme::AntTheme;

pub(crate) type ResizeHandler = Rc<dyn Fn(StateAccess<'_>, Vec<f32>, &mut Tx)>;
pub(crate) type DoubleClickHandler = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

#[derive(Clone, Debug)]
struct SplitterMultiState {
    sizes: Vec<f32>,
    collapsed_saved: HashMap<usize, f32>,
    dragging_bar: Option<usize>,
    drag_start_sizes: Option<Vec<f32>>,
    lazy_preview: Option<(usize, f32)>,
}

#[derive(Clone, Copy, Debug)]
struct BarCapability {
    resizable: bool,
    start_collapsible: bool,
    end_collapsible: bool,
    show_start_icon: ShowCollapsibleIcon,
    show_end_icon: ShowCollapsibleIcon,
}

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

thread_local! {
    /// Last laid-out `[x, y, w, h]` of each mounted `Splitter` container keyed by its `self.key`.
    static SPLITTER_RECTS: RefCell<HashMap<String, [f32; 4]>> = RefCell::new(HashMap::new());
    /// Uncontrolled sizes, collapse memory, and active drag state per `Splitter` key.
    static SPLITTER_STATE: RefCell<HashMap<String, SplitterMultiState>> = RefCell::new(HashMap::new());
}

pub(crate) fn clear_state(key: &str) {
    SPLITTER_STATE.with(|m| {
        m.borrow_mut().remove(key);
    });
}

pub(crate) struct SplitterRenderSpec {
    pub(crate) key: String,
    pub(crate) legacy_two_pane: bool,
    pub(crate) layout: SplitterLayout,
    pub(crate) lazy: bool,
    pub(crate) collapsible_motion: bool,
    pub(crate) destroy_on_hidden: bool,
    pub(crate) bar_size: f32,
    pub(crate) trigger_size: f32,
    pub(crate) draggable_size: f32,
    pub(crate) ratio_lens: Option<Lens<f32>>,
    pub(crate) on_resize: Option<ResizeHandler>,
    pub(crate) on_dragger_double_click: Option<DoubleClickHandler>,
    pub(crate) panels: Vec<SplitterPanel>,
}

fn default_fractions(panels: &[SplitterPanel]) -> Vec<f32> {
    if panels.is_empty() {
        return Vec::new();
    }
    let mut fixed_sum = 0.0f32;
    let mut auto_count = 0usize;
    for p in panels {
        if let Some(s) = p.default_size.or(p.size) {
            fixed_sum += s.clamp(0.0, 1.0);
        } else {
            auto_count += 1;
        }
    }
    let auto_share = if auto_count > 0 {
        ((1.0 - fixed_sum).max(0.0)) / (auto_count as f32)
    } else {
        0.0
    };
    let mut raw: Vec<f32> = panels
        .iter()
        .map(|p| p.default_size.or(p.size).unwrap_or(auto_share).max(0.0))
        .collect();
    let total: f32 = raw.iter().sum();
    if total > 1e-4 {
        for v in &mut raw {
            *v /= total;
        }
    } else {
        let eq = 1.0 / (panels.len() as f32);
        raw.fill(eq);
    }
    raw
}

fn controlled_fractions(panels: &[SplitterPanel]) -> Option<Vec<f32>> {
    if panels.iter().all(|p| p.size.is_none()) {
        return None;
    }
    let mut fixed_sum = 0.0f32;
    let mut auto_count = 0usize;
    for p in panels {
        if let Some(s) = p.size {
            fixed_sum += s.clamp(0.0, 1.0);
        } else {
            auto_count += 1;
        }
    }
    let auto_share = if auto_count > 0 {
        ((1.0 - fixed_sum).max(0.0)) / (auto_count as f32)
    } else {
        0.0
    };
    let mut raw: Vec<f32> = panels
        .iter()
        .map(|p| p.size.unwrap_or(auto_share).clamp(0.0, 1.0))
        .collect();
    let total: f32 = raw.iter().sum();
    if total > 1e-4 && (total - 1.0).abs() > 1e-3 {
        for v in &mut raw {
            *v /= total;
        }
    }
    Some(raw)
}

fn merge_show_icon(
    prev_on: bool,
    prev_mode: ShowCollapsibleIcon,
    next_on: bool,
    next_mode: ShowCollapsibleIcon,
) -> ShowCollapsibleIcon {
    if prev_on && next_on {
        if prev_mode == ShowCollapsibleIcon::Always || next_mode == ShowCollapsibleIcon::Always {
            return ShowCollapsibleIcon::Always;
        }
        if prev_mode == ShowCollapsibleIcon::Auto || next_mode == ShowCollapsibleIcon::Auto {
            return ShowCollapsibleIcon::Auto;
        }
        return ShowCollapsibleIcon::Never;
    }
    if prev_on {
        prev_mode
    } else if next_on {
        next_mode
    } else {
        ShowCollapsibleIcon::Never
    }
}

fn bar_capabilities(panels: &[SplitterPanel], sizes: &[f32]) -> Vec<BarCapability> {
    let mut out = Vec::with_capacity(panels.len().saturating_sub(1));
    for i in 0..panels.len().saturating_sub(1) {
        let pa = &panels[i];
        let pb = &panels[i + 1];
        let sa = sizes[i];
        let sb = sizes[i + 1];
        let resizable = pa.resizable
            && pb.resizable
            && (sa > 1e-4 || pa.min <= 0.0)
            && (sb > 1e-4 || pb.min <= 0.0);

        let prev_end_col = pa.collapsible.end && sa > 1e-4;
        let next_start_exp = pb.collapsible.start && sb <= 1e-4 && sa > 1e-4;
        let start_collapsible = prev_end_col || next_start_exp;

        let next_start_col = pb.collapsible.start && sb > 1e-4;
        let prev_end_exp = pa.collapsible.end && sa <= 1e-4 && sb > 1e-4;
        let end_collapsible = next_start_col || prev_end_exp;

        let show_start_icon = merge_show_icon(
            prev_end_col,
            pa.collapsible.show_icon,
            next_start_exp,
            pb.collapsible.show_icon,
        );
        let show_end_icon = merge_show_icon(
            next_start_col,
            pb.collapsible.show_icon,
            prev_end_exp,
            pa.collapsible.show_icon,
        );

        out.push(BarCapability {
            resizable,
            start_collapsible,
            end_collapsible,
            show_start_icon,
            show_end_icon,
        });
    }
    out
}

fn apply_collapse(
    key: &str,
    bar_idx: usize,
    is_start: bool,
    mins: &[f32],
    maxs: &[f32],
    fallback_sizes: &[f32],
) -> Vec<f32> {
    SPLITTER_STATE.with(|m| {
        let mut map = m.borrow_mut();
        let entry = map.entry(key.to_owned()).or_insert_with(|| SplitterMultiState {
            sizes: fallback_sizes.to_vec(),
            collapsed_saved: HashMap::new(),
            dragging_bar: None,
            drag_start_sizes: None,
            lazy_preview: None,
        });
        if entry.sizes.len() != fallback_sizes.len() {
            entry.sizes = fallback_sizes.to_vec();
        }
        let mut sizes = fallback_sizes.to_vec();
        let cur_idx = if is_start { bar_idx } else { bar_idx + 1 };
        let tgt_idx = if is_start { bar_idx + 1 } else { bar_idx };
        let cur_sz = sizes[cur_idx];
        let tgt_sz = sizes[tgt_idx];

        if cur_sz > 1e-4 && tgt_sz > 1e-4 {
            sizes[cur_idx] = 0.0;
            sizes[tgt_idx] = tgt_sz + cur_sz;
            entry.collapsed_saved.insert(bar_idx, cur_sz);
        } else {
            let total = cur_sz + tgt_sz;
            let cur_min = mins[cur_idx];
            let cur_max = maxs[cur_idx].min(total);
            let tgt_min = mins[tgt_idx];
            let tgt_max = maxs[tgt_idx].min(total);

            let lim_start = cur_min.max(total - tgt_max);
            let lim_end = cur_max.min(total - tgt_min);
            let half_off = if tgt_min > 1e-4 {
                tgt_min
            } else {
                ((lim_end - lim_start) * 0.5).max(0.0)
            };

            let cached = entry.collapsed_saved.get(&bar_idx).copied();
            if let Some(tgt_cached) = cached {
                let cur_cached = total - tgt_cached;
                if tgt_cached > 1e-4
                    && tgt_cached <= tgt_max + 1e-4
                    && tgt_cached >= tgt_min - 1e-4
                    && cur_cached <= cur_max + 1e-4
                    && cur_cached >= cur_min - 1e-4
                {
                    sizes[tgt_idx] = tgt_cached;
                    sizes[cur_idx] = cur_cached;
                } else {
                    sizes[cur_idx] = (sizes[cur_idx] - half_off).clamp(0.0, total);
                    sizes[tgt_idx] = (sizes[tgt_idx] + half_off).clamp(0.0, total);
                }
            } else {
                sizes[cur_idx] = (sizes[cur_idx] - half_off).clamp(0.0, total);
                sizes[tgt_idx] = (sizes[tgt_idx] + half_off).clamp(0.0, total);
            }
        }
        entry.sizes = sizes.clone();
        sizes
    })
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

fn build_collapse_button(ctx: CollapseCtx<'_>, theme: &AntTheme) -> El {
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
            let next = apply_collapse(&k_col, idx, is_start, &mins, &maxs, &live);
            emit_sizes(s, tx, &lens_c, &resize_c, next);
        }))
        .child(AntIcon::new(icon_ref).size(10.0).color(theme.color_text).build(theme));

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

pub(crate) fn render_splitter(spec: SplitterRenderSpec, theme: &AntTheme) -> El {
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

    let snap = SPLITTER_STATE.with(|m| m.borrow().get(&spec.key).cloned());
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
                        SPLITTER_STATE.with(|m| {
                            let mut map = m.borrow_mut();
                            let entry = map.entry(key_drag.clone()).or_insert_with(|| SplitterMultiState {
                                sizes: start_sizes.clone(),
                                collapsed_saved: HashMap::new(),
                                dragging_bar: None,
                                drag_start_sizes: None,
                                lazy_preview: None,
                            });
                            entry.drag_start_sizes = Some(start_sizes.clone());
                            entry.dragging_bar = Some(i);
                            entry.lazy_preview = None;
                        });
                        let total_len = SPLITTER_RECTS
                            .with(|map| map.borrow().get(&key_drag).copied())
                            .map(|r| if horizontal { r[2] } else { r[3] })
                            .filter(|&v| v > 1.0)
                            .unwrap_or(600.0);
                        d.set_data_xy([start_sizes[i], total_len]);
                        return;
                    }

                    let [start_a, total_len] = d.data_xy();
                    let delta_px = if horizontal { d.dx } else { d.dy };
                    let start_snap = SPLITTER_STATE
                        .with(|m| m.borrow().get(&key_drag).and_then(|u| u.drag_start_sizes.clone()))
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
                            SPLITTER_STATE.with(|m| {
                                if let Some(entry) = m.borrow_mut().get_mut(&key_drag) {
                                    entry.lazy_preview = Some((i, preview_off));
                                }
                            });
                            tx.instant();
                            return;
                        }
                        let mut next = start_snap;
                        next[i] = next_a;
                        next[i + 1] = (pair_sum - next_a).max(0.0);
                        SPLITTER_STATE.with(|m| {
                            if let Some(entry) = m.borrow_mut().get_mut(&key_drag) {
                                entry.sizes = next.clone();
                                entry.collapsed_saved.remove(&i);
                            }
                        });
                        tx.instant();
                        emit_sizes(s, tx, &lens_d, &resize_d, next);
                        return;
                    }

                    // Phase::Up
                    let cancelled = d.cancelled();
                    let moved = d.dx.abs() > 0.5 || d.dy.abs() > 0.5;
                    SPLITTER_STATE.with(|m| {
                        if let Some(entry) = m.borrow_mut().get_mut(&key_drag) {
                            entry.dragging_bar = None;
                            entry.lazy_preview = None;
                        }
                    });
                    if cancelled {
                        let restored = SPLITTER_STATE.with(|m| {
                            let mut map = m.borrow_mut();
                            if let Some(entry) = map.get_mut(&key_drag) {
                                if let Some(orig) = entry.drag_start_sizes.take() {
                                    entry.sizes = orig.clone();
                                    return Some(orig);
                                }
                            }
                            None
                        });
                        if let Some(orig) = restored {
                            tx.instant();
                            emit_sizes(s, tx, &lens_d, &resize_d, orig);
                        }
                    } else if is_lazy && moved {
                        let mut next = start_snap;
                        next[i] = next_a;
                        next[i + 1] = (pair_sum - next_a).max(0.0);
                        SPLITTER_STATE.with(|m| {
                            if let Some(entry) = m.borrow_mut().get_mut(&key_drag) {
                                entry.drag_start_sizes = None;
                                entry.sizes = next.clone();
                                entry.collapsed_saved.remove(&i);
                            }
                        });
                        tx.instant();
                        emit_sizes(s, tx, &lens_d, &resize_d, next);
                    } else {
                        SPLITTER_STATE.with(|m| {
                            if let Some(entry) = m.borrow_mut().get_mut(&key_drag) {
                                entry.drag_start_sizes = None;
                            }
                        });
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
                theme,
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
                theme,
            ));
        }
        children.push(bar_slot);
    }

    let key_layout = spec.key.clone();
    let outer = if horizontal {
        row().w_full().h_full().min_w(0.0).min_h(0.0)
    } else {
        col().w_full().h_full().min_w(0.0).min_h(0.0)
    };
    outer
        .key(spec.key)
        .on_layout_any(move |rect, tx| {
            SPLITTER_RECTS.with(|map| {
                map.borrow_mut().insert(key_layout.clone(), rect);
            });
            tx.live_only();
        })
        .children(children)
}
