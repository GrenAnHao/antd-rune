//! Headless tests for uncontrolled fallback state, keyboard navigation, `allow_clear`,
//! `focus_return`, and `.keyboard_focus_only()` hygiene across Data Entry popups & triggers.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, text};

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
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
fn uncontrolled_select_keyboard_nav_clear_and_escape() {
    struct Empty {
        store: WidgetStore,
    }
    fn view(s: &Empty, cx: &mut Cx<Empty>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col().w(300.0).padding(24.0).child(
            Select::new(
                "u-sel",
                vec![
                    SelectOption::new("a", "Alpha"),
                    SelectOption::new("b", "Beta").disabled(true),
                    SelectOption::new("c", "Charlie"),
                ],
            )
            .value(Some("a"))
            .allow_clear(true)
            .build(&ui_cx),
        );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(Empty { store: WidgetStore::new() }, view, (640.0, 480.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(all_text(&rt).contains("Alpha"));

    // Click to open uncontrolled Select and pick option 2 ("Charlie")
    click_key(&mut rt, "u-sel/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-sel/popup"), "uncontrolled Select must open on click");
    click_key(&mut rt, "u-sel/opt-2");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-sel/popup"), "Single Select must close after picking");
    assert!(all_text(&rt).contains("Charlie"));

    // Clear resets to placeholder
    click_key(&mut rt, "u-sel/clear");
    assert!(all_text(&rt).contains("Please select"));

    // Keyboard navigation: focus trigger with Tab, ArrowDown opens, ArrowDown -> Alpha, ArrowDown -> Charlie (skips disabled Beta), Enter picks
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Down));
    rt.frame(0.35);
    assert!(has_key(&rt, "u-sel/popup"), "ArrowDown on focused trigger must open Select");
    rt.key(KeyEvent::from(Key::Down)); // active -> 0 (Alpha)
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Down)); // active -> 2 (Charlie, skips disabled Beta)
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-sel/popup"), "Enter must commit and close Select");
    assert!(all_text(&rt).contains("Charlie"), "keyboard nav must skip disabled Beta and pick Charlie");

    // Re-open and dismiss with Escape
    click_key(&mut rt, "u-sel/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-sel/popup"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-sel/popup"), "Escape must dismiss uncontrolled Select");
}

