//! Comprehensive headless parity & interaction suite for `AutoComplete` (Ant Design v6.7.3).

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el, row};

fn has_live_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("expected live element `{key}`"))
}

fn all_text<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .filter_map(|e| e.text)
        .collect::<Vec<_>>()
        .join(" | ")
}

fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn hold_click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("expected clickable key `{key}`"));
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.frame(0.08);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn type_str<S: 'static>(rt: &mut Runtime<S>, s: &str) {
    for ch in s.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
}

#[test]
fn ac_no_scrim_single_click_clear_sibling_switch_and_outside_dismiss() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let empty = TextEdit::default();
        let opts = vec!["ant-design".to_owned(), "antd-rune".to_owned()];
        let body = col()
            .w(560.0)
            .h(400.0)
            .padding(24.0)
            .gap(120.0)
            .child(
                row()
                    .gap(24.0)
                    .child(
                        AutoComplete::new("ac-1", &empty, opts.clone())
                            .width(200.0)
                            .allow_clear(true)
                            .build(&ui_cx),
                    )
                    .child(
                        AutoComplete::new("ac-2", &empty, opts)
                            .width(200.0)
                            .allow_clear(true)
                            .build(&ui_cx),
                    ),
            )
            .child(el().key("blank-area").w(200.0).h(40.0).hit());
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (640.0, 480.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Clicking ac-1 opens popup; no full-screen scrim steals Clear click.
    click_key(&mut rt, "ac-1");
    rt.frame(0.25);
    assert!(has_live_key(&rt, "ac-1/popup"));
    assert!(!has_live_key(&rt, "ac-1/scrim"), "AutoComplete must not mount a blocking scrim");

    type_str(&mut rt, "ant");
    assert!(all_text(&rt).contains("ant-design"));
    assert!(has_live_key(&rt, "ac-1/clear"));

    // Clicking Clear while popup is open succeeds in 1 click!
    click_key(&mut rt, "ac-1/clear");
    assert!(!all_text(&rt).contains("ant-design") || has_live_key(&rt, "ac-1"));
    assert!(!has_live_key(&rt, "ac-1/clear"), "single click on Clear clears text immediately");

    // Re-type so ac-1 popup is open, then click sibling ac-2 directly -> 1 click closes ac-1 and opens ac-2!
    type_str(&mut rt, "ant");
    assert!(has_live_key(&rt, "ac-1/popup"));
    click_key(&mut rt, "ac-2");
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "ac-1/popup"), "ac-1 popup closes when clicking sibling");
    assert!(has_live_key(&rt, "ac-2/popup"), "ac-2 opens in 1 click without scrim blocking");

    // Clicking blank area outside both trigger & popup dismisses ac-2 popup.
    click_key(&mut rt, "blank-area");
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "ac-2/popup"));

    // Tabbing out of ac-1 closes its popup cleanly.
    click_key(&mut rt, "ac-1");
    rt.frame(0.25);
    assert!(has_live_key(&rt, "ac-1/popup"));
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "ac-1/popup"));
}

