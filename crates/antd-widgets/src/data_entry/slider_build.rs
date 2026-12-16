//! Visual element tree builder for horizontal/vertical single, dual-range, multi-handle,
//! and editable `Slider` (`Data Entry`) with concentric borderless handles/dots and `SliderPart`.

use rune::{Color, Cursor, El, col, el, row, text};

use super::slider_drag::attach_slider_interactions;
use super::slider_types::{
    DOT_INSET, DOT_SZ, HANDLE_R, HANDLE_SZ, MultiEmit, SliderPart, SliderRect, SliderRenderSpec,
    SliderUiState, format_slider_value, value_to_axis,
};
use crate::context::UiCtx;
use crate::theme::{AntTheme, AntThemeExt};

fn build_handle_slot(
    handle_key: String,
    val: f32,
    handle_disabled: bool,
    spec: &SliderRenderSpec,
    theme: &AntTheme,
) -> El {
    let disabled_ring = crate::types::alpha_over(theme.color_text_disabled, theme.color_bg_container);
    let handle_border = if handle_disabled { disabled_ring } else { theme.primary.border };
    let inner_sz = (HANDLE_SZ - 4.0).max(4.0);
    let mut handle_circle = el()
        .key(handle_key)
        .w(HANDLE_SZ)
        .h(HANDLE_SZ)
        .radius(HANDLE_R)
        .fill(handle_border)
        .center()
        .child(el().w(inner_sz).h(inner_sz).radius(inner_sz * 0.5).fill(theme.color_bg_elevated));
    if !handle_disabled {
        handle_circle = handle_circle.group_fill(theme.primary.base).group_scale(1.14);
    }
    let handle_circle = spec.parts.apply_part(SliderPart::Handle, handle_circle, theme);

    let mut slot = el().w(HANDLE_SZ).h(HANDLE_SZ).center();
    if !handle_disabled {
        slot = slot.hover_group_pointer();
    }
    let mut adornments = el().w(0.0).h(0.0).absolute(0.0, 0.0).inert();
    let mut has_adornments = false;
    if !handle_disabled {
        has_adornments = true;
        adornments = adornments.child(
            el().w(24.0)
                .h(24.0)
                .radius(12.0)
                .fill(theme.primary.base.alpha(0.20))
                .absolute(-5.0, -5.0)
                .group_opacity(0.0, 1.0)
                .inert(),
        );
    }
    if spec.tooltip_visible() && !handle_disabled {
        has_adornments = true;
        let tip = theme.apply_shadow(
            el().min_w(28.0)
                .px(7.0)
                .py(2.0)
                .center()
                .radius(theme.border_radius_sm)
                .fill(theme.color_bg_spotlight)
                .child(
                    text(format_slider_value(val, spec.step, &spec.tip_format))
                        .font(theme.font_sm())
                        .color(theme.color_text_light_solid),
                ),
            &theme.box_shadow_tertiary,
        );
        let tip = spec.parts.apply_part(SliderPart::Tooltip, tip, theme);
        let (ax, ay) = if spec.vertical { (22.0, -6.0) } else { (-25.0, -30.0) };
        let mut tip_wrap = row().w(64.0).center().absolute(ax, ay).inert().child(tip);
        if spec.tooltip_mode == super::slider_types::TooltipMode::Hover {
            tip_wrap = tip_wrap.group_opacity(0.0, 1.0);
        }
        adornments = adornments.child(tip_wrap);
    }
    if has_adornments {
        // Zero-width anchor keeps decorative halo/tooltip out of HANDLE_SZ overflow checks.
        slot = slot.child(adornments);
    }
    slot.child(handle_circle)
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

fn value_in_included(v: f32, values: &[f32], included: bool) -> bool {
    if !included || values.is_empty() {
        return false;
    }
    if values.len() == 1 {
        v <= values[0] + 1e-4
    } else {
        let lo = values.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        v >= lo - 1e-4 && v <= hi + 1e-4
    }
}

fn build_track_bar(spec: &SliderRenderSpec, values: &[f32], theme: &AntTheme) -> El {
    let (min_v, max_v) = (spec.min, spec.max);
    let track_bg = if spec.disabled { theme.color_bg_container_disabled } else { theme.primary.border };

    let mut positions: Vec<f32> = if !spec.included || values.is_empty() {
        vec![0.0, 0.0]
    } else if values.len() == 1 {
        let a = value_to_axis(min_v, min_v, max_v, spec.reverse, spec.vertical);
        let b = value_to_axis(values[0], min_v, max_v, spec.reverse, spec.vertical);
        vec![a.min(b), a.max(b)]
    } else {
        let mut p: Vec<f32> = values
            .iter()
            .map(|&v| value_to_axis(v, min_v, max_v, spec.reverse, spec.vertical))
            .collect();
        p.sort_by(f32::total_cmp);
        p
    };
    if positions.len() < 2 {
        positions = vec![0.0, 0.0];
    }
    let overall_start = positions[0].clamp(0.0, 1.0);
    let overall_end = positions[positions.len() - 1].clamp(overall_start, 1.0);
    let overall_len = (overall_end - overall_start).max(0.0);
    let overall_tail = (1.0 - overall_end).max(0.0);

    let make_seg = |fraction: f32| -> El {
        let mut s = if spec.vertical {
            el().w(4.0).h(0.0).grow(fraction).radius(2.0).fill(track_bg)
        } else {
            el().w(0.0).grow(fraction).h(4.0).radius(2.0).fill(track_bg)
        };
        if !spec.disabled {
            s = s.group_fill(theme.primary.border_hover);
        }
        spec.parts.apply_part(SliderPart::Track, s, theme)
    };

    let mut tracks_inner = if spec.vertical {
        col().w(4.0).h(0.0).grow(overall_len).radius(2.0)
    } else {
        row().w(0.0).grow(overall_len).h(4.0).radius(2.0)
    };
    if overall_len > 1e-6 {
        for pair in positions.windows(2) {
            let sub = ((pair[1] - pair[0]) / overall_len).max(0.0);
            tracks_inner = tracks_inner.child(make_seg(sub));
        }
    }
    let tracks_el = spec.parts.apply_part(SliderPart::Tracks, tracks_inner, theme);

    let mut rail_track = if spec.vertical {
        col().w(4.0).h_full().radius(2.0).fill(theme.color_fill_tertiary)
            .child(el().w(4.0).h(0.0).grow(overall_start))
            .child(tracks_el)
            .child(el().w(4.0).h(0.0).grow(overall_tail))
    } else {
        row().w_full().h(4.0).radius(2.0).fill(theme.color_fill_tertiary)
            .child(el().w(0.0).grow(overall_start).h(4.0))
            .child(tracks_el)
            .child(el().w(0.0).grow(overall_tail).h(4.0))
    };
    if !spec.disabled {
        rail_track = rail_track.group_fill(theme.color_fill_secondary);
    }
    let rail_track = spec.parts.apply_part(SliderPart::Rail, rail_track, theme);
    if spec.vertical {
        col().w_full().h_full().py(HANDLE_R).items_center().child(rail_track)
    } else {
        el().w_full().px(HANDLE_R).child(rail_track)
    }
}

pub(crate) fn build_slider(
    spec: SliderRenderSpec,
    values: Vec<f32>,
    emit_live: MultiEmit,
    emit_done: MultiEmit,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let _ = store.get::<SliderRect>(scope, &spec.key);
    let _ = store.get::<SliderUiState>(scope, &spec.key);

    let (min_v, max_v, step) = (spec.min, spec.max, spec.step);
    let mark_vals: Vec<f32> = spec.marks.iter().map(|m| m.value).collect();
    let rail = build_track_bar(&spec, &values, theme);

    let (k_lay, store_lay, scope_lay) = (spec.key.clone(), store.clone(), scope.to_owned());
    let summary: Vec<String> = values.iter().map(|&v| format_slider_value(v, step, &spec.tip_format)).collect();
    let mut bar = el()
        .key(spec.key.clone())
        .role("slider")
        .label(format!("Slider {}", summary.join(" - ")))
        .focusable(!spec.disabled)
        .keyboard_focus_only()
        .on_layout_any(move |rect, tx| {
            store_lay.set(&scope_lay, &k_lay, SliderRect(rect));
            tx.live_only();
        })
        .child(rail);

    bar = if spec.vertical {
        bar.w(24.0).h(spec.height.unwrap_or(200.0)).items_center()
    } else {
        let b = bar.h(22.0).center_y();
        if spec.marks.is_empty() {
            match spec.width {
                Some(w) => b.w(w),
                None => b.w_full().min_w(120.0),
            }
        } else {
            b.w_full()
        }
    };

    // Rail mark dots (concentric borderless circles)
    for dot_val in collect_dot_values(&spec) {
        let d_pos = value_to_axis(dot_val, min_v, max_v, spec.reverse, spec.vertical);
        let active = value_in_included(dot_val, &values, spec.included);
        let dot_c = if spec.disabled {
            theme.color_bg_container_disabled
        } else if active {
            theme.primary.border
        } else {
            theme.color_border_secondary
        };
        let inner_dot = (DOT_SZ - 4.0).max(2.0);
        let mut dot = el().w(DOT_SZ).h(DOT_SZ).radius(DOT_SZ * 0.5).fill(dot_c).center()
            .child(el().w(inner_dot).h(inner_dot).radius(inner_dot * 0.5).fill(theme.color_bg_elevated));
        if !spec.disabled {
            dot = dot.group_fill(if active { theme.primary.border_hover } else { theme.color_border });
        }
        let dot_layer = if spec.vertical {
            col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).py(DOT_INSET).items_center().inert()
                .child(el().h(0.0).grow(d_pos)).child(dot).child(el().h(0.0).grow(1.0 - d_pos))
        } else {
            row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).px(DOT_INSET).center_y().inert()
                .child(el().w(0.0).grow(d_pos)).child(dot).child(el().w(0.0).grow(1.0 - d_pos))
        };
        bar = bar.child(dot_layer);
    }

    // Handle slots
    for (i, &val) in values.iter().enumerate() {
        let pct = value_to_axis(val, min_v, max_v, spec.reverse, spec.vertical);
        let h_key = if spec.single_handle_key && values.len() == 1 {
            format!("{}/handle", spec.key)
        } else {
            format!("{}/handle-{i}", spec.key)
        };
        let slot = build_handle_slot(h_key, val, spec.is_handle_disabled(i), &spec, theme);
        let placed = if spec.vertical {
            col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).items_center()
                .child(el().h(0.0).grow(pct).inert()).child(slot).child(el().h(0.0).grow(1.0 - pct).inert())
        } else {
            row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center_y()
                .child(el().w(0.0).grow(pct).inert()).child(slot).child(el().w(0.0).grow(1.0 - pct).inert())
        };
        bar = bar.child(placed);
    }

    bar = attach_slider_interactions(bar, &spec, values.clone(), mark_vals, emit_live.clone(), emit_done.clone(), cx);

    if spec.marks.is_empty() {
        return spec.parts.apply_root(bar, theme);
    }

    let build_mark_label = |label: String, color: Option<Color>, strong: bool, val: f32| {
        let active = value_in_included(val, &values, spec.included);
        let fg = if spec.disabled {
            theme.color_text_disabled
        } else if let Some(c) = color {
            c
        } else if active {
            theme.color_text
        } else {
            theme.color_text_tertiary
        };
        let font = if strong { rune::TextStyle::new(theme.font_size_sm, 600.0).lh(18.0) } else { theme.font_sm() };
        let mut lbl = text(label).font(font).color(fg);
        if !spec.disabled && !values.is_empty() {
            let target = val.clamp(min_v, max_v);
            let (live_m, done_m, vals_m, dis_m) =
                (emit_live.clone(), emit_done.clone(), values.clone(), spec.disabled_handles.clone());
            lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                if let Some((idx, _)) = vals_m.iter().enumerate()
                    .filter(|(i, _)| !dis_m.get(*i).copied().unwrap_or(false))
                    .min_by(|(_, a), (_, b)| ((*a - target).abs()).total_cmp(&((*b - target).abs())))
                {
                    let mut next = vals_m.clone();
                    next[idx] = target;
                    next.sort_by(f32::total_cmp);
                    live_m(s.reborrow(), next.clone(), tx);
                    done_m(s, next, tx);
                }
            }));
        }
        lbl
    };

    if spec.vertical {
        let vh = spec.height.unwrap_or(200.0);
        let mut marks_layer = el().w(56.0).h(vh);
        for mark in spec.marks {
            let m_pos = value_to_axis(mark.value, min_v, max_v, spec.reverse, true);
            let lbl = build_mark_label(mark.label, mark.color, mark.strong, mark.value);
            marks_layer = marks_layer.child(
                col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).items_start()
                    .child(el().h(0.0).grow(m_pos).inert()).child(lbl).child(el().h(0.0).grow(1.0 - m_pos).inert()),
            );
        }
        let marks_el = spec.parts.apply_part(SliderPart::Marks, marks_layer, theme);
        return spec.parts.apply_root(row().w_fit().h(vh).gap(6.0).child(bar).child(marks_el), theme);
    }

    let mut marks_layer = el().w_full().h(20.0);
    for mark in spec.marks {
        let m_pos = value_to_axis(mark.value, min_v, max_v, spec.reverse, false);
        let lbl = build_mark_label(mark.label, mark.color, mark.strong, mark.value);
        marks_layer = marks_layer.child(
            row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center_y()
                .child(el().w(0.0).grow(m_pos).inert()).child(lbl).child(el().w(0.0).grow(1.0 - m_pos).inert()),
        );
    }
    let marks_el = spec.parts.apply_part(SliderPart::Marks, marks_layer, theme);
    let outer = match spec.width { Some(w) => col().w(w), None => col().w_full().min_w(120.0) };
    spec.parts.apply_root(outer.gap(2.0).child(bar).child(marks_el), theme)
}
