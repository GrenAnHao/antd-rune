//! Ant Design `TimePicker.RangePicker` (`TimeRangePicker`) with dual Start/End inputs,
//! sliding 2px active bar, `SwapRightOutlined` separator, step/12h/disabledTime options,
//! `change_on_scroll`, `need_confirm` Escape rollback, and `TimePickerPart`.

use std::rc::Rc;

use rune::{Align, Cursor, El, Side, Tx, TxHandler, col, el, row, text};

use super::{
    TimeAffix, TimeColumnsCfg, TimeExtraFooterFn, TimePickerPart, TimeValue, build_time_affix,
    build_time_columns, format_time_with_spec, resolve_time_format,
};
use crate::context::UiCtx;
use crate::data_entry::input::{field_pad_x, field_radius, field_text_color};
use crate::data_entry::picker::{
    DisabledTime, PickerStyles, RangePart, attach_picker_open_keys, build_suffix_with_clear,
    picker_clear_btn, picker_prefix_color, picker_suffix_color, style_picker_trigger_styled,
};
use crate::icons::AntIcon;
use crate::locale::is_zh_cn_tag;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::theme::{AntTheme, AntThemeExt};
use crate::types::{ComponentSize, Placement, ValidateStatus, Variant};

#[derive(Clone, Copy, Debug, Default)]
struct TimeRangeUiState {
    open: bool,
    range: Option<(Option<TimeValue>, Option<TimeValue>)>,
    pending: Option<(Option<TimeValue>, Option<TimeValue>)>,
    open_snapshot: Option<(Option<TimeValue>, Option<TimeValue>)>,
    active_part: RangePart,
    confirmed_start_in_session: bool,
    box_rect: Option<[f32; 4]>,
    popup_flipped_top: Option<bool>,
}

