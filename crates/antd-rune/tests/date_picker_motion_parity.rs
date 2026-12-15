//! Headless motion & `showTime` parity tests for `DatePicker` & `RangePicker`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col};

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
fn date_picker_motion_matches_antd_slide_up_instant_panel_and_sliding_range_bar() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn build_scene(motion: bool, s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().motion(motion).resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let v = CalendarDate::new(2026, 12, 1);
        let body = col()
            .w(760.0)
            .pt(380.0)
            .pl(280.0)
            .pr(40.0)
            .gap(16.0)
            .child(DatePicker::new("m-bl", None, v).placement(Placement::BottomLeft).build(&ui_cx))
            .child(DatePicker::new("m-tr", None, v).placement(Placement::TopRight).build(&ui_cx))
            .child(RangePicker::new("rp-m", None, None, v).need_confirm(true).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
    }

    fn view_motion(s: &State, cx: &mut Cx<State>) -> El {
        build_scene(true, s, cx)
    }
    fn view_static(s: &State, cx: &mut Cx<State>) -> El {
        build_scene(false, s, cx)
    }

    let elem_rect_op = |rt: &Runtime<State>, key: &str| -> ([f32; 4], f32) {
        let e = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"));
        (e.rect, e.opacity)
    };

    let mut rt = Runtime::new(State::default(), view_motion, (1080.0, 920.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1a. BottomLeft vertical-only scaleY(0.8 -> 1.0) unfold anchored at top edge (zero horizontal shrink, zero upward overlap).
    click_key(&mut rt, "m-bl/trigger"); // t = 0.016s
    rt.frame(0.014); // t = 0.030s
    let (r_030, op_030) = elem_rect_op(&rt, "m-bl/panel");
    rt.frame(0.030); // t = 0.060s
    let (r_060, op_060) = elem_rect_op(&rt, "m-bl/panel");
    rt.frame(0.060); // t = 0.120s
    let (_, op_120) = elem_rect_op(&rt, "m-bl/panel");
    rt.frame(0.120); // t = 0.240s (both 120ms rotate_x tween and 200ms quintic opacity settled)
    let (r_240, op_240) = elem_rect_op(&rt, "m-bl/panel");

    assert!(
        (r_030[2] - r_240[2]).abs() <= 0.5 && (r_060[2] - r_240[2]).abs() <= 0.5,
        "BottomLeft must keep full width (scaleX == 1.0): ws={:?}",
        [r_030[2], r_060[2], r_240[2]]
    );
    assert!(
        (r_030[1] - r_240[1]).abs() <= 0.5 && (r_060[1] - r_240[1]).abs() <= 0.5,
        "BottomLeft top edge must stay anchored below trigger (no upward overlap): ys={:?}",
        [r_030[1], r_060[1], r_240[1]]
    );
    assert!(
        r_030[3] < r_060[3] && r_060[3] <= r_240[3] + 0.05 && r_030[3] >= r_240[3] * 0.80 - 1.5,
        "BottomLeft height must unfold monotonically from >=0.8*H to H: hs={:?}",
        [r_030[3], r_060[3], r_240[3]]
    );
    assert!(
        op_030 > 0.0 && op_030 < op_060 && op_060 < op_120 && op_240 > 0.99,
        "BottomLeft enter opacity must rise smoothly: op={:?}",
        [op_030, op_060, op_120, op_240]
    );

    // 1b. Instant month switch & panel drill-up (zero flying cells, zero ghosting).
    click_key(&mut rt, "m-bl/nm"); // Dec 2026 -> Jan 2027 (single 16ms frame)
    let d1_layout = rect_of(&rt, "m-bl/d-1");
    let d15_layout = rect_of(&rt, "m-bl/d-15");
    let (d1_pres, d1_op) = rt.presented("m-bl/d-1").expect("d-1 presented");
    let (d15_pres, d15_op) = rt.presented("m-bl/d-15").expect("d-15 presented");
    assert!(
        (d1_pres[0] - d1_layout[0]).abs() < 0.5
            && (d1_pres[1] - d1_layout[1]).abs() < 0.5
            && (d15_pres[0] - d15_layout[0]).abs() < 0.5
            && (d15_pres[1] - d15_layout[1]).abs() < 0.5,
        "month flip must not fly cells: d1={d1_pres:?} vs {d1_layout:?}, d15={d15_pres:?} vs {d15_layout:?}"
    );
    assert!(d1_op > 0.99 && d15_op > 0.99);
    let ghost_days = rt
        .elements()
        .into_iter()
        .filter(|e| e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("m-bl/d-")))
        .count();
    assert_eq!(ghost_days, 0, "month switch must produce 0 exiting ghost day cells");

    click_key(&mut rt, "m-bl/year-btn");
    let (y_pres, y_op) = rt.presented("m-bl/y-2027").expect("y-2027 mounted instantly");
    let y_layout = rect_of(&rt, "m-bl/y-2027");
    assert!((y_pres[0] - y_layout[0]).abs() < 0.5 && y_op > 0.99, "mode drill-up must swap immediately");
    let ghost_after_mode = rt
        .elements()
        .into_iter()
        .filter(|e| e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("m-bl/d-")))
        .count();
    assert_eq!(ghost_after_mode, 0, "mode drill-up must leave 0 ghost day cells");

    // 1c. Smooth Escape vertical-only curtain exit & unmount after ~0.20s (zero horizontal shrink, anchored top).
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.05);
    let exit_mid = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("m-bl/panel") && e.exiting)
        .expect("m-bl/panel must play exit transition after Escape");
    assert!(exit_mid.opacity > 0.0 && exit_mid.opacity < 0.99);
    assert!(
        (exit_mid.rect[2] - r_240[2]).abs() <= 0.5 && (exit_mid.rect[1] - r_240[1]).abs() <= 0.5,
        "exit must keep constant width and top edge: mid={:?} vs rest={:?}",
        exit_mid.rect,
        r_240
    );
    rt.frame(0.22);
    assert!(
        !rt.elements().into_iter().any(|e| e.key.as_deref() == Some("m-bl/panel")),
        "m-bl/panel must finish exit and unmount by ~0.25s"
    );

    // 1d. TopRight vertical-only unfold from trigger-facing bottom edge (bottom stays fixed, width stays full, height grows).
    click_key(&mut rt, "m-tr/trigger"); // t = 0.016s
    rt.frame(0.014); // t = 0.030s
    let (tr_030, tr_op0) = elem_rect_op(&rt, "m-tr/panel");
    rt.frame(0.030); // t = 0.060s
    let (tr_060, _) = elem_rect_op(&rt, "m-tr/panel");
    rt.frame(0.180); // t = 0.240s
    let (tr_240, tr_op_end) = elem_rect_op(&rt, "m-tr/panel");
    assert!(
        (tr_030[2] - tr_240[2]).abs() <= 0.5 && (tr_060[2] - tr_240[2]).abs() <= 0.5,
        "TopRight must keep full width (scaleX == 1.0): ws={:?}",
        [tr_030[2], tr_060[2], tr_240[2]]
    );
    let tr_bot_030 = tr_030[1] + tr_030[3];
    let tr_bot_240 = tr_240[1] + tr_240[3];
    assert!(
        (tr_bot_030 - tr_bot_240).abs() <= 0.5,
        "TopRight bottom edge must stay anchored above trigger: bots={:?}",
        [tr_bot_030, tr_bot_240]
    );
    assert!(
        tr_030[3] < tr_060[3] && tr_060[3] <= tr_240[3] + 0.05 && tr_030[3] >= tr_240[3] * 0.80 - 1.5,
        "TopRight height must unfold monotonically: hs={:?}",
        [tr_030[3], tr_060[3], tr_240[3]]
    );
    assert!(tr_op0 > 0.0 && tr_op0 < tr_op_end && tr_op_end > 0.99);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.28);

    // 2. RangePicker active bar + pointer arrow synchronized horizontal glide (Start -> End + mid-flight reversal).
    click_key(&mut rt, "rp-m/start");
    rt.frame(0.26);
    let start_x = rect_of(&rt, "rp-m/start")[0];
    let end_x = rect_of(&rt, "rp-m/end")[0];
    let bar0_x = rt.presented("rp-m/active-bar-start").expect("active-bar-start mounted").0[0];
    let arr0_x = rt.presented("rp-m/range-arrow").expect("range-arrow mounted at Start").0[0];
    assert!((bar0_x - start_x).abs() <= 0.5);

    click_key(&mut rt, "rp-m-l/d-10"); // need_confirm keeps Start active until OK
    assert!(has_key(&rt, "rp-m/active-bar-start"));
    click_key(&mut rt, "rp-m/ok"); // switches Start -> End (t = 0.016s)
    let mut xs = Vec::new();
    let mut ax_s = Vec::new();
    for _ in 0..7 {
        rt.frame(0.04);
        xs.push(rt.presented("rp-m/active-bar-end").expect("sliding bar mid").0[0]);
        ax_s.push(rt.presented("rp-m/range-arrow").expect("sliding arrow mid").0[0]);
    }
    assert!(
        xs[0] > start_x + 2.0 && xs[0] < end_x - 2.0,
        "RangePicker active bar must occupy mid-flight positions across separator: xs={xs:?}"
    );
    assert!(
        ax_s[0] > arr0_x + 2.0,
        "RangePicker arrow must slide rightward in lockstep with active bar: arr0={arr0_x}, ax_s={ax_s:?}"
    );
    assert!(
        xs.windows(2).all(|w| w[1] >= w[0] - 0.01)
            && *xs.last().unwrap() <= end_x + 0.5
            && ax_s.windows(2).all(|w| w[1] >= w[0] - 0.01),
        "RangePicker active bar and arrow must slide monotonically without overshoot: xs={xs:?}, ax_s={ax_s:?}"
    );
    rt.frame(0.10); // settled >= 0.38s total
    let settled_end_x = rt.presented("rp-m/active-bar-end").unwrap().0[0];
    let arr_end_x = rt.presented("rp-m/range-arrow").unwrap().0[0];
    assert!((settled_end_x - end_x).abs() <= 0.5);
    assert!(arr_end_x > arr0_x + 50.0);

    // Reverse mid-flight End -> Start -> End inside open popup.
    click_key(&mut rt, "rp-m/start");
    rt.frame(0.084); // ~100ms in: mid-flight returning left toward Start
    let rev_0 = rt.presented("rp-m/active-bar-start").expect("reversing bar left").0[0];
    let rev_arr0 = rt.presented("rp-m/range-arrow").expect("reversing arrow left").0[0];
    assert!(rev_0 < end_x - 2.0 && rev_0 > start_x + 2.0, "expected mid-flight rev_0={rev_0}");
    assert!(rev_arr0 < arr_end_x - 2.0 && rev_arr0 > arr0_x + 2.0, "expected mid-flight rev_arr0={rev_arr0}");
    click_key(&mut rt, "rp-m/end"); // switches Start -> End mid-flight!
    let rev_1 = rt.presented("rp-m/active-bar-end").expect("re-reversing bar right").0[0];
    let rev_arr1 = rt.presented("rp-m/range-arrow").expect("re-reversing arrow right").0[0];
    rt.frame(0.04);
    let rev_2 = rt.presented("rp-m/active-bar-end").unwrap().0[0];
    let rev_arr2 = rt.presented("rp-m/range-arrow").unwrap().0[0];
    assert!(
        rev_1 >= start_x - 0.5 && rev_2 >= rev_1 - 0.05 && rev_2 <= end_x + 0.5
            && rev_arr2 >= rev_arr1 - 0.05 && rev_arr2 <= arr_end_x + 0.5,
        "mid-flight reversal must redirect bar and arrow monotonically: rev=[{rev_0}, {rev_1}, {rev_2}], arr=[{rev_arr0}, {rev_arr1}, {rev_arr2}]"
    );

    // 3. theme.motion = false snaps popup & RangePicker bar/arrow in 1 frame.
    let mut rt_static = Runtime::new(State::default(), view_static, (1080.0, 920.0), Env::new(true, 1.0));
    rt_static.frame(0.0);
    click_key(&mut rt_static, "m-bl/trigger");
    let (st_r, st_op) = elem_rect_op(&rt_static, "m-bl/panel");
    let st_lay = rect_of(&rt_static, "m-bl/panel");
    assert!(st_op > 0.99 && (st_r[1] - st_lay[1]).abs() < 0.5 && (st_r[3] - st_lay[3]).abs() < 0.5);
    rt_static.key(KeyEvent::from(Key::Escape));
    rt_static.frame(0.016);

    click_key(&mut rt_static, "rp-m/start");
    let st_arr0 = rt_static.presented("rp-m/range-arrow").unwrap().0[0];
    click_key(&mut rt_static, "rp-m-l/d-10");
    click_key(&mut rt_static, "rp-m/ok");
    let st_end_x = rect_of(&rt_static, "rp-m/end")[0];
    let st_bar_x = rt_static.presented("rp-m/active-bar-end").expect("static bar immediate").0[0];
    let st_arr1 = rt_static.presented("rp-m/range-arrow").unwrap().0[0];
    assert!((st_bar_x - st_end_x).abs() <= 0.5 && st_arr1 > st_arr0 + 50.0);
}

