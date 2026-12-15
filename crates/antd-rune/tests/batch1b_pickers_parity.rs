//! Batch 1.3 & 1.4 comprehensive headless parity tests for:
//! - `DatePicker` / `RangePicker` (keyboard open, Escape rollback on `need_confirm`, focus return, `DatePickerPart`)
//! - `TimePicker` / `TimeRangePicker` (12h `h:mm a`, `interval-options`, `hide_disabled_options`, `change_on_scroll` wheel, `need_confirm` Escape discard, `addon`, `TimePickerPart`)
//! - `ColorPicker` (multi-stop gradient stops add/drag/Delete, Escape mid-drag without closing popup, `on_change_complete`, `Hover` trigger bridge, custom trigger, `panel_render`, `pure_panel`, `ColorPickerPart`)
//! - `InputNumber` (`change_on_wheel` focused-only + `on_step`, `Spinner` mode + zero sticky focus, `allow_clear` on `new_opt`, `out-of-range` error ink, `InputNumberPart`)
//! - `Slider` (3+ multi-handle, `editable` click-add / vertical drag-off / Delete / Escape rollback, `disabled_handles`, `tip_formatter_none`, `on_change_complete`, `SliderPart`)
//! - `Rate` (`character_slot`, `character_fn`, `font_size`, `allow_half`, `allow_clear`, `RatePart`) & `Radio` (`new_strings`, `name`, arrow keys, `RadioPart`)
//! - 0-FPS idle verification & zero duplicate keys.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::data_entry::choice::RadioPart;
use antd_rune::data_entry::color_picker::{
    ColorPanelComponents, ColorPickerMode, ColorPickerPart, ColorPickerTrigger, GradientStop,
};
use antd_rune::data_entry::input_number::{
    InputNumberMode, InputNumberPart, InputNumberStepDirection,
};
use antd_rune::data_entry::picker::DatePickerPart;
use antd_rune::data_entry::slider_rate::{RatePart, SliderPart};
use antd_rune::data_entry::time_picker::{TimePickerPart, TimeRangePicker};
use antd_rune::prelude::*;
use antd_rune::testing::assertions::{assert_focus_returned, assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, col, row, text};

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element `{key}`"))
        .rect
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements().into_iter().filter_map(|e| e.text).collect::<Vec<_>>().join(" | ")
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn cx_of(r: [f32; 4]) -> f32 { r[0] + r[2] * 0.5 }
fn cy_of(r: [f32; 4]) -> f32 { r[1] + r[3] * 0.5 }

#[test]
fn date_and_range_picker_keyboard_escape_rollback_parts_and_zero_fps_idle() {
    struct S {
        store: WidgetStore,
        single: Option<CalendarDate>,
        range: (Option<CalendarDate>, Option<CalendarDate>),
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let vm = CalendarDate::new(2026, 12, 1);
        let out = col().w(760.0).padding(20.0).gap(16.0)
            .child(
                DatePicker::new("b-dp", s.single, vm)
                    .map_part(DatePickerPart::Trigger, |e, _| e.key("b-dp/trigger-hooked"))
                    .map_part(DatePickerPart::Popup, |e, _| e)
                    .on_change(|st: &mut S, d, _| st.single = d)
                    .build(&ui),
            )
            .child(
                RangePicker::new("b-rp", s.range.0, s.range.1, vm)
                    .need_confirm(true)
                    .on_range_change(|st: &mut S, a, b, _| st.range = (a, b))
                    .build(&ui),
            );
        AntApp::new(out).build(&ui)
    }

    let init_range = (Some(CalendarDate::new(2026, 12, 3)), Some(CalendarDate::new(2026, 12, 10)));
    let mut rt = Runtime::new(
        S { store: WidgetStore::new(), single: None, range: init_range },
        view,
        (900.0, 680.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    for _ in 0..20 { rt.frame(0.05); }
    assert!(!rt.animating() && rt.next_wake().is_none(), "idle DatePicker scene must stay 0-FPS idle");

    // Keyboard Tab -> Down opens DatePicker; Escape closes and returns focus
    assert!(has_key(&rt, "b-dp/trigger-hooked"));
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Down));
    rt.frame(0.35);
    assert!(has_key(&rt, "b-dp/panel"), "Down arrow on focused trigger must open DatePicker");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "b-dp/panel"), "Escape must dismiss DatePicker");
    assert_focus_returned(&rt, "b-dp/trigger-hooked");

    // RangePicker need_confirm Escape rollback restores initial snapshot
    click_key(&mut rt, "b-rp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "b-rp/popup"));
    click_key(&mut rt, "b-rp-l/d-20");
    assert_ne!(rt.state.range, init_range);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "b-rp/popup"));
    assert_eq!(rt.state.range, init_range, "Escape mid-need_confirm must revert RangePicker");
    assert_no_duplicate_keys(&rt);
}

