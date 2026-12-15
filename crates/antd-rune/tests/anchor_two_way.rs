//! Headless Rune runtime tests verifying 1:1 Ant Design two-way `Anchor` binding:
//! click -> scroll + click-lock, wheel/programmatic scroll -> active sync, and nested scroll isolation.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{AppSpec, Cx, El, Env, Runtime, ScrollSpec, col, el, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element `{key}`"))
        .rect
}

fn settle_frames<S: 'static>(rt: &mut Runtime<S>, n: usize) {
    for _ in 0..n {
        rt.frame(0.05);
    }
}

#[test]
fn anchor_uncontrolled_click_scrolls_and_wheel_syncs_active() {
    #[derive(Default)]
    struct UnctrlState {
        store: WidgetStore,
    }

    fn view(s: &UnctrlState, cx: &mut Cx<UnctrlState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let scroller = Anchor::bind_viewport(
            &ui_cx,
            "u-anc-2way",
            col()
                .key("u-scroll")
                .w(320.0)
                .h(240.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(Anchor::bind_target(&ui_cx, "u-anc-2way", "u-p1", el().key("u-p1").w_full().h(220.0).child(text("P1"))))
                .child(Anchor::bind_target(&ui_cx, "u-anc-2way", "u-p2", el().key("u-p2").w_full().h(220.0).child(text("P2"))))
                .child(Anchor::bind_target(&ui_cx, "u-anc-2way", "u-p3", el().key("u-p3").w_full().h(160.0).child(text("P3")))),
        );

        let anchor = el().w(140.0).child(
            Anchor::new(
                "u-anc-2way",
                "p1",
                vec![
                    AnchorLink::new("p1", "Part 1", "u-p1"),
                    AnchorLink::new("p2", "Part 2", "u-p2"),
                    AnchorLink::new("p3", "Part 3", "u-p3"),
                ],
            )
            .affix(false)
            .show_ink_in_fixed(true)
            .target_offset(12.0)
            .build(&ui_cx),
        );

        let _ = ui_cx.finish_frame();
        row().w_full().h_full().px(20.0).py(20.0).gap(16.0).child(scroller).child(anchor)
    }

    let mut rt = rune::App::new(AppSpec::new("anc-u", (540.0, 320.0), UnctrlState::default, view))
        .headless_runtime((540.0, 320.0), Env::new(false, 1.0));
    let check_cx = UiCtx::new(
        AntTheme::light(),
        AntLocale::en_us(),
        rt.state.store.clone(),
        Rc::new(HeadlessHost::new()),
    );
    rt.frame(0.0);
    settle_frames(&mut rt, 4);
    assert_eq!(Anchor::active_key(&check_cx, "u-anc-2way").as_deref(), Some("p1"));

    // 1. Click Part 2 -> smoothly glides (NOT instant cut!) AND slides ink bar, zero sticky focus
    let vp = rect_of(&rt, "u-scroll");
    let p2_before = rect_of(&rt, "u-p2")[1];
    let p1_ink_y = rt.presented("u-anc-2way/p1/ink").expect("p1 ink").0[1];
    let target_y = vp[1] + 12.0;

    rt.click("u-anc-2way/p2");
    rt.frame(0.016);
    rt.frame(0.05);
    assert_eq!(Anchor::active_key(&check_cx, "u-anc-2way").as_deref(), Some("p2"));
    assert!(!rt.has_focus(), "Anchor link click must not leave sticky focus");

    // Mid-flight assertion: scroll must be smoothly transitioning (neither unmoved nor snapped!)
    let p2_mid = rect_of(&rt, "u-p2")[1];
    assert!(
        p2_mid < p2_before - 5.0 && p2_mid > target_y + 10.0,
        "Anchor click must smoothly glide instead of instant snap: before={p2_before}, mid={p2_mid}, target={target_y}"
    );
    // Mid-flight ink bar assertion: matched 2px indicator must be sliding smoothly downward
    let p2_link_y = rect_of(&rt, "u-anc-2way/p2")[1];
    let ink_mid_y = rt.presented("u-anc-2way/p2/ink").expect("p2 ink mid-flight").0[1];
    assert!(
        ink_mid_y > p1_ink_y + 0.5 && ink_mid_y < p2_link_y + 4.0,
        "Anchor ink bar must slide smoothly between links: start={p1_ink_y}, mid={ink_mid_y}, dest_row={p2_link_y}"
    );

    // After settling (~1s), scroll lands precisely at vp_top + target_offset(12.0)
    settle_frames(&mut rt, 24);
    let p2_after_click = rect_of(&rt, "u-p2");
    assert!(
        (p2_after_click[1] - target_y).abs() <= 2.0,
        "u-p2 top should settle at vp_top+12 ({target_y}), got {}",
        p2_after_click[1]
    );

    // 2. Click short bottom section Part 3 -> smooth glide clamps at max, click-lock holds p3
    rt.click("u-anc-2way/p3");
    settle_frames(&mut rt, 24);
    assert_eq!(Anchor::active_key(&check_cx, "u-anc-2way").as_deref(), Some("p3"));

    // 3. Wheel scroll UP inside viewport -> releases click-lock and syncs back to p2, then p1
    let cx_vp = vp[0] + vp[2] * 0.5;
    let cy_vp = vp[1] + vp[3] * 0.5;
    rt.wheel(cx_vp, cy_vp, 120.0);
    settle_frames(&mut rt, 10);
    assert_eq!(
        Anchor::active_key(&check_cx, "u-anc-2way").as_deref(),
        Some("p2"),
        "scrolling up from bottom must sync active anchor to p2"
    );

    rt.wheel(cx_vp, cy_vp, 320.0);
    settle_frames(&mut rt, 10);
    assert_eq!(
        Anchor::active_key(&check_cx, "u-anc-2way").as_deref(),
        Some("p1"),
        "scrolling back to top must sync active anchor to p1"
    );

    // 4. Wheel scroll DOWN to bottom -> syncs to p3
    rt.wheel(cx_vp, cy_vp, -480.0);
    settle_frames(&mut rt, 10);
    assert_eq!(
        Anchor::active_key(&check_cx, "u-anc-2way").as_deref(),
        Some("p3"),
        "scrolling to bottom must highlight final anchor p3"
    );
}

#[test]
fn anchor_controlled_on_change_and_programmatic_scroll_sync() {
    struct CtrlState {
        store: WidgetStore,
        active: String,
        changes: Vec<String>,
    }

    fn init() -> CtrlState {
        CtrlState {
            store: WidgetStore::new(),
            active: "s1".into(),
            changes: Vec::new(),
        }
    }

    fn view(s: &CtrlState, cx: &mut Cx<CtrlState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let on_spy = |st: &mut CtrlState, k: &str, _: &mut rune::Tx| {
            st.active = k.to_owned();
            st.changes.push(k.to_owned());
        };

        let scroller = Anchor::bind_viewport(
            &ui_cx,
            "ctrl-anc",
            col()
                .key("ctrl-scroll")
                .w(320.0)
                .h(220.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(Anchor::bind_target_tx(&ui_cx, "ctrl-anc", "cs-1", el().key("cs-1").w_full().h(200.0).child(text("S1")), on_spy))
                .child(Anchor::bind_target_tx(&ui_cx, "ctrl-anc", "cs-2", el().key("cs-2").w_full().h(200.0).child(text("S2")), on_spy))
                .child(Anchor::bind_target_tx(&ui_cx, "ctrl-anc", "cs-3", el().key("cs-3").w_full().h(180.0).child(text("S3")), on_spy)),
        );

        let top_btn = Button::new("Top")
            .key("btn-back-top")
            .on_press_tx(|_: &mut CtrlState, tx| tx.scroll_to_y("ctrl-scroll", 0.0))
            .build(&ui_cx);

        let anchor = col()
            .w(140.0)
            .gap(12.0)
            .child(
                Anchor::new(
                    "ctrl-anc",
                    s.active.clone(),
                    vec![
                        AnchorLink::new("s1", "Section 1", "cs-1"),
                        AnchorLink::new("s2", "Section 2", "cs-2"),
                        AnchorLink::new("s3", "Section 3", "cs-3"),
                    ],
                )
                .affix(false)
                .show_ink_in_fixed(true)
                .on_click(|st: &mut CtrlState, k, _| st.active = k.to_owned())
                .on_change(|st: &mut CtrlState, k, _| st.changes.push(k.to_owned()))
                .build(&ui_cx),
            )
            .child(top_btn);

        let _ = ui_cx.finish_frame();
        row().w_full().h_full().px(16.0).py(16.0).gap(16.0).child(scroller).child(anchor)
    }

    let mut rt = rune::App::new(AppSpec::new("anc-ctrl", (540.0, 300.0), init, view))
        .headless_runtime((540.0, 300.0), Env::new(false, 1.0));
    rt.frame(0.0);
    settle_frames(&mut rt, 4);
    assert_eq!(rt.state.active, "s1");

    // Click s3 -> smooth glides to s3, updates controlled state + fires on_change once (zero mid-glide flicker!)
    rt.click("ctrl-anc/s3");
    settle_frames(&mut rt, 24);
    assert_eq!(rt.state.active, "s3");
    assert_eq!(rt.state.changes, vec!["s3"]);

    // Programmatic external scroll back to top releases click-lock and syncs state back to s1
    rt.click("btn-back-top");
    settle_frames(&mut rt, 10);
    assert_eq!(
        rt.state.active, "s1",
        "external tx.scroll_to_y(0.0) must release click-lock and sync active back to s1"
    );
    assert_eq!(rt.state.changes.last().map(String::as_str), Some("s1"));

    // Mid-glide wheel takeover: click s3, then scroll UP immediately with wheel -> cancels glide & restores s1
    rt.click("ctrl-anc/s3");
    rt.frame(0.016);
    rt.frame(0.03);
    let vp = rect_of(&rt, "ctrl-scroll");
    rt.wheel(vp[0] + 60.0, vp[1] + 60.0, 260.0);
    settle_frames(&mut rt, 14);
    assert_eq!(
        rt.state.active, "s1",
        "wheel input mid-glide must immediately cancel click-lock and hand control to user"
    );

    // Wheel scroll down past s2 -> syncs controlled state to s2 without spamming duplicates
    rt.wheel(vp[0] + 60.0, vp[1] + 60.0, -220.0);
    settle_frames(&mut rt, 10);
    assert_eq!(rt.state.active, "s2");
    let count_before = rt.state.changes.len();
    settle_frames(&mut rt, 4);
    assert_eq!(rt.state.changes.len(), count_before, "idle frames must not re-fire on_change");
}

#[test]
fn anchor_nested_scroll_is_immune_to_outer_scroll() {
    #[derive(Default)]
    struct NestState {
        store: WidgetStore,
    }

    fn view(s: &NestState, cx: &mut Cx<NestState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let inner_scroll = Anchor::bind_viewport(
            &ui_cx,
            "inner-anc",
            col()
                .key("inner-scroll")
                .w(260.0)
                .h(180.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(Anchor::bind_target(&ui_cx, "inner-anc", "in-1", el().key("in-1").w_full().h(160.0).child(text("I1"))))
                .child(Anchor::bind_target(&ui_cx, "inner-anc", "in-2", el().key("in-2").w_full().h(160.0).child(text("I2"))))
                .child(Anchor::bind_target(&ui_cx, "inner-anc", "in-3", el().key("in-3").w_full().h(160.0).child(text("I3")))),
        );

        let inner_card = row()
            .w_full()
            .gap(12.0)
            .child(inner_scroll)
            .child(
                el().w(120.0).child(
                    Anchor::new(
                        "inner-anc",
                        "i1",
                        vec![
                            AnchorLink::new("i1", "Inner 1", "in-1"),
                            AnchorLink::new("i2", "Inner 2", "in-2"),
                            AnchorLink::new("i3", "Inner 3", "in-3"),
                        ],
                    )
                    .affix(false)
                    .show_ink_in_fixed(true)
                    .build(&ui_cx),
                ),
            );

        let _ = ui_cx.finish_frame();
        col()
            .key("outer-scroll")
            .w(500.0)
            .h(300.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(el().key("outer-top").w_full().h(100.0).child(text("Outer Top")))
            .child(inner_card)
            .child(el().key("outer-bot").w_full().h(600.0).child(text("Outer Bottom")))
    }

    let mut rt = rune::App::new(AppSpec::new("anc-nest", (520.0, 320.0), NestState::default, view))
        .headless_runtime((520.0, 320.0), Env::new(false, 1.0));
    let check_cx = UiCtx::new(
        AntTheme::light(),
        AntLocale::en_us(),
        rt.state.store.clone(),
        Rc::new(HeadlessHost::new()),
    );
    rt.frame(0.0);
    settle_frames(&mut rt, 4);
    assert_eq!(Anchor::active_key(&check_cx, "inner-anc").as_deref(), Some("i1"));

    let outer_top_y0 = rect_of(&rt, "outer-top")[1];

    // Clicking inner-anc/i2 smoothly glides ONLY inner-scroll, leaving outer-scroll untouched
    rt.click("inner-anc/i2");
    settle_frames(&mut rt, 24);
    assert_eq!(Anchor::active_key(&check_cx, "inner-anc").as_deref(), Some("i2"));
    let outer_top_y1 = rect_of(&rt, "outer-top")[1];
    assert!(
        (outer_top_y1 - outer_top_y0).abs() <= 1.0,
        "clicking inner anchor must not scroll outer container: before={outer_top_y0} after={outer_top_y1}"
    );

    // Wheel-scrolling outer container over outer-top must NOT alter inner-anc active key
    rt.wheel(450.0, 40.0, -80.0);
    settle_frames(&mut rt, 10);
    let outer_top_y2 = rect_of(&rt, "outer-top")[1];
    assert!(outer_top_y2 < outer_top_y0 - 20.0, "outer container should have scrolled");
    assert_eq!(
        Anchor::active_key(&check_cx, "inner-anc").as_deref(),
        Some("i2"),
        "outer scroll must not corrupt inner anchor active state"
    );

    // Scrolling inner-scroll completely offscreen above outer viewport must also keep i2 intact
    rt.wheel(450.0, 260.0, -400.0);
    settle_frames(&mut rt, 10);
    assert_eq!(
        Anchor::active_key(&check_cx, "inner-anc").as_deref(),
        Some("i2"),
        "offscreen-culled inner scroll container must keep its active state"
    );
}