#[test]
fn ac_dynamic_options_controlled_and_uncontrolled() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
        ctrl_edit: TextEdit,
        changes: usize,
        searches: Vec<String>,
        open_events: Vec<bool>,
    }

    fn mock_opts(q: &str) -> Vec<AutoCompleteOption> {
        if q.is_empty() {
            Vec::new()
        } else {
            vec![
                AutoCompleteOption::new(q),
                AutoCompleteOption::new(format!("{q}{q}")),
                AutoCompleteOption::new(format!("{q}{q}{q}")),
            ]
        }
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let seed = TextEdit::default();
        let body = col()
            .w(400.0)
            .padding(24.0)
            .gap(16.0)
            .child(
                AutoComplete::new("dyn-unc", &seed, Vec::new())
                    .width(200.0)
                    .options_fn(mock_opts)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("dyn-ctrl", &s.ctrl_edit, Vec::new())
                    .width(200.0)
                    .allow_clear(true)
                    .options_fn(mock_opts)
                    .on_edit(|st: &mut S| &mut st.ctrl_edit)
                    .on_change(|st: &mut S, _| st.changes += 1)
                    .on_search(|st: &mut S, v, _| st.searches.push(v.to_owned()))
                    .on_open_change(|st: &mut S, open, _| st.open_events.push(open))
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (640.0, 480.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Dynamic empty query -> focus does NOT open an empty popup.
    click_key(&mut rt, "dyn-unc");
    rt.frame(0.2);
    assert!(!has_live_key(&rt, "dyn-unc/popup"));

    // Typing generates repeat 1..3 options; clicking opt-1 selects "aa".
    type_str(&mut rt, "a");
    rt.frame(0.2);
    assert!(has_live_key(&rt, "dyn-unc/popup"));
    assert!(has_live_key(&rt, "dyn-unc/opt-2"));
    click_key(&mut rt, "dyn-unc/opt-1");
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "dyn-unc/popup"));
    assert_eq!(find_el(&rt, "dyn-unc").text.as_deref(), Some("aa"));

    // Controlled mode verifies non-overwritten on_change, on_search, on_open_change, and fallback Clear.
    click_key(&mut rt, "dyn-ctrl");
    type_str(&mut rt, "x");
    rt.frame(0.2);
    assert!(has_live_key(&rt, "dyn-ctrl/popup"));
    assert_eq!(rt.state.ctrl_edit.text, "x");
    assert_eq!(rt.state.changes, 1, "on_change must not be overwritten");
    assert_eq!(rt.state.searches.last().map(String::as_str), Some("x"));
    assert!(rt.state.open_events.contains(&true));

    click_key(&mut rt, "dyn-ctrl/clear");
    assert_eq!(rt.state.ctrl_edit.text, "", "Clear without custom on_clear still clears edit_lens");
    assert_eq!(rt.state.searches.last().map(String::as_str), Some(""));
    assert!(!has_live_key(&rt, "dyn-ctrl/popup"));
}

#[test]
fn ac_uncontrolled_full_keyboard_editing_and_navigation() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let seed = TextEdit::default();
        let body = col()
            .w(400.0)
            .padding(24.0)
            .gap(16.0)
            .child(
                AutoComplete::new("kbd-edit", &seed, vec!["Burns".into(), "Wall".into()])
                    .width(200.0)
                    .options_rich(vec![
                        AutoCompleteOption::new("DisabledItem").disabled(true),
                        AutoCompleteOption::new("FirstEnabled"),
                        AutoCompleteOption::new("SecondEnabled"),
                        AutoCompleteOption::new("ThirdEnabled"),
                    ])
                    .filter_option(false)
                    .backfill(true)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("kbd-first", &seed, vec!["Alpha".into(), "Beta".into()])
                    .width(200.0)
                    .default_active_first_option(true)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (640.0, 480.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Cursor editing in uncontrolled AutoComplete: Left, middle insert, Delete, Home, End, Backspace, Ctrl+A.
    click_key(&mut rt, "kbd-edit");
    type_str(&mut rt, "abcd");
    rt.key(KeyEvent::from(Key::Left));
    rt.key(KeyEvent::from(Key::Left));
    rt.frame(0.016);
    type_str(&mut rt, "X");
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("abXcd"));

    rt.key(KeyEvent::from(Key::Delete));
    rt.frame(0.016);
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("abXd"));

    rt.key(KeyEvent::from(Key::Home));
    rt.frame(0.016);
    type_str(&mut rt, "1");
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("1abXd"));

    rt.key(KeyEvent::from(Key::End));
    rt.key(KeyEvent::from(Key::Backspace));
    rt.frame(0.016);
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("1abX"));

    rt.key(KeyEvent { key: Key::Text("a".into()), mods: Mods { ctrl: true, ..Mods::default() } });
    rt.frame(0.016);
    type_str(&mut rt, "z");
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("z"));

    // Escape closes popup; Down opens and skips DisabledItem -> picks & backfills FirstEnabled.
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "kbd-edit/popup"));

    rt.key(KeyEvent::from(Key::Down));
    rt.frame(0.2);
    assert!(has_live_key(&rt, "kbd-edit/popup"));
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("FirstEnabled"));

    // Hover over opt-2 (SecondEnabled) syncs active_idx so next Down steps to opt-3 (ThirdEnabled).
    let (hx, hy) = rt.find("kbd-edit/opt-2").unwrap();
    rt.pointer_move(hx, hy);
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Down));
    rt.frame(0.016);
    assert_eq!(find_el(&rt, "kbd-edit").text.as_deref(), Some("ThirdEnabled"));
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "kbd-edit/popup"));

    // default_active_first_option(true): open popup and immediately Enter picks Alpha.
    click_key(&mut rt, "kbd-first");
    rt.frame(0.2);
    assert!(has_live_key(&rt, "kbd-first/popup"));
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.25);
    assert_eq!(find_el(&rt, "kbd-first").text.as_deref(), Some("Alpha"));
}

