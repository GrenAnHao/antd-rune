//! Multi-stop linear gradient editor, CSS formatter, and color interpolation helpers
//! for `ColorPicker` (`mode: Gradient | Both`, drag/Escape rollback, add/delete stops).

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, Shadow, Tx, el, row, text};

use super::{
    ColorPickerMode, GradientEmit, GradientStop, PickerUiState, checkerboard,
};
use crate::context::UiCtx;
use crate::locale::is_zh_cn_tag;
use crate::theme::AntTheme;
use crate::types::{linear_to_srgb, srgb_to_linear};

fn lerp_chan_srgb(a: f32, b: f32, t: f32) -> f32 {
    let sa = linear_to_srgb(a.clamp(0.0, 1.0));
    let sb = linear_to_srgb(b.clamp(0.0, 1.0));
    srgb_to_linear((sa + (sb - sa) * t).clamp(0.0, 1.0))
}

/// Interpolates the gradient color at percentage `percent` (`0.0..=100.0`).
pub(crate) fn interpolate_gradient_color(stops: &[GradientStop], percent: f32) -> Color {
    if stops.is_empty() {
        return Color::BLACK;
    }
    let mut sorted = stops.to_vec();
    sorted.sort_by(|a, b| a.percent.total_cmp(&b.percent));
    let p = percent.clamp(0.0, 100.0);
    if p <= sorted[0].percent {
        return sorted[0].color;
    }
    let last = sorted.len() - 1;
    if p >= sorted[last].percent {
        return sorted[last].color;
    }
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if p >= a.percent && p <= b.percent {
            let span = (b.percent - a.percent).max(0.0001);
            let t = ((p - a.percent) / span).clamp(0.0, 1.0);
            return Color {
                r: lerp_chan_srgb(a.color.r, b.color.r, t),
                g: lerp_chan_srgb(a.color.g, b.color.g, t),
                b: lerp_chan_srgb(a.color.b, b.color.b, t),
                a: (a.color.a + (b.color.a - a.color.a) * t).clamp(0.0, 1.0),
            };
        }
    }
    sorted[last].color
}

/// Formats gradient stops into standard CSS `linear-gradient(90deg, ...)` string.
pub fn format_gradient_css(stops: &[GradientStop]) -> String {
    if stops.is_empty() {
        return "linear-gradient(90deg, rgb(0, 0, 0) 0%)".into();
    }
    let mut sorted = stops.to_vec();
    sorted.sort_by(|a, b| a.percent.total_cmp(&b.percent));
    let parts: Vec<String> = sorted
        .into_iter()
        .map(|s| {
            let r = (linear_to_srgb(s.color.r).clamp(0.0, 1.0) * 255.0).round() as u8;
            let g = (linear_to_srgb(s.color.g).clamp(0.0, 1.0) * 255.0).round() as u8;
            let b = (linear_to_srgb(s.color.b).clamp(0.0, 1.0) * 255.0).round() as u8;
            let pct = s.percent.clamp(0.0, 100.0).round() as i32;
            if s.color.a < 0.995 {
                format!("rgba({r}, {g}, {b}, {:.2}) {pct}%", s.color.a.clamp(0.0, 1.0))
            } else {
                format!("rgb({r}, {g}, {b}) {pct}%")
            }
        })
        .collect();
    format!("linear-gradient(90deg, {})", parts.join(", "))
}

pub(crate) fn sort_stops_with_active(mut stops: Vec<GradientStop>, active: usize) -> (Vec<GradientStop>, usize) {
    let mut indexed: Vec<(usize, GradientStop)> = stops.drain(..).enumerate().collect();
    indexed.sort_by(|a, b| a.1.percent.total_cmp(&b.1.percent).then_with(|| a.0.cmp(&b.0)));
    let next_active = indexed.iter().position(|(orig, _)| *orig == active).unwrap_or(0);
    let out = indexed.into_iter().map(|(_, s)| s).collect();
    (out, next_active)
}

pub(crate) fn gradient_linear_stops(stops: &[GradientStop]) -> Vec<(f32, Color)> {
    if stops.is_empty() {
        return vec![(0.0, Color::BLACK), (1.0, Color::WHITE)];
    }
    let mut sorted = stops.to_vec();
    sorted.sort_by(|a, b| a.percent.total_cmp(&b.percent));
    sorted.into_iter().map(|s| ((s.percent / 100.0).clamp(0.0, 1.0), s.color)).collect()
}

