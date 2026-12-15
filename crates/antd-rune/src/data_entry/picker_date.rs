//! Calendar date math, pattern formatting/parsing, picker modes, semantic styles, and shared callbacks
//! for `DatePicker`, `RangePicker`, `DatePanel`, and `RangePanel`.

use std::rc::Rc;

use rune::{Color, El, Tx};

use crate::data_entry::time_picker::TimeValue;
use crate::locale::DatePickerLocale;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

/// Ant Design picker granularity mode (`date`, `week`, `month`, `quarter`, `year`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PickerMode {
    #[default]
    Date,
    Week,
    Month,
    Quarter,
    Year,
}

impl PickerMode {
    pub const fn as_panel_mode(self) -> PickerPanelMode {
        match self {
            Self::Date => PickerPanelMode::Date,
            Self::Week => PickerPanelMode::Week,
            Self::Month => PickerPanelMode::Month,
            Self::Quarter => PickerPanelMode::Quarter,
            Self::Year => PickerPanelMode::Year,
        }
    }

    pub const fn default_placeholder(self) -> &'static str {
        match self {
            Self::Date => "Select date",
            Self::Week => "Select week",
            Self::Month => "Select month",
            Self::Quarter => "Select quarter",
            Self::Year => "Select year",
        }
    }

    pub const fn default_range_placeholders(self) -> (&'static str, &'static str) {
        match self {
            Self::Date => ("Start date", "End date"),
            Self::Week => ("Start week", "End week"),
            Self::Month => ("Start month", "End month"),
            Self::Quarter => ("Start quarter", "End quarter"),
            Self::Year => ("Start year", "End year"),
        }
    }

    pub fn localized_placeholder(self, loc: &DatePickerLocale) -> &str {
        match self {
            Self::Date => &loc.placeholder,
            Self::Week => &loc.week_placeholder,
            Self::Month => &loc.month_placeholder,
            Self::Quarter => &loc.quarter_placeholder,
            Self::Year => &loc.year_placeholder,
        }
    }

    pub fn localized_range_placeholders(self, loc: &DatePickerLocale) -> (&str, &str) {
        match self {
            Self::Date => (&loc.range_placeholder_start, &loc.range_placeholder_end),
            Self::Week => (&loc.range_week_placeholder_start, &loc.range_week_placeholder_end),
            Self::Month => (&loc.range_month_placeholder_start, &loc.range_month_placeholder_end),
            Self::Quarter => (&loc.range_quarter_placeholder_start, &loc.range_quarter_placeholder_end),
            Self::Year => (&loc.range_year_placeholder_start, &loc.range_year_placeholder_end),
        }
    }

    pub fn default_format(self, show_time: bool, show_seconds: bool, buddhist: bool) -> String {
        let yr = if buddhist { "BBBB" } else { "YYYY" };
        match self {
            Self::Date if show_time => {
                if show_seconds {
                    format!("{yr}-MM-DD HH:mm:ss")
                } else {
                    format!("{yr}-MM-DD HH:mm")
                }
            }
            Self::Date => format!("{yr}-MM-DD"),
            Self::Week => format!("{yr}-wo"),
            Self::Month => format!("{yr}-MM"),
            Self::Quarter => format!("{yr}-[Q]Q"),
            Self::Year => yr.to_owned(),
        }
    }
}

/// Active view mode inside a calendar popup panel (`date`, `week`, `month`, `quarter`, `year`, `decade`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PickerPanelMode {
    #[default]
    Date,
    Week,
    Month,
    Quarter,
    Year,
    Decade,
}

/// Active endpoint when selecting in `RangePicker` or resolving `disabled_time`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RangePart {
    #[default]
    Start,
    End,
}

/// Configuration for integrated time selection in `DatePicker::show_time_config` / `RangePicker`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowTimeConfig {
    pub show_seconds: bool,
    pub format: Option<String>,
    pub default_open_value: Option<TimeValue>,
    pub default_range_open_values: Option<(TimeValue, TimeValue)>,
    pub hide_disabled_options: bool,
}

