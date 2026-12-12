//! Ant Design `ColorPicker` (`Data Entry`) with 2D HSV saturation/value canvas,
//! draggable rainbow hue & alpha sliders, editable HEX/RGB/HSB input, clear button,
//! and recommended preset swatches.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::rc::Rc;

use rune::{
    Align, Color, Cursor, Drag, DragHandler, El, Phase, Shadow, TextEdit, Transition, Tx, col, el,
    row, text,
};
use rune_headless::EditActs;

use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::theme::palette::{hsv_to_rgb, rgb_to_hsv};
use crate::types::{
    ComponentSize, PresetColor, hex, linear_to_srgb, parse_hex, relative_luminance, to_hex,
};

const PANEL_W: f32 = 234.0;
const PALETTE_H: f32 = 160.0;
const SLIDER_W: f32 = 194.0;
const THUMB_SZ: f32 = 12.0;

/// Active text display format inside the `ColorPicker` input row (`HEX` / `RGB` / `HSB`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsb,
}

impl ColorFormat {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsb => "HSB",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Hex => Self::Rgb,
            Self::Rgb => Self::Hsb,
            Self::Hsb => Self::Hex,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PickerUiState {
    open: bool,
    uncontrolled_color: Option<Color>,
    hue: f32,
    sat: f32,
    val: f32,
    format: ColorFormat,
}

impl Default for PickerUiState {
    fn default() -> Self {
        Self {
            open: false,
            uncontrolled_color: None,
            hue: 215.0,
            sat: 0.91,
            val: 1.0,
            format: ColorFormat::Hex,
        }
    }
}

thread_local! {
    static PICKER_UI: RefCell<HashMap<String, PickerUiState>> = RefCell::new(HashMap::new());
}

/// Clears internal `ColorPicker` UI caches (useful for isolated tests).
pub fn clear_picker_cache() {
    PICKER_UI.with(|m| m.borrow_mut().clear());
}

fn format_color_text(c: Color, fmt: ColorFormat, include_alpha: bool) -> String {
    if c.a <= 0.001 {
        return "transparent".into();
    }
    let a_pct = (c.a.clamp(0.0, 1.0) * 100.0).round() as u8;
    match fmt {
        ColorFormat::Hex => {
            let base = to_hex(c);
            if include_alpha && a_pct < 100 {
                let ab = (c.a.clamp(0.0, 1.0) * 255.0).round() as u8;
                format!("{base}{ab:02X}")
            } else {
                base
            }
        }
        ColorFormat::Rgb => {
            let r = (linear_to_srgb(c.r).clamp(0.0, 1.0) * 255.0).round() as u8;
            let g = (linear_to_srgb(c.g).clamp(0.0, 1.0) * 255.0).round() as u8;
            let b = (linear_to_srgb(c.b).clamp(0.0, 1.0) * 255.0).round() as u8;
            if include_alpha && a_pct < 100 {
                format!("rgba({r}, {g}, {b}, {:.2})", c.a.clamp(0.0, 1.0))
            } else {
                format!("rgb({r}, {g}, {b})")
            }
        }
        ColorFormat::Hsb => {
            let (h, s, v) = rgb_to_hsv(c);
            format!("hsb({:.0}, {:.0}%, {:.0}%)", h.round(), (s * 100.0).round(), (v * 100.0).round())
        }
    }
}

fn color_with_hsva(h: f32, s: f32, v: f32, a: f32) -> Color {
    hsv_to_rgb(h, s, v).alpha(a.clamp(0.0, 1.0))
}

fn colors_close(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 0.012 && (a.g - b.g).abs() < 0.012 && (a.b - b.b).abs() < 0.012
}

/// Resolves stable `(h, s, v)` for `color` without losing hue on pure black/white/gray/transparent.
fn resolve_hsv(key: &str, color: Color) -> (f32, f32, f32) {
    let (h, s, v) = rgb_to_hsv(color);
    PICKER_UI.with(|map| {
        let mut m = map.borrow_mut();
        let st = m.entry(key.to_owned()).or_default();
        if color.a <= 0.001 || colors_close(hsv_to_rgb(st.hue, st.sat, st.val), color) {
            return (st.hue, st.sat, st.val);
        }
        if s > 0.01 && v > 0.01 {
            st.hue = h;
        }
        st.sat = s;
        st.val = v;
        (st.hue, st.sat, st.val)
    })
}

fn store_hsv(key: &str, h: f32, s: f32, v: f32) {
    PICKER_UI.with(|map| {
        let mut m = map.borrow_mut();
        let st = m.entry(key.to_owned()).or_default();
        st.hue = ((h % 360.0) + 360.0) % 360.0;
        st.sat = s.clamp(0.0, 1.0);
        st.val = v.clamp(0.0, 1.0);
    });
}

fn checkerboard(w: f32, h: f32, radius: f32, tile: f32, dark: bool) -> El {
    let cols = ((w / tile).ceil() as usize).clamp(2, 36);
    let rows = ((h / tile).ceil() as usize).clamp(2, 6);
    let light_c = if dark { hex(0x2A2A2A) } else { Color::WHITE };
    let alt_c = if dark { hex(0x3D3D3D) } else { Color::BLACK.alpha(0.08) };
    let mut grid = col().w(w).h(h).radius(radius).clip_rounded(radius).fill(light_c).inert();
    for r in 0..rows {
        let mut line = row().w(w).h(tile);
        for c in 0..cols {
            let fill = if (r + c) % 2 == 1 { alt_c } else { Color::TRANSPARENT };
            line = line.child(el().w(tile).h(tile).fill(fill));
        }
        grid = grid.child(line);
    }
    grid
}

fn clear_slash(size: f32) -> El {
    el().w(size).h(size).center().clip_x().clip_y().inert().child(
        el().w(size * 1.45).h(2.0).fill(hex(0xF5222D)).rotate(-FRAC_PI_4),
    )
}

fn swatch_box(size: f32, radius: f32, tile: f32, color: Color, theme: &AntTheme) -> El {
    let inner = (size - 2.0).max(4.0);
    let mut box_el = el()
        .w(size).h(size).radius(radius).clip_rounded(radius)
        .border(1.0, theme.color_border_secondary).border_layout()
        .child(checkerboard(inner, inner, radius, tile, theme.dark))
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).fill(color).inert());
    if color.a <= 0.001 {
        box_el = box_el.child(clear_slash(inner));
    }
    box_el
}

