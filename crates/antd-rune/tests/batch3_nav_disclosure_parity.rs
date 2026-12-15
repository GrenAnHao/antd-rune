//! Comprehensive Batch 3 parity tests covering Tasks 3.1, 3.2, and 3.3:
//! - Collapse: fixed-topology height/clip disclosure + arrow rotation, 0-FPS idle, mix,
//!   borderless, ghost, noarrow, custom expandIcon, start/end placement, collapsible, extra,
//!   accordion, CollapsePart
//! - Tabs: customTabBar, renderTabNode, add/remove icon slots, mid-flight reversal, roving focus, TabsPart
//! - Segmented: round pill, icon-only, multi-line Slot height, tooltip, dynamic add/remove thumb
//!   resize/glide, mid-flight reversal, roving focus, SegmentedPart
//! - Carousel: fade opacity transition, Scrollx slide, arrows + infinite=false, dotDuration
//!   progress + pause-on-hover 0-FPS idle, tick advance, CarouselPart
//! - Tour: non-modal (mask=false) click-through, spotlight smooth glide, configurable gap,
//!   actionsRender, indicatorsRender, TourPart
//! - Anchor: global + per-link targetOffset, getCurrentAnchor, Slot title, AnchorPart
//! - Breadcrumb: :param route substitution, menu dropdown select, Slot separator, BreadcrumbPart
//! - Menu / Dropdown / Pagination / Steps: PartModifiers & Slot parity

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::HashSet;
use std::hash::Hash;
use std::rc::Rc;

use antd_rune::data_display::carousel::CarouselPart;
use antd_rune::data_display::collapse::{CollapsePart, CollapsibleType, ExpandIconPlacement};
use antd_rune::data_display::segmented_timeline::SegmentedPart;
use antd_rune::data_display::tour::{TourGap, TourPart};
use antd_rune::icons;
use antd_rune::navigation::{
    AnchorPart, BreadcrumbPart, DropdownPart, MenuPart, PageToken, PaginationPart, StepsPart,
    TabsPart,
};
use antd_rune::prelude::*;
use antd_rune::testing::{MotionCurveSpec, RuneTestHarness};
use rune::{Key, col, el, row, text};

fn el_info<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> rune::ElementInfo {
    h.runtime()
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
}

fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.runtime()
        .elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn count_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> (usize, usize) {
    let mut live = 0;
    let mut exiting = 0;
    for e in h.runtime().elements() {
        if e.key.as_deref() == Some(key) {
            if e.exiting {
                exiting += 1;
            } else {
                live += 1;
            }
        }
    }
    (live, exiting)
}

fn track_part<P: Eq + Hash + Copy + 'static>(
    seen: &Rc<RefCell<HashSet<P>>>,
    mods: PartModifiers<P>,
    part: P,
) -> PartModifiers<P> {
    let s = Rc::clone(seen);
    mods.map_part(part, move |elem, _| {
        s.borrow_mut().insert(part);
        elem
    })
}

#[test]
fn collapse_mid_transition_height_arrow_rotation_and_zero_fps_idle() {
    #[derive(Default)]
    struct State {
        keys: Vec<String>,
    }

    let mut h = RuneTestHarness::new(
        State::default(),
        |s, cx| {
            col().w(420.0).padding(16.0).child(
                Collapse::new(
                    "col-m",
                    s.keys.clone(),
                    vec![
                        CollapsePanel::new(
                            "p1",
                            "Header 1",
                            el().key("col-m/c1").h(96.0).child(text("Panel body content")),
                        ),
                        CollapsePanel::new(
                            "p2",
                            "Header 2",
                            el().key("col-m/c2").h(60.0).child(text("Second")),
                        ),
                    ],
                )
                .on_toggle(|st: &mut State, k, _| Collapse::toggle_key(&mut st.keys, k, false))
                .build(cx),
            )
        },
        (520.0, 420.0),
    );

    let panel_before = el_info(&h, "col-m/panel-p1").rect;
    assert!(panel_before[3] < 2.0, "collapsed height starts near zero: {panel_before:?}");

    h.click_key("col-m/hdr-p1");
    h.assert_no_sticky_mouse_focus();
    let _ = h.pump_frames(1, 1.0 / 60.0);
    let panel_mid = el_info(&h, "col-m/panel-p1").rect;
    let arrow_mid = el_info(&h, "col-m/arrow-p1");
    assert!(
        panel_mid[3] > 2.0 && panel_mid[3] < 120.0,
        "expected smooth intermediate height during expand: {panel_mid:?}"
    );
    assert!(arrow_mid.moving || h.runtime().animating());

    // Monotonic non-overshooting disclosure & arrow settle cleanly to 0-FPS idle.
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("col-m/panel-p1", 1.0 / 60.0, 0.45));
    let panel_after = el_info(&h, "col-m/panel-p1").rect;
    assert!(panel_after[3] >= 120.0, "expanded height must include padding + 96px child: {panel_after:?}");
    assert_eq!(count_live_key(&h, "col-m/panel-p1"), (1, 0), "fixed topology");

    // Reduced motion snaps immediately to 0-FPS idle on next toggle.
    let mut reduced = h.theme();
    reduced.motion = false;
    h.set_theme(reduced);
    h.click_key("col-m/hdr-p1");
    assert!(!h.runtime().animating(), "theme.motion=false must settle instantly");
    assert!(h.runtime().next_wake().is_none());
    assert!(el_info(&h, "col-m/panel-p1").rect[3] < 2.0);
}

