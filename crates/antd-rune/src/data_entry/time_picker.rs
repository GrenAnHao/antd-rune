//! Ant Design `TimePicker` (`Data Entry`): `HH:mm:ss` / `HH:mm` / 12-hour `hh:mm:ss AM/PM`
//! trigger + scrollable column popup (`56px` wide × `224px` tall, `28px` cells), step intervals,
//! `"Now"` / `"OK"` footer, `allow_clear`, lazy `cx.locale()`, uncontrolled fallback, and `focus_return`.

use std::rc::Rc;

use rune::{Color, Cursor, El, ScrollSpec, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_entry::input::{field_affix_color, field_pad_x, field_radius, field_text_color};
use crate::data_entry::picker::{finish_picker_popup, picker_clear_btn, style_picker_trigger};
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, ValidateStatus, Variant};

#[derive(Clone, Copy, Debug, Default)]
struct TimeUiState {
    open: bool,
    value: Option<Option<TimeValue>>,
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
}

/// `TimePicker`: `HH:mm:ss` / `HH:mm` / 12-hour trigger + scrollable column popup with
/// step intervals, `"Now"` / `"OK"` footer, `allow_clear`, lazy `cx.locale()`, and uncontrolled fallback.
pub struct TimePicker {
    key: String,
    value: Option<TimeValue>,
    now: TimeValue,
    open: Option<bool>,
    show_seconds: bool,
    use_12_hours: bool,
    hour_step: u8,
    minute_step: u8,
    second_step: u8,
    need_confirm: bool,
    show_now: bool,
    placeholder: Option<String>,
    prefix: Option<String>,
    suffix_icon: Option<IconSource>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    allow_clear: bool,
    on_toggle: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, TimeValue, &mut Tx)>>,
    on_clear: Option<rune::TxHandler>,
}

impl TimePicker {
    pub fn new(key: impl Into<String>, value: Option<TimeValue>) -> Self {
        Self {
            key: key.into(),
            value,
            now: TimeValue::new(12, 0, 0),
            open: None,
            show_seconds: true,
            use_12_hours: false,
            hour_step: 1,
            minute_step: 1,
            second_step: 1,
            need_confirm: true,
            show_now: true,
            placeholder: None,
            prefix: None,
            suffix_icon: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            allow_clear: true,
            on_toggle: None,
            on_close: None,
            on_change: None,
            on_clear: None,
        }
    }

