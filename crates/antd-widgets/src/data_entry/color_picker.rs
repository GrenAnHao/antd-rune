//! Ant Design `ColorPicker` (`Data Entry`) with 2D HSV saturation/value canvas,
//! draggable rainbow hue & alpha sliders, multi-stop linear gradient editor (`Single`/`Gradient`/`Both`),
//! editable HEX/RGB/HSB input & controlled `format`, `on_change_complete`, `panel_render`,
//! `click`/`hover`/custom triggers, `pure_panel`, grouped/gradient presets, and `ColorPickerPart`.

#[path = "color_picker_gradient.rs"]
mod color_picker_gradient;
#[path = "color_picker_panel.rs"]
mod color_picker_panel;

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::rc::Rc;

use rune::{Color, Cursor, El, Side, TextEdit, Tx, col, el, row, text};
use rune_headless::EditActs;

pub use color_picker_gradient::format_gradient_css;
use color_picker_gradient::gradient_linear_stops;
use crate::context::UiCtx;
use crate::primitives::{PartModifiers, PopupTriggerController, PopupTriggerMode};
use crate::store::WidgetStore;
use crate::theme::AntTheme;
use crate::theme::palette::{hsv_to_rgb, rgb_to_hsv};
use crate::types::{ComponentSize, Placement, hex, linear_to_srgb, to_hex};

/// Stabilized semantic sub-parts for `ColorPicker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerPart {
    Root,
    Trigger,
    Swatch,
    Popup,
    Palette,
    Sliders,
    Input,
    Presets,
}

/// Active color picker mode (`Single`, `Gradient`, or dual switcher `Both`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorPickerMode {
    #[default]
    Single,
    Gradient,
    Both,
}

/// Trigger interaction mode for opening the `ColorPicker` popup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorPickerTrigger {
    #[default]
    Click,
    Hover,
}

/// One stop `(color, percent 0.0..=100.0)` inside a linear gradient `ColorPicker`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    pub color: Color,
    pub percent: f32,
}

impl GradientStop {
    pub const fn new(color: Color, percent: f32) -> Self {
        Self { color, percent }
    }
}

/// Preset entry supporting either solid swatch colors or multi-stop gradient swatches.
#[derive(Clone, Debug, PartialEq)]
pub enum ColorPresetItem {
    Solid(Color),
    Gradient(Vec<GradientStop>),
}

/// Labeled preset group supporting solid and/or gradient swatches (`presets-line-gradient`).
#[derive(Clone, Debug, PartialEq)]
pub struct ColorPresetGroup {
    pub label: String,
    pub items: Vec<ColorPresetItem>,
}

impl ColorPresetGroup {
    pub fn new(label: impl Into<String>, items: Vec<ColorPresetItem>) -> Self {
        Self { label: label.into(), items }
    }
}

/// Pre-built sub-panels exposed to [`ColorPicker::panel_render`] (`components: { Picker, Presets }`).
pub struct ColorPanelComponents {
    pub picker: El,
    pub presets: El,
}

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

#[derive(Clone, Debug)]
pub(crate) struct PickerUiState {
    pub(crate) open: bool,
    pub(crate) uncontrolled_color: Option<Color>,
    pub(crate) uncontrolled_gradient: Option<Vec<GradientStop>>,
    pub(crate) active_mode: Option<ColorPickerMode>,
    pub(crate) active_stop: usize,
    pub(crate) drag_snapshot: Option<(Vec<GradientStop>, usize, Color)>,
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
            uncontrolled_gradient: None,
            active_mode: None,
            active_stop: 0,
            drag_snapshot: None,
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

pub(crate) fn resolve_hsv(store: &WidgetStore, scope: &str, key: &str, color: Color) -> (f32, f32, f32) {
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

pub(crate) fn gradient_swatch_box(
    size: f32,
    radius: f32,
    tile: f32,
    stops: &[GradientStop],
    theme: &AntTheme,
) -> El {
    let inner = (size - 2.0).max(4.0);
    let lin = gradient_linear_stops(stops);
    el().w(size).h(size).radius(radius).clip_rounded(radius)
        .border(1.0, theme.color_border_secondary).border_layout()
        .child(checkerboard(inner, inner, radius, tile, theme.dark))
        .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius).linear_gradient(FRAC_PI_2, &lin).inert())
}

