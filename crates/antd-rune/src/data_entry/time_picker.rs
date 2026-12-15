//! Ant Design `TimePicker` and `TimeRangePicker` (`Data Entry`):
//! `HH:mm:ss` / `HH:mm` / 12-hour `h:mm:ss A` / `h:mm a` triggers + scrollable `56px` columns,
//! step intervals, `disabled_time`, `hide_disabled_options`, `change_on_scroll` wheel stepping,
//! `need_confirm` pending preview & Escape discard, `addon`/`extra_footer`, `default_open_value`,
//! `prefix`/`suffix`/`allow_clear`, `TimePickerPart` modifiers, lazy `cx.locale()`, and `focus_return`.

#[path = "time_range_picker.rs"]
mod time_range_picker;

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Tx, WheelEvent, WheelHandler, col, el, row, text};

use crate::context::UiCtx;
use crate::data_entry::input::{field_pad_x, field_radius, field_text_color};
use crate::data_entry::picker::{
    DisabledTime, PickerPopupStyles, PickerStyles, attach_picker_open_keys, build_suffix_with_clear,
    finish_picker_popup_placed, picker_clear_btn, picker_prefix_color, picker_suffix_color,
    style_picker_trigger_styled,
};
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

pub use time_range_picker::TimeRangePicker;

/// Stabilized semantic sub-parts for `TimePicker` and `TimeRangePicker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimePickerPart {
    Root,
    Trigger,
    Prefix,
    Suffix,
    ClearButton,
    Popup,
    Columns,
    Footer,
}

#[derive(Clone, Copy, Debug, Default)]
struct TimeUiState {
    open: bool,
    value: Option<Option<TimeValue>>,
    pending: Option<TimeValue>,
}

