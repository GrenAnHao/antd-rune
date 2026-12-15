//! Ant Design `Slider` (single, dual-thumb range, multi-handle, editable add/remove, horizontal &
//! vertical, marks, tooltip, reverse, draggable track, per-handle disable, `SliderPart`) and `Rate`.

#[path = "rate.rs"]
mod rate;
#[path = "slider_build.rs"]
mod slider_build;
#[path = "slider_drag.rs"]
mod slider_drag;
#[path = "slider_types.rs"]
mod slider_types;

pub use rate::{Rate, RatePart};
pub use slider_types::SliderPart;

use std::rc::Rc;

use rune::{Color, El, Tx};

use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use slider_build::build_slider;
use slider_types::{
    MultiEmit, SliderMark, SliderRenderSpec, SliderUiState, TipFormat, TooltipMode,
};

/// Ant Design `Slider` supporting single, dual-thumb range, 2+ multi-handle, `editable` dynamic
/// add/remove handles, per-handle `disabled_handles`, horizontal & vertical orientations, reverse
/// axis, 1:1 mouse drag with Escape cancel, keyboard steps, marks, `tip_formatter`,
/// `on_change_complete`, `SliderPart`, and uncontrolled fallback.
pub struct Slider {
    key: String,
    values: Vec<f32>,
    range_mode: bool,
    multi_mode: bool,
    min: f32,
    max: f32,
    step: f32,
    width: Option<f32>,
    height: Option<f32>,
    disabled: bool,
    disabled_handles: Vec<bool>,
    included: bool,
    reverse: bool,
    vertical: bool,
    dots: bool,
    marks_only: bool,
    draggable_track: bool,
    editable: bool,
    min_count: usize,
    max_count: Option<usize>,
    tooltip_mode: TooltipMode,
    tip_format: TipFormat,
    marks: Vec<SliderMark>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_range_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, f32, &mut Tx)>>,
    on_multi_change: Option<MultiEmit>,
    on_change_complete: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_range_change_complete: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, f32, &mut Tx)>>,
    on_multi_change_complete: Option<MultiEmit>,
    parts: PartModifiers<SliderPart>,
}

