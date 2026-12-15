//! Comprehensive headless `Runtime` pointer & keyboard parity tests for `DatePicker` & `RangePicker`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, col, row};

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .rect
}

fn fill_of<S: 'static>(rt: &Runtime<S>, key: &str) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .fill
}

fn border_color_of<S: 'static>(rt: &Runtime<S>, key: &str) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .border_color
        .unwrap_or(Color::TRANSPARENT)
}

fn opacity_of<S: 'static>(rt: &Runtime<S>, key: &str) -> f32 {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected key `{key}`"))
        .opacity
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements().into_iter().filter_map(|e| e.text).collect::<Vec<_>>().join(" | ")
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn picker_modes_and_header_drill_up() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let v = CalendarDate::new(2026, 12, 1);
        let body = col()
            .w(320.0)
            .padding(24.0)
            .gap(12.0)
            .child(DatePicker::new("m-date", None, v).build(&ui_cx))
            .child(DatePicker::new("m-week", None, v).picker(PickerMode::Week).build(&ui_cx))
            .child(DatePicker::new("m-month", None, v).picker(PickerMode::Month).build(&ui_cx))
            .child(DatePicker::new("m-quarter", None, v).picker(PickerMode::Quarter).build(&ui_cx))
            .child(DatePicker::new("m-year", None, v).picker(PickerMode::Year).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (800.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Header drill-up: Date -> Year -> Decade -> Year -> Date without committing until day click
    click_key(&mut rt, "m-date/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "m-date/year-btn");
    assert!(has_key(&rt, "m-date/decade-btn"));
    click_key(&mut rt, "m-date/decade-btn");
    assert!(has_key(&rt, "m-date/dec-2010"));
    click_key(&mut rt, "m-date/dec-2010");
    assert!(has_key(&rt, "m-date/y-2015"));
    click_key(&mut rt, "m-date/y-2015");
    assert!(has_key(&rt, "m-date/d-10"));
    click_key(&mut rt, "m-date/d-10");
    rt.frame(0.4);
    assert!(!has_key(&rt, "m-date/panel"));
    assert!(all_text(&rt).contains("2015-12-10"));

    // 2. Week, Month, Quarter, Year formats
    click_key(&mut rt, "m-week/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "m-week/w-2"); // Dec 13-19 2026 -> 51st week
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-51st"));

    click_key(&mut rt, "m-month/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "m-month/m-5");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-05"));

    click_key(&mut rt, "m-quarter/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "m-quarter/q-3");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-Q3"));

    click_key(&mut rt, "m-year/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "m-year/y-2028");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2028"));
}

#[test]
fn multiple_date_picker_tags_and_remove() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let body = col().w(340.0).padding(24.0).child(
            DatePicker::new("mul-dp", None, CalendarDate::new(2000, 1, 1))
                .multiple(true)
                .values(vec![CalendarDate::new(2000, 1, 1), CalendarDate::new(2000, 1, 3)])
                .max_tag_count(2)
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (720.0, 640.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(all_text(&rt).contains("2000-01-01") && all_text(&rt).contains("2000-01-03"));

    // Open & add 2000-01-05 -> popup stays open and max_tag_count collapses +1 ...
    click_key(&mut rt, "mul-dp/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "mul-dp/d-5");
    assert!(has_key(&rt, "mul-dp/panel"), "multiple picker must keep popup open after picking");
    assert!(all_text(&rt).contains("+1 ..."));

    // Clicking selected day again removes it
    click_key(&mut rt, "mul-dp/d-5");
    assert!(!all_text(&rt).contains("+1 ..."));

    // Escape closes with zero sticky focus
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "mul-dp/panel"));
    assert!(!rt.has_focus());

    // Remove tag chip via tag-x-0
    click_key(&mut rt, "mul-dp/tag-x-0");
    assert!(!all_text(&rt).contains("2000-01-01"));
    assert!(all_text(&rt).contains("2000-01-03"));
}