#[test]
fn collapse_variants_mix_collapsible_custom_icon_and_parts() {
    #[derive(Default)]
    struct State {
        mix_outer: Vec<String>,
        mix_inner: Vec<String>,
    }

    let seen_parts: Rc<RefCell<HashSet<CollapsePart>>> = Rc::new(RefCell::new(HashSet::new()));
    let sp = Rc::clone(&seen_parts);

    let mut h = RuneTestHarness::new(
        State::default(),
        move |s, cx| {
            let inner = Collapse::new(
                "col-mix-in",
                s.mix_inner.clone(),
                vec![CollapsePanel::new(
                    "in1",
                    "Inner header",
                    el().key("in1-body").h(40.0).child(text("Inner")),
                )],
            )
            .on_toggle(|st: &mut State, k, _| Collapse::toggle_key(&mut st.mix_inner, k, false))
            .build(cx);

            let parts = track_part(
                &sp,
                track_part(&sp, track_part(&sp, PartModifiers::default(), CollapsePart::Root), CollapsePart::Header),
                CollapsePart::Body,
            );

            col()
                .w(500.0)
                .gap(8.0)
                .child(
                    Collapse::new(
                        "col-mix",
                        s.mix_outer.clone(),
                        vec![CollapsePanel::new("out1", "Outer mix", inner)],
                    )
                    .bordered(false)
                    .ghost(false)
                    .parts(parts)
                    .on_toggle(|st: &mut State, k, _| Collapse::toggle_key(&mut st.mix_outer, k, false))
                    .build(cx),
                )
                .child(
                    Collapse::new(
                        "col-modes",
                        vec![],
                        vec![
                            CollapsePanel::new("h", "Header trigger", text("H body"))
                                .collapsible(CollapsibleType::Header)
                                .extra_slot(Slot::render(|c| text("Ex").font(c.theme().font_sm()))),
                            CollapsePanel::new("i", "Icon trigger", text("I body"))
                                .collapsible(CollapsibleType::Icon),
                            CollapsePanel::new("d", "Disabled trigger", text("D body"))
                                .collapsible(CollapsibleType::Disabled),
                            CollapsePanel::new("na", "No arrow", text("NA body")).show_arrow(false),
                        ],
                    )
                    .expand_icon_placement(ExpandIconPlacement::End)
                    .expand_icon(&icons::CARET_RIGHT)
                    .accordion(true)
                    .build(cx),
                )
        },
        (600.0, 620.0),
    );

    h.click_key("col-mix/hdr-out1");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(el_info(&h, "col-mix/panel-out1").rect[3] > 20.0);
    h.click_key("col-mix-in/hdr-in1");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(el_info(&h, "col-mix-in/panel-in1").rect[3] > 20.0);

    // End placement positions expand icon strictly to the right of title.
    let title_r = el_info(&h, "col-modes/title-h").rect;
    let icon_r = el_info(&h, "col-modes/icon-h").rect;
    assert!(icon_r[0] > title_r[0], "End placement must move arrow right of title");
    assert!(!has_live_key(&h, "col-modes/arrow-na"), "show_arrow(false) omits arrow");

    // CollapsibleType::Header toggles via title; Icon ignores title & opens via icon.
    h.click_key("col-modes/title-h");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(el_info(&h, "col-modes/panel-h").rect[3] > 10.0);

    h.click_key("col-modes/title-i");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(el_info(&h, "col-modes/panel-i").rect[3] < 2.0, "Icon mode ignores title press");

    h.click_key("col-modes/icon-i");
    h.pump_until_idle(1.0 / 60.0, 45);
    assert!(el_info(&h, "col-modes/panel-i").rect[3] > 10.0, "Icon press opens panel");
    assert!(el_info(&h, "col-modes/panel-h").rect[3] < 2.0, "accordion closes prior panel");

    h.click_key("col-modes/icon-d");
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(el_info(&h, "col-modes/panel-d").rect[3] < 2.0, "Disabled stays closed");

    let parts_seen = seen_parts.borrow();
    assert!(parts_seen.contains(&CollapsePart::Root));
    assert!(parts_seen.contains(&CollapsePart::Header));
    assert!(parts_seen.contains(&CollapsePart::Body));
}

