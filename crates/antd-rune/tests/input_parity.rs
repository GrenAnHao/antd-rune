//! Headless integration tests for the Ant Design v6 `Input` component family:
//! 4-variant focus chrome, controlled/uncontrolled Clear, `CountConfig`, `TextArea` resize/autoSize,
//! `SearchInput` enter/button/loading/clear, `PasswordInput` iconRender/controlled/suffix,
//! `OtpInput` per-cell navigation/backspace/multi-char/formatter/mask/separator/callbacks,
//! programmatic `focus_edit`, and zero sticky focus.

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, TextEdit, col, row, text};

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element `{key}`"))
        .rect
}

fn fill_of<S: 'static>(rt: &Runtime<S>, key: &str) -> Color {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected element `{key}`"))
        .fill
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

fn type_str<S: 'static>(rt: &mut Runtime<S>, s: &str) {
    for ch in s.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
}

#[test]
fn input_variants_focus_chrome_and_controlled_clear_without_on_clear() {
    struct State {
        ctrl_out: TextEdit,
        filled: TextEdit,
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
        let empty = TextEdit::default();
        let body = col()
            .w(360.0)
            .padding(20.0)
            .gap(12.0)
            .child(
                Input::new("iv-out", &s.ctrl_out)
                    .allow_clear(true)
                    .clear_icon(&icons::CLOSE_SQUARE_FILLED)
                    .on_edit(|st: &mut State| &mut st.ctrl_out)
                    .build(&ui_cx),
            )
            .child(
                Input::new("iv-fill", &s.filled)
                    .variant(Variant::Filled)
                    .on_edit(|st: &mut State| &mut st.filled)
                    .build(&ui_cx),
            )
            .child(Input::new("iv-under", &empty).variant(Variant::Underlined).allow_clear(true).build(&ui_cx))
            .child(
                Input::new("iv-err", &empty)
                    .status(ValidateStatus::Error)
                    .prefix_icon(&icons::CLOCK_CIRCLE)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            ctrl_out: TextEdit::new("hello"),
            filled: TextEdit::new("abc"),
            store: WidgetStore::new(),
        },
        view,
        (600.0, 500.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Filled input starts with fill_tertiary and turns white (color_bg_container) ONLY when focused
    let fill_rest_bg = fill_of(&rt, "iv-fill/box");
    click_key(&mut rt, "iv-fill");
    rt.frame(0.016);
    let fill_focus_bg = fill_of(&rt, "iv-fill/box");
    assert_ne!(fill_rest_bg, fill_focus_bg, "Filled input must flip bg on focus");
    let theme = ConfigProvider::new().resolve();
    assert_eq!(fill_focus_bg, theme.color_bg_container);

    // Blur iv-fill by clicking iv-out/clear -> controlled Clear clears without explicit on_clear!
    click_key(&mut rt, "iv-out/clear");
    for _ in 0..40 {
        rt.frame(0.016);
    }
    assert!(rt.state.ctrl_out.text.is_empty(), "Controlled Input clear must work even without on_clear");
    let fill_after_blur = fill_of(&rt, "iv-fill/box");
    assert_eq!(fill_after_blur, fill_rest_bg, "Filled input must revert bg after blur");

    // Uncontrolled Underlined typing + Clear
    click_key(&mut rt, "iv-under");
    type_str(&mut rt, "line");
    assert!(all_text(&rt).contains("line"));
    click_key(&mut rt, "iv-under/clear");
    assert!(!all_text(&rt).contains("line"));
}

#[test]
fn input_advance_count_soft_max_grapheme_and_exceed_formatter() {
    struct State {
        ctrl_cap: TextEdit,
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
        let exceed = TextEdit::new("Hello, antd!");
        let emoji = TextEdit::new("🔥🔥🔥");
        let body = col()
            .w(360.0)
            .padding(20.0)
            .gap(12.0)
            .child(Input::new("cnt-soft", &exceed).count(CountConfig::new().show(true).max(10)).build(&ui_cx))
            .child(Input::new("cnt-emoji", &emoji).count(CountConfig::new().show(true).strategy(count_graphemes)).build(&ui_cx))
            .child(
                Input::new("cnt-cap-ctrl", &s.ctrl_cap)
                    .count(
                        CountConfig::new()
                            .show(true)
                            .max(6)
                            .strategy(count_graphemes)
                            .exceed_formatter(truncate_graphemes),
                    )
                    .on_edit(|st: &mut State| &mut st.ctrl_cap)
                    .build(&ui_cx),
            )
            .child(
                Input::new("cnt-cap-unc", &emoji)
                    .count(
                        CountConfig::new()
                            .show(true)
                            .max(4)
                            .strategy(count_graphemes)
                            .exceed_formatter(truncate_graphemes),
                    )
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { ctrl_cap: TextEdit::new("🔥 antd"), store: WidgetStore::new() },
        view,
        (600.0, 500.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let t = all_text(&rt);
    assert!(t.contains("12 / 10"), "soft max exceed should show 12 / 10: {t}");
    assert!(t.contains("3"), "emoji grapheme count should show 3: {t}");
    assert!(t.contains("6 / 6"), "🔥 antd should measure 6 graphemes: {t}");

    // Controlled exceed_formatter prevents exceeding 6 graphemes
    click_key(&mut rt, "cnt-cap-ctrl");
    type_str(&mut rt, "XYZ");
    assert_eq!(count_graphemes(&rt.state.ctrl_cap.text), 6);
    assert_eq!(rt.state.ctrl_cap.text, "🔥 antd");

    // Uncontrolled exceed_formatter prevents exceeding 4 graphemes
    click_key(&mut rt, "cnt-cap-unc");
    type_str(&mut rt, "AB");
    assert!(all_text(&rt).contains("🔥🔥🔥A"));
    assert!(!all_text(&rt).contains("🔥🔥🔥AB"));
}

#[test]
fn textarea_rows_resize_escape_cancel_autosize_and_clear() {
    struct State {
        notes: TextEdit,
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
        let empty = TextEdit::default();
        let body = col()
            .w(360.0)
            .padding(20.0)
            .gap(16.0)
            .child(TextArea::new("ta-rows", &empty).rows(3).show_count(true).allow_clear(true).build(&ui_cx))
            .child(TextArea::new("ta-noresize", &empty).height(88.0).resizable(false).build(&ui_cx))
            .child(
                TextArea::new("ta-auto", &s.notes)
                    .auto_size(2, 5)
                    .on_edit(|st: &mut State| &mut st.notes)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State { notes: TextEdit::default(), store: WidgetStore::new() }, view, (600.0, 620.0), Env::new(true, 1.0));
    rt.frame(0.0);

    assert!(has_key(&rt, "ta-rows/resize-grip"), "rows() TextArea should allow resize by default");
    assert!(!has_key(&rt, "ta-noresize/resize-grip"), "resizable(false) must omit grip");

    // Drag resize + Escape rollback
    let h0 = rect_of(&rt, "ta-rows/box")[3];
    let (gx, gy) = rt.find("ta-rows/resize-grip").expect("grip");
    rt.pointer_down(gx, gy);
    rt.pointer_move(gx, gy + 50.0);
    rt.frame(0.016);
    let h_drag = rect_of(&rt, "ta-rows/box")[3];
    assert!(h_drag > h0 + 35.0, "expected height grow: h0={h0}, h_drag={h_drag}");
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    let h_esc = rect_of(&rt, "ta-rows/box")[3];
    assert!((h_esc - h0).abs() < 1.0, "Escape mid-drag must restore start height: h0={h0}, h_esc={h_esc}");

    // Clear TextArea
    click_key(&mut rt, "ta-rows");
    type_str(&mut rt, "abc");
    assert!(all_text(&rt).contains("abc"));
    click_key(&mut rt, "ta-rows/clear");
    assert!(!all_text(&rt).contains("abc"));

    // auto_size grows on newlines
    let auto_h0 = rect_of(&rt, "ta-auto/box")[3];
    click_key(&mut rt, "ta-auto");
    rt.key(KeyEvent::from(Key::Text("1".into())));
    rt.key(KeyEvent::from(Key::Enter));
    rt.key(KeyEvent::from(Key::Text("2".into())));
    rt.key(KeyEvent::from(Key::Enter));
    rt.key(KeyEvent::from(Key::Text("3".into())));
    rt.key(KeyEvent::from(Key::Enter));
    rt.key(KeyEvent::from(Key::Text("4".into())));
    rt.frame(0.016);
    let auto_h1 = rect_of(&rt, "ta-auto/box")[3];
    assert!(auto_h1 > auto_h0 + 18.0, "auto_size must grow with lines: {auto_h0} -> {auto_h1}");
}

#[test]
fn search_password_and_programmatic_focus_work_with_zero_sticky_focus() {
    struct State {
        query: TextEdit,
        search_hits: usize,
        pwd: TextEdit,
        pwd_vis: bool,
        focus_ed: TextEdit,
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
        let empty = TextEdit::default();
        let body = col()
            .w(420.0)
            .padding(20.0)
            .gap(12.0)
            .child(
                SearchInput::new("srch-act", &s.query)
                    .enter_button_icon(true)
                    .allow_clear(true)
                    .on_edit(|st: &mut State| &mut st.query)
                    .on_search(|st: &mut State, _| st.search_hits += 1)
                    .build(&ui_cx),
            )
            .child(
                SearchInput::new("srch-load", &empty)
                    .enter_button("Search")
                    .loading(true)
                    .on_search(|st: &mut State, _| st.search_hits += 1)
                    .build(&ui_cx),
            )
            .child(
                PasswordInput::new("pwd-ctrl", &s.pwd, s.pwd_vis)
                    .suffix(text("SEC").font(theme.font_sm()))
                    .allow_clear(true)
                    .on_edit(|st: &mut State| &mut st.pwd)
                    .on_toggle_visible(|st: &mut State| st.pwd_vis = !st.pwd_vis)
                    .build(&ui_cx),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(
                        Button::new("Start").key("btn-start")
                            .on_press_tx(|st: &mut State, tx| focus_edit(&mut st.focus_ed, "foc-in", FocusCursor::Start, tx))
                            .build(&ui_cx),
                    )
                    .child(
                        Button::new("End").key("btn-end")
                            .on_press_tx(|st: &mut State, tx| focus_edit(&mut st.focus_ed, "foc-in", FocusCursor::End, tx))
                            .build(&ui_cx),
                    )
                    .child(
                        Button::new("All").key("btn-all")
                            .on_press_tx(|st: &mut State, tx| focus_edit(&mut st.focus_ed, "foc-in", FocusCursor::All, tx))
                            .build(&ui_cx),
                    ),
            )
            .child(Input::new("foc-in", &s.focus_ed).on_edit(|st: &mut State| &mut st.focus_ed).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State {
            query: TextEdit::new("abc"),
            search_hits: 0,
            pwd: TextEdit::new("hunter2"),
            pwd_vis: false,
            focus_ed: TextEdit::new("World"),
            store: WidgetStore::new(),
        },
        view,
        (640.0, 620.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Search clear fires on_search
    click_key(&mut rt, "srch-act/clear");
    assert!(rt.state.query.text.is_empty());
    assert_eq!(rt.state.search_hits, 1);

    // Search Enter & button click work when not loading
    type_str(&mut rt, "hi");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert_eq!(rt.state.search_hits, 2);

    // Loading blocks both click & Enter
    click_key(&mut rt, "srch-load/btn");
    click_key(&mut rt, "srch-load");
    rt.key(KeyEvent::from(Key::Enter));
    rt.frame(0.016);
    assert_eq!(rt.state.search_hits, 2);

    // Password suffix + eye toggle + zero sticky focus
    assert!(all_text(&rt).contains("SEC"));
    click_key(&mut rt, "pwd-ctrl/eye");
    assert!(rt.state.pwd_vis);
    assert!(!rt.has_focus(), "Password eye toggle must leave zero sticky focus");

    // Programmatic focus Start, End, All
    click_key(&mut rt, "btn-start");
    type_str(&mut rt, "Hello ");
    assert_eq!(rt.state.focus_ed.text, "Hello World");

    click_key(&mut rt, "btn-end");
    type_str(&mut rt, "!");
    assert_eq!(rt.state.focus_ed.text, "Hello World!");

    click_key(&mut rt, "btn-all");
    type_str(&mut rt, "X");
    assert_eq!(rt.state.focus_ed.text, "X");
}

#[test]
fn otp_input_per_cell_focus_navigation_backspace_multichar_and_callbacks() {
    struct State {
        otp: TextEdit,
        input_events: usize,
        change_events: usize,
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
            .w(420.0)
            .padding(20.0)
            .gap(12.0)
            .child(
                OtpInput::new("otp-ctrl", &s.otp)
                    .length(4)
                    .formatter(|s| s.to_uppercase())
                    .separator("/")
                    .on_edit(|st: &mut State| &mut st.otp)
                    .on_input(|st: &mut State, _, _| st.input_events += 1)
                    .on_change(|st: &mut State, _| st.change_events += 1)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { otp: TextEdit::default(), input_events: 0, change_events: 0, store: WidgetStore::new() },
        view,
        (600.0, 400.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // Unfocused: clicking cell-3 while empty redirects focus to cell-0
    click_key(&mut rt, "otp-ctrl/cell-3");
    rt.key(KeyEvent::from(Key::Text("a".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.otp.text, "A");
    assert_eq!(rt.state.input_events, 1);
    assert_eq!(rt.state.change_events, 0, "on_change only fires when all 4 cells are filled");

    // Advances to cell-1, cell-2, cell-3 -> triggers on_change when full
    type_str(&mut rt, "b12");
    assert_eq!(rt.state.otp.text, "AB12");
    assert_eq!(rt.state.input_events, 4);
    assert_eq!(rt.state.change_events, 1);

    // Backspace clears cell-3, Left moves to cell-1, overwrite replaces cell-1
    rt.key(KeyEvent::from(Key::Backspace));
    rt.frame(0.016);
    assert_eq!(rt.state.otp.text, "AB1");
    rt.key(KeyEvent::from(Key::Left));
    rt.frame(0.016);
    rt.key(KeyEvent::from(Key::Text("z".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.otp.text, "AZ1");

    // Multi-char entry from cell-0 spreads across all 4 cells and fires on_change
    click_key(&mut rt, "otp-ctrl/cell-0");
    rt.key(KeyEvent::from(Key::Text("wxyz".into())));
    rt.frame(0.016);
    assert_eq!(rt.state.otp.text, "WXYZ");
    assert_eq!(rt.state.change_events, 2);
}
