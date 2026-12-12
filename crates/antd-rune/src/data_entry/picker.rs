//! Ant Design `DatePicker`, `RangePicker`, `TimePicker`, and pure-Rust `CalendarDate` math (`Data Entry`).

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Transition, Tx, col, el, row, text};

use crate::data_entry::input::{
    field_affix_color, field_colors, field_hover_border, field_pad_x, field_radius, field_text_color,
};
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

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

    pub fn month_name(month: u8) -> &'static str {
        const NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        NAMES.get((month.saturating_sub(1) as usize).min(11)).copied().unwrap_or("Dec")
    }
}

fn style_picker_trigger(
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

fn finish_picker_popup(mut popup: El, trigger_key: String, theme: &AntTheme, on_close: Option<rune::TxHandler>) -> El {
    popup = popup
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .transition(Transition::scale(0.96).combined(Transition::opacity()))
        .anchored_fit(trigger_key, rune::Side::Bottom, rune::Align::Start, 4.0);
    if theme.dark { popup = popup.border(1.0, theme.color_border_secondary); }
    if let Some(cl) = on_close { popup = popup.on_escape_handler(cl); }
    theme.apply_shadow(popup, &theme.box_shadow_secondary)
}

/// Interactive `DatePicker` with month/year navigation and floating calendar grid.
pub struct DatePicker {
    key: String,
    value: Option<CalendarDate>,
    view_month: CalendarDate,
    today: CalendarDate,
    open: bool,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, &mut Tx)>>,
    on_view_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
}

impl DatePicker {
    pub fn new(key: impl Into<String>, value: Option<CalendarDate>, view_month: CalendarDate) -> Self {
        Self {
            key: key.into(), value, view_month, today: CalendarDate::new(2026, 12, 12),
            open: false, placeholder: "Select date".into(), size: None, variant: Variant::Outlined,
            status: None, disabled: false, allow_clear: true, on_toggle: None, on_close: None,
            on_change: None, on_view_change: None,
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self { self.today = today; self }
    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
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

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let trigger_key = format!("{}/trigger", self.key);
        let label = self.value.map(|d| d.format_iso());

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(self.open)
            .w_full().min_w(132.0).shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius)
            .child(
                text(label.clone().unwrap_or_else(|| self.placeholder.clone()))
                    .grow(1.0).truncate().font(font)
                    .color(if label.is_some() { fg } else { theme.color_text_placeholder }),
            );
        if self.allow_clear && !self.disabled && self.value.is_some() {
            if let Some(chg_h) = self.on_change.clone() {
                trigger = trigger.child(
                    el().key(format!("{}/clear", self.key)).role("button").label("Clear date")
                        .w(16.0).h(16.0).center().cursor(Cursor::Pointer).hover_group_pointer().keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| chg_h(s, None, tx)))
                        .child(
                            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                                .size(12.0).color(theme.color_text_quaternary).group_color(theme.color_text_tertiary).build(theme),
                        ),
                );
            }
        }
        trigger = trigger.child(AntIcon::new(&crate::icons::CALENDAR).size(14.0).color(affix_c).build(theme));
        trigger = style_picker_trigger(trigger, theme, self.variant, self.status, self.disabled, self.open, self.on_toggle);

        if self.open && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let panel = build_calendar_panel(
                &self.key, self.view_month, self.view_month, self.value, None, self.today,
                true, theme, self.on_view_change, self.on_change, self.on_close.clone(),
            );
            layer.push_popup(finish_picker_popup(panel, trigger_key, theme, self.on_close));
        }
        trigger
    }
}

/// Dual-date `RangePicker` (`Start Date → End Date`) with 2-month side-by-side popup.
pub struct RangePicker {
    key: String,
    start: Option<CalendarDate>,
    end: Option<CalendarDate>,
    view_month: CalendarDate,
    open: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_view_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
}