    pub fn now(mut self, now: TimeValue) -> Self { self.now = now; self }
    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn show_seconds(mut self, show: bool) -> Self { self.show_seconds = show; self }
    pub fn use_12_hours(mut self, use12: bool) -> Self { self.use_12_hours = use12; self }
    pub fn hour_step(mut self, step: u8) -> Self { self.hour_step = step.max(1); self }
    pub fn minute_step(mut self, step: u8) -> Self { self.minute_step = step.max(1); self }
    pub fn second_step(mut self, step: u8) -> Self { self.second_step = step.max(1); self }
    pub fn need_confirm(mut self, confirm: bool) -> Self { self.need_confirm = confirm; self }
    pub fn show_now(mut self, show: bool) -> Self { self.show_now = show; self }
    pub fn placeholder(mut self, ph: impl Into<String>) -> Self { self.placeholder = Some(ph.into()); self }
    pub fn prefix(mut self, pre: impl Into<String>) -> Self { self.prefix = Some(pre.into()); self }
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self { self.suffix_icon = Some(icon.into()); self }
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
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, TimeValue, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx))); self
    }
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(rune::TxHandler::new(f)); self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let tp_loc = &cx.locale().time_picker;
        let store = cx.store();
        let scope = cx.scope();

        let placeholder = self
            .placeholder
            .unwrap_or_else(|| tp_loc.placeholder.clone());
        let now_label = tp_loc.now.clone();
        let ok_label = tp_loc.ok.clone();
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let radius = field_radius(theme, self.variant, size);
        let fg = field_text_color(theme, self.variant, self.status, self.disabled);
        let affix_c = field_affix_color(theme, self.status, self.disabled);

        let controlled_open = self.open.is_some() || self.on_toggle.is_some();
        let snap = store.get::<TimeUiState>(scope, &self.key).unwrap_or_default();
        let is_open = self.open.unwrap_or(snap.open) && !self.disabled;
        let cur_opt = if self.on_change.is_some() { self.value } else { snap.value.unwrap_or(self.value) };
        let cur = cur_opt.unwrap_or_default();
        let trigger_key = format!("{}/trigger", self.key);
        let formatted = cur_opt.map(|v| match (self.use_12_hours, self.show_seconds) {
            (true, true) => v.format_hms_12(),
            (true, false) => v.format_hm_12(),
            (false, true) => v.format_hms(),
            (false, false) => v.format_hm(),
        });

        let k_cl = self.key.clone();
        let user_close = self.on_close.take();
        let store_cl = store.clone();
        let scope_cl = scope.to_owned();
        let close_handler = rune::TxHandler::from_erased(move |s, tx| {
            store_cl.update(&scope_cl, &k_cl, TimeUiState::default, |st| {
                st.open = false;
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
                });
            }))
        } else {
            None
        };

        let k_chg = self.key.clone();
        let user_change = self.on_change.clone();
        let store_chg = store.clone();
        let scope_chg = scope.to_owned();
        let emit_change: Rc<dyn Fn(rune::StateAccess<'_>, TimeValue, &mut Tx)> = Rc::new(move |s, v, tx| {
            if let Some(cb) = &user_change {
                cb(s, v, tx);
            } else {
                store_chg.update(&scope_chg, &k_chg, TimeUiState::default, |st| {
                    st.value = Some(Some(v));
                });
            }
        });

        let mut trigger = row()
            .key(trigger_key.clone()).role("combobox").label(placeholder.clone()).expanded(is_open)
            .w_full().min_w(132.0).shrink().h(h).px(field_pad_x(size)).gap(theme.padding_xxs).center_y().radius(radius);
        if let Some(pre) = self.prefix {
            trigger = trigger.child(text(pre).font(font).color(affix_c));
        }
        trigger = trigger.child(
            text(formatted.unwrap_or(placeholder))
                .grow(1.0).truncate().font(font)
                .color(if cur_opt.is_some() { fg } else { theme.color_text_placeholder })
                .motion(rune::Spring::NONE),
        );
        if self.allow_clear && !self.disabled && cur_opt.is_some() {
            let clear_h = if let Some(cb) = self.on_clear.take() {
                Some(cb)
            } else if self.on_change.is_none() {
                let k_clr = self.key.clone();
                let store_clr = store.clone();
                let scope_clr = scope.to_owned();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    store_clr.update(&scope_clr, &k_clr, TimeUiState::default, |st| {
                        st.value = Some(None);
                    });
                }))
            } else {
                None
            };
            if let Some(ch) = clear_h {
                trigger = trigger.child(picker_clear_btn(cx, format!("{}/clear", self.key), "Clear time", ch));
            }
        }
        let suf_icon = self
            .suffix_icon
            .unwrap_or_else(|| IconSource::from(&crate::icons::CLOCK_CIRCLE));
        trigger = trigger.child(AntIcon::new(suf_icon).size(14.0).color(affix_c).build(cx));
        trigger = style_picker_trigger(cx, trigger, self.variant, self.status, self.disabled, is_open, toggle_handler);
        let enter_tween = crate::motion::sync_picker_open_motion(cx, &self.key, is_open);

        if is_open {
            cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), close_handler.clone()));
            let col_h = 360.0;
            let cell_h = 22.0;
            let is_pm = cur.hour >= 12;
            let cur_h12 = match cur.hour % 12 { 0 => 12, x => x };

            let make_num_col = |sub: &str, values: Vec<(u8, String, TimeValue)>, active: u8| {
                let mut list = col()
                    .key(format!("{}/{sub}", self.key)).w(56.0).h(col_h).padding(4.0).gap(0.0)
                    .scroll(ScrollSpec { stick_bottom: false });
                for (n, lbl, next) in values {
                    let sel = n == active;
                    let cb = emit_change.clone();
                    let cell = el()
                        .key(format!("{}/{sub}-{n}", self.key)).role("button").label(format!("{sub} {lbl}"))
                        .w_full().h(cell_h).center().radius(theme.border_radius_sm)
                        .fill(if sel { theme.primary.bg } else { Color::TRANSPARENT })
                        .hover_fill(if sel { theme.primary.bg } else { theme.color_fill_tertiary })
                        .cursor(Cursor::Pointer).keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, next, tx)))
                        .child(
                            text(lbl)
                                .font(if sel { theme.font_strong() } else { theme.font_base() })
                                .color(if sel { theme.primary.base } else { theme.color_text }),
                        );
                    list = list.child(cell);
                }
                list
            };

            let hr_items: Vec<(u8, String, TimeValue)> = if self.use_12_hours {
                let mut v = Vec::new();
                for idx in (0u8..12).step_by(self.hour_step as usize) {
                    let h12 = if idx == 0 { 12 } else { idx };
                    let h24 = (idx % 12) + if is_pm { 12 } else { 0 };
                    v.push((h12, format!("{h12:02}"), TimeValue::new(h24, cur.minute, cur.second)));
                }
                v
            } else {
                (0u8..24)
                    .step_by(self.hour_step as usize)
                    .map(|n| (n, format!("{n:02}"), TimeValue::new(n, cur.minute, cur.second)))
                    .collect()
            };
            let min_items: Vec<(u8, String, TimeValue)> = (0u8..60)
                .step_by(self.minute_step as usize)
                .map(|n| (n, format!("{n:02}"), TimeValue::new(cur.hour, n, cur.second)))
                .collect();
            let sec_items: Vec<(u8, String, TimeValue)> = (0u8..60)
                .step_by(self.second_step as usize)
                .map(|n| (n, format!("{n:02}"), TimeValue::new(cur.hour, cur.minute, n)))
                .collect();

            let mut cols = row()
                .child(make_num_col("hr", hr_items, if self.use_12_hours { cur_h12 } else { cur.hour }))
                .child(el().w(1.0).h(col_h).fill(theme.color_split))
                .child(make_num_col("min", min_items, cur.minute));
            if self.show_seconds {
                cols = cols
                    .child(el().w(1.0).h(col_h).fill(theme.color_split))
                    .child(make_num_col("sec", sec_items, cur.second));
            }
            if self.use_12_hours {
                let am_h = cur.hour % 12;
                let pm_h = am_h + 12;
                let mer_items = vec![
                    (0u8, "AM".into(), TimeValue::new(am_h, cur.minute, cur.second)),
                    (1u8, "PM".into(), TimeValue::new(pm_h, cur.minute, cur.second)),
                ];
                cols = cols
                    .child(el().w(1.0).h(col_h).fill(theme.color_split))
                    .child(make_num_col("mer", mer_items, u8::from(is_pm)));
            }

            let mut popup = col().key(format!("{}/popup", self.key)).child(cols);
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
                    let ok_btn = el()
                        .key(format!("{}/ok", self.key)).role("button").label(ok_label.clone()).px(8.0).h(24.0).center()
                        .radius(theme.border_radius_sm).fill(theme.primary.base).hover_fill(theme.primary.hover)
                        .press_fill(theme.primary.active).cursor(Cursor::Pointer).keyboard_focus_only()
                        .on_press(close_handler.clone())
                        .child(text(ok_label).font(theme.font_sm()).color(theme.components.button_primary_color));
                    footer = footer.child(ok_btn);
                }
                popup = popup.child(footer);
            }
            cx.push_popup(finish_picker_popup(
                cx,
                popup,
                trigger_key,
                Some(close_handler),
                enter_tween.as_ref(),
            ));
        }
        trigger
    }
}
