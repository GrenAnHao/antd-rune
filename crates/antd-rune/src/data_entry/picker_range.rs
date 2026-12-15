//! Ant Design `RangePicker` (`Data Entry`) — dual-panel range selection across all 5 `PickerMode`s,
//! `SwapRightOutlined` separator, 2px active Start/End bar, `show_time`, partial `disabled_pair`,
//! `allow_empty`, `disabled_date` with `from`, hover range preview band, `presets`, lazy `cx.locale()`,
//! and `styles`.

use std::rc::Rc;

use rune::{Cursor, El, Tx, TxHandler, el, row, text};

use super::picker_chrome_mod::{
    PickerAffix, attach_picker_open_keys, build_picker_affix, build_suffix_with_clear,
    get_range_ui, get_range_ui_scoped, picker_clear_btn, picker_prefix_color,
    picker_suffix_color, style_picker_trigger_styled, update_range_ui,
};
use super::picker_date_mod::{
    CalendarDate, CellRenderFn, DateFormatFn, DatePickerPart, DateViewCb, DisabledDateFn,
    DisabledDateInfo, DisabledRangeTimeFn, DisabledTime, ExtraFooterFn, PickerCellInfo, PickerMode,
    PickerStyleInfo, PickerStyles, PickerStylesFn, RangeChangeCb, RangePart, RangePreset,
    RangeTimeChangeCb, ShowTimeConfig,
};
use super::picker_range_popup_mod::{EmitRangeFn, RangePopupCfg, push_range_popup};
use crate::context::UiCtx;
use crate::data_entry::input::{field_pad_x, field_radius, field_text_color};
use crate::data_entry::time_picker::TimeValue;
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// Dual-bound Ant Design `RangePicker` (`Start -> End`).
pub struct RangePicker {
    key: String,
    start: Option<CalendarDate>,
    end: Option<CalendarDate>,
    start_time: Option<TimeValue>,
    end_time: Option<TimeValue>,
    view_month: CalendarDate,
    today: CalendarDate,
    open: Option<bool>,
    mode: PickerMode,
    placeholder_start: Option<String>,
    placeholder_end: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    disabled_pair: [bool; 2],
    allow_empty: [bool; 2],
    allow_clear: bool,
    need_confirm: bool,
    show_time: Option<ShowTimeConfig>,
    buddhist_era: bool,
    format_str: Option<String>,
    format_fn: Option<DateFormatFn>,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled_date: Option<DisabledDateFn>,
    disabled_time: Option<DisabledRangeTimeFn>,
    cell_render: Option<CellRenderFn>,
    presets: Vec<RangePreset>,
    extra_footer: Option<ExtraFooterFn>,
    prefix: Option<PickerAffix>,
    suffix: Option<PickerAffix>,
    separator: Option<El>,
    block: bool,
    width: Option<f32>,
    start_id: Option<String>,
    end_id: Option<String>,
    styles: Option<PickerStyles>,
    styles_fn: Option<PickerStylesFn>,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_pick: Option<Rc<dyn Fn(rune::StateAccess<'_>, CalendarDate, &mut Tx)>>,
    on_range_change: Option<RangeChangeCb>,
    on_range_dt_change: Option<RangeTimeChangeCb>,
    on_ok: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_view_change: Option<DateViewCb>,
    parts: PartModifiers<DatePickerPart>,
}

impl RangePicker {
    pub fn new(
        key: impl Into<String>,
        start: Option<CalendarDate>,
        end: Option<CalendarDate>,
        view_month: CalendarDate,
    ) -> Self {
        Self {
            key: key.into(),
            start,
            end,
            start_time: None,
            end_time: None,
            view_month,
            today: CalendarDate::new(2026, 12, 12),
            open: None,
            mode: PickerMode::Date,
            placeholder_start: None,
            placeholder_end: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            disabled_pair: [false, false],
            allow_empty: [false, false],
            allow_clear: true,
            need_confirm: false,
            show_time: None,
            buddhist_era: false,
            format_str: None,
            format_fn: None,
            min_date: None,
            max_date: None,
            disabled_date: None,
            disabled_time: None,
            cell_render: None,
            presets: Vec::new(),
            extra_footer: None,
            prefix: None,
            suffix: None,
            separator: None,
            block: false,
            width: None,
            start_id: None,
            end_id: None,
            styles: None,
            styles_fn: None,
            on_toggle: None,
            on_close: None,
            on_pick: None,
            on_range_change: None,
            on_range_dt_change: None,
            on_ok: None,
            on_clear: None,
            on_view_change: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn today(mut self, today: CalendarDate) -> Self { self.today = today; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn picker(mut self, mode: PickerMode) -> Self { self.mode = mode; self }
    pub fn placeholders(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.placeholder_start = Some(start.into());
        self.placeholder_end = Some(end.into());
        self
    }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled_pair = [disabled, disabled]; self }
    pub fn disabled_pair(mut self, pair: [bool; 2]) -> Self { self.disabled_pair = pair; self }
    pub fn allow_empty(mut self, pair: [bool; 2]) -> Self { self.allow_empty = pair; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = confirm; self }
    pub fn show_time(mut self, show: bool) -> Self { self.show_time = show.then(ShowTimeConfig::hms); self }
    pub fn show_time_config(mut self, cfg: ShowTimeConfig) -> Self { self.show_time = Some(cfg); self }
    pub fn times(mut self, start: Option<TimeValue>, end: Option<TimeValue>) -> Self {
        self.start_time = start;
        self.end_time = end;
        self
    }
    pub fn buddhist_era(mut self, enable: bool) -> Self { self.buddhist_era = enable; self }
    pub fn format(mut self, fmt: impl Into<String>) -> Self { self.format_str = Some(fmt.into()); self }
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
    pub fn disabled_time(mut self, f: impl Fn(CalendarDate, RangePart) -> DisabledTime + 'static) -> Self {
        self.disabled_time = Some(Rc::new(f));
        self
    }
    pub fn cell_render(mut self, f: impl Fn(CalendarDate, PickerCellInfo, El, &AntTheme) -> El + 'static) -> Self {
        self.cell_render = Some(Rc::new(f));
        self
    }
    pub fn presets(mut self, presets: Vec<(String, CalendarDate, CalendarDate)>) -> Self {
        self.presets = presets.into_iter().map(|(l, a, b)| RangePreset::new(l, a, b)).collect();
        self
    }
    pub fn preset_items(mut self, presets: Vec<RangePreset>) -> Self { self.presets = presets; self }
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
    pub fn separator(mut self, sep: El) -> Self { self.separator = Some(sep); self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width); self }
    pub fn ids(mut self, start_id: impl Into<String>, end_id: impl Into<String>) -> Self {
        self.start_id = Some(start_id.into());
        self.end_id = Some(end_id.into());
        self
    }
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
    pub fn on_pick<S: 'static>(mut self, f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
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
    pub fn on_range_datetime_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<(CalendarDate, TimeValue)>, Option<(CalendarDate, TimeValue)>, &mut Tx)
            + 'static,
    ) -> Self {
        self.on_range_dt_change = Some(Rc::new(move |s: rune::StateAccess<'_>, a, b, tx| {
            f(s.downcast::<S>(), a, b, tx);
        }));
        self
    }
    pub fn on_ok<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_ok = Some(TxHandler::new(f));
        self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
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
        if cx.field_disabled() {
            self.disabled_pair = [true, true];
        }
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let all_disabled = self.disabled_pair[0] && self.disabled_pair[1];
        let snap = get_range_ui(cx, &self.key);
        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let controlled_val = self.on_pick.is_some()
            || self.on_range_change.is_some()
            || self.on_range_dt_change.is_some();
        let has_pick_only =
            self.on_pick.is_some() && self.on_range_change.is_none() && self.on_range_dt_change.is_none();
        let is_open = self.open.unwrap_or(snap.open) && !all_disabled;

        let resolved_styles = if let Some(f) = &self.styles_fn {
            f(PickerStyleInfo {
                size,
                variant: self.variant,
                status: self.status,
                disabled: all_disabled,
                open: is_open,
                multiple: false,
            })
        } else {
            self.styles.take().unwrap_or_default()
        };
        let radius = resolved_styles
            .root_radius
            .unwrap_or_else(|| field_radius(theme, self.variant, size));
        let fg = resolved_styles
            .input_color
            .unwrap_or_else(|| field_text_color(theme, self.variant, self.status, all_disabled));
        let pre_c = resolved_styles
            .prefix_color
            .unwrap_or_else(|| picker_prefix_color(theme, self.status, all_disabled));
        let suf_c = resolved_styles
            .suffix_color
            .unwrap_or_else(|| picker_suffix_color(theme, self.status, all_disabled));
        let trigger_key = format!("{}/trigger", self.key);

        let (cur_start, cur_end) = if controlled_val {
            (self.start, self.end)
        } else {
            snap.range.unwrap_or((self.start, self.end))
        };
        let default_t_pair = self
            .show_time
            .as_ref()
            .and_then(|c| c.default_range_open_values)
            .unwrap_or((TimeValue::new(0, 0, 0), TimeValue::new(23, 59, 59)));
        let (cur_st_t, cur_en_t) = (
            self.start_time.or(snap.times.0).unwrap_or(default_t_pair.0),
            self.end_time.or(snap.times.1).unwrap_or(default_t_pair.1),
        );
        let cur_view = if self.on_view_change.is_some() {
            self.view_month
        } else {
            snap.view_month.unwrap_or(self.view_month)
        };
        let pmode = snap.panel_mode.unwrap_or_else(|| self.mode.as_panel_mode());

        let has_time = self.show_time.is_some();
        let show_sec = self.show_time.as_ref().is_none_or(|c| c.show_seconds);
        let eff_fmt = self
            .format_str
            .clone()
            .unwrap_or_else(|| self.mode.default_format(has_time, show_sec, self.buddhist_era));
        let format_val = |d: CalendarDate, t: TimeValue| -> String {
            if let Some(f) = &self.format_fn {
                f(d, has_time.then_some(t))
            } else {
                d.format_pattern(&eff_fmt, has_time.then_some(t), self.buddhist_era)
            }
        };

        let active_part = match self.disabled_pair {
            [true, false] => RangePart::End,
            [false, true] => RangePart::Start,
            _ => snap.active_part,
        };
        let active_hover_from = match (active_part, cur_start, cur_end) {
            (RangePart::End, Some(a), None) => Some(a),
            (RangePart::Start, None, Some(b)) => Some(b),
            _ => None,
        };
        let (def_ph_s, def_ph_e) = self.mode.localized_range_placeholders(&cx.locale().date_picker);
        let ph_s = self.placeholder_start.clone().unwrap_or_else(|| def_ph_s.to_owned());
        let ph_e = self.placeholder_end.clone().unwrap_or_else(|| def_ph_e.to_owned());
        let s_txt = cur_start
            .map(|d| format_val(d, cur_st_t))
            .or_else(|| {
                (is_open && active_part == RangePart::Start && active_hover_from.is_some())
                    .then_some(snap.hover_date)
                    .flatten()
                    .map(|d| format_val(d, cur_st_t))
            })
            .unwrap_or_else(|| ph_s.clone());
        let e_txt = cur_end
            .map(|d| format_val(d, cur_en_t))
            .or_else(|| {
                (is_open && active_part == RangePart::End && active_hover_from.is_some())
                    .then_some(snap.hover_date)
                    .flatten()
                    .map(|d| format_val(d, cur_en_t))
            })
            .unwrap_or_else(|| ph_e.clone());
        let bar_color = match self.status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.primary.base,
        };

        let k_rc = self.key.clone();
        let user_rc = self.on_range_change.clone();
        let user_dt = self.on_range_dt_change.clone();
        let user_pk = self.on_pick.clone();
        let store_rc = store.clone();
        let scope_rc = scope.to_owned();
        let emit_range: EmitRangeFn = Rc::new(
            move |mut s, a, b, times, tx| {
                if let Some((ta, tb)) = times {
                    update_range_ui(&store_rc, &scope_rc, &k_rc, |st| st.times = (Some(ta), Some(tb)));
                }
                if let Some(dt_cb) = &user_dt {
                    let (ta, tb) = times.unwrap_or((cur_st_t, cur_en_t));
                    dt_cb(s, a.map(|d| (d, ta)), b.map(|d| (d, tb)), tx);
                } else if let Some(cb) = &user_rc {
                    cb(s, a, b, tx);
                } else if let Some(pk) = &user_pk {
                    if let Some(da) = a {
                        pk(s.reborrow(), da, tx);
                    }
                    if let Some(db) = b {
                        pk(s, db, tx);
                    }
                } else {
                    update_range_ui(&store_rc, &scope_rc, &k_rc, |st| st.range = Some((a, b)));
                }
            },
        );

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let allow_empty = self.allow_empty;
        let need_conf = self.need_confirm || has_time;
        let er_close = emit_range.clone();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = TxHandler::from_erased(move |mut s, tx| {
            let ui_now = get_range_ui_scoped(&store_cl, &scope_cl, &k_cl);
            let live_pair = if controlled_val {
                (cur_start, cur_end)
            } else {
                ui_now.range.unwrap_or((cur_start, cur_end))
            };
            let incomplete = (live_pair.0.is_some() && live_pair.1.is_none() && !allow_empty[1])
                || (live_pair.0.is_none() && live_pair.1.is_some() && !allow_empty[0]);
            let revert_to = if (incomplete || need_conf) && !has_pick_only {
                ui_now.open_snapshot
            } else {
                None
            };
            let revert_times = if need_conf && !has_pick_only {
                ui_now.open_time_snapshot
            } else {
                None
            };
            update_range_ui(&store_cl, &scope_cl, &k_cl, |st| {
                st.open = false;
                st.hover_date = None;
                st.panel_mode = None;
                st.open_snapshot = None;
                st.open_time_snapshot = None;
                st.confirmed_start_in_session = false;
                st.popup_flipped_top = None;
            });
            if let Some((ra, rb)) = revert_to {
                er_close(s.reborrow(), ra, rb, revert_times, tx);
            }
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
                update_range_ui(&store_tog, &scope_tog, &k_tog, |st| {
                    let opening = !st.open;
                    st.open = opening;
                    if opening {
                        st.open_snapshot = Some((cur_start, cur_end));
                        st.open_time_snapshot = Some((cur_st_t, cur_en_t));
                    } else {
                        st.open_snapshot = None;
                        st.open_time_snapshot = None;
                        st.popup_flipped_top = None;
                    }
                    st.hover_date = None;
                    st.panel_mode = None;
                    st.confirmed_start_in_session = false;
                });
            }))
        } else {
            None
        };

        let target_w = self.width.or(resolved_styles.root_width);
        let constrained = target_w.is_some() || self.block;
        let part_min_w = if has_time { 165.0 } else { 107.0 };

        let build_part_el = |part: RangePart, txt: String, has_val: bool, part_dis: bool, part_id: Option<String>| {
            let sub = if part == RangePart::Start { "start" } else { "end" };
            let bar_active = is_open && active_part == part && !part_dis;
            let text_c = if part_dis {
                theme.color_text_disabled
            } else if has_val {
                fg
            } else {
                theme.color_text_placeholder
            };
            let mut half = row()
                .key(format!("{}/{sub}", self.key))
                .h_full()
                .center_y();
            let part_label = if constrained {
                half = half.grow(1.0).min_w(0.0);
                text(txt).grow(1.0).truncate().font(font).color(text_c).motion(rune::Spring::NONE)
            } else {
                half = half.min_w(part_min_w);
                text(txt).font(font).color(text_c).motion(rune::Spring::NONE)
            };
            half = half.child(part_label);
            if bar_active {
                let mut bar = el()
                    .key(format!("{}/active-bar-{sub}", self.key))
                    .matched(format!("range-active-bar:{}", self.key))
                    .matched_in_place()
                    .matched_motion(crate::motion::range_bar_anim(theme))
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(2.0)
                    .fill(bar_color)
                    .inert();
                bar = if theme.motion {
                    bar.transition(rune::Transition::opacity())
                        .transition_motion(
                            rune::Curve::tween(0.20, rune::Easing::EASE_OUT),
                            rune::Curve::tween(0.15, rune::Easing::EASE_IN),
                        )
                        .animated_changes()
                } else {
                    bar.transition(rune::Transition::none())
                };
                half = half.child(bar);
            }
            if let Some(id) = part_id {
                half = half.label(id);
            }
            if part_dis && !all_disabled {
                half = half
                    .hit()
                    .cursor(Cursor::NotAllowed)
                    .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()));
            } else if !all_disabled && !controlled_open {
                let k_p = self.key.clone();
                let store_p = store.clone();
                let scope_p = scope.to_owned();
                half = half.cursor(Cursor::Pointer).on_press(TxHandler::from_erased(move |_, _| {
                    update_range_ui(&store_p, &scope_p, &k_p, |st| {
                        if !st.open {
                            st.open_snapshot = Some((cur_start, cur_end));
                            st.open_time_snapshot = Some((cur_st_t, cur_en_t));
                            st.confirmed_start_in_session = false;
                        } else if part == RangePart::Start {
                            st.confirmed_start_in_session = false;
                        }
                        st.open = true;
                        st.active_part = part;
                    });
                }));
            }
            half
        };

        let sep_el = self.separator.unwrap_or_else(|| {
            AntIcon::new(&crate::icons::SWAP_RIGHT)
                .size(16.0)
                .color(if is_open { theme.color_text_tertiary } else { theme.color_text_quaternary })
                .build(cx)
        });
        let has_prefix = self.prefix.is_some();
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

        let range_aria = if is_zh_cn_tag(cx.locale().lang_tag()) {
            "选择日期范围"
        } else {
            "Select date range"
        };
        let mut trigger = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(range_aria)
            .expanded(is_open)
            .shrink()
            .h(h)
            .px(field_pad_x(size))
            .gap(0.0)
            .center_y()
            .radius(radius);
        trigger = if let Some(w) = target_w {
            trigger.w(w)
        } else if self.block {
            trigger.w_full()
        } else {
            trigger.w_fit()
        };

        if let Some(pre) = pre_el {
            trigger = trigger.child(pre.mr(4.0));
        }
        trigger = trigger
            .child(build_part_el(RangePart::Start, s_txt, cur_start.is_some(), self.disabled_pair[0], self.start_id))
            .child(row().px(8.0).center().child(sep_el))
            .child(build_part_el(RangePart::End, e_txt, cur_end.is_some(), self.disabled_pair[1], self.end_id));

        let clear_btn = (self.allow_clear && !all_disabled && (cur_start.is_some() || cur_end.is_some()))
            .then(|| {
                if let Some(cb) = self.on_clear.take() {
                    Some(cb)
                } else if controlled_val {
                    let er = emit_range.clone();
                    let next_s = if self.disabled_pair[0] { cur_start } else { None };
                    let next_e = if self.disabled_pair[1] { cur_end } else { None };
                    Some(TxHandler::from_erased(move |s, tx| er(s, next_s, next_e, None, tx)))
                } else {
                    let k_clr = self.key.clone();
                    let dis_p = self.disabled_pair;
                    let store_clr = store.clone();
                    let scope_clr = scope.to_owned();
                    Some(TxHandler::from_erased(move |_, _| {
                        update_range_ui(&store_clr, &scope_clr, &k_clr, |st| {
                            let (a, b) = st.range.unwrap_or((None, None));
                            st.range = Some((if dis_p[0] { a } else { None }, if dis_p[1] { b } else { None }));
                            st.open_snapshot = None;
                        });
                    }))
                }
            })
            .flatten()
            .map(|ch| picker_clear_btn(cx, format!("{}/clear", self.key), "Clear date range", ch))
            .map(|btn| self.parts.apply_part(DatePickerPart::ClearButton, btn, theme));
        trigger = trigger.child(build_suffix_with_clear(suf_el, clear_btn, is_open).ml(4.0));
        trigger = style_picker_trigger_styled(
            cx,
            trigger,
            self.variant,
            self.status,
            all_disabled,
            is_open,
            toggle_handler.clone(),
            &resolved_styles,
        );
        if !all_disabled {
            trigger = attach_picker_open_keys(
                trigger,
                is_open,
                true,
                toggle_handler,
                Some(close_handler.clone()),
            );
        }
        let k_lay = self.key.clone();
        let store_lay = store.clone();
        let scope_lay = scope.to_owned();
        trigger = trigger.on_layout_any(move |rect, tx| {
            update_range_ui(&store_lay, &scope_lay, &k_lay, |st| st.box_rect = Some(rect));
            tx.live_only();
        });

        let enter_tween = crate::motion::sync_picker_open_motion(cx, &self.key, is_open);

        if is_open {
            let pad_x = field_pad_x(size);
            let pre_w = if has_prefix { 20.0 } else { 0.0 };
            let half_w = target_w
                .map(|w| ((w - 2.0 * pad_x - pre_w - 32.0 - 18.0) * 0.5).max(60.0))
                .unwrap_or(part_min_w);
            let arrow_x = match active_part {
                RangePart::Start => pad_x + pre_w + 16.0,
                RangePart::End => pad_x + pre_w + half_w + 32.0 + 16.0,
            };
            push_range_popup(
                RangePopupCfg {
                    key: &self.key,
                    trigger_key,
                    cur_start,
                    cur_end,
                    cur_st_t,
                    cur_en_t,
                    cur_view,
                    pmode,
                    mode: self.mode,
                    today: self.today,
                    has_time,
                    show_sec,
                    need_conf,
                    hide_disabled: self.show_time.as_ref().is_some_and(|c| c.hide_disabled_options),
                    active_part,
                    arrow_x,
                    half_w,
                    disabled_pair: self.disabled_pair,
                    buddhist_era: self.buddhist_era,
                    placement: self.placement,
                    flipped_top: snap.popup_flipped_top,
                    hover_date: snap.hover_date,
                    min_date: self.min_date,
                    max_date: self.max_date,
                    disabled_date: self.disabled_date.as_ref(),
                    disabled_time: self.disabled_time.as_ref(),
                    cell_render: self.cell_render.as_ref(),
                    presets: &self.presets,
                    extra_footer: self.extra_footer,
                    popup_styles: &resolved_styles.popup,
                    enter_tween,
                    user_pick: self.on_pick,
                    user_view: self.on_view_change,
                    user_ok: self.on_ok.take(),
                    emit_range,
                    close_handler,
                    parts: &self.parts,
                },
                cx,
            );
        }
        self.parts.apply_root(self.parts.apply_part(DatePickerPart::Trigger, trigger, theme), theme)
    }
}