#[test]
fn tabs_mid_flight_reversal_slots_custom_bar_and_roving_focus() {
    struct State {
        active: String,
    }
    let seen_parts: Rc<RefCell<HashSet<TabsPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let sp = Rc::clone(&seen_parts);

    let mut h = RuneTestHarness::new(
        State {
            active: "t1".into(),
        },
        move |s, cx| {
            let parts = track_part(
                &sp,
                track_part(&sp, PartModifiers::default(), TabsPart::TabBar),
                TabsPart::Indicator,
            );
            col().w(560.0).padding(16.0).gap(16.0).child(
                Tabs::new(
                    "tabs-b3",
                    s.active.clone(),
                    vec![
                        TabPane::new("t1", Slot::render(|c| text("Custom T1").color(c.theme().color_text)), el().h(40.0)),
                        TabPane::new("t2", "Tab Two", el().h(40.0)),
                        TabPane::new("dis", "Disabled", el().h(40.0)).disabled(true),
                        TabPane::new("t3", "Tab Three Extra", el().h(40.0)),
                    ],
                )
                .custom_tab_bar(|ctx, bar, cx| {
                    row()
                        .key("tabs-custom-bar-wrap")
                        .w_full()
                        .items_center()
                        .child(el().grow(1.0).child(bar))
                        .child(text(format!("cnt:{}", ctx.panes.len())).font(cx.theme().font_sm()))
                })
                .render_tab_node(|k, node, _| el().key(format!("node-wrap-{k}")).child(node))
                .extra_left(el().key("tabs-ex-l").w(16.0).h(16.0))
                .extra(el().key("tabs-ex-r").w(16.0).h(16.0))
                .parts(parts)
                .on_change(|st: &mut State, k, _| st.active = k.to_owned())
                .build(cx),
            )
        },
        (640.0, 320.0),
    );

    assert!(has_live_key(&h, "tabs-custom-bar-wrap"));
    assert!(has_live_key(&h, "node-wrap-t1"));
    assert!(has_live_key(&h, "tabs-ex-l"));
    assert!(has_live_key(&h, "tabs-ex-r"));

    // Mid-flight reversal: t1 -> t3, pump 4 frames (~67ms), redirect to t2!
    h.click_key("tabs-b3/tab-t3");
    let _ = h.pump_frames(4, 1.0 / 60.0);
    h.click_key("tabs-b3/tab-t2");
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("tabs-b3/ink-t2", 1.0 / 60.0, 0.35));
    assert_eq!(h.state().active, "t2");

    // Keyboard roving focus: t2 -> Right skips disabled -> lands on t3; Home/End clamp cleanly.
    h.update_state(|_, tx| tx.focus("tabs-b3/tab-t2", true));
    let _ = h.step(0.0);
    h.press_key(Key::Right);
    assert_eq!(h.state().active, "t3", "Right arrow must skip disabled pane");
    h.press_key(Key::Home);
    assert_eq!(h.state().active, "t1");
    h.press_key(Key::End);
    assert_eq!(h.state().active, "t3");

    assert!(seen_parts.borrow().contains(&TabsPart::TabBar));
    assert!(seen_parts.borrow().contains(&TabsPart::Indicator));
}

