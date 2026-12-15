//! Comprehensive headless parity & interaction suite for `Steps` (Ant Design v6.7.3).

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Runtime, col};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element `{key}`"))
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn compute_display_steps_matches_use_display_steps_windowing() {
    let items: Vec<StepItem> = (0..7).map(|i| StepItem::new(format!("Step {i}"))).collect();

    // Windows 0..=6 for maxCount=5, 7 items (exact port of AntD useDisplaySteps.ts)
    let cases: &[(usize, Vec<Option<usize>>, usize)] = &[
        (0, vec![Some(0), Some(1), Some(2), None, Some(5), Some(6)], 0),
        (1, vec![Some(0), Some(1), Some(2), None, Some(5), Some(6)], 1),
        (2, vec![Some(0), Some(1), Some(2), Some(3), None, Some(6)], 2),
        (3, vec![Some(0), None, Some(2), Some(3), Some(4), None, Some(6)], 3),
        (4, vec![Some(0), None, Some(3), Some(4), Some(5), Some(6)], 3),
        (5, vec![Some(0), Some(1), None, Some(4), Some(5), Some(6)], 4),
        (6, vec![Some(0), Some(1), None, Some(4), Some(5), Some(6)], 5),
    ];
    for &(cur, ref expected_origins, expected_active) in cases {
        let (out, active) = compute_display_steps(&items, cur, 0, Some(5));
        let got: Vec<Option<usize>> = out.iter().map(|d| d.origin_index).collect();
        assert_eq!(got, *expected_origins, "cur={cur}");
        assert_eq!(active, Some(expected_active), "active cur={cur}");
    }

    // Hidden error status propagates to the collapsed ellipsis placeholder.
    let mut err_items = items.clone();
    err_items[4] = err_items[4].clone().status(StepStatus::Error);
    let (out, _) = compute_display_steps(&err_items, 0, 0, Some(5));
    assert_eq!(out[3].origin_index, None);
    assert_eq!(out[3].item.title, "");
    assert_eq!(out[3].item.status, Some(StepStatus::Error));
    assert!(out[3].item.disabled);

    // Initial offset maps current relative to `initial`.
    let (out_init, active_init) = compute_display_steps(&items[..4], 3, 1, None);
    assert_eq!(out_init.len(), 4);
    assert_eq!(active_init, Some(2));
}