#[test]
fn show_time_disabled_time_and_need_confirm() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let body = col().w(340.0).padding(24.0).child(
            DatePicker::new("dt-dp", None, CalendarDate::new(2026, 12, 1))
                .show_time(true)
                .disabled_time(|_| DisabledTime {
                    hours: vec![1],
                    minutes: vec![],
                    seconds: vec![],
                })
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (860.0, 680.0), Env::new(true, 1.0));
    rt.frame(0.0);

    click_key(&mut rt, "dt-dp/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "dt-dp/d-15");
    click_key(&mut rt, "dt-dp/t-hr-1"); // disabled hour -> ignored
    click_key(&mut rt, "dt-dp/t-hr-3");
    click_key(&mut rt, "dt-dp/t-min-5");
    assert!(has_key(&rt, "dt-dp/panel"), "showTime requires OK confirm");
    click_key(&mut rt, "dt-dp/ok");
    rt.frame(0.4);
    assert!(!has_key(&rt, "dt-dp/panel"));
    assert!(all_text(&rt).contains("2026-12-15 03:05:00"));

    // Now commits today at 12:00:00 and closes
    click_key(&mut rt, "dt-dp/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "dt-dp/now");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-12-12 12:00:00"));
}

#[test]
fn range_picker_active_bar_select_in_range_partial_disabled_and_allow_empty() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let v = CalendarDate::new(2026, 12, 1);
        let body = col()
            .w(420.0)
            .padding(24.0)
            .gap(16.0)
            .child(
                RangePicker::new("rp-sir", None, None, v)
                    .disabled_date(|cur, info| {
                        info.from.is_some_and(|f| cur.diff_days(f).abs() >= 7)
                    })
                    .build(&ui_cx),
            )
            .child(
                RangePicker::new(
                    "rp-dis",
                    Some(CalendarDate::new(2026, 12, 3)),
                    Some(CalendarDate::new(2026, 12, 20)),
                    v,
                )
                .disabled_pair([false, true])
                .build(&ui_cx),
            )
            .child(
                RangePicker::new("rp-ae", None, None, v)
                    .placeholders("Start Date", "Till Now")
                    .allow_empty([false, true])
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (980.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Active bar switches Start -> End; select-in-range blocks >7 days on open incomplete range, reverts on Escape
    click_key(&mut rt, "rp-sir/start");
    rt.frame(0.35);
    assert!(opacity_of(&rt, "rp-sir/active-bar-start") > 0.9);
    click_key(&mut rt, "rp-sir-l/d-10");
    assert!(opacity_of(&rt, "rp-sir/active-bar-end") > 0.9);
    click_key(&mut rt, "rp-sir-l/d-25"); // >=7 days from Dec 10 -> disabled/ignored
    assert!(has_key(&rt, "rp-sir/popup"));
    // Pressing Escape with allow_empty=[false, false] reverts incomplete start pick
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!all_text(&rt).contains("2026-12-10"));

    // 2. Partial disabled [false, true]: edits only start while end (Dec 20) stays locked
    click_key(&mut rt, "rp-dis/end"); // disabled half -> does not open
    assert!(!has_key(&rt, "rp-dis/popup"));
    click_key(&mut rt, "rp-dis/start");
    rt.frame(0.35);
    assert!(has_key(&rt, "rp-dis/popup"));
    click_key(&mut rt, "rp-dis-l/d-8");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-12-08") && all_text(&rt).contains("2026-12-20"));

    // 3. allow_empty([false, true]): retains start-only selection after Escape dismiss
    click_key(&mut rt, "rp-ae/start");
    rt.frame(0.35);
    click_key(&mut rt, "rp-ae-l/d-6");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    let txt = all_text(&rt);
    assert!(txt.contains("2026-12-06") && txt.contains("Till Now"), "allow_empty must retain Start-only: {txt}");
}