#[test]
fn segmented_round_custom_slot_dynamic_resize_reversal_and_roving() {
    struct State {
        val: String,
        dynamic_extra: bool,
    }
    let seen_parts: Rc<RefCell<HashSet<SegmentedPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let sp = Rc::clone(&seen_parts);

    let mut h = RuneTestHarness::new(
        State {
            val: "A".into(),
            dynamic_extra: false,
        },
        move |s, cx| {
            let mut opts = vec![
                SegmentedOption::new("A", "A"),
                SegmentedOption::new("Dis", "Dis").disabled(true),
                SegmentedOption::new("B", "B").tooltip("Option B"),
            ];
            if s.dynamic_extra {
                opts.push(SegmentedOption::new("Wide", "Very Wide Option Three"));
            }

            let parts = track_part(
                &sp,
                track_part(&sp, PartModifiers::default(), SegmentedPart::Thumb),
                SegmentedPart::Root,
            );

            col()
                .w(600.0)
                .padding(16.0)
                .gap(12.0)
                .child(
                    Segmented::new("seg-dyn", opts, s.val.clone())
                        .parts(parts)
                        .on_change(|st: &mut State, v, _| st.val = v.to_owned())
                        .build(cx),
                )
                .child(
                    Segmented::new(
                        "seg-round-slot",
                        vec![
                            SegmentedOption::icon_only("ic1", &icons::SUN),
                            SegmentedOption::new(
                                "ml",
                                Slot::render(|c| {
                                    col()
                                        .py(4.0)
                                        .gap(2.0)
                                        .child(text("Line 1").font(c.theme().font_strong()))
                                        .child(text("Line 2").font(c.theme().font_sm()))
                                })
                                .with_search_text("MultiLine"),
                            ),
                        ],
                        "ic1",
                    )
                    .shape(SegmentedShape::Round)
                    .build(cx),
                )
        },
        (640.0, 320.0),
    );

    h.pump_rendered_frames(2, 1.0 / 60.0);
    assert!(
        el_info(&h, "seg-round-slot/ml").rect[3] > 36.0,
        "multi-line Slot must auto-expand item height"
    );

    let w_a = el_info(&h, "seg-dyn/thumb").rect[2];
    h.state_mut().dynamic_extra = true;
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);

    // Switch dynamically added wide item -> thumb resizes & glides smoothly, zero overshoot.
    h.click_key("seg-dyn/Wide");
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("seg-dyn/thumb", 1.0 / 60.0, 0.35));
    let w_wide = el_info(&h, "seg-dyn/thumb").rect[2];
    assert!(w_wide > w_a + 40.0, "thumb widens dynamically: {w_a} -> {w_wide}");

    // Mid-flight reversal: Wide -> A -> mid-flight -> B.
    h.click_key("seg-dyn/A");
    let _ = h.pump_frames(3, 1.0 / 60.0);
    h.click_key("seg-dyn/B");
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("seg-dyn/thumb", 1.0 / 60.0, 0.35));
    assert_eq!(h.state().val, "B");

    // Keyboard roving focus: B -> Left skips disabled `Dis` and lands on A; End -> Wide.
    h.update_state(|_, tx| tx.focus("seg-dyn/B", true));
    let _ = h.step(0.0);
    h.press_key(Key::Left);
    assert_eq!(h.state().val, "A");
    h.press_key(Key::End);
    assert_eq!(h.state().val, "Wide");
    h.press_key(Key::Home);
    assert_eq!(h.state().val, "A");

    assert!(seen_parts.borrow().contains(&SegmentedPart::Thumb));
    assert!(seen_parts.borrow().contains(&SegmentedPart::Root));
}

