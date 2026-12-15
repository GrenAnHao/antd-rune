//! Ant Design `InputNumber` numeric stepper & spinner control (`Data Entry`) with uncontrolled fallback,
//! `mode` (`Input` | `Spinner`), `change_on_wheel` (focused-only), `keyboard` toggle, `formatter`/`parser`,
//! `prefix`/`suffix`/`addon`, `allow_clear` (non-nullable reset & `new_opt` nullable), `on_step`,
//! out-of-range error highlighting, `InputNumberPart`, and zero sticky focus on steppers.

use std::rc::Rc;

use rune::{
    Color, Cursor, El, Key, KeyEvent, KeyHandler, Tx, WheelEvent, WheelHandler, col, el, row,
    text,
};

use crate::context::UiCtx;
use crate::data_entry::input::{
    AffixContent, field_affix_color, field_colors, field_focus_halo, field_hover_border,
    field_pad_x, field_radius, field_text_color,
};
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

/// Stabilized semantic sub-parts for `InputNumber`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputNumberPart {
    Root,
    Input,
    Prefix,
    Suffix,
    Actions,
    ClearButton,
}

/// Visual/interaction layout mode for `InputNumber` (`Input` vertical side arrows vs `Spinner` `+/-`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputNumberMode {
    #[default]
    Input,
    Spinner,
}

/// Step direction reported to [`InputNumber::on_step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputNumberStepDirection {
    Up,
    Down,
}

/// Metadata passed to [`InputNumber::on_step`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputNumberStepInfo {
    pub offset: f64,
    pub direction: InputNumberStepDirection,
}

#[derive(Clone, Copy, Default)]
struct InputNumberUiState {
    val: Option<Option<f64>>,
    focused: bool,
}

/// Applies a single keyboard edit (`Key`) to `val` and returns `Some(new_val)` when handled.
pub(crate) fn apply_input_number_key(
    val: f64,
    min_v: f64,
    max_v: f64,
    step: f64,
    precision: usize,
    keyboard_arrows: bool,
    ev: &KeyEvent,
) -> Option<f64> {
    let scale = 10_f64.powi(precision as i32);
    match &ev.key {
        Key::Up if keyboard_arrows => Some((val + step).clamp(min_v, max_v)),
        Key::Down if keyboard_arrows => Some((val - step).clamp(min_v, max_v)),
        Key::Backspace | Key::Delete => {
            let cur_units = (val * scale).round() as i64;
            let next_units = cur_units / 10;
            let next = ((next_units as f64) / scale).clamp(min_v, max_v);
            Some(if next == 0.0 { 0.0 } else { next })
        }
        Key::Text(txt) if !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.alt => {
            let mut cur = val;
            let mut handled = false;
            for ch in txt.chars() {
                match ch {
                    '0'..='9' => {
                        let d = (ch as u8 - b'0') as i64;
                        let cur_units = (cur * scale).round() as i64;
                        let neg = cur_units < 0 || (cur == 0.0 && cur.is_sign_negative());
                        let next_units = cur_units.saturating_mul(10).saturating_add(if neg { -d } else { d });
                        cur = (next_units as f64) / scale;
                        handled = true;
                    }
                    '-' if min_v < 0.0 => {
                        cur = if cur == 0.0 {
                            if cur.is_sign_negative() { 0.0 } else { -0.0 }
                        } else {
                            -cur
                        };
                        handled = true;
                    }
                    _ => {}
                }
            }
            if !handled {
                return None;
            }
            if cur == 0.0 && cur.is_sign_negative() && min_v < 0.0 && max_v >= 0.0 {
                Some(-0.0)
            } else {
                Some(cur.clamp(min_v, max_v))
            }
        }
        _ => None,
    }
}