/// Pure-Rust `HH:MM:SS` value for `TimePicker` and `TimeRangePicker`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeValue {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl TimeValue {
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60, second: second % 60 }
    }
    pub fn format_hms(self) -> String { format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second) }
    pub fn format_hm(self) -> String { format!("{:02}:{:02}", self.hour, self.minute) }
    pub fn format_hms_12(self) -> String {
        let pm = self.hour >= 12;
        let h12 = match self.hour % 12 { 0 => 12, h => h };
        format!("{h12:02}:{:02}:{:02} {}", self.minute, self.second, if pm { "PM" } else { "AM" })
    }
    pub fn format_hm_12(self) -> String {
        let pm = self.hour >= 12;
        let h12 = match self.hour % 12 { 0 => 12, h => h };
        format!("{h12:02}:{:02} {}", self.minute, if pm { "PM" } else { "AM" })
    }

    pub(crate) fn format_with_spec(self, spec: &TimeFormatSpec) -> String {
        let Some(fmt) = spec.custom_fmt.as_deref() else {
            return match (spec.use_12_hours, spec.show_seconds) {
                (true, true) => self.format_hms_12(),
                (true, false) => self.format_hm_12(),
                (false, true) => self.format_hms(),
                (false, false) => self.format_hm(),
            };
        };
        let pm = self.hour >= 12;
        let h12 = match self.hour % 12 { 0 => 12, h => h };
        let mut out = String::with_capacity(fmt.len() + 4);
        let mut i = 0;
        let bytes = fmt.as_bytes();
        while i < bytes.len() {
            if bytes[i] == b'[' {
                if let Some(end) = fmt[i + 1..].find(']') {
                    out.push_str(&fmt[i + 1..i + 1 + end]);
                    i += 2 + end;
                    continue;
                }
            }
            let rest = &fmt[i..];
            if rest.starts_with("HH") {
                out.push_str(&format!("{:02}", self.hour));
                i += 2;
            } else if rest.starts_with('H') {
                out.push_str(&format!("{}", self.hour));
                i += 1;
            } else if rest.starts_with("hh") {
                out.push_str(&format!("{h12:02}"));
                i += 2;
            } else if rest.starts_with('h') {
                out.push_str(&format!("{h12}"));
                i += 1;
            } else if rest.starts_with("mm") {
                out.push_str(&format!("{:02}", self.minute));
                i += 2;
            } else if rest.starts_with('m') {
                out.push_str(&format!("{}", self.minute));
                i += 1;
            } else if rest.starts_with("ss") {
                out.push_str(&format!("{:02}", self.second));
                i += 2;
            } else if rest.starts_with('s') {
                out.push_str(&format!("{}", self.second));
                i += 1;
            } else if rest.starts_with('A') {
                out.push_str(if pm { "PM" } else { "AM" });
                i += 1;
            } else if rest.starts_with('a') {
                out.push_str(if pm { "pm" } else { "am" });
                i += 1;
            } else if let Some(ch) = rest.chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub(crate) struct TimeFormatSpec {
    pub(crate) show_hours: bool,
    pub(crate) show_minutes: bool,
    pub(crate) show_seconds: bool,
    pub(crate) use_12_hours: bool,
    pub(crate) lowercase_meridiem: bool,
    pub(crate) custom_fmt: Option<String>,
}

pub(crate) fn resolve_time_format(
    custom: Option<&str>,
    use_12_hours: Option<bool>,
    show_seconds: Option<bool>,
) -> TimeFormatSpec {
    if let Some(fmt) = custom {
        let (mut has_h_upper, mut has_h_lower, mut has_m, mut has_s, mut has_big_a, mut has_low_a) =
            (false, false, false, false, false, false);
        let mut in_lit = false;
        for ch in fmt.chars() {
            match ch {
                '[' => in_lit = true,
                ']' => in_lit = false,
                _ if in_lit => {}
                'H' => has_h_upper = true,
                'h' => has_h_lower = true,
                'm' => has_m = true,
                's' => has_s = true,
                'A' => has_big_a = true,
                'a' => has_low_a = true,
                _ => {}
            }
        }
        let u12 = use_12_hours.unwrap_or(has_h_lower || has_big_a || has_low_a);
        TimeFormatSpec {
            show_hours: has_h_upper || has_h_lower,
            show_minutes: has_m,
            show_seconds: show_seconds.unwrap_or(has_s),
            use_12_hours: u12,
            lowercase_meridiem: has_low_a && !has_big_a,
            custom_fmt: Some(fmt.to_owned()),
        }
    } else {
        TimeFormatSpec {
            show_hours: true,
            show_minutes: true,
            show_seconds: show_seconds.unwrap_or(true),
            use_12_hours: use_12_hours.unwrap_or(false),
            lowercase_meridiem: false,
            custom_fmt: None,
        }
    }
}

pub(crate) enum TimeAffix {
    Slot(Slot),
    El(El),
    Icon(IconSource),
}

pub(crate) fn build_time_affix(cx: &UiCtx, affix: TimeAffix, font: rune::TextStyle, color: Color) -> El {
    match affix {
        TimeAffix::Slot(s) => s.render_styled(cx, font, color),
        TimeAffix::El(e) => row().center_y().color(color).child(e),
        TimeAffix::Icon(icon) => AntIcon::new(icon).size(14.0).color(color).build(cx),
    }
}

pub(crate) type TimeSelectCb = Rc<dyn Fn(rune::StateAccess<'_>, TimeValue, &mut Tx)>;
pub(crate) type TimeDisabledFn = Rc<dyn Fn() -> DisabledTime>;
pub(crate) type TimeExtraFooterFn = Rc<dyn Fn(&UiCtx) -> El>;

pub(crate) struct TimeColumnsCfg<'a> {
    pub(crate) key: &'a str,
    pub(crate) active: TimeValue,
    pub(crate) spec: &'a TimeFormatSpec,
    pub(crate) hour_step: u8,
    pub(crate) minute_step: u8,
    pub(crate) second_step: u8,
    pub(crate) disabled_t: &'a DisabledTime,
    pub(crate) hide_disabled: bool,
    pub(crate) change_on_scroll: bool,
    pub(crate) on_select: TimeSelectCb,
}

pub(crate) fn build_time_columns(cx: &UiCtx, cfg: &TimeColumnsCfg<'_>) -> El {
    let theme = cx.theme();
    let col_h = 360.0;
    let cell_h = 22.0;
    let cur = cfg.active;
    let is_pm = cur.hour >= 12;
    let cur_h12 = match cur.hour % 12 { 0 => 12, x => x };

    let make_col = |sub: &str, items: Vec<(u8, String, TimeValue, bool)>, active: u8| {
        let mut enabled_items: Vec<(u8, TimeValue)> = Vec::new();
        let mut list = col()
            .key(format!("{}/{sub}", cfg.key))
            .w(56.0)
            .h(col_h)
            .padding(4.0)
            .gap(0.0)
            .scroll(ScrollSpec { stick_bottom: false });
        for (n, lbl, next, dis) in items {
            if dis && cfg.hide_disabled {
                continue;
            }
            if !dis {
                enabled_items.push((n, next));
            }
            let sel = n == active;
            let mut cell = el()
                .key(format!("{}/{sub}-{n}", cfg.key))
                .role("button")
                .label(format!("{sub} {lbl}"))
                .w_full()
                .h(cell_h)
                .center()
                .radius(theme.border_radius_sm)
                .fill(if sel { theme.primary.bg } else { Color::TRANSPARENT })
                .keyboard_focus_only()
                .child(
                    text(lbl)
                        .font(if sel { theme.font_strong() } else { theme.font_base() })
                        .color(if dis {
                            theme.color_text_disabled
                        } else if sel {
                            theme.primary.base
                        } else {
                            theme.color_text
                        }),
                );
            if dis {
                cell = cell.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                let cb = cfg.on_select.clone();
                cell = cell
                    .hover_fill(if sel { theme.primary.bg } else { theme.color_fill_tertiary })
                    .cursor(Cursor::Pointer)
                    .on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, next, tx)));
            }
            list = list.child(cell);
        }
        if cfg.change_on_scroll && !enabled_items.is_empty() {
            let cb_wheel = cfg.on_select.clone();
            list = list.on_wheel_handler(WheelHandler::from_erased(move |s, ev: WheelEvent, tx| {
                if ev.dy.abs() < 0.01 {
                    return false;
                }
                let step: isize = if ev.dy < 0.0 { 1 } else { -1 };
                let cur_idx = enabled_items.iter().position(|(n, _)| *n == active).unwrap_or(0) as isize;
                let max_idx = (enabled_items.len() - 1) as isize;
                let next_idx = (cur_idx + step).clamp(0, max_idx) as usize;
                cb_wheel(s, enabled_items[next_idx].1, tx);
                true
            }));
        }
        list
    };

    let mut row_cols = row();
    let mut has_prev = false;
    let push_col = |r: El, prev: &mut bool, c: El| -> El {
        let out = if *prev { r.child(el().w(1.0).h(col_h).fill(theme.color_split)).child(c) } else { r.child(c) };
        *prev = true;
        out
    };

    if cfg.spec.show_hours {
        let hr_items: Vec<(u8, String, TimeValue, bool)> = if cfg.spec.use_12_hours {
            (0u8..12)
                .step_by(cfg.hour_step.max(1) as usize)
                .map(|idx| {
                    let h12 = if idx == 0 { 12 } else { idx };
                    let h24 = (idx % 12) + if is_pm { 12 } else { 0 };
                    (h12, format!("{h12:02}"), TimeValue::new(h24, cur.minute, cur.second), cfg.disabled_t.is_hour_disabled(h24))
                })
                .collect()
        } else {
            (0u8..24)
                .step_by(cfg.hour_step.max(1) as usize)
                .map(|n| (n, format!("{n:02}"), TimeValue::new(n, cur.minute, cur.second), cfg.disabled_t.is_hour_disabled(n)))
                .collect()
        };
        let active_h = if cfg.spec.use_12_hours { cur_h12 } else { cur.hour };
        row_cols = push_col(row_cols, &mut has_prev, make_col("hr", hr_items, active_h));
    }
    if cfg.spec.show_minutes {
        let min_items: Vec<(u8, String, TimeValue, bool)> = (0u8..60)
            .step_by(cfg.minute_step.max(1) as usize)
            .map(|n| (n, format!("{n:02}"), TimeValue::new(cur.hour, n, cur.second), cfg.disabled_t.is_minute_disabled(n)))
            .collect();
        row_cols = push_col(row_cols, &mut has_prev, make_col("min", min_items, cur.minute));
    }
    if cfg.spec.show_seconds {
        let sec_items: Vec<(u8, String, TimeValue, bool)> = (0u8..60)
            .step_by(cfg.second_step.max(1) as usize)
            .map(|n| (n, format!("{n:02}"), TimeValue::new(cur.hour, cur.minute, n), cfg.disabled_t.is_second_disabled(n)))
            .collect();
        row_cols = push_col(row_cols, &mut has_prev, make_col("sec", sec_items, cur.second));
    }
    if cfg.spec.use_12_hours {
        let (am_lbl, pm_lbl) = if cfg.spec.lowercase_meridiem { ("am", "pm") } else { ("AM", "PM") };
        let am_h = cur.hour % 12;
        let pm_h = am_h + 12;
        let mer_items = vec![
            (0u8, am_lbl.to_owned(), TimeValue::new(am_h, cur.minute, cur.second), false),
            (1u8, pm_lbl.to_owned(), TimeValue::new(pm_h, cur.minute, cur.second), false),
        ];
        row_cols = push_col(row_cols, &mut has_prev, make_col("mer", mer_items, u8::from(is_pm)));
    }
    row_cols
}