pub(crate) type ColorEmit = Rc<dyn Fn(rune::StateAccess<'_>, Color, &mut Tx)>;
pub(crate) type GradientEmit = Rc<dyn Fn(rune::StateAccess<'_>, Vec<GradientStop>, &mut Tx)>;
pub(crate) type FormatEmit = Rc<dyn Fn(rune::StateAccess<'_>, ColorFormat, &mut Tx)>;
pub(crate) type PanelRenderFn = Rc<dyn Fn(El, ColorPanelComponents, &UiCtx) -> El>;
pub(crate) type TriggerRenderFn = Rc<dyn Fn(Color, String, &UiCtx) -> El>;

/// Interactive Ant Design `ColorPicker` with 2D SV canvas, Hue & Alpha sliders, multi-stop linear
/// gradient editor, HEX/RGB/HSB format switcher, `panel_render`, `click`/`hover`/custom trigger,
/// `pure_panel`, `on_change_complete`, and `ColorPickerPart`.
pub struct ColorPicker<'a> {
    pub(crate) key: String,
    value: Color,
    gradient: Option<Vec<GradientStop>>,
    mode: ColorPickerMode,
    open: Option<bool>,
    trigger_mode: ColorPickerTrigger,
    custom_trigger: Option<El>,
    trigger_render: Option<TriggerRenderFn>,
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
    pub(crate) popup_width: Option<f32>,
    pure_panel: bool,
    pub(crate) presets: Option<Vec<ColorPresetGroup>>,
    pub(crate) panel_render: Option<PanelRenderFn>,
    pub(crate) hex_edit: Option<&'a TextEdit>,
    pub(crate) hex_acts: EditActs,
    pub(crate) hex_reader: Option<Rc<dyn Fn(rune::StateAccess<'_>) -> String>>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<ColorEmit>,
    on_change_complete: Option<ColorEmit>,
    on_gradient_change: Option<GradientEmit>,
    on_gradient_change_complete: Option<GradientEmit>,
    pub(crate) on_mode_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, ColorPickerMode, &mut Tx)>>,
    pub(crate) on_format_change: Option<FormatEmit>,
    pub(crate) on_clear: Option<rune::TxHandler>,
    pub(crate) parts: PartModifiers<ColorPickerPart>,
}

impl<'a> ColorPicker<'a> {
    pub fn new(key: impl Into<String>, value: Color) -> Self {
        Self {
            key: key.into(),
            value,
            gradient: None,
            mode: ColorPickerMode::Single,
            open: None,
            trigger_mode: ColorPickerTrigger::Click,
            custom_trigger: None,
            trigger_render: None,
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
            popup_width: None,
            pure_panel: false,
            presets: None,
            panel_render: None,
            hex_edit: None,
            hex_acts: EditActs::new(),
            hex_reader: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_change_complete: None,
            on_gradient_change: None,
            on_gradient_change_complete: None,
            on_mode_change: None,
            on_format_change: None,
            on_clear: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a gradient-mode `ColorPicker` with initial multi-stop stops (`line-gradient`).
    pub fn new_gradient(key: impl Into<String>, stops: Vec<GradientStop>) -> Self {
        let first = stops.first().map_or(hex(0x1677FF), |s| s.color);
        Self::new(key, first).gradient(stops).mode(ColorPickerMode::Gradient)
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn mode(mut self, mode: ColorPickerMode) -> Self { self.mode = mode; self }
    pub fn gradient(mut self, stops: Vec<GradientStop>) -> Self { self.gradient = Some(stops); self }
    pub fn trigger(mut self, trigger: ColorPickerTrigger) -> Self { self.trigger_mode = trigger; self }
    pub fn trigger_el(mut self, el_node: El) -> Self { self.custom_trigger = Some(el_node); self }
    pub fn trigger_render(mut self, f: impl Fn(Color, String, &UiCtx) -> El + 'static) -> Self {
        self.trigger_render = Some(Rc::new(f));
        self
    }
    pub fn show_text(mut self, show: bool) -> Self { self.show_text = show; self }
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
    pub fn popup_width(mut self, width: f32) -> Self { self.popup_width = Some(width); self }
    pub fn pure_panel(mut self, pure: bool) -> Self { self.pure_panel = pure; self }
    pub fn presets(mut self, groups: Vec<(String, Vec<Color>)>) -> Self {
        self.presets = Some(
            groups
                .into_iter()
                .map(|(l, cols)| ColorPresetGroup::new(l, cols.into_iter().map(ColorPresetItem::Solid).collect()))
                .collect(),
        );
        self
    }
    pub fn preset_groups(mut self, groups: Vec<ColorPresetGroup>) -> Self { self.presets = Some(groups); self }
    pub fn panel_render(mut self, f: impl Fn(El, ColorPanelComponents, &UiCtx) -> El + 'static) -> Self {
        self.panel_render = Some(Rc::new(f));
        self
    }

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
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Color, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, c, tx| f(s.downcast::<S>(), c, tx))); self
    }
    pub fn on_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, Color, &mut Tx) + 'static) -> Self {
        self.on_change_complete = Some(Rc::new(move |s: rune::StateAccess<'_>, c, tx| f(s.downcast::<S>(), c, tx))); self
    }
    pub fn on_gradient_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<GradientStop>, &mut Tx) + 'static) -> Self {
        self.on_gradient_change = Some(Rc::new(move |s: rune::StateAccess<'_>, g, tx| f(s.downcast::<S>(), g, tx))); self
    }
    pub fn on_gradient_change_complete<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<GradientStop>, &mut Tx) + 'static,
    ) -> Self {
        self.on_gradient_change_complete =
            Some(Rc::new(move |s: rune::StateAccess<'_>, g, tx| f(s.downcast::<S>(), g, tx)));
        self
    }
    pub fn on_mode_change<S: 'static>(mut self, f: impl Fn(&mut S, ColorPickerMode, &mut Tx) + 'static) -> Self {
        self.on_mode_change = Some(Rc::new(move |s: rune::StateAccess<'_>, m, tx| f(s.downcast::<S>(), m, tx))); self
    }
    pub fn on_format_change<S: 'static>(mut self, f: impl Fn(&mut S, ColorFormat, &mut Tx) + 'static) -> Self {
        self.on_format_change = Some(Rc::new(move |s: rune::StateAccess<'_>, fmt, tx| f(s.downcast::<S>(), fmt, tx))); self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f)); self
    }
    pub fn parts(mut self, parts: PartModifiers<ColorPickerPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: ColorPickerPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    /// Builds just the inline `ColorPicker` panel (`PureRenderColorPicker` / `pure-panel.tsx` parity).
    pub fn build_panel(self, cx: &UiCtx) -> El {
        self.pure_panel(true).build(cx)
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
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
        let ui_entry = store.get::<PickerUiState>(scope, &self.key);
        let has_ui_entry = ui_entry.is_some();
        let ui_snap = ui_entry.unwrap_or_default();

        let default_stops = vec![
            GradientStop::new(self.value, 0.0),
            GradientStop::new(hex(0x87D068), 100.0),
        ];
        let controlled_grad = self.on_gradient_change.is_some();
        let cur_stops = if controlled_grad {
            self.gradient.clone().unwrap_or(default_stops)
        } else {
            ui_snap.uncontrolled_gradient.clone().or_else(|| self.gradient.clone()).unwrap_or(default_stops)
        };
        let eff_mode = match self.mode {
            ColorPickerMode::Single => ColorPickerMode::Single,
            ColorPickerMode::Gradient => ColorPickerMode::Gradient,
            ColorPickerMode::Both => ui_snap.active_mode.unwrap_or_else(|| {
                if self.gradient.is_some() { ColorPickerMode::Gradient } else { ColorPickerMode::Single }
            }),
        };
        let is_gradient = eff_mode == ColorPickerMode::Gradient;
        let active_stop = ui_snap.active_stop.min(cur_stops.len().saturating_sub(1));

        let controlled_color = self.on_change.is_some();
        let cur_color = if is_gradient {
            cur_stops.get(active_stop).map_or(self.value, |s| s.color)
        } else if controlled_color {
            self.value
        } else {
            ui_snap.uncontrolled_color.unwrap_or(self.value)
        };
        let cur_alpha = if self.disabled_alpha && cur_color.a > 0.001 { 1.0 } else { cur_color.a.clamp(0.0, 1.0) };
        let fmt = self.format.unwrap_or_else(|| ui_snap.format.unwrap_or(self.default_format));
        let hex_str = to_hex(cur_color);
        let single_display = format_color_text(cur_color, fmt, !self.disabled_alpha);
        let display_str = if is_gradient { format_gradient_css(&cur_stops) } else { single_display.clone() };
        let trigger_text = self.custom_text.clone().unwrap_or_else(|| display_str.clone());

        let (key_emit, st_emit, sc_emit) = (self.key.clone(), store.clone(), scope.to_owned());
        let (u_chg, u_done) = (self.on_change.clone(), self.on_change_complete.clone());
        let emit_color: ColorEmit = Rc::new(move |s, c, tx| {
            if let Some(cb) = &u_chg {
                cb(s, c, tx);
            } else {
                let _ = st_emit.update::<PickerUiState>(&sc_emit, &key_emit, PickerUiState::default, |st| {
                    st.uncontrolled_color = Some(c);
                });
            }
        });
        let (key_d, st_d, sc_d) = (self.key.clone(), store.clone(), scope.to_owned());
        let emit_color_done: ColorEmit = Rc::new(move |s, c, tx| {
            if let Some(cb) = &u_done {
                cb(s, c, tx);
            } else {
                let _ = st_d.update::<PickerUiState>(&sc_d, &key_d, PickerUiState::default, |st| {
                    st.uncontrolled_color = Some(c);
                });
            }
        });

        let (key_g, st_g, sc_g) = (self.key.clone(), store.clone(), scope.to_owned());
        let (ug_chg, ug_done) = (self.on_gradient_change.clone(), self.on_gradient_change_complete.clone());
        let emit_grad: GradientEmit = Rc::new(move |s, g, tx| {
            if let Some(cb) = &ug_chg {
                cb(s, g, tx);
            } else {
                let _ = st_g.update::<PickerUiState>(&sc_g, &key_g, PickerUiState::default, |st| {
                    st.uncontrolled_gradient = Some(g);
                });
            }
        });
        let (key_gd, st_gd, sc_gd) = (self.key.clone(), store.clone(), scope.to_owned());
        let emit_grad_done: GradientEmit = Rc::new(move |s, g, tx| {
            if let Some(cb) = &ug_done {
                cb(s, g, tx);
            } else {
                let _ = st_gd.update::<PickerUiState>(&sc_gd, &key_gd, PickerUiState::default, |st| {
                    st.uncontrolled_gradient = Some(g);
                });
            }
        });

        let parts_after = self.parts.clone();
        if self.pure_panel {
            let panel = color_picker_panel::build_panel_content(
                color_picker_panel::ColorPanelBuildCfg {
                    picker: self,
                    cx,
                    trigger_key,
                    cur_color,
                    cur_alpha,
                    fmt,
                    hex_str,
                    display_str: single_display,
                    eff_mode,
                    cur_stops,
                    active_stop,
                    emit_color,
                    emit_color_done,
                    emit_grad,
                    emit_grad_done,
                    close_handler: None,
                    pure_panel: true,
                    anchored: false,
                    enter_tween: None,
                },
            );
            return parts_after.apply_root(panel, theme);
        }

        let hover_ctrl = (self.trigger_mode == ColorPickerTrigger::Hover).then(|| {
            PopupTriggerController::new(format!("{}/hover-ctrl", self.key))
                .mode(PopupTriggerMode::Hover)
                .mouse_enter_delay(0.08)
                .mouse_leave_delay(0.12)
                .disabled(self.disabled)
        });
        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let is_open = if let Some(ref ctrl) = hover_ctrl {
            self.open.unwrap_or_else(|| ctrl.is_open(cx, self.open)) && !self.disabled
        } else {
            self.open.unwrap_or(ui_snap.open) && !self.disabled
        };
        let side_for_bridge = self.placement;

        let (key_cl, st_cl, sc_cl, user_close) = (self.key.clone(), store.clone(), scope.to_owned(), self.on_close.clone());
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            let _ = st_cl.update::<PickerUiState>(&sc_cl, &key_cl, PickerUiState::default, |st| st.open = false);
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });
        let close_handler = if let Some(ref ctrl) = hover_ctrl {
            ctrl.close_handler(cx, controlled_open, Some(close_handler))
        } else {
            close_handler
        };

        let swatch_tile = (swatch_sz * 0.25).clamp(4.0, 8.0);
        let raw_swatch = if is_gradient {
            gradient_swatch_box(swatch_sz, swatch_r, swatch_tile, &cur_stops, theme)
        } else {
            swatch_box(swatch_sz, swatch_r, swatch_tile, cur_color, theme)
        };
        let swatch = self.parts.apply_part(ColorPickerPart::Swatch, raw_swatch, theme);

        let has_custom_trig = self.trigger_render.is_some() || self.custom_trigger.is_some();
        let mut trigger = if let Some(f) = self.trigger_render.take() {
            el().key(trigger_key.clone()).w_fit().child(f(cur_color, display_str.clone(), cx))
        } else if let Some(custom_el) = self.custom_trigger.take() {
            el().key(trigger_key.clone()).w_fit().child(custom_el)
        } else {
            let mut t = row()
                .key(trigger_key.clone()).role("button").label(format!("Color {display_str}"))
                .w_fit().min_w(h).h(h).padding(pad).gap(theme.margin_xs).center_y()
                .radius(trigger_r)
                .fill(if self.disabled { theme.color_bg_container_disabled } else { theme.color_bg_elevated })
                .border(1.0, if is_open { theme.primary.base } else { theme.color_border })
                .border_layout()
                .focusable(!self.disabled).keyboard_focus_only()
                .child(swatch);
            if self.show_text {
                t = t.child(
                    text(trigger_text)
                        .font(if self.custom_text.is_some() { theme.font_base() } else { theme.font_code() })
                        .color(if self.disabled { theme.color_text_disabled } else { theme.color_text })
                        .pr((theme.margin_xs - pad).max(4.0)),
                );
            }
            if !self.disabled {
                t = t.hover_border(theme.primary.hover).cursor(Cursor::Pointer);
                if is_open { t = t.box_shadow(theme.focus_ring(theme.primary.base)); }
            } else {
                t = t.disabled(true).cursor(Cursor::NotAllowed);
            }
            t
        };

        if !self.disabled {
            if let Some(ref ctrl) = hover_ctrl {
                trigger = ctrl.attach_trigger(cx, trigger, is_open, controlled_open);
            } else if has_custom_trig {
                // Custom triggers (e.g. `Button`) often register their own `on_press`; observe pointer
                // clicks inside trigger bounds passively while closed (closing when open uses scrim_handler).
                let user_tog = self.on_toggle.take();
                let (k_tog, st_tog, sc_tog) = (self.key.clone(), store.clone(), scope.to_owned());
                trigger = trigger.on_any_press_handler(rune::AnyPressHandler::from_erased(move |mut s, btn, ev, tx| {
                    if btn != rune::PointerButton::Primary || is_open {
                        tx.live_only();
                        return;
                    }
                    let inside = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
                    if !inside {
                        tx.live_only();
                        return;
                    }
                    if let Some(t) = &user_tog {
                        t.call(s.reborrow(), tx);
                    } else if !controlled_open {
                        let _ = st_tog.update::<PickerUiState>(&sc_tog, &k_tog, PickerUiState::default, |e| e.open = true);
                    }
                }));
            } else if let Some(t) = self.on_toggle.take() {
                trigger = trigger.on_press(t);
            } else if !controlled_open {
                let (k_tog, st_tog, sc_tog) = (self.key.clone(), store.clone(), scope.to_owned());
                trigger = trigger.on_press(rune::TxHandler::from_erased(move |_, _| {
                    let _ = st_tog.update::<PickerUiState>(&sc_tog, &k_tog, PickerUiState::default, |e| e.open = !e.open);
                }));
            }
        }
        let enter_tween = if is_open || has_ui_entry {
            crate::motion::sync_picker_open_motion(cx, &self.key, is_open)
        } else {
            None
        };

        let built_trigger = parts_after.apply_part(ColorPickerPart::Trigger, trigger, theme);
        let root_trigger = parts_after.apply_root(built_trigger, theme);

        if is_open {
            if hover_ctrl.is_none() {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            }
            let key_for_bridge = self.key.clone();
            let mut popup = color_picker_panel::build_panel_content(
                color_picker_panel::ColorPanelBuildCfg {
                    picker: self,
                    cx,
                    trigger_key: trigger_key.clone(),
                    cur_color,
                    cur_alpha,
                    fmt,
                    hex_str,
                    display_str: single_display,
                    eff_mode,
                    cur_stops,
                    active_stop,
                    emit_color,
                    emit_color_done,
                    emit_grad,
                    emit_grad_done,
                    close_handler: Some(close_handler.clone()),
                    pure_panel: false,
                    anchored: hover_ctrl.is_none(),
                    enter_tween,
                },
            );
            if let Some(ref ctrl) = hover_ctrl {
                let placement = match side_for_bridge {
                    Side::Top => Placement::TopLeft,
                    Side::Right => Placement::RightTop,
                    Side::Left => Placement::LeftTop,
                    Side::Bottom => Placement::BottomLeft,
                };
                let (side, align) = placement.to_side_align();
                popup = ctrl
                    .wrap_popup_hover_bridge(
                        cx,
                        format!("{key_for_bridge}/hover-shell"),
                        trigger_key.clone(),
                        side,
                        align,
                        4.0,
                        controlled_open,
                        popup,
                    )
                    .focus_return(trigger_key)
                    .on_escape_handler(close_handler);
            }
            cx.push_popup(popup);
        }
        root_trigger
    }
}
