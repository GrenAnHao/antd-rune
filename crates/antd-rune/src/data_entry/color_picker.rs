//! Ant Design `ColorPicker` (`Data Entry`) with 2D HSV saturation/value canvas,
//! draggable rainbow hue & alpha sliders, editable HEX/RGB/HSB input & controlled `format`,
//! clear button, custom trigger text, and grouped custom or recommended preset swatches.

use std::f32::consts::FRAC_PI_4;
use std::rc::Rc;

use rune::{Color, Cursor, El, Side, TextEdit, Tx, col, el, row, text};
use rune_headless::EditActs;

use crate::context::UiCtx;
use crate::store::WidgetStore;
use crate::theme::AntTheme;
use crate::theme::palette::{hsv_to_rgb, rgb_to_hsv};
use crate::types::{ComponentSize, hex, linear_to_srgb, to_hex};

#[path = "color_picker_panel.rs"]
mod color_picker_panel;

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
pub(crate) struct PickerUiState {
    pub(crate) open: bool,
    pub(crate) uncontrolled_color: Option<Color>,
    pub(crate) hue: f32,
    pub(crate) sat: f32,
    pub(crate) val: f32,
    pub(crate) format: Option<ColorFormat>,
}

impl Default for PickerUiState {
    fn default() -> Self {
        Self {
            open: false,
            uncontrolled_color: None,
            hue: 215.0,
            sat: 0.91,
            val: 1.0,
            format: None,
        }
    }
}

