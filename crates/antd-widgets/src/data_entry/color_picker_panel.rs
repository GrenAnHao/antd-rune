//! Popup and pure-panel content builder for `ColorPicker`: 2D HSV canvas, rainbow Hue & Alpha
//! sliders, multi-stop linear gradient bar, format switcher, HEX input / readout, clear button,
//! solid/gradient presets, `panel_render`, directional popup transition, and `ColorPickerPart`.

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{Align, Color, Cursor, Drag, DragHandler, El, Phase, Shadow, Side, Tx, Tween, col, el, row, text};

use super::color_picker_gradient::{build_gradient_bar, build_mode_switcher};
use super::{
    ColorEmit, ColorFormat, ColorPanelComponents, ColorPicker, ColorPickerMode, ColorPickerPart,
    ColorPresetItem, GradientEmit, GradientStop, PickerUiState, checkerboard, clear_slash,
    color_with_hsva, gradient_swatch_box, resolve_hsv, store_hsv, swatch_box,
};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::theme::{AntTheme, AntThemeExt};
use crate::theme::palette::{hsv_to_rgb, rgb_to_hsv};
use crate::types::{Placement, PresetColor, hex, parse_hex, relative_luminance, to_hex};

const PANEL_W: f32 = 234.0;
const PALETTE_H: f32 = 160.0;
const SLIDER_W: f32 = 194.0;
const THUMB_SZ: f32 = 12.0;

pub(super) struct ColorPanelBuildCfg<'a, 'cx> {
    pub(super) picker: ColorPicker<'a>,
    pub(super) cx: &'cx UiCtx,
    pub(super) trigger_key: String,
    pub(super) cur_color: Color,
    pub(super) cur_alpha: f32,
    pub(super) fmt: ColorFormat,
    pub(super) hex_str: String,
    pub(super) display_str: String,
    pub(super) eff_mode: ColorPickerMode,
    pub(super) cur_stops: Vec<GradientStop>,
    pub(super) active_stop: usize,
    pub(super) emit_color: ColorEmit,
    pub(super) emit_color_done: ColorEmit,
    pub(super) emit_grad: GradientEmit,
    pub(super) emit_grad_done: GradientEmit,
    pub(super) close_handler: Option<rune::TxHandler>,
    pub(super) pure_panel: bool,
    pub(super) anchored: bool,
    pub(super) enter_tween: Option<Tween<f32>>,
}

fn slider_thumb(key: String, x: f32, fill: Color) -> El {
    let inner = (THUMB_SZ - 4.0).max(4.0);
    el().key(key)
        .pin(Some(x), Some(0.0), None, None)
        .w(THUMB_SZ)
        .h(THUMB_SZ)
        .radius(THUMB_SZ * 0.5)
        .fill(Color::WHITE)
        .box_shadow(Shadow { blur: 2.0, color: Color::BLACK.alpha(0.40), ..Shadow::default() })
        .center()
        .inert()
        .child(el().w(inner).h(inner).radius(inner * 0.5).fill(fill))
}

fn alpha_step_btn(
    key: String,
    label: &'static str,
    glyph: &'static str,
    theme: &AntTheme,
    on_press: rune::TxHandler,
) -> El {
    el().key(key).role("button").label(label)
        .w(14.0).h(18.0).center().radius(2.0)
        .hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
        .on_press(on_press)
        .child(text(glyph).font(theme.font_sm()).color(theme.color_text_secondary))
}

