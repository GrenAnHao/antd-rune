//! Ant Design `InputNumber` numeric stepper control (`Data Entry`) with uncontrolled fallback,
//! `keyboard` toggle, custom `formatter`, `prefix`/`suffix`/`addon`, `allow_clear`,
//! out-of-range error highlighting, and zero sticky focus on steppers.

use std::rc::Rc;

use rune::{Color, Cursor, El, Key, KeyEvent, KeyHandler, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_entry::input::{
    AffixContent, field_affix_color, field_colors, field_focus_halo, field_hover_border,
    field_pad_x, field_radius, field_text_color,
};
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Copy)]
struct InputNumberUiState(f64);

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
                        let next_units = cur_units
                            .saturating_mul(10)
                            .saturating_add(if neg { -d } else { d });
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

/// Numeric stepper input (`InputNumber`) with `min`, `max`, `step`, `precision`, `keyboard`,
/// `formatter`, `prefix`, `suffix`, `addon_before`/`addon_after`, `allow_clear`, and uncontrolled fallback.
pub struct InputNumber {
    key: String,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    keyboard: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    prefix: Option<AffixContent>,
    suffix: Option<String>,
    addon_before: Option<String>,
    addon_after: Option<String>,
    label: Option<String>,
    disabled: bool,
    read_only: bool,
    controls: bool,
    allow_clear: bool,
    status: Option<ValidateStatus>,
    formatter: Option<Rc<dyn Fn(f64) -> String>>,
    on_change: Option<NumEmit>,
    on_clear: Option<rune::TxHandler>,
}

impl InputNumber {
    pub fn new(key: impl Into<String>, value: f64) -> Self {
        Self {
            key: key.into(),
            value,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            precision: 0,
            keyboard: true,
            size: None,
            variant: Variant::Outlined,
            prefix: None,
            suffix: None,
            addon_before: None,
            addon_after: None,
            label: None,
            disabled: false,
            read_only: false,
            controls: true,
            allow_clear: false,
            status: None,
            formatter: None,
            on_change: None,
            on_clear: None,
        }
    }

