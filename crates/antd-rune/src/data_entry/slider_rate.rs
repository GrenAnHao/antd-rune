//! Ant Design `Slider` and `Rate` controls (`Data Entry`).
//!
//! `Slider` measures its live laid-out rail width via `.on_layout_any` + thread-local cache
//! and positions track/handle/dots with zero-basis flex proportionality so mouse drags track
//! strictly 1:1 across any container width and restore the initial value on Escape/cancel.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StepHandler, Tx, col, el, row,
    text,
};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, hex};

const HANDLE_SZ: f32 = 14.0;
const HANDLE_R: f32 = HANDLE_SZ * 0.5;
const DOT_SZ: f32 = 8.0;
const DOT_INSET: f32 = HANDLE_R - DOT_SZ * 0.5;

thread_local! {
    /// Last laid-out `[x, y, w, h]` of each mounted `Slider` bar keyed by `self.key`.
    static SLIDER_RECTS: RefCell<HashMap<String, [f32; 4]>> = RefCell::new(HashMap::new());
}

fn format_slider_value(v: f32, step: f32) -> String {
    if step >= 1.0 || (v - v.round()).abs() < 1e-3 {
        format!("{:.0}", v.round())
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

fn snap_slider(local_x: f32, usable: f32, min_v: f32, max_v: f32, step: f32) -> f32 {
    let ratio = ((local_x - HANDLE_R) / usable.max(1.0)).clamp(0.0, 1.0);
    let raw = min_v + ratio * (max_v - min_v).max(1e-6);
    (((raw - min_v) / step).round() * step + min_v).clamp(min_v, max_v)
}

// ─────────────────────────────────────────────────────────────────────────────
// Slider
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design horizontal `Slider` supporting 1:1 click/drag, Escape cancel, keyboard steps,
/// hover value tooltip, responsive or explicit width, and marks with aligned dots.
pub struct Slider {
    key: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    width: Option<f32>,
    disabled: bool,
    show_tooltip: bool,
    marks: Vec<(f32, String)>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
}

impl Slider {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: None,
            disabled: false,
            show_tooltip: true,
            marks: Vec::new(),
            on_change: None,
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max.max(min + 0.001);
        self
    }

    pub fn step(mut self, step: f32) -> Self { self.step = step.max(0.001); self }
    pub fn width(mut self, width: f32) -> Self { self.width = Some(width.max(48.0)); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn tooltip(mut self, show: bool) -> Self { self.show_tooltip = show; self }

    pub fn marks(mut self, marks: Vec<(f32, impl Into<String>)>) -> Self {
        self.marks = marks.into_iter().map(|(v, s)| (v, s.into())).collect();
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let span = (self.max - self.min).max(1e-6);
        let pct = ((self.value - self.min) / span).clamp(0.0, 1.0);
        let (min_v, max_v, step, val) = (self.min, self.max, self.step, self.value);

        let track_bg = if self.disabled { theme.color_text_disabled } else { theme.primary.border };
        let handle_border = if self.disabled { theme.color_text_disabled } else { theme.primary.base };

        let mut filled = el().w(0.0).grow(pct).h(4.0).radius(2.0).fill(track_bg);
        if !self.disabled {
            filled = filled.group_fill(theme.primary.border_hover);
        }
        let mut rail_track = row()
            .w_full()
            .h(4.0)
            .radius(2.0)
            .fill(theme.color_fill_tertiary)
            .child(filled)
            .child(el().w(0.0).grow(1.0 - pct).h(4.0));
        if !self.disabled {
            rail_track = rail_track.group_fill(theme.color_fill_secondary);
        }
        let rail = el().w_full().px(HANDLE_R).child(rail_track);

        let mut handle_circle = el()
            .key(format!("{}/handle", self.key))
            .w(HANDLE_SZ)
            .h(HANDLE_SZ)
            .radius(HANDLE_R)
            .fill(theme.color_bg_elevated)
            .border(2.0, handle_border)
            .border_layout();
        if !self.disabled {
            handle_circle = handle_circle.group_border(theme.primary.base).group_scale(1.14);
        }

        let mut handle_slot = el().w(HANDLE_SZ).h(HANDLE_SZ).center();
        if !self.disabled {
            handle_slot = handle_slot.child(
                el().w(24.0)
                    .h(24.0)
                    .radius(12.0)
                    .fill(theme.primary.base.alpha(0.20))
                    .absolute(-5.0, -5.0)
                    .group_opacity(0.0, 1.0)
                    .inert(),
            );
        }
        handle_slot = handle_slot.child(handle_circle);
        if self.show_tooltip && !self.disabled {
            let tip = theme.apply_shadow(
                el().min_w(28.0)
                    .px(7.0)
                    .py(2.0)
                    .center()
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_bg_spotlight)
                    .child(text(format_slider_value(val, step)).font(theme.font_sm()).color(theme.color_text_light_solid)),
                &theme.box_shadow_tertiary,
            );
            handle_slot = handle_slot.child(
                row().w(64.0).center().absolute(-25.0, -30.0).group_opacity(0.0, 1.0).inert().child(tip),
            );
        }

        let handle_layer = row()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center_y()
            .child(el().w(0.0).grow(pct).inert())
            .child(handle_slot)
            .child(el().w(0.0).grow(1.0 - pct).inert());

        let key_for_layout = self.key.clone();
        let mut bar = el()
            .key(self.key.clone())
            .role("slider")
            .label(format!("Slider {}", format_slider_value(val, step)))
            .h(24.0)
            .center_y()
            .focusable(!self.disabled)
            .on_layout_any(move |rect, tx| {
                SLIDER_RECTS.with(|m| { m.borrow_mut().insert(key_for_layout.clone(), rect); });
                tx.live_only();
            })
            .child(rail);
        bar = if self.marks.is_empty() {
            match self.width {
                Some(w) => bar.w(w),
                None => bar.w_full().min_w(120.0),
            }
        } else {
            bar.w_full()
        };

        for &(mark_val, _) in &self.marks {
            let m_pct = ((mark_val - min_v) / span).clamp(0.0, 1.0);
            let active = mark_val <= val + 1e-4;
            let dot_c = if self.disabled {
                theme.color_text_disabled
            } else if active {
                theme.primary.border
            } else {
                theme.color_border_secondary
            };
            let mut dot = el().w(DOT_SZ).h(DOT_SZ).radius(DOT_SZ * 0.5).fill(theme.color_bg_elevated).border(2.0, dot_c).border_layout();
            if !self.disabled {
                dot = dot.group_border(if active { theme.primary.border_hover } else { theme.color_border });
            }
            bar = bar.child(
                row()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .px(DOT_INSET)
                    .center_y()
                    .inert()
                    .child(el().w(0.0).grow(m_pct))
                    .child(dot)
                    .child(el().w(0.0).grow(1.0 - m_pct)),
            );
        }
        bar = bar.child(handle_layer);

        if !self.disabled {
            bar = bar.hover_group().cursor(Cursor::Pointer);
            if let Some(cb) = self.on_change.clone() {
                let (cb_key, cb_drag) = (cb.clone(), cb.clone());
                let (focus_key, key_for_drag) = (self.key.clone(), self.key.clone());
                bar = bar
                    .on_step_handler(StepHandler::from_erased(move |s, delta, tx| {
                        cb(s, (val + (delta as f32) * step).clamp(min_v, max_v), tx);
                    }))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
                        Key::Right | Key::Up => { cb_key(s, (val + step).clamp(min_v, max_v), tx); true }
                        Key::Left | Key::Down => { cb_key(s, (val - step).clamp(min_v, max_v), tx); true }
                        Key::Home => { cb_key(s, min_v, tx); true }
                        Key::End => { cb_key(s, max_v, tx); true }
                        _ => false,
                    }))
                    .on_drag_handler(DragHandler::from_erased(move |s, d: &mut Drag, tx| {
                        if d.phase == Phase::Down {
                            let measured_w = SLIDER_RECTS
                                .with(|m| m.borrow().get(&key_for_drag).copied())
                                .map(|r| r[2])
                                .filter(|&w| w > HANDLE_SZ + 1.0)
                                .unwrap_or_else(|| d.w.max(HANDLE_SZ + 1.0));
                            let usable = (measured_w - HANDLE_SZ).max(1.0);
                            d.data = val;
                            d.set_data_xy([val, usable]);
                            tx.focus(&focus_key, false);
                            cb_drag(s, snap_slider(d.x, usable, min_v, max_v, step), tx);
                            return;
                        }
                        let [start_val, usable] = d.data_xy();
                        if d.cancelled() {
                            cb_drag(s, start_val.clamp(min_v, max_v), tx);
                            return;
                        }
                        cb_drag(s, snap_slider(d.start_x + d.dx, usable, min_v, max_v, step), tx);
                    }));
            }
        } else {
            bar = bar.disabled(true).cursor(Cursor::NotAllowed);
        }

        if self.marks.is_empty() {
            return bar;
        }

        let mut marks_layer = el().w_full().h(20.0);
        for (mark_val, label) in self.marks {
            let m_pct = ((mark_val - min_v) / span).clamp(0.0, 1.0);
            let active = mark_val <= val + 1e-4;
            let fg = if self.disabled {
                theme.color_text_disabled
            } else if active {
                theme.color_text
            } else {
                theme.color_text_tertiary
            };
            let mut lbl = text(label).font(theme.font_sm()).color(fg);
            if !self.disabled {
                if let Some(cb) = self.on_change.clone() {
                    let target = mark_val.clamp(min_v, max_v);
                    lbl = lbl.cursor(Cursor::Pointer).on_press(rune::TxHandler::from_erased(move |s, tx| cb(s, target, tx)));
                }
            }
            marks_layer = marks_layer.child(
                row()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center_y()
                    .child(el().w(0.0).grow(m_pct).inert())
                    .child(lbl)
                    .child(el().w(0.0).grow(1.0 - m_pct).inert()),
            );
        }
        let outer = match self.width {
            Some(w) => col().w(w),
            None => col().w_full().min_w(120.0),
        };
        outer.gap(2.0).child(bar).child(marks_layer)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Rate
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Rate` 5-star interactive rating control (supports `allow_half` and keyboard arrows).
pub struct Rate {
    key: String,
    value: f32,
    count: usize,
    size: Option<ComponentSize>,
    allow_half: bool,
    allow_clear: bool,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
}

impl Rate {
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            value,
            count: 5,
            size: None,
            allow_half: false,
            allow_clear: true,
            disabled: false,
            on_change: None,
        }
    }

    pub fn count(mut self, count: usize) -> Self { self.count = count.clamp(1, 10); self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn allow_half(mut self, allow: bool) -> Self { self.allow_half = allow; self }
    pub fn allow_clear(mut self, allow: bool) -> Self { self.allow_clear = allow; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let active_gold = hex(0xFADB14);
        let inactive = theme.color_fill_secondary;
        let star_sz = match self.size.unwrap_or(ComponentSize::Middle) {
            ComponentSize::Small => (theme.control_height_sm * 0.625).round(),
            ComponentSize::Middle => (theme.control_height * 0.625).round(),
            ComponentSize::Large => (theme.control_height_lg * 0.625).round(),
        };
        let half_w = star_sz * 0.5;
        let max_stars = self.count as f32;
        let step_r = if self.allow_half { 0.5 } else { 1.0 };
        let cur_val = self.value;

        let mut r = row().key(self.key.clone()).role("radiogroup").label("Rating").w_fit().gap(8.0).center_y();
        for idx in 1..=self.count {
            let f_idx = idx as f32;
            let full = self.value >= f_idx - 0.05;
            let half = self.allow_half && !full && self.value >= f_idx - 0.55;
            let full_target = if self.allow_clear && (self.value - f_idx).abs() < 0.01 { 0.0 } else { f_idx };

            let mut star = el()
                .key(format!("{}/star-{idx}", self.key))
                .role("radio")
                .label(format!("{idx} stars"))
                .checked(full || half)
                .w(star_sz)
                .h(star_sz)
                .center()
                .focusable(!self.disabled)
                .keyboard_focus_only()
                .child(AntIcon::new(&crate::icons::STAR_FILLED).size(star_sz).color(if full { active_gold } else { inactive }).build(theme));

            if half {
                star = star.child(
                    el().w(half_w).h(star_sz).absolute(0.0, 0.0).clip_rounded(0.0).child(
                        el().w(star_sz).h(star_sz).center().child(
                            AntIcon::new(&crate::icons::STAR_FILLED).size(star_sz).color(active_gold).build(theme),
                        ),
                    ),
                );
            }

            if !self.disabled {
                star = star.cursor(Cursor::Pointer).hover_scale(1.1);
                if let Some(h) = self.on_change.clone() {
                    let (h_star, h_key) = (h.clone(), h.clone());
                    star = star
                        .on_press(rune::TxHandler::from_erased(move |s, tx| h_star(s, full_target, tx)))
                        .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match ev.key {
                            Key::Right | Key::Up => { h_key(s, (cur_val + step_r).clamp(0.0, max_stars), tx); true }
                            Key::Left | Key::Down => { h_key(s, (cur_val - step_r).clamp(0.0, max_stars), tx); true }
                            Key::Home => { h_key(s, 0.0, tx); true }
                            Key::End => { h_key(s, max_stars, tx); true }
                            _ => false,
                        }));

                    if self.allow_half {
                        let half_val = f_idx - 0.5;
                        let half_target = if self.allow_clear && (self.value - half_val).abs() < 0.01 { 0.0 } else { half_val };
                        let (h_left, h_right) = (h.clone(), h);
                        let left_zone = el()
                            .key(format!("{}/star-{idx}-half", self.key))
                            .role("button")
                            .label(format!("{half_val:.1} stars"))
                            .w(half_w)
                            .h(star_sz)
                            .absolute(0.0, 0.0)
                            .cursor(Cursor::Pointer)
                            .focusable(false)
                            .on_press(rune::TxHandler::from_erased(move |s, tx| h_left(s, half_target, tx)));
                        let right_zone = el()
                            .key(format!("{}/star-{idx}-full", self.key))
                            .role("button")
                            .label(format!("{idx} stars"))
                            .w(half_w)
                            .h(star_sz)
                            .absolute(half_w, 0.0)
                            .cursor(Cursor::Pointer)
                            .focusable(false)
                            .on_press(rune::TxHandler::from_erased(move |s, tx| h_right(s, full_target, tx)));
                        star = star.child(left_zone).child(right_zone);
                    }
                }
            } else {
                star = star.disabled(true).cursor(Cursor::NotAllowed);
            }
            r = r.child(star);
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_root::AntApp;
    use crate::data_display::{Badge, ColumnWidth, QrCode, QrStatus, SortOrder, Table, TableColumn, Tag};
    use crate::data_entry::{
        CalendarDate, ChoiceOption, DatePicker, Input, InputNumber, RadioGroup, RadioOptionType,
        RangePicker, SearchInput, Switch, TimePicker, TimeValue, Transfer, TransferItem, TransferState,
    };
    use crate::overlay::OverlayLayer;
    use crate::types::PresetColor;
    use rune::{AppSpec, Cx, Env, TextEdit};

    struct AuditState {
        txt: TextEdit, num: f64, radio: String, sw: bool, slider: f32, rate: f32,
        date: Option<CalendarDate>, date_view: CalendarDate, date_open: bool,
        r_start: Option<CalendarDate>, r_end: Option<CalendarDate>, r_open: bool,
        time: Option<TimeValue>, time_open: bool, transfer: TransferState,
        tbl_sel: Vec<String>, tbl_sort: Option<(&'static str, SortOrder)>, qr_refreshed: usize,
    }

    fn init_state() -> AuditState {
        AuditState {
            txt: TextEdit::default(), num: 0.0, radio: "a".into(), sw: false, slider: 10.0, rate: 1.5,
            date: None, date_view: CalendarDate::new(2026, 6, 1), date_open: false,
            r_start: None, r_end: None, r_open: false, time: None, time_open: false,
            transfer: TransferState::default(), tbl_sel: Vec::new(), tbl_sort: None, qr_refreshed: 0,
        }
    }

    fn view_audit(s: &AuditState, _cx: &mut Cx<AuditState>) -> El {
        let theme = AntTheme::light();
        let mut layer = OverlayLayer::new();
        let rows: Vec<(&'static str, &'static str)> = vec![("r1", "Alpha"), ("r2", "Beta")];

        let page = col()
            .w(500.0)
            .gap(8.0)
            .child(Input::new("a-inp", &s.txt).addon_before("https://").addon_after(".com").on_edit(|st: &mut AuditState| &mut st.txt).build(&theme))
            .child(SearchInput::new("a-search", &s.txt).enter_button("Go").on_edit(|st: &mut AuditState| &mut st.txt).build(&theme))
            .child(InputNumber::new("a-num", s.num).min(-50.0).max(100.0).step(5.0).on_change(|st: &mut AuditState, v, _| st.num = v).build(&theme))
            .child(
                RadioGroup::new("a-rg", vec![ChoiceOption::new("a", "A"), ChoiceOption::new("b", "B"), ChoiceOption::new("c", "C")], s.radio.clone())
                    .option_type(RadioOptionType::Button)
                    .on_change(|st: &mut AuditState, v, _| st.radio = v.to_owned())
                    .build(&theme),
            )
            .child(Switch::new("a-sw", s.sw).on_change(|st: &mut AuditState| st.sw = !st.sw).build(&theme))
            .child(Slider::new("a-sl", s.slider).width(200.0).step(10.0).on_change(|st: &mut AuditState, v, _| st.slider = v).build(&theme))
            .child(Rate::new("a-rate", s.rate).allow_half(true).on_change(|st: &mut AuditState, v, _| st.rate = v).build(&theme))
            .child(
                DatePicker::new("a-dp", s.date, s.date_view)
                    .open(s.date_open)
                    .on_toggle(|st: &mut AuditState| st.date_open = !st.date_open)
                    .on_close(|st: &mut AuditState, _| st.date_open = false)
                    .on_change(|st: &mut AuditState, d, _| st.date = d)
                    .on_view_change(|st: &mut AuditState, v, _| st.date_view = v)
                    .build(&theme, &mut layer),
            )
            .child(
                RangePicker::new("a-rp", s.r_start, s.r_end, CalendarDate::new(2026, 12, 1))
                    .open(s.r_open)
                    .on_toggle(|st: &mut AuditState| st.r_open = !st.r_open)
                    .on_close(|st: &mut AuditState, _| st.r_open = false)
                    .on_pick(|st: &mut AuditState, d, _| {
                        if st.r_start.is_none() || st.r_end.is_some() { (st.r_start, st.r_end) = (Some(d), None); } else { st.r_end = Some(d); }
                    })
                    .build(&theme, &mut layer),
            )
            .child(
                TimePicker::new("a-tp", s.time)
                    .open(s.time_open)
                    .on_toggle(|st: &mut AuditState| st.time_open = !st.time_open)
                    .on_close(|st: &mut AuditState, _| st.time_open = false)
                    .on_change(|st: &mut AuditState, t, _| st.time = Some(t))
                    .build(&theme, &mut layer),
            )
            .child(
                Transfer::new("a-tr", vec![TransferItem::new("k1", "One"), TransferItem::new("k2", "Two")])
                    .on_toggle_item(|st: &mut AuditState, right, k, _| if right { st.transfer.toggle_right(k) } else { st.transfer.toggle_left(k) })
                    .on_toggle_all(|st: &mut AuditState, right, _| {
                        if right {
                            let rk = st.transfer.target_keys.clone();
                            st.transfer.toggle_all_right(&rk);
                        } else {
                            let lk: Vec<&str> = ["k1", "k2"].into_iter().filter(|k| !st.transfer.target_keys.iter().any(|t| t == k)).collect();
                            st.transfer.toggle_all_left(&lk);
                        }
                    })
                    .on_move(|st: &mut AuditState, to_r, _| if to_r { st.transfer.move_to_right() } else { st.transfer.move_to_left() })
                    .build(&s.transfer, &theme),
            )
            .child(
                Table::new("a-tbl", vec![TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &(&str, &str)| r.1.into()).sortable(true)], &rows, |r| r.0.into())
                    .row_selection(&s.tbl_sel)
                    .sort_opt(s.tbl_sort)
                    .on_toggle_all(|st: &mut AuditState, _| if st.tbl_sel.len() == 2 { st.tbl_sel.clear() } else { st.tbl_sel = vec!["r1".into(), "r2".into()] })
                    .on_toggle_row(|st: &mut AuditState, k, _| {
                        if let Some(p) = st.tbl_sel.iter().position(|x| x == k) { st.tbl_sel.remove(p); } else { st.tbl_sel.push(k.to_owned()); }
                    })
                    .on_sort(|st: &mut AuditState, _, _| st.tbl_sort = Some(("name", SortOrder::Ascend)))
                    .build(&theme),
            )
            .child(Tag::new("v6.7.0").key("a-tag").preset(PresetColor::Green).build(&theme))
            .child(Badge::count(5, el().w(32.0).h(32.0)).key("a-badge").build(&theme))
            .child(QrCode::new("a-qr", "https://ant.design").status(QrStatus::Expired).on_refresh(|st: &mut AuditState| st.qr_refreshed += 1).build(&theme));

        AntApp::new(page, layer).build(&theme)
    }

    #[test]
    fn headless_data_components_interactions_and_intrinsic_sizing() {
        let app = rune::App::new(AppSpec::new("audit", (1024.0, 1400.0), init_state, view_audit));
        let mut rt = app.headless_runtime((1024.0, 1400.0), Env::new(false, 1.0));
        for _ in 0..18 { rt.frame(0.016); }
        assert!(rt.duplicate_keys().is_empty());

        let tag_w = rt.presented("a-tag").unwrap().0[2];
        assert!(tag_w > 20.0 && tag_w < 120.0, "Tag stretched to {tag_w}");

        rt.click("a-num"); rt.frame(0.016);
        rt.key(KeyEvent::from(Key::Text("4".into()))); rt.frame(0.016);
        rt.key(KeyEvent::from(Key::Text("5".into()))); rt.frame(0.016);
        assert_eq!(rt.state.num, 45.0);
        rt.key(KeyEvent::from(Key::Backspace)); rt.frame(0.016);
        assert_eq!(rt.state.num, 4.0);
        rt.click("a-num/up"); rt.frame(0.016);
        assert_eq!(rt.state.num, 9.0);

        rt.click("a-rate/star-4-half"); rt.frame(0.016);
        assert!((rt.state.rate - 3.5).abs() < 0.01);
        rt.click("a-rate/star-4-full"); rt.frame(0.016);
        assert!((rt.state.rate - 4.0).abs() < 0.01);

        let sl_rect = rt.presented("a-sl").unwrap().0;
        rt.pointer_down(sl_rect[0] + sl_rect[2] * 0.75, sl_rect[1] + sl_rect[3] * 0.5); rt.frame(0.016);
        assert!((rt.state.slider - 80.0).abs() <= 10.0);
        rt.pointer_up(sl_rect[0] + sl_rect[2] * 0.75, sl_rect[1] + sl_rect[3] * 0.5); rt.frame(0.016);

        rt.click("a-dp/trigger"); rt.frame(0.016);
        rt.click("a-dp/ny"); rt.frame(0.016);
        assert_eq!(rt.state.date_view.year, 2027);
        rt.click("a-dp/today"); rt.frame(0.016);
        assert_eq!(rt.state.date, Some(CalendarDate::new(2026, 12, 12)));
        assert!(!rt.state.date_open);

        rt.click("a-rp/trigger"); rt.frame(0.016);
        rt.click("a-rp-l/d-5"); rt.frame(0.016);
        assert!(rt.state.r_open);
        rt.click("a-rp-l/d-15"); rt.frame(0.016);
        assert_eq!(rt.state.r_start, Some(CalendarDate::new(2026, 12, 5)));
        assert_eq!(rt.state.r_end, Some(CalendarDate::new(2026, 12, 15)));
        assert!(!rt.state.r_open);

        rt.click("a-tp/trigger"); rt.frame(0.016);
        rt.click("a-tp/hr-3"); rt.frame(0.016);
        rt.click("a-tp/ok"); rt.frame(0.016);
        assert!(!rt.state.time_open);
        assert_eq!(rt.state.time, Some(TimeValue::new(3, 0, 0)));
        rt.click("a-tp/trigger"); rt.frame(0.016);
        rt.click("a-tp/now"); rt.frame(0.016);
        assert!(!rt.state.time_open);
        assert_eq!(rt.state.time, Some(TimeValue::new(12, 0, 0)));

        rt.click("a-tr/left-all"); rt.frame(0.016);
        assert_eq!(rt.state.transfer.left_checked.len(), 2);
        rt.click("a-tr/to-right"); rt.frame(0.016);
        assert_eq!(rt.state.transfer.target_keys.len(), 2);

        rt.click("a-tbl/sel-all"); rt.frame(0.016);
        assert_eq!(rt.state.tbl_sel.len(), 2);
        rt.click("a-tbl/sel-all"); rt.frame(0.016);
        assert!(rt.state.tbl_sel.is_empty());

        rt.click("a-qr/refresh"); rt.frame(0.016);
        assert_eq!(rt.state.qr_refreshed, 1);
        assert!(rt.duplicate_keys().is_empty());
    }

    #[test]
    fn slider_tracks_mouse_one_to_one_at_arbitrary_width_and_cancels_on_escape() {
        struct S { val: f32, rate: f32 }
        fn view(s: &S, _cx: &mut Cx<S>) -> El {
            let theme = AntTheme::light();
            col().w_full().h_full().items_start().child(
                col()
                    .w(480.0)
                    .padding(20.0)
                    .gap(16.0)
                    .child(
                        Slider::new("drag-sl", s.val)
                            .step(0.1)
                            .marks(vec![(0.0, "0"), (50.0, "50"), (100.0, "100")])
                            .on_change(|st: &mut S, v, _| st.val = v)
                            .build(&theme),
                    )
                    .child(Rate::new("kb-rate", s.rate).allow_half(true).on_change(|st: &mut S, v, _| st.rate = v).build(&theme)),
            )
        }

        let app = rune::App::new(AppSpec::new("sl-1to1", (640.0, 240.0), || S { val: 25.0, rate: 2.0 }, view));
        let mut rt = app.headless_runtime((640.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);

        let bar = rt.presented("drag-sl").unwrap().0;
        assert!((bar[2] - 440.0).abs() <= 1.0, "expected responsive 440px bar, got {bar:?}");
        let h0 = rt.presented("drag-sl/handle").unwrap().0;
        let cx0 = h0[0] + h0[2] * 0.5;
        let cy = bar[1] + bar[3] * 0.5;

        // Drag handle right by +110px -> handle center must travel strictly +110px (<= 1.5px tolerance)
        rt.pointer_down(cx0, cy); rt.frame(0.032);
        rt.pointer_move(cx0 + 110.0, cy); rt.frame(0.048);
        rt.pointer_up(cx0 + 110.0, cy); rt.frame(0.064);

        let h1 = rt.presented("drag-sl/handle").unwrap().0;
        let cx1 = h1[0] + h1[2] * 0.5;
        assert!((cx1 - (cx0 + 110.0)).abs() <= 1.5, "Slider drifted! expected {}, got {}", cx0 + 110.0, cx1);

        // Start a drag and press Escape -> restores previous value
        let saved = rt.state.val;
        rt.pointer_down(cx1, cy); rt.frame(0.080);
        rt.pointer_move(cx1 + 140.0, cy); rt.frame(0.096);
        assert!((rt.state.val - saved).abs() > 10.0);
        rt.key(KeyEvent::from(Key::Escape)); rt.frame(0.112);
        assert!((rt.state.val - saved).abs() < 0.01, "Escape must restore {saved}, got {}", rt.state.val);

        // Keyboard arrows on Rate
        rt.key(KeyEvent::from(Key::Tab)); rt.frame(0.128);
        rt.key(KeyEvent::from(Key::Right)); rt.frame(0.144);
        assert!((rt.state.rate - 2.5).abs() < 0.01, "Rate Right arrow expected 2.5, got {}", rt.state.rate);
    }
}