impl RangePicker {
    pub fn new(
        key: impl Into<String>,
        start: Option<CalendarDate>,
        end: Option<CalendarDate>,
        view_month: CalendarDate,
    ) -> Self {
        Self {
            key: key.into(), start, end, view_month, open: false, size: None, variant: Variant::Outlined,
            status: None, disabled: false, on_toggle: None, on_close: None, on_pick: None, on_view_change: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }
    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_view_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx))); self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let trigger_key = format!("{}/trigger", self.key);
        let s_txt = self.start.map_or_else(|| "Start date".into(), |d| d.format_iso());
        let e_txt = self.end.map_or_else(|| "End date".into(), |d| d.format_iso());

        let trigger = row()
            .key(trigger_key.clone()).role("combobox").label("Select date range").expanded(self.open)
            .w_full().min_w(216.0).shrink().h(h).px(field_pad_x(size)).gap(8.0).center_y().radius(radius)
            .child(text(s_txt).grow(1.0).truncate().font(font).color(if self.start.is_some() { fg } else { theme.color_text_placeholder }))
            .child(AntIcon::new(&crate::icons::ARROW_RIGHT).size(12.0).color(theme.color_text_quaternary).build(theme))
            .child(text(e_txt).grow(1.0).truncate().font(font).color(if self.end.is_some() { fg } else { theme.color_text_placeholder }))
            .child(AntIcon::new(&crate::icons::CALENDAR).size(14.0).color(affix_c).build(theme));
        let trigger = style_picker_trigger(trigger, theme, self.variant, self.status, self.disabled, self.open, self.on_toggle);

        if self.open && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let next_month = self.view_month.add_months(1);
            let on_pick_l = self.on_pick.clone().map(|p| {
                Rc::new(move |s: rune::StateAccess<'_>, d: Option<CalendarDate>, tx: &mut Tx| {
                    if let Some(date) = d { p(s, date, tx); }
                }) as Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, &mut Tx)>
            });
            let close_after_second = (self.start.is_some() && self.end.is_none()).then(|| self.on_close.clone()).flatten();
            let today = CalendarDate::new(2026, 12, 12);
            let left_p = build_calendar_panel(
                &format!("{}-l", self.key), self.view_month, self.view_month, self.start, self.end,
                today, false, theme, self.on_view_change.clone(), on_pick_l.clone(), close_after_second.clone(),
            );
            let right_p = build_calendar_panel(
                &format!("{}-r", self.key), next_month, self.view_month, self.start, self.end,
                today, false, theme, self.on_view_change, on_pick_l, close_after_second,
            );
            let popup = row()
                .key(format!("{}/popup", self.key)).gap(0.0)
                .child(left_p).child(el().w(1.0).h_full().fill(theme.color_split)).child(right_p);
            layer.push_popup(finish_picker_popup(popup, trigger_key, theme, self.on_close));
        }
        trigger
    }
}