impl Default for ShowTimeConfig {
    fn default() -> Self {
        Self {
            show_seconds: true,
            format: None,
            default_open_value: None,
            default_range_open_values: None,
            hide_disabled_options: false,
        }
    }
}

impl ShowTimeConfig {
    pub fn hms() -> Self {
        Self::default()
    }

    pub fn hm() -> Self {
        Self {
            show_seconds: false,
            format: Some("HH:mm".into()),
            ..Self::default()
        }
    }

    pub fn format(mut self, fmt: impl Into<String>) -> Self {
        let f = fmt.into();
        self.show_seconds = f.contains('s');
        self.format = Some(f);
        self
    }

    pub fn default_open_value(mut self, time: TimeValue) -> Self {
        self.default_open_value = Some(time);
        self
    }

    pub fn default_range_open_values(mut self, start: TimeValue, end: TimeValue) -> Self {
        self.default_range_open_values = Some((start, end));
        self
    }

    pub fn hide_disabled_options(mut self, hide: bool) -> Self {
        self.hide_disabled_options = hide;
        self
    }
}

/// Disabled hour/minute/second sets returned by `disabled_time`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DisabledTime {
    pub hours: Vec<u8>,
    pub minutes: Vec<u8>,
    pub seconds: Vec<u8>,
}

impl DisabledTime {
    pub fn is_hour_disabled(&self, h: u8) -> bool {
        self.hours.contains(&h)
    }

    pub fn is_minute_disabled(&self, m: u8) -> bool {
        self.minutes.contains(&m)
    }

    pub fn is_second_disabled(&self, s: u8) -> bool {
        self.seconds.contains(&s)
    }
}

/// Context passed into `disabled_date(current, info)` (Ant Design `info.from` & `info.type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisabledDateInfo {
    pub from: Option<CalendarDate>,
    pub mode: PickerPanelMode,
}

/// Cell state metadata passed into `cell_render(date, info, origin_node, theme)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PickerCellInfo {
    pub mode: PickerPanelMode,
    pub today: bool,
    pub selected: bool,
    pub in_view: bool,
    pub disabled: bool,
    pub in_range: bool,
}

/// Snapshot passed to `styles_fn` for `DatePicker` / `RangePicker`.
#[derive(Clone, Copy, Debug)]
pub struct PickerStyleInfo {
    pub size: ComponentSize,
    pub variant: Variant,
    pub status: Option<ValidateStatus>,
    pub disabled: bool,
    pub open: bool,
    pub multiple: bool,
}

/// Semantic style overrides for the floating calendar popup container & slots.
#[derive(Clone, Default)]
pub struct PickerPopupStyles {
    pub container_border_color: Option<Color>,
    pub container_border_width: Option<f32>,
    pub container_radius: Option<f32>,
    pub container_bg: Option<Color>,
    pub header_bg: Option<Color>,
    pub body_bg: Option<Color>,
    pub footer_bg: Option<Color>,
    pub item_radius: Option<f32>,
}

impl PickerPopupStyles {
    pub fn container_border_color(mut self, c: Color) -> Self { self.container_border_color = Some(c); self }
    pub fn container_border_width(mut self, w: f32) -> Self { self.container_border_width = Some(w); self }
    pub fn container_radius(mut self, r: f32) -> Self { self.container_radius = Some(r); self }
    pub fn container_bg(mut self, c: Color) -> Self { self.container_bg = Some(c); self }
    pub fn header_bg(mut self, c: Color) -> Self { self.header_bg = Some(c); self }
    pub fn body_bg(mut self, c: Color) -> Self { self.body_bg = Some(c); self }
    pub fn footer_bg(mut self, c: Color) -> Self { self.footer_bg = Some(c); self }
    pub fn item_radius(mut self, r: f32) -> Self { self.item_radius = Some(r); self }
}

