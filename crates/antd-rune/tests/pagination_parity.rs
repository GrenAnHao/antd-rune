//! Headless `Runtime` parity tests verifying Ant Design v6.7.3 `Pagination`:
//! `@rc-component/pagination` 7-slot windowing, `<= 992px` responsive hiding,
//! real `Select` sizeChanger dropdown + `totalBoundaryShowSizeChanger`, real editable
//! `quickJumper` / `simple` inputs (`Enter`, `Blur`, `Escape`, `Up`/`Down`, `readOnly`),
//! `JumpPrev`/`JumpNext` hover cross-fade, and disabled active fill.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el};

fn elem_of<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

#[test]
fn pagination_window_matches_rc_pagination_and_responsive_lg() {
    assert_eq!(
        compute_page_tokens(1, 50),
        vec![
            PageToken::Page(1),
            PageToken::Page(2),
            PageToken::Page(3),
            PageToken::Page(4),
            PageToken::Page(5),
            PageToken::JumpNext,
            PageToken::Page(50),
        ]
    );
    assert_eq!(
        compute_page_tokens(4, 50),
        vec![
            PageToken::Page(1),
            PageToken::Page(2),
            PageToken::Page(3),
            PageToken::Page(4),
            PageToken::Page(5),
            PageToken::JumpNext,
            PageToken::Page(50),
        ]
    );
    assert_eq!(
        compute_page_tokens(5, 50),
        vec![
            PageToken::Page(1),
            PageToken::JumpPrev,
            PageToken::Page(4),
            PageToken::Page(5),
            PageToken::Page(6),
            PageToken::JumpNext,
            PageToken::Page(50),
        ]
    );
    assert_eq!(
        compute_page_tokens(6, 50),
        vec![
            PageToken::Page(1),
            PageToken::JumpPrev,
            PageToken::Page(5),
            PageToken::Page(6),
            PageToken::Page(7),
            PageToken::JumpNext,
            PageToken::Page(50),
        ]
    );
    assert_eq!(
        compute_page_tokens(47, 50),
        vec![
            PageToken::Page(1),
            PageToken::JumpPrev,
            PageToken::Page(46),
            PageToken::Page(47),
            PageToken::Page(48),
            PageToken::Page(49),
            PageToken::Page(50),
        ]
    );

    #[derive(Default)]
    struct State {
        store: WidgetStore,
        page: usize,
        less_page: usize,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let body = col()
            .w_full()
            .padding(24.0)
            .gap(12.0)
            .child(
                Pagination::new("pg", s.page, 500)
                    .on_change(|st: &mut State, p, _| st.page = p)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-zero", 1, 0)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-less", s.less_page, 200)
                    .show_less_items(true)
                    .on_change(|st: &mut State, p, _| st.less_page = p)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), page: 6, less_page: 6 },
        view,
        (1280.0, 480.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    // total == 0 renders disabled page 1 with disabled prev and next
    let z1 = elem_of(&rt, "pg-zero/page-1");
    let z_prev = elem_of(&rt, "pg-zero/prev");
    let z_next = elem_of(&rt, "pg-zero/next");
    assert!(!z1.focusable && !z_prev.focusable && !z_next.focusable);

    // At 1280px (>= 992px), 1 ••• 5 [6] 7 ••• 50 are all visible
    assert!(has_key(&rt, "pg/page-5"));
    assert!(has_key(&rt, "pg/page-6"));
    assert!(has_key(&rt, "pg/page-7"));

    // Below 992px (`screenLG`), after-jump-prev (5) and before-jump-next (7) hide automatically
    rt.set_viewport((720.0, 480.0), 1.0);
    rt.frame(0.016);
    assert!(!has_key(&rt, "pg/page-5"), "page-5 (after-jump-prev) should hide <= 992px");
    assert!(has_key(&rt, "pg/page-6"), "active page-6 must remain visible <= 992px");
    assert!(!has_key(&rt, "pg/page-7"), "page-7 (before-jump-next) should hide <= 992px");

    // Back to 1280px: show_less_items jumps +-3 pages (6 -> 9 -> 6)
    rt.set_viewport((1280.0, 480.0), 1.0);
    rt.frame(0.016);
    rt.click("pg-less/jump-next");
    rt.frame(0.016);
    assert_eq!(rt.state.less_page, 9, "show_less_items jump-next must jump +3");
    rt.click("pg-less/jump-prev");
    rt.frame(0.016);
    assert_eq!(rt.state.less_page, 6, "show_less_items jump-prev must jump -3");
    assert!(rt.duplicate_keys().is_empty());
}