type NumEmit = Rc<dyn Fn(rune::StateAccess<'_>, f64, &mut Tx)>;
type OptNumEmit = Rc<dyn Fn(rune::StateAccess<'_>, Option<f64>, &mut Tx)>;
type StepCb = Rc<dyn Fn(rune::StateAccess<'_>, f64, InputNumberStepInfo, &mut Tx)>;

/// Numeric stepper input (`InputNumber`) with `Input`/`Spinner` mode, `change_on_wheel`,
/// `min`/`max`/`step`/`precision`, `keyboard`, `formatter`/`parser`, `prefix`/`suffix`/`addon`,
/// `allow_clear`, `on_step`, out-of-range error highlighting, and `InputNumberPart`.
pub struct InputNumber {
    key: String,
    value: Option<f64>,
    nullable: bool,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    mode: InputNumberMode,
    keyboard: bool,
    change_on_wheel: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    width: Option<f32>,
    block: bool,
    placeholder: Option<String>,
    prefix: Option<AffixContent>,
    suffix: Option<String>,
    addon_before: Option<String>,
    addon_after: Option<String>,
    label: Option<String>,
    up_icon: Option<IconSource>,
    down_icon: Option<IconSource>,
    disabled: bool,
    read_only: bool,
    controls: bool,
    allow_clear: bool,
    status: Option<ValidateStatus>,
    formatter: Option<Rc<dyn Fn(f64) -> String>>,
    parser: Option<Rc<dyn Fn(&str) -> Option<f64>>>,
    on_change: Option<NumEmit>,
    on_change_opt: Option<OptNumEmit>,
    on_step: Option<StepCb>,
    on_clear: Option<rune::TxHandler>,
    parts: PartModifiers<InputNumberPart>,
}

impl InputNumber {
    pub fn new(key: impl Into<String>, value: f64) -> Self {
        Self::new_inner(key, Some(value), false)
    }

    /// Creates a nullable `InputNumber` (`Option<f64>`) whose `allow_clear` resets to `None`.
    pub fn new_opt(key: impl Into<String>, value: Option<f64>) -> Self {
        Self::new_inner(key, value, true)
    }

    fn new_inner(key: impl Into<String>, value: Option<f64>, nullable: bool) -> Self {
        Self {
            key: key.into(),
            value,
            nullable,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            precision: 0,
            mode: InputNumberMode::Input,
            keyboard: true,
            change_on_wheel: true,
            size: None,
            variant: Variant::Outlined,
            width: None,
            block: false,
            placeholder: None,
            prefix: None,
            suffix: None,
            addon_before: None,
            addon_after: None,
            label: None,
            up_icon: None,
            down_icon: None,
            disabled: false,
            read_only: false,
            controls: true,
            allow_clear: false,
            status: None,
            formatter: None,
            parser: None,
            on_change: None,
            on_change_opt: None,
            on_step: None,
            on_clear: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn min(mut self, min: f64) -> Self { self.min = min; self }
    pub fn max(mut self, max: f64) -> Self { self.max = max; self }
    pub fn step(mut self, step: f64) -> Self { self.step = step; self }
    pub fn precision(mut self, precision: usize) -> Self { self.precision = precision.min(8); self }
    pub fn mode(mut self, mode: InputNumberMode) -> Self { self.mode = mode; self }
    pub fn keyboard(mut self, enabled: bool) -> Self { self.keyboard = enabled; self }
    pub fn change_on_wheel(mut self, enabled: bool) -> Self { self.change_on_wheel = enabled; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn prefix(mut self, p: impl Into<String>) -> Self { self.prefix = Some(AffixContent::El(text(p.into()))); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(AffixContent::Icon(icon.into())); self }
    pub fn suffix(mut self, s: impl Into<String>) -> Self { self.suffix = Some(s.into()); self }
    pub fn addon_before(mut self, s: impl Into<String>) -> Self { self.addon_before = Some(s.into()); self }
    pub fn addon_after(mut self, s: impl Into<String>) -> Self { self.addon_after = Some(s.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn up_icon(mut self, icon: impl Into<IconSource>) -> Self { self.up_icon = Some(icon.into()); self }
    pub fn down_icon(mut self, icon: impl Into<IconSource>) -> Self { self.down_icon = Some(icon.into()); self }
    pub fn controls_icons(mut self, up: impl Into<IconSource>, down: impl Into<IconSource>) -> Self {
        self.up_icon = Some(up.into());
        self.down_icon = Some(down.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, ro: bool) -> Self { self.read_only = ro; self }
    pub fn controls(mut self, show: bool) -> Self { self.controls = show; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn formatter(mut self, f: impl Fn(f64) -> String + 'static) -> Self { self.formatter = Some(Rc::new(f)); self }
    pub fn parser(mut self, f: impl Fn(&str) -> Option<f64> + 'static) -> Self { self.parser = Some(Rc::new(f)); self }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f64, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_change_opt<S: 'static>(mut self, f: impl Fn(&mut S, Option<f64>, &mut Tx) + 'static) -> Self {
        self.on_change_opt = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_step<S: 'static>(
        mut self,
        f: impl Fn(&mut S, f64, InputNumberStepInfo, &mut Tx) + 'static,
    ) -> Self {
        self.on_step = Some(Rc::new(move |s: rune::StateAccess<'_>, v, info, tx| {
            f(s.downcast::<S>(), v, info, tx);
        }));
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f)); self
    }
    pub fn parts(mut self, parts: PartModifiers<InputNumberPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: InputNumberPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.status = self.status.or(cx.field_status());
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let pad_x = field_pad_x(size);
        let handle_w = (theme.control_height_sm - 2.0).max(18.0);
        let controlled = self.on_change.is_some() || self.on_change_opt.is_some();

        let ui_snap = store.get::<InputNumberUiState>(scope, &self.key).unwrap_or_default();
        let cur_opt = if controlled { self.value } else { ui_snap.val.unwrap_or(self.value) };
        let cur_val = cur_opt.unwrap_or(0.0);
        let out_of_range = cur_opt.is_some_and(|v| v < self.min || v > self.max);
        let eff_status = if out_of_range && self.status.is_none() {
            Some(ValidateStatus::Error)
        } else {
            self.status
        };

        let formatted = match cur_opt {
            None => None,
            Some(v) => Some(if let Some(fmt) = &self.formatter {
                fmt(v)
            } else if v == 0.0 && v.is_sign_negative() && self.min < 0.0 {
                format!("-{:.*}", self.precision, 0.0_f64)
            } else {
                let clean = if v == 0.0 { 0.0 } else { v };
                format!("{:.*}", self.precision, clean)
            }),
        };

        let (k_emit, store_emit, scope_emit) = (self.key.clone(), store.clone(), scope.to_owned());
        let (u_chg, u_chg_opt) = (self.on_change.clone(), self.on_change_opt.clone());
        let emit_opt: OptNumEmit = Rc::new(move |mut s, next, tx| {
            if let Some(cb) = &u_chg_opt {
                cb(s.reborrow(), next, tx);
            }
            if let Some(cb) = &u_chg {
                if let Some(v) = next {
                    cb(s, v, tx);
                }
            } else if u_chg_opt.is_none() {
                store_emit.update(&scope_emit, &k_emit, InputNumberUiState::default, |st| st.val = Some(next));
            }
        });
        let emit_for_num = emit_opt.clone();
        let emit_val: NumEmit = Rc::new(move |s, next, tx| emit_for_num(s, Some(next), tx));

        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, eff_status, self.disabled);
        let hover_b = field_hover_border(theme, eff_status);
        let halo = field_focus_halo(theme, eff_status);
        let fg = if out_of_range && !self.disabled {
            theme.error.base
        } else {
            field_text_color(theme, self.variant, eff_status, self.disabled)
        };
        let affix_c = field_affix_color(theme, eff_status, self.disabled);

        let base_step_val = cur_opt.unwrap_or_else(|| 0.0_f64.clamp(self.min, self.max));
        let next_up = (base_step_val + self.step).clamp(self.min, self.max);
        let next_down = (base_step_val - self.step).clamp(self.min, self.max);
        let interactive = !self.disabled && !self.read_only;
        let step_amt = self.step;
        let (ev_w, sc_w_cb) = (emit_val.clone(), self.on_step.clone());
        let emit_with_step = move |mut s: rune::StateAccess<'_>, target: f64, dir: InputNumberStepDirection, tx: &mut Tx| {
            ev_w(s.reborrow(), target, tx);
            if let Some(scb) = &sc_w_cb {
                scb(s, target, InputNumberStepInfo { offset: step_amt, direction: dir }, tx);
            }
        };

        let at_max = cur_opt.is_some_and(|v| v >= self.max);
        let at_min = cur_opt.is_some_and(|v| v <= self.min);
        let divider_c = if self.variant == Variant::Borderless {
            theme.color_border_secondary
        } else {
            theme.color_border
        };
        let inner_r = if self.addon_after.is_some() { 0.0 } else { (radius - 1.0).max(0.0) };
        let inner_l = if self.addon_before.is_some() { 0.0 } else { (radius - 1.0).max(0.0) };
        let handle_bg = if self.disabled {
            theme.color_bg_container_disabled
        } else if self.variant == Variant::Filled {
            theme.color_fill_secondary
        } else if self.variant == Variant::Borderless {
            Color::TRANSPARENT
        } else {
            theme.components.input_bg
        };

        let is_spinner = self.mode == InputNumberMode::Spinner;
        let default_up = if is_spinner { &crate::icons::PLUS } else { &crate::icons::UP };
        let default_down = if is_spinner { &crate::icons::MINUS } else { &crate::icons::DOWN };
        let up_glyph = self.up_icon.unwrap_or_else(|| IconSource::from(default_up));
        let down_glyph = self.down_icon.unwrap_or_else(|| IconSource::from(default_down));

        let make_step_btn = |sub: &str,
                             aria: &str,
                             glyph: IconSource,
                             target: f64,
                             dir: InputNumberStepDirection,
                             at_limit: bool,
                             corners: [f32; 4],
                             w: f32| {
            let enabled = interactive && !at_limit;
            let icon_c = if enabled { theme.color_text_tertiary } else { theme.color_text_disabled };
            let ev_fn = emit_val.clone();
            let sc_fn = self.on_step.clone();
            let mut b = el()
                .key(format!("{}/{sub}", self.key)).role("button").label(aria.to_owned())
                .w(w).center().corners(corners).fill(handle_bg).keyboard_focus_only();
            b = if is_spinner { b.h_full() } else { b.grow(1.0).min_h(0.0) };
            if enabled {
                b = b.cursor(Cursor::Pointer).hover_group_pointer().hover_fill(theme.color_fill_quaternary)
                    .press_fill(theme.color_fill_alter)
                    .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                        ev_fn(s.reborrow(), target, tx);
                        if let Some(cb) = &sc_fn {
                            cb(s, target, InputNumberStepInfo { offset: step_amt, direction: dir }, tx);
                        }
                    }));
            } else {
                b = b.cursor(Cursor::NotAllowed);
            }
            b.child(
                AntIcon::new(glyph)
                    .size(if is_spinner { 12.0 } else { 9.0 })
                    .color(icon_c)
                    .group_color(if enabled { theme.primary.base } else { icon_c })
                    .build(cx),
            )
        };

        let box_corners = [
            if self.addon_before.is_some() { 0.0 } else { radius },
            if self.addon_after.is_some() { 0.0 } else { radius },
            if self.addon_after.is_some() { 0.0 } else { radius },
            if self.addon_before.is_some() { 0.0 } else { radius },
        ];
        let a11y_label = self.label.unwrap_or_else(|| {
            formatted.as_ref().map_or_else(|| "Number input".into(), |s| format!("Number {s}"))
        });
        let mut wrap = row()
            .key(self.key.clone()).role("spinbutton").label(a11y_label)
            .min_w(if is_spinner { 120.0 } else { 104.0 }).h(h).gap(theme.padding_xxs).center_y()
            .fill(bg).corners(box_corners).focusable(!self.disabled);
        wrap = if let Some(w) = self.width {
            wrap.w(w)
        } else if self.block {
            wrap.w_full()
        } else {
            wrap
        };
        wrap = if is_spinner {
            wrap.px(0.0)
        } else {
            wrap.pl(pad_x).pr(if self.controls { 0.0 } else { pad_x })
        };

        match (self.variant, border) {
            (Variant::Underlined, Some(b)) => {
                wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
                if !self.disabled { wrap = wrap.hover_border(hover_b).focus_border(accent); }
            }
            (Variant::Filled, Some(b)) => {
                wrap = wrap.border(1.0, b).border_layout();
                if !self.disabled { wrap = wrap.hover_fill(hover_bg).focus_border(accent); }
            }
            (Variant::Outlined, Some(b)) => {
                wrap = wrap.border(1.0, b).border_layout();
                if !self.disabled { wrap = wrap.hover_border(hover_b).focus_border(accent).focus_ring(2.0, 0.0, halo); }
            }
            _ => {}
        }

        if !self.disabled {
            let focus_key = self.key.clone();
            let (k_f, st_f, sc_f) = (self.key.clone(), store.clone(), scope.to_owned());
            wrap = wrap
                .cursor(Cursor::Text)
                .on_press(rune::TxHandler::any(move |tx: &mut Tx| tx.focus(&focus_key, false)))
                .on_focus_change_any(move |focused, tx| {
                    st_f.update(&sc_f, &k_f, InputNumberUiState::default, |st| st.focused = focused);
                    tx.live_only();
                });
            if interactive {
                let (min_v, max_v, precision, kb_arrows) = (self.min, self.max, self.precision, self.keyboard);
                let ev_k = emit_val.clone();
                let sc_k = self.on_step.clone();
                wrap = wrap.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    if let Some(next) = apply_input_number_key(cur_val, min_v, max_v, step_amt, precision, kb_arrows, ev) {
                        ev_k(s.reborrow(), next, tx);
                        if matches!(ev.key, Key::Up | Key::Down) && let Some(cb) = &sc_k {
                            let dir = if ev.key == Key::Up { InputNumberStepDirection::Up } else { InputNumberStepDirection::Down };
                            cb(s, next, InputNumberStepInfo { offset: step_amt, direction: dir }, tx);
                        }
                        true
                    } else {
                        false
                    }
                }));
                if self.change_on_wheel {
                    let (k_w, st_w, sc_w) = (self.key.clone(), store.clone(), scope.to_owned());
                    wrap = wrap.on_wheel_handler(WheelHandler::from_erased(move |s, ev: WheelEvent, tx| {
                        let focused = st_w.get::<InputNumberUiState>(&sc_w, &k_w).is_some_and(|st| st.focused);
                        if !focused || ev.dy.abs() < 0.01 {
                            return false;
                        }
                        if ev.dy > 0.0 {
                            emit_with_step(s, next_up, InputNumberStepDirection::Up, tx);
                        } else {
                            emit_with_step(s, next_down, InputNumberStepDirection::Down, tx);
                        }
                        true
                    }));
                }
            }
        } else {
            wrap = wrap.disabled(true).cursor(Cursor::NotAllowed);
        }

        if is_spinner && self.controls {
            let dec = make_step_btn(
                "down", "Decrease value", down_glyph.clone(), next_down, InputNumberStepDirection::Down,
                at_min, [inner_l, 0.0, 0.0, inner_l], h.min(34.0),
            )
            .border_sides([0.0, 1.0, 0.0, 0.0], divider_c).border_layout();
            wrap = wrap.child(self.parts.apply_part(InputNumberPart::Actions, dec, theme));
        }

        if let Some(pre) = self.prefix {
            let p_el = self.parts.apply_part(InputNumberPart::Prefix, pre.render(cx, 14.0, affix_c).font(font), theme);
            wrap = wrap.child(if is_spinner { p_el.pl(pad_x) } else { p_el });
        }

        let display_txt = formatted
            .clone()
            .or_else(|| self.placeholder.clone())
            .unwrap_or_default();
        let display_c = if formatted.is_some() { fg } else { theme.color_text_placeholder };
        let input_el = text(display_txt).font(font).color(display_c);
        let input_el = if is_spinner {
            row().grow(1.0).min_w(0.0).px(pad_x).center().child(input_el)
        } else {
            input_el.grow(1.0).min_w(0.0).pr(4.0)
        };
        wrap = wrap.child(self.parts.apply_part(InputNumberPart::Input, input_el, theme));

        let reset_val = 0.0_f64.clamp(self.min, self.max);
        let can_clear = self.allow_clear && interactive && if self.nullable {
            cur_opt.is_some()
        } else {
            (cur_val - reset_val).abs() > 1e-9
        };
        if can_clear {
            let em_c = emit_opt.clone();
            let user_clr = self.on_clear;
            let reset_opt = if self.nullable { None } else { Some(reset_val) };
            let clr_btn = el()
                .key(format!("{}/clear", self.key)).role("button").label("Clear number")
                .w(16.0).h(16.0).mr(2.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    em_c(s.reborrow(), reset_opt, tx);
                    if let Some(h) = &user_clr { h.call(s, tx); }
                }))
                .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(cx));
            wrap = wrap.child(self.parts.apply_part(InputNumberPart::ClearButton, clr_btn, theme));
        }
        if let Some(suf) = self.suffix {
            let s_el = text(suf).pr(4.0).font(font).color(affix_c);
            wrap = wrap.child(self.parts.apply_part(InputNumberPart::Suffix, s_el, theme));
        }
        if self.controls {
            if is_spinner {
                let inc = make_step_btn(
                    "up", "Increase value", up_glyph, next_up, InputNumberStepDirection::Up,
                    at_max, [0.0, inner_r, inner_r, 0.0], h.min(34.0),
                )
                .border_sides([0.0, 0.0, 0.0, 1.0], divider_c).border_layout();
                wrap = wrap.child(self.parts.apply_part(InputNumberPart::Actions, inc, theme));
            } else {
                let stepper = col()
                    .h_full().border_sides([0.0, 0.0, 0.0, 1.0], divider_c).border_layout()
                    .child(make_step_btn("up", "Increase value", up_glyph, next_up, InputNumberStepDirection::Up, at_max, [0.0, inner_r, 0.0, 0.0], handle_w))
                    .child(el().w(handle_w).h(1.0).fill(divider_c))
                    .child(make_step_btn("down", "Decrease value", down_glyph, next_down, InputNumberStepDirection::Down, at_min, [0.0, 0.0, inner_r, 0.0], handle_w));
                wrap = wrap.child(self.parts.apply_part(InputNumberPart::Actions, stepper, theme));
            }
        }

        let final_el = if self.addon_before.is_none() && self.addon_after.is_none() {
            wrap
        } else {
            let (addon_bg, addon_border, addon_fg) = if self.disabled {
                (theme.color_bg_container_disabled, theme.color_border, theme.color_text_disabled)
            } else {
                (theme.color_fill_alter, theme.color_border, theme.color_text)
            };
            let mut outer = row().w_fit().center_y().gap(0.0);
            if let Some(before) = self.addon_before {
                outer = outer.child(
                    el().h(h).px(pad_x).center().fill(addon_bg)
                        .border_sides([1.0, 0.0, 1.0, 1.0], addon_border).border_layout()
                        .corners([radius, 0.0, 0.0, radius])
                        .child(text(before).font(font).color(addon_fg)),
                );
            }
            outer = outer.child(wrap);
            if let Some(after) = self.addon_after {
                outer = outer.child(
                    el().h(h).px(pad_x).center().fill(addon_bg)
                        .border_sides([1.0, 1.0, 1.0, 0.0], addon_border).border_layout()
                        .corners([0.0, radius, radius, 0.0])
                        .child(text(after).font(font).color(addon_fg)),
                );
            }
            outer
        };
        self.parts.apply_root(final_el, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_number_keyboard_digits_backspace_negate_and_clamp() {
        let mut v = 0.0;
        v = apply_input_number_key(v, -50.0, 100.0, 1.0, 0, true, &KeyEvent::from(Key::Text("4".into()))).unwrap();
        assert_eq!(v, 4.0);
        v = apply_input_number_key(v, -50.0, 100.0, 1.0, 0, true, &KeyEvent::from(Key::Text("2".into()))).unwrap();
        assert_eq!(v, 42.0);
        let clamped = apply_input_number_key(v, -50.0, 100.0, 1.0, 0, true, &KeyEvent::from(Key::Text("9".into()))).unwrap();
        assert_eq!(clamped, 100.0);
        v = apply_input_number_key(v, -50.0, 100.0, 1.0, 0, true, &KeyEvent::from(Key::Backspace)).unwrap();
        assert_eq!(v, 4.0);
        v = apply_input_number_key(v, -50.0, 100.0, 1.0, 0, true, &KeyEvent::from(Key::Text("-".into()))).unwrap();
        assert_eq!(v, -4.0);
        v = apply_input_number_key(v, -50.0, 100.0, 2.0, 0, true, &KeyEvent::from(Key::Up)).unwrap();
        assert_eq!(v, -2.0);
        v = apply_input_number_key(v, -50.0, 100.0, 2.0, 0, true, &KeyEvent::from(Key::Down)).unwrap();
        assert_eq!(v, -4.0);
        assert_eq!(apply_input_number_key(v, -50.0, 100.0, 2.0, 0, false, &KeyEvent::from(Key::Up)), None);
        assert_eq!(apply_input_number_key(v, -50.0, 100.0, 2.0, 0, false, &KeyEvent::from(Key::Down)), None);
    }
}