#[allow(clippy::too_many_arguments)]
fn build_calendar_panel(
    key: &str,
    view_month: CalendarDate,
    nav_base_month: CalendarDate,
    selected_start: Option<CalendarDate>,
    selected_end: Option<CalendarDate>,
    today: CalendarDate,
    show_today: bool,
    theme: &AntTheme,
    on_view_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
) -> El {
    let nav_btn = |sub: &str, lbl: &str, glyph: &'static rune::Icon, delta_months: i32| {
        let mut b = el()
            .key(format!("{key}/{sub}")).role("button").label(lbl.to_owned())
            .w(24.0).h(24.0).center().radius(theme.border_radius_sm)
            .hover_group_pointer().hover_fill(theme.color_fill_tertiary).cursor(Cursor::Pointer).keyboard_focus_only()
            .child(AntIcon::new(glyph).size(11.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme));
        if let Some(vh) = on_view_change.clone() {
            let target = nav_base_month.add_months(delta_months);
            b = b.on_press(rune::TxHandler::from_erased(move |s, tx| vh(s, target, tx)));
        }
        b
    };

    let header = row()
        .w_full().h(40.0).px(8.0).center_y().justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split).border_layout()
        .child(row().gap(2.0).child(nav_btn("py", "Previous year", &crate::icons::DOUBLE_LEFT, -12)).child(nav_btn("pm", "Previous month", &crate::icons::LEFT, -1)))
        .child(text(format!("{} {}", CalendarDate::month_name(view_month.month), view_month.year)).font(theme.font_strong()).color(theme.color_text))
        .child(row().gap(2.0).child(nav_btn("nm", "Next month", &crate::icons::RIGHT, 1)).child(nav_btn("ny", "Next year", &crate::icons::DOUBLE_RIGHT, 12)));

    let week_hdr = row().w_full().children(
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| el().w(36.0).h(28.0).center().child(text(d).font(theme.font_sm()).color(theme.color_text))),
    );
    let range_bounds = match (selected_start, selected_end) {
        (Some(a), Some(b)) => Some(if a <= b { (a, b) } else { (b, a) }),
        _ => None,
    };

    let first_wd = CalendarDate::new(view_month.year, view_month.month, 1).weekday() as usize;
    let dim = CalendarDate::days_in_month(view_month.year, view_month.month) as usize;
    let prev_m = view_month.add_months(-1);
    let prev_dim = CalendarDate::days_in_month(prev_m.year, prev_m.month) as usize;
    let mut grid = col().w_full().gap(0.0);

    for wk in 0..6 {
        let mut wk_row = row().w_full().gap(0.0);
        for wd in 0..7 {
            let cell_idx = wk * 7 + wd;
            if cell_idx < first_wd || cell_idx - first_wd >= dim {
                let d_num = if cell_idx < first_wd { prev_dim - (first_wd - 1 - cell_idx) } else { (cell_idx - first_wd - dim) + 1 };
                wk_row = wk_row.child(
                    el().w(36.0).h(30.0).center().child(text(d_num.to_string()).font(theme.font_base()).color(theme.color_text_disabled)),
                );
            } else {
                let day = (cell_idx - first_wd + 1) as u8;
                let d = CalendarDate::new(view_month.year, view_month.month, day);
                let is_sel = selected_start == Some(d) || selected_end == Some(d);
                let in_range = range_bounds.is_some_and(|(lo, hi)| lo < d && d < hi);
                let is_today = d == today;

                let mut badge = el()
                    .w(24.0).h(24.0).center().radius(theme.border_radius_sm)
                    .fill(if is_sel { theme.primary.base } else { Color::TRANSPARENT })
                    .hover_fill(if is_sel { theme.primary.hover } else if in_range { theme.primary.bg_hover } else { theme.color_fill_tertiary })
                    .child(text(day.to_string()).font(theme.font_base()).color(
                        if is_sel { theme.color_text_light_solid } else if is_today { theme.primary.base } else { theme.color_text },
                    ));
                if is_today && !is_sel { badge = badge.border(1.0, theme.primary.base).border_layout(); }

                let mut cell = el()
                    .key(format!("{key}/d-{day}")).role("button").label(d.format_iso())
                    .w(36.0).h(30.0).center().cursor(Cursor::Pointer).keyboard_focus_only();
                if in_range {
                    cell = cell.child(el().pin(Some(0.0), Some(3.0), Some(0.0), Some(3.0)).fill(theme.primary.bg));
                } else if let Some((lo, hi)) = range_bounds {
                    if lo < hi && d == lo {
                        cell = cell.child(el().pin(Some(18.0), Some(3.0), Some(0.0), Some(3.0)).fill(theme.primary.bg));
                    } else if lo < hi && d == hi {
                        cell = cell.child(el().pin(Some(0.0), Some(3.0), Some(18.0), Some(3.0)).fill(theme.primary.bg));
                    }
                }
                cell = cell.child(badge);
                if let Some(pick) = on_pick.clone() {
                    let cl = on_close.clone();
                    cell = cell.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                        pick(s.reborrow(), Some(d), tx);
                        if let Some(c) = &cl { c.call(s, tx); }
                    }));
                }
                wk_row = wk_row.child(cell);
            }
        }
        grid = grid.child(wk_row);
    }

    let body = col().w_full().px(14.0).py(8.0).gap(2.0).child(week_hdr).child(grid);
    let mut panel = col().key(format!("{key}/panel")).w(280.0).child(header).child(body);
    if show_today {
        let mut today_btn = el()
            .key(format!("{key}/today")).role("button").label("Today").py(4.0).px(8.0)
            .radius(theme.border_radius_sm).hover_group_pointer().cursor(Cursor::Pointer).keyboard_focus_only()
            .child(text("Today").font(theme.font_base()).color(theme.primary.base).group_color(theme.primary.hover));
        if on_pick.is_some() || on_view_change.is_some() || on_close.is_some() {
            today_btn = today_btn.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                if let Some(vh) = &on_view_change { vh(s.reborrow(), today, tx); }
                if let Some(pick) = &on_pick { pick(s.reborrow(), Some(today), tx); }
                if let Some(c) = &on_close { c.call(s, tx); }
            }));
        }
        panel = panel.child(
            row().w_full().h(38.0).center().border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout().child(today_btn),
        );
    }
    panel
}

/// Pure-Rust `HH:MM:SS` value for `TimePicker`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
}

/// `TimePicker`: `HH:mm:ss` (or 2-column `HH:mm`) trigger + scrollable column popup with `"Now"` / `"OK"` footer.
pub struct TimePicker {
    key: String,
    value: Option<TimeValue>,
    now: TimeValue,
    open: bool,
    show_seconds: bool,
    placeholder: String,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, TimeValue, &mut Tx)>>,
}

impl TimePicker {
    pub fn new(key: impl Into<String>, value: Option<TimeValue>) -> Self {
        Self {
            key: key.into(), value, now: TimeValue::new(12, 0, 0), open: false, show_seconds: true,
            placeholder: "Select time".into(), size: None, variant: Variant::Outlined, status: None,
            disabled: false, on_toggle: None, on_close: None, on_change: None,
        }
    }

