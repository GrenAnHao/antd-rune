//! Ant Design `DatePicker`, `RangePicker`, `TimePicker`, and pure-Rust `CalendarDate` math (`Data Entry`),
//! with presets sidebar, `min_date`/`max_date`, `need_confirm`, `extra_footer`, uncontrolled fallback,
//! `allow_clear`, keyboard Escape dismiss, and `focus_return`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Cursor, El, Side, Transition, Tx, el, row, text};

use crate::data_entry::input::{
    field_affix_color, field_colors, field_hover_border, field_pad_x, field_radius, field_text_color,
};
pub use crate::data_entry::time_picker::{TimePicker, TimeValue, clear_time_picker_cache};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[path = "picker_panel.rs"]
mod picker_panel;
use picker_panel::{
    CalendarPanelOpts, build_calendar_panel, build_date_presets_rail, build_range_presets_rail,
};

#[derive(Clone, Copy, Debug, Default)]
struct DateUiState {
    open: bool,
    value: Option<Option<CalendarDate>>,
    pending: Option<CalendarDate>,
    view_month: Option<CalendarDate>,
}

#[derive(Clone, Copy, Debug, Default)]
struct RangeUiState {
    open: bool,
    range: Option<(Option<CalendarDate>, Option<CalendarDate>)>,
    view_month: Option<CalendarDate>,
}

thread_local! {
    static DATE_UI: RefCell<HashMap<String, DateUiState>> = RefCell::new(HashMap::new());
    static RANGE_UI: RefCell<HashMap<String, RangeUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `DatePicker` / `RangePicker` / `TimePicker` state caches (for tests).
pub fn clear_picker_state_cache() {
    DATE_UI.with(|m| m.borrow_mut().clear());
    RANGE_UI.with(|m| m.borrow_mut().clear());
    clear_time_picker_cache();
}

/// Pure-Rust calendar date (`YYYY-MM-DD`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self { Self { year, month, day } }
    pub const fn is_leap_year(year: i32) -> bool { (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) }
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 30,
        }
    }

    /// Day of week (`0 = Sunday .. 6 = Saturday`) via Sakamoto's algorithm.
    pub fn weekday(self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = self.year;
        let m = self.month.clamp(1, 12) as usize;
        if m < 3 { y -= 1; }
        ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + self.day as i32).rem_euclid(7)) as u8
    }

    pub fn format_iso(self) -> String { format!("{:04}-{:02}-{:02}", self.year, self.month, self.day) }

    pub fn add_months(self, delta: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u8;
        let day = self.day.min(Self::days_in_month(year, month));
        Self { year, month, day }
    }

    /// Adds signed `delta` days using exact proleptic Gregorian civil-day arithmetic.
    pub fn add_days(self, delta: i32) -> Self {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as u64;
        let m = self.month as u64;
        let d = self.day as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let z = era * 146_097 + doe as i64 - 719_468 + delta as i64;
        let z2 = z + 719_468;
        let era2 = z2.div_euclid(146_097);
        let doe2 = (z2 - era2 * 146_097) as u64;
        let yoe2 = (doe2 - doe2 / 1460 + doe2 / 36_524 - doe2 / 146_096) / 365;
        let y2 = yoe2 as i64 + era2 * 400;
        let doy2 = doe2 - (365 * yoe2 + yoe2 / 4 - yoe2 / 100);
        let mp = (5 * doy2 + 2) / 153;
        let day = (doy2 - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (y2 + if month <= 2 { 1 } else { 0 }) as i32;
        Self { year, month, day }
    }

    pub fn month_name(month: u8) -> &'static str {
        const NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        NAMES.get((month.saturating_sub(1) as usize).min(11)).copied().unwrap_or("Dec")
    }
}

pub(crate) fn picker_clear_btn(key: String, label: &'static str, on_press: rune::TxHandler, theme: &AntTheme) -> El {
    el().key(key).role("button").label(label)
        .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
        .on_press(on_press)
        .child(
            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme),
        )
}