#[test]
fn pagination_size_changer_dropdown_opens_selects_and_closes_on_escape() {
    struct State {
        store: WidgetStore,
        page: usize,
        size: usize,
        last_size_cb: usize,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let body = col()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(Pagination::new("pg-auto-hi", 1, 60).build(&ui_cx))
            .child(Pagination::new("pg-auto-eq", 1, 50).build(&ui_cx))
            .child(
                Pagination::new("pg-auto-custom", 1, 30)
                    .total_boundary_show_size_changer(20)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg", s.page, 500)
                    .page_size(s.size)
                    .show_size_changer(true)
                    .show_total_fn(|t, (a, b)| format!("{a}-{b} of {t} items"))
                    .on_change(|st: &mut State, p, _| st.page = p)
                    .on_page_size_change(|st: &mut State, p, ps, _| {
                        st.page = p;
                        st.size = ps;
                        st.last_size_cb = ps;
                    })
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), page: 3, size: 10, last_size_cb: 0 },
        view,
        (1080.0, 640.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    // totalBoundaryShowSizeChanger defaults to 50 (`total > 50` shows sizeChanger automatically)
    assert!(has_key(&rt, "pg-auto-hi/size-changer"), "total=60 > 50 must auto-show sizeChanger");
    assert!(!has_key(&rt, "pg-auto-eq/size-changer"), "total=50 must NOT auto-show sizeChanger");
    assert!(has_key(&rt, "pg-auto-custom/size-changer"), "total=30 > 20 must show sizeChanger");

    // Open Select dropdown below trigger without drift or sticky focus
    rt.click("pg/size-changer");
    rt.frame(0.016);
    assert!(has_key(&rt, "pg/size-changer/popup"), "clicking sizeChanger must open Select popup");
    assert!(!rt.has_focus());

    let trig = elem_of(&rt, "pg/size-changer").rect;
    let pop = elem_of(&rt, "pg/size-changer/popup").rect;
    assert!((pop[0] - trig[0]).abs() <= 2.0, "popup drifted X: trig={trig:?} pop={pop:?}");
    assert!(pop[1] >= trig[1] + trig[3] - 1.0, "popup must anchor below trigger");

    // Pick 20 条/页 -> updates page_size to 20, keeps page=3 (since 3 <= 25), updates show_total_fn
    rt.click("pg/size-changer/opt-1");
    rt.frame(0.4);
    assert_eq!(rt.state.size, 20);
    assert_eq!(rt.state.last_size_cb, 20);
    assert_eq!(rt.state.page, 3, "page 3 <= 25 total pages must stay at 3");
    assert!(!has_key(&rt, "pg/size-changer/popup"), "selecting option must close popup");
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    assert!(
        texts.iter().any(|t| t == "41-60 of 500 items"),
        "expected updated show_total range `41-60 of 500 items`, got {texts:?}"
    );

    // Reopen popup and press Escape -> closes cleanly
    rt.click("pg/size-changer");
    rt.frame(0.016);
    assert!(has_key(&rt, "pg/size-changer/popup"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.4);
    assert!(!has_key(&rt, "pg/size-changer/popup"), "Escape must dismiss sizeChanger popup");

    // Clamping rule: when current=40 (with size=10) and changing to 100 条/页 (5 pages), clamp to 5
    rt.state.page = 40;
    rt.state.size = 10;
    rt.frame(0.016);
    rt.click("pg/size-changer");
    rt.frame(0.016);
    rt.click("pg/size-changer/opt-3"); // 100 条/页
    rt.frame(0.4);
    assert_eq!(rt.state.size, 100);
    assert_eq!(rt.state.page, 5, "current=40 must clamp to new total pages=5");
    assert!(rt.duplicate_keys().is_empty());
}

#[test]
fn pagination_quick_jumper_and_simple_real_text_inputs_and_readonly() {
    struct State {
        store: WidgetStore,
        page: usize,
        simple_page: usize,
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = AntTheme::light().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let body = col()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                Pagination::new("pg-jump", s.page, 500)
                    .show_quick_jumper(true)
                    .on_change(|st: &mut State, p, _| st.page = p)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-jump-1p", 1, 10)
                    .page_size(10)
                    .show_quick_jumper(true)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-simple", s.simple_page, 50)
                    .simple(true)
                    .on_change(|st: &mut State, p, _| st.simple_page = p)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-simple-ro", 2, 50)
                    .simple_read_only(true)
                    .build(&ui_cx),
            )
            .child(
                Pagination::new("pg-dis", 2, 50)
                    .disabled(true)
                    .build(&ui_cx),
            )
            .child(el().key("blur-target").w(80.0).h(24.0));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { store: WidgetStore::new(), page: 2, simple_page: 2 },
        view,
        (1080.0, 640.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    // Quick jumper hidden on single page (`total <= pageSize`)
    assert!(!has_key(&rt, "pg-jump-1p/jumper-input"), "quickJumper must hide when total <= pageSize");

    // Disabled active page uses controlItemBgActiveDisabled (`theme.color_fill`)
    let th_light = AntTheme::light();
    let dis_active = elem_of(&rt, "pg-dis/page-2");
    assert_eq!(dis_active.fill, th_light.color_fill);

    // Simple readOnly renders no simple-input field
    assert!(!has_key(&rt, "pg-simple-ro/simple-input"));

    // Hovering jump-next preserves fixed node count and cross-fades ellipsis -> double-arrow
    let before_cnt = rt.elements().len();
    let jn = elem_of(&rt, "pg-jump/jump-next").rect;
    rt.pointer_move(jn[0] + jn[2] * 0.5, jn[1] + jn[3] * 0.5);
    rt.frame(0.25);
    assert_eq!(rt.elements().len(), before_cnt, "hovering jump-next must keep fixed topology");
    assert!(
        elem_of(&rt, "pg-jump/jump-next/ellipsis").opacity < 0.05,
        "hovering jump-next must fade out ellipsis"
    );
    assert!(
        elem_of(&rt, "pg-jump/jump-next/arrows").opacity > 0.95,
        "hovering jump-next must fade in double-arrow"
    );

    // Quick jumper starts empty (""), ignores non-digits, does NOT jump mid-typing, jumps on Enter & clears
    assert_eq!(elem_of(&rt, "pg-jump/jumper-input").text.as_deref(), Some(""));
    rt.click("pg-jump/jumper-input");
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("abc".into())));
    rt.frame(0.016);
    assert_eq!(elem_of(&rt, "pg-jump/jumper-input").text.as_deref(), Some(""));
    rt.key(KeyEvent::from(Key::Text("1".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.page, 2, "must not jump before Enter/Blur");
    rt.key(KeyEvent::from(Key::Text("2".into())));
    rt.frame(0.016);
    assert_eq!(elem_of(&rt, "pg-jump/jumper-input").text.as_deref(), Some("12"));
    assert_eq!(rt.state.page, 2, "still on page 2 while typing `12`");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert_eq!(rt.state.page, 12, "Enter must jump to page 12");
    assert_eq!(elem_of(&rt, "pg-jump/jumper-input").text.as_deref(), Some(""), "Enter must clear quickJumper input");

    // Typing clamped out-of-range page and clicking outside (blur) jumps & clears
    rt.key(KeyEvent::from(Key::Text("999".into())));
    rt.frame(0.016);
    rt.click("blur-target");
    rt.frame(0.016);
    assert_eq!(rt.state.page, 50, "blur must clamp and jump to 50");
    assert_eq!(elem_of(&rt, "pg-jump/jumper-input").text.as_deref(), Some(""), "blur must clear quickJumper input");

    // Simple editable input: starts at "2", supports Backspace + digit + Enter, plus Up/Down
    assert_eq!(elem_of(&rt, "pg-simple/simple-input").text.as_deref(), Some("2"));
    rt.click("pg-simple/simple-input");
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Backspace));
    rt.key(KeyEvent::from(Key::Text("4".into())));
    rt.frame(0.016);
    assert_eq!(elem_of(&rt, "pg-simple/simple-input").text.as_deref(), Some("4"));
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert_eq!(rt.state.simple_page, 4);

    // ArrowUp goes prev (4 -> 3), ArrowDown goes next (3 -> 4), matching rc-pagination
    rt.key(KeyEvent::from(Key::Up));
    rt.frame(0.016);
    assert_eq!(rt.state.simple_page, 3);
    assert_eq!(elem_of(&rt, "pg-simple/simple-input").text.as_deref(), Some("3"));
    rt.key(KeyEvent::from(Key::Down));
    rt.frame(0.016);
    assert_eq!(rt.state.simple_page, 4);
    assert_eq!(elem_of(&rt, "pg-simple/simple-input").text.as_deref(), Some("4"));
    assert!(rt.duplicate_keys().is_empty());
}
