//! Rendering & 1:1 drag math helpers for horizontal/vertical single & dual-thumb `Slider`.

use std::rc::Rc;

use rune::{
    Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StepHandler, Tx, col,
    el, row, text,
};

use crate::context::UiCtx;
use crate::theme::AntTheme;

pub(crate) const HANDLE_SZ: f32 = 14.0;
pub(crate) const HANDLE_R: f32 = HANDLE_SZ * 0.5;
pub(crate) const DOT_SZ: f32 = 8.0;
pub(crate) const DOT_INSET: f32 = HANDLE_R - DOT_SZ * 0.5;

/// Last laid-out `[x, y, w, h]` of each mounted `Slider` bar keyed by `self.key`.
#[derive(Clone, Copy)]
pub(crate) struct SliderRect(pub(crate) [f32; 4]);

/// Uncontrolled fallback values for single-thumb `Slider`.
#[derive(Clone, Copy)]
pub(crate) struct SliderSingleUi(pub(crate) f32);

/// Uncontrolled fallback `(low, high)` values for dual-thumb range `Slider`.
#[derive(Clone, Copy)]
pub(crate) struct SliderRangeUi(pub(crate) (f32, f32));

/// Active thumb index (`0` = low, `1` = high) for keyboard stepping in dual-thumb range mode.
#[derive(Clone, Copy)]
pub(crate) struct SliderActiveThumb(pub(crate) usize);