#[test]
fn ac_custom_textarea_search_match_width_styles_and_focus_chrome() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let seed = TextEdit::default();
        let filled_seed = TextEdit::new("abc");
        let body = col()
            .w(680.0)
            .padding(24.0)
            .gap(16.0)
            .child(
                AutoComplete::new("ta", &seed, vec!["one".into(), "two".into()])
                    .width(200.0)
                    .textarea(50.0)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("certain", &seed, Vec::new())
                    .width(250.0)
                    .size(ComponentSize::Large)
                    .search_input_default()
                    .popup_match_select_width(PopupMatchWidth::Fixed(500.0))
                    .groups_rich(vec![
                        AutoCompleteGroup::new("Libraries", vec![AutoCompleteOption::new("AntDesign").right_text("10000")])
                            .extra_link("more"),
                    ])
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("uncertain", &seed, vec!["a0".into(), "a1".into()])
                    .width(300.0)
                    .size(ComponentSize::Large)
                    .search_input_enter_button(None)
                    .popup_match_select_width(PopupMatchWidth::Fixed(252.0))
                    .styles(
                        AutoCompleteStyles::default()
                            .popup_border(1.0, hex(0x1890FF))
                            .popup_list_bg(rgba(240, 240, 240, 0.85)),
                    )
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("v-filled", &seed, Vec::new())
                    .width(200.0)
                    .variant(Variant::Filled)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("clr-sq", &filled_seed, Vec::new())
                    .width(200.0)
                    .allow_clear(true)
                    .clear_icon(&icons::CLOSE_SQUARE_FILLED)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (760.0, 620.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. TextArea Enter when no item active inserts newline instead of swallowing Enter.
    click_key(&mut rt, "ta");
    type_str(&mut rt, "hi");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    type_str(&mut rt, "yo");
    assert_eq!(find_el(&rt, "ta").text.as_deref(), Some("hi\nyo"));

    // 2. Fixed popupMatchSelectWidth (500px > 250px trigger; 252px < 300px trigger).
    click_key(&mut rt, "certain");
    rt.frame(0.25);
    assert!((find_el(&rt, "certain/popup").rect[2] - 500.0).abs() <= 1.0);
    assert!(all_text(&rt).contains("more") && all_text(&rt).contains("10000"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.25);

    // 3. Single click on uncertain search button opens 252px styled popup.
    click_key(&mut rt, "uncertain/search-btn");
    rt.frame(0.25);
    assert!(has_live_key(&rt, "uncertain/popup"));
    assert!((find_el(&rt, "uncertain/popup").rect[2] - 252.0).abs() <= 1.0);
    assert_eq!(find_el(&rt, "uncertain/popup").border_color, Some(hex(0x1890FF)));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.25);

    // 4. Empty Filled variant gets active focus border + white bg even when popup closed, and zero sticky mouse focus ring!
    let filled_idle_fill = find_el(&rt, "v-filled/box").fill;
    click_key(&mut rt, "v-filled");
    rt.frame(0.1);
    let filled_foc = find_el(&rt, "v-filled/box");
    assert_ne!(filled_foc.fill, filled_idle_fill, "Filled AutoComplete switches to active container bg on focus");
    assert!(filled_foc.border_color.is_some_and(|c| c != Color::TRANSPARENT));
    assert!(!find_el(&rt, "v-filled").focus_visible, "mouse click must not show keyboard focus_visible ring");

    // 5. Custom clear icon clears prefilled text in 1 click.
    assert!(has_live_key(&rt, "clr-sq/clear"));
    click_key(&mut rt, "clr-sq/clear");
    assert!(!has_live_key(&rt, "clr-sq/clear"));
}

#[test]
fn ac_real_human_hold_click_fills_certain_nocase_and_no_blue_exact_highlight() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn repeat_1_3(q: &str) -> Vec<AutoCompleteOption> {
        if q.is_empty() {
            return Vec::new();
        }
        vec![
            AutoCompleteOption::new(q),
            AutoCompleteOption::new(format!("{q}{q}")),
            AutoCompleteOption::new(format!("{q}{q}{q}")),
        ]
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let seed = TextEdit::default();
        let body = col()
            .w(680.0)
            .padding(24.0)
            .gap(16.0)
            .child(
                AutoComplete::new("basic", &seed, Vec::new())
                    .width(200.0)
                    .options_fn(repeat_1_3)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new(
                    "nocase",
                    &seed,
                    vec![
                        "Burns Bay Road".into(),
                        "Downing Street".into(),
                        "Wall Street".into(),
                    ],
                )
                .width(200.0)
                .case_sensitive(false)
                .build(&ui_cx),
            )
            .child(
                AutoComplete::new("certain", &seed, Vec::new())
                    .width(250.0)
                    .size(ComponentSize::Large)
                    .search_input_default()
                    .popup_match_select_width(PopupMatchWidth::Fixed(500.0))
                    .groups_rich(vec![
                        AutoCompleteGroup::new(
                            "Libraries",
                            vec![
                                AutoCompleteOption::new("AntDesign")
                                    .right_icon(&icons::USER)
                                    .right_text("10000"),
                                AutoCompleteOption::new("AntDesign UI")
                                    .right_icon(&icons::USER)
                                    .right_text("10600"),
                            ],
                        )
                        .extra_link("more"),
                    ])
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let theme = ConfigProvider::new().resolve();
    let mut rt = Runtime::new(S::default(), view, (760.0, 620.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Real human ~100ms click on certain-category option fills input cleanly.
    hold_click_key(&mut rt, "certain");
    rt.frame(0.25);
    assert!(has_live_key(&rt, "certain/popup"));
    hold_click_key(&mut rt, "certain/opt-0");
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "certain/popup"));
    assert_eq!(find_el(&rt, "certain").text.as_deref(), Some("AntDesign"));

    // 2. Real human ~100ms click on non-case-sensitive option fills input cleanly.
    hold_click_key(&mut rt, "nocase");
    type_str(&mut rt, "b");
    rt.frame(0.25);
    assert!(has_live_key(&rt, "nocase/popup"));
    hold_click_key(&mut rt, "nocase/opt-0");
    rt.frame(0.25);
    assert!(!has_live_key(&rt, "nocase/popup"));
    assert_eq!(find_el(&rt, "nocase").text.as_deref(), Some("Burns Bay Road"));

    // 3. Typing "222" renders NO blue selection highlight on row 0; hover shows gray and clears on exit.
    hold_click_key(&mut rt, "basic");
    type_str(&mut rt, "222");
    rt.frame(0.25);
    let opt0 = find_el(&rt, "basic/opt-0");
    assert_eq!(opt0.fill, Color::TRANSPARENT, "matching AutoComplete row must not turn blue");
    let (hx, hy) = rt.find("basic/opt-2").unwrap();
    rt.pointer_move(hx, hy);
    rt.frame(0.35);
    assert_eq!(find_el(&rt, "basic/opt-2").fill, theme.color_fill_tertiary);
    rt.pointer_move(600.0, 500.0);
    rt.frame(0.35);
    assert_eq!(find_el(&rt, "basic/opt-2").fill, Color::TRANSPARENT, "hover clears on leave");
}

#[test]
fn ac_uncertain_long_text_truncates_without_overlapping_results_and_textarea_scrolls_resizes() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn uncertain_opts(q: &str) -> Vec<AutoCompleteOption> {
        if q.is_empty() {
            return Vec::new();
        }
        vec![
            AutoCompleteOption::new(format!("{q}0"))
                .link_label(format!("Found {q} on "), format!("{q}0"))
                .right_text("118 results"),
        ]
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(antd_rune::HeadlessHost::new()));
        let seed = TextEdit::default();
        let body = col()
            .w(680.0)
            .padding(24.0)
            .gap(20.0)
            .child(
                AutoComplete::new("uncertain", &seed, Vec::new())
                    .width(300.0)
                    .size(ComponentSize::Large)
                    .search_input_enter_button(None)
                    .popup_match_select_width(PopupMatchWidth::Fixed(252.0))
                    .options_fn(uncertain_opts)
                    .build(&ui_cx),
            )
            .child(
                AutoComplete::new("ta", &seed, Vec::new())
                    .width(200.0)
                    .textarea(50.0)
                    .build(&ui_cx),
            )
            .child(Input::new("inp", &seed).build(&ui_cx))
            .child(TextArea::new("ta-comp", &seed).height(56.0).resizable(true).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (760.0, 620.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // 1. Long uncertain-category query truncates inside 252px popup without colliding with "118 results".
    hold_click_key(&mut rt, "uncertain");
    type_str(&mut rt, "123123123123123");
    rt.frame(0.25);
    let pop = find_el(&rt, "uncertain/popup");
    let opt = find_el(&rt, "uncertain/opt-0");
    assert!(pop.rect[2] <= 252.5);
    assert!(opt.rect[2] <= pop.rect[2]);
    let results_el = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some("118 results"))
        .expect("expected 118 results");
    let label_el = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.starts_with("Found ")))
        .expect("expected Found ... label");
    assert!(
        label_el.rect[0] + label_el.rect[2] <= results_el.rect[0] + 0.5,
        "truncated link label must not overlap right-aligned results count"
    );
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.2);

    // 2. AutoComplete::textarea(50.0) clips/scrolls multiline input at 50px and resizes on drag.
    hold_click_key(&mut rt, "ta");
    type_str(&mut rt, "l1");
    for line in ["l2", "l3", "l4", "l5"] {
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        type_str(&mut rt, line);
    }
    assert_eq!(find_el(&rt, "ta").text.as_deref(), Some("l1\nl2\nl3\nl4\nl5"));
    assert!((find_el(&rt, "ta/box").rect[3] - 50.0).abs() <= 1.0);
    let (gx, gy) = rt.find("ta/resize-grip").expect("expected ta resize grip");
    rt.pointer_down(gx, gy);
    rt.frame(0.016);
    rt.pointer_move(gx, gy + 40.0);
    rt.frame(0.016);
    rt.pointer_up(gx, gy + 40.0);
    rt.frame(0.05);
    assert!((find_el(&rt, "ta/box").rect[3] - 90.0).abs() <= 2.0);

    // 3. Shared uncontrolled Input & TextArea cursor editing works cleanly.
    hold_click_key(&mut rt, "inp");
    type_str(&mut rt, "abcd");
    rt.key(KeyEvent::from(Key::Left));
    rt.frame(0.016);
    type_str(&mut rt, "X");
    assert_eq!(find_el(&rt, "inp").text.as_deref(), Some("abcXd"));

    hold_click_key(&mut rt, "ta-comp");
    type_str(&mut rt, "a");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    type_str(&mut rt, "b");
    assert_eq!(find_el(&rt, "ta-comp").text.as_deref(), Some("a\nb"));
}
