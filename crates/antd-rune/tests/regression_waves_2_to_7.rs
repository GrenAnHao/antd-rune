//! Wave 2–7 headless UX, geometry, focus-policy, and keyboard regression suite.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element with key `{key}`"))
        .rect
}

fn right(r: [f32; 4]) -> f32 { r[0] + r[2] }
fn bottom(r: [f32; 4]) -> f32 { r[1] + r[3] }
fn center_x(r: [f32; 4]) -> f32 { r[0] + r[2] * 0.5 }
fn center_y(r: [f32; 4]) -> f32 { r[1] + r[3] * 0.5 }

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str, dt: f64) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(dt);
}

/// Wave 2: `Steps` zero-basis proportional widths + `Tabs`/`Menu`/`Pagination`/`Steps`
/// zero sticky click focus under `configure_cx` + `Dropdown` Escape dismiss & zero drift.
#[test]
fn wave2_steps_proportional_layout_and_nav_zero_sticky_focus() {
    struct State {
        step: usize,
        tab: String,
        h_menu: String,
        i_menu: String,
        page: usize,
        dd_open: bool,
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

        let body = col()
            .w_full()
            .h_full()
            .padding(20.0)
            .gap(16.0)
            .child(
                Steps::new(
                    "w2-steps",
                    s.step,
                    vec![
                        StepItem::new("A").description("Short"),
                        StepItem::new("Very Long Intermediate Step Title")
                            .description("Substantially longer copy that must not skew horizontal rail balance"),
                        StepItem::new("Done"),
                    ],
                )
                .on_change(|st: &mut State, idx, _| st.step = idx)
                .build(&ui_cx),
            )
            .child(
                Tabs::new(
                    "w2-tabs",
                    s.tab.clone(),
                    vec![
                        TabPane::new("t1", "Overview", text("Pane 1")),
                        TabPane::new("t2", "Settings", text("Pane 2")),
                    ],
                )
                .on_change(|st: &mut State, k, _| st.tab = k.to_owned())
                .build(&ui_cx),
            )
            .child(
                Menu::new("w2-hmenu", vec![MenuItem::new("home", "Home"), MenuItem::new("docs", "Docs")])
                    .mode(MenuMode::Horizontal)
                    .selected(s.h_menu.clone())
                    .on_select(|st: &mut State, k, _| st.h_menu = k.to_owned())
                    .build(&ui_cx),
            )
            .child(
                Menu::new("w2-imenu", vec![MenuItem::new("m1", "Alpha"), MenuItem::new("m2", "Beta")])
                    .selected(s.i_menu.clone())
                    .on_select(|st: &mut State, k, _| st.i_menu = k.to_owned())
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("w2-pager", s.page, 50)
                    .on_change(|st: &mut State, p, _| st.page = p)
                    .build(&ui_cx),
            )
            .child(
                Dropdown::new(
                    "w2-dd",
                    Button::new("Menu").key("w2-dd-btn").on_press(|st: &mut State| st.dd_open = !st.dd_open).build(&ui_cx),
                    vec![DropdownItem::new("a", "Action A"), DropdownItem::new("b", "Action B")],
                )
                .open(s.dd_open)
                .on_close(|st: &mut State, _| st.dd_open = false)
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { step: 0, tab: "t1".into(), h_menu: "home".into(), i_menu: "m1".into(), page: 1, dd_open: false, store: WidgetStore::new() },
        view,
        (880.0, 680.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let s0 = rect_of(&rt, "w2-steps/step-0");
    let s1 = rect_of(&rt, "w2-steps/step-1");
    assert!((s0[2] - s1[2]).abs() <= 2.0, "Steps non-last cols must share equal zero-basis widths: {s0:?} vs {s1:?}");

    click_key(&mut rt, "w2-steps/step-1", 0.016);
    assert!(rt.state.step == 1 && !rt.has_focus(), "Steps click must not leave sticky focus");
    click_key(&mut rt, "w2-tabs/tab-t2", 0.016);
    assert!(rt.state.tab == "t2" && !rt.has_focus(), "Tabs click must not leave sticky focus");
    click_key(&mut rt, "w2-hmenu/h-docs", 0.016);
    assert!(rt.state.h_menu == "docs" && !rt.has_focus(), "Horizontal Menu click must not leave sticky focus");
    click_key(&mut rt, "w2-imenu/item-m2", 0.016);
    assert!(rt.state.i_menu == "m2" && !rt.has_focus(), "Inline Menu click must not leave sticky focus");
    click_key(&mut rt, "w2-pager/page-3", 0.016);
    assert!(rt.state.page == 3 && !rt.has_focus(), "Pagination click must not leave sticky focus");

    click_key(&mut rt, "w2-dd-btn", 0.016);
    rt.frame(0.5);
    assert!(rt.state.dd_open);
    let dd_trig = rect_of(&rt, "w2-dd/trigger");
    let dd_menu = rect_of(&rt, "w2-dd/menu");
    assert!(dd_trig[2] < 160.0, "Dropdown trigger stretched: {dd_trig:?}");
    assert!((dd_menu[0] - dd_trig[0]).abs() <= 4.0, "Dropdown drifted: trig={dd_trig:?}, menu={dd_menu:?}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.dd_open, "Escape must close Dropdown");
}

/// Wave 3: `ColorPicker` `.w_fit()` trigger hugging, `DatePicker`/`TimePicker` Escape dismiss,
/// and `InputNumber` stepper click without sticky focus.
#[test]
fn wave3_entry_a_triggers_escape_and_input_number() {
    struct State {
        color: rune::Color,
        color_open: bool,
        date: Option<CalendarDate>,
        date_view: CalendarDate,
        date_open: bool,
        time: Option<TimeValue>,
        time_open: bool,
        num: f64,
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

        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                ColorPicker::new("w3-cp", s.color)
                    .open(s.color_open)
                    .show_text(true)
                    .on_toggle(|st: &mut State| st.color_open = !st.color_open)
                    .on_close(|st: &mut State, _| st.color_open = false)
                    .on_change(|st: &mut State, c, _| st.color = c)
                    .build(&ui_cx),
            )
            .child(
                el().w(240.0).child(
                    DatePicker::new("w3-dp", s.date, s.date_view)
                        .open(s.date_open)
                        .on_toggle(|st: &mut State| st.date_open = !st.date_open)
                        .on_close(|st: &mut State, _| st.date_open = false)
                        .on_change(|st: &mut State, d, _| st.date = d)
                        .on_view_change(|st: &mut State, v, _| st.date_view = v)
                        .build(&ui_cx),
                ),
            )
            .child(
                el().w(180.0).child(
                    TimePicker::new("w3-tp", s.time)
                        .open(s.time_open)
                        .on_toggle(|st: &mut State| st.time_open = !st.time_open)
                        .on_close(|st: &mut State, _| st.time_open = false)
                        .on_change(|st: &mut State, t, _| st.time = Some(t))
                        .build(&ui_cx),
                ),
            )
            .child(
                el().w(160.0).child(
                    InputNumber::new("w3-num", s.num)
                        .step(2.0)
                        .variant(Variant::Underlined)
                        .on_change(|st: &mut State, v, _| st.num = v)
                        .build(&ui_cx),
                ),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            color: PresetColor::Blue.seed(),
            color_open: false,
            date: Some(CalendarDate::new(2026, 12, 12)),
            date_view: CalendarDate::new(2026, 12, 1),
            date_open: false,
            time: Some(TimeValue::new(9, 30, 0)),
            time_open: false,
            num: 10.0,
            store: WidgetStore::new(),
        },
        view,
        (860.0, 600.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let cp_trig = rect_of(&rt, "w3-cp/trigger");
    assert!(cp_trig[2] < 160.0, "ColorPicker trigger must hug via .w_fit(): {cp_trig:?}");
    click_key(&mut rt, "w3-cp/trigger", 0.016);
    rt.frame(0.5);
    assert!(rt.state.color_open);
    let cp_pop = rect_of(&rt, "w3-cp/popup");
    assert!((cp_pop[0] - cp_trig[0]).abs() <= 4.0, "ColorPicker popup drifted: trig={cp_trig:?}, pop={cp_pop:?}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.color_open, "Escape must dismiss ColorPicker");

    click_key(&mut rt, "w3-dp/trigger", 0.016);
    assert!(rt.state.date_open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.date_open, "Escape must dismiss DatePicker");

    click_key(&mut rt, "w3-tp/trigger", 0.016);
    assert!(rt.state.time_open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.time_open, "Escape must dismiss TimePicker");

    click_key(&mut rt, "w3-num/up", 0.016);
    assert!((rt.state.num - 12.0).abs() < 1e-6 && !rt.has_focus(), "InputNumber stepper must not sticky focus");
}

/// Wave 4: `Slider` 1:1 mouse drag across TWO arbitrary widths (`537px` & `312px`) + Escape cancel,
/// `Select` trigger-matched width & Escape, `Switch`/`Checkbox`/`Radio` zero sticky focus.
#[test]
fn wave4_slider_1to1_drag_arbitrary_widths_and_choice_controls() {
    struct State {
        val_a: f32,
        val_b: f32,
        sel_open: bool,
        sel_val: Option<String>,
        sw: bool,
        chk: bool,
        radio: String,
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

        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                el().w(537.0).child(
                    Slider::new("w4-sl-a", s.val_a)
                        .range(0.0, 100.0)
                        .step(1.0)
                        .on_change(|st: &mut State, v, _| st.val_a = v)
                        .build(&ui_cx),
                ),
            )
            .child(
                Slider::new("w4-sl-b", s.val_b)
                    .range(0.0, 200.0)
                    .step(1.0)
                    .width(312.0)
                    .on_change(|st: &mut State, v, _| st.val_b = v)
                    .build(&ui_cx),
            )
            .child(
                el().w(260.0).child(
                    Select::new("w4-sel", vec![SelectOption::new("opt1", "Option 1"), SelectOption::new("opt2", "Option 2")])
                        .value(s.sel_val.as_deref())
                        .open(s.sel_open)
                        .on_toggle(|st: &mut State| st.sel_open = !st.sel_open)
                        .on_close(|st: &mut State, _| st.sel_open = false)
                        .on_choose(|st: &mut State, v, _| st.sel_val = Some(v.to_owned()))
                        .build(&ui_cx),
                ),
            )
            .child(
                row()
                    .gap(16.0)
                    .center_y()
                    .child(Switch::new("w4-sw", s.sw).on_change(|st: &mut State| st.sw = !st.sw).build(&ui_cx))
                    .child(Checkbox::new("w4-chk", s.chk).label("Agree").on_change(|st: &mut State| st.chk = !st.chk).build(&ui_cx))
                    .child(
                        RadioGroup::new("w4-rad", vec![ChoiceOption::new("a", "A"), ChoiceOption::new("b", "B")], s.radio.clone())
                            .on_change(|st: &mut State, v, _| st.radio = v.to_owned())
                            .build(&ui_cx),
                    ),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { val_a: 20.0, val_b: 50.0, sel_open: false, sel_val: Some("opt1".into()), sw: false, chk: false, radio: "a".into(), store: WidgetStore::new() },
        view,
        (720.0, 520.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // Responsive 537px Slider 1:1 mouse drag
    let sl_a = rect_of(&rt, "w4-sl-a");
    assert!((sl_a[2] - 537.0).abs() <= 1.0);
    let h0 = rect_of(&rt, "w4-sl-a/handle");
    let target_x = sl_a[0] + 7.0 + (sl_a[2] - 14.0) * 0.72;
    let mid_y = center_y(h0);
    rt.pointer_down(center_x(h0), mid_y);
    rt.frame(0.016);
    rt.pointer_move(target_x, mid_y);
    rt.frame(0.016);
    rt.pointer_up(target_x, mid_y);
    rt.frame(0.016);
    let h1 = rect_of(&rt, "w4-sl-a/handle");
    assert!((center_x(h1) - target_x).abs() <= 3.5, "537px Slider drifted: target={target_x}, cx={}", center_x(h1));

    // Explicit 312px Slider 1:1 drag + Escape cancel
    let sl_b = rect_of(&rt, "w4-sl-b");
    assert!((sl_b[2] - 312.0).abs() <= 1.0);
    let hb0 = rect_of(&rt, "w4-sl-b/handle");
    let target_bx = sl_b[0] + 7.0 + (sl_b[2] - 14.0) * 0.80;
    let mid_by = center_y(hb0);
    rt.pointer_down(center_x(hb0), mid_by);
    rt.frame(0.016);
    rt.pointer_move(target_bx, mid_by);
    rt.frame(0.016);
    rt.pointer_up(target_bx, mid_by);
    rt.frame(0.016);
    let hb1 = rect_of(&rt, "w4-sl-b/handle");
    assert!((center_x(hb1) - target_bx).abs() <= 3.0, "312px Slider drifted: target={target_bx}, cx={}", center_x(hb1));

    let saved_b = rt.state.val_b;
    rt.pointer_down(center_x(hb1), mid_by);
    rt.frame(0.016);
    rt.pointer_move(sl_b[0] + 20.0, mid_by);
    rt.frame(0.016);
    assert!((rt.state.val_b - saved_b).abs() > 20.0);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!((rt.state.val_b - saved_b).abs() < 1e-3, "Escape must restore {saved_b}, got {}", rt.state.val_b);

    // Select popup matches trigger width & closes on Escape
    click_key(&mut rt, "w4-sel/trigger", 0.016);
    rt.frame(0.5);
    assert!(rt.state.sel_open);
    let sel_trig = rect_of(&rt, "w4-sel/trigger");
    let sel_pop = rect_of(&rt, "w4-sel/popup");
    assert!((sel_pop[0] - sel_trig[0]).abs() <= 2.0 && (sel_pop[2] - sel_trig[2]).abs() <= 2.0);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.sel_open, "Escape must dismiss Select");

    click_key(&mut rt, "w4-sw", 0.016);
    assert!(rt.state.sw && !rt.has_focus(), "Switch must not sticky focus");
    click_key(&mut rt, "w4-chk", 0.016);
    assert!(rt.state.chk && !rt.has_focus(), "Checkbox must not sticky focus");
    click_key(&mut rt, "w4-rad/b", 0.016);
    assert!(rt.state.radio == "b" && !rt.has_focus(), "Radio must not sticky focus");
}

/// Wave 5: `Badge` `.w_fit()` hugging inside stretching container + `Calendar` equal 7-column layout.
#[test]
fn wave5_badge_w_fit_hugging_and_calendar_equal_7_columns() {
    struct W5State {
        store: WidgetStore,
    }
    fn view(s: &W5State, cx: &mut Cx<W5State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        let out = col()
            .w_full()
            .h_full()
            .padding(20.0)
            .gap(16.0)
            .child(Badge::count(25, el().w(42.0).h(42.0).radius(6.0).fill(theme.color_fill_secondary)).key("w5-badge-cnt").build(&ui_cx))
            .child(Badge::dot(el().w(36.0).h(36.0).radius(6.0).fill(theme.color_fill_secondary)).key("w5-badge-dot").build(&ui_cx))
            .child(Calendar::new("w5-cal-full", CalendarDate::new(2026, 12, 12)).fullscreen(true).build(&ui_cx))
            .child(el().w(350.0).child(Calendar::new("w5-cal-card", CalendarDate::new(2026, 12, 12)).fullscreen(false).build(&ui_cx)));
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(W5State { store: WidgetStore::new() }, view, (880.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let bc = rect_of(&rt, "w5-badge-cnt");
    let bd = rect_of(&rt, "w5-badge-dot");
    assert!(bc[2] <= 50.0 && bd[2] <= 44.0, "Badge must hug via .w_fit(): cnt={bc:?}, dot={bd:?}");

    let full_ws: Vec<f32> = (6..=12).map(|d| rect_of(&rt, &format!("w5-cal-full/d-{d}"))[2]).collect();
    let (f_min, f_max) = (full_ws.iter().copied().fold(f32::INFINITY, f32::min), full_ws.iter().copied().fold(0.0_f32, f32::max));
    assert!((f_max - f_min) <= 1.5 && f_min > 100.0, "Fullscreen Calendar 7 cols unequal: {full_ws:?}");

    let card_cxs: Vec<f32> = (6..=12).map(|d| center_x(rect_of(&rt, &format!("w5-cal-card/d-{d}")))).collect();
    let steps: Vec<f32> = card_cxs.windows(2).map(|w| w[1] - w[0]).collect();
    let (s_min, s_max) = (steps.iter().copied().fold(f32::INFINITY, f32::min), steps.iter().copied().fold(0.0_f32, f32::max));
    assert!((s_max - s_min) <= 1.5 && s_min > 40.0, "Card Calendar 7 cols unevenly spaced: {steps:?}");
}

/// Wave 6: `Popover` & `Tooltip` `.w_fit()` zero drift & wrapped multi-line non-overflow + Escape +
/// `Segmented`/`Tree` zero sticky focus.
#[test]
fn wave6_popover_tooltip_zero_drift_non_overflow_and_display_focus() {
    struct State {
        pop_open: bool,
        seg: String,
        tree_sel: Option<String>,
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

        let body = col()
            .w_full()
            .h_full()
            .px(40.0)
            .pt(260.0)
            .gap(24.0)
            .child(
                Popover::new(
                    "w6-pop",
                    Button::new("Hover/Click Me").key("w6-pop-btn").on_press(|st: &mut State| st.pop_open = !st.pop_open).build(&ui_cx),
                    col()
                        .w_full()
                        .gap(6.0)
                        .child(
                            text("Deliberately long multi-line Popover body text that must wrap cleanly inside the bounded card width without pushing content outside the bottom padding.")
                                .w_full()
                                .font(theme.font_base())
                                .color(theme.color_text)
                                .wrap(),
                        )
                        .child(text("Tail Marker").key("w6-pop-tail").font(theme.font_sm()).color(theme.color_text_secondary)),
                )
                .title("Multi-Line Popover Title")
                .open(s.pop_open)
                .on_close(|st: &mut State, _| st.pop_open = false)
                .build(&ui_cx),
            )
            .child(
                Tooltip::new("w6-tip", "Anchored tooltip text", Button::new("Tip Target").key("w6-tip-btn").build(&ui_cx))
                    .open(true)
                    .placement(Placement::Bottom)
                    .build(&ui_cx),
            )
            .child(
                Segmented::new("w6-seg", vec![SegmentedOption::new("day", "Daily"), SegmentedOption::new("wk", "Weekly")], s.seg.clone())
                    .on_change(|st: &mut State, v, _| st.seg = v.to_owned())
                    .build(&ui_cx),
            )
            .child({
                let mut t = Tree::new("w6-tree", vec![TreeNode::new("n1", "Root Node")])
                    .on_select(|st: &mut State, k, _| st.tree_sel = Some(k.to_owned()));
                if let Some(sel) = &s.tree_sel {
                    t = t.selected(sel.clone());
                }
                t.build(&ui_cx)
            });

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { pop_open: true, seg: "day".into(), tree_sel: None, store: WidgetStore::new() },
        view,
        (960.0, 640.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let pop_trig = rect_of(&rt, "w6-pop/trigger");
    let pop_card = rect_of(&rt, "w6-pop/card");
    let pop_tail = rect_of(&rt, "w6-pop-tail");
    assert!(pop_trig[2] < 180.0 && pop_card[0] < 100.0, "Popover drifted: trig={pop_trig:?}, card={pop_card:?}");
    assert!(bottom(pop_tail) <= bottom(pop_card) - 10.0, "Popover wrapped content overflowed: card={pop_card:?}, tail={pop_tail:?}");

    let tip_trig = rect_of(&rt, "w6-tip/trigger");
    let tip_bub = rect_of(&rt, "w6-tip/tip");
    assert!(tip_trig[2] < 160.0 && tip_bub[0] < 100.0 && tip_bub[1] >= bottom(tip_trig) - 1.0, "Tooltip drifted: trig={tip_trig:?}, tip={tip_bub:?}");

    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.pop_open, "Escape must dismiss Popover");

    click_key(&mut rt, "w6-seg/wk", 0.016);
    assert!(rt.state.seg == "wk" && !rt.has_focus(), "Segmented must not sticky focus");
    click_key(&mut rt, "w6-tree/node-n1", 0.016);
    assert!(rt.state.tree_sel.as_deref() == Some("n1") && !rt.has_focus(), "Tree must not sticky focus");
}

/// Wave 7: `Modal` & `Drawer` (Right + Left) Escape dismiss + `focus_return`, plus `Popconfirm` Escape.
#[test]
fn wave7_modal_drawer_popconfirm_escape_and_focus_return() {
    struct State {
        modal_open: bool,
        drawer_open: bool,
        drawer_side: DrawerPlacement,
        popconfirm_open: bool,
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

        let body = col()
            .w_full()
            .h_full()
            .padding(32.0)
            .gap(16.0)
            .child(Button::new("Open Modal").key("w7-modal-trig").primary().on_press(|st: &mut State| st.modal_open = true).build(&ui_cx))
            .child(Button::new("Open Drawer").key("w7-drawer-trig").on_press(|st: &mut State| st.drawer_open = true).build(&ui_cx))
            .child(
                Popconfirm::new(
                    "w7-pc",
                    s.popconfirm_open,
                    "Confirm action?",
                    Button::new("Trigger PC").key("w7-pc-trig").on_press(|st: &mut State| st.popconfirm_open = true).build(&ui_cx),
                )
                .on_cancel(|st: &mut State, _| st.popconfirm_open = false)
                .on_confirm(|st: &mut State, _| st.popconfirm_open = false)
                .build(&ui_cx),
            )
            .child(
                Modal::new("w7-modal", s.modal_open, "Wave 7 Modal", text("Modal body content"))
                    .focus_return("w7-modal-trig")
                    .on_cancel(|st: &mut State, _| st.modal_open = false)
                    .on_ok(|st: &mut State, _| st.modal_open = false)
                    .build(&ui_cx),
            )
            .child(
                Drawer::new(
                    "w7-drawer",
                    s.drawer_open,
                    "Wave 7 Drawer",
                    Watermark::new(
                        "CONFIDENTIAL",
                        col()
                            .key("w7-wm-body")
                            .gap(8.0)
                            .child(text("Drawer body content")),
                    )
                    .key("w7-wm")
                    .build(&ui_cx),
                )
                .placement(s.drawer_side)
                .focus_return("w7-drawer-trig")
                .on_close(|st: &mut State, _| st.drawer_open = false)
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { modal_open: false, drawer_open: false, drawer_side: DrawerPlacement::Right, popconfirm_open: false, store: WidgetStore::new() },
        view,
        (960.0, 640.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // 1. Modal: open via keyboard (Tab -> Enter) -> settled 520px width -> Escape closes -> focus returns to trigger
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.5);
    assert!(rt.state.modal_open, "Enter on focused w7-modal-trig must open Modal");
    let m_rect = rect_of(&rt, "w7-modal");
    assert!((m_rect[2] - 520.0).abs() <= 1.0, "Default Modal width must be 520px, got {m_rect:?}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.5);
    assert!(!rt.state.modal_open, "Escape must close Modal");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(rt.state.modal_open, "Modal must restore focus to w7-modal-trig via focus_return");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.5);
    assert!(!rt.state.modal_open);

    // 2. Drawer (Right + Left): keyboard open (Tab -> Enter) -> edge-pinned -> Escape -> focus returns to trigger
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.5);
    assert!(rt.state.drawer_open, "Enter on focused w7-drawer-trig must open Drawer");
    let d_right = rect_of(&rt, "w7-drawer");
    assert!((right(d_right) - 960.0).abs() <= 1.0 && (d_right[2] - 378.0).abs() <= 1.0, "Right Drawer geometry: {d_right:?}");
    let wm_body = rect_of(&rt, "w7-wm-body");
    assert!((wm_body[2] - 330.0).abs() <= 2.0, "Watermark must stretch col child to full Drawer inner width (330px), got {wm_body:?}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.5);
    assert!(!rt.state.drawer_open, "Escape must close Drawer");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert!(rt.state.drawer_open, "Drawer must restore focus to w7-drawer-trig via focus_return");

    rt.update(|s, _| s.drawer_side = DrawerPlacement::Left);
    rt.frame(0.5);
    let d_left = rect_of(&rt, "w7-drawer");
    assert!(d_left[0].abs() <= 1.0, "Left Drawer must pin to x=0: {d_left:?}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.5);
    assert!(!rt.state.drawer_open);

    // Mouse-clicked Drawer dismisses on Escape without leaving a sticky focus box
    click_key(&mut rt, "w7-drawer-trig", 0.016);
    rt.frame(0.5);
    assert!(rt.state.drawer_open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.5);
    assert!(!rt.state.drawer_open && !rt.has_focus(), "Mouse-opened Drawer close must not leave sticky focus");

    // 3. Popconfirm Escape dismiss
    click_key(&mut rt, "w7-pc-trig", 0.016);
    assert!(rt.state.popconfirm_open);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(!rt.state.popconfirm_open, "Escape must dismiss Popconfirm");
}