type RangeTimeChangeCb = Rc<dyn Fn(rune::StateAccess<'_>, Option<TimeValue>, Option<TimeValue>, &mut Tx)>;
type DisabledRangeTimeFn = Rc<dyn Fn(RangePart) -> DisabledTime>;

/// Dual-bound Ant Design `TimePicker.RangePicker` (`Start -> End`).
pub struct TimeRangePicker {
    key: String,
    start: Option<TimeValue>,
    end: Option<TimeValue>,
    default_open_value: Option<TimeValue>,
    open: Option<bool>,
    format_str: Option<String>,
    show_seconds: Option<bool>,
    use_12_hours: Option<bool>,
    hour_step: u8,
    minute_step: u8,
    second_step: u8,
    need_confirm: bool,
    order: bool,
    change_on_scroll: bool,
    hide_disabled_options: bool,
    disabled_pair: [bool; 2],
    allow_empty: [bool; 2],
    allow_clear: bool,
    disabled_time: Option<DisabledRangeTimeFn>,
    extra_footer: Option<TimeExtraFooterFn>,
    placeholder_start: Option<String>,
    placeholder_end: Option<String>,
    prefix: Option<TimeAffix>,
    suffix: Option<TimeAffix>,
    separator: Option<El>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    placement: Placement,
    width: Option<f32>,
    block: bool,
    on_toggle: Option<TxHandler>,
    on_close: Option<TxHandler>,
    on_change: Option<RangeTimeChangeCb>,
    on_clear: Option<TxHandler>,
    parts: PartModifiers<TimePickerPart>,
}

impl TimeRangePicker {
    pub fn new(key: impl Into<String>, start: Option<TimeValue>, end: Option<TimeValue>) -> Self {
        Self {
            key: key.into(),
            start,
            end,
            default_open_value: None,
            open: None,
            format_str: None,
            show_seconds: None,
            use_12_hours: None,
            hour_step: 1,
            minute_step: 1,
            second_step: 1,
            need_confirm: true,
            order: true,
            change_on_scroll: false,
            hide_disabled_options: false,
            disabled_pair: [false, false],
            allow_empty: [false, false],
            allow_clear: true,
            disabled_time: None,
            extra_footer: None,
            placeholder_start: None,
            placeholder_end: None,
            prefix: None,
            suffix: None,
            separator: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            placement: Placement::BottomLeft,
            width: None,
            block: false,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_clear: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn default_open_value(mut self, val: TimeValue) -> Self { self.default_open_value = Some(val); self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn format(mut self, fmt: impl Into<String>) -> Self { self.format_str = Some(fmt.into()); self }
    pub fn show_seconds(mut self, show: bool) -> Self { self.show_seconds = Some(show); self }
    pub fn use_12_hours(mut self, use12: bool) -> Self { self.use_12_hours = Some(use12); self }
    pub fn hour_step(mut self, step: u8) -> Self { self.hour_step = step.max(1); self }
    pub fn minute_step(mut self, step: u8) -> Self { self.minute_step = step.max(1); self }
    pub fn second_step(mut self, step: u8) -> Self { self.second_step = step.max(1); self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = confirm; self }
    pub fn order(mut self, order: bool) -> Self { self.order = order; self }
    pub fn change_on_scroll(mut self, enable: bool) -> Self { self.change_on_scroll = enable; self }
    pub fn hide_disabled_options(mut self, hide: bool) -> Self { self.hide_disabled_options = hide; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled_pair = [disabled, disabled]; self }
    pub fn disabled_pair(mut self, start_dis: bool, end_dis: bool) -> Self { self.disabled_pair = [start_dis, end_dis]; self }
    pub fn allow_empty(mut self, start_empty: bool, end_empty: bool) -> Self { self.allow_empty = [start_empty, end_empty]; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled_time(mut self, f: impl Fn(RangePart) -> DisabledTime + 'static) -> Self {
        self.disabled_time = Some(Rc::new(f)); self
    }
    pub fn extra_footer(mut self, el_node: El) -> Self {
        let holder = std::cell::RefCell::new(Some(el_node));
        self.extra_footer = Some(Rc::new(move |_| holder.borrow_mut().take().unwrap_or_else(el)));
        self
    }
    pub fn extra_footer_fn(mut self, f: impl Fn(&UiCtx) -> El + 'static) -> Self {
        self.extra_footer = Some(Rc::new(f)); self
    }
    pub fn placeholder(mut self, start_ph: impl Into<String>, end_ph: impl Into<String>) -> Self {
        self.placeholder_start = Some(start_ph.into());
        self.placeholder_end = Some(end_ph.into());
        self
    }
    pub fn prefix(mut self, pre: impl Into<Slot>) -> Self { self.prefix = Some(TimeAffix::Slot(pre.into())); self }
    pub fn prefix_el(mut self, pre: El) -> Self { self.prefix = Some(TimeAffix::El(pre)); self }
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.prefix = Some(TimeAffix::Icon(icon.into())); self }
    pub fn suffix(mut self, suf: impl Into<Slot>) -> Self { self.suffix = Some(TimeAffix::Slot(suf.into())); self }
    pub fn suffix_el(mut self, suf: El) -> Self { self.suffix = Some(TimeAffix::El(suf)); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix = Some(TimeAffix::Icon(icon.into())); self }
    pub fn separator(mut self, sep: El) -> Self { self.separator = Some(sep); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn variant(mut self, variant: Variant) -> Self { self.variant = variant; self }
    pub fn status(mut self, status: ValidateStatus) -> Self { self.status = Some(status); self }
    pub fn status_opt(mut self, status: Option<ValidateStatus>) -> Self { self.status = status; self }
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(TxHandler::new(move |s: &mut S, _| f(s))); self
    }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(f)); self
    }
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<TimeValue>, Option<TimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, a, b, tx| f(s.downcast::<S>(), a, b, tx))); self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f)); self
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
        if cx.field_disabled() {
            self.disabled_pair = [true, true];
        }
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let tp_loc = &cx.locale().time_picker;
        let store = cx.store();
        let scope = cx.scope();

        let spec = resolve_time_format(self.format_str.as_deref(), self.use_12_hours, self.show_seconds);
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let all_disabled = self.disabled_pair[0] && self.disabled_pair[1];
        let fg = field_text_color(theme, self.variant, self.status, all_disabled);
        let pre_c = picker_prefix_color(theme, self.status, all_disabled);
        let suf_c = picker_suffix_color(theme, self.status, all_disabled);
        let trigger_key = format!("{}/trigger", self.key);

        let snap = store.get::<TimeRangeUiState>(scope, &self.key).unwrap_or_default();
        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let controlled_val = self.on_change.is_some();
        let is_open = self.open.unwrap_or(snap.open) && !all_disabled;
        let (cur_start, cur_end) = if controlled_val {
            (self.start, self.end)
        } else {
            snap.range.unwrap_or((self.start, self.end))
        };
        let (shown_start, shown_end) = if self.need_confirm && is_open {
            snap.pending.unwrap_or((cur_start, cur_end))
        } else {
            (cur_start, cur_end)
        };
        let active_part = match self.disabled_pair {
            [true, false] => RangePart::End,
            [false, true] => RangePart::Start,
            _ => snap.active_part,
        };

        let k_chg = self.key.clone();
        let user_chg = self.on_change.clone();
        let (store_c, scope_c) = (store.clone(), scope.to_owned());
        let order_sort = self.order;
        let emit_range: RangeTimeChangeCb = Rc::new(move |s, mut a, mut b, tx| {
            if order_sort && let (Some(va), Some(vb)) = (a, b) && va > vb {
                std::mem::swap(&mut a, &mut b);
            }
            if let Some(cb) = &user_chg {
                cb(s, a, b, tx);
            } else {
                store_c.update(&scope_c, &k_chg, TimeRangeUiState::default, |st| st.range = Some((a, b)));
            }
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let allow_empty = self.allow_empty;
        let need_conf = self.need_confirm;
        let er_close = emit_range.clone();
        let (store_cl, scope_cl) = (store.clone(), scope.to_owned());
        let close_handler = TxHandler::from_erased(move |mut s, tx| {
            let ui_now = store_cl.get::<TimeRangeUiState>(&scope_cl, &k_cl).unwrap_or_default();
            let live = if controlled_val { (cur_start, cur_end) } else { ui_now.range.unwrap_or((cur_start, cur_end)) };
            let incomplete = (live.0.is_some() && live.1.is_none() && !allow_empty[1])
                || (live.0.is_none() && live.1.is_some() && !allow_empty[0]);
            let revert = if incomplete || need_conf { ui_now.open_snapshot } else { None };
            store_cl.update(&scope_cl, &k_cl, TimeRangeUiState::default, |st| {
                st.open = false;
                st.pending = None;
                st.open_snapshot = None;
                st.confirmed_start_in_session = false;
                st.popup_flipped_top = None;
            });
            if let Some((ra, rb)) = revert {
                er_close(s.reborrow(), ra, rb, tx);
            }
            if let Some(cl) = &user_close { cl.call(s, tx); }
        });

        let toggle_handler = if let Some(t) = self.on_toggle.take() {
            Some(t)
        } else if !controlled_open {
            let (k_tog, store_tog, scope_tog) = (self.key.clone(), store.clone(), scope.to_owned());
            Some(TxHandler::from_erased(move |_, _| {
                store_tog.update(&scope_tog, &k_tog, TimeRangeUiState::default, |st| {
                    let opening = !st.open;
                    st.open = opening;
                    if opening {
                        st.open_snapshot = Some((cur_start, cur_end));
                    } else {
                        st.pending = None;
                        st.open_snapshot = None;
                        st.popup_flipped_top = None;
                    }
                    st.confirmed_start_in_session = false;
                });
            }))
        } else {
            None
        };

        let constrained = self.width.is_some() || self.block;
        let part_min_w = if spec.use_12_hours { 94.0 } else { 82.0 };
        let bar_color = match self.status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.primary.base,
        };
        let ph_s = self.placeholder_start.unwrap_or_else(|| tp_loc.range_placeholder_start.clone());
        let ph_e = self.placeholder_end.unwrap_or_else(|| tp_loc.range_placeholder_end.clone());
        let s_txt = shown_start.map_or(ph_s, |v| format_time_with_spec(v, &spec));
        let e_txt = shown_end.map_or(ph_e, |v| format_time_with_spec(v, &spec));

        let build_part_el = |part: RangePart, txt: String, has_val: bool, part_dis: bool| {
            let sub = if part == RangePart::Start { "start" } else { "end" };
            let bar_active = is_open && active_part == part && !part_dis;
            let text_c = if part_dis { theme.color_text_disabled } else if has_val { fg } else { theme.color_text_placeholder };
            let mut half = row().key(format!("{}/{sub}", self.key)).h_full().center_y();
            half = if constrained { half.grow(1.0).min_w(0.0) } else { half.min_w(part_min_w) };
            half = half.child(text(txt).font(font).color(text_c).truncate().motion(rune::Spring::NONE));
            if bar_active {
                let mut bar = el()
                    .key(format!("{}/active-bar-{sub}", self.key))
                    .matched(format!("time-range-active-bar:{}", self.key))
                    .matched_in_place()
                    .matched_motion(crate::motion::range_bar_anim(theme))
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(2.0).fill(bar_color).inert();
                bar = if theme.motion {
                    bar.transition(rune::Transition::opacity())
                        .transition_motion(rune::Curve::tween(0.20, rune::Easing::EASE_OUT), rune::Curve::tween(0.15, rune::Easing::EASE_IN))
                        .animated_changes()
                } else {
                    bar.transition(rune::Transition::none())
                };
                half = half.child(bar);
            }
            if part_dis && !all_disabled {
                half = half.hit().cursor(Cursor::NotAllowed).on_press(TxHandler::any(|tx: &mut Tx| tx.live_only()));
            } else if !all_disabled && !controlled_open {
                let (k_p, store_p, scope_p) = (self.key.clone(), store.clone(), scope.to_owned());
                half = half.cursor(Cursor::Pointer).on_press(TxHandler::from_erased(move |_, _| {
                    store_p.update(&scope_p, &k_p, TimeRangeUiState::default, |st| {
                        if !st.open {
                            st.open_snapshot = Some((cur_start, cur_end));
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
        let pre_el = self.prefix.map(|p| self.parts.apply_part(TimePickerPart::Prefix, build_time_affix(cx, p, font, pre_c), theme));
        let suf_el = self.parts.apply_part(
            TimePickerPart::Suffix,
            build_time_affix(cx, self.suffix.unwrap_or_else(|| TimeAffix::Icon(IconSource::from(&crate::icons::CLOCK_CIRCLE))), font, suf_c),
            theme,
        );
        let aria = if is_zh_cn_tag(cx.locale().lang_tag()) { "选择时间范围" } else { "Select time range" };
        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(aria).expanded(is_open)
            .shrink().h(h).px(field_pad_x(size)).gap(0.0).center_y().radius(radius);
        trigger = if let Some(w) = self.width { trigger.w(w) } else if self.block { trigger.w_full() } else { trigger.w_fit() };
        if let Some(pre) = pre_el { trigger = trigger.child(pre.mr(4.0)); }
        trigger = trigger
            .child(build_part_el(RangePart::Start, s_txt, shown_start.is_some(), self.disabled_pair[0]))
            .child(row().px(8.0).center().child(sep_el))
            .child(build_part_el(RangePart::End, e_txt, shown_end.is_some(), self.disabled_pair[1]));

        let clear_btn = (self.allow_clear && !all_disabled && (cur_start.is_some() || cur_end.is_some()))
            .then(|| {
                let clr_cb = self.on_clear.take();
                let er_clr = emit_range.clone();
                let dis_p = self.disabled_pair;
                let (k_clr, store_clr, scope_clr) = (self.key.clone(), store.clone(), scope.to_owned());
                let ch = TxHandler::from_erased(move |s, tx| {
                    store_clr.update(&scope_clr, &k_clr, TimeRangeUiState::default, |st| {
                        st.pending = None;
                        st.open_snapshot = None;
                    });
                    if let Some(cb) = &clr_cb {
                        cb.call(s, tx);
                    } else {
                        let na = if dis_p[0] { cur_start } else { None };
                        let nb = if dis_p[1] { cur_end } else { None };
                        er_clr(s, na, nb, tx);
                    }
                });
                self.parts.apply_part(TimePickerPart::ClearButton, picker_clear_btn(cx, format!("{}/clear", self.key), "Clear time range", ch), theme)
            });
        trigger = trigger.child(build_suffix_with_clear(suf_el, clear_btn, is_open).ml(4.0));
        trigger = style_picker_trigger_styled(
            cx, trigger, self.variant, self.status, all_disabled, is_open, toggle_handler.clone(), &PickerStyles::default(),
        );
        if !all_disabled {
            trigger = attach_picker_open_keys(trigger, is_open, true, toggle_handler, Some(close_handler.clone()));
        }
        let (k_lay, store_lay, scope_lay) = (self.key.clone(), store.clone(), scope.to_owned());
        trigger = trigger.on_layout_any(move |rect, tx| {
            store_lay.update(&scope_lay, &k_lay, TimeRangeUiState::default, |st| st.box_rect = Some(rect));
            tx.live_only();
        });
        let enter_tween = crate::motion::sync_picker_open_motion(cx, &self.key, is_open);

        if is_open {
            let active_opt = match active_part {
                RangePart::Start => shown_start.or(self.default_open_value),
                RangePart::End => shown_end.or(shown_start).or(self.default_open_value),
            };
            let active_val = active_opt.unwrap_or_default();
            let dis_t = self.disabled_time.as_ref().map_or_else(DisabledTime::default, |f| f(active_part));
            let (k_col, store_col, scope_col) = (self.key.clone(), store.clone(), scope.to_owned());
            let er_col = emit_range.clone();
            let cl_col = close_handler.clone();
            let dis_p = self.disabled_pair;
            let on_col_sel = Rc::new(move |mut s: rune::StateAccess<'_>, next: TimeValue, tx: &mut Tx| {
                if need_conf {
                    store_col.update(&scope_col, &k_col, TimeRangeUiState::default, |st| {
                        let (a, b) = st.pending.unwrap_or((shown_start, shown_end));
                        st.pending = Some(if active_part == RangePart::Start { (Some(next), b) } else { (a, Some(next)) });
                    });
                } else if active_part == RangePart::Start {
                    er_col(s.reborrow(), Some(next), cur_end, tx);
                    if !dis_p[1] {
                        store_col.update(&scope_col, &k_col, TimeRangeUiState::default, |st| st.active_part = RangePart::End);
                    } else {
                        cl_col.call(s, tx);
                    }
                } else {
                    er_col(s.reborrow(), cur_start, Some(next), tx);
                    if !dis_p[0] && cur_start.is_none() {
                        store_col.update(&scope_col, &k_col, TimeRangeUiState::default, |st| st.active_part = RangePart::Start);
                    } else if cur_start.is_some() {
                        cl_col.call(s, tx);
                    }
                }
            });
            let cols = build_time_columns(cx, &TimeColumnsCfg {
                key: &self.key, active: active_opt, spec: &spec,
                hour_step: self.hour_step, minute_step: self.minute_step, second_step: self.second_step,
                disabled_t: &dis_t, hide_disabled: self.hide_disabled_options, change_on_scroll: self.change_on_scroll,
                on_select: on_col_sel,
            });
            let mut card_col = col().child(self.parts.apply_part(TimePickerPart::Columns, cols, theme));
            if let Some(ex_fn) = self.extra_footer {
                let ex_row = row().w_full().px(12.0).py(6.0).center_y()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout().child(ex_fn(cx));
                card_col = card_col.child(self.parts.apply_part(TimePickerPart::Footer, ex_row, theme));
            }
            if self.need_confirm {
                let ok_label = &tp_loc.ok;
                let (k_ok, store_ok, scope_ok) = (self.key.clone(), store.clone(), scope.to_owned());
                let (er_ok, cl_ok) = (emit_range.clone(), close_handler.clone());
                let ok_btn = el()
                    .key(format!("{}/ok", self.key)).role("button").label(ok_label.clone()).h(24.0).px(8.0).center()
                    .radius(theme.border_radius_sm).fill(theme.primary.base).hover_fill(theme.primary.hover)
                    .press_fill(theme.primary.active).cursor(Cursor::Pointer).keyboard_focus_only()
                    .on_press(TxHandler::from_erased(move |mut s, tx| {
                        let ui = store_ok.get::<TimeRangeUiState>(&scope_ok, &k_ok).unwrap_or_default();
                        let (mut a, mut b) = ui.pending.unwrap_or((shown_start, shown_end));
                        if active_part == RangePart::Start && a.is_none() { a = Some(active_val); }
                        if active_part == RangePart::End && b.is_none() { b = Some(active_val); }
                        let confirmed_start = ui.confirmed_start_in_session;
                        if active_part == RangePart::Start && !dis_p[1] && (b.is_none() || !confirmed_start) {
                            store_ok.update(&scope_ok, &k_ok, TimeRangeUiState::default, |st| {
                                st.pending = Some((a, b));
                                st.active_part = RangePart::End;
                                st.confirmed_start_in_session = true;
                            });
                        } else if active_part == RangePart::End && !dis_p[0] && a.is_none() {
                            store_ok.update(&scope_ok, &k_ok, TimeRangeUiState::default, |st| {
                                st.pending = Some((a, b));
                                st.active_part = RangePart::Start;
                            });
                        } else {
                            store_ok.update(&scope_ok, &k_ok, TimeRangeUiState::default, |st| {
                                st.pending = None;
                                st.open_snapshot = None;
                                st.confirmed_start_in_session = false;
                            });
                            er_ok(s.reborrow(), a, b, tx);
                            cl_ok.call(s, tx);
                        }
                    }))
                    .child(text(ok_label.clone()).font(theme.font_sm()).color(theme.components.button_primary_color));
                let footer_row = row().w_full().h(38.0).px(12.0).center_y().justify_end()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.color_split).border_layout().child(ok_btn);
                card_col = card_col.child(self.parts.apply_part(TimePickerPart::Footer, footer_row, theme));
            }
            let bg = theme.color_bg_elevated;
            let mut card = card_col.key(format!("{}/card", self.key)).hit()
                .on_press(TxHandler::any(|tx: &mut Tx| tx.live_only())).radius(theme.border_radius_lg).fill(bg).instant_changes();
            if theme.dark { card = card.border(1.0, theme.color_border_secondary); }
            card = self.parts.apply_part(TimePickerPart::Popup, theme.apply_shadow(card, &theme.box_shadow_secondary), theme);

            let (side, align) = self.placement.to_side_align();
            let default_top = side == Side::Top;
            let is_top = snap.popup_flipped_top.unwrap_or(default_top);
            let pad_x = field_pad_x(size);
            let pre_w = if has_prefix { 20.0 } else { 0.0 };
            let half_w = self.width.map(|w| ((w - 2.0 * pad_x - pre_w - 32.0 - 18.0) * 0.5).max(56.0)).unwrap_or(part_min_w);
            let arrow_x = match active_part {
                RangePart::Start => pad_x + pre_w + 16.0,
                RangePart::End => pad_x + pre_w + half_w + 32.0 + 16.0,
            };
            let arrow_border = if theme.dark { theme.color_border_secondary } else { theme.color_border_secondary.alpha(0.55) };
            let arrow_sides = if is_top { [0.0, 1.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0, 1.0] };
            let arrow_anim = crate::motion::range_bar_anim(theme);
            let arrow = el().key(format!("{}/range-arrow", self.key)).w(8.0).h(8.0).radius(1.5).fill(bg)
                .border_sides(arrow_sides, arrow_border).rotate(std::f32::consts::FRAC_PI_4).inert();
            let mut arrow_strip = row().h(8.0).inert();
            let arrow = if align == Align::End {
                let right_inset = if active_part == RangePart::Start { (half_w + 32.0 + half_w).max(16.0) } else { half_w.max(16.0) };
                arrow_strip = arrow_strip.justify_end().pr(12.0);
                arrow.offset(-right_inset, 0.0).offset_motion(arrow_anim).animated_changes()
            } else {
                arrow.offset(arrow_x.max(12.0), 0.0).offset_motion(arrow_anim).animated_changes()
            };
            let arrow_strip = if is_top {
                arrow_strip.pin(Some(0.0), None, Some(0.0), Some(2.0))
            } else {
                arrow_strip.pin(Some(0.0), Some(2.0), Some(0.0), None)
            }.child(arrow);

            let (k_flip, k_any, cl_any) = (self.key.clone(), self.key.clone(), close_handler.clone());
            let (st_flip, sc_flip, st_any, sc_any) = (store.clone(), scope.to_owned(), store.clone(), scope.to_owned());
            let mut outer = col().key(format!("{}/popup", self.key)).child(card);
            outer = if is_top { outer.pb(6.0) } else { outer.pt(6.0) }.child(arrow_strip)
                .instant_changes().anchored_fit(trigger_key.clone(), side, align, 4.0)
                .focus_return(trigger_key).on_escape_handler(close_handler)
                .on_layout_any(move |pop_rect, tx| {
                    let st = st_flip.get::<TimeRangeUiState>(&sc_flip, &k_flip).unwrap_or_default();
                    if let Some(tr_rect) = st.box_rect {
                        let actually_above = pop_rect[1] + pop_rect[3] <= tr_rect[1] + 2.0;
                        if st.popup_flipped_top.unwrap_or(default_top) != actually_above {
                            st_flip.update(&sc_flip, &k_flip, TimeRangeUiState::default, |u| u.popup_flipped_top = Some(actually_above));
                            return;
                        }
                    }
                    tx.live_only();
                })
                .on_any_press_handler(rune::AnyPressHandler::from_erased(move |s, _btn, ev, tx| {
                    let in_popup = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
                    let in_box = st_any.get::<TimeRangeUiState>(&sc_any, &k_any).unwrap_or_default().box_rect
                        .is_some_and(|[x, y, w, h]| ev.window_x >= x && ev.window_x <= x + w && ev.window_y >= y && ev.window_y <= y + h);
                    if !in_popup && !in_box { cl_any.call(s, tx); } else { tx.live_only(); }
                }));
            let eff_placement = if is_top == default_top { self.placement } else if is_top { Placement::TopLeft } else { Placement::BottomLeft };
            outer = crate::motion::apply_picker_slide_transition(outer, eff_placement, theme, enter_tween.as_ref());
            cx.push_popup(outer);
        }
        let built = self.parts.apply_part(TimePickerPart::Trigger, trigger, theme);
        self.parts.apply_root(built, theme)
    }
}