#[test]
fn variants_placements_buddhist_custom_mask_and_semantic_styles() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let v = CalendarDate::new(2026, 12, 1);
        let purple = antd_rune::hex(0x722ED1);
        let body = col()
            .w(760.0)
            .pt(360.0)
            .pl(280.0)
            .pr(40.0)
            .gap(16.0)
            .child(DatePicker::new("v-fill", None, v).variant(Variant::Filled).build(&ui_cx))
            .child(DatePicker::new("p-tr", None, v).placement(Placement::TopRight).build(&ui_cx))
            .child(
                DatePicker::new("b-era", Some(CalendarDate::new(2024, 1, 1)), CalendarDate::new(2024, 1, 1))
                    .buddhist_era(true)
                    .build(&ui_cx),
            )
            .child(DatePicker::new("mk-dp", None, v).format_mask("YYYY-MM-DD").build(&ui_cx))
            .child(
                DatePicker::new("cust-dp", None, v)
                    .custom_panel(|ctx, t| {
                        row().w(240.0).padding(12.0).child(
                            Button::new("PickNow")
                                .key("cust-pick-btn")
                                .primary()
                                .on_press_handler(ctx.select_handler(CalendarDate::new(2026, 12, 22)))
                                .build(&UiCtx::standalone(t)),
                        )
                    })
                    .build(&ui_cx),
            )
            .child(
                DatePicker::new("sc-dp", None, v)
                    .size(ComponentSize::Large)
                    .styles_fn(move |info| {
                        if info.size == ComponentSize::Large {
                            PickerStyles::default()
                                .root_border_color(purple)
                                .root_width(200.0)
                                .popup(PickerPopupStyles::default().container_border_color(purple))
                        } else {
                            PickerStyles::default()
                        }
                    })
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (1080.0, 920.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let theme = ConfigProvider::new().resolve();

    // 1. Filled flips background to color_bg_container when open
    assert!(all_text(&rt).contains("2567-01-01"));
    click_key(&mut rt, "v-fill/trigger");
    rt.frame(0.4);
    let fill_open = fill_of(&rt, "v-fill/trigger");
    assert!((fill_open.r - theme.color_bg_container.r).abs() < 0.02);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);

    // 2. TopRight placement anchors above trigger with matching right edge
    click_key(&mut rt, "p-tr/trigger");
    rt.frame(0.35);
    let tr_trig = rect_of(&rt, "p-tr/trigger");
    let tr_pop = rect_of(&rt, "p-tr/panel");
    assert!(tr_pop[1] + tr_pop[3] <= tr_trig[1] + 2.0, "TopRight must sit above trigger");
    assert!((tr_pop[0] + tr_pop[2] - (tr_trig[0] + tr_trig[2])).abs() <= 4.0, "TopRight must align right edge");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);

    // 3. Mask input parses typed digits
    click_key(&mut rt, "mk-dp/input");
    for ch in "20261209".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    assert!(all_text(&rt).contains("2026-12-09"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);

    // 4. Custom panel button commits date
    click_key(&mut rt, "cust-dp/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "cust-pick-btn");
    rt.frame(0.4);
    assert!(all_text(&rt).contains("2026-12-22"));

    // 5. Semantic styles_fn applies #722ed1 border on Large trigger & popup container + Buddhist year panel
    let sc_r = rect_of(&rt, "sc-dp/trigger");
    assert!((sc_r[2] - 200.0).abs() <= 1.0);
    let purple = antd_rune::hex(0x722ED1);
    let bc = border_color_of(&rt, "sc-dp/trigger");
    assert!((bc.r - purple.r).abs() < 0.02 && (bc.b - purple.b).abs() < 0.02);
    click_key(&mut rt, "sc-dp/trigger");
    rt.frame(0.35);
    let pbc = border_color_of(&rt, "sc-dp/panel");
    assert!((pbc.r - purple.r).abs() < 0.02 && (pbc.b - purple.b).abs() < 0.02);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);

    click_key(&mut rt, "b-era/trigger");
    rt.frame(0.35);
    click_key(&mut rt, "b-era/year-btn");
    assert!(all_text(&rt).contains("2567"), "Buddhist year panel must render 2567");
}
