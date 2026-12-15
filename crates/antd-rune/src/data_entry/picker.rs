//! Ant Design `DatePicker`, `RangePicker`, `TimePicker`, and `DatePanel` (`Data Entry`).
//! Modularized 1:1 implementation covering all 5 modes (`date`/`week`/`month`/`quarter`/`year`),
//! `multiple` tag mode, `show_time`, `need_confirm`, `format`/`mask`, `buddhist_era`,
//! `disabled_date`/`disabled_time`, `cell_render`, `custom_panel`, `presets`, `extra_footer`,
//! 4-variant focus/open trigger chrome, 4-corner placement, lazy `cx.locale()`, and semantic `styles`.

#[path = "picker_calendar.rs"]
mod picker_calendar_mod;
#[path = "picker_chrome.rs"]
mod picker_chrome_mod;
#[path = "picker_date.rs"]
mod picker_date_mod;
#[path = "picker_panel.rs"]
mod picker_panel_mod;
#[path = "picker_panel_extra.rs"]
mod picker_panel_extra_mod;
#[path = "picker_panel_matrix.rs"]
mod picker_panel_matrix_mod;
#[path = "picker_panel_week.rs"]
mod picker_panel_week_mod;
#[path = "picker_range.rs"]
mod picker_range_mod;
#[path = "picker_range_popup.rs"]
mod picker_range_popup_mod;
#[path = "picker_single_ui.rs"]
mod picker_single_ui_mod;

use std::rc::Rc;

use rune::{El, TextEdit, Tx, TxHandler, el, row, text};

use crate::context::UiCtx;
use crate::data_entry::input::{field_pad_x, field_radius, field_text_color};
pub use crate::data_entry::time_picker::{TimePicker, TimeValue};
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};
use picker_chrome_mod::{get_date_ui, update_date_ui};
pub(crate) use picker_chrome_mod::{
    PickerAffix, attach_picker_open_keys, build_picker_affix, build_suffix_with_clear,
    finish_picker_popup_placed, picker_clear_btn, picker_prefix_color, picker_suffix_color,
    style_picker_trigger_styled,
};
use picker_date_mod::{
    CellRenderFn, CustomPanelFn, DateChangeCb, DateFormatFn, DateTimeChangeCb, DateViewCb,
    DisabledDateFn, DisabledTimeFn, ExtraFooterFn, MultiDateChangeCb, PickerStylesFn,
};
pub use picker_date_mod::{
    CalendarDate, CustomPanelContext, DatePickerPart, DatePreset, DisabledDateInfo, DisabledTime,
    PickerCellInfo, PickerMode, PickerPanelMode, PickerPopupStyles, PickerStyleInfo, PickerStyles,
    RangePart, RangePreset, ShowTimeConfig,
};
pub use picker_panel_extra_mod::{DatePanel, push_external_panel};
pub use picker_range_mod::RangePicker;
use picker_single_ui_mod::{
    DatePopupCfg, EmitCommitFn, EmitMultiFn, build_mask_trigger_inner, build_multi_trigger_inner,
    push_date_popup,
};

/// Interactive Ant Design `DatePicker` (single, multiple, week/month/quarter/year, showTime, mask).
pub struct DatePicker {
    key: String,
    value: Option<CalendarDate>,
    time: Option<TimeValue>,
    values: Vec<CalendarDate>,
    view_month: CalendarDate,
    today: CalendarDate,
    open: Option<bool>,
    mode: PickerMode,
    multiple: bool,
    max_tag_count: Option<usize>,
    max_tag_responsive: bool,
    remove_on_backspace: bool,
    placeholder: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    disabled: bool,
    allow_clear: bool,
    show_today: bool,
    show_now: bool,
    need_confirm: Option<bool>,
    show_time: Option<ShowTimeConfig>,
    buddhist_era: bool,
    format_str: Option<String>,
    format_list: Vec<String>,
    format_fn: Option<DateFormatFn>,
    mask_mode: bool,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_date: Option<DisabledDateFn>,
    disabled_time: Option<DisabledTimeFn>,
    cell_render: Option<CellRenderFn>,
    custom_panel: Option<CustomPanelFn>,
    presets: Vec<DatePreset>,
    extra_footer: Option<ExtraFooterFn>,
    prefix: Option<PickerAffix>,
    suffix: Option<PickerAffix>,
    block: bool,
    width: Option<f32>,
    styles: Option<PickerStyles>,
    styles_fn: Option<PickerStylesFn>,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_change: Option<DateChangeCb>,
    on_change_dt: Option<DateTimeChangeCb>,
    on_change_multi: Option<MultiDateChangeCb>,
    on_ok: Option<TxHandler>,
    on_view_change: Option<DateViewCb>,
    parts: PartModifiers<DatePickerPart>,
}