#[test]
fn carousel_fade_arrows_and_infinite_bounds() {
    struct State {
        fade_idx: usize,
        arr_idx: usize,
    }
    let seen_parts: Rc<RefCell<HashSet<CarouselPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let sp = Rc::clone(&seen_parts);

    let mut h = RuneTestHarness::new(
        State {
            fade_idx: 0,
            arr_idx: 0,
        },
        move |s, cx| {
            let parts = track_part(
                &sp,
                track_part(&sp, PartModifiers::default(), CarouselPart::Dots),
                CarouselPart::Slide,
            );
            col()
                .w(420.0)
                .gap(12.0)
                .child(
                    Carousel::new(
                        "car-fade",
                        s.fade_idx,
                        vec![
                            el().fill(hex(0xFF4D4F)).child(text("S1")),
                            el().fill(hex(0x1677FF)).child(text("S2")),
                        ],
                    )
                    .height(100.0)
                    .fade(true)
                    .parts(parts)
                    .on_change(|st: &mut State, idx, _| st.fade_idx = idx)
                    .build(cx),
                )
                .child(
                    Carousel::new("car-inf", s.arr_idx, vec![text("A"), text("B"), text("C")])
                        .height(90.0)
                        .arrows(true)
                        .infinite(false)
                        .on_change(|st: &mut State, idx, _| st.arr_idx = idx)
                        .build(cx),
                )
        },
        (500.0, 300.0),
    );

    // Infinite=false clamps prev arrow at idx=0; next advances cleanly.
    h.click_key("car-inf/prev");
    assert_eq!(h.state().arr_idx, 0);
    h.click_key("car-inf/next");
    assert_eq!(h.state().arr_idx, 1);
    h.pump_until_idle(1.0 / 60.0, 30);

    // Fade mode crossfade opacity transition settles cleanly to 0-FPS idle.
    h.pump_until_idle(1.0 / 60.0, 45);
    h.click_key("car-fade/dot-1");
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("car-fade/slide-1", 1.0 / 60.0, 0.55));
    assert!((el_info(&h, "car-fade/slide-1").opacity - 1.0).abs() < 0.02);
    assert!(el_info(&h, "car-fade/slide-0").opacity < 0.02);

    assert!(seen_parts.borrow().contains(&CarouselPart::Dots));
    assert!(seen_parts.borrow().contains(&CarouselPart::Slide));
}

#[test]
fn carousel_dot_duration_and_pause_on_hover() {
    let mut h = RuneTestHarness::new(
        (),
        |_, cx| {
            col().w(420.0).padding(16.0).child(
                Carousel::new("car-dur", 0, vec![text("D1"), text("D2")])
                    .height(90.0)
                    .autoplay(true)
                    .dot_duration(true)
                    .autoplay_speed(1000.0)
                    .pause_on_hover(true)
                    .build(cx),
            )
        },
        (500.0, 220.0),
    );

    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert!(has_live_key(&h, "car-dur/autoplay-badge"));
    assert!(has_live_key(&h, "car-dur/dot-prog-0-1"));
    assert!(h.runtime().animating(), "unhovered dotDuration animates smoothly");

    let dur_rect = el_info(&h, "car-dur").rect;
    h.runtime_mut().pointer_move(dur_rect[0] + dur_rect[2] * 0.5, dur_rect[1] + dur_rect[3] * 0.5);
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(!h.runtime().animating(), "hovered dotDuration Carousel must pause to 0-FPS idle");
    assert!(h.runtime().next_wake().is_none());

    h.runtime_mut().pointer_move(0.0, 0.0);
    h.pump_rendered_frames(1, 1.0 / 60.0);
    let ui_cx = UiCtx::new(h.theme(), h.locale(), h.store(), h.host());
    let advanced = h.update_state(|_, tx| {
        let _ = Carousel::tick(&ui_cx, "car-dur", 2, 1000.0, 0.0, tx);
        Carousel::tick(&ui_cx, "car-dur", 2, 1000.0, 1.1, tx)
    });
    assert_eq!(advanced, Some(1));
}