#[test]
fn steps_max_count_initial_ellipsis_no_click_and_zero_sticky_focus() {
    struct State {
        cur: usize,
        changes: Vec<usize>,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let items: Vec<StepItem> = (1..=7).map(|i| StepItem::new(format!("Step {i}"))).collect();
        let body = col().w_full().padding(16.0).child(
            Steps::new("mc", s.cur, items)
                .initial(1)
                .max_count(5)
                .on_change(|st: &mut State, v, _| {
                    st.cur = v;
                    st.changes.push(v);
                })
                .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            cur: 1,
            changes: Vec::new(),
            store: WidgetStore::new(),
        },
        view,
        (1000.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.016);

    // Semantic keys at cur=1, initial=1 -> step-0, step-1, step-2, ellipsis-2-5, step-5, step-6
    let ellipsis = find_el(&rt, "mc/ellipsis-2-5");
    assert!(!ellipsis.focusable, "ellipsis must not be focusable");
    click_key(&mut rt, "mc/ellipsis-2-5");
    assert_eq!(rt.state.cur, 1, "clicking ellipsis must not change current");
    assert!(rt.state.changes.is_empty(), "clicking ellipsis must not fire on_change");

    // Clicking final step ("mc/step-6") should report `initial + origin_index` = 1 + 6 = 7
    click_key(&mut rt, "mc/step-6");
    assert_eq!(rt.state.cur, 7);
    assert_eq!(rt.state.changes, vec![7]);
    assert!(!rt.has_focus(), "pointer click must leave zero sticky focus");

    // Clicking step-5 at cur=7 -> window [0, 1, ellipsis-1-4, 4, 5, 6] => index 5 -> 1+5=6
    click_key(&mut rt, "mc/step-5");
    assert_eq!(rt.state.cur, 6);
    assert!(!rt.has_focus());
}

#[test]
fn steps_panel_variant_and_uncontrolled_click_parity() {
    struct State {
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let items = vec![
            StepItem::new("Step 1").sub_title("00:00:05").description("Desc A"),
            StepItem::new("Step 2").description("Desc B"),
            StepItem::new("Step 3").description("Desc C"),
        ];
        let body = col()
            .w_full()
            .gap(16.0)
            .padding(16.0)
            .child(
                Steps::new("pnl-filled", 0, items.clone())
                    .steps_style(StepsStyle::Panel)
                    .variant(StepsVariant::Filled)
                    .clickable(true)
                    .build(&ui_cx),
            )
            .child(
                Steps::new("pnl-outlined", 1, items)
                    .steps_style(StepsStyle::Panel)
                    .variant(StepsVariant::Outlined)
                    .small(true)
                    .clickable(true)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            store: WidgetStore::new(),
        },
        view,
        (1000.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.016);

    let r0 = find_el(&rt, "pnl-filled/step-0").rect;
    let r1 = find_el(&rt, "pnl-filled/step-1").rect;
    let r2 = find_el(&rt, "pnl-filled/step-2").rect;
    assert!((r0[1] - r1[1]).abs() < 1.0 && (r1[1] - r2[1]).abs() < 1.0);
    assert!(r0[0] + r0[2] <= r1[0] + 0.5 && r1[0] + r1[2] <= r2[0] + 0.5);
    assert!(r0[2] > 200.0 && r1[2] > 200.0 && r2[2] > 200.0);

    // Uncontrolled click updates store selection without panic or sticky focus.
    click_key(&mut rt, "pnl-outlined/step-2");
    assert!(!rt.has_focus());
}

#[test]
fn steps_inline_offset_tooltip_progress_arc_and_responsive_collapse() {
    struct State {
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new()
            .resolve()
            .with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        let inline_items = vec![
            StepItem::new("Step 1").description("Tooltip line 1"),
            StepItem::new("Step 2").description("Tooltip line 2"),
            StepItem::new("Step 3").description("Tooltip line 3"),
        ];
        let inline = Steps::new("inl", 1, inline_items)
            .steps_style(StepsStyle::Inline)
            .variant(StepsVariant::Outlined)
            .offset(2)
            .title_color(theme.primary.base)
            .subtitle_color(theme.color_text_secondary)
            .rail_color(theme.color_split)
            .build(&ui_cx);

        let std_items = vec![
            StepItem::new("Finished"),
            StepItem::new("In Progress"),
            StepItem::new("Waiting"),
        ];
        let responsive_std = Steps::new("resp", 1, std_items.clone())
            .percent(60.0)
            .build(&ui_cx);
        let non_resp_panel = Steps::new("pnl", 0, std_items)
            .steps_style(StepsStyle::Panel)
            .build(&ui_cx);

        let body = col()
            .w_full()
            .gap(16.0)
            .padding(16.0)
            .child(inline)
            .child(responsive_std)
            .child(non_resp_panel);
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            store: WidgetStore::new(),
        },
        view,
        (1000.0, 600.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.016);

    // Inline offset spacers occupy equal flex columns before step-0, and descriptions are tooltips (not raw text).
    let off0 = find_el(&rt, "inl/offset-0").rect;
    let off1 = find_el(&rt, "inl/offset-1").rect;
    let inl0 = find_el(&rt, "inl/step-0").rect;
    let _tip0 = find_el(&rt, "inl/tip-0/trigger");
    assert!(off0[2] > 100.0 && (off0[2] - off1[2]).abs() < 2.0);
    assert!(
        (off1[2] - inl0[2]).abs() < 2.0,
        "step inside tooltip must match offset column width: off1={off1:?}, inl0={inl0:?}"
    );

    // Inline step hover tooltip appears after AntD's 100ms mouseEnterDelay (not Rune's 500ms default)
    // and transfers across sibling inline steps within `skip_delay`.
    let (tx0, ty0) = rt.find("inl/tip-0/trigger").expect("inl/tip-0/trigger center");
    rt.pointer_move(tx0, ty0);
    rt.frame(1.0 / 60.0);
    rt.frame(0.11);
    assert_eq!(
        rt.help_tooltip().map(|(t, _)| t),
        Some("Tooltip line 1"),
        "inline step tooltip should open near 0.1s rather than 0.5s"
    );
    let (tx1, ty1) = rt.find("inl/tip-1/trigger").expect("inl/tip-1/trigger center");
    rt.pointer_move(tx1, ty1);
    rt.frame(0.02);
    assert_eq!(
        rt.help_tooltip().map(|(t, _)| t),
        Some("Tooltip line 2"),
        "moving to adjacent inline step should switch tooltip via skip_delay"
    );

    // No raw inline description text or fake `"60%"` pill text inside tree.
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(!texts.iter().any(|t| t == "Tooltip line 1"));
    assert!(!texts.iter().any(|t| t == "60%"), "ProgressIcon must use arc without % text badge");

    // Wide desktop: standard steps stay horizontal.
    let r0 = find_el(&rt, "resp/step-0").rect;
    let r1 = find_el(&rt, "resp/step-1").rect;
    assert!((r0[1] - r1[1]).abs() < 2.0 && r1[0] > r0[0]);

    // Mobile xs (< 576px): standard steps auto-collapse to vertical, while Panel stays horizontal.
    let mut rt_xs = Runtime::new(
        State {
            store: WidgetStore::new(),
        },
        view,
        (480.0, 600.0),
        Env::new(true, 1.0),
    );
    rt_xs.frame(0.016);
    let r0_m = find_el(&rt_xs, "resp/step-0").rect;
    let r1_m = find_el(&rt_xs, "resp/step-1").rect;
    assert!(r1_m[1] > r0_m[1], "standard horizontal Steps must stack vertically below 576px");
    let p0_m = find_el(&rt_xs, "pnl/step-0").rect;
    let p1_m = find_el(&rt_xs, "pnl/step-1").rect;
    assert!((p0_m[1] - p1_m[1]).abs() < 2.0, "Panel Steps stay horizontal below 576px");
}

#[test]
fn steps_click_swaps_number_to_check_without_ghosting() {
    struct State {
        app_cur: usize,
        raw_cur: usize,
        store: WidgetStore,
    }

    fn view_wrapped(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let items = vec![
            StepItem::new("Step 1").description("Content 1"),
            StepItem::new("Step 2").description("Content 2"),
            StepItem::new("Step 3").description("Content 3"),
        ];
        let body = col()
            .w_full()
            .gap(16.0)
            .padding(16.0)
            .child(
                Steps::new("st-app", s.app_cur, items.clone())
                    .on_change(|st: &mut State, v, _| st.app_cur = v)
                    .build(&ui_cx),
            )
            .child(
                Steps::new("st-standalone", s.raw_cur, items)
                    .on_change(|st: &mut State, v, _| st.raw_cur = v)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            app_cur: 0,
            raw_cur: 0,
            store: WidgetStore::new(),
        },
        view_wrapped,
        (960.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.016);

    // Click Step 3 on `st-app` (`current` moves 0 -> 2; steps 0 & 1 swap `"1"`/`"2"` for Check icon).
    click_key(&mut rt, "st-app/step-2");
    assert_eq!(rt.state.app_cur, 2);
    assert!(!rt.has_focus(), "pointer click must leave zero sticky focus");

    // Sample at +50ms (right inside Rune's default 240ms/300ms cross-fade window).
    rt.frame(0.05);
    let _icon0 = find_el(&rt, "st-app/step-0/icon");
    // Click Step 3 on standalone `Steps` as well and step 50ms.
    click_key(&mut rt, "st-standalone/step-2");
    assert_eq!(rt.state.raw_cur, 2);
    rt.frame(0.05);

    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        !texts.iter().any(|t| t == "1" || t == "2"),
        "swapped step numbers must unmount immediately with zero cross-fade ghosting, got: {texts:?}"
    );
    assert_eq!(
        texts.iter().filter(|t| t.as_str() == "3").count(),
        2,
        "both active third steps must keep '3'"
    );

    // Also verify bare `Steps` outside `AntApp` unmounts `"1"`/`"2"` immediately.
    struct BareState {
        cur: usize,
        store: WidgetStore,
    }
    fn view_bare(s: &BareState, cx: &mut Cx<BareState>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let out = Steps::new(
            "st-bare",
            s.cur,
            vec![StepItem::new("A"), StepItem::new("B"), StepItem::new("C")],
        )
        .on_change(|st: &mut BareState, v, _| st.cur = v)
        .build(&ui_cx);
        let _ = ui_cx.finish_frame();
        out
    }
    let mut rt_bare = Runtime::new(
        BareState {
            cur: 0,
            store: WidgetStore::new(),
        },
        view_bare,
        (720.0, 120.0),
        Env::new(true, 1.0),
    );
    rt_bare.frame(0.016);
    click_key(&mut rt_bare, "st-bare/step-2");
    rt_bare.frame(0.05);
    assert_eq!(rt_bare.state.cur, 2);
    let bare_texts: Vec<String> = rt_bare.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(!bare_texts.iter().any(|t| t == "1" || t == "2"));
}

#[test]
fn steps_max_count_reappearing_title_has_no_blue_background_and_style_class_works() {
    struct State {
        cur: usize,
        store: WidgetStore,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let items: Vec<StepItem> = (1..=7).map(|i| StepItem::new(format!("Step {i}"))).collect();

        let inline_items = vec![
            StepItem::new("Step 1").content("Tip 1"),
            StepItem::new("Step 2").content("Tip 2"),
            StepItem::new("Step 3").content("Tip 3"),
        ];
        let iv_items = vec![
            StepItem::new("Step 1").sub_title("Sub Title").content("Tip 1"),
            StepItem::new("Step 2").sub_title("Sub Title").content("Tip 2"),
        ];
        let sc_items = vec![
            StepItem::new("Finished").content("This is a content."),
            StepItem::new("In Progress").content("This is a content."),
        ];
        let sc_root = StepsStyles::new()
            .root_border(2.0, theme.color_border)
            .root_border_dashed(true)
            .root_border_radius(theme.border_radius)
            .root_padding(theme.padding);

        let body = col()
            .w_full()
            .gap(16.0)
            .padding(16.0)
            .child(
                Steps::new("mc", s.cur, items)
                    .max_count(5)
                    .on_change(|st: &mut State, v, _| st.cur = v)
                    .build(&ui_cx),
            )
            .child(
                Button::new("Prev")
                    .key("mc-prev")
                    .on_press(|st: &mut State| st.cur = st.cur.saturating_sub(1))
                    .build(&ui_cx),
            )
            .child(
                Steps::new("inl-h", 1, inline_items)
                    .steps_style(StepsStyle::Inline)
                    .build(&ui_cx),
            )
            .child(
                Steps::new("iv-h", 1, iv_items)
                    .steps_style(StepsStyle::Inline)
                    .build(&ui_cx),
            )
            .child(
                Steps::new("sc-obj", 1, sc_items.clone())
                    .styles(
                        sc_root
                            .clone()
                            .item_icon_radius_pct(0.30)
                            .item_content_italic(true),
                    )
                    .build(&ui_cx),
            )
            .child(
                Steps::new("sc-fn", 1, sc_items)
                    .steps_style(StepsStyle::Navigation)
                    .styles(sc_root)
                    .styles_fn(|info| {
                        if info.steps_style == StepsStyle::Navigation {
                            StepsStyles::new().root_border_color(hex(0x1890FF))
                        } else {
                            StepsStyles::new()
                        }
                    })
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            cur: 6,
            store: WidgetStore::new(),
        },
        view,
        (1000.0, 720.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.016);

    // Inline row heights must match Official Web `45px` (inline) and `65px` (inline-variant with subTitle).
    let inl_r = find_el(&rt, "inl-h/step-0").rect;
    let iv_r = find_el(&rt, "iv-h/step-0").rect;
    assert!((inl_r[3] - 45.0).abs() <= 1.0, "Inline step height expected 45px, got {}", inl_r[3]);
    assert!((iv_r[3] - 65.0).abs() <= 1.0, "Inline-variant step height expected 65px, got {}", iv_r[3]);

    // Step backward across omitted steps (`6 -> 5 -> 4 -> 3 -> 2 -> 1`):
    // reappearing titles (`Step 4`, `Step 3`, `Step 2`) must NEVER inherit a blue rail background.
    for expected_cur in (1..=5).rev() {
        click_key(&mut rt, "mc-prev");
        assert_eq!(rt.state.cur, expected_cur);
        rt.frame(0.05);
        for el in rt.elements() {
            if let Some(k) = el.key.as_deref()
                && k.starts_with("mc/")
                && k.ends_with("/title")
            {
                assert_eq!(
                    el.fill.a, 0.0,
                    "reappearing step title `{k}` at cur={expected_cur} flashed non-transparent fill: {:?}",
                    el.fill
                );
            }
        }
    }

    // Semantic `styles` & `styles_fn` mount dashed border roots cleanly.
    let sc_obj = find_el(&rt, "sc-obj");
    let sc_fn = find_el(&rt, "sc-fn");
    assert!(sc_obj.rect[3] > 60.0 && sc_fn.rect[3] > 60.0);
}