pub(crate) fn style_picker_trigger(
    mut trigger: El,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
    on_toggle: Option<rune::TxHandler>,
) -> El {
    let (bg, border, accent, hover_bg) = field_colors(theme, variant, status, disabled);
    let hover_b = field_hover_border(theme, status);
    trigger = trigger.fill(bg).focusable(!disabled).keyboard_focus_only();
    match (variant, border) {
        (Variant::Underlined, Some(b)) => {
            trigger = trigger.border_sides([0.0, 0.0, 1.0, 0.0], if open && !disabled { accent } else { b }).border_layout();
            if !disabled { trigger = trigger.hover_border(hover_b); }
        }
        (Variant::Filled, Some(b)) => {
            trigger = trigger.border(1.0, if open && !disabled { accent } else { b }).border_layout();
            if !disabled { trigger = trigger.hover_fill(hover_bg); }
        }
        (Variant::Outlined, Some(b)) => {
            trigger = trigger.border(1.0, if open && !disabled { accent } else { b }).border_layout();
            if !disabled {
                trigger = trigger.hover_border(hover_b);
                if open { trigger = trigger.box_shadow(theme.focus_ring(accent)); }
            }
        }
        _ => {}
    }
    if disabled {
        trigger.disabled(true).cursor(Cursor::NotAllowed)
    } else {
        trigger = trigger.cursor(Cursor::Pointer);
        if let Some(t) = on_toggle { trigger = trigger.on_press(t); }
        trigger
    }
}

pub(crate) fn finish_picker_popup_at(
    mut popup: El,
    trigger_key: String,
    side: Side,
    theme: &AntTheme,
    on_close: Option<rune::TxHandler>,
) -> El {
    popup = popup
        .hit()
        .on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .transition(Transition::scale(0.96).combined(Transition::opacity()))
        .anchored_fit(trigger_key.clone(), side, rune::Align::Start, 4.0)
        .focus_return(trigger_key);
    if theme.dark { popup = popup.border(1.0, theme.color_border_secondary); }
    if let Some(cl) = on_close { popup = popup.on_escape_handler(cl); }
    theme.apply_shadow(popup, &theme.box_shadow_secondary)
}

pub(crate) fn finish_picker_popup(
    popup: El,
    trigger_key: String,
    theme: &AntTheme,
    on_close: Option<rune::TxHandler>,
) -> El {
    finish_picker_popup_at(popup, trigger_key, Side::Bottom, theme, on_close)
}

type DateChangeCb = Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, &mut Tx)>;
type DateViewCb = Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>;
type RangeChangeCb = Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, Option<CalendarDate>, &mut Tx)>;

/// Interactive `DatePicker` with month/year navigation, presets sidebar, `min_date`/`max_date`,
/// `need_confirm`, `extra_footer`, and uncontrolled fallback.
pub struct DatePicker {
    key: String,
    value: Option<CalendarDate>,
    view_month: CalendarDate,
    today: CalendarDate,
    open: Option<bool>,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Side,
    disabled: bool,
    allow_clear: bool,
    show_today: bool,
    need_confirm: bool,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    presets: Vec<(String, CalendarDate)>,
    extra_footer: Option<El>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<DateChangeCb>,
    on_view_change: Option<DateViewCb>,
}

impl DatePicker {
    pub fn new(key: impl Into<String>, value: Option<CalendarDate>, view_month: CalendarDate) -> Self {
        Self {
            key: key.into(), value, view_month, today: CalendarDate::new(2026, 12, 12),
            open: None, placeholder: "Select date".into(), size: None, variant: Variant::Outlined,
            status: None, placement: Side::Bottom, disabled: false, allow_clear: true,
            show_today: true, need_confirm: false, min_date: None, max_date: None,
            presets: Vec::new(), extra_footer: None, on_toggle: None, on_close: None,
            on_change: None, on_view_change: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self { self.today = today; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, side: Side) -> Self { self.placement = side; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn show_today(mut self, show: bool) -> Self { self.show_today = show; self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = confirm; self }
    pub fn min_date(mut self, min: CalendarDate) -> Self { self.min_date = Some(min); self }
    pub fn max_date(mut self, max: CalendarDate) -> Self { self.max_date = Some(max); self }
    pub fn presets(mut self, presets: Vec<(String, CalendarDate)>) -> Self { self.presets = presets; self }
    pub fn extra_footer(mut self, footer: El) -> Self { self.extra_footer = Some(footer); self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<CalendarDate>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }
    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_view_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let trigger_key = format!("{}/trigger", self.key);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let snap = DATE_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or_default());
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_val = if self.on_change.is_some() { self.value } else { snap.value.unwrap_or(self.value) };
        let shown_sel = if self.need_confirm && is_open { snap.pending.or(cur_val) } else { cur_val };
        let cur_view = if self.on_view_change.is_some() { self.view_month } else { snap.view_month.unwrap_or(self.view_month) };
        let label = cur_val.map(|d| d.format_iso());

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            DATE_UI.with(|m| {
                let mut map = m.borrow_mut();
                let st = map.entry(k_cl.clone()).or_default();
                st.open = false;
                st.pending = None;
            });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            Some(rune::TxHandler::from_erased(move |_, _| {
                DATE_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_tog.clone()).or_default();
                    st.open = !st.open;
                    if !st.open { st.pending = None; }
                });
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let user_change = self.on_change.clone();
        let emit_change: DateChangeCb = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_change {
                cb(s, d, tx);
            } else {
                DATE_UI.with(|m| { m.borrow_mut().entry(k_chg.clone()).or_default().value = Some(d); });
            }
        });