/// Formats `color` as `HEX`, `RGB`, or `HSB` string matching official Ant Design `Color`.
pub fn format_color_text(c: Color, fmt: ColorFormat, include_alpha: bool) -> String {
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

pub(crate) fn color_with_hsva(h: f32, s: f32, v: f32, a: f32) -> Color {
    hsv_to_rgb(h, s, v).alpha(a.clamp(0.0, 1.0))
}

fn colors_close(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() < 0.012 && (a.g - b.g).abs() < 0.012 && (a.b - b.b).abs() < 0.012
}

/// Resolves stable `(h, s, v)` for `color` without losing hue on pure black/white/gray/transparent.
pub(crate) fn resolve_hsv(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    color: Color,
) -> (f32, f32, f32) {
    let (h, s, v) = rgb_to_hsv(color);
    let st = store.update::<PickerUiState>(scope, key, PickerUiState::default, |st| {
        if color.a <= 0.001 || colors_close(hsv_to_rgb(st.hue, st.sat, st.val), color) {
            return;
        }
        if s > 0.01 && v > 0.01 {
            st.hue = h;
        }
        st.sat = s;
        st.val = v;
    });
    (st.hue, st.sat, st.val)
}

pub(crate) fn store_hsv(store: &WidgetStore, scope: &str, key: &str, h: f32, s: f32, v: f32) {
    let _ = store.update::<PickerUiState>(scope, key, PickerUiState::default, |st| {
        st.hue = ((h % 360.0) + 360.0) % 360.0;
        st.sat = s.clamp(0.0, 1.0);
        st.val = v.clamp(0.0, 1.0);
    });
}

pub(crate) fn checkerboard(w: f32, h: f32, radius: f32, tile: f32, dark: bool) -> El {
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

pub(crate) fn clear_slash(size: f32) -> El {
    el().w(size).h(size).center().clip_soft(0.0).inert().child(
        el().w(size * 1.45).h(2.0).fill(hex(0xF5222D)).rotate(-FRAC_PI_4),
    )
}

pub(crate) fn swatch_box(size: f32, radius: f32, tile: f32, color: Color, theme: &AntTheme) -> El {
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

pub(crate) type ColorEmit = Rc<dyn Fn(rune::StateAccess<'_>, Color, &mut Tx)>;
pub(crate) type FormatEmit = Rc<dyn Fn(rune::StateAccess<'_>, ColorFormat, &mut Tx)>;

/// Interactive Ant Design `ColorPicker` with 2D SV canvas, Hue & Alpha sliders, editable HEX /
/// format switcher, clear support, and custom or recommended presets.
pub struct ColorPicker<'a> {
    pub(crate) key: String,
    value: Color,
    open: Option<bool>,
    show_text: bool,
    custom_text: Option<String>,
    format: Option<ColorFormat>,
    default_format: ColorFormat,
    pub(crate) disabled_format: bool,
    pub(crate) disabled_alpha: bool,
    pub(crate) allow_clear: bool,
    size: Option<ComponentSize>,
    disabled: bool,
    pub(crate) placement: Side,
    pub(crate) presets: Option<Vec<(String, Vec<Color>)>>,
    pub(crate) hex_edit: Option<&'a TextEdit>,
    pub(crate) hex_acts: EditActs,
    pub(crate) hex_reader: Option<Rc<dyn Fn(rune::StateAccess<'_>) -> String>>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<ColorEmit>,
    pub(crate) on_format_change: Option<FormatEmit>,
    pub(crate) on_clear: Option<rune::TxHandler>,
}

impl<'a> ColorPicker<'a> {
    pub fn new(key: impl Into<String>, value: Color) -> Self {
        Self {
            key: key.into(),
            value,
            open: None,
            show_text: false,
            custom_text: None,
            format: None,
            default_format: ColorFormat::Hex,
            disabled_format: false,
            disabled_alpha: false,
            allow_clear: false,
            size: None,
            disabled: false,
            placement: Side::Bottom,
            presets: None,
            hex_edit: None,
            hex_acts: EditActs::new(),
            hex_reader: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_format_change: None,
            on_clear: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn show_text(mut self, show: bool) -> Self { self.show_text = show; self }
    /// Displays custom trigger text alongside the swatch (Ant Design `showText` render fn parity).
    pub fn custom_text(mut self, txt: impl Into<String>) -> Self {
        self.show_text = true;
        self.custom_text = Some(txt.into());
        self
    }
    pub fn format(mut self, fmt: ColorFormat) -> Self { self.format = Some(fmt); self }
    pub fn default_format(mut self, fmt: ColorFormat) -> Self { self.default_format = fmt; self }
    pub fn disabled_format(mut self, disabled: bool) -> Self { self.disabled_format = disabled; self }
    pub fn disabled_alpha(mut self, disabled: bool) -> Self { self.disabled_alpha = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn placement(mut self, side: Side) -> Self { self.placement = side; self }
    /// Custom grouped preset palettes `(group_label, colors)` (official `presets` prop).
    pub fn presets(mut self, groups: Vec<(String, Vec<Color>)>) -> Self {
        self.presets = Some(groups);
        self
    }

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

    pub fn on_format_change<S: 'static>(mut self, f: impl Fn(&mut S, ColorFormat, &mut Tx) + 'static) -> Self {
        self.on_format_change = Some(Rc::new(move |s: rune::StateAccess<'_>, fmt, tx| {
            f(s.downcast::<S>(), fmt, tx);
        }));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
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
        let ui_snap = store.get::<PickerUiState>(scope, &self.key).unwrap_or_default();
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
        let fmt = self.format.unwrap_or_else(|| ui_snap.format.unwrap_or(self.default_format));
        let hex_str = to_hex(cur_color);
        let display_str = format_color_text(cur_color, fmt, !self.disabled_alpha);
        let trigger_text = self.custom_text.clone().unwrap_or_else(|| display_str.clone());

        let key_emit = self.key.clone();
        let st_emit = store.clone();
        let sc_emit = scope.to_owned();
        let user_change = self.on_change.clone();
        let emit_color: ColorEmit = Rc::new(move |s, c, tx| {
            if let Some(cb) = &user_change {
                cb(s, c, tx);
            } else {
                let _ = st_emit.update::<PickerUiState>(
                    &sc_emit,
                    &key_emit,
                    PickerUiState::default,
                    |st| st.uncontrolled_color = Some(c),
                );
            }
        });

        let key_cl = self.key.clone();
        let st_cl = store.clone();
        let sc_cl = scope.to_owned();
        let user_close = self.on_close.clone();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            let _ = st_cl.update::<PickerUiState>(&sc_cl, &key_cl, PickerUiState::default, |st| {
                st.open = false;
            });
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
                text(trigger_text)
                    .font(if self.custom_text.is_some() { theme.font_base() } else { theme.font_code() })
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
                let st_tog = store.clone();
                let sc_tog = scope.to_owned();
                trigger = trigger.on_press(rune::TxHandler::from_erased(move |_, _| {
                    let _ = st_tog.update::<PickerUiState>(
                        &sc_tog,
                        &k_tog,
                        PickerUiState::default,
                        |e| e.open = !e.open,
                    );
                }));
            }
        } else {
            trigger = trigger.disabled(true).cursor(Cursor::NotAllowed);
        }

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(
                format!("{}/scrim", self.key),
                close_handler.clone(),
            ));
            let popup = color_picker_panel::build_popup(
                self,
                cx,
                trigger_key,
                cur_color,
                cur_alpha,
                fmt,
                hex_str,
                display_str,
                emit_color,
                close_handler,
            );
            cx.push_popup(popup);
        }

        trigger
    }
}