pub(crate) struct SliderMark {
    pub(crate) value: f32,
    pub(crate) label: String,
    pub(crate) color: Option<Color>,
    pub(crate) strong: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TooltipMode {
    Hover,
    Always,
    Hidden,
}

pub(crate) type SingleEmit = Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>;
pub(crate) type RangeEmit = Rc<dyn Fn(rune::StateAccess<'_>, f32, f32, &mut Tx)>;
pub(crate) type TipFormatter = Rc<dyn Fn(f32) -> String>;

pub(crate) struct SliderRenderSpec {
    pub(crate) key: String,
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) step: f32,
    pub(crate) width: Option<f32>,
    pub(crate) height: Option<f32>,
    pub(crate) disabled: bool,
    pub(crate) included: bool,
    pub(crate) reverse: bool,
    pub(crate) vertical: bool,
    pub(crate) dots: bool,
    pub(crate) marks_only: bool,
    pub(crate) draggable_track: bool,
    pub(crate) tooltip_mode: TooltipMode,
    pub(crate) tip_formatter: Option<TipFormatter>,
    pub(crate) marks: Vec<SliderMark>,
}

pub(crate) fn format_slider_value(v: f32, step: f32, fmt: Option<&TipFormatter>) -> String {
    if let Some(f) = fmt {
        return f(v);
    }
    if step >= 1.0 || (v - v.round()).abs() < 1e-3 {
        format!("{:.0}", v.round())
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// Converts a value in `[min, max]` to visual ratio `[0, 1]` along the layout main axis
/// (left->right for horizontal, top->bottom for vertical).
pub(crate) fn value_to_axis(v: f32, min_v: f32, max_v: f32, reverse: bool, vertical: bool) -> f32 {
    let norm = ((v - min_v) / (max_v - min_v).max(1e-6)).clamp(0.0, 1.0);
    if vertical {
        if reverse { norm } else { 1.0 - norm }
    } else if reverse {
        1.0 - norm
    } else {
        norm
    }
}

pub(crate) fn snap_value(
    raw: f32,
    min_v: f32,
    max_v: f32,
    step: f32,
    marks_only: bool,
    mark_vals: &[f32],
) -> f32 {
    if marks_only && !mark_vals.is_empty() {
        return mark_vals
            .iter()
            .copied()
            .min_by(|a, b| (a - raw).abs().total_cmp(&(b - raw).abs()))
            .unwrap_or(min_v)
            .clamp(min_v, max_v);
    }
    (((raw - min_v) / step).round() * step + min_v).clamp(min_v, max_v)
}

pub(crate) fn pixel_to_value(
    local_pos: f32,
    usable: f32,
    min_v: f32,
    max_v: f32,
    step: f32,
    marks_only: bool,
    mark_vals: &[f32],
    reverse: bool,
    vertical: bool,
) -> f32 {
    let axis = ((local_pos - HANDLE_R) / usable.max(1.0)).clamp(0.0, 1.0);
    let norm = if vertical {
        if reverse { axis } else { 1.0 - axis }
    } else if reverse {
        1.0 - axis
    } else {
        axis
    };
    let raw = min_v + norm * (max_v - min_v).max(1e-6);
    snap_value(raw, min_v, max_v, step, marks_only, mark_vals)
}

fn step_in_marks(cur: f32, delta: isize, min_v: f32, max_v: f32, step: f32, marks_only: bool, marks: &[f32]) -> f32 {
    if marks_only && !marks.is_empty() {
        let mut sorted = marks.to_vec();
        sorted.sort_by(f32::total_cmp);
        sorted.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        let idx = sorted
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - cur).abs().total_cmp(&(*b - cur).abs()))
            .map_or(0, |(i, _)| i);
        let next = (idx as isize + delta).clamp(0, sorted.len().saturating_sub(1) as isize) as usize;
        return sorted[next].clamp(min_v, max_v);
    }
    (cur + (delta as f32) * step).clamp(min_v, max_v)
}

fn build_handle_slot(
    handle_key: String,
    val: f32,
    spec: &SliderRenderSpec,
    theme: &AntTheme,
) -> El {
    let handle_border = if spec.disabled {
        theme.color_text_disabled
    } else {
        theme.primary.base
    };
    let inner_sz = (HANDLE_SZ - 4.0).max(4.0);
    let mut handle_circle = el()
        .key(handle_key)
        .w(HANDLE_SZ)
        .h(HANDLE_SZ)
        .radius(HANDLE_R)
        .fill(handle_border)
        .center()
        .child(
            el().w(inner_sz)
                .h(inner_sz)
                .radius(inner_sz * 0.5)
                .fill(theme.color_bg_elevated),
        );
    if !spec.disabled {
        handle_circle = handle_circle.group_fill(theme.primary.base).group_scale(1.14);
    }

    let mut slot = el().w(HANDLE_SZ).h(HANDLE_SZ).center();
    if !spec.disabled {
        slot = slot.child(
            el().w(24.0)
                .h(24.0)
                .radius(12.0)
                .fill(theme.primary.base.alpha(0.20))
                .absolute(-5.0, -5.0)
                .group_opacity(0.0, 1.0)
                .inert(),
        );
    }
    slot = slot.child(handle_circle);

    if spec.tooltip_mode != TooltipMode::Hidden && !spec.disabled {
        let tip = theme.apply_shadow(
            el().min_w(28.0)
                .px(7.0)
                .py(2.0)
                .center()
                .radius(theme.border_radius_sm)
                .fill(theme.color_bg_spotlight)
                .child(
                    text(format_slider_value(val, spec.step, spec.tip_formatter.as_ref()))
                        .font(theme.font_sm())
                        .color(theme.color_text_light_solid),
                ),
            &theme.box_shadow_tertiary,
        );
        let (ax, ay) = if spec.vertical {
            (22.0, -6.0)
        } else {
            (-25.0, -30.0)
        };
        let mut tip_wrap = row().w(64.0).center().absolute(ax, ay).inert().child(tip);
        if spec.tooltip_mode == TooltipMode::Hover {
            tip_wrap = tip_wrap.group_opacity(0.0, 1.0);
        }
        slot = slot.child(tip_wrap);
    }
    slot
}

fn collect_dot_values(spec: &SliderRenderSpec) -> Vec<f32> {
    let mut vals: Vec<f32> = spec.marks.iter().map(|m| m.value).collect();
    if spec.dots {
        let count = ((spec.max - spec.min) / spec.step).round() as usize;
        if count <= 25 {
            for i in 0..=count {
                let v = (spec.min + (i as f32) * spec.step).clamp(spec.min, spec.max);
                if !vals.iter().any(|x| (x - v).abs() < 1e-3) {
                    vals.push(v);
                }
            }
        }
    }
    vals
}

pub(crate) fn build_slider(
    spec: SliderRenderSpec,
    range_vals: Option<(f32, f32)>,
    single_val: f32,
    single_emit: SingleEmit,
    range_emit: RangeEmit,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    // Keep persistent layout rect and active-thumb entries alive across frames for WidgetStore GC.
    let _ = store.get::<SliderRect>(scope, &spec.key);
    let _ = store.get::<SliderActiveThumb>(scope, &spec.key);

    let (min_v, max_v, step) = (spec.min, spec.max, spec.step);
    let mark_vals: Vec<f32> = spec.marks.iter().map(|m| m.value).collect();
    let is_range = range_vals.is_some();
    let (v_low, v_high) = range_vals.unwrap_or((min_v, single_val));

    // Active track segment [seg_start, seg_end] along main layout axis (0..1)
    let (seg_start, seg_end) = if !spec.included {
        (0.0_f32, 0.0_f32)
    } else if is_range {
        let a = value_to_axis(v_low, min_v, max_v, spec.reverse, spec.vertical);
        let b = value_to_axis(v_high, min_v, max_v, spec.reverse, spec.vertical);
        (a.min(b), a.max(b))
    } else {
        let a = value_to_axis(min_v, min_v, max_v, spec.reverse, spec.vertical);
        let b = value_to_axis(single_val, min_v, max_v, spec.reverse, spec.vertical);
        (a.min(b), a.max(b))
    };
    let seg_len = (seg_end - seg_start).max(0.0);
    let seg_tail = (1.0 - seg_end).max(0.0);

    let track_bg = if spec.disabled {
        theme.color_text_disabled
    } else {
        theme.primary.border
    };
    let rail = if spec.vertical {
        let mut filled = el().w(4.0).h(0.0).grow(seg_len).radius(2.0).fill(track_bg);
        if !spec.disabled {
            filled = filled.group_fill(theme.primary.border_hover);
        }
        let mut track = col()
            .w(4.0)
            .h_full()
            .radius(2.0)
            .fill(theme.color_fill_tertiary)
            .child(el().w(4.0).h(0.0).grow(seg_start))
            .child(filled)
            .child(el().w(4.0).h(0.0).grow(seg_tail));
        if !spec.disabled {
            track = track.group_fill(theme.color_fill_secondary);
        }
        col().w_full().h_full().py(HANDLE_R).items_center().child(track)
    } else {
        let mut filled = el().w(0.0).grow(seg_len).h(4.0).radius(2.0).fill(track_bg);
        if !spec.disabled {
            filled = filled.group_fill(theme.primary.border_hover);
        }
        let mut track = row()
            .w_full()
            .h(4.0)
            .radius(2.0)
            .fill(theme.color_fill_tertiary)
            .child(el().w(0.0).grow(seg_start).h(4.0))
            .child(filled)
            .child(el().w(0.0).grow(seg_tail).h(4.0));
        if !spec.disabled {
            track = track.group_fill(theme.color_fill_secondary);
        }
        el().w_full().px(HANDLE_R).child(track)
    };

    let key_for_layout = spec.key.clone();
    let store_layout = store.clone();
    let scope_layout = scope.to_owned();
    let aria_label = if is_range {
        format!(
            "Slider {} - {}",
            format_slider_value(v_low, step, spec.tip_formatter.as_ref()),
            format_slider_value(v_high, step, spec.tip_formatter.as_ref()),
        )
    } else {
        format!("Slider {}", format_slider_value(single_val, step, spec.tip_formatter.as_ref()))
    };

    let mut bar = el()
        .key(spec.key.clone())
        .role("slider")
        .label(aria_label)
        .focusable(!spec.disabled)
        .keyboard_focus_only()
        .on_layout_any(move |rect, tx| {
            store_layout.set(&scope_layout, &key_for_layout, SliderRect(rect));
            tx.live_only();
        })
        .child(rail);

    bar = if spec.vertical {
        let vh = spec.height.unwrap_or(200.0);
        bar.w(24.0).h(vh).items_center()
    } else {
        let b = bar.h(24.0).center_y();
        if spec.marks.is_empty() {
            match spec.width {
                Some(w) => b.w(w),
                None => b.w_full().min_w(120.0),
            }
        } else {
            b.w_full()
        }
    };

    // Rail mark dots
    for dot_val in collect_dot_values(&spec) {
        let d_pos = value_to_axis(dot_val, min_v, max_v, spec.reverse, spec.vertical);
        let active = spec.included
            && if is_range {
                dot_val >= v_low - 1e-4 && dot_val <= v_high + 1e-4
            } else {
                dot_val <= single_val + 1e-4
            };
        let dot_c = if spec.disabled {
            theme.color_text_disabled
        } else if active {
            theme.primary.border
        } else {
            theme.color_border_secondary
        };
        let inner_dot = (DOT_SZ - 4.0).max(2.0);
        let mut dot = el()
            .w(DOT_SZ)
            .h(DOT_SZ)
            .radius(DOT_SZ * 0.5)
            .fill(dot_c)
            .center()
            .child(
                el().w(inner_dot)
                    .h(inner_dot)
                    .radius(inner_dot * 0.5)
                    .fill(theme.color_bg_elevated),
            );
        if !spec.disabled {
            dot = dot.group_fill(if active {
                theme.primary.border_hover
            } else {
                theme.color_border
            });
        }
        let dot_layer = if spec.vertical {
            col()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .py(DOT_INSET)
                .items_center()
                .inert()
                .child(el().h(0.0).grow(d_pos))
                .child(dot)
                .child(el().h(0.0).grow(1.0 - d_pos))
        } else {
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .px(DOT_INSET)
                .center_y()
                .inert()
                .child(el().w(0.0).grow(d_pos))
                .child(dot)
                .child(el().w(0.0).grow(1.0 - d_pos))
        };
        bar = bar.child(dot_layer);
    }

    // Handle layer(s)
    let place_handle = |axis_pct: f32, slot: El| {
        if spec.vertical {
            col()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .items_center()
                .child(el().h(0.0).grow(axis_pct).inert())
                .child(slot)
                .child(el().h(0.0).grow(1.0 - axis_pct).inert())
        } else {
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center_y()
                .child(el().w(0.0).grow(axis_pct).inert())
                .child(slot)
                .child(el().w(0.0).grow(1.0 - axis_pct).inert())
        }
    };

    if is_range {
        let p0 = value_to_axis(v_low, min_v, max_v, spec.reverse, spec.vertical);
        let p1 = value_to_axis(v_high, min_v, max_v, spec.reverse, spec.vertical);
        let h0 = build_handle_slot(format!("{}/handle-0", spec.key), v_low, &spec, theme);
        let h1 = build_handle_slot(format!("{}/handle-1", spec.key), v_high, &spec, theme);
        bar = bar.child(place_handle(p0, h0)).child(place_handle(p1, h1));
    } else {
        let p = value_to_axis(single_val, min_v, max_v, spec.reverse, spec.vertical);
        let h = build_handle_slot(format!("{}/handle", spec.key), single_val, &spec, theme);
        bar = bar.child(place_handle(p, h));
    }

    // Drag, step & keyboard handlers
    if !spec.disabled {
        bar = bar.hover_group().cursor(Cursor::Pointer);
        let key_for_drag = spec.key.clone();
        let focus_key = spec.key.clone();
        let rev = spec.reverse;
        let vert = spec.vertical;
        let mo = spec.marks_only;
        let drag_track = spec.draggable_track;
        let mv_drag = mark_vals.clone();

        if is_range {
            let emit_drag = range_emit.clone();
            let emit_key = range_emit.clone();
            let k_thumb_kb = spec.key.clone();
            let k_thumb_drag = spec.key.clone();
            let store_kb = store.clone();
            let scope_kb = scope.to_owned();
            let store_drag = store.clone();
            let scope_drag = scope.to_owned();
            let mv_kb = mark_vals.clone();
            let dir_sign: isize = if rev { -1 } else { 1 };
            bar = bar
                .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    let active = store_kb
                        .get::<SliderActiveThumb>(&scope_kb, &k_thumb_kb)
                        .map(|t| t.0)
                        .unwrap_or(1);
                    if matches!(&ev.key, Key::Text(t) if t == " ") {
                        store_kb.set(&scope_kb, &k_thumb_kb, SliderActiveThumb(1 - active));
                        return true;
                    }
                    let (cur, other) = if active == 0 { (v_low, v_high) } else { (v_high, v_low) };
                    let next = match ev.key {
                        Key::Right | Key::Up => step_in_marks(cur, dir_sign, min_v, max_v, step, mo, &mv_kb),
                        Key::Left | Key::Down => step_in_marks(cur, -dir_sign, min_v, max_v, step, mo, &mv_kb),
                        Key::Home => min_v,
                        Key::End => max_v,
                        _ => return false,
                    };
                    emit_key(s, next.min(other), next.max(other), tx);
                    true
                }))
                .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                if d.phase == Phase::Down {
                    let measured = store_drag
                        .get::<SliderRect>(&scope_drag, &key_for_drag)
                        .map(|r| if vert { r.0[3] } else { r.0[2] })
                        .filter(|&len| len > HANDLE_SZ + 1.0)
                        .unwrap_or_else(|| (if vert { d.h } else { d.w }).max(HANDLE_SZ + 1.0));
                    let usable = (measured - HANDLE_SZ).max(1.0);
                    let pos = if vert { d.y } else { d.x };
                    let clicked = pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert);