        let k_vw = self.key.clone();
        let user_view = self.on_view_change.clone();
        let emit_view: DateViewCb = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_view {
                cb(s, d, tx);
            } else {
                DATE_UI.with(|m| { m.borrow_mut().entry(k_vw.clone()).or_default().view_month = Some(d); });
            }
        });

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(is_open)
            .w_full().min_w(132.0).shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius)
            .child(
                text(label.clone().unwrap_or_else(|| self.placeholder.clone()))
                    .grow(1.0).truncate().font(font)
                    .color(if label.is_some() { fg } else { theme.color_text_placeholder }),
            );
        if self.allow_clear && !self.disabled && cur_val.is_some() {
            let chg_h = emit_change.clone();
            trigger = trigger.child(picker_clear_btn(
                format!("{}/clear", self.key),
                "Clear date",
                rune::TxHandler::from_erased(move |s, tx| chg_h(s, None, tx)),
                theme,
            ));
        }
        trigger = trigger.child(AntIcon::new(&crate::icons::CALENDAR).size(14.0).color(affix_c).build(theme));
        trigger = style_picker_trigger(trigger, theme, self.variant, self.status, self.disabled, is_open, toggle_handler);

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let day_pick: DateChangeCb = if self.need_confirm {
                let k_p = self.key.clone();
                Rc::new(move |_, d, _| {
                    DATE_UI.with(|m| { m.borrow_mut().entry(k_p.clone()).or_default().pending = d; });
                })
            } else {
                emit_change.clone()
            };
            let confirm_handler = self.need_confirm.then(|| {
                let chg = emit_change.clone();
                let cl = close_handler.clone();
                let k_ok = self.key.clone();
                let fallback = shown_sel;
                rune::TxHandler::from_erased(move |mut s, tx| {
                    let chosen = DATE_UI.with(|m| m.borrow().get(&k_ok).and_then(|st| st.pending)).or(fallback);
                    chg(s.reborrow(), chosen, tx);
                    cl.call(s, tx);
                })
            });

            let panel = build_calendar_panel(CalendarPanelOpts {
                key: &self.key,
                view_month: cur_view,
                nav_base_month: cur_view,
                selected_start: shown_sel,
                selected_end: None,
                today: self.today,
                min_date: self.min_date,
                max_date: self.max_date,
                show_today: self.show_today,
                need_confirm: self.need_confirm,
                extra_footer: self.extra_footer,
                theme,
                on_view_change: Some(emit_view.clone()),
                on_pick: Some(day_pick),
                on_today_pick: Some(emit_change.clone()),
                on_confirm: confirm_handler,
                on_close: (!self.need_confirm).then(|| close_handler.clone()),
                on_today_close: Some(close_handler.clone()),
            });

            let popup_body = if self.presets.is_empty() {
                panel
            } else {
                let rail = build_date_presets_rail(
                    &self.key, &self.presets, emit_change, emit_view, close_handler.clone(), theme,
                );
                row().key(format!("{}/popup", self.key)).gap(0.0).child(rail).child(panel)
            };
            layer.push_popup(finish_picker_popup_at(popup_body, trigger_key, self.placement, theme, Some(close_handler)));
        }
        trigger
    }
}

/// Dual-date `RangePicker` (`Start Date → End Date`) with 2-month side-by-side popup, presets sidebar,
/// `min_date`/`max_date`, `allow_clear`, and uncontrolled fallback.
pub struct RangePicker {
    key: String,
    start: Option<CalendarDate>,
    end: Option<CalendarDate>,
    view_month: CalendarDate,
    open: Option<bool>,
    placeholder_start: String,
    placeholder_end: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Side,
    disabled: bool,
    allow_clear: bool,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    presets: Vec<(String, CalendarDate, CalendarDate)>,
    extra_footer: Option<El>,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_range_change: Option<RangeChangeCb>,
    on_clear: Option<rune::TxHandler>,
    on_view_change: Option<DateViewCb>,
}