#[test]
fn uncontrolled_date_range_and_time_pickers_with_clear() {
    struct Empty {
        store: WidgetStore,
    }
    fn view(s: &Empty, cx: &mut Cx<Empty>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w(320.0)
            .padding(24.0)
            .gap(16.0)
            .child(DatePicker::new("u-dp", None, CalendarDate::new(2026, 12, 1)).build(&ui_cx))
            .child(RangePicker::new("u-rp", None, None, CalendarDate::new(2026, 12, 1)).build(&ui_cx))
            .child(TimePicker::new("u-tp", None).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(Empty { store: WidgetStore::new() }, view, (960.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Uncontrolled DatePicker: open -> next month -> Today -> clear
    click_key(&mut rt, "u-dp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-dp/panel"));
    click_key(&mut rt, "u-dp/nm");
    let hdr_txt = all_text(&rt);
    assert!(hdr_txt.contains("Jan") && hdr_txt.contains("2027"), "uncontrolled DatePicker must flip month: {hdr_txt}");
    click_key(&mut rt, "u-dp/today");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-dp/panel"));
    assert!(all_text(&rt).contains("2026-12-12"));
    click_key(&mut rt, "u-dp/clear");
    assert!(!all_text(&rt).contains("2026-12-12"));

    // 2. Uncontrolled RangePicker: open -> pick 15 then 5 (auto-sorts to 05..15) -> clear
    click_key(&mut rt, "u-rp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-rp/popup"));
    click_key(&mut rt, "u-rp-l/d-15");
    assert!(has_key(&rt, "u-rp/popup"), "first range pick must keep popup open");
    click_key(&mut rt, "u-rp-l/d-5");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-rp/popup"), "second range pick must close popup");
    let txt = all_text(&rt);
    assert!(txt.contains("2026-12-05") && txt.contains("2026-12-15"), "RangePicker must hold both dates: {txt}");
    click_key(&mut rt, "u-rp/clear");
    assert!(!all_text(&rt).contains("2026-12-05"), "RangePicker clear must reset range");

    // 3. Uncontrolled TimePicker: open -> pick 14:15 (visible inside 360px scroll viewport) -> OK -> clear
    click_key(&mut rt, "u-tp/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-tp/popup"));
    click_key(&mut rt, "u-tp/hr-14");
    click_key(&mut rt, "u-tp/min-15");
    click_key(&mut rt, "u-tp/ok");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-tp/popup"));
    let t_txt = all_text(&rt);
    assert!(t_txt.contains("14:15:00"), "expected 14:15:00, got: {t_txt}");
    click_key(&mut rt, "u-tp/clear");
    assert!(!all_text(&rt).contains("14:15:00"));
}

#[test]
fn uncontrolled_cascader_tree_select_and_zero_sticky_focus() {
    struct State {
        collapsed: bool,
        clicks: usize,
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
        let cas = Cascader::new(
            "u-cas",
            vec![CascaderNode::new("zj", "Zhejiang").children(vec![CascaderNode::new("hz", "Hangzhou")])],
            vec![],
        )
        .allow_clear(true)
        .build(&ui_cx);

        let ts = TreeSelect::new(
            "u-ts",
            vec![TreeNode::new("p1", "Parent 1").children(vec![TreeNode::new("l1", "Leaf One")])],
        )
        .allow_clear(true)
        .build(&ui_cx);

        let sider = Sider::new("u-sider")
            .collapsible(true)
            .collapsed(s.collapsed)
            .on_collapse(|st: &mut State| st.collapsed = !st.collapsed)
            .child(text("Nav"))
            .build(&ui_cx);

        let body = col()
            .w_full()
            .h_full()
            .padding(20.0)
            .gap(12.0)
            .child(cas)
            .child(ts)
            .child(Button::new("Tap").key("u-btn").on_press(|st: &mut State| st.clicks += 1).build(&ui_cx))
            .child(rune::el().h(200.0).child(sider));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State { collapsed: false, clicks: 0, store: WidgetStore::new() }, view, (800.0, 680.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Uncontrolled Cascader drill-down & clear
    click_key(&mut rt, "u-cas/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-cas/popup"));
    click_key(&mut rt, "u-cas/col-0-item-0");
    assert!(has_key(&rt, "u-cas/col-1"), "parent click must reveal child column");
    click_key(&mut rt, "u-cas/col-1-item-0");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-cas/popup"), "leaf click must close Cascader");
    assert!(all_text(&rt).contains("Zhejiang / Hangzhou"));
    click_key(&mut rt, "u-cas/clear");
    assert!(!all_text(&rt).contains("Zhejiang / Hangzhou"));

    // Uncontrolled TreeSelect expand -> select -> clear
    click_key(&mut rt, "u-ts/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "u-ts/popup"));
    click_key(&mut rt, "u-ts/tree/exp-p1");
    rt.frame(0.35);
    click_key(&mut rt, "u-ts/tree/title-l1");
    rt.frame(0.4);
    assert!(!has_key(&rt, "u-ts/popup"));
    let ts_txt = all_text(&rt);
    assert!(ts_txt.contains("Leaf One"), "expected Leaf One, got: {ts_txt}");
    click_key(&mut rt, "u-ts/clear");
    assert!(!all_text(&rt).contains("Leaf One"));

    // Standalone zero sticky focus on Button and Sider collapse trigger
    click_key(&mut rt, "u-btn");
    assert_eq!(rt.state.clicks, 1);
    assert!(!rt.has_focus(), "Button click must not leave sticky focus");
    click_key(&mut rt, "u-sider/trigger");
    assert!(rt.state.collapsed);
    assert!(!rt.has_focus(), "Sider collapse click must not leave sticky focus");
}