/// Semantic style overrides for `DatePicker` / `RangePicker` (`root`, `input`, `prefix`, `suffix`, `popup`).
#[derive(Clone, Default)]
pub struct PickerStyles {
    pub root_border_color: Option<Color>,
    pub root_bg: Option<Color>,
    pub root_radius: Option<f32>,
    pub root_border_width: Option<f32>,
    pub root_width: Option<f32>,
    pub input_color: Option<Color>,
    pub input_italic: bool,
    pub prefix_color: Option<Color>,
    pub suffix_color: Option<Color>,
    pub suffix_opacity: Option<f32>,
    pub popup: PickerPopupStyles,
}

impl PickerStyles {
    pub fn root_border_color(mut self, c: Color) -> Self { self.root_border_color = Some(c); self }
    pub fn root_bg(mut self, c: Color) -> Self { self.root_bg = Some(c); self }
    pub fn root_radius(mut self, r: f32) -> Self { self.root_radius = Some(r); self }
    pub fn root_border_width(mut self, w: f32) -> Self { self.root_border_width = Some(w); self }
    pub fn root_width(mut self, w: f32) -> Self { self.root_width = Some(w); self }
    pub fn input_color(mut self, c: Color) -> Self { self.input_color = Some(c); self }
    pub fn input_italic(mut self, italic: bool) -> Self { self.input_italic = italic; self }
    pub fn prefix_color(mut self, c: Color) -> Self { self.prefix_color = Some(c); self }
    pub fn suffix_color(mut self, c: Color) -> Self { self.suffix_color = Some(c); self }
    pub fn suffix_opacity(mut self, op: f32) -> Self { self.suffix_opacity = Some(op); self }
    pub fn popup(mut self, popup: PickerPopupStyles) -> Self { self.popup = popup; self }
}

/// Preset entry for `DatePicker` (supports optional date+time).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatePreset {
    pub label: String,
    pub date: CalendarDate,
    pub time: Option<TimeValue>,
}

impl DatePreset {
    pub fn new(label: impl Into<String>, date: CalendarDate) -> Self {
        Self { label: label.into(), date, time: None }
    }

    pub fn with_time(mut self, time: TimeValue) -> Self {
        self.time = Some(time);
        self
    }
}

/// Preset entry for `RangePicker` (supports optional start/end times).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangePreset {
    pub label: String,
    pub start: CalendarDate,
    pub end: CalendarDate,
    pub start_time: Option<TimeValue>,
    pub end_time: Option<TimeValue>,
}

impl RangePreset {
    pub fn new(label: impl Into<String>, start: CalendarDate, end: CalendarDate) -> Self {
        Self { label: label.into(), start, end, start_time: None, end_time: None }
    }

    pub fn with_times(mut self, start_time: TimeValue, end_time: TimeValue) -> Self {
        self.start_time = Some(start_time);
        self.end_time = Some(end_time);
        self
    }
}

/// Context passed to `DatePicker::custom_panel(...)` (Ant Design `components={{ date: MyPanel }}`).
pub struct CustomPanelContext {
    pub key: String,
    pub value: Option<CalendarDate>,
    pub today: CalendarDate,
    pub on_select: Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>,
    pub on_hover: Rc<dyn Fn(CalendarDate)>,
}

impl CustomPanelContext {
    /// Returns a handler that commits `date` and closes the picker popup.
    pub fn select_handler(&self, date: CalendarDate) -> rune::TxHandler {
        let cb = self.on_select.clone();
        rune::TxHandler::from_erased(move |s, tx| cb(s, date, tx))
    }
}

pub(crate) type DateChangeCb = Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, &mut Tx)>;
pub(crate) type DateTimeChangeCb =
    Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, Option<TimeValue>, &mut Tx)>;