fn slider_thumb(key: String, x: f32, fill: Color) -> El {
    el().key(key)
        .pin(Some(x), Some(0.0), None, None)
        .w(THUMB_SZ).h(THUMB_SZ).radius(THUMB_SZ * 0.5)
        .fill(fill).border(2.0, Color::WHITE)
        .box_shadow(Shadow { blur: 2.0, color: Color::BLACK.alpha(0.40), ..Shadow::default() })
        .inert()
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

type ColorEmit = Rc<dyn Fn(rune::StateAccess<'_>, Color, &mut Tx)>;

/// Interactive Ant Design `ColorPicker` with 2D SV canvas, Hue & Alpha sliders, editable HEX /
/// format switcher, clear support, and recommended presets.
pub struct ColorPicker<'a> {
    key: String,
    value: Color,
    open: Option<bool>,
    show_text: bool,
    disabled_alpha: bool,
    allow_clear: bool,
    size: Option<ComponentSize>,
    disabled: bool,
    hex_edit: Option<&'a TextEdit>,
    hex_acts: EditActs,
    hex_reader: Option<Rc<dyn Fn(rune::StateAccess<'_>) -> String>>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<ColorEmit>,
}

impl<'a> ColorPicker<'a> {
    pub fn new(key: impl Into<String>, value: Color) -> Self {
        Self {
            key: key.into(),
            value,
            open: None,
            show_text: false,
            disabled_alpha: false,
            allow_clear: false,
            size: None,
            disabled: false,
            hex_edit: None,
            hex_acts: EditActs::new(),
            hex_reader: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn show_text(mut self, show: bool) -> Self { self.show_text = show; self }
    pub fn disabled_alpha(mut self, disabled: bool) -> Self { self.disabled_alpha = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    /// Binds a `TextEdit` buffer for direct live HEX typing inside the popup panel.
    pub fn hex_input<S: 'static>(
        mut self,
        edit: &'a TextEdit,
        accessor: impl for<'b> Fn(&'b mut S) -> &'b mut TextEdit + 'static,
    ) -> Self {
        let acc = Rc::new(accessor);
        let acc_edit = Rc::clone(&acc);
        self.hex_edit = Some(edit);
        self.hex_acts.edit(move |s: &mut S| acc_edit(s));
        self.hex_reader = Some(Rc::new(move |s: rune::StateAccess<'_>| acc(s.downcast::<S>()).text.clone()));
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Color, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, c, tx| {
            f(s.downcast::<S>(), c, tx);
        }));
        self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let (swatch_sz, trigger_r, swatch_r) = match size {
            ComponentSize::Small => (theme.control_height_xs, theme.border_radius_sm, theme.border_radius_xs),
            ComponentSize::Middle => (theme.control_height_sm, theme.border_radius, theme.border_radius_sm),
            ComponentSize::Large => (theme.control_height, theme.border_radius_lg, theme.border_radius),
        };
        let pad = (theme.padding_xxs - 1.0).max(2.0);
        let trigger_key = format!("{}/trigger", self.key);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let ui_snap = PICKER_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or_default());
        let is_open = self.open.unwrap_or(ui_snap.open) && !self.disabled;
        let cur_color = if self.on_change.is_some() {
            self.value
        } else {
            ui_snap.uncontrolled_color.unwrap_or(self.value)
        };
        let cur_alpha = if self.disabled_alpha && cur_color.a > 0.001 {
            1.0
        } else {
            cur_color.a.clamp(0.0, 1.0)
        };
        let fmt = ui_snap.format;
        let hex_str = to_hex(cur_color);
        let display_str = format_color_text(cur_color, fmt, !self.disabled_alpha);

        let key_emit = self.key.clone();
        let user_change = self.on_change.clone();
        let emit_color: ColorEmit = Rc::new(move |s, c, tx| {
            if let Some(cb) = &user_change {
                cb(s, c, tx);
            } else {
                PICKER_UI.with(|m| {
                    m.borrow_mut().entry(key_emit.clone()).or_default().uncontrolled_color = Some(c);
                });
            }
        });

        let key_cl = self.key.clone();
        let user_close = self.on_close.clone();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            PICKER_UI.with(|m| m.borrow_mut().entry(key_cl.clone()).or_default().open = false);
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let swatch_tile = (swatch_sz * 0.25).clamp(4.0, 8.0);
        let swatch = swatch_box(swatch_sz, swatch_r, swatch_tile, cur_color, theme);

        let mut trigger = row()
            .key(trigger_key.clone()).role("button").label(format!("Color {display_str}"))
            .w_fit().min_w(h).h(h).padding(pad).gap(theme.margin_xs).center_y()
            .radius(trigger_r)
            .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_elevated })
            .border(1.0, if is_open { theme.primary.base } else { theme.color_border })
            .border_layout()
            .focusable(!self.disabled).keyboard_focus_only()
            .child(swatch);

        if self.show_text {
            trigger = trigger.child(
                text(display_str.clone())
                    .font(theme.font_code())
                    .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
                    .pr((theme.margin_xs - pad).max(4.0)),
            );
        }
        if !self.disabled {
            trigger = trigger.hover_border(theme.primary.hover).cursor(Cursor::Pointer);
            if is_open {
                trigger = trigger.box_shadow(theme.focus_ring(theme.primary.base));
            }
            if let Some(t) = self.on_toggle.take() {
                trigger = trigger.on_press(t);
            } else if !controlled_open {
                let k_tog = self.key.clone();
                trigger = trigger.on_press(rune::TxHandler::from_erased(move |_, _| {
                    PICKER_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let e = map.entry(k_tog.clone()).or_default();
                        e.open = !e.open;
                    });
                }));
            }
        } else {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        }

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let popup = self.build_popup(
                theme,
                trigger_key,
                cur_color,
                cur_alpha,
                fmt,
                hex_str,
                display_str,
                emit_color,
                close_handler,
            );
            layer.push_popup(popup);
        }

        trigger
    }

    #[allow(clippy::too_many_arguments)]
    fn build_popup(
        self,
        theme: &AntTheme,
        trigger_key: String,
        cur_color: Color,
        cur_alpha: f32,
        fmt: ColorFormat,
        hex_str: String,
        display_str: String,
        emit_color: ColorEmit,
        close_handler: rune::TxHandler,
    ) -> El {
        let (cur_h, cur_s, cur_v) = resolve_hsv(&self.key, cur_color);
        let pure_hue = hsv_to_rgb(cur_h, 1.0, 1.0);
        let solid_cur = hsv_to_rgb(cur_h, cur_s, cur_v);
        let lift_alpha = if cur_alpha <= 0.001 { 1.0 } else { cur_alpha };

        // 1. 2D Saturation × Value interactive canvas (`234×160`, unclipped ring handle)
        //    1:1 Ant Design CSS: solid pure hue base + horizontal white->transparent + vertical transparent->black.
        let sv_x = (cur_s * PANEL_W - 8.0).clamp(-6.0, PANEL_W - 10.0);
        let sv_y = ((1.0 - cur_v) * PALETTE_H - 8.0).clamp(-6.0, PALETTE_H - 10.0);
        let sv_emit = emit_color.clone();
        let sv_key = self.key.clone();

        let palette_area = el()
            .key(format!("{}/palette", self.key))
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
                el().key(format!("{}/sv-handle", self.key))
                    .pin(Some(sv_x), Some(sv_y), None, None)
                    .w(16.0).h(16.0).radius(8.0)
                    .fill(solid_cur).border(2.0, Color::WHITE)
                    .box_shadow(Shadow { blur: 3.0, color: Color::BLACK.alpha(0.45), ..Shadow::default() })
                    .inert(),
            )
            .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                let w = if d.w > 1.0 { d.w } else { PANEL_W };
                let h = if d.h > 1.0 { d.h } else { PALETTE_H };
                if d.phase == Phase::Down {
                    d.set_data_rect([cur_h, cur_s, cur_v, cur_color.a]);
                    let (ns, nv) = ((d.x / w).clamp(0.0, 1.0), (1.0 - d.y / h).clamp(0.0, 1.0));
                    store_hsv(&sv_key, cur_h, ns, nv);
                    sv_emit(s, color_with_hsva(cur_h, ns, nv, lift_alpha), tx);
                    return;
                }
                let [h0, s0, v0, a0] = d.data_rect();
                if d.cancelled() {
                    store_hsv(&sv_key, h0, s0, v0);
                    sv_emit(s, color_with_hsva(h0, s0, v0, a0), tx);
                    return;
                }
                let (ns, nv) = ((d.x / w).clamp(0.0, 1.0), (1.0 - d.y / h).clamp(0.0, 1.0));
                store_hsv(&sv_key, h0, ns, nv);
                sv_emit(s, color_with_hsva(h0, ns, nv, lift_alpha), tx);
            }));

        // 2. Smooth 13-stop Rainbow Hue Slider (`194×12`, `8px` pill track)
        let hue_stops: [(f32, Color); 13] = core::array::from_fn(|i| {
            let t = i as f32 / 12.0;
            (t, hsv_to_rgb(t * 360.0, 1.0, 1.0))
        });
        let usable = SLIDER_W - THUMB_SZ;
        let hue_thumb_x = ((cur_h / 360.0).clamp(0.0, 1.0) * usable).clamp(0.0, usable);
        let hue_emit = emit_color.clone();
        let hue_key = self.key.clone();
        let hue_slider = el()
            .key(format!("{}/hue", self.key)).role("slider").label(format!("Hue {:.0}", cur_h))
            .w(SLIDER_W).h(THUMB_SZ).center_y().cursor(Cursor::Pointer)
            .child(
                el().w(SLIDER_W).h(8.0).radius(4.0)
                    .linear_gradient(FRAC_PI_2, &hue_stops)
                    .border(1.0, Color::BLACK.alpha(0.06)).inert(),
            )
            .child(slider_thumb(format!("{}/hue-thumb", self.key), hue_thumb_x, pure_hue))
            .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                let u = (if d.w > THUMB_SZ { d.w } else { SLIDER_W }) - THUMB_SZ;
                if d.phase == Phase::Down {
                    d.set_data_rect([cur_h, cur_s, cur_v, cur_color.a]);
                    let (ts, tv, ta) = if cur_color.a <= 0.001 { (1.0, 1.0, 1.0) } else { (cur_s, cur_v, cur_alpha) };
                    let nh = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 359.5).clamp(0.0, 359.5);
                    store_hsv(&hue_key, nh, ts, tv);
                    hue_emit(s, color_with_hsva(nh, ts, tv, ta), tx);
                    return;
                }
                let [h0, s0, v0, a0] = d.data_rect();
                if d.cancelled() {
                    store_hsv(&hue_key, h0, s0, v0);
                    hue_emit(s, color_with_hsva(h0, s0, v0, a0), tx);
                    return;
                }
                let (ds, dv, da) = if a0 <= 0.001 { (1.0, 1.0, 1.0) } else { (s0, v0, a0) };
                let nh = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 359.5).clamp(0.0, 359.5);
                store_hsv(&hue_key, nh, ds, dv);
                hue_emit(s, color_with_hsva(nh, ds, dv, da), tx);
            }));

        // 3. Alpha Slider (`194×12`, checkerboard + alpha gradient) + 28×28 Preview Swatch
        let mut slider_stack = col().w(SLIDER_W).gap(8.0).child(hue_slider);
        if !self.disabled_alpha {
            let a_thumb_x = (cur_alpha * usable).clamp(0.0, usable);
            let a_emit = emit_color.clone();
            let a_slider = el()
                .key(format!("{}/alpha", self.key)).role("slider").label(format!("Opacity {:.0}%", cur_alpha * 100.0))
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
                .child(slider_thumb(format!("{}/alpha-thumb", self.key), a_thumb_x, cur_color))
                .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                    let u = (if d.w > THUMB_SZ { d.w } else { SLIDER_W }) - THUMB_SZ;
                    if d.phase == Phase::Down {
                        d.set_data_rect([cur_h, cur_s, cur_v, cur_alpha]);
                        let na = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 100.0).round() / 100.0;
                        a_emit(s, color_with_hsva(cur_h, cur_s, cur_v, na), tx);
                        return;
                    }
                    let [h0, s0, v0, a0] = d.data_rect();
                    if d.cancelled() {
                        a_emit(s, color_with_hsva(h0, s0, v0, a0), tx);
                        return;
                    }
                    let na = (((d.x - THUMB_SZ * 0.5) / u).clamp(0.0, 1.0) * 100.0).round() / 100.0;
                    a_emit(s, color_with_hsva(h0, s0, v0, na), tx);
                }));
            slider_stack = slider_stack.child(a_slider);
        }

        let preview_box = swatch_box(28.0, theme.border_radius_sm, 7.0, cur_color, theme);
        let slider_row = row().w(PANEL_W).gap(12.0).center_y().child(slider_stack).child(preview_box);

        // 4. Format switcher + editable HEX / copyable readout + Alpha % steppers
        let fmt_key = self.key.clone();
        let fmt_btn = row()
            .key(format!("{}/fmt", self.key)).role("button").label(format!("Color format {}", fmt.label()))
            .h(24.0).px(5.0).gap(3.0).center_y().radius(theme.border_radius_sm)
            .hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
            .on_press(rune::TxHandler::from_erased(move |_, _| {
                PICKER_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let e = map.entry(fmt_key.clone()).or_default();
                    e.format = e.format.next();
                });
            }))
            .child(text(fmt.label()).font(theme.font_sm()).color(theme.color_text))
            .child(AntIcon::new(&crate::icons::DOWN).size(10.0).color(theme.color_text_tertiary).build(theme));

        let mut compact_mono = theme.font_code().lh(18.0);
        compact_mono.size = 12.0;
        let value_box = if fmt == ColorFormat::Hex && let Some(edit) = self.hex_edit {
            let mut acts = self.hex_acts;
            if let Some(reader) = self.hex_reader {
                let hex_emit = emit_color.clone();
                let hex_key = self.key.clone();
                let dis_a = self.disabled_alpha;
                acts.change_handler(rune::TxHandler::from_erased(move |mut s, tx| {
                    let raw = reader(s.reborrow());
                    let trimmed = raw.trim();
                    if let Some(parsed) = parse_hex(trimmed) {
                        let (nh, ns, nv) = rgb_to_hsv(parsed);
                        store_hsv(&hex_key, nh, ns, nv);
                        let has_alpha = trimmed.trim_start_matches('#').len() == 8 && !dis_a;
                        let final_c = if has_alpha { parsed } else { parsed.alpha(lift_alpha) };
                        hex_emit(s, final_c, tx);
                    }
                }));
            }
            let field = rune::text_input(edit, compact_mono)
                .key(format!("{}/hex-input", self.key)).label("HEX color").single_line()
                .grow(1.0).min_w(0.0).h_full().align_y(Align::Center)
                .color(theme.color_text).caret(theme.primary.base, theme.primary.base.alpha(0.22))
                .placeholder(hex_str.clone(), theme.color_text_placeholder);
            row()
                .grow(1.0).min_w(0.0).h(24.0).px(6.0).center_y()
                .radius(theme.border_radius_sm).fill(theme.color_bg_container)
                .border(1.0, theme.color_border).hover_border(theme.primary.hover).border_layout()
                .child(acts.apply(field, false))
        } else {
            let copy_str = display_str.clone();
            row()
                .key(format!("{}/value-readout", self.key)).role("button")
                .label(format!("Copy {copy_str}")).help("点击复制色值")
                .grow(1.0).min_w(0.0).h(24.0).px(6.0).center_y()
                .radius(theme.border_radius_sm).fill(theme.color_bg_container)
                .border(1.0, theme.color_border).hover_border(theme.primary.hover).border_layout()
                .cursor(Cursor::Pointer).keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |_, tx| tx.copy(copy_str.clone())))
                .child(text(display_str).font(compact_mono).color(theme.color_text).truncate())
        };

        let mut input_row = row().w(PANEL_W).gap(6.0).center_y().child(fmt_btn).child(value_box);
        if !self.disabled_alpha {
            let pct = (cur_alpha * 100.0).round() as i32;
            let (em_dec, em_inc) = (emit_color.clone(), emit_color.clone());
            let alpha_ctrl = row()
                .h(24.0).px(3.0).gap(2.0).center_y().radius(theme.border_radius_sm)
                .fill(theme.color_bg_container).border(1.0, theme.color_border).border_layout()
                .child(alpha_step_btn(
                    format!("{}/alpha-dec", self.key), "Decrease opacity", "-", theme,
                    rune::TxHandler::from_erased(move |s, tx| {
                        let na = ((pct - 10).clamp(0, 100) as f32) / 100.0;
                        em_dec(s, color_with_hsva(cur_h, cur_s, cur_v, na), tx);
                    }),
                ))
                .child(text(format!("{pct}%")).font(theme.font_sm()).color(theme.color_text))
                .child(alpha_step_btn(
                    format!("{}/alpha-inc", self.key), "Increase opacity", "+", theme,
                    rune::TxHandler::from_erased(move |s, tx| {
                        let na = ((pct + 10).clamp(0, 100) as f32) / 100.0;
                        em_inc(s, color_with_hsva(cur_h, cur_s, cur_v, na), tx);
                    }),
                ));
            input_row = input_row.child(alpha_ctrl);
        }

        // 5. 16 Recommended preset swatches (2 symmetrical 8-chip rows; stays open on pick)
        let mut preset_list: Vec<(&'static str, Color)> = PresetColor::ALL
            .iter()
            .map(|&(p, name)| (name, p.seed()))
            .collect();
        preset_list.extend([
            ("black", hex(0x000000)),
            ("charcoal", hex(0x434343)),
            ("gray", hex(0x8C8C8C)),
            ("white", hex(0xFFFFFF)),
        ]);

        let mut swatches = row().w(PANEL_W).flex_wrap().gap(8.0);
        for (name, c) in preset_list {
            let is_cur = cur_color.a > 0.01 && to_hex(c) == hex_str;
            let sw_emit = emit_color.clone();
            let sw_key = self.key.clone();
            let mut chip = el()
                .key(format!("{}/sw-{name}", self.key)).role("button").label(name)
                .w(22.0).h(22.0).center().radius(theme.border_radius_sm).fill(c)
                .border(if is_cur { 1.5 } else { 1.0 }, if is_cur { theme.primary.base } else { theme.color_border_secondary })
                .hover_border(theme.color_text_secondary).cursor(Cursor::Pointer).keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |s, tx| {
                    let (nh, ns, nv) = rgb_to_hsv(c);
                    store_hsv(&sw_key, nh, ns, nv);
                    sw_emit(s, c, tx);
                }));
            if is_cur {
                let chk_c = if relative_luminance(c) > 0.55 { theme.color_text } else { theme.color_text_light_solid };
                chip = chip.child(AntIcon::new(&crate::icons::CHECK).size(11.0).color(chk_c).build(theme));
            }
            swatches = swatches.child(chip);
        }

        let mut popup = col()
            .key(format!("{}/popup", self.key)).padding(12.0).gap(10.0)
            .radius(theme.border_radius_lg).fill(theme.color_bg_elevated)
            .transition(Transition::scale(0.96).combined(Transition::opacity()))
            .anchored_fit(trigger_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0);

        if self.allow_clear {
            let clr_emit = emit_color.clone();
            let clear_btn = el()
                .key(format!("{}/clear", self.key)).role("button").label("Clear color").help("清除颜色")
                .w(24.0).h(24.0).radius(theme.border_radius_sm).fill(theme.color_bg_container)
                .border(1.0, theme.color_border).hover_border(theme.primary.hover).cursor(Cursor::Pointer).keyboard_focus_only()
                .child(clear_slash(22.0))
                .on_press(rune::TxHandler::from_erased(move |s, tx| clr_emit(s, Color::TRANSPARENT, tx)));
            popup = popup.child(row().w(PANEL_W).justify_end().child(clear_btn));
        }

        popup = popup
            .child(palette_area)
            .child(slider_row)
            .child(input_row)
            .child(el().w(PANEL_W).h(1.0).fill(theme.color_split))
            .child(text("Recommended").font(theme.font_sm()).color(theme.color_text_secondary))
            .child(swatches)
            .focus_return(trigger_key)
            .on_escape_handler(close_handler);
        if theme.dark {
            popup = popup.border(1.0, theme.color_border_secondary);
        }
        theme.apply_shadow(popup, &theme.box_shadow_secondary)
    }
}