pub(crate) fn build_mode_switcher(
    cx: &UiCtx,
    key: &str,
    active_mode: ColorPickerMode,
    on_mode: Rc<dyn Fn(rune::StateAccess<'_>, ColorPickerMode, &mut Tx)>,
) -> El {
    let theme = cx.theme();
    let zh = is_zh_cn_tag(cx.locale().lang_tag());
    let (single_lbl, grad_lbl) = if zh { ("单色", "渐变色") } else { ("Single", "Gradient") };
    let make_tab = |sub: &str, lbl: &'static str, target: ColorPickerMode, selected: bool| {
        let cb = on_mode.clone();
        el().key(format!("{key}/mode-{sub}"))
            .role("tab")
            .label(lbl)
            .a11y_selected(selected)
            .grow(1.0)
            .h(22.0)
            .center()
            .radius(theme.border_radius_sm)
            .fill(if selected { theme.color_bg_container } else { Color::TRANSPARENT })
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, target, tx)))
            .child(
                text(lbl)
                    .font(if selected { theme.font_strong() } else { theme.font_sm() })
                    .color(if selected { theme.color_text } else { theme.color_text_secondary }),
            )
    };
    row()
        .key(format!("{key}/mode-switch"))
        .w_full()
        .h(26.0)
        .padding(2.0)
        .gap(2.0)
        .radius(theme.border_radius)
        .fill(theme.color_fill_secondary)
        .child(make_tab("single", single_lbl, ColorPickerMode::Single, active_mode == ColorPickerMode::Single))
        .child(make_tab("gradient", grad_lbl, ColorPickerMode::Gradient, active_mode == ColorPickerMode::Gradient))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_gradient_bar(
    cx: &UiCtx,
    key: &str,
    width: f32,
    stops: Vec<GradientStop>,
    active_idx: usize,
    emit_live: GradientEmit,
    emit_complete: GradientEmit,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let handle_sz = 14.0;
    let usable = (width - handle_sz).max(20.0);
    let lin_stops = gradient_linear_stops(&stops);

    let key_track = key.to_owned();
    let stops_track = stops.clone();
    let st_track = store.clone();
    let sc_track = scope.clone();
    let live_track = emit_live.clone();
    let done_track = emit_complete.clone();

    let mut bar = el()
        .key(format!("{key}/grad-bar"))
        .role("group")
        .label("Gradient stops")
        .w(width)
        .h(18.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .child(
            el().w(width)
                .h(10.0)
                .radius(5.0)
                .clip_rounded(5.0)
                .child(checkerboard(width, 10.0, 5.0, 5.0, theme.dark))
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .linear_gradient(FRAC_PI_2, &lin_stops)
                        .inert(),
                )
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .radius(5.0)
                        .border(1.0, Color::BLACK.alpha(0.08))
                        .inert(),
                )
                .inert(),
        )
        .on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
            let u = (if d.w > handle_sz { d.w } else { width }) - handle_sz;
            let pct = (((d.x - handle_sz * 0.5) / u).clamp(0.0, 1.0) * 100.0).round();
            if d.phase == Phase::Down {
                let new_c = interpolate_gradient_color(&stops_track, pct);
                let mut next = stops_track.clone();
                let new_raw_idx = next.len();
                next.push(GradientStop::new(new_c, pct));
                let (sorted, sorted_idx) = sort_stops_with_active(next, new_raw_idx);
                let _ = st_track.update::<PickerUiState>(&sc_track, &key_track, PickerUiState::default, |st| {
                    st.drag_snapshot = Some((stops_track.clone(), active_idx, new_c));
                    st.active_stop = sorted_idx;
                });
                live_track(s, sorted, tx);
                return;
            }
            let snap = st_track.get::<PickerUiState>(&sc_track, &key_track).and_then(|st| st.drag_snapshot);
            let Some((orig_stops, orig_active, ins_color)) = snap else { return; };
            if d.cancelled() {
                let _ = st_track.update::<PickerUiState>(&sc_track, &key_track, PickerUiState::default, |st| {
                    st.active_stop = orig_active;
                    st.drag_snapshot = None;
                });
                live_track(s, orig_stops, tx);
                return;
            }
            let mut next = orig_stops;
            let raw_idx = next.len();
            next.push(GradientStop::new(ins_color, pct));
            let (sorted, sorted_idx) = sort_stops_with_active(next, raw_idx);
            let _ = st_track.update::<PickerUiState>(&sc_track, &key_track, PickerUiState::default, |st| {
                st.active_stop = sorted_idx;
                if d.phase == Phase::Up {
                    st.drag_snapshot = None;
                }
            });
            live_track(s.reborrow(), sorted.clone(), tx);
            if d.phase == Phase::Up {
                done_track(s, sorted, tx);
            }
        }));

    for (i, stop) in stops.iter().enumerate() {
        let is_act = i == active_idx;
        let x = ((stop.percent / 100.0).clamp(0.0, 1.0) * usable).clamp(0.0, usable);
        let key_h = key.to_owned();
        let stops_h = stops.clone();
        let st_h = store.clone();
        let sc_h = scope.clone();
        let live_h = emit_live.clone();
        let done_h = emit_complete.clone();

        let key_del = key.to_owned();
        let stops_del = stops.clone();
        let st_del = store.clone();
        let sc_del = scope.clone();
        let live_del = emit_live.clone();
        let done_del = emit_complete.clone();

        let dot = build_stop_thumb(stop.color, is_act, handle_sz, theme);
        let mut handle = el()
            .key(format!("{key}/grad-stop-{i}"))
            .role("slider")
            .label(format!("Gradient stop {} {:.0}%", i + 1, stop.percent))
            .pin(Some(x), Some(2.0), None, None)
            .w(handle_sz)
            .h(handle_sz)
            .radius(handle_sz * 0.5)
            .center()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only();
        if is_act {
            let halo_sz = handle_sz + 4.0;
            handle = handle.child(
                el().w(halo_sz)
                    .h(halo_sz)
                    .radius(halo_sz * 0.5)
                    .fill(theme.primary.base.alpha(0.20))
                    .absolute(-2.0, -2.0)
                    .inert(),
            );
        }
        handle = handle
            .child(dot)
            .on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
                if d.phase == Phase::Down {
                    let _ = st_h.update::<PickerUiState>(&sc_h, &key_h, PickerUiState::default, |st| {
                        st.drag_snapshot = Some((stops_h.clone(), active_idx, Color::TRANSPARENT));
                        st.active_stop = i;
                    });
                    return;
                }
                let snap = st_h.get::<PickerUiState>(&sc_h, &key_h).and_then(|st| st.drag_snapshot);
                let Some((orig_stops, orig_active, _)) = snap else { return; };
                if d.cancelled() {
                    let _ = st_h.update::<PickerUiState>(&sc_h, &key_h, PickerUiState::default, |st| {
                        st.active_stop = orig_active;
                        st.drag_snapshot = None;
                    });
                    live_h(s, orig_stops, tx);
                    return;
                }
                let target_x = x + d.dx;
                let pct = ((target_x / usable).clamp(0.0, 1.0) * 100.0).round();
                let mut next = orig_stops;
                if i < next.len() {
                    next[i].percent = pct;
                }
                let (sorted, sorted_idx) = sort_stops_with_active(next, i);
                let _ = st_h.update::<PickerUiState>(&sc_h, &key_h, PickerUiState::default, |st| {
                    st.active_stop = sorted_idx;
                    if d.phase == Phase::Up {
                        st.drag_snapshot = None;
                    }
                });
                live_h(s.reborrow(), sorted.clone(), tx);
                if d.phase == Phase::Up {
                    done_h(s, sorted, tx);
                }
            }))
            .on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if matches!(ev.key, Key::Delete | Key::Backspace) && stops_del.len() > 2 {
                    let mut next = stops_del.clone();
                    next.remove(i);
                    let next_active = active_idx.min(next.len() - 1);
                    let _ = st_del.update::<PickerUiState>(&sc_del, &key_del, PickerUiState::default, |st| {
                        st.active_stop = next_active;
                    });
                    live_del(s.reborrow(), next.clone(), tx);
                    done_del(s, next, tx);
                    return true;
                }
                false
            }));
        bar = bar.child(handle);
    }
    bar
}

fn build_stop_thumb(fill: Color, active: bool, size: f32, theme: &AntTheme) -> El {
    let outer_c = if active { theme.primary.base } else { Color::WHITE };
    let mid_sz = (size - 4.0).max(6.0);
    let inner_sz = (size - 6.0).max(4.0);
    el().w(size)
        .h(size)
        .radius(size * 0.5)
        .fill(outer_c)
        .box_shadow(Shadow { blur: 2.0, color: Color::BLACK.alpha(0.35), ..Shadow::default() })
        .center()
        .inert()
        .child(
            el().w(mid_sz)
                .h(mid_sz)
                .radius(mid_sz * 0.5)
                .fill(Color::WHITE)
                .center()
                .child(el().w(inner_sz).h(inner_sz).radius(inner_sz * 0.5).fill(fill)),
        )
}