#[allow(clippy::too_many_arguments)]
fn swatch_chip(
    cx: &UiCtx,
    key: String,
    aria_label: String,
    c: Color,
    is_cur: bool,
    picker_key: String,
    on_pick: ColorEmit,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let mut chip = el()
        .key(key).role("button").label(aria_label)
        .w(22.0).h(22.0).center().radius(theme.border_radius_sm).fill(c)
        .border(if is_cur { 1.5 } else { 1.0 }, if is_cur { theme.primary.base } else { theme.color_border_secondary })
        .hover_border(theme.color_text_secondary).cursor(Cursor::Pointer).keyboard_focus_only()
        .on_press(rune::TxHandler::from_erased(move |s, tx| {
            let (nh, ns, nv) = rgb_to_hsv(c);
            store_hsv(&store, &scope, &picker_key, nh, ns, nv);
            on_pick(s, c, tx);
        }));
    if is_cur {
        let chk_c = if relative_luminance(c) > 0.55 { theme.color_text } else { theme.color_text_light_solid };
        chip = chip.child(AntIcon::new(&crate::icons::CHECK).size(11.0).color(chk_c).build(cx));
    }
    chip
}

pub(super) fn build_panel_content(cfg: ColorPanelBuildCfg<'_, '_>) -> El {
    let picker = cfg.picker;
    let cx = cfg.cx;
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let cur_color = cfg.cur_color;
    let cur_alpha = cfg.cur_alpha;
    let is_gradient = cfg.eff_mode == ColorPickerMode::Gradient;

    let (cur_h, cur_s, cur_v) = resolve_hsv(store, scope, &picker.key, cur_color);
    let pure_hue = hsv_to_rgb(cur_h, 1.0, 1.0);
    let solid_cur = hsv_to_rgb(cur_h, cur_s, cur_v);
    let lift_alpha = if cur_alpha <= 0.001 { 1.0 } else { cur_alpha };

    // Route single-color edits to either single-color callbacks OR active gradient stop
    let make_routed_emit = |is_done: bool| -> ColorEmit {
        let ec = if is_done { cfg.emit_color_done.clone() } else { cfg.emit_color.clone() };
        let eg = if is_done { cfg.emit_grad_done.clone() } else { cfg.emit_grad.clone() };
        let stops_snap = cfg.cur_stops.clone();
        let active_idx = cfg.active_stop;
        let k = picker.key.clone();
        let st = store.clone();
        let sc = scope.to_owned();
        Rc::new(move |mut s, c, tx| {
            if is_gradient {
                let mut next = stops_snap.clone();
                let idx = st.get::<PickerUiState>(&sc, &k).map_or(active_idx, |u| u.active_stop).min(next.len().saturating_sub(1));
                if let Some(slot) = next.get_mut(idx) {
                    slot.color = c;
                }
                eg(s.reborrow(), next, tx);
            } else {
                ec(s, c, tx);
            }
        })
    };
    let live_emit = make_routed_emit(false);
    let done_emit = make_routed_emit(true);
    let click_emit: ColorEmit = {
        let l = live_emit.clone();
        let d = done_emit.clone();
        Rc::new(move |mut s, c, tx| {
            l(s.reborrow(), c, tx);
            d(s, c, tx);
        })
    };

    // 1. 2D Saturation x Value interactive canvas
    let sv_x = (cur_s * PANEL_W - 8.0).clamp(-6.0, PANEL_W - 10.0);
    let sv_y = ((1.0 - cur_v) * PALETTE_H - 8.0).clamp(-6.0, PALETTE_H - 10.0);
    let (sv_live, sv_done) = (live_emit.clone(), done_emit.clone());
    let (sv_key, sv_store, sv_scope) = (picker.key.clone(), store.clone(), scope.to_owned());

    let palette_area = el()
        .key(format!("{}/palette", picker.key))
        .role("slider").label("Color saturation and brightness")
        .w(PANEL_W).h(PALETTE_H).cursor(Cursor::Crosshair)
        .child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(theme.border_radius_sm).clip_rounded(theme.border_radius_sm)
                .fill(pure_hue)
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .linear_gradient(FRAC_PI_2, [(0.0, Color::WHITE), (1.0, Color::WHITE.alpha(0.0))])
                        .inert(),
                )
                .child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .gradient(Color::BLACK.alpha(0.0), Color::BLACK)
                        .inert(),
                )
                .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(theme.border_radius_sm).border(1.0, theme.color_border_secondary).inert())
                .inert(),
        )
        .child(
            el().key(format!("{}/sv-handle", picker.key))
                .pin(Some(sv_x), Some(sv_y), None, None)
                .w(16.0).h(16.0).radius(8.0).fill(Color::WHITE)
                .box_shadow(Shadow { blur: 3.0, color: Color::BLACK.alpha(0.45), ..Shadow::default() })
                .center().inert()
                .child(el().w(12.0).h(12.0).radius(6.0).fill(solid_cur)),
        )
        .on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
            let w = if d.w > 1.0 { d.w } else { PANEL_W };
            let h = if d.h > 1.0 { d.h } else { PALETTE_H };
            if d.phase == Phase::Down {
                d.set_data_rect([cur_h, cur_s, cur_v, cur_color.a]);
                let (ns, nv) = ((d.x / w).clamp(0.0, 1.0), (1.0 - d.y / h).clamp(0.0, 1.0));
                store_hsv(&sv_store, &sv_scope, &sv_key, cur_h, ns, nv);
                sv_live(s, color_with_hsva(cur_h, ns, nv, lift_alpha), tx);
                return;
            }
            let [h0, s0, v0, a0] = d.data_rect();
            if d.cancelled() {
                store_hsv(&sv_store, &sv_scope, &sv_key, h0, s0, v0);
                sv_live(s, color_with_hsva(h0, s0, v0, a0), tx);
                return;
            }
            let (ns, nv) = ((d.x / w).clamp(0.0, 1.0), (1.0 - d.y / h).clamp(0.0, 1.0));
            let next_c = color_with_hsva(h0, ns, nv, lift_alpha);
            store_hsv(&sv_store, &sv_scope, &sv_key, h0, ns, nv);
            sv_live(s.reborrow(), next_c, tx);
            if d.phase == Phase::Up {
                sv_done(s, next_c, tx);
            }
        }));
    let palette_part = picker.parts.apply_part(ColorPickerPart::Palette, palette_area, theme);

    // 2. Smooth 13-stop Rainbow Hue Slider + Alpha Slider + Swatch preview
    let hue_stops: [(f32, Color); 13] = core::array::from_fn(|i| {
        let t = i as f32 / 12.0;
        (t, hsv_to_rgb(t * 360.0, 1.0, 1.0))
    });
    let usable = SLIDER_W - THUMB_SZ;
    let hue_thumb_x = ((cur_h / 360.0).clamp(0.0, 1.0) * usable).clamp(0.0, usable);
    let (hue_live, hue_done) = (live_emit.clone(), done_emit.clone());
    let (hue_key, hue_store, hue_scope) = (picker.key.clone(), store.clone(), scope.to_owned());
    let hue_slider = el()
        .key(format!("{}/hue", picker.key)).role("slider").label(format!("Hue {:.0}", cur_h))
        .w(SLIDER_W).h(THUMB_SZ).center_y().cursor(Cursor::Pointer)
        .child(
            el().w(SLIDER_W).h(8.0).radius(4.0)
                .linear_gradient(FRAC_PI_2, &hue_stops)
                .border(1.0, Color::BLACK.alpha(0.06)).inert(),
        )
        .child(slider_thumb(format!("{}/hue-thumb", picker.key), hue_thumb_x, pure_hue))
        .on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
            let u = (if d.w > THUMB_SZ { d.w } else { SLIDER_W }) - THUMB_SZ;
            if d.phase == Phase::Down {
                d.set_data_rect([cur_h, cur_s, cur_v, cur_color.a]);
                let (ts, tv, ta) = if cur_color.a <= 0.001 { (1.0, 1.0, 1.0) } else { (cur_s, cur_v, cur_alpha) };
                let nh = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 359.5).clamp(0.0, 359.5);
                store_hsv(&hue_store, &hue_scope, &hue_key, nh, ts, tv);
                hue_live(s, color_with_hsva(nh, ts, tv, ta), tx);
                return;
            }
            let [h0, s0, v0, a0] = d.data_rect();
            if d.cancelled() {
                store_hsv(&hue_store, &hue_scope, &hue_key, h0, s0, v0);
                hue_live(s, color_with_hsva(h0, s0, v0, a0), tx);
                return;
            }
            let (ds, dv, da) = if a0 <= 0.001 { (1.0, 1.0, 1.0) } else { (s0, v0, a0) };
            let nh = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 359.5).clamp(0.0, 359.5);
            let next_c = color_with_hsva(nh, ds, dv, da);
            store_hsv(&hue_store, &hue_scope, &hue_key, nh, ds, dv);
            hue_live(s.reborrow(), next_c, tx);
            if d.phase == Phase::Up {
                hue_done(s, next_c, tx);
            }
        }));

    let mut slider_stack = col().w(SLIDER_W).gap(8.0).child(hue_slider);
    if !picker.disabled_alpha {
        let a_thumb_x = (cur_alpha * usable).clamp(0.0, usable);
        let (a_live, a_done) = (live_emit.clone(), done_emit.clone());
        let a_slider = el()
            .key(format!("{}/alpha", picker.key)).role("slider").label(format!("Opacity {:.0}%", cur_alpha * 100.0))
            .w(SLIDER_W).h(THUMB_SZ).center_y().cursor(Cursor::Pointer)
            .child(
                el().w(SLIDER_W).h(8.0).radius(4.0).clip_rounded(4.0)
                    .child(checkerboard(SLIDER_W, 8.0, 4.0, 4.0, theme.dark))
                    .child(
                        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .linear_gradient(FRAC_PI_2, &[(0.0, solid_cur.alpha(0.0)), (1.0, solid_cur.alpha(1.0))])
                            .inert(),
                    )
                    .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(4.0).border(1.0, Color::BLACK.alpha(0.06)).inert())
                    .inert(),
            )
            .child(slider_thumb(format!("{}/alpha-thumb", picker.key), a_thumb_x, cur_color))
            .on_drag_handler(DragHandler::from_erased(move |mut s, d: &mut Drag, tx| {
                let u = (if d.w > THUMB_SZ { d.w } else { SLIDER_W }) - THUMB_SZ;
                if d.phase == Phase::Down {
                    d.set_data_rect([cur_h, cur_s, cur_v, cur_alpha]);
                    let na = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 100.0).round() / 100.0;
                    a_live(s, color_with_hsva(cur_h, cur_s, cur_v, na), tx);
                    return;
                }
                let [h0, s0, v0, a0] = d.data_rect();
                if d.cancelled() {
                    a_live(s, color_with_hsva(h0, s0, v0, a0), tx);
                    return;
                }
                let na = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 100.0).round() / 100.0;
                let next_c = color_with_hsva(h0, s0, v0, na);
                a_live(s.reborrow(), next_c, tx);
                if d.phase == Phase::Up {
                    a_done(s, next_c, tx);
                }
            }));
        slider_stack = slider_stack.child(a_slider);
    }

    let preview_box = if is_gradient {
        gradient_swatch_box(28.0, theme.border_radius_sm, 7.0, &cfg.cur_stops, theme)
    } else {
        swatch_box(28.0, theme.border_radius_sm, 7.0, cur_color, theme)
    };
    let slider_row = picker.parts.apply_part(
        ColorPickerPart::Sliders,
        row().w(PANEL_W).gap(12.0).center_y().child(slider_stack).child(preview_box),
        theme,
    );

    // 3. Format switcher + HEX input / copyable readout + Alpha % steppers
    let mut fmt_btn = row()
        .key(format!("{}/fmt", picker.key)).role("button").label(format!("Color format {}", cfg.fmt.label()))
        .h(24.0).px(5.0).gap(3.0).center_y().radius(theme.border_radius_sm).keyboard_focus_only()
        .child(text(cfg.fmt.label()).font(theme.font_sm()).color(if picker.disabled_format { theme.color_text_disabled } else { theme.color_text }))
        .child(AntIcon::new(&crate::icons::DOWN).size(10.0).color(if picker.disabled_format { theme.color_text_disabled } else { theme.color_text_tertiary }).build(cx));
    if picker.disabled_format {
        fmt_btn = fmt_btn.disabled(true).cursor(Cursor::NotAllowed);
    } else {
        let (fmt_key, fmt_store, fmt_scope) = (picker.key.clone(), store.clone(), scope.to_owned());
        let next_fmt = cfg.fmt.next();
        let user_fmt = picker.on_format_change.clone();
        fmt_btn = fmt_btn.hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| {
            let _ = fmt_store.update::<PickerUiState>(&fmt_scope, &fmt_key, PickerUiState::default, |st| st.format = Some(next_fmt));
            if let Some(cb) = &user_fmt { cb(s, next_fmt, tx); }
        }));
    }

    let mut compact_mono = theme.font_code().lh(18.0);
    compact_mono.size = 12.0;
    let value_box = if cfg.fmt == ColorFormat::Hex && let Some(edit) = picker.hex_edit {
        let mut acts = picker.hex_acts;
        if let Some(reader) = picker.hex_reader {
            let hex_emit = click_emit.clone();
            let (hex_key, hex_store, hex_scope, dis_a) = (picker.key.clone(), store.clone(), scope.to_owned(), picker.disabled_alpha);
            acts.change_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                let raw = reader(s.reborrow());
                let trimmed = raw.trim();
                if let Some(parsed) = parse_hex(trimmed) {
                    let (nh, ns, nv) = rgb_to_hsv(parsed);
                    store_hsv(&hex_store, &hex_scope, &hex_key, nh, ns, nv);
                    let has_alpha = trimmed.trim_start_matches('#').len() == 8 && !dis_a;
                    hex_emit(s, if has_alpha { parsed } else { parsed.alpha(lift_alpha) }, tx);
                }
            }));
        }
        let field = rune::text_input(edit, compact_mono)
            .key(format!("{}/hex-input", picker.key)).label("HEX color").single_line()
            .grow(1.0).min_w(0.0).h_full().align_y(Align::Center)
            .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
            .placeholder(cfg.hex_str.clone(), theme.color_text_placeholder);
        row().grow(1.0).min_w(0.0).h(24.0).px(6.0).center_y()
            .radius(theme.border_radius_sm).fill(theme.color_bg_container)
            .border(1.0, theme.color_border).hover_border(theme.primary.hover).border_layout()
            .child(acts.apply(field, false))
    } else {
        let copy_str = cfg.display_str.clone();
        row().key(format!("{}/value-readout", picker.key)).role("button")
            .label(format!("Copy {copy_str}")).help("点击复制色值")
            .grow(1.0).min_w(0.0).h(24.0).px(6.0).center_y()
            .radius(theme.border_radius_sm).fill(theme.color_bg_container)
            .border(1.0, theme.color_border).hover_border(theme.primary.hover).border_layout()
            .cursor(Cursor::Pointer).keyboard_focus_only()
            .on_press(rune::TxHandler::from_erased(move |_, tx| tx.copy(copy_str.clone())))
            .child(text(cfg.display_str).font(compact_mono).color(theme.color_text).truncate())
    };

    let mut input_row = row().w(PANEL_W).gap(6.0).center_y().child(fmt_btn).child(value_box);
    if !picker.disabled_alpha {
        let pct = (cur_alpha * 100.0).round() as i32;
        let (em_dec, em_inc) = (click_emit.clone(), click_emit.clone());
        let alpha_ctrl = row()
            .h(24.0).px(3.0).gap(2.0).center_y().radius(theme.border_radius_sm)
            .fill(theme.color_bg_container).border(1.0, theme.color_border).border_layout()
            .child(alpha_step_btn(format!("{}/alpha-dec", picker.key), "Decrease opacity", "-", theme, rune::TxHandler::from_erased(move |s, tx| {
                em_dec(s, color_with_hsva(cur_h, cur_s, cur_v, ((pct - 10).clamp(0, 100) as f32) / 100.0), tx);
            })))
            .child(text(format!("{pct}%")).font(theme.font_sm()).color(theme.color_text))
            .child(alpha_step_btn(format!("{}/alpha-inc", picker.key), "Increase opacity", "+", theme, rune::TxHandler::from_erased(move |s, tx| {
                em_inc(s, color_with_hsva(cur_h, cur_s, cur_v, ((pct + 10).clamp(0, 100) as f32) / 100.0), tx);
            })));
        input_row = input_row.child(alpha_ctrl);
    }
    let input_part = picker.parts.apply_part(ColorPickerPart::Input, input_row, theme);

    // 4. Assemble Picker sub-panel (optional mode bar, gradient stops bar, clear row, SV, sliders, input)
    let mut picker_col = col().w(PANEL_W).gap(10.0);
    let show_header_row = picker.mode == ColorPickerMode::Both || picker.allow_clear;
    if show_header_row {
        let mut hdr = row().w(PANEL_W).gap(8.0).center_y();
        if picker.mode == ColorPickerMode::Both {
            let (k_m, st_m, sc_m, u_mode) = (picker.key.clone(), store.clone(), scope.to_owned(), picker.on_mode_change.clone());
            let on_m: Rc<dyn Fn(rune::StateAccess<'_>, ColorPickerMode, &mut Tx)> =
                Rc::new(move |s, m: ColorPickerMode, tx: &mut Tx| {
                    let _ = st_m.update::<PickerUiState>(&sc_m, &k_m, PickerUiState::default, |u| u.active_mode = Some(m));
                    if let Some(cb) = &u_mode { cb(s, m, tx); }
                });
            hdr = hdr.child(el().grow(1.0).child(build_mode_switcher(cx, &picker.key, cfg.eff_mode, on_m)));
        } else {
            hdr = hdr.justify_end();
        }
        if picker.allow_clear {
            let clr_emit = click_emit.clone();
            let user_clr = picker.on_clear.clone();
            let clear_btn = el()
                .key(format!("{}/clear", picker.key)).role("button").label("Clear color").help("清除颜色")
                .w(24.0).h(24.0).radius(theme.border_radius_sm).fill(theme.color_bg_container)
                .border(1.0, theme.color_border).hover_border(theme.primary.hover).cursor(Cursor::Pointer).keyboard_focus_only()
                .child(clear_slash(22.0))
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    clr_emit(s.reborrow(), Color::TRANSPARENT, tx);
                    if let Some(cb) = &user_clr { cb.call(s, tx); }
                }));
            hdr = hdr.child(clear_btn);
        }
        picker_col = picker_col.child(hdr);
    }
    if is_gradient {
        picker_col = picker_col.child(build_gradient_bar(
            cx, &picker.key, PANEL_W, cfg.cur_stops.clone(), cfg.active_stop, cfg.emit_grad.clone(), cfg.emit_grad_done.clone(),
        ));
    }
    picker_col = picker_col.child(palette_part).child(slider_row).child(input_part);

    // 5. Presets section (solid + gradient presets)
    let mut presets_sec = col().w(PANEL_W).gap(8.0);
    if let Some(groups) = picker.presets {
        for (gi, grp) in groups.into_iter().enumerate() {
            let mut swatches = row().w(PANEL_W).flex_wrap().gap(6.0);
            for (ci, item) in grp.items.into_iter().enumerate() {
                match item {
                    ColorPresetItem::Solid(c) => {
                        let is_cur = cur_color.a > 0.01 && to_hex(c) == cfg.hex_str;
                        swatches = swatches.child(swatch_chip(
                            cx, format!("{}/preset-{gi}-{ci}", picker.key), format!("{} {}", grp.label, to_hex(c)),
                            c, is_cur, picker.key.clone(), click_emit.clone(),
                        ));
                    }
                    ColorPresetItem::Gradient(stops) => {
                        let (eg, egd, k_gp, st_gp, sc_gp) = (
                            cfg.emit_grad.clone(), cfg.emit_grad_done.clone(), picker.key.clone(), store.clone(), scope.to_owned(),
                        );
                        let chip = el()
                            .key(format!("{}/preset-grad-{gi}-{ci}", picker.key)).role("button")
                            .label(format!("{} gradient preset {}", grp.label, ci + 1))
                            .w(22.0).h(22.0).center().radius(theme.border_radius_sm)
                            .border(1.0, theme.color_border_secondary).hover_border(theme.color_text_secondary)
                            .cursor(Cursor::Pointer).keyboard_focus_only()
                            .child(gradient_swatch_box(20.0, theme.border_radius_xs, 5.0, &stops, theme))
                            .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                                let _ = st_gp.update::<PickerUiState>(&sc_gp, &k_gp, PickerUiState::default, |st| {
                                    st.active_mode = Some(ColorPickerMode::Gradient);
                                    st.active_stop = 0;
                                });
                                eg(s.reborrow(), stops.clone(), tx);
                                egd(s, stops.clone(), tx);
                            }));
                        swatches = swatches.child(chip);
                    }
                }
            }
            presets_sec = presets_sec
                .child(text(grp.label).font(theme.font_sm()).color(theme.color_text_secondary))
                .child(swatches);
        }
    } else {
        let mut preset_list: Vec<(&'static str, Color)> = PresetColor::ALL.iter().map(|&(p, name)| (name, p.seed())).collect();
        preset_list.extend([("black", hex(0x000000)), ("charcoal", hex(0x434343)), ("gray", hex(0x8C8C8C)), ("white", hex(0xFFFFFF))]);
        let mut swatches = row().w(PANEL_W).flex_wrap().gap(8.0);
        for (name, c) in preset_list {
            let is_cur = cur_color.a > 0.01 && to_hex(c) == cfg.hex_str;
            swatches = swatches.child(swatch_chip(
                cx, format!("{}/sw-{name}", picker.key), name.to_owned(), c, is_cur, picker.key.clone(), click_emit.clone(),
            ));
        }
        presets_sec = presets_sec
            .child(text("Recommended").font(theme.font_sm()).color(theme.color_text_secondary))
            .child(swatches);
    }
    let presets_part = picker.parts.apply_part(ColorPickerPart::Presets, presets_sec, theme);

    let default_body = col()
        .w(PANEL_W)
        .gap(10.0)
        .child(picker_col.clone())
        .child(el().w(PANEL_W).h(1.0).fill(theme.color_split))
        .child(presets_part.clone());
    let content = if let Some(pr) = picker.panel_render {
        pr(default_body, ColorPanelComponents { picker: picker_col, presets: presets_part }, cx)
    } else {
        default_body
    };

    let mut card = col()
        .key(format!("{}/popup", picker.key))
        .padding(12.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .child(content);
    if let Some(pw) = picker.popup_width {
        card = card.w(pw);
    }
    if theme.dark {
        card = card.border(1.0, theme.color_border_secondary);
    }
    card = picker.parts.apply_part(ColorPickerPart::Popup, theme.apply_shadow(card, &theme.box_shadow_secondary), theme);

    if cfg.pure_panel {
        return card;
    }

    let placement = match picker.placement {
        Side::Top => Placement::TopLeft,
        Side::Right => Placement::RightTop,
        Side::Left => Placement::LeftTop,
        Side::Bottom => Placement::BottomLeft,
    };
    card = card.hit().on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()));
    if cfg.anchored {
        card = card
            .anchored_fit(cfg.trigger_key.clone(), picker.placement, Align::Start, 4.0)
            .focus_return(cfg.trigger_key);
        if let Some(cl) = cfg.close_handler {
            card = card.on_escape_handler(cl);
        }
    }
    crate::motion::apply_picker_slide_transition(card, placement, theme, cfg.enter_tween.as_ref())
}