impl RangePicker {
    pub fn new(
        key: impl Into<String>,
        start: Option<CalendarDate>,
        end: Option<CalendarDate>,
        view_month: CalendarDate,
    ) -> Self {
        Self {
            key: key.into(), start, end, view_month, open: None,
            placeholder_start: "Start date".into(), placeholder_end: "End date".into(),
            size: None, variant: Variant::Outlined, status: None, placement: Side::Bottom,
            disabled: false, allow_clear: true, min_date: None, max_date: None,
            presets: Vec::new(), extra_footer: None, on_toggle: None, on_close: None,
            on_pick: None, on_range_change: None, on_clear: None, on_view_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn placeholders(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.placeholder_start = start.into();
        self.placeholder_end = end.into();
        self
    }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, side: Side) -> Self { self.placement = side; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn min_date(mut self, min: CalendarDate) -> Self { self.min_date = Some(min); self }
    pub fn max_date(mut self, max: CalendarDate) -> Self { self.max_date = Some(max); self }
    pub fn presets(mut self, presets: Vec<(String, CalendarDate, CalendarDate)>) -> Self {
        self.presets = presets;
        self
    }
    pub fn extra_footer(mut self, footer: El) -> Self { self.extra_footer = Some(footer); self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }
    pub fn on_range_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<CalendarDate>, Option<CalendarDate>, &mut Tx) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(move |s: rune::StateAccess<'_>, a, b, tx| {
            f(s.downcast::<S>(), a, b, tx);
        }));
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_view_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let trigger_key = format!("{}/trigger", self.key);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let controlled_val = self.on_pick.is_some() || self.on_range_change.is_some();
        let snap = RANGE_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or_default());
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let (cur_start, cur_end) = if controlled_val {
            (self.start, self.end)
        } else {
            snap.range.unwrap_or((self.start, self.end))
        };
        let cur_view = if self.on_view_change.is_some() { self.view_month } else { snap.view_month.unwrap_or(self.view_month) };
        let s_txt = cur_start.map_or_else(|| self.placeholder_start.clone(), |d| d.format_iso());
        let e_txt = cur_end.map_or_else(|| self.placeholder_end.clone(), |d| d.format_iso());

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            RANGE_UI.with(|m| { m.borrow_mut().entry(k_cl.clone()).or_default().open = false; });
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            Some(rune::TxHandler::from_erased(move |_, _| {
                RANGE_UI.with(|m| {
                    let mut map = m.borrow_mut();
                    let st = map.entry(k_tog.clone()).or_default();
                    st.open = !st.open;
                });
            }))
        } else {
            None
        };

        let k_rc = self.key.clone();
        let user_rc = self.on_range_change.clone();
        let user_pk = self.on_pick.clone();
        let emit_range: RangeChangeCb = Rc::new(move |mut s, a, b, tx| {
            if let Some(cb) = &user_rc {
                cb(s, a, b, tx);
            } else if let Some(pk) = &user_pk {
                if let Some(da) = a { pk(s.reborrow(), da, tx); }
                if let Some(db) = b { pk(s, db, tx); }
            } else {
                RANGE_UI.with(|m| { m.borrow_mut().entry(k_rc.clone()).or_default().range = Some((a, b)); });
            }
        });

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label("Select date range").expanded(is_open)
            .w_full().min_w(216.0).shrink().h(h).px(field_pad_x(size)).gap(8.0).center_y().radius(radius)
            .child(text(s_txt).grow(1.0).truncate().font(font).color(if cur_start.is_some() { fg } else { theme.color_text_placeholder }))
            .child(AntIcon::new(&crate::icons::ARROW_RIGHT).size(12.0).color(theme.color_text_quaternary).build(theme))
            .child(text(e_txt).grow(1.0).truncate().font(font).color(if cur_end.is_some() { fg } else { theme.color_text_placeholder }));
        if self.allow_clear && !self.disabled && (cur_start.is_some() || cur_end.is_some()) {
            let clear_h = if let Some(cb) = self.on_clear.take() {
                Some(cb)
            } else if let Some(rc) = self.on_range_change.clone() {
                Some(rune::TxHandler::from_erased(move |s, tx| rc(s, None, None, tx)))
            } else if !controlled_val {
                let k_clr = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    RANGE_UI.with(|m| { m.borrow_mut().entry(k_clr.clone()).or_default().range = Some((None, None)); });
                }))
            } else {
                None
            };
            if let Some(ch) = clear_h {
                trigger = trigger.child(picker_clear_btn(format!("{}/clear", self.key), "Clear date range", ch, theme));
            }
        }
        trigger = trigger.child(AntIcon::new(&crate::icons::CALENDAR).size(14.0).color(affix_c).build(theme));
        trigger = style_picker_trigger(trigger, theme, self.variant, self.status, self.disabled, is_open, toggle_handler);

        if is_open {
            layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let next_month = cur_view.add_months(1);
            let k_pk = self.key.clone();
            let user_pick = self.on_pick.clone();
            let user_rc_pk = self.on_range_change.clone();
            let emit_pick: DateChangeCb = Rc::new(move |s, d, tx| {
                let Some(date) = d else { return; };
                if let Some(p) = &user_pick {
                    p(s, date, tx);
                } else if let Some(rc) = &user_rc_pk {
                    let (na, nb) = if cur_start.is_none() || cur_end.is_some() {
                        (Some(date), None)
                    } else if let Some(start) = cur_start && date < start {
                        (Some(date), Some(start))
                    } else {
                        (cur_start, Some(date))
                    };
                    rc(s, na, nb, tx);
                } else {
                    RANGE_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let st = map.entry(k_pk.clone()).or_default();
                        let (a, b) = st.range.unwrap_or((cur_start, cur_end));
                        st.range = Some(if a.is_none() || b.is_some() {
                            (Some(date), None)
                        } else if let Some(start) = a && date < start {
                            (Some(date), Some(start))
                        } else {
                            (a, Some(date))
                        });
                    });
                }
            });

            let k_vw = self.key.clone();
            let user_view = self.on_view_change.clone();
            let emit_view: DateViewCb = Rc::new(move |s, d, tx| {
                if let Some(cb) = &user_view {
                    cb(s, d, tx);
                } else {
                    RANGE_UI.with(|m| { m.borrow_mut().entry(k_vw.clone()).or_default().view_month = Some(d); });
                }
            });

            let close_after_second = (cur_start.is_some() && cur_end.is_none()).then(|| close_handler.clone());
            let today = CalendarDate::new(2026, 12, 12);
            let left_p = build_calendar_panel(CalendarPanelOpts {
                key: &format!("{}-l", self.key),
                view_month: cur_view,
                nav_base_month: cur_view,
                selected_start: cur_start,
                selected_end: cur_end,
                today,
                min_date: self.min_date,
                max_date: self.max_date,
                show_today: false,
                need_confirm: false,
                extra_footer: None,
                theme,
                on_view_change: Some(emit_view.clone()),
                on_pick: Some(emit_pick.clone()),
                on_today_pick: None,
                on_confirm: None,
                on_close: close_after_second.clone(),
                on_today_close: None,
            });
            let right_p = build_calendar_panel(CalendarPanelOpts {
                key: &format!("{}-r", self.key),
                view_month: next_month,
                nav_base_month: cur_view,
                selected_start: cur_start,
                selected_end: cur_end,
                today,
                min_date: self.min_date,
                max_date: self.max_date,
                show_today: false,
                need_confirm: false,
                extra_footer: None,
                theme,
                on_view_change: Some(emit_view.clone()),
                on_pick: Some(emit_pick),
                on_today_pick: None,
                on_confirm: None,
                on_close: close_after_second,
                on_today_close: None,
            });
            let mut panels = row().gap(0.0).child(left_p).child(el().w(1.0).h_full().fill(theme.color_split)).child(right_p);
            if !self.presets.is_empty() {
                let rail = build_range_presets_rail(
                    &self.key, &self.presets, emit_range, emit_view, close_handler.clone(), theme,
                );
                panels = row().gap(0.0).child(rail).child(panels);
            }
            let popup = if let Some(extra) = self.extra_footer {
                rune::col()
                    .key(format!("{}/popup", self.key))
                    .child(panels)
                    .child(
                        row().w_full().px(12.0).py(8.0)
                            .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout()
                            .child(extra),
                    )
            } else {
                panels.key(format!("{}/popup", self.key))
            };
            layer.push_popup(finish_picker_popup_at(popup, trigger_key, self.placement, theme, Some(close_handler)));
        }
        trigger
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_date_leap_years_weekdays_and_add_days() {
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2026));
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
        assert_eq!(CalendarDate::new(2026, 12, 12).weekday(), 6);
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(1), CalendarDate::new(2027, 1, 12));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(12), CalendarDate::new(2027, 12, 12));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_days(-7), CalendarDate::new(2026, 12, 5));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_days(-12), CalendarDate::new(2026, 11, 30));
        assert_eq!(CalendarDate::new(2024, 2, 28).add_days(1), CalendarDate::new(2024, 2, 29));
        assert_eq!(CalendarDate::new(2024, 2, 28).add_days(2), CalendarDate::new(2024, 3, 1));
    }
}