impl DatePicker {
    pub fn new(key: impl Into<String>, value: Option<CalendarDate>, view_month: CalendarDate) -> Self {
        Self {
            key: key.into(),
            value,
            time: None,
            values: Vec::new(),
            view_month,
            today: CalendarDate::new(2026, 12, 12),
            open: None,
            mode: PickerMode::Date,
            multiple: false,
            max_tag_count: None,
            max_tag_responsive: false,
            remove_on_backspace: true,
            placeholder: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            disabled: false,
            allow_clear: true,
            show_today: true,
            show_now: true,
            need_confirm: None,
            show_time: None,
            buddhist_era: false,
            format_str: None,
            format_list: Vec::new(),
            format_fn: None,
            mask_mode: false,
            min_date: None,
            max_date: None,
            disabled_date: None,
            disabled_time: None,
            cell_render: None,
            custom_panel: None,
            presets: Vec::new(),
            extra_footer: None,
            prefix: None,
            suffix: None,
            block: false,
            width: None,
            styles: None,
            styles_fn: None,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_change_dt: None,
            on_change_multi: None,
            on_ok: None,
            on_view_change: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self { self.today = today; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn picker(mut self, mode: PickerMode) -> Self { self.mode = mode; self }
    pub fn multiple(mut self, multiple: bool) -> Self { self.multiple = multiple; self }
    pub fn values(mut self, vals: Vec<CalendarDate>) -> Self { self.values = vals; self.multiple = true; self }
    pub fn default_values(mut self, vals: Vec<CalendarDate>) -> Self { self.values = vals; self.multiple = true; self }
    pub fn max_tag_count(mut self, max: usize) -> Self { self.max_tag_count = Some(max); self }
    pub fn max_tag_count_responsive(mut self, resp: bool) -> Self { self.max_tag_responsive = resp; self }
    pub fn remove_on_backspace(mut self, remove: bool) -> Self { self.remove_on_backspace = remove; self }
    pub fn time(mut self, time: TimeValue) -> Self { self.time = Some(time); self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn show_today(mut self, show: bool) -> Self { self.show_today = show; self }
    pub fn show_now(mut self, show: bool) -> Self { self.show_now = show; self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = Some(confirm); self }
    pub fn show_time(mut self, show: bool) -> Self { self.show_time = show.then(ShowTimeConfig::hms); self }
    pub fn show_time_config(mut self, cfg: ShowTimeConfig) -> Self { self.show_time = Some(cfg); self }
    pub fn buddhist_era(mut self, enable: bool) -> Self { self.buddhist_era = enable; self }
    pub fn format(mut self, fmt: impl Into<String>) -> Self { self.format_str = Some(fmt.into()); self }
    pub fn format_list(mut self, fmts: Vec<String>) -> Self {
        self.format_str = fmts.first().cloned();
        self.format_list = fmts;
        self
    }
    pub fn format_mask(mut self, fmt: impl Into<String>) -> Self {
        let f = fmt.into();
        if f.contains("HH") {
            self.show_time = Some(ShowTimeConfig::hms().format(f.clone()));
        }
        self.format_str = Some(f);
        self.mask_mode = true;
        self
    }
    pub fn format_fn(mut self, f: impl Fn(CalendarDate, Option<TimeValue>) -> String + 'static) -> Self {
        self.format_fn = Some(Rc::new(f));
        self
    }
    pub fn min_date(mut self, min: CalendarDate) -> Self { self.min_date = Some(min); self }
    pub fn max_date(mut self, max: CalendarDate) -> Self { self.max_date = Some(max); self }
    pub fn disabled_date(mut self, f: impl Fn(CalendarDate, DisabledDateInfo) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(f));
        self
    }
    pub fn disabled_time(mut self, f: impl Fn(CalendarDate) -> DisabledTime + 'static) -> Self {
        self.disabled_time = Some(Rc::new(f));
        self
    }
    pub fn cell_render(mut self, f: impl Fn(CalendarDate, PickerCellInfo, El, &AntTheme) -> El + 'static) -> Self {
        self.cell_render = Some(Rc::new(f));
        self
    }
    pub fn custom_panel(mut self, f: impl Fn(CustomPanelContext, &AntTheme) -> El + 'static) -> Self {
        self.custom_panel = Some(Rc::new(f));
        self
    }
    pub fn presets(mut self, presets: Vec<(String, CalendarDate)>) -> Self {
        self.presets = presets.into_iter().map(|(l, d)| DatePreset::new(l, d)).collect();
        self
    }
    pub fn preset_items(mut self, presets: Vec<DatePreset>) -> Self { self.presets = presets; self }
    pub fn extra_footer(mut self, footer: El) -> Self {
        let holder = std::cell::RefCell::new(Some(footer));
        self.extra_footer = Some(Rc::new(move |_, _| holder.borrow_mut().take().unwrap_or_else(|| el())));
        self
    }
    pub fn extra_footer_text(mut self, text_str: impl Into<String>) -> Self {
        let msg = text_str.into();
        self.extra_footer = Some(Rc::new(move |_, theme| {
            text(msg.clone()).font(theme.font_base()).color(theme.color_text)
        }));
        self
    }
    pub fn extra_footer_fn(mut self, f: impl Fn(PickerPanelMode, &AntTheme) -> El + 'static) -> Self {
        self.extra_footer = Some(Rc::new(f));
        self
    }
    pub fn prefix(mut self, pre: El) -> Self { self.prefix = Some(PickerAffix::Custom(pre)); self }
    pub fn prefix_text(mut self, txt: impl Into<String>) -> Self {
        self.prefix = Some(PickerAffix::Text(txt.into()));
        self
    }
    pub fn prefix_icon(mut self, glyph: impl Into<IconSource>) -> Self {
        self.prefix = Some(PickerAffix::Icon(glyph.into()));
        self
    }
    pub fn suffix(mut self, suf: El) -> Self { self.suffix = Some(PickerAffix::Custom(suf)); self }
    pub fn suffix_text(mut self, txt: impl Into<String>) -> Self {
        self.suffix = Some(PickerAffix::Text(txt.into()));
        self
    }
    pub fn suffix_icon(mut self, glyph: impl Into<IconSource>) -> Self {
        self.suffix = Some(PickerAffix::Icon(glyph.into()));
        self
    }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width); self }
    pub fn styles(mut self, styles: PickerStyles) -> Self { self.styles = Some(styles); self }
    pub fn styles_fn(mut self, f: impl Fn(PickerStyleInfo) -> PickerStyles + 'static) -> Self {
        self.styles_fn = Some(Rc::new(f));
        self
    }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(f));
        self
    }
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<CalendarDate>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
    }
    pub fn on_change_datetime<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<CalendarDate>, Option<TimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change_dt = Some(Rc::new(move |s: rune::StateAccess<'_>, d, t, tx| {
            f(s.downcast::<S>(), d, t, tx);
        }));
        self
    }
    pub fn on_change_multiple<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<CalendarDate>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change_multi = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }
    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(TxHandler::new(f));
        self
    }
    pub fn on_view_change<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_view_change = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<DatePickerPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
    pub fn map_part(mut self, part: DatePickerPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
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
        let snap = get_date_ui(cx, &self.key);
        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;

        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(PickerStyleInfo {
                size,
                variant: self.variant,
                status: self.status,
                disabled: self.disabled,
                open: is_open,
                multiple: self.multiple,
            })
        } else {
            self.styles.take().unwrap_or_default()
        };
        let radius = resolved_styles
            .root_radius
            .unwrap_or_else(|| field_radius(theme, self.variant, size));
        let fg = resolved_styles
            .input_color
            .unwrap_or_else(|| field_text_color(theme, self.variant, self.status, self.disabled));
        let pre_c = resolved_styles
            .prefix_color
            .unwrap_or_else(|| picker_prefix_color(theme, self.status, self.disabled));
        let suf_c = resolved_styles
            .suffix_color
            .unwrap_or_else(|| picker_suffix_color(theme, self.status, self.disabled));
        let trigger_key = format!("{}/trigger", self.key);

        let has_time = self.show_time.is_some() && !self.multiple;
        let show_sec = self.show_time.as_ref().is_none_or(|c| c.show_seconds);
        let need_conf = self.need_confirm.unwrap_or(has_time) && !self.multiple;
        let default_t = self
            .show_time
            .as_ref()
            .and_then(|c| c.default_open_value)
            .unwrap_or_else(TimeValue::default);

        let cur_val = if self.on_change.is_some() || self.on_change_dt.is_some() {
            self.value
        } else {
            snap.value.unwrap_or(self.value)
        };
        let cur_time = self.time.or(snap.time).unwrap_or(default_t);
        let shown_sel = if need_conf && is_open { snap.pending.or(cur_val) } else { cur_val };
        let shown_time = if need_conf && is_open {
            snap.pending_time.unwrap_or(cur_time)
        } else {
            cur_time
        };
        let cur_multi = if self.on_change_multi.is_some() {
            self.values.clone()
        } else {
            snap.values.clone().unwrap_or_else(|| self.values.clone())
        };
        let cur_view = if self.on_view_change.is_some() {
            self.view_month
        } else {
            snap.view_month.unwrap_or(self.view_month)
        };
        let pmode = snap.panel_mode.unwrap_or_else(|| self.mode.as_panel_mode());

        let eff_fmt = self
            .format_str
            .clone()
            .unwrap_or_else(|| self.mode.default_format(has_time, show_sec, self.buddhist_era));
        let format_val = |d: CalendarDate, t: Option<TimeValue>| -> String {
            if let Some(f) = &self.format_fn {
                f(d, t)
            } else {
                d.format_pattern(&eff_fmt, t, self.buddhist_era)
            }
        };
        let ph = self.placeholder.clone().unwrap_or_else(|| {
            self.mode
                .localized_placeholder(&cx.locale().date_picker)
                .to_owned()
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = TxHandler::from_erased(move |s, tx| {
            update_date_ui(&store_cl, &scope_cl, &k_cl, |st| {
                st.open = false;
                st.pending = None;
                st.pending_time = None;
                st.panel_mode = None;
            });
            if let Some(cl) = &user_close {
                cl.call(s, tx);
            }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let k_tog = self.key.clone();
            let store_tog = store.clone();
            let scope_tog = scope.to_owned();
            Some(TxHandler::from_erased(move |_, _| {
                update_date_ui(&store_tog, &scope_tog, &k_tog, |st| {
                    st.open = !st.open;
                    if !st.open {
                        st.pending = None;
                        st.pending_time = None;
                        st.panel_mode = None;
                    }
                });
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let user_change = self.on_change.clone();
        let user_change_dt = self.on_change_dt.clone();
        let mask_sync_fmt = self.mask_mode.then(|| eff_fmt.clone());
        let mask_buddhist = self.buddhist_era;
        let store_chg = store.clone();
        let scope_chg = scope.to_owned();
        let emit_commit: EmitCommitFn = Rc::new(move |mut s, d, t, tx| {
            if let Some(mfmt) = &mask_sync_fmt {
                let formatted = d.map_or_else(String::new, |dv| {
                    dv.format_pattern(mfmt, t, mask_buddhist)
                });
                update_date_ui(&store_chg, &scope_chg, &k_chg, |st| {
                    st.mask_edit = Some(TextEdit::new(formatted));
                });
            }
            if let Some(dt_cb) = &user_change_dt {
                dt_cb(s.reborrow(), d, t, tx);
            } else if let Some(cb) = &user_change {
                cb(s, d, tx);
            } else {
                update_date_ui(&store_chg, &scope_chg, &k_chg, |st| {
                    st.value = Some(d);
                    if let Some(tv) = t {
                        st.time = Some(tv);
                    }
                });
            }
        });

        let k_mul = self.key.clone();
        let user_multi = self.on_change_multi.clone();
        let store_mul = store.clone();
        let scope_mul = scope.to_owned();
        let emit_multi: EmitMultiFn = Rc::new(move |s, next, tx| {
            if let Some(cb) = &user_multi {
                cb(s, next, tx);
            } else {
                update_date_ui(&store_mul, &scope_mul, &k_mul, |st| st.values = Some(next));
            }
        });

        let k_vw = self.key.clone();
        let user_view = self.on_view_change.clone();
        let store_vw = store.clone();
        let scope_vw = scope.to_owned();
        let emit_view: DateViewCb = Rc::new(move |s, d, tx| {
            if let Some(cb) = &user_view {
                cb(s, d, tx);
            } else {
                update_date_ui(&store_vw, &scope_vw, &k_vw, |st| st.view_month = Some(d));
            }
        });

        let label_font = if resolved_styles.input_italic { font.italic() } else { font };
        let pre_el = self
            .prefix
            .map(|p| self.parts.apply_part(DatePickerPart::Prefix, build_picker_affix(cx, p, font, pre_c, None), theme));
        let suf_el = self.parts.apply_part(
            DatePickerPart::Suffix,
            build_picker_affix(
                cx,
                self.suffix
                    .unwrap_or_else(|| PickerAffix::Icon(IconSource::from(&crate::icons::CALENDAR))),
                font,
                suf_c,
                resolved_styles.suffix_opacity,
            ),
            theme,
        );

        let target_w = self.width.or(resolved_styles.root_width);
        let constrained = target_w.is_some() || self.block;
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(ph.clone())
            .expanded(is_open)
            .shrink()
            .radius(radius)
            .center_y();
        let cur_val_formatted = cur_val.map(|d| format_val(d, has_time.then_some(cur_time)));
        trigger = if self.multiple {
            build_multi_trigger_inner(
                cx,
                trigger,
                &self.key,
                size,
                h,
                self.variant,
                self.disabled,
                self.remove_on_backspace,
                self.max_tag_count,
                self.max_tag_responsive,
                &cur_multi,
                &ph,
                label_font,
                fg,
                target_w,
                pre_el,
                &format_val,
                &emit_multi,
            )
        } else if self.mask_mode {
            build_mask_trigger_inner(
                cx,
                trigger,
                &self.key,
                size,
                h,
                self.block,
                has_time,
                self.disabled,
                self.buddhist_era,
                &eff_fmt,
                &ph,
                label_font,
                fg,
                target_w,
                snap.mask_edit,
                cur_val_formatted,
                pre_el,
                &emit_commit,
                &emit_view,
            )
        } else {
            trigger = trigger.h(h).px(field_pad_x(size)).gap(theme.padding_xxs);
            trigger = if let Some(w) = target_w {
                trigger.w(w)
            } else if self.block {
                trigger.w_full()
            } else {
                trigger.w_fit()
            };
            if let Some(pre) = pre_el {
                trigger = trigger.child(pre);
            }
            let val_txt = cur_val_formatted.clone().unwrap_or(ph);
            let val_c = if cur_val_formatted.is_some() {
                fg
            } else {
                theme.color_text_placeholder
            };
            let disp = if constrained {
                text(val_txt).grow(1.0).min_w(0.0).truncate()
            } else {
                text(val_txt).min_w(if has_time { 165.0 } else { 107.0 })
            };
            trigger.child(disp.font(label_font).color(val_c).motion(rune::Spring::NONE))
        };

        let enter_tween = crate::motion::sync_picker_open_motion(cx, &self.key, is_open);

        let has_any_val = if self.multiple { !cur_multi.is_empty() } else { cur_val.is_some() };
        let clear_btn = (self.allow_clear && !self.disabled && has_any_val).then(|| {
            let clear_h = if self.multiple {
                let em = emit_multi.clone();
                TxHandler::from_erased(move |s, tx| em(s, Vec::new(), tx))
            } else {
                let ec = emit_commit.clone();
                TxHandler::from_erased(move |s, tx| ec(s, None, None, tx))
            };
            picker_clear_btn(cx, format!("{}/clear", self.key), "Clear date", clear_h)
        })
        .map(|btn| self.parts.apply_part(DatePickerPart::ClearButton, btn, theme));
        trigger = trigger.child(build_suffix_with_clear(suf_el, clear_btn, is_open));
        trigger = style_picker_trigger_styled(
            cx,
            trigger,
            self.variant,
            self.status,
            self.disabled,
            is_open,
            toggle_handler.clone(),
            &resolved_styles,
        );
        if !self.disabled {
            trigger = attach_picker_open_keys(
                trigger,
                is_open,
                !self.mask_mode,
                toggle_handler,
                Some(close_handler.clone()),
            );
        }

        if is_open {
            push_date_popup(
                DatePopupCfg {
                    key: &self.key,
                    trigger_key,
                    cur_view,
                    pmode,
                    mode: self.mode,
                    today: self.today,
                    multiple: self.multiple,
                    has_time,
                    show_sec,
                    need_conf,
                    show_today: self.show_today,
                    show_now: self.show_now,
                    buddhist_era: self.buddhist_era,
                    show_time: self.show_time.as_ref(),
                    shown_sel,
                    shown_time,
                    cur_time,
                    cur_multi: &cur_multi,
                    placement: self.placement,
                    min_date: self.min_date,
                    max_date: self.max_date,
                    disabled_date: self.disabled_date.as_ref(),
                    disabled_time: self.disabled_time.as_ref(),
                    cell_render: self.cell_render.as_ref(),
                    custom_panel: self.custom_panel.as_ref(),
                    presets: &self.presets,
                    extra_footer: self.extra_footer,
                    styles: &resolved_styles,
                    enter_tween,
                    emit_commit,
                    emit_multi,
                    emit_view,
                    user_ok: self.on_ok.take(),
                    close_handler,
                    parts: &self.parts,
                },
                cx,
            );
        }
        self.parts.apply_root(self.parts.apply_part(DatePickerPart::Trigger, trigger, theme), theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_date_arithmetic_week_quarter_buddhist_and_patterns() {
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
        assert_eq!(CalendarDate::new(2026, 12, 12).quarter(), 4);
        assert_eq!(CalendarDate::new(2026, 12, 12).week_of_year(), 50);
        assert_eq!(CalendarDate::new(2026, 12, 12).format_pattern("YYYY-wo", None, false), "2026-50th");
        assert_eq!(CalendarDate::new(2026, 10, 1).format_pattern("YYYY-[Q]Q", None, false), "2026-Q4");
        assert_eq!(CalendarDate::new(2024, 1, 1).format_pattern("BBBB-MM-DD", None, true), "2567-01-01");
        let parsed = CalendarDate::parse_patterns("01/02/2015", &["DD/MM/YYYY"], false);
        assert_eq!(parsed, Some((CalendarDate::new(2015, 2, 1), None)));
    }
}