pub(crate) type MultiDateChangeCb = Rc<dyn Fn(rune::StateAccess<'_>, Vec<CalendarDate>, &mut Tx)>;
pub(crate) type DateViewCb = Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>;
pub(crate) type RangeChangeCb =
    Rc<dyn Fn(rune::StateAccess<'_>, Option<CalendarDate>, Option<CalendarDate>, &mut Tx)>;
pub(crate) type RangeTimeChangeCb = Rc<
    dyn Fn(
        rune::StateAccess<'_>,
        Option<(CalendarDate, TimeValue)>,
        Option<(CalendarDate, TimeValue)>,
        &mut Tx,
    ),
>;
pub(crate) type DisabledDateFn = Rc<dyn Fn(CalendarDate, DisabledDateInfo) -> bool>;
pub(crate) type DisabledTimeFn = Rc<dyn Fn(CalendarDate) -> DisabledTime>;
pub(crate) type DisabledRangeTimeFn = Rc<dyn Fn(CalendarDate, RangePart) -> DisabledTime>;
pub(crate) type CellRenderFn =
    Rc<dyn Fn(CalendarDate, PickerCellInfo, El, &AntTheme) -> El>;
pub(crate) type DateFormatFn = Rc<dyn Fn(CalendarDate, Option<TimeValue>) -> String>;
pub(crate) type CustomPanelFn = Rc<dyn Fn(CustomPanelContext, &AntTheme) -> El>;
pub(crate) type ExtraFooterFn = Rc<dyn Fn(PickerPanelMode, &AntTheme) -> El>;
pub(crate) type PickerStylesFn = Rc<dyn Fn(PickerStyleInfo) -> PickerStyles>;

/// Pure-Rust proleptic Gregorian calendar date (`YYYY-MM-DD`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 30,
        }
    }

    /// Converts to civil day count relative to 1970-01-01 (Howard Hinnant algorithm).
    pub(crate) fn to_days(self) -> i64 {
        let y = self.year as i64 - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as u64;
        let m = self.month.clamp(1, 12) as u64;
        let d = self.day.clamp(1, 31) as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe as i64 - 719_468
    }

    pub(crate) fn from_days(z: i64) -> Self {
        let z2 = z + 719_468;
        let era = z2.div_euclid(146_097);
        let doe = (z2 - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (y + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// Day of week (`0 = Sunday .. 6 = Saturday`) via Sakamoto's algorithm.
    pub fn weekday(self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = self.year;
        let m = self.month.clamp(1, 12) as usize;
        if m < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + self.day as i32).rem_euclid(7)) as u8
    }

    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn add_months(self, delta: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u8;
        let day = self.day.min(Self::days_in_month(year, month));
        Self { year, month, day }
    }

    pub fn add_years(self, delta: i32) -> Self {
        let year = self.year + delta;
        let day = self.day.min(Self::days_in_month(year, self.month));
        Self { year, month: self.month, day }
    }

    /// Adds signed `delta` days using exact proleptic Gregorian civil-day arithmetic.
    pub fn add_days(self, delta: i32) -> Self {
        Self::from_days(self.to_days() + delta as i64)
    }

    /// Signed difference in whole days (`self - other`).
    pub fn diff_days(self, other: Self) -> i32 {
        (self.to_days() - other.to_days()) as i32
    }

    /// Zero-based month index (`year * 12 + (month - 1)`) for range comparisons.
    pub const fn month_index(self) -> i32 {
        self.year * 12 + (self.month as i32 - 1)
    }

    /// Quarter index (`1..=4`).
    pub const fn quarter(self) -> u8 {
        (self.month.saturating_sub(1) / 3) + 1
    }

    /// Sunday starting this date's week (`en_US` locale week).
    pub fn start_of_week(self) -> Self {
        self.start_of_week_with(0)
    }

    /// Saturday ending this date's week (`en_US` locale week).
    pub fn end_of_week(self) -> Self {
        self.end_of_week_with(0)
    }

    /// Locale-aware week start respecting `first_day_of_week` (`0 = Sun`, `1 = Mon`).
    pub fn start_of_week_with(self, first_day_of_week: u8) -> Self {
        let start = (first_day_of_week % 7) as i32;
        let offset = (self.weekday() as i32 - start).rem_euclid(7);
        self.add_days(-offset)
    }

    /// Locale-aware week end respecting `first_day_of_week` (`0 = Sun`, `1 = Mon`).
    pub fn end_of_week_with(self, first_day_of_week: u8) -> Self {
        self.start_of_week_with(first_day_of_week).add_days(6)
    }

    /// 1-based week of year matching dayjs `en_US` (`weekStart: Sunday`, week 1 contains Jan 1).
    pub fn week_of_year(self) -> u8 {
        self.week_of_year_with(0)
    }

    /// 1-based locale-aware week of year respecting `first_day_of_week`.
    pub fn week_of_year_with(self, first_day_of_week: u8) -> u8 {
        let wk_start = self.start_of_week_with(first_day_of_week);
        let dec26 = Self::new(wk_start.year, 12, 26);
        let target_year = if wk_start >= dec26 && wk_start.add_days(6).year > wk_start.year {
            let jan1_next = Self::new(wk_start.year + 1, 1, 1);
            return ((self.diff_days(jan1_next.start_of_week_with(first_day_of_week)) / 7) + 1).clamp(1, 53) as u8;
        } else {
            self.year
        };
        let jan1 = Self::new(target_year, 1, 1);
        let w1_start = jan1.start_of_week_with(first_day_of_week);
        ((wk_start.diff_days(w1_start) / 7) + 1).clamp(1, 53) as u8
    }

    pub const fn decade_start(self) -> i32 {
        self.year.div_euclid(10) * 10
    }

    pub const fn century_start(self) -> i32 {
        self.year.div_euclid(100) * 100
    }

    pub const fn buddhist_year(self) -> i32 {
        self.year + 543
    }

    pub fn month_name(month: u8) -> &'static str {
        const NAMES: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        NAMES.get((month.saturating_sub(1) as usize).min(11)).copied().unwrap_or("Dec")
    }

    /// Formats using Ant Design / dayjs pattern tokens (`BBBB`, `YYYY`, `YY`, `MMM`, `MM`, `M`,
    /// `DD`, `D`, `wo`, `Q`, `HH`, `mm`, `ss`, and bracketed escapes like `[Q]`).
    pub fn format_pattern(self, pattern: &str, time: Option<TimeValue>, buddhist_era: bool) -> String {
        let tv = time.unwrap_or_default();
        let eff_year = if buddhist_era { self.buddhist_year() } else { self.year };
        let mut out = String::with_capacity(pattern.len() + 8);
        let bytes = pattern.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'[' {
                if let Some(end_rel) = pattern[i + 1..].find(']') {
                    out.push_str(&pattern[i + 1..i + 1 + end_rel]);
                    i += end_rel + 2;
                    continue;
                }
            }
            let rest = &pattern[i..];
            if rest.starts_with("BBBB") {
                out.push_str(&format!("{:04}", self.buddhist_year()));
                i += 4;
            } else if rest.starts_with("YYYY") {
                out.push_str(&format!("{eff_year:04}"));
                i += 4;
            } else if rest.starts_with("YY") {
                out.push_str(&format!("{:02}", eff_year.rem_euclid(100)));
                i += 2;
            } else if rest.starts_with("MMM") {
                out.push_str(Self::month_name(self.month));
                i += 3;
            } else if rest.starts_with("MM") {
                out.push_str(&format!("{:02}", self.month));
                i += 2;
            } else if rest.starts_with('M') {
                out.push_str(&self.month.to_string());
                i += 1;
            } else if rest.starts_with("DD") {
                out.push_str(&format!("{:02}", self.day));
                i += 2;
            } else if rest.starts_with('D') {
                out.push_str(&self.day.to_string());
                i += 1;
            } else if rest.starts_with("wo") {
                let w = self.week_of_year();
                let ord = ordinal_suffix(w);
                out.push_str(&format!("{w}{ord}"));
                i += 2;
            } else if rest.starts_with('Q') {
                out.push_str(&self.quarter().to_string());
                i += 1;
            } else if rest.starts_with("HH") {
                out.push_str(&format!("{:02}", tv.hour));
                i += 2;
            } else if rest.starts_with("mm") {
                out.push_str(&format!("{:02}", tv.minute));
                i += 2;
            } else if rest.starts_with("ss") {
                out.push_str(&format!("{:02}", tv.second));
                i += 2;
            } else if let Some(ch) = rest.chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        out
    }

    /// Parses user input according to one or more dayjs-style format patterns.
    pub fn parse_patterns(
        input: &str,
        patterns: &[&str],
        buddhist_era: bool,
    ) -> Option<(Self, Option<TimeValue>)> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return None;
        }
        for pat in patterns {
            if let Some(parsed) = parse_single_pattern(trimmed, pat, buddhist_era) {
                return Some(parsed);
            }
        }
        None
    }
}