                    let p0 = HANDLE_R + value_to_axis(v_low, min_v, max_v, rev, vert) * usable;
                    let p1 = HANDLE_R + value_to_axis(v_high, min_v, max_v, rev, vert) * usable;
                    let (lo_px, hi_px) = (p0.min(p1), p0.max(p1));
                    let in_track = drag_track && pos > lo_px + HANDLE_R && pos < hi_px - HANDLE_R;

                    let mode = if in_track {
                        2.0_f32
                    } else {
                        let d_lo = (clicked - v_low).abs();
                        let d_hi = (clicked - v_high).abs();
                        if d_lo < d_hi || ((d_lo - d_hi).abs() < 1e-4 && clicked <= v_low) {
                            0.0
                        } else {
                            1.0
                        }
                    };
                    d.set_data_rect([v_low, v_high, usable, mode]);
                    tx.focus(&focus_key, false);
                    if mode < 0.5 {
                        store_drag.set(&scope_drag, &k_thumb_drag, SliderActiveThumb(0));
                        emit_drag(s, clicked.min(v_high), clicked.max(v_high), tx);
                    } else if mode < 1.5 {
                        store_drag.set(&scope_drag, &k_thumb_drag, SliderActiveThumb(1));
                        emit_drag(s, clicked.min(v_low), clicked.max(v_low), tx);
                    }
                    return;
                }
                let [start_lo, start_hi, usable, mode] = d.data_rect();
                if d.cancelled() {
                    emit_drag(s, start_lo.clamp(min_v, max_v), start_hi.clamp(min_v, max_v), tx);
                    return;
                }
                if mode >= 1.5 {
                    let delta_px = if vert { d.dy } else { d.dx };
                    let delta_axis = delta_px / usable.max(1.0);
                    let delta_norm = if vert {
                        if rev { delta_axis } else { -delta_axis }
                    } else if rev {
                        -delta_axis
                    } else {
                        delta_axis
                    };
                    let width_val = (start_hi - start_lo).max(0.0);
                    let raw_lo = (start_lo + delta_norm * (max_v - min_v)).clamp(min_v, (max_v - width_val).max(min_v));
                    let new_lo = snap_value(raw_lo, min_v, (max_v - width_val).max(min_v), step, false, &[]);
                    let new_hi = (new_lo + width_val).clamp(min_v, max_v);
                    emit_drag(s, new_lo, new_hi, tx);
                } else {
                    let pos = if vert { d.start_y + d.dy } else { d.start_x + d.dx };
                    let v = pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert);
                    let anchor = if mode < 0.5 { start_hi } else { start_lo };
                    emit_drag(s, v.min(anchor), v.max(anchor), tx);
                }
            }));
        } else {
            let (cb_step, cb_key, cb_drag) = (single_emit.clone(), single_emit.clone(), single_emit.clone());
            let (mv_step, mv_key) = (mark_vals.clone(), mark_vals.clone());
            let store_drag = store.clone();
            let scope_drag = scope.to_owned();
            let dir_sign: isize = if rev { -1 } else { 1 };
            bar = bar
                .on_step_handler(StepHandler::from_erased(move |s, delta, tx| {
                    cb_step(s, step_in_marks(single_val, delta as isize, min_v, max_v, step, mo, &mv_step), tx);
                }))
                .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
                    Key::Right | Key::Up => {
                        cb_key(s, step_in_marks(single_val, dir_sign, min_v, max_v, step, mo, &mv_key), tx);
                        true
                    }
                    Key::Left | Key::Down => {
                        cb_key(s, step_in_marks(single_val, -dir_sign, min_v, max_v, step, mo, &mv_key), tx);
                        true
                    }
                    Key::Home => { cb_key(s, min_v, tx); true }
                    Key::End => { cb_key(s, max_v, tx); true }
                    _ => false,
                }))
                .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                    if d.phase == Phase::Down {
                        let measured = store_drag
                            .get::<SliderRect>(&scope_drag, &key_for_drag)
                            .map(|r| if vert { r.0[3] } else { r.0[2] })
                            .filter(|&len| len > HANDLE_SZ + 1.0)
                            .unwrap_or_else(|| (if vert { d.h } else { d.w }).max(HANDLE_SZ + 1.0));
                        let usable = (measured - HANDLE_SZ).max(1.0);
                        d.data = single_val;
                        d.set_data_xy([single_val, usable]);
                        tx.focus(&focus_key, false);
                        let pos = if vert { d.y } else { d.x };
                        cb_drag(s, pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert), tx);
                        return;
                    }
                    let [start_val, usable] = d.data_xy();
                    if d.cancelled() {
                        cb_drag(s, start_val.clamp(min_v, max_v), tx);
                        return;
                    }
                    let pos = if vert { d.start_y + d.dy } else { d.start_x + d.dx };
                    cb_drag(s, pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert), tx);
                }));
        }
    } else {
        bar = bar.disabled(true).cursor(Cursor::NotAllowed);
    }

    if spec.marks.is_empty() {
        return bar;
    }

    // Marks text layer (horizontal below bar, vertical to the right of bar)
    if spec.vertical {
        let vh = spec.height.unwrap_or(200.0);
        let mut marks_layer = el().w(56.0).h(vh);
        for mark in spec.marks {
            let m_pos = value_to_axis(mark.value, min_v, max_v, spec.reverse, true);
            let active = spec.included
                && if is_range {
                    mark.value >= v_low - 1e-4 && mark.value <= v_high + 1e-4
                } else {
                    mark.value <= single_val + 1e-4
                };
            let fg = if spec.disabled {
                theme.color_text_disabled
            } else if let Some(c) = mark.color {
                c
            } else if active {
                theme.color_text
            } else {
                theme.color_text_tertiary
            };
            let font = if mark.strong {
                rune::TextStyle::new(theme.font_size_sm, 600.0).lh(18.0)
            } else {
                theme.font_sm()
            };
            let mut lbl = text(mark.label).font(font).color(fg);
            if !spec.disabled {
                let target = mark.value.clamp(min_v, max_v);
                if is_range {
                    let cb = range_emit.clone();
                    lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| {
                        let (lo, hi) = if (target - v_low).abs() <= (target - v_high).abs() {
                            (target.min(v_high), target.max(v_high))
                        } else {
                            (target.min(v_low), target.max(v_low))
                        };
                        cb(s, lo, hi, tx);
                    }));
                } else {
                    let cb = single_emit.clone();
                    lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, target, tx)));
                }
            }
            marks_layer = marks_layer.child(
                col()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .items_start()
                    .child(el().h(0.0).grow(m_pos).inert())
                    .child(lbl)
                    .child(el().h(0.0).grow(1.0 - m_pos).inert()),
            );
        }
        return row().w_fit().h(vh).gap(6.0).child(bar).child(marks_layer);
    }

    let mut marks_layer = el().w_full().h(20.0);
    for mark in spec.marks {
        let m_pos = value_to_axis(mark.value, min_v, max_v, spec.reverse, false);
        let active = spec.included
            && if is_range {
                mark.value >= v_low - 1e-4 && mark.value <= v_high + 1e-4
            } else {
                mark.value <= single_val + 1e-4
            };
        let fg = if spec.disabled {
            theme.color_text_disabled
        } else if let Some(c) = mark.color {
            c
        } else if active {
            theme.color_text
        } else {
            theme.color_text_tertiary
        };
        let font = if mark.strong {
            rune::TextStyle::new(theme.font_size_sm, 600.0).lh(18.0)
        } else {
            theme.font_sm()
        };
        let mut lbl = text(mark.label).font(font).color(fg);
        if !spec.disabled {
            let target = mark.value.clamp(min_v, max_v);
            if is_range {
                let cb = range_emit.clone();
                lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| {
                    let (lo, hi) = if (target - v_low).abs() <= (target - v_high).abs() {
                        (target.min(v_high), target.max(v_high))
                    } else {
                        (target.min(v_low), target.max(v_low))
                    };
                    cb(s, lo, hi, tx);
                }));
            } else {
                let cb = single_emit.clone();
                lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, target, tx)));
            }
        }
        marks_layer = marks_layer.child(
            row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center_y()
                .child(el().w(0.0).grow(m_pos).inert())
                .child(lbl)
                .child(el().w(0.0).grow(1.0 - m_pos).inert()),
        );
    }
    let outer = match spec.width {
        Some(w) => col().w(w),
        None => col().w_full().min_w(120.0),
    };
    outer.gap(2.0).child(bar).child(marks_layer)
}