impl Slider {
    /// Creates a single-thumb `Slider` initialized at `value`.
    pub fn new(key: impl Into<String>, value: f32) -> Self {
        Self {
            key: key.into(),
            values: vec![value],
            range_mode: false,
            multi_mode: false,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: None,
            height: None,
            disabled: false,
            disabled_handles: Vec::new(),
            included: true,
            reverse: false,
            vertical: false,
            dots: false,
            marks_only: false,
            draggable_track: false,
            editable: false,
            min_count: 1,
            max_count: None,
            tooltip_mode: TooltipMode::Hover,
            tip_format: TipFormat::Default,
            marks: Vec::new(),
            on_change: None,
            on_range_change: None,
            on_multi_change: None,
            on_change_complete: None,
            on_range_change_complete: None,
            on_multi_change_complete: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a dual-thumb range `Slider` initialized at `(low, high)`.
    pub fn new_range(key: impl Into<String>, low: f32, high: f32) -> Self {
        let mut s = Self::new(key, low);
        s.values = vec![low.min(high), low.max(high)];
        s.range_mode = true;
        s
    }

    /// Creates a multi-handle range `Slider` initialized with 2+ sorted stops (`multiple`).
    pub fn new_multi(key: impl Into<String>, values: Vec<f32>) -> Self {
        let mut sorted = if values.is_empty() { vec![0.0] } else { values };
        sorted.sort_by(f32::total_cmp);
        let first = sorted[0];
        let mut s = Self::new(key, first);
        s.values = sorted;
        s.range_mode = true;
        s.multi_mode = true;
        s
    }

    /// Switches this `Slider` into dual-thumb range mode with `(low, high)`.
    pub fn values(mut self, low: f32, high: f32) -> Self {
        self.values = vec![low.min(high), low.max(high)];
        self.range_mode = true;
        self
    }

    /// Configures 2+ multi-handle values (`range` mode).
    pub fn multi_values(mut self, mut vals: Vec<f32>) -> Self {
        if vals.is_empty() {
            vals.push(self.min);
        }
        vals.sort_by(f32::total_cmp);
        self.values = vals;
        self.range_mode = true;
        self.multi_mode = true;
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max.max(min + 0.001);
        self
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        if self.max <= min {
            self.max = min + 1.0;
        }
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max.max(self.min + 0.001);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step.max(0.001);
        self
    }

    pub fn width(mut self, width: f32) -> Self { self.width = Some(width.max(48.0)); self }
    pub fn height(mut self, height: f32) -> Self { self.height = Some(height.max(64.0)); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn disabled_handles(mut self, per_handle: Vec<bool>) -> Self { self.disabled_handles = per_handle; self }
    pub fn included(mut self, included: bool) -> Self { self.included = included; self }
    pub fn reverse(mut self, reverse: bool) -> Self { self.reverse = reverse; self }
    pub fn vertical(mut self, vertical: bool) -> Self { self.vertical = vertical; self }
    pub fn dots(mut self, dots: bool) -> Self { self.dots = dots; self }
    pub fn marks_only(mut self, only: bool) -> Self { self.marks_only = only; self }
    pub fn draggable_track(mut self, draggable: bool) -> Self { self.draggable_track = draggable; self }
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        if editable {
            self.range_mode = true;
            self.multi_mode = true;
        }
        self
    }
    pub fn min_count(mut self, min_c: usize) -> Self { self.min_count = min_c.max(1); self }
    pub fn max_count(mut self, max_c: usize) -> Self { self.max_count = Some(max_c.max(1)); self }

    pub fn tooltip(mut self, show: bool) -> Self {
        self.tooltip_mode = if show { TooltipMode::Hover } else { TooltipMode::Hidden };
        self
    }

    pub fn tooltip_open(mut self, open: bool) -> Self {
        self.tooltip_mode = if open { TooltipMode::Always } else { TooltipMode::Hidden };
        self
    }

    pub fn tip_formatter(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.tip_format = TipFormat::Custom(Rc::new(f));
        self
    }

    /// Disables the handle tooltip (`tooltip={{ formatter: null }}`).
    pub fn tip_formatter_none(mut self) -> Self {
        self.tip_format = TipFormat::Hidden;
        self
    }

    pub fn marks(mut self, marks: Vec<(f32, impl Into<String>)>) -> Self {
        self.marks = marks
            .into_iter()
            .map(|(value, label)| SliderMark { value, label: label.into(), color: None, strong: false })
            .collect();
        self
    }

    pub fn mark_styled(mut self, value: f32, label: impl Into<String>, color: Color, strong: bool) -> Self {
        self.marks.push(SliderMark { value, label: label.into(), color: Some(color), strong });
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_range_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32, &mut Tx) + 'static) -> Self {
        self.on_range_change = Some(Rc::new(move |s: rune::StateAccess<'_>, lo, hi, tx| f(s.downcast::<S>(), lo, hi, tx)));
        self
    }

    pub fn on_multi_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<f32>, &mut Tx) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |s: rune::StateAccess<'_>, vals, tx| f(s.downcast::<S>(), vals, tx)));
        self
    }

    pub fn on_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change_complete = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn on_range_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, f32, f32, &mut Tx) + 'static) -> Self {
        self.on_range_change_complete = Some(Rc::new(move |s: rune::StateAccess<'_>, lo, hi, tx| f(s.downcast::<S>(), lo, hi, tx)));
        self
    }

    pub fn on_multi_change_complete<S: 'static>(mut self, f: impl Fn(&mut S, Vec<f32>, &mut Tx) + 'static) -> Self {
        self.on_multi_change_complete = Some(Rc::new(move |s: rune::StateAccess<'_>, vals, tx| f(s.downcast::<S>(), vals, tx)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<SliderPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: SliderPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let store = cx.store();
        let scope = cx.scope();

        let controlled_val =
            self.on_change.is_some() || self.on_range_change.is_some() || self.on_multi_change.is_some();
        let cur_values = if controlled_val {
            self.values
        } else {
            store
                .get::<SliderUiState>(scope, &self.key)
                .and_then(|u| u.values)
                .unwrap_or(self.values)
        };

        let (k_e, store_e, scope_e) = (self.key.clone(), store.clone(), scope.to_owned());
        let (uc_s, uc_r, uc_m) = (self.on_change, self.on_range_change, self.on_multi_change);
        let emit_live: MultiEmit = Rc::new(move |mut s, vals, tx| {
            if let Some(cb) = &uc_m {
                cb(s.reborrow(), vals.clone(), tx);
            } else if let Some(cb) = &uc_r {
                let lo = vals.first().copied().unwrap_or(0.0);
                let hi = vals.last().copied().unwrap_or(lo);
                cb(s.reborrow(), lo, hi, tx);
            } else if let Some(cb) = &uc_s {
                cb(s.reborrow(), vals.first().copied().unwrap_or(0.0), tx);
            } else {
                store_e.update(&scope_e, &k_e, SliderUiState::default, |u| u.values = Some(vals));
            }
        });

        let (ud_s, ud_r, ud_m) = (
            self.on_change_complete,
            self.on_range_change_complete,
            self.on_multi_change_complete,
        );
        let emit_done: MultiEmit = Rc::new(move |mut s, vals, tx| {
            if let Some(cb) = &ud_m {
                cb(s.reborrow(), vals.clone(), tx);
            }
            if let Some(cb) = &ud_r {
                let lo = vals.first().copied().unwrap_or(0.0);
                let hi = vals.last().copied().unwrap_or(lo);
                cb(s.reborrow(), lo, hi, tx);
            }
            if let Some(cb) = &ud_s {
                cb(s, vals.first().copied().unwrap_or(0.0), tx);
            }
        });

        let spec = SliderRenderSpec {
            key: self.key,
            min: self.min,
            max: self.max,
            step: self.step,
            width: self.width,
            height: self.height,
            disabled: self.disabled,
            disabled_handles: self.disabled_handles,
            included: self.included,
            reverse: self.reverse,
            vertical: self.vertical,
            dots: self.dots,
            marks_only: self.marks_only,
            draggable_track: self.draggable_track,
            editable: self.editable,
            min_count: self.min_count,
            max_count: self.max_count,
            single_handle_key: !self.range_mode && !self.multi_mode && !self.editable,
            tooltip_mode: self.tooltip_mode,
            tip_format: self.tip_format,
            marks: self.marks,
            parts: self.parts,
        };
        build_slider(spec, cur_values, emit_live, emit_done, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::AntLocale;
    use crate::store::WidgetStore;
    use crate::theme::AntTheme;
    use antd_primitives::host::HeadlessHost;
    use rune::{AppSpec, Cx, Env, Key, KeyEvent, col};

    #[cfg(feature = "data-display")]
    use crate::app_root::AntApp;
    #[cfg(feature = "data-display")]
    use crate::data_display::{Badge, ColumnWidth, QrCode, QrStatus, SortOrder, Table, TableColumn, Tag};
    #[cfg(feature = "data-display")]
    use crate::data_entry::{
        CalendarDate, ChoiceOption, DatePicker, Input, InputNumber, RadioGroup, RadioOptionType,
        RangePicker, SearchInput, Switch, TimePicker, TimeValue, Transfer, TransferItem, TransferState,
    };
    #[cfg(feature = "data-display")]
    use crate::types::PresetColor;
    #[cfg(feature = "data-display")]
    use rune::{TextEdit, el};

    #[cfg(feature = "data-display")]
    struct AuditState {
        store: WidgetStore,
        txt: TextEdit, num: f64, radio: String, sw: bool, slider: f32, rate: f32,
        date: Option<CalendarDate>, date_view: CalendarDate, date_open: bool,
        r_start: Option<CalendarDate>, r_end: Option<CalendarDate>, r_open: bool,
        time: Option<TimeValue>, time_open: bool, transfer: TransferState,
        tbl_sel: Vec<String>, tbl_sort: Option<(&'static str, SortOrder)>, qr_refreshed: usize,
    }

    #[cfg(feature = "data-display")]
    fn init_state() -> AuditState {
        AuditState {
            store: WidgetStore::new(),
            txt: TextEdit::default(), num: 0.0, radio: "a".into(), sw: false, slider: 10.0, rate: 1.5,
            date: None, date_view: CalendarDate::new(2026, 6, 1), date_open: false,
            r_start: None, r_end: None, r_open: false, time: None, time_open: false,
            transfer: TransferState::default(), tbl_sel: Vec::new(), tbl_sort: None, qr_refreshed: 0,
        }
    }

    #[cfg(feature = "data-display")]
    fn view_audit(s: &AuditState, _cx: &mut Cx<AuditState>) -> El {
        let ui_cx = UiCtx::new(AntTheme::light(), AntLocale::en_us(), s.store.clone(), Rc::new(HeadlessHost::new()));
        let rows: Vec<(&'static str, &'static str)> = vec![("r1", "Alpha"), ("r2", "Beta")];
        let page = col().w(500.0).gap(8.0)
            .child(Input::new("a-inp", &s.txt).addon_before("https://").addon_after(".com").on_edit(|st: &mut AuditState| &mut st.txt).build(&ui_cx))
            .child(SearchInput::new("a-search", &s.txt).enter_button("Go").on_edit(|st: &mut AuditState| &mut st.txt).build(&ui_cx))
            .child(InputNumber::new("a-num", s.num).min(-50.0).max(100.0).step(5.0).on_change(|st: &mut AuditState, v, _| st.num = v).build(&ui_cx))
            .child(RadioGroup::new("a-rg", vec![ChoiceOption::new("a", "A"), ChoiceOption::new("b", "B"), ChoiceOption::new("c", "C")], s.radio.clone()).option_type(RadioOptionType::Button).on_change(|st: &mut AuditState, v, _| st.radio = v.to_owned()).build(&ui_cx))
            .child(Switch::new("a-sw", s.sw).on_change(|st: &mut AuditState| st.sw = !st.sw).build(&ui_cx))
            .child(Slider::new("a-sl", s.slider).width(200.0).step(10.0).on_change(|st: &mut AuditState, v, _| st.slider = v).build(&ui_cx))
            .child(Rate::new("a-rate", s.rate).allow_half(true).on_change(|st: &mut AuditState, v, _| st.rate = v).build(&ui_cx))
            .child(DatePicker::new("a-dp", s.date, s.date_view).open(s.date_open).on_toggle(|st: &mut AuditState| st.date_open = !st.date_open).on_close(|st: &mut AuditState, _| st.date_open = false).on_change(|st: &mut AuditState, d, _| st.date = d).on_view_change(|st: &mut AuditState, v, _| st.date_view = v).build(&ui_cx))
            .child(RangePicker::new("a-rp", s.r_start, s.r_end, CalendarDate::new(2026, 12, 1)).open(s.r_open).on_toggle(|st: &mut AuditState| st.r_open = !st.r_open).on_close(|st: &mut AuditState, _| st.r_open = false).on_pick(|st: &mut AuditState, d, _| { if st.r_start.is_none() || st.r_end.is_some() { (st.r_start, st.r_end) = (Some(d), None); } else { st.r_end = Some(d); } }).build(&ui_cx))
            .child(TimePicker::new("a-tp", s.time).open(s.time_open).on_toggle(|st: &mut AuditState| st.time_open = !st.time_open).on_close(|st: &mut AuditState, _| st.time_open = false).on_change(|st: &mut AuditState, t, _| st.time = Some(t)).build(&ui_cx))
            .child(Transfer::new("a-tr", vec![TransferItem::new("k1", "One"), TransferItem::new("k2", "Two")]).on_toggle_item(|st: &mut AuditState, right, k, _| if right { st.transfer.toggle_right(k) } else { st.transfer.toggle_left(k) }).on_toggle_all(|st: &mut AuditState, right, _| { if right { let rk = st.transfer.target_keys.clone(); st.transfer.toggle_all_right(&rk); } else { let lk: Vec<&str> = ["k1", "k2"].into_iter().filter(|k| !st.transfer.target_keys.iter().any(|t| t == k)).collect(); st.transfer.toggle_all_left(&lk); } }).on_move(|st: &mut AuditState, to_r, _| if to_r { st.transfer.move_to_right() } else { st.transfer.move_to_left() }).build(&s.transfer, &ui_cx))
            .child(Table::new("a-tbl", vec![TableColumn::text("name", "Name", ColumnWidth::Flex(1.0), |r: &(&str, &str)| r.1.into()).sortable(true)], &rows, |r| r.0.into()).row_selection(&s.tbl_sel).sort_opt(s.tbl_sort).on_toggle_all(|st: &mut AuditState, _| if st.tbl_sel.len() == 2 { st.tbl_sel.clear() } else { st.tbl_sel = vec!["r1".into(), "r2".into()] }).on_toggle_row(|st: &mut AuditState, k, _| { if let Some(p) = st.tbl_sel.iter().position(|x| x == k) { st.tbl_sel.remove(p); } else { st.tbl_sel.push(k.to_owned()); } }).on_sort(|st: &mut AuditState, _, _| st.tbl_sort = Some(("name", SortOrder::Ascend))).build(&ui_cx))
            .child(Tag::new("v6.7.0").key("a-tag").preset(PresetColor::Green).build(&ui_cx))
            .child(Badge::count(5, el().w(32.0).h(32.0)).key("a-badge").build(&ui_cx))
            .child(QrCode::new("a-qr", "https://ant.design").status(QrStatus::Expired).on_refresh(|st: &mut AuditState| st.qr_refreshed += 1).build(&ui_cx));
        AntApp::new(page).build(&ui_cx)
    }

    #[cfg(feature = "data-display")]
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
        struct S { store: WidgetStore, val: f32, rate: f32 }
        fn view(s: &S, _cx: &mut Cx<S>) -> El {
            let ui_cx = UiCtx::new(AntTheme::light(), AntLocale::en_us(), s.store.clone(), Rc::new(HeadlessHost::new()));
            let out = col().w_full().h_full().items_start().child(
                col().w(480.0).padding(20.0).gap(16.0)
                    .child(Slider::new("drag-sl", s.val).step(0.1).marks(vec![(0.0, "0"), (50.0, "50"), (100.0, "100")]).on_change(|st: &mut S, v, _| st.val = v).build(&ui_cx))
                    .child(Rate::new("kb-rate", s.rate).allow_half(true).on_change(|st: &mut S, v, _| st.rate = v).build(&ui_cx)),
            );
            let _ = ui_cx.finish_frame();
            out
        }

        let app = rune::App::new(AppSpec::new("sl-1to1", (640.0, 240.0), || S { store: WidgetStore::new(), val: 25.0, rate: 2.0 }, view));
        let mut rt = app.headless_runtime((640.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0); rt.frame(0.016);
        let bar = rt.presented("drag-sl").unwrap().0;
        assert!((bar[2] - 440.0).abs() <= 1.0, "expected responsive 440px bar, got {bar:?}");
        let h0 = rt.presented("drag-sl/handle").unwrap().0;
        let cx0 = h0[0] + h0[2] * 0.5;
        let cy = bar[1] + bar[3] * 0.5;
        rt.pointer_down(cx0, cy); rt.frame(0.032);
        rt.pointer_move(cx0 + 110.0, cy); rt.frame(0.048);
        rt.pointer_up(cx0 + 110.0, cy); rt.frame(0.064);
        let h1 = rt.presented("drag-sl/handle").unwrap().0;
        let cx1 = h1[0] + h1[2] * 0.5;
        assert!((cx1 - (cx0 + 110.0)).abs() <= 1.5, "Slider drifted! expected {}, got {}", cx0 + 110.0, cx1);
        let saved = rt.state.val;
        rt.pointer_down(cx1, cy); rt.frame(0.080);
        rt.pointer_move(cx1 + 140.0, cy); rt.frame(0.096);
        assert!((rt.state.val - saved).abs() > 10.0);
        rt.key(KeyEvent::from(Key::Escape)); rt.frame(0.112);
        assert!((rt.state.val - saved).abs() < 0.01, "Escape must restore {saved}, got {}", rt.state.val);
        rt.key(KeyEvent::from(Key::Tab)); rt.frame(0.128);
        rt.key(KeyEvent::from(Key::Right)); rt.frame(0.144);
        assert!((rt.state.rate - 2.5).abs() < 0.01, "Rate Right arrow expected 2.5, got {}", rt.state.rate);
    }
}