    pub fn min(mut self, min: f64) -> Self { self.min = min; self }
    pub fn max(mut self, max: f64) -> Self { self.max = max; self }
    pub fn step(mut self, step: f64) -> Self { self.step = step; self }
    pub fn precision(mut self, precision: usize) -> Self { self.precision = precision.min(8); self }
    pub fn keyboard(mut self, enabled: bool) -> Self { self.keyboard = enabled; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn prefix(mut self, p: impl Into<String>) -> Self {
        let s = p.into();
        self.prefix = Some(AffixContent::El(text(s)));
        self
    }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix = Some(AffixContent::Icon(icon.into()));
        self
    }
    pub fn suffix(mut self, s: impl Into<String>) -> Self { self.suffix = Some(s.into()); self }
    pub fn addon_before(mut self, s: impl Into<String>) -> Self { self.addon_before = Some(s.into()); self }
    pub fn addon_after(mut self, s: impl Into<String>) -> Self { self.addon_after = Some(s.into()); self }
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn read_only(mut self, ro: bool) -> Self { self.read_only = ro; self }
    pub fn controls(mut self, show: bool) -> Self { self.controls = show; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn formatter(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f64, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let pad_x = field_pad_x(size);
        let handle_w = (theme.control_height_sm - 2.0).max(18.0);

        let cur_val = if self.on_change.is_some() {
            self.value
        } else {
            store
                .get::<InputNumberUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.value)
        };
        let out_of_range = cur_val < self.min || cur_val > self.max;
        let eff_status = if out_of_range && self.status.is_none() {
            Some(ValidateStatus::Error)
        } else {
            self.status
        };

        let formatted = if let Some(fmt) = &self.formatter {
            fmt(cur_val)
        } else if cur_val == 0.0 && cur_val.is_sign_negative() && self.min < 0.0 {
            format!("-{:.*}", self.precision, 0.0_f64)
        } else {
            let clean = if cur_val == 0.0 { 0.0 } else { cur_val };
            format!("{:.*}", self.precision, clean)
        };

        let k_emit = self.key.clone();
        let user_change = self.on_change.clone();
        let store_emit = store.clone();
        let scope_emit = scope.to_owned();
        let emit_val: NumEmit = Rc::new(move |s, next, tx| {
            if let Some(cb) = &user_change {
                cb(s, next, tx);
            } else {
                store_emit.set(&scope_emit, &k_emit, InputNumberUiState(next));
            }
        });

        let (bg, border, accent, hover_bg) = field_colors(theme, self.variant, eff_status, self.disabled);
        let hover_b = field_hover_border(theme, eff_status);
        let halo = field_focus_halo(theme, eff_status);
        let fg = if out_of_range && !self.disabled {
            theme.error.base
        } else {
            field_text_color(theme, self.variant, eff_status, self.disabled)
        };
        let affix_c = field_affix_color(theme, eff_status, self.disabled);

        let next_up = (cur_val + self.step).clamp(self.min, self.max);
        let next_down = (cur_val - self.step).clamp(self.min, self.max);
        let cb_up = emit_val.clone();
        let cb_down = emit_val.clone();
        let cb_key = emit_val.clone();
        let step = self.step;
        let min_v = self.min;
        let max_v = self.max;
        let precision = self.precision;
        let kb_arrows = self.keyboard;
        let interactive = !self.disabled && !self.read_only;
        let inner_r = if self.addon_after.is_some() { 0.0 } else { (radius - 1.0).max(0.0) };
        let handle_bg = if self.disabled {
            theme.color_bg_container_disabled
        } else if self.variant == Variant::Filled {
            theme.color_fill_secondary
        } else if self.variant == Variant::Borderless {
            Color::TRANSPARENT
        } else {
            theme.components.input_bg
        };

        let make_step_btn = |sub: &str,
                             aria_lbl: &str,
                             glyph: &'static rune::Icon,
                             target: f64,
                             at_limit: bool,
                             corners: [f32; 4],
                             cb: NumEmit| {
            let enabled = interactive && !at_limit;
            let icon_c = if enabled { theme.color_text_tertiary } else { theme.color_text_disabled };
            let mut b = el()
                .key(format!("{}/{sub}", self.key))
                .role("button")
                .label(aria_lbl.to_owned())
                .w(handle_w)
                .grow(1.0)
                .min_h(0.0)
                .center()
                .corners(corners)
                .fill(handle_bg)
                .keyboard_focus_only();
            if enabled {
                b = b
                    .cursor(Cursor::Pointer)
                    .hover_group_pointer()
                    .hover_fill(theme.color_fill_quaternary)
                    .press_fill(theme.color_fill_alter)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, target, tx)));
            } else {
                b = b.cursor(Cursor::NotAllowed);
            }
            b.child(
                AntIcon::new(glyph)
                    .size(9.0)
                    .color(icon_c)
                    .group_color(if enabled { theme.primary.base } else { icon_c })
                    .build(cx),
            )
        };

        let at_max = cur_val >= self.max;
        let at_min = cur_val <= self.min;
        let divider_c = if self.variant == Variant::Borderless {
            theme.color_border_secondary
        } else {
            theme.color_border
        };
        let stepper = col()
            .h_full()
            .border_sides([0.0, 0.0, 0.0, 1.0], divider_c)
            .border_layout()
            .child(make_step_btn("up", "Increase value", &crate::icons::UP, next_up, at_max, [0.0, inner_r, 0.0, 0.0], cb_up))
            .child(el().w(handle_w).h(1.0).fill(divider_c))
            .child(make_step_btn("down", "Decrease value", &crate::icons::DOWN, next_down, at_min, [0.0, 0.0, inner_r, 0.0], cb_down));

        let box_corners = [
            if self.addon_before.is_some() { 0.0 } else { radius },
            if self.addon_after.is_some() { 0.0 } else { radius },
            if self.addon_after.is_some() { 0.0 } else { radius },
            if self.addon_before.is_some() { 0.0 } else { radius },
        ];
        let a11y_label = self.label.unwrap_or_else(|| format!("Number {formatted}"));
        let mut wrap = row()
            .key(self.key.clone())
            .role("spinbutton")
            .label(a11y_label)
            .min_w(104.0)
            .h(h)
            .pl(pad_x)
            .pr(if self.controls { 0.0 } else { pad_x })
            .gap(theme.padding_xxs)
            .center_y()
            .fill(bg)
            .corners(box_corners)
            .focusable(!self.disabled);

        match (self.variant, border) {
            (Variant::Underlined, Some(b)) => {
                wrap = wrap.border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
                if !self.disabled {
                    wrap = wrap.hover_border(hover_b).focus_border(accent);
                }
            }
            (Variant::Filled, Some(b)) => {
                wrap = wrap.border(1.0, b).border_layout();
                if !self.disabled {
                    wrap = wrap.hover_fill(hover_bg).focus_border(accent);
                }
            }
            (Variant::Outlined, Some(b)) => {
                wrap = wrap.border(1.0, b).border_layout();
                if !self.disabled {
                    wrap = wrap
                        .hover_border(hover_b)
                        .focus_border(accent)
                        .focus_ring(2.0, 0.0, halo);
                }
            }
            _ => {}
        }

        if !self.disabled {
            let focus_key = self.key.clone();
            wrap = wrap
                .cursor(Cursor::Text)
                .on_press(rune::TxHandler::any(move |tx: &mut Tx| {
                    tx.focus(&focus_key, false);
                }));
            if interactive {
                wrap = wrap.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    if let Some(next) = apply_input_number_key(cur_val, min_v, max_v, step, precision, kb_arrows, ev) {
                        cb_key(s, next, tx);
                        true
                    } else {
                        false
                    }
                }));
            }
        } else {
            wrap = wrap.disabled(true).cursor(Cursor::NotAllowed);
        }

        if let Some(pre) = self.prefix {
            wrap = wrap.child(pre.render(cx, 14.0, affix_c).font(font));
        }
        wrap = wrap.child(text(formatted).grow(1.0).pr(4.0).font(font).color(fg));

        let reset_val = 0.0_f64.clamp(self.min, self.max);
        if self.allow_clear && interactive && (cur_val - reset_val).abs() > 1e-9 {
            let em_clr = emit_val.clone();
            let user_clr = self.on_clear;
            wrap = wrap.child(
                el().key(format!("{}/clear", self.key)).role("button").label("Clear number")
                    .w(16.0).h(16.0).mr(2.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                        em_clr(s.reborrow(), reset_val, tx);
                        if let Some(h) = &user_clr { h.call(s, tx); }
                    }))
                    .child(AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED).size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(cx)),
            );
        }
        if let Some(suf) = self.suffix {
            wrap = wrap.child(text(suf).pr(4.0).font(font).color(affix_c));
        }
        if self.controls {
            wrap = wrap.child(stepper);
        }

        if self.addon_before.is_none() && self.addon_after.is_none() {
            return wrap;
        }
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
