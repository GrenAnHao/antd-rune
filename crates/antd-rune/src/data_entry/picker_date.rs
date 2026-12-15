//! Calendar date math, pattern formatting/parsing, picker modes, semantic styles, and shared callbacks
//! for `DatePicker`, `RangePicker`, `DatePanel`, and `RangePanel`.

use std::rc::Rc;

use rune::{Color, El, Tx};

pub use super::picker_calendar_mod::CalendarDate;
use crate::data_entry::time_picker::TimeValue;
use crate::locale::DatePickerLocale;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

/// Semantic part identifiers for [`crate::DatePicker`] and [`crate::RangePicker`] customization
/// via [`crate::primitives::PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DatePickerPart {
    Root,
    Trigger,
    Prefix,
    Suffix,
    ClearButton,
    Popup,
    Header,
    Body,
    Footer,
}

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
