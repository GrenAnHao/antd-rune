//! 1:1 mouse/touch drag, multi-handle editable add/remove, Escape drag rollback,
//! and keyboard step/focus interaction handlers for `Slider`.

use rune::{Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StepHandler};

use super::slider_types::{
    HANDLE_R, HANDLE_SZ, MultiEmit, SliderRect, SliderRenderSpec, SliderUiState,
    insert_sorted_with_active, pixel_to_value, snap_value, step_in_marks, value_to_axis,
};
use crate::context::UiCtx;

pub(crate) fn attach_slider_interactions(
    mut bar: El,
    spec: &SliderRenderSpec,
    cur_values: Vec<f32>,
    mark_vals: Vec<f32>,
    emit_live: MultiEmit,
    emit_done: MultiEmit,
    cx: &UiCtx,
) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let all_handles_disabled = !cur_values.is_empty()
        && (0..cur_values.len()).all(|i| spec.is_handle_disabled(i));

    if spec.disabled || all_handles_disabled {
        return bar.disabled(true).cursor(Cursor::NotAllowed);
    }

    bar = bar.hover_group().cursor(Cursor::Pointer);
    let (min_v, max_v, step) = (spec.min, spec.max, spec.step);
    let (rev, vert, mo) = (spec.reverse, spec.vertical, spec.marks_only);
    let (drag_track, editable, min_count, max_count) =
        (spec.draggable_track, spec.editable, spec.min_count, spec.max_count);
    let disabled_handles = spec.disabled_handles.clone();
    let dir_sign: isize = if rev { -1 } else { 1 };

    // Keyboard handler: Space cycles enabled handles, arrows step active handle, Delete removes handle when editable
    let (k_kb, st_kb, sc_kb) = (spec.key.clone(), store.clone(), scope.clone());
    let (vals_kb, dis_kb, mv_kb) = (cur_values.clone(), disabled_handles.clone(), mark_vals.clone());
    let (live_kb, done_kb) = (emit_live.clone(), emit_done.clone());

    bar = bar.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        if vals_kb.is_empty() {
            return false;
        }
        let enabled_indices: Vec<usize> = (0..vals_kb.len())
            .filter(|i| !dis_kb.get(*i).copied().unwrap_or(false))
            .collect();
        if enabled_indices.is_empty() {
            return false;
        }
        let cur_active = st_kb
            .get::<SliderUiState>(&sc_kb, &k_kb)
            .map(|u| u.active)
            .filter(|i| enabled_indices.contains(i))
            .unwrap_or_else(|| *enabled_indices.last().unwrap_or(&0));

        if matches!(&ev.key, Key::Text(t) if t == " ") && enabled_indices.len() > 1 {
            let pos = enabled_indices.iter().position(|&i| i == cur_active).unwrap_or(0);
            let next_act = enabled_indices[(pos + 1) % enabled_indices.len()];
            st_kb.update(&sc_kb, &k_kb, SliderUiState::default, |u| u.active = next_act);
            return true;
        }
        if matches!(ev.key, Key::Delete | Key::Backspace) && editable && vals_kb.len() > min_count {
            let mut next = vals_kb.clone();
            next.remove(cur_active);
            let next_act = cur_active.min(next.len().saturating_sub(1));
            st_kb.update(&sc_kb, &k_kb, SliderUiState::default, |u| u.active = next_act);
            live_kb(s.reborrow(), next.clone(), tx);
            done_kb(s, next, tx);
            return true;
        }

        let cur = vals_kb[cur_active];
        let next_v = match ev.key {
            Key::Right | Key::Up => step_in_marks(cur, dir_sign, min_v, max_v, step, mo, &mv_kb),
            Key::Left | Key::Down => step_in_marks(cur, -dir_sign, min_v, max_v, step, mo, &mv_kb),
            Key::Home => min_v,
            Key::End => max_v,
            _ => return false,
        };
        let mut base = vals_kb.clone();
        base.remove(cur_active);
        let (next, new_act) = insert_sorted_with_active(&base, next_v);
        st_kb.update(&sc_kb, &k_kb, SliderUiState::default, |u| u.active = new_act);
        live_kb(s.reborrow(), next.clone(), tx);
        done_kb(s, next, tx);
        true
    }));

    if cur_values.len() == 1 && !editable {
        let (live_st, done_st) = (emit_live.clone(), emit_done.clone());
        let (v0, mv_st) = (cur_values[0], mark_vals.clone());
        bar = bar.on_step_handler(StepHandler::from_erased(move |mut s, delta, tx| {
            let next = vec![step_in_marks(v0, delta as isize, min_v, max_v, step, mo, &mv_st)];
            live_st(s.reborrow(), next.clone(), tx);
            done_st(s, next, tx);
        }));
    }

    // 1:1 drag handler supporting N handles, track-shift, editable add/drag-off remove, and Escape rollback
    let (key_drag, focus_key, st_drag, sc_drag) = (spec.key.clone(), spec.key.clone(), store, scope);
    let (vals_drag, dis_drag, mv_drag) = (cur_values, disabled_handles, mark_vals);
    bar.on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
        if d.phase == Phase::Down {
            let measured = st_drag
                .get::<SliderRect>(&sc_drag, &key_drag)
                .map(|r| if vert { r.0[3] } else { r.0[2] })
                .filter(|&len| len > HANDLE_SZ + 1.0)
                .unwrap_or_else(|| (if vert { d.h } else { d.w }).max(HANDLE_SZ + 1.0));
            let usable = (measured - HANDLE_SZ).max(1.0);
            let pos = if vert { d.y } else { d.x };
            let clicked = pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert);

            let pxs: Vec<f32> = vals_drag
                .iter()
                .map(|&v| HANDLE_R + value_to_axis(v, min_v, max_v, rev, vert) * usable)
                .collect();
            let lo_px = pxs.iter().copied().fold(f32::INFINITY, f32::min);
            let hi_px = pxs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let in_track = drag_track && vals_drag.len() >= 2 && pos > lo_px + HANDLE_R && pos < hi_px - HANDLE_R;
            let track_blocked = (0..vals_drag.len()).any(|i| dis_drag.get(i).copied().unwrap_or(false));
            let near_any_handle = pxs.iter().any(|&hx| (pos - hx).abs() <= HANDLE_R + 4.0);

            if editable && !near_any_handle && !in_track && max_count.is_none_or(|m| vals_drag.len() < m) {
                let base_before = vals_drag.clone();
                let (next, new_act) = insert_sorted_with_active(&base_before, clicked);
                st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| {
                    u.drag_snapshot = Some(vals_drag.clone());
                    u.drag_base = Some(base_before);
                    u.drag_added = true;
                    u.active = new_act;
                });
                d.set_data_rect([0.0, 0.0, usable, 0.0]);
                tx.focus(&focus_key, false);
                emit_live(s, next, tx);
                return;
            }

            if in_track && !track_blocked {
                let v_lo = vals_drag.iter().copied().fold(f32::INFINITY, f32::min);
                let v_hi = vals_drag.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| {
                    u.drag_snapshot = Some(vals_drag.clone());
                    u.drag_base = Some(vals_drag.clone());
                    u.drag_added = false;
                });
                d.set_data_rect([v_lo, v_hi, usable, 2.0]);
                tx.focus(&focus_key, false);
                return;
            }

            // Pick closest handle; ignore drag if that closest handle is individually disabled
            let closest = pxs
                .iter()
                .enumerate()
                .min_by(|(ia, a), (ib, b)| {
                    ((*a - pos).abs()).total_cmp(&((*b - pos).abs())).then_with(|| {
                        let va = (vals_drag[*ia] - clicked).abs();
                        let vb = (vals_drag[*ib] - clicked).abs();
                        va.total_cmp(&vb)
                    })
                })
                .map_or(0, |(i, _)| i);
            if dis_drag.get(closest).copied().unwrap_or(false) {
                return;
            }
            let mut base = vals_drag.clone();
            base.remove(closest);
            let (next, new_act) = insert_sorted_with_active(&base, clicked);
            st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| {
                u.drag_snapshot = Some(vals_drag.clone());
                u.drag_base = Some(base);
                u.drag_added = false;
                u.active = new_act;
            });
            d.set_data_rect([0.0, 0.0, usable, 0.0]);
            tx.focus(&focus_key, false);
            emit_live(s, next, tx);
            return;
        }

        let Some(ui_snap) = st_drag.get::<SliderUiState>(&sc_drag, &key_drag) else { return; };
        let Some(orig_snap) = ui_snap.drag_snapshot else { return; };
        let [start_lo, start_hi, usable, mode] = d.data_rect();

        if d.cancelled() {
            st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| {
                u.drag_snapshot = None;
                u.drag_base = None;
                u.drag_added = false;
            });
            emit_live(s, orig_snap, tx);
            return;
        }

        let next = if mode >= 1.5 {
            let delta_px = if vert { d.dy } else { d.dx };
            let delta_axis = delta_px / usable.max(1.0);
            let delta_norm = if vert {
                if rev { delta_axis } else { -delta_axis }
            } else if rev {
                -delta_axis
            } else {
                delta_axis
            };
            let span = (start_hi - start_lo).max(0.0);
            let raw_lo = (start_lo + delta_norm * (max_v - min_v)).clamp(min_v, (max_v - span).max(min_v));
            let snapped_lo = snap_value(raw_lo, min_v, (max_v - span).max(min_v), step, false, &[]);
            let shift = snapped_lo - start_lo;
            orig_snap.iter().map(|&v| (v + shift).clamp(min_v, max_v)).collect()
        } else {
            let base = ui_snap.drag_base.unwrap_or_else(|| orig_snap.clone());
            let perp = if vert { d.dx.abs() } else { d.dy.abs() };
            if editable && perp > 28.0 && base.len() >= min_count {
                base
            } else {
                let pos = if vert { d.start_y + d.dy } else { d.start_x + d.dx };
                let v = pixel_to_value(pos, usable, min_v, max_v, step, mo, &mv_drag, rev, vert);
                let (sorted, new_act) = insert_sorted_with_active(&base, v);
                st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| u.active = new_act);
                sorted
            }
        };

        if d.phase == Phase::Up {
            st_drag.update(&sc_drag, &key_drag, SliderUiState::default, |u| {
                u.drag_snapshot = None;
                u.drag_base = None;
                u.drag_added = false;
            });
            emit_live(s.reborrow(), next.clone(), tx);
            emit_done(s, next, tx);
        } else {
            emit_live(s, next, tx);
        }
    }))
}