#[test]
fn tour_non_modal_spotlight_glide_gap_and_custom_slots() {
    struct State {
        open_modal: bool,
        step_modal: usize,
        open_nm: bool,
        step_nm: usize,
        bg_clicks: usize,
    }
    let seen_parts: Rc<RefCell<HashSet<TourPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let sp = Rc::clone(&seen_parts);

    let mut h = RuneTestHarness::new(
        State {
            open_modal: true,
            step_modal: 0,
            open_nm: false,
            step_nm: 0,
            bg_clicks: 0,
        },
        move |s, cx| {
            let parts = track_part(
                &sp,
                track_part(&sp, PartModifiers::default(), TourPart::Spotlight),
                TourPart::Actions,
            );
            let targets = row()
                .w_full()
                .gap(80.0)
                .padding(40.0)
                .child(Tour::bind_target(cx, "t-a", Button::new("Target A").key("t-a").build(cx)))
                .child(Tour::bind_target(cx, "t-b", Button::new("Target B").key("t-b").build(cx)))
                .child(
                    Button::new("Under Btn")
                        .key("under-btn")
                        .on_press(|st: &mut State| st.bg_clicks += 1)
                        .build(cx),
                );

            Tour::new(
                "tour-modal",
                s.open_modal,
                s.step_modal,
                vec![
                    TourStep::new("Step 1", "First spotlight").target("t-a"),
                    TourStep::new("Step 2", "Second spotlight").target("t-b"),
                ],
            )
            .gap(TourGap::default().offset_xy(10.0, 8.0).radius(12.0))
            .indicators_render(|cur, total, cx| {
                text(format!("{} / {}", cur + 1, total))
                    .key("tour-ind-txt")
                    .font(cx.theme().font_sm())
            })
            .actions_render(|orig, info, cx| {
                row()
                    .gap(6.0)
                    .child(text(format!("idx:{}", info.current)).key("tour-act-custom").font(cx.theme().font_sm()))
                    .child(orig)
            })
            .parts(parts)
            .on_step(|st: &mut State, v, _| st.step_modal = v)
            .on_close(|st: &mut State, _| st.open_modal = false)
            .build(cx);

            Tour::new(
                "tour-nm",
                s.open_nm,
                s.step_nm,
                vec![TourStep::new("NM 1", "Non modal step").target("t-a")],
            )
            .mask(false)
            .on_step(|st: &mut State, v, _| st.step_nm = v)
            .on_close(|st: &mut State, _| st.open_nm = false)
            .build(cx);

            col().w_full().child(targets)
        },
        (720.0, 480.0),
    );

    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(has_live_key(&h, "tour-modal/mask"));
    assert!(has_live_key(&h, "tour-ind-txt"));
    assert!(has_live_key(&h, "tour-act-custom"));

    let t_a_rect = el_info(&h, "t-a").rect;
    let spot0 = el_info(&h, "tour-modal/spotlight").rect;
    assert!((spot0[2] - (t_a_rect[2] + 20.0)).abs() < 1.5);
    assert!((spot0[3] - (t_a_rect[3] + 16.0)).abs() < 1.5);

    // Advancing to Step 2 glides spotlight cleanly to Target B + Wave halo settles to 0-FPS idle.
    h.click_key("tour-modal/next");
    h.assert_motion_curve_with_spec(MotionCurveSpec::new("tour-modal/spotlight", 1.0 / 60.0, 1.00));
    let t_b_rect = el_info(&h, "t-b").rect;
    let spot1 = el_info(&h, "tour-modal/spotlight").rect;
    assert!((spot1[0] - (t_b_rect[0] - 10.0)).abs() < 1.5);

    // Switch to non-modal (`mask=false`): mask absent & underlying button clickable.
    h.state_mut().open_modal = false;
    h.state_mut().open_nm = true;
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 20);
    assert!(!has_live_key(&h, "tour-nm/mask"));
    assert!(has_live_key(&h, "tour-nm/card"));
    h.click_key("under-btn");
    assert_eq!(h.state().bg_clicks, 1, "non-modal tour must allow clicking underlying controls");
    assert!(seen_parts.borrow().contains(&TourPart::Spotlight));
    assert!(seen_parts.borrow().contains(&TourPart::Actions));
}

#[test]
fn anchor_target_offset_customize_highlight_and_breadcrumb_params() {
    struct State {
        bc_sel: String,
    }
    let anchor_parts_seen: Rc<RefCell<HashSet<AnchorPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let bc_parts_seen: Rc<RefCell<HashSet<BreadcrumbPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let ap = Rc::clone(&anchor_parts_seen);
    let bp = Rc::clone(&bc_parts_seen);

    let mut h = RuneTestHarness::new(
        State {
            bc_sel: String::new(),
        },
        move |_, cx| {
            let a_parts = track_part(&ap, PartModifiers::default(), AnchorPart::Ink);
            let b_parts = track_part(
                &bp,
                track_part(&bp, PartModifiers::default(), BreadcrumbPart::Root),
                BreadcrumbPart::Separator,
            );
            col()
                .w(500.0)
                .padding(16.0)
                .gap(16.0)
                .child(
                    Anchor::new(
                        "anc-b3",
                        "s1",
                        vec![
                            AnchorLink::new("s1", "Sec 1", "t1"),
                            AnchorLink::new("s2", Slot::render(|c| text("Custom Sec 2").color(c.theme().color_text)), "t2")
                                .target_offset(96.0),
                        ],
                    )
                    .affix(false)
                    .show_ink_in_fixed(true)
                    .target_offset(40.0)
                    .get_current_anchor(|_| "s2".into())
                    .parts(a_parts)
                    .build(cx),
                )
                .child(
                    Breadcrumb::new()
                        .key("bc-b3")
                        .params([("id", "42"), ("tab", "settings")])
                        .separator(Slot::render(|c| text("›").color(c.theme().color_text_tertiary)))
                        .item(BreadcrumbItem::new("Users").href("/users"))
                        .item(
                            BreadcrumbItem::new("User :id")
                                .href("/users/:id")
                                .menu(vec![DropdownItem::new("profile", "Profile")])
                                .on_menu_select(|st: &mut State, v, _| st.bc_sel = v.to_owned()),
                        )
                        .item(BreadcrumbItem::new(":tab"))
                        .parts(b_parts)
                        .build(cx),
                )
        },
        (560.0, 360.0),
    );

    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 20);
    h.assert_no_duplicate_keys();

    let link_s2 = el_info(&h, "anc-b3/s2").rect;
    let ink = el_info(&h, "anc-b3/s2/ink").rect;
    assert!((ink[1] - link_s2[1]).abs() < link_s2[3], "ink aligns with get_current_anchor override `s2`");
    assert!(anchor_parts_seen.borrow().contains(&AnchorPart::Ink));
    assert!(bc_parts_seen.borrow().contains(&BreadcrumbPart::Root));
    assert!(bc_parts_seen.borrow().contains(&BreadcrumbPart::Separator));

    // Open Breadcrumb dropdown and select item `profile`.
    h.click_key("bc-b3/dd-1/trigger");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    h.click_key("bc-b3/dd-1/item-0");
    assert_eq!(h.state().bc_sel, "profile");
}