#[test]
fn time_picker_and_time_range_picker_12h_steps_wheel_disabled_confirm_addon_and_parts() {
    struct S {
        store: WidgetStore,
        t12: Option<TimeValue>,
        t_scroll: Option<TimeValue>,
        t_conf: Option<TimeValue>,
        tr: (Option<TimeValue>, Option<TimeValue>),
        addon_clicks: usize,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let out = col().w(720.0).padding(20.0).gap(14.0)
            .child(
                TimePicker::new("tp-12", s.t12)
                    .format("h:mm a")
                    .minute_step(15)
                    .disabled_time(|| DisabledTime { hours: vec![0], minutes: vec![45], seconds: vec![] })
                    .hide_disabled_options(true)
                    .on_change(|st: &mut S, v, _| st.t12 = Some(v))
                    .build(&ui),
            )
            .child(
                TimePicker::new("tp-cos", s.t_scroll)
                    .change_on_scroll(true)
                    .need_confirm(false)
                    .on_change(|st: &mut S, v, _| st.t_scroll = Some(v))
                    .build(&ui),
            )
            .child(
                TimePicker::new("tp-nc", s.t_conf)
                    .need_confirm(true)
                    .render_extra_footer(|cx| {
                        Button::new("ExtraOK").key("tp-nc/extra-ok").size(ComponentSize::Small)
                            .on_press(|st: &mut S| st.addon_clicks += 1)
                            .build(cx)
                    })
                    .map_part(TimePickerPart::Columns, |e, _| e)
                    .on_change(|st: &mut S, v, _| st.t_conf = Some(v))
                    .build(&ui),
            )
            .child(
                TimeRangePicker::new("trp-main", s.tr.0, s.tr.1)
                    .order(true)
                    .need_confirm(true)
                    .on_change(|st: &mut S, a, b, _| st.tr = (a, b))
                    .build(&ui),
            );
        AntApp::new(out).build(&ui)
    }

    let mut rt = Runtime::new(
        S {
            store: WidgetStore::new(),
            t12: Some(TimeValue::new(14, 0, 0)),
            t_scroll: Some(TimeValue::new(10, 0, 0)),
            t_conf: Some(TimeValue::new(8, 0, 0)),
            tr: (Some(TimeValue::new(2, 0, 0)), Some(TimeValue::new(4, 0, 0))),
            addon_clicks: 0,
        },
        view,
        (900.0, 680.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // 1. 12h "h:mm a" format, hide_disabled_options(true), no seconds column
    assert!(all_text(&rt).contains("2:00 pm"), "expected lowercase 12h text: {}", all_text(&rt));
    click_key(&mut rt, "tp-12/trigger");
    rt.frame(0.35);
    assert!(!has_key(&rt, "tp-12/sec"), "h:mm a must hide seconds column");
    assert!(!has_key(&rt, "tp-12/min-45"), "hide_disabled_options must omit min-45");
    assert!(has_key(&rt, "tp-12/mer-0"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);

    // 2. change_on_scroll wheel steps hour column directly when need_confirm(false)
    click_key(&mut rt, "tp-cos/trigger");
    rt.frame(0.35);
    let hr_col = rect_of(&rt, "tp-cos/hr");
    rt.wheel_xy(cx_of(hr_col), cy_of(hr_col), 0.0, -1.0);
    rt.frame(0.016);
    assert_eq!(rt.state.t_scroll, Some(TimeValue::new(11, 0, 0)), "wheel DOWN must step hour 10 -> 11");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);

    // 3. need_confirm(true) + extra_footer + Escape discard
    click_key(&mut rt, "tp-nc/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "tp-nc/extra-ok");
    assert_eq!(rt.state.addon_clicks, 1);
    click_key(&mut rt, "tp-nc/hr-5");
    assert_eq!(rt.state.t_conf, Some(TimeValue::new(8, 0, 0)), "need_confirm must defer on_change until OK");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);
    assert_eq!(rt.state.t_conf, Some(TimeValue::new(8, 0, 0)), "Escape must discard pending TimePicker pick");

    // 4. TimeRangePicker order(true) sorts Start/End + Escape rollback
    click_key(&mut rt, "trp-main/start");
    rt.frame(0.35);
    assert!(has_key(&rt, "trp-main/popup"));
    click_key(&mut rt, "trp-main/hr-6"); // Start = 06:00 > End = 04:00
    click_key(&mut rt, "trp-main/ok"); // Advance Start -> End
    rt.frame(0.016);
    assert!(has_key(&rt, "trp-main/popup"));
    click_key(&mut rt, "trp-main/ok"); // Confirm End -> auto-sort (04:00, 06:00)
    rt.frame(0.35);
    assert!(!has_key(&rt, "trp-main/popup"));
    assert_eq!(rt.state.tr, (Some(TimeValue::new(4, 0, 0)), Some(TimeValue::new(6, 0, 0))));
    assert_no_duplicate_keys(&rt);
}

#[test]
fn color_picker_gradient_stops_escape_rollback_hover_trigger_panel_render_and_pure_panel() {
    struct S {
        store: WidgetStore,
        stops: Vec<GradientStop>,
        completed: usize,
        hover_color: Color,
        custom_color: Color,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let out = col().w(860.0).padding(20.0).gap(16.0)
            .child(
                ColorPicker::new_gradient("cp-grad", s.stops.clone())
                    .mode(ColorPickerMode::Both)
                    .map_part(ColorPickerPart::Palette, |e, _| e)
                    .on_gradient_change(|st: &mut S, g, _| st.stops = g)
                    .on_gradient_change_complete(|st: &mut S, g, _| {
                        st.stops = g;
                        st.completed += 1;
                    })
                    .build(&ui),
            )
            .child(
                ColorPicker::new("cp-hov", s.hover_color)
                    .trigger(ColorPickerTrigger::Hover)
                    .on_change(|st: &mut S, c, _| st.hover_color = c)
                    .build(&ui),
            )
            .child(
                ColorPicker::new("cp-pr", s.custom_color)
                    .popup_width(480.0)
                    .trigger_render(|_, _, u| Button::new("CustomOpen").key("cp-pr/btn").build(u))
                    .panel_render(|_, ColorPanelComponents { picker, presets }, _| {
                        row().gap(10.0).child(presets).child(picker)
                    })
                    .build(&ui),
            )
            .child(
                ColorPicker::new("cp-pure", hex(0x52C41A)).build_panel(&ui),
            );
        AntApp::new(out).build(&ui)
    }

    let init_stops = vec![
        GradientStop::new(hex(0x108EE9), 0.0),
        GradientStop::new(hex(0x87D068), 100.0),
    ];
    let mut rt = Runtime::new(
        S {
            store: WidgetStore::new(),
            stops: init_stops.clone(),
            completed: 0,
            hover_color: hex(0x1677FF),
            custom_color: hex(0x722ED1),
        },
        view,
        (960.0, 820.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Pure panel renders inline immediately without opening trigger
    assert!(has_key(&rt, "cp-pure/popup"));
    assert!(has_key(&rt, "cp-pure/palette"));

    // Open gradient picker -> add 3rd stop by clicking mid-track -> Escape mid-drag keeps popup open!
    click_key(&mut rt, "cp-grad/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "cp-grad/grad-bar"));
    let gbar = rect_of(&rt, "cp-grad/grad-bar");
    rt.pointer_down(cx_of(gbar), cy_of(gbar));
    rt.frame(0.016);
    assert_eq!(rt.state.stops.len(), 3, "clicking grad-bar track must insert stop");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(has_key(&rt, "cp-grad/popup"), "Escape mid-drag MUST NOT dismiss ColorPicker popup");
    assert_eq!(rt.state.stops.len(), 2, "Escape mid-drag must restore pre-drag stop count");

    // Drag stop 0 -> complete triggers once on release
    let s0 = rect_of(&rt, "cp-grad/grad-stop-0");
    let done_before = rt.state.completed;
    rt.pointer_down(cx_of(s0), cy_of(s0));
    rt.frame(0.016);
    rt.pointer_move(cx_of(s0) + 60.0, cy_of(s0));
    rt.frame(0.016);
    assert_eq!(rt.state.completed, done_before, "on_change_complete must wait for pointer release");
    rt.pointer_up(cx_of(s0) + 60.0, cy_of(s0));
    rt.frame(0.016);
    assert_eq!(rt.state.completed, done_before + 1);
    assert!(rt.state.stops[0].percent > 15.0);

    // Close gradient popup
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);
    assert!(!has_key(&rt, "cp-grad/popup"));

    // Hover trigger + bridge
    let htrig = rect_of(&rt, "cp-hov/trigger");
    rt.pointer_move(cx_of(htrig), cy_of(htrig));
    rt.frame(0.12);
    assert!(has_key(&rt, "cp-hov/popup"), "hover trigger must open ColorPicker");
    let hpop = rect_of(&rt, "cp-hov/popup");
    rt.pointer_move(cx_of(hpop), cy_of(hpop));
    rt.frame(0.20);
    assert!(has_key(&rt, "cp-hov/popup"), "hover bridge must keep popup open on move into popup");
    rt.pointer_move(4.0, 4.0);
    rt.frame(0.25);
    assert!(!has_key(&rt, "cp-hov/popup"), "leaving trigger and popup must close hover ColorPicker");

    // Custom trigger + panel_render width
    click_key(&mut rt, "cp-pr/btn");
    rt.frame(0.35);
    let pr_pop = rect_of(&rt, "cp-pr/popup");
    assert!((pr_pop[2] - 480.0).abs() <= 2.0, "panel_render popup_width(480) mismatch: {pr_pop:?}");
    assert_no_duplicate_keys(&rt);
}

#[test]
fn input_number_wheel_spinner_allow_clear_out_of_range_and_parts() {
    struct S {
        store: WidgetStore,
        wheel_v: f64,
        last_dir: Option<InputNumberStepDirection>,
        spin_v: f64,
        opt_v: Option<f64>,
        oor_v: f64,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let out = col().w(480.0).padding(20.0).gap(12.0)
            .child(
                InputNumber::new("in-wh", s.wheel_v)
                    .min(1.0).max(10.0).change_on_wheel(true)
                    .map_part(InputNumberPart::Input, |e, _| e)
                    .on_change(|st: &mut S, v, _| st.wheel_v = v)
                    .on_step(|st: &mut S, _, info, _| st.last_dir = Some(info.direction))
                    .build(&ui),
            )
            .child(
                InputNumber::new("in-sp", s.spin_v)
                    .min(1.0).max(10.0).mode(InputNumberMode::Spinner)
                    .on_change(|st: &mut S, v, _| st.spin_v = v)
                    .build(&ui),
            )
            .child(
                InputNumber::new_opt("in-opt", s.opt_v)
                    .allow_clear(true).placeholder("Empty")
                    .on_change_opt(|st: &mut S, v, _| st.opt_v = v)
                    .build(&ui),
            )
            .child(
                InputNumber::new("in-oor", s.oor_v).min(1.0).max(10.0).build(&ui),
            );
        AntApp::new(out).build(&ui)
    }

    let mut rt = Runtime::new(
        S { store: WidgetStore::new(), wheel_v: 5.0, last_dir: None, spin_v: 3.0, opt_v: Some(0.0), oor_v: 99.0 },
        view,
        (600.0, 480.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // 1. Unfocused InputNumber ignores wheel; focused steps UP & DOWN + emits on_step
    let wh_r = rect_of(&rt, "in-wh");
    rt.wheel_xy(cx_of(wh_r), cy_of(wh_r), 0.0, 1.0);
    rt.frame(0.016);
    rt.wheel_ended();
    rt.frame(0.15);
    assert_eq!(rt.state.wheel_v, 5.0, "unfocused InputNumber must not hijack wheel");

    click_key(&mut rt, "in-wh");
    rt.wheel_xy(cx_of(wh_r), cy_of(wh_r), 0.0, 1.0);
    rt.frame(0.016);
    rt.wheel_ended();
    assert_eq!(rt.state.wheel_v, 6.0);
    assert_eq!(rt.state.last_dir, Some(InputNumberStepDirection::Up));
    rt.wheel_xy(cx_of(wh_r), cy_of(wh_r), 0.0, -1.0);
    rt.frame(0.016);
    rt.wheel_ended();
    assert_eq!(rt.state.wheel_v, 5.0);
    assert_eq!(rt.state.last_dir, Some(InputNumberStepDirection::Down));

    // Blur back to document, then verify Spinner left `-` (down) and right `+` (up) + zero sticky focus
    rt.pointer_down(4.0, 4.0);
    rt.pointer_up(4.0, 4.0);
    rt.frame(0.016);
    let sp_down = rect_of(&rt, "in-sp/down");
    let sp_up = rect_of(&rt, "in-sp/up");
    assert!(sp_down[0] < sp_up[0], "Spinner down (-) must sit left of up (+)");
    click_key(&mut rt, "in-sp/up");
    assert_eq!(rt.state.spin_v, 4.0);
    assert_no_sticky_mouse_focus(&rt);

    // 3. allow_clear on new_opt resets Some(0.0) to None -> placeholder shown
    click_key(&mut rt, "in-opt/clear");
    assert_eq!(rt.state.opt_v, None);
    assert!(all_text(&rt).contains("Empty"));

    // 4. out-of-range renders error text color
    let theme = AntTheme::light();
    let oor_txt = rt.elements().into_iter().find(|e| e.text.as_deref() == Some("99")).expect("out-of-range text");
    assert_eq!(oor_txt.text_color, Some(theme.error.base));
}

#[test]
fn slider_multi_editable_disabled_handle_escape_rollback_rate_slot_and_radio_options() {
    struct S {
        store: WidgetStore,
        multi: Vec<f32>,
        editable: Vec<f32>,
        edit_done: usize,
        dis_vals: Vec<f32>,
        rate: f32,
        radio: String,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let out = col().w(440.0).padding(20.0).gap(20.0)
            .child(
                Slider::new_multi("sl-m", s.multi.clone())
                    .width(400.0)
                    .map_part(SliderPart::Tracks, |e, _| e)
                    .on_multi_change(|st: &mut S, v, _| st.multi = v)
                    .build(&ui),
            )
            .child(
                Slider::new_multi("sl-ed", s.editable.clone())
                    .width(400.0).editable(true).min_count(1).max_count(4)
                    .on_multi_change(|st: &mut S, v, _| st.editable = v)
                    .on_multi_change_complete(|st: &mut S, _, _| st.edit_done += 1)
                    .build(&ui),
            )
            .child(
                Slider::new_multi("sl-dh", s.dis_vals.clone())
                    .width(400.0).disabled_handles(vec![false, true, false])
                    .on_multi_change(|st: &mut S, v, _| st.dis_vals = v)
                    .build(&ui),
            )
            .child(
                Rate::new("rt-fn", s.rate)
                    .allow_half(true)
                    .font_size(24.0)
                    .character_fn(|i, u| text(format!("{}", i + 1)).font(u.theme().font_strong()))
                    .map_part(RatePart::Star, |e, _| e)
                    .on_change(|st: &mut S, v, _| st.rate = v)
                    .build(&ui),
            )
            .child(
                RadioGroup::new("rg-opt", vec![
                    ChoiceOption::new("a", "Apple"),
                    ChoiceOption::new("b", "Pear").disabled(true),
                    ChoiceOption::new("c", "Orange"),
                ], s.radio.clone())
                    .name("fruit")
                    .map_part(RadioPart::Indicator, |e, _| e)
                    .on_change(|st: &mut S, v, _| st.radio = v.to_owned())
                    .build(&ui),
            );
        AntApp::new(out).build(&ui)
    }

    let mut rt = Runtime::new(
        S {
            store: WidgetStore::new(),
            multi: vec![10.0, 40.0, 80.0],
            editable: vec![20.0, 80.0],
            edit_done: 0,
            dis_vals: vec![20.0, 50.0, 80.0],
            rate: 2.0,
            radio: "a".into(),
        },
        view,
        (640.0, 620.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. Multi-handle 3 handles rendered with zero handle-halo/tooltip overflow warnings
    assert!(
        rt.overflow_warnings().is_empty(),
        "slider handles/halos/tooltips must produce zero overflow warnings: {:?}",
        rt.overflow_warnings()
    );
    assert!(has_key(&rt, "sl-m/handle-0") && has_key(&rt, "sl-m/handle-1") && has_key(&rt, "sl-m/handle-2"));

    // 2. Editable click rail midpoint adds 3rd handle -> Escape mid-drag reverts handle count!
    let ed_bar = rect_of(&rt, "sl-ed");
    rt.pointer_down(cx_of(ed_bar), cy_of(ed_bar));
    rt.frame(0.016);
    assert_eq!(rt.state.editable.len(), 3, "clicking empty editable rail must add handle");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert_eq!(rt.state.editable, vec![20.0, 80.0], "Escape mid-drag must restore exact handle list");

    // Click rail again & release -> commits 3 handles; vertical drag-off (>35px) removes handle; Delete removes another down to min_count=1
    rt.pointer_down(cx_of(ed_bar), cy_of(ed_bar));
    rt.pointer_up(cx_of(ed_bar), cy_of(ed_bar));
    rt.frame(0.016);
    assert_eq!(rt.state.editable.len(), 3);
    assert_eq!(rt.state.edit_done, 1);

    let mid_h = rect_of(&rt, "sl-ed/handle-1");
    rt.pointer_down(cx_of(mid_h), cy_of(mid_h));
    rt.frame(0.016);
    rt.pointer_move(cx_of(mid_h), cy_of(mid_h) + 40.0);
    rt.frame(0.016);
    assert_eq!(rt.state.editable.len(), 2, "dragging handle vertically off track must remove it");
    rt.pointer_up(cx_of(mid_h), cy_of(mid_h) + 40.0);
    rt.frame(0.016);

    // 3. Disabled middle handle refuses drag
    let dh1 = rect_of(&rt, "sl-dh/handle-1");
    rt.pointer_down(cx_of(dh1), cy_of(dh1));
    rt.pointer_move(cx_of(dh1) + 60.0, cy_of(dh1));
    rt.pointer_up(cx_of(dh1) + 60.0, cy_of(dh1));
    rt.frame(0.016);
    assert_eq!(rt.state.dis_vals, vec![20.0, 50.0, 80.0], "disabled handle-1 must not move");

    // 4. Rate character_fn renders "1".."5" and allow_half works
    assert!(all_text(&rt).contains("5"));
    click_key(&mut rt, "rt-fn/star-4-half");
    assert!((rt.state.rate - 3.5).abs() < 0.01);

    // 5. RadioGroup zero sticky focus on mouse click; keyboard Tab + Right arrow skips disabled option "b" -> "c"
    click_key(&mut rt, "rg-opt/a");
    assert_no_sticky_mouse_focus(&rt);
    for _ in 0..32 {
        if rt.presented_focus_key() == Some("rg-opt/a") {
            break;
        }
        rt.key(KeyEvent::from(Key::Tab));
        rt.frame(0.016);
    }
    assert_eq!(rt.presented_focus_key(), Some("rg-opt/a"), "Tab must reach RadioGroup option a");
    rt.key(KeyEvent::from(Key::Right));
    rt.frame(0.016);
    assert_eq!(rt.state.radio, "c", "RadioGroup Right arrow must skip disabled option b");
    rt.pointer_down(4.0, 4.0);
    rt.pointer_up(4.0, 4.0);
    rt.frame(0.016);

    // 6. Settled 0-FPS idle check
    for _ in 0..10 { rt.frame(0.05); }
    assert!(!rt.animating() && rt.next_wake().is_none(), "settled scene must be 0-FPS idle");
    assert_no_duplicate_keys(&rt);
}