    pub fn now(mut self, now: TimeValue) -> Self { self.now = now; self }
    pub fn open(mut self, open: bool) -> Self { self.open = open; self }
    pub fn show_seconds(mut self, show: bool) -> Self { self.show_seconds = show; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = ph.into(); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f)); self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);
        let cur = self.value.unwrap_or_default();
        let trigger_key = format!("{}/trigger", self.key);
        let formatted = self.value.map(|v| if self.show_seconds { v.format_hms() } else { v.format_hm() });

        let trigger = row()
            .key(trigger_key.clone()).role("combobox").label(self.placeholder.clone()).expanded(self.open)
            .w_full().min_w(132.0).shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius)
            .child(
                text(formatted.unwrap_or_else(|| self.placeholder.clone()))
                    .grow(1.0).truncate().font(font)
                    .color(if self.value.is_some() { fg } else { theme.color_text_placeholder }),
            )
            .child(AntIcon::new(&crate::icons::CLOCK_CIRCLE).size(14.0).color(affix_c).build(theme));
        let trigger = style_picker_trigger(trigger, theme, self.variant, self.status, self.disabled, self.open, self.on_toggle);

        if self.open && !self.disabled {
            if let Some(close_h) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_h));
            }
            let col_h = 360.0;
            let make_col = |sub: &str, count: u8, active: u8, kind: u8| {
                let mut list = col()
                    .key(format!("{}/{sub}", self.key)).w(56.0).h(col_h).padding(4.0).gap(0.0)
                    .scroll(ScrollSpec { stick_bottom: false });
                for n in 0..count {
                    let sel = n == active;
                    let next = match kind {
                        0 => TimeValue::new(n, cur.minute, cur.second),
                        1 => TimeValue::new(cur.hour, n, cur.second),
                        _ => TimeValue::new(cur.hour, cur.minute, n),
                    };
                    let mut cell = el()
                        .key(format!("{}/{sub}-{n}", self.key)).role("button").label(format!("{sub} {n:02}"))
                        .w_full().h(22.0).center().radius(theme.border_radius_sm)
                        .fill(if sel { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if sel { theme.primary.bg } else { theme.color_fill_tertiary })
                        .cursor(Cursor::Pointer).keyboard_focus_only()
                        .child(
                            text(format!("{n:02}"))
                                .font(if sel { theme.font_strong() } else { theme.font_base() })
                                .color(if sel { theme.primary.base } else { theme.color_text }),
                        );
                    if let Some(cb) = self.on_change.clone() {
                        cell = cell.on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, next, tx)));
                    }
                    list = list.child(cell);
                }
                list
            };

            let mut cols = row()
                .child(make_col("hr", 24, cur.hour, 0))
                .child(el().w(1.0).h(col_h).fill(theme.color_split))
                .child(make_col("min", 60, cur.minute, 1));
            if self.show_seconds {
                cols = cols.child(el().w(1.0).h(col_h).fill(theme.color_split)).child(make_col("sec", 60, cur.second, 2));
            }

            let now_val = self.now;
            let mut now_btn = el()
                .key(format!("{}/now", self.key)).role("button").label("Now").px(6.0).h(24.0).center()
                .radius(theme.border_radius_sm).hover_group_pointer().cursor(Cursor::Pointer).keyboard_focus_only()
                .child(text("Now").font(theme.font_base()).color(theme.primary.base).group_color(theme.primary.hover));
            if self.on_change.is_some() || self.on_close.is_some() {
                let (chg_now, cl_now) = (self.on_change.clone(), self.on_close.clone());
                now_btn = now_btn.on_press(rune::TxHandler::from_erased(move |mut s, tx| {
                    if let Some(cb) = &chg_now { cb(s.reborrow(), now_val, tx); }
                    if let Some(cl) = &cl_now { cl.call(s, tx); }
                }));
            }

            let mut ok_btn = el()
                .key(format!("{}/ok", self.key)).role("button").label("OK").px(8.0).h(24.0).center()
                .radius(theme.border_radius_sm).fill(theme.primary.base).hover_fill(theme.primary.hover)
                .press_fill(theme.primary.active).cursor(Cursor::Pointer).keyboard_focus_only()
                .child(text("OK").font(theme.font_sm()).color(theme.components.button_primary_color));
            if let Some(cl) = self.on_close.clone() { ok_btn = ok_btn.on_press(cl); }

            let popup = col().key(format!("{}/popup", self.key)).child(cols).child(
                row().w_full().px(12.0).py(6.0).center_y().justify_between()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout()
                    .child(now_btn).child(ok_btn),
            );
            layer.push_popup(finish_picker_popup(popup, trigger_key, theme, self.on_close));
        }
        trigger
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_date_leap_years_and_weekdays() {
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2026));
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
        assert_eq!(CalendarDate::new(2026, 12, 12).weekday(), 6);
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(1), CalendarDate::new(2027, 1, 12));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(12), CalendarDate::new(2027, 12, 12));
    }
}