#[test]
fn range_picker_show_time_ok_and_sliding_arrow() {
    #[derive(Default)]
    struct State {
        store: WidgetStore,
    }
    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let body = col().w(520.0).padding(24.0).child(
            RangePicker::new("rp-st", None, None, CalendarDate::new(2026, 12, 1))
                .show_time(true)
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (960.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 0. Passive outside click closes RangePicker popup cleanly while leaving Start/End halves clickable when open.
    click_key(&mut rt, "rp-st/start");
    rt.frame(0.25);
    assert!(has_key(&rt, "rp-st/popup"));
    rt.pointer_down(900.0, 20.0);
    rt.pointer_up(900.0, 20.0);
    rt.frame(0.30);
    assert!(!has_key(&rt, "rp-st/popup"), "outside press must close passive RangePicker popup");

    // 1. Open Start -> OK is disabled before choosing a start date.
    click_key(&mut rt, "rp-st/start");
    rt.frame(0.25);
    let arr_start = rt.presented("rp-st/range-arrow").expect("arrow mounted on Start").0[0];
    click_key(&mut rt, "rp-st/ok");
    assert!(has_key(&rt, "rp-st/popup") && has_key(&rt, "rp-st/active-bar-start"), "disabled OK must not advance");

    // 2. Picking Start date keeps Start active so user can choose Start time before clicking OK.
    click_key(&mut rt, "rp-st-l/d-7");
    assert!(has_key(&rt, "rp-st/popup"));
    assert!(has_key(&rt, "rp-st/active-bar-start"), "showTime must stay on Start after picking start date");

    // 3. Clicking OK confirms Start and slides active-bar + arrow cleanly to End (OK disables until End picked).
    click_key(&mut rt, "rp-st/ok");
    rt.frame(0.35);
    assert!(has_key(&rt, "rp-st/popup"));
    assert!(has_key(&rt, "rp-st/active-bar-end"));
    let arr_end = rt.presented("rp-st/range-arrow").expect("arrow slid to End").0[0];
    assert!(arr_end > arr_start + 80.0, "arrow must shift right on End: {arr_start} -> {arr_end}");

    // Clicking disabled OK before picking End date does not close.
    click_key(&mut rt, "rp-st/ok");
    assert!(has_key(&rt, "rp-st/popup"));

    // 4. Pick End date -> stays on End -> clicking OK commits both dates & closes popup.
    click_key(&mut rt, "rp-st-l/d-15");
    assert!(has_key(&rt, "rp-st/active-bar-end"));
    assert!(has_key(&rt, "rp-st/popup"));
    click_key(&mut rt, "rp-st/ok");
    rt.frame(0.30);
    assert!(!has_key(&rt, "rp-st/popup"), "final OK must commit & close showTime RangePicker");
    let txt = all_text(&rt);
    assert!(txt.contains("2026-12-07") && txt.contains("2026-12-15"), "committed range: {txt}");
}