/// `TimePicker`: `HH:mm:ss` / `HH:mm` / 12-hour trigger + scrollable column popup with
/// step intervals, `disabled_time`, `change_on_scroll`, `need_confirm`, extra footer, and `TimePickerPart`.
pub struct TimePicker {
    key: String,
    value: Option<TimeValue>,
    now: TimeValue,
    default_open_value: Option<TimeValue>,
    open: Option<bool>,
    format_str: Option<String>,
    show_seconds: Option<bool>,
    use_12_hours: Option<bool>,
    hour_step: u8,
    minute_step: u8,
    second_step: u8,
    need_confirm: bool,
    show_now: bool,
    change_on_scroll: bool,
    hide_disabled_options: bool,
    disabled_time: Option<TimeDisabledFn>,
    extra_footer: Option<TimeExtraFooterFn>,
    placeholder: Option<String>,
    prefix: Option<TimeAffix>,
    suffix: Option<TimeAffix>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    width: Option<f32>,
    block: bool,
    disabled: bool,
    allow_clear: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<TimeSelectCb>,
    on_change_opt: Option<Rc<dyn Fn(rune::StateAccess<'_>, Option<TimeValue>, &mut Tx)>>,
    on_ok: Option<TimeSelectCb>,
    on_clear: Option<rune::TxHandler>,
    parts: PartModifiers<TimePickerPart>,
}

impl TimePicker {
    pub fn new(key: impl Into<String>, value: Option<TimeValue>) -> Self {
        Self {
            key: key.into(),
            value,
            now: TimeValue::new(12, 0, 0),
            default_open_value: None,
            open: None,
            format_str: None,
            show_seconds: None,
            use_12_hours: None,
            hour_step: 1,
            minute_step: 1,
            second_step: 1,
            need_confirm: true,
            show_now: true,
            change_on_scroll: false,
            hide_disabled_options: false,
            disabled_time: None,
            extra_footer: None,
            placeholder: None,
            prefix: None,
            suffix: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            width: None,
            block: false,
            disabled: false,
            allow_clear: true,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_change_opt: None,
            on_ok: None,
            on_clear: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn now(mut self, now: TimeValue) -> Self { self.now = now; self }
    pub fn default_open_value(mut self, val: TimeValue) -> Self { self.default_open_value = Some(val); self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn format(mut self, fmt: impl Into<String>) -> Self { self.format_str = Some(fmt.into()); self }
    pub fn show_seconds(mut self, show: bool) -> Self { self.show_seconds = Some(show); self }
    pub fn use_12_hours(mut self, use12: bool) -> Self { self.use_12_hours = Some(use12); self }
    pub fn hour_step(mut self, step: u8) -> Self { self.hour_step = step.max(1); self }
    pub fn minute_step(mut self, step: u8) -> Self { self.minute_step = step.max(1); self }
    pub fn second_step(mut self, step: u8) -> Self { self.second_step = step.max(1); self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = confirm; self }
    pub fn show_now(mut self, show: bool) -> Self { self.show_now = show; self }
    pub fn change_on_scroll(mut self, enable: bool) -> Self { self.change_on_scroll = enable; self }
    pub fn hide_disabled_options(mut self, hide: bool) -> Self { self.hide_disabled_options = hide; self }
    pub fn disabled_time(mut self, f: impl Fn() -> DisabledTime + 'static) -> Self {
        self.disabled_time = Some(Rc::new(f));
        self
    }
    pub fn extra_footer(mut self, el_node: El) -> Self {
        let holder = std::cell::RefCell::new(Some(el_node));
        self.extra_footer = Some(Rc::new(move |_| holder.borrow_mut().take().unwrap_or_else(el)));
        self
    }
    pub fn extra_footer_fn(mut self, f: impl Fn(&UiCtx) -> El + 'static) -> Self {
        self.extra_footer = Some(Rc::new(f));
        self
    }
    pub fn render_extra_footer(self, f: impl Fn(&UiCtx) -> El + 'static) -> Self { self.extra_footer_fn(f) }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn prefix(mut self, pre: impl Into<Slot>) -> Self { self.prefix = Some(TimeAffix::Slot(pre.into())); self }
    pub fn prefix_el(mut self, pre: El) -> Self { self.prefix = Some(TimeAffix::El(pre)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(TimeAffix::Icon(icon.into())); self }
    pub fn suffix(mut self, suf: impl Into<Slot>) -> Self { self.suffix = Some(TimeAffix::Slot(suf.into())); self }
    pub fn suffix_el(mut self, suf: El) -> Self { self.suffix = Some(TimeAffix::El(suf)); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix = Some(TimeAffix::Icon(icon.into())); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_change_opt<S: 'static>(mut self, f: impl Fn(&mut S, Option<TimeValue>, &mut Tx) + 'static) -> Self {
        self.on_change_opt = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f)); self
    }
    pub fn parts(mut self, parts: PartModifiers<TimePickerPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: TimePickerPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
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
        let tp_loc = &cx.locale().time_picker;
        let store = cx.store();
        let scope = cx.scope();

        let spec = resolve_time_format(self.format_str.as_deref(), self.use_12_hours, self.show_seconds);
        let placeholder = self.placeholder.unwrap_or_else(|| tp_loc.placeholder.clone());
        let (now_label, ok_label) = (tp_loc.now.clone(), tp_loc.ok.clone());
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let pre_c = picker_prefix_color(theme, self.status, self.disabled);
        let suf_c = picker_suffix_color(theme, self.status, self.disabled);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let controlled_val = self.on_change.is_some() || self.on_change_opt.is_some();
        let snap = store.get::<TimeUiState>(scope, &self.key).unwrap_or_default();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_opt = if controlled_val { self.value } else { snap.value.unwrap_or(self.value) };
        let shown_opt = if self.need_confirm && is_open { snap.pending.or(cur_opt) } else { cur_opt };
        let default_val = self.default_open_value.unwrap_or_default();
        let shown = shown_opt.unwrap_or(default_val);
        let trigger_key = format!("{}/trigger", self.key);
        let formatted = shown_opt.map(|v| v.format_with_spec(&spec));

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, TimeUiState::default, |st| {
                st.open = false;
                st.pending = None;
            });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            let store_tog = store.clone();
            let scope_tog = scope.to_owned();
            Some(rune::TxHandler::from_erased(move |_, _| {
                store_tog.update(&scope_tog, &k_tog, TimeUiState::default, |st| {
                    st.open = !st.open;
                    if !st.open { st.pending = None; }
                });
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let (user_change, user_change_opt) = (self.on_change.clone(), self.on_change_opt.clone());
        let (store_chg, scope_chg) = (store.clone(), scope.to_owned());
        let emit_change: TimeSelectCb = Rc::new(move |mut s, v, tx| {
            store_chg.update(&scope_chg, &k_chg, TimeUiState::default, |st| st.pending = None);
            if let Some(cb) = &user_change_opt {
                cb(s.reborrow(), Some(v), tx);
            }
            if let Some(cb) = &user_change {
                cb(s, v, tx);
            } else if user_change_opt.is_none() {
                store_chg.update(&scope_chg, &k_chg, TimeUiState::default, |st| {
                    st.value = Some(Some(v));
                });
            }
        });

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(placeholder.clone()).expanded(is_open)
            .shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius);
        trigger = if let Some(w) = self.width {
            trigger.w(w)
        } else if self.block {
            trigger.w_full()
        } else {
            trigger.w_full().min_w(132.0)
        };
        if let Some(pre) = self.prefix {
            let pre_el = self.parts.apply_part(TimePickerPart::Prefix, build_time_affix(cx, pre, font, pre_c), theme);
            trigger = trigger.child(pre_el);
        }
        trigger = trigger.child(
            text(formatted.unwrap_or(placeholder))
                .grow(1.0).min_w(0.0).truncate().font(font)
                .color(if shown_opt.is_some() { fg } else { theme.color_text_placeholder })
                .motion(rune::Spring::NONE),
        );
        let clear_btn = (self.allow_clear && !self.disabled && cur_opt.is_some())
            .then(|| {
                let clr_cb = self.on_clear.take();
                let chg_opt = self.on_change_opt.clone();
                let k_clr = self.key.clone();
                let (store_clr, scope_clr) = (store.clone(), scope.to_owned());
                let clear_h = if clr_cb.is_some() || chg_opt.is_some() || !controlled_val {
                    Some(rune::TxHandler::from_erased(move |mut s, tx| {
                        store_clr.update(&scope_clr, &k_clr, TimeUiState::default, |st| {
                            st.pending = None;
                            if !controlled_val { st.value = Some(None); }
                        });
                        if let Some(cb) = &chg_opt { cb(s.reborrow(), None, tx); }
                        if let Some(cb) = &clr_cb { cb.call(s, tx); }
                    }))
                } else {
                    None
                };
                clear_h.map(|ch| {
                    let b = picker_clear_btn(cx, format!("{}/clear", self.key), "Clear time", ch);
                    self.parts.apply_part(TimePickerPart::ClearButton, b, theme)
                })
            })
            .flatten();
        let suf_el = self.parts.apply_part(
            TimePickerPart::Suffix,
            build_time_affix(cx, self.suffix.unwrap_or_else(|| TimeAffix::Icon(IconSource::from(&crate::icons::CLOCK_CIRCLE))), font, suf_c),
            theme,
        );
        trigger = trigger.child(build_suffix_with_clear(suf_el, clear_btn, is_open));
        trigger = style_picker_trigger_styled(
            cx, trigger, self.variant, self.status, self.disabled, is_open, toggle_handler.clone(), &PickerStyles::default(),
        );
        if !self.disabled {
            trigger = attach_picker_open_keys(trigger, is_open, true, toggle_handler, Some(close_handler.clone()));
        }
        let enter_tween = crate::motion::sync_picker_open_motion(cx, &self.key, is_open);

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let dis_t = self.disabled_time.as_ref().map_or_else(DisabledTime::default, |f| f());
            let k_pend = self.key.clone();
            let (store_p, scope_p) = (store.clone(), scope.to_owned());
            let need_conf = self.need_confirm;
            let emit_for_cols = emit_change.clone();
            let on_col_select: TimeSelectCb = Rc::new(move |s, next, tx| {
                if need_conf {
                    store_p.update(&scope_p, &k_pend, TimeUiState::default, |st| st.pending = Some(next));
                } else {
                    emit_for_cols(s, next, tx);
                }
            });
            let cols = build_time_columns(cx, &TimeColumnsCfg {
                key: &self.key,
                active: shown,
                spec: &spec,
                hour_step: self.hour_step,
                minute_step: self.minute_step,
                second_step: self.second_step,
                disabled_t: &dis_t,
                hide_disabled: self.hide_disabled_options,
                change_on_scroll: self.change_on_scroll,
                on_select: on_col_select,
            });
            let mut popup = col().key(format!("{}/popup", self.key))
                .child(self.parts.apply_part(TimePickerPart::Columns, cols, theme));
            if let Some(ex_fn) = self.extra_footer {
                let ex_row = row().w_full().px(12.0).py(6.0).center_y()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout()
                    .child(ex_fn(cx));
                popup = popup.child(self.parts.apply_part(TimePickerPart::Footer, ex_row, theme));
            }
            if self.show_now || self.need_confirm {
                let mut footer = row()
                    .w_full().px(12.0).py(6.0).center_y().justify_between()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout();
                if self.show_now {
                    let now_val = self.now;
                    let (chg_now, cl_now) = (emit_change.clone(), close_handler.clone());
                    let now_btn = el()
                        .key(format!("{}/now", self.key)).role("button").label(now_label.clone()).px(6.0).h(24.0).center()
                        .radius(theme.border_radius_sm).hover_group_pointer().cursor(Cursor::Pointer).keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                            chg_now(s.reborrow(), now_val, tx);
                            cl_now.call(s, tx);
                        }))
                        .child(text(now_label).font(theme.font_base()).color(theme.primary.base).group_color(theme.primary.hover));
                    footer = footer.child(now_btn);
                } else {
                    footer = footer.child(el().w(1.0).h(1.0));
                }
                if self.need_confirm {
                    let (k_ok, store_ok, scope_ok) = (self.key.clone(), store.clone(), scope.to_owned());
                    let (chg_ok, cl_ok, user_ok) = (emit_change.clone(), close_handler.clone(), self.on_ok.clone());
                    let ok_h = rune::TxHandler::from_erased(move |mut s, tx| {
                        let chosen = store_ok.get::<TimeUiState>(&scope_ok, &k_ok)
                            .and_then(|st| st.pending)
                            .unwrap_or(shown);
                        chg_ok(s.reborrow(), chosen, tx);
                        if let Some(u) = &user_ok { u(s.reborrow(), chosen, tx); }
                        cl_ok.call(s, tx);
                    });
                    let ok_btn = el()
                        .key(format!("{}/ok", self.key)).role("button").label(ok_label.clone()).px(8.0).h(24.0).center()
                        .radius(theme.border_radius_sm).fill(theme.primary.base).hover_fill(theme.primary.hover)
                        .press_fill(theme.primary.active).cursor(Cursor::Pointer).keyboard_focus_only()
                        .on_press(ok_h)
                        .child(text(ok_label).font(theme.font_sm()).color(theme.components.button_primary_color));
                    footer = footer.child(ok_btn);
                }
                popup = popup.child(self.parts.apply_part(TimePickerPart::Footer, footer, theme));
            }
            let built_pop = finish_picker_popup_placed(
                cx, popup, trigger_key, self.placement, Some(close_handler), &PickerPopupStyles::default(), enter_tween.as_ref(),
            );
            cx.push_popup(self.parts.apply_part(TimePickerPart::Popup, built_pop, theme));
        }
        self.parts.apply_root(self.parts.apply_part(TimePickerPart::Trigger, trigger, theme), theme)
    }
}