fn ordinal_suffix(n: u8) -> &'static str {
    if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}

fn take_digits(s: &str, min_n: usize, max_n: usize) -> Option<(i32, usize)> {
    let mut len = 0usize;
    for (idx, b) in s.as_bytes().iter().enumerate() {
        if b.is_ascii_digit() && idx < max_n {
            len = idx + 1;
        } else {
            break;
        }
    }
    if len < min_n {
        return None;
    }
    let val = s[..len].parse::<i32>().ok()?;
    Some((val, len))
}

fn parse_single_pattern(
    input: &str,
    pattern: &str,
    buddhist_era: bool,
) -> Option<(CalendarDate, Option<TimeValue>)> {
    let (mut yr, mut yr2, mut yr_buddhist) = (None, None, false);
    let (mut mo, mut dy) = (None, Some(1u8));
    let mut has_day = false;
    let (mut hr, mut min, mut sec, mut has_time) = (0u8, 0u8, 0u8, false);

    let mut pi = 0usize;
    let mut si = 0usize;
    let pbytes = pattern.as_bytes();
    while pi < pbytes.len() {
        if pbytes[pi] == b'[' {
            if let Some(end_rel) = pattern[pi + 1..].find(']') {
                let lit = &pattern[pi + 1..pi + 1 + end_rel];
                if !input[si..].starts_with(lit) {
                    return None;
                }
                pi += end_rel + 2;
                si += lit.len();
                continue;
            }
        }
        let prest = &pattern[pi..];
        let srest = &input[si..];
        if prest.starts_with("BBBB") {
            let (v, n) = take_digits(srest, 4, 4)?;
            yr = Some(v - 543);
            yr_buddhist = true;
            pi += 4;
            si += n;
        } else if prest.starts_with("YYYY") {
            let (v, n) = take_digits(srest, 4, 4)?;
            yr = Some(if buddhist_era { v - 543 } else { v });
            yr_buddhist = buddhist_era;
            pi += 4;
            si += n;
        } else if prest.starts_with("YY") {
            let (v, n) = take_digits(srest, 2, 2)?;
            yr2 = Some(2000 + v);
            pi += 2;
            si += n;
        } else if prest.starts_with("MM") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            mo = Some(v as u8);
            pi += 2;
            si += n;
        } else if prest.starts_with("DD") {
            let (v, n) = take_digits(srest, 1, 2)?;
            dy = Some(v as u8);
            has_day = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("HH") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=23).contains(&v) {
                return None;
            }
            hr = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("mm") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            min = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("ss") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            sec = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with('Q') {
            let (v, n) = take_digits(srest, 1, 1)?;
            if !(1..=4).contains(&v) {
                return None;
            }
            mo = Some(((v - 1) * 3 + 1) as u8);
            pi += 1;
            si += n;
        } else {
            let pch = prest.chars().next()?;
            let sch = srest.chars().next()?;
            if pch != sch {
                return None;
            }
            pi += pch.len_utf8();
            si += sch.len_utf8();
        }
    }
    if si != input.len() {
        return None;
    }
    let year = yr.or(yr2)?;
    let _ = yr_buddhist;
    let month = mo.unwrap_or(1);
    let day = dy.unwrap_or(1);
    let max_d = CalendarDate::days_in_month(year, month);
    if has_day && (day < 1 || day > max_d) {
        return None;
    }
    let date = CalendarDate::new(year, month, day.min(max_d));
    let tv = has_time.then_some(TimeValue::new(hr, min, sec));
    Some((date, tv))
}
