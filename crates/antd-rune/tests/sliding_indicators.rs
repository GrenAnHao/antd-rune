//! Headless Rune runtime tests verifying 1:1 sliding curves (`0.24s`, `cubic-bezier(0.22, 1.0, 0.36, 1.0)`)
//! across `Steps`, `Tabs`, `Segmented`, and horizontal `Menu` inside `AntApp`, with zero overshoot,
//! behind-label z-order, clean mid-flight reversal, and instant snap under `theme.motion = false`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::render::{KIND_GLYPH, KIND_RECT};
use rune::{Color, Cx, El, Env, Runtime, col, el, row};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
}

fn approx_rect_color(inst: &rune::render::Instance, c: Color) -> bool {
    let want = c.premul_srgb(1.0);
    let a = inst.fill[3].max(1e-4);
    (inst.fill[0] / a - want[0]).abs() < 0.03
        && (inst.fill[1] / a - want[1]).abs() < 0.03
        && (inst.fill[2] / a - want[2]).abs() < 0.03
}

/// 1. `Steps` Navigation 2px ink bar (horizontal & vertical) and standard connecting rails
///    (horizontal grow/retract & vertical grow/retract) slide smoothly without overshoot.
#[test]
fn steps_navigation_ink_and_rails_slide_smoothly_without_overshoot() {
    struct State {
        nav_cur: usize,
        rail_cur: usize,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let nav_items = vec![
            StepItem::new("Step 1"),
            StepItem::new("Step 2"),
            StepItem::new("Step 3"),
        ];
        let rail_items = vec![
            StepItem::new("Step 1"),
            StepItem::new("Step 2"),
            StepItem::new("Step 3"),
        ];
        let body = col()
            .w_full()
            .gap(20.0)
            .padding(16.0)
            .child(
                Steps::new("s-nav-h", s.nav_cur, nav_items.clone())
                    .steps_style(StepsStyle::Navigation)
                    .on_change(|st: &mut State, v, _| st.nav_cur = v)
                    .build(&ui_cx),
            )
            .child(
                el().w(240.0).child(
                    Steps::new("s-nav-v", s.nav_cur, nav_items)
                        .steps_style(StepsStyle::Navigation)
                        .orientation(StepsDirection::Vertical)
                        .on_change(|st: &mut State, v, _| st.nav_cur = v)
                        .build(&ui_cx),
                ),
            )
            .child(
                Steps::new("s-rail-h", s.rail_cur, rail_items.clone())
                    .on_change(|st: &mut State, v, _| st.rail_cur = v)
                    .build(&ui_cx),
            )
            .child(
                Steps::new("s-rail-v", s.rail_cur, rail_items)
                    .orientation(StepsDirection::Vertical)
                    .on_change(|st: &mut State, v, _| st.rail_cur = v)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            nav_cur: 0,
            rail_cur: 0,
            store: WidgetStore::new(),
        },
        view,
        (900.0, 560.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // Horizontal & Vertical Navigation ink bar flight (step-0 -> step-2)
    let nav_h_start_x = rt.presented("s-nav-h/step-0/nav-ink").expect("h ink 0").0[0];
    let nav_h_step2_x = find_el(&rt, "s-nav-h/step-2").rect[0];
    let nav_v_start_y = rt.presented("s-nav-v/step-0/nav-ink").expect("v ink 0").0[1];
    let nav_v_step2_y = find_el(&rt, "s-nav-v/step-2").rect[1];

    // Standard Horizontal & Vertical connecting rail start width/height = 0
    let rail_h_track_w = find_el(&rt, "s-rail-h/step-0/rail").rect[2];
    let rail_v_track_h = find_el(&rt, "s-rail-v/step-0/rail").rect[3];
    assert!(rail_h_track_w > 40.0 && rail_v_track_h > 15.0);
    assert!(rt.presented("s-rail-h/step-0/rail/fill").expect("h fill 0").0[2] < 0.5);
    assert!(rt.presented("s-rail-v/step-0/rail/fill").expect("v fill 0").0[3] < 0.5);

    click_key(&mut rt, "s-nav-h/step-2");
    click_key(&mut rt, "s-rail-h/step-2");
    rt.frame(0.016);
    assert_eq!(rt.state.nav_cur, 2);
    assert_eq!(rt.state.rail_cur, 2);
    assert!(!rt.has_focus(), "Steps nav click must not sticky focus");

    // Sample mid-flight (~32ms out of 240ms) and check zero overshoot across the curve.
    let mut max_nav_hx = 0.0_f32;
    let mut max_nav_vy = 0.0_f32;
    let mut max_rail_hw = 0.0_f32;
    let mut max_rail_vh = 0.0_f32;

    rt.frame(0.032);
    let nav_h_mid = rt.presented("s-nav-h/step-2/nav-ink").expect("h ink mid").0[0];
    let nav_v_mid = rt.presented("s-nav-v/step-2/nav-ink").expect("v ink mid").0[1];
    let rail_h_mid = rt.presented("s-rail-h/step-0/rail/fill").expect("h fill mid").0[2];
    let rail_v_mid = rt.presented("s-rail-v/step-0/rail/fill").expect("v fill mid").0[3];

    assert!(
        nav_h_mid > nav_h_start_x + 5.0 && nav_h_mid < nav_h_step2_x - 2.0,
        "h nav ink must slide mid-way: start={nav_h_start_x}, mid={nav_h_mid}, dest={nav_h_step2_x}"
    );
    assert!(
        nav_v_mid > nav_v_start_y + 5.0 && nav_v_mid < nav_v_step2_y - 2.0,
        "v nav ink must slide mid-way: start={nav_v_start_y}, mid={nav_v_mid}, dest={nav_v_step2_y}"
    );
    assert!(
        rail_h_mid > 5.0 && rail_h_mid < rail_h_track_w - 2.0,
        "h rail fill must sweep smoothly: mid={rail_h_mid}, track={rail_h_track_w}"
    );
    assert!(
        rail_v_mid > 2.0 && rail_v_mid < rail_v_track_h - 1.0,
        "v rail fill must sweep smoothly: mid={rail_v_mid}, track={rail_v_track_h}"
    );

    for _ in 0..14 {
        rt.frame(0.02);
        max_nav_hx = max_nav_hx.max(rt.presented("s-nav-h/step-2/nav-ink").unwrap().0[0]);
        max_nav_vy = max_nav_vy.max(rt.presented("s-nav-v/step-2/nav-ink").unwrap().0[1]);
        max_rail_hw = max_rail_hw.max(rt.presented("s-rail-h/step-0/rail/fill").unwrap().0[2]);
        max_rail_vh = max_rail_vh.max(rt.presented("s-rail-v/step-0/rail/fill").unwrap().0[3]);
    }
    let nav_h_end = rt.presented("s-nav-h/step-2/nav-ink").unwrap().0[0];
    let nav_v_end = rt.presented("s-nav-v/step-2/nav-ink").unwrap().0[1];
    let rail_h_end = rt.presented("s-rail-h/step-0/rail/fill").unwrap().0[2];
    let rail_v_end = rt.presented("s-rail-v/step-0/rail/fill").unwrap().0[3];

    assert!((nav_h_end - nav_h_step2_x).abs() <= 1.0);
    assert!((nav_v_end - nav_v_step2_y).abs() <= 1.0);
    assert!((rail_h_end - rail_h_track_w).abs() <= 1.0);
    assert!((rail_v_end - rail_v_track_h).abs() <= 1.0);
    assert!(max_nav_hx <= nav_h_end + 0.5, "h nav ink overshot: max={max_nav_hx}, end={nav_h_end}");
    assert!(max_nav_vy <= nav_v_end + 0.5, "v nav ink overshot: max={max_nav_vy}, end={nav_v_end}");
    assert!(max_rail_hw <= rail_h_end + 0.5, "h rail overshot: max={max_rail_hw}, end={rail_h_end}");
    assert!(max_rail_vh <= rail_v_end + 0.5, "v rail overshot: max={max_rail_vh}, end={rail_v_end}");

    // Backward click retracts connecting rail smoothly back toward 0.
    click_key(&mut rt, "s-rail-h/step-0");
    rt.frame(0.016);
    rt.frame(0.032);
    let rail_h_back_mid = rt.presented("s-rail-h/step-0/rail/fill").unwrap().0[2];
    assert!(
        rail_h_back_mid > 2.0 && rail_h_back_mid < rail_h_track_w - 5.0,
        "h rail fill must retract smoothly on back click: mid={rail_h_back_mid}"
    );
    for _ in 0..14 {
        rt.frame(0.02);
    }
    assert!(rt.presented("s-rail-h/step-0/rail/fill").unwrap().0[2] < 0.5);
}

/// 2. `Tabs` active ink bar slides smoothly for Top Line, Left Vertical Line, and `indicator_size`.
#[test]
fn tabs_ink_bar_slides_across_top_left_and_custom_indicator() {
    struct State {
        top_k: String,
        left_k: String,
        cust_k: String,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let mk_panes = || {
            vec![
                TabPane::new("t1", "Tab 1", el().h(30.0)),
                TabPane::new("t2", "Tab 2 Longer", el().h(30.0)),
                TabPane::new("t3", "Tab 3", el().h(30.0)),
            ]
        };
        let body = col()
            .w_full()
            .gap(16.0)
            .padding(16.0)
            .child(
                Tabs::new("t-top", &s.top_k, mk_panes())
                    .on_change(|st: &mut State, k, _| st.top_k = k.to_owned())
                    .build(&ui_cx),
            )
            .child(
                Tabs::new("t-left", &s.left_k, mk_panes())
                    .position(TabPosition::Left)
                    .on_change(|st: &mut State, k, _| st.left_k = k.to_owned())
                    .build(&ui_cx),
            )
            .child(
                Tabs::new("t-cust", &s.cust_k, mk_panes())
                    .indicator_size(24.0)
                    .indicator_align(TabIndicatorAlign::Center)
                    .on_change(|st: &mut State, k, _| st.cust_k = k.to_owned())
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            top_k: "t1".into(),
            left_k: "t1".into(),
            cust_k: "t1".into(),
            store: WidgetStore::new(),
        },
        view,
        (900.0, 620.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let top_start = rt.presented("t-top/ink-t1").expect("top ink 1").0;
    let top_tab3 = find_el(&rt, "t-top/tab-t3").rect;
    let left_start = rt.presented("t-left/ink-t1").expect("left ink 1").0;
    let left_tab3 = find_el(&rt, "t-left/tab-t3").rect;
    let cust_start = rt.presented("t-cust/ink-t1").expect("cust ink 1").0;
    let cust_tab3 = find_el(&rt, "t-cust/tab-t3").rect;

    click_key(&mut rt, "t-top/tab-t3");
    click_key(&mut rt, "t-left/tab-t3");
    click_key(&mut rt, "t-cust/tab-t3");
    rt.frame(0.016);
    rt.frame(0.032);

    let top_mid = rt.presented("t-top/ink-t3").expect("top ink mid").0;
    let left_mid = rt.presented("t-left/ink-t3").expect("left ink mid").0;
    let cust_mid = rt.presented("t-cust/ink-t3").expect("cust ink mid").0;

    assert!(
        top_mid[0] > top_start[0] + 5.0 && top_mid[0] < top_tab3[0] - 2.0,
        "top tab ink must slide: start={}, mid={}, dest={}",
        top_start[0],
        top_mid[0],
        top_tab3[0]
    );
    assert!(
        left_mid[1] > left_start[1] + 5.0 && left_mid[1] < left_tab3[1] - 2.0,
        "left tab ink must slide: start={}, mid={}, dest={}",
        left_start[1],
        left_mid[1],
        left_tab3[1]
    );
    let cust_dest_x = cust_tab3[0] + (cust_tab3[2] - 24.0) * 0.5;
    assert!(
        cust_mid[0] > cust_start[0] + 5.0 && cust_mid[0] < cust_dest_x - 2.0,
        "custom indicator ink must slide: start={}, mid={}, dest={}",
        cust_start[0],
        cust_mid[0],
        cust_dest_x
    );

    for _ in 0..14 {
        rt.frame(0.02);
    }
    let top_end = rt.presented("t-top/ink-t3").unwrap().0;
    let left_end = rt.presented("t-left/ink-t3").unwrap().0;
    let cust_end = rt.presented("t-cust/ink-t3").unwrap().0;
    assert!((top_end[0] - top_tab3[0]).abs() <= 1.0 && (top_end[2] - top_tab3[2]).abs() <= 1.0);
    assert!((left_end[1] - left_tab3[1]).abs() <= 1.0 && (left_end[3] - left_tab3[3]).abs() <= 1.0);
    assert!((cust_end[0] - cust_dest_x).abs() <= 1.5 && (cust_end[2] - 24.0).abs() <= 1.0);
}

/// 3. `Segmented` active pill thumb slides smoothly in X + width behind label glyphs,
///    supports vertical stacking, and reverses cleanly when interrupted mid-flight.
#[test]
fn segmented_thumb_slides_behind_labels_with_variable_widths_and_reverses() {
    struct State {
        h_val: String,
        v_val: String,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let h_seg = Segmented::new(
            "seg-h",
            vec![
                SegmentedOption::new("day", "Day"),
                SegmentedOption::new("week", "Weekly"),
                SegmentedOption::new("quarter", "Quarterly Report"),
            ],
            &s.h_val,
        )
        .on_change(|st: &mut State, v, _| st.h_val = v.to_owned())
        .build(&ui_cx);
        let v_seg = Segmented::new(
            "seg-v",
            vec![
                SegmentedOption::new("a", "Top Row"),
                SegmentedOption::new("b", "Bottom Row"),
            ],
            &s.v_val,
        )
        .vertical(true)
        .on_change(|st: &mut State, v, _| st.v_val = v.to_owned())
        .build(&ui_cx);
        AntApp::new(col().padding(16.0).gap(16.0).child(h_seg).child(v_seg)).build(&ui_cx)
    }

    let theme = ConfigProvider::new().resolve();
    let mut rt = Runtime::new(
        State {
            h_val: "day".into(),
            v_val: "a".into(),
            store: WidgetStore::new(),
        },
        view,
        (720.0, 360.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let thumb_start = rt.presented("seg-h/thumb").expect("h thumb mounted").0;
    let day_r = find_el(&rt, "seg-h/day").rect;
    let q_r = find_el(&rt, "seg-h/quarter").rect;
    let v_start = rt.presented("seg-v/thumb").expect("v thumb mounted").0;
    let vb_r = find_el(&rt, "seg-v/b").rect;
    assert!((thumb_start[0] - day_r[0]).abs() <= 1.0 && (thumb_start[2] - day_r[2]).abs() <= 1.0);
    assert!(q_r[2] > day_r[2] + 30.0, "variable width options expected");

    // Click wide rightmost option + vertical bottom option.
    click_key(&mut rt, "seg-h/quarter");
    click_key(&mut rt, "seg-v/b");
    rt.frame(0.016);
    rt.frame(0.032);

    let thumb_mid = rt.presented("seg-h/thumb").unwrap().0;
    let v_mid = rt.presented("seg-v/thumb").unwrap().0;
    assert!(
        thumb_mid[0] > thumb_start[0] + 5.0 && thumb_mid[0] < q_r[0] - 2.0,
        "segmented thumb X must slide: start={}, mid={}, dest={}",
        thumb_start[0],
        thumb_mid[0],
        q_r[0]
    );
    assert!(
        thumb_mid[2] > thumb_start[2] + 5.0 && thumb_mid[2] < q_r[2] - 2.0,
        "segmented thumb width must morph: start={}, mid={}, dest={}",
        thumb_start[2],
        thumb_mid[2],
        q_r[2]
    );
    assert!(
        v_mid[1] > v_start[1] + 2.0 && v_mid[1] < vb_r[1] - 2.0,
        "vertical segmented thumb Y must slide: start={}, mid={}, dest={}",
        v_start[1],
        v_mid[1],
        vb_r[1]
    );

    // Paint order check: sliding elevated thumb rect emits strictly BEFORE label glyphs!
    let thumb_idx = rt
        .instances
        .iter()
        .position(|q| q.params[1] == KIND_RECT && approx_rect_color(q, theme.color_bg_elevated))
        .expect("sliding thumb rect emitted");
    let first_glyph_idx = rt
        .instances
        .iter()
        .position(|q| q.params[1] == KIND_GLYPH)
        .expect("segmented label glyphs emitted");
    assert!(
        thumb_idx < first_glyph_idx,
        "segmented thumb ({thumb_idx}) must render strictly behind option glyphs ({first_glyph_idx})"
    );

    // Reverse cleanly mid-flight back to `"day"`: Blend::Proportional reverses without backward dip past `thumb_mid[0]`.
    click_key(&mut rt, "seg-h/day");
    rt.frame(0.016);
    let rev1 = rt.presented("seg-h/thumb").unwrap().0[0];
    rt.frame(0.024);
    let rev2 = rt.presented("seg-h/thumb").unwrap().0[0];
    assert!(
        rev1 <= thumb_mid[0] + 0.5 && rev2 < rev1,
        "mid-flight reversal must head back toward day immediately without overshoot: mid={}, rev1={rev1}, rev2={rev2}",
        thumb_mid[0]
    );

    for _ in 0..16 {
        rt.frame(0.02);
    }
    let thumb_back = rt.presented("seg-h/thumb").unwrap().0;
    let v_end = rt.presented("seg-v/thumb").unwrap().0;
    assert!((thumb_back[0] - day_r[0]).abs() <= 1.0 && (thumb_back[2] - day_r[2]).abs() <= 1.0);
    assert!((v_end[1] - vb_r[1]).abs() <= 1.0);
}

/// 4. Horizontal `Menu` slides light bottom ink bar and dark background pill cleanly,
///    and `multiple(true)` stays safe without duplicate matched IDs.
#[test]
fn menu_horizontal_light_ink_and_dark_pill_slide_and_multiple_is_safe() {
    struct State {
        light_sel: String,
        dark_sel: String,
        multi_sel: Vec<String>,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let mk_items = || {
            vec![
                MenuItem::new("one", "Item One"),
                MenuItem::new("two", "Item Two Longer"),
                MenuItem::new("three", "Item Three"),
            ]
        };
        let light = Menu::new("m-light", mk_items())
            .mode(MenuMode::Horizontal)
            .selected(&s.light_sel)
            .on_select(|st: &mut State, k, _| st.light_sel = k.to_owned())
            .build(&ui_cx);
        let dark = Menu::new("m-dark", mk_items())
            .mode(MenuMode::Horizontal)
            .menu_theme(MenuTheme::Dark)
            .selected(&s.dark_sel)
            .on_select(|st: &mut State, k, _| st.dark_sel = k.to_owned())
            .build(&ui_cx);
        let multi = Menu::new("m-multi", mk_items())
            .mode(MenuMode::Horizontal)
            .multiple(true)
            .selected_keys(&s.multi_sel)
            .on_select(|st: &mut State, k, _| {
                if let Some(pos) = st.multi_sel.iter().position(|x| x == k) {
                    st.multi_sel.remove(pos);
                } else {
                    st.multi_sel.push(k.to_owned());
                }
            })
            .build(&ui_cx);
        AntApp::new(col().w_full().gap(16.0).padding(16.0).child(light).child(dark).child(multi))
            .build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            light_sel: "one".into(),
            dark_sel: "one".into(),
            multi_sel: vec!["one".into(), "two".into()],
            store: WidgetStore::new(),
        },
        view,
        (800.0, 320.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let light_start = rt.presented("m-light/ink-one").expect("light ink 1").0;
    let light_item3 = find_el(&rt, "m-light/h-three").rect;
    let dark_start = rt.presented("m-dark/dark-pill").expect("dark pill 1").0;
    let dark_item3 = find_el(&rt, "m-dark/h-three").rect;
    assert!(rt.duplicate_keys().is_empty());

    click_key(&mut rt, "m-light/h-three");
    click_key(&mut rt, "m-dark/h-three");
    rt.frame(0.016);
    rt.frame(0.032);

    let light_mid = rt.presented("m-light/ink-three").expect("light ink mid").0;
    let dark_mid = rt.presented("m-dark/dark-pill").expect("dark pill mid").0;
    assert!(
        light_mid[0] > light_start[0] + 5.0 && light_mid[0] < light_item3[0] + 16.0 - 2.0,
        "light horizontal menu ink must slide: start={}, mid={}, dest_item={}",
        light_start[0],
        light_mid[0],
        light_item3[0]
    );
    assert!(
        dark_mid[0] > dark_start[0] + 5.0 && dark_mid[0] < dark_item3[0] - 2.0,
        "dark horizontal menu pill must slide: start={}, mid={}, dest={}",
        dark_start[0],
        dark_mid[0],
        dark_item3[0]
    );

    for _ in 0..14 {
        rt.frame(0.02);
    }
    let light_end = rt.presented("m-light/ink-three").unwrap().0;
    let dark_end = rt.presented("m-dark/dark-pill").unwrap().0;
    assert!((dark_end[0] - dark_item3[0]).abs() <= 1.0 && (dark_end[2] - dark_item3[2]).abs() <= 1.0);
    assert!((light_end[0] - (light_item3[0] + 16.0)).abs() <= 1.5);
    assert!(rt.duplicate_keys().is_empty());
}

/// 5. Setting `ConfigProvider::motion(false)` (`theme.motion == false`) snaps all indicators in 1 frame.
#[test]
fn reduced_motion_snaps_all_indicators_immediately() {
    struct State {
        step: usize,
        tab: String,
        seg: String,
        menu: String,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().motion(false).resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w_full()
            .gap(12.0)
            .padding(16.0)
            .child(
                Steps::new(
                    "rm-steps",
                    s.step,
                    vec![StepItem::new("S1"), StepItem::new("S2"), StepItem::new("S3")],
                )
                .steps_style(StepsStyle::Navigation)
                .on_change(|st: &mut State, v, _| st.step = v)
                .build(&ui_cx),
            )
            .child(
                Tabs::new(
                    "rm-tabs",
                    &s.tab,
                    vec![
                        TabPane::new("a", "A", el().h(10.0)),
                        TabPane::new("b", "B", el().h(10.0)),
                    ],
                )
                .on_change(|st: &mut State, k, _| st.tab = k.to_owned())
                .build(&ui_cx),
            )
            .child(
                Segmented::new(
                    "rm-seg",
                    vec![SegmentedOption::new("x", "X"), SegmentedOption::new("y", "Y Longer")],
                    &s.seg,
                )
                .on_change(|st: &mut State, v, _| st.seg = v.to_owned())
                .build(&ui_cx),
            )
            .child(
                row().child(
                    Menu::new(
                        "rm-menu",
                        vec![MenuItem::new("m1", "M1"), MenuItem::new("m2", "M2")],
                    )
                    .mode(MenuMode::Horizontal)
                    .menu_theme(MenuTheme::Dark)
                    .selected(&s.menu)
                    .on_select(|st: &mut State, k, _| st.menu = k.to_owned())
                    .build(&ui_cx),
                ),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            step: 0,
            tab: "a".into(),
            seg: "x".into(),
            menu: "m1".into(),
            store: WidgetStore::new(),
        },
        view,
        (800.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    let step2_r = find_el(&rt, "rm-steps/step-2").rect;
    let tab_b_r = find_el(&rt, "rm-tabs/tab-b").rect;
    let seg_y_r = find_el(&rt, "rm-seg/y").rect;
    let menu_2_r = find_el(&rt, "rm-menu/h-m2").rect;

    click_key(&mut rt, "rm-steps/step-2");
    click_key(&mut rt, "rm-tabs/tab-b");
    click_key(&mut rt, "rm-seg/y");
    click_key(&mut rt, "rm-menu/h-m2");
    rt.frame(0.016);

    assert!((rt.presented("rm-steps/step-2/nav-ink").unwrap().0[0] - step2_r[0]).abs() <= 1.0);
    assert!((rt.presented("rm-tabs/ink-b").unwrap().0[0] - tab_b_r[0]).abs() <= 1.0);
    assert!((rt.presented("rm-seg/thumb").unwrap().0[0] - seg_y_r[0]).abs() <= 1.0);
    assert!((rt.presented("rm-menu/dark-pill").unwrap().0[0] - menu_2_r[0]).abs() <= 1.0);
}