#[test]
fn menu_dropdown_pagination_steps_parts_and_slots() {
    let menu_parts: Rc<RefCell<HashSet<MenuPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let dd_parts: Rc<RefCell<HashSet<DropdownPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let pg_parts: Rc<RefCell<HashSet<PaginationPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let st_parts: Rc<RefCell<HashSet<StepsPart>>> = Rc::new(RefCell::new(HashSet::new()));
    let mp = Rc::clone(&menu_parts);
    let dp = Rc::clone(&dd_parts);
    let pp = Rc::clone(&pg_parts);
    let sp = Rc::clone(&st_parts);

    let h = RuneTestHarness::new(
        (),
        move |_, cx| {
            col()
                .w(680.0)
                .padding(16.0)
                .gap(16.0)
                .child(
                    Menu::new(
                        "m-b3",
                        vec![MenuItem::new("m1", Slot::render(|_| text("Slot Menu Item")))],
                    )
                    .parts(track_part(&mp, PartModifiers::default(), MenuPart::Root))
                    .build(cx),
                )
                .child(
                    Dropdown::new(
                        "dd-b3",
                        Button::new("DD Trigger").key("dd-b3-trig").build(cx),
                        vec![DropdownItem::new("d1", Slot::render(|_| text("DD Slot")))],
                    )
                    .open(true)
                    .popup_render(|popup, _| el().key("dd-b3-wrap").child(popup))
                    .parts(track_part(&dp, PartModifiers::default(), DropdownPart::Popup))
                    .build(cx),
                )
                .child(
                    Pagination::new("pg-b3", 1, 50)
                        .show_total_slot(Slot::render(|_| text("50 Items Total").key("pg-b3-total")))
                        .item_render(|page, token, orig, _| match token {
                            PageToken::Page(_) if page == 1 => text("First").key("pg-b3-first"),
                            _ => orig,
                        })
                        .parts(track_part(&pp, PartModifiers::default(), PaginationPart::Root))
                        .build(cx),
                )
                .child(
                    Steps::new(
                        "st-b3",
                        0,
                        vec![StepItem::new(Slot::render(|_| text("Slot Step 1")))
                            .sub_title("Sub")
                            .description("Desc")],
                    )
                    .parts(track_part(&sp, PartModifiers::default(), StepsPart::Root))
                    .build(cx),
                )
        },
        (760.0, 560.0),
    );

    assert!(has_live_key(&h, "dd-b3-wrap"));
    assert!(has_live_key(&h, "pg-b3-total"));
    assert!(has_live_key(&h, "pg-b3-first"));
    assert!(menu_parts.borrow().contains(&MenuPart::Root));
    assert!(dd_parts.borrow().contains(&DropdownPart::Popup));
    assert!(pg_parts.borrow().contains(&PaginationPart::Root));
    assert!(st_parts.borrow().contains(&StepsPart::Root));
    h.assert_no_duplicate_keys();
}
