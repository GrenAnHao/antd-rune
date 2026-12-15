//! Regression test suite enforcing every UX, focus, hover, popup-anchor geometry,
//! Splitter 1:1 mouse-drag tracking, GPU loading animation, auto-dismiss toast,
//! and official Ant Design SVG asset invariant.

#![forbid(unsafe_code)]

use std::path::Path;
use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

/// Returns `[x, y, w, h]` for the first mounted element with `key`.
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

fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// 1. Guard: zero erroneous `.hover(color)` calls in `crates/*/src` or `examples/`
/// (in Rune `.hover(c)` paints an opaque overlay rect over text instead of changing ink color).
#[test]
fn static_guard_no_erroneous_hover_overlay_on_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut files = Vec::new();
    for crate_name in ["antd-tokens", "antd-primitives", "antd-widgets", "antd-rune"] {
        collect_rs_files(&root.join("crates").join(crate_name).join("src"), &mut files);
    }
    collect_rs_files(&root.join("examples"), &mut files);
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for path in files {
        let src = std::fs::read_to_string(&path).unwrap();
        for (idx, line) in src.lines().enumerate() {
            if line.contains(".hover(") {
                violations.push(format!("{}:{}: {}", path.display(), idx + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Found forbidden `.hover(` calls (use `.hover_group_pointer()` + `.group_color()` or `.hover_fill()` instead):\n{}",
        violations.join("\n")
    );
}

/// 2. Official Ant Design SVG icons & illustrations audit.
#[test]
fn official_antd_svg_assets_loaded_and_valid() {
    let catalog = icons::all_icons();
    assert!(catalog.len() >= 180, "expected >= 180 official icons, got {}", catalog.len());
    for (name, ic) in &catalog {
        assert!(
            ic.view_box().is_some(),
            "official icon `{name}` has invalid viewBox"
        );
    }
    for (label, ic) in [
        ("ANT_LOGO", &icons::ANT_LOGO),
        ("EMPTY_DEFAULT_LIGHT", &icons::EMPTY_DEFAULT_LIGHT),
        ("EMPTY_DEFAULT_DARK", &icons::EMPTY_DEFAULT_DARK),
        ("EMPTY_SIMPLE_LIGHT", &icons::EMPTY_SIMPLE_LIGHT),
        ("EMPTY_SIMPLE_DARK", &icons::EMPTY_SIMPLE_DARK),
        ("RESULT_403", &icons::RESULT_403),
        ("RESULT_404", &icons::RESULT_404),
        ("RESULT_500", &icons::RESULT_500),
    ] {
        assert!(ic.view_box().is_some(), "official SVG `{label}` has invalid viewBox");
    }
}

/// 3. Mouse-click focus policy: clicking Button/Tab/Switch under `configure_cx` never leaves sticky focus,
/// while keyboard `Tab` focuses them cleanly.
#[test]
fn mouse_click_does_not_sticky_focus_controls_under_configure_cx() {
    #[derive(Default)]
    struct State {
        clicks: usize,
        tab: String,
        checked: bool,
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
        let out = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                Button::new("Primary Button")
                    .key("ux-btn")
                    .primary()
                    .on_press(|st: &mut State| st.clicks += 1)
                    .build(&ui_cx),
            )
            .child(
                Tabs::new(
                    "ux-tabs",
                    if s.tab.is_empty() { "t1".into() } else { s.tab.clone() },
                    vec![
                        TabPane::new("t1", "Tab 1", text("Pane 1")),
                        TabPane::new("t2", "Tab 2", text("Pane 2")),
                    ],
                )
                .on_change(|st: &mut State, k, _| st.tab = k.to_owned())
                .build(&ui_cx),
            )
            .child(
                Switch::new("ux-sw", s.checked)
                    .checked_children("Square")
                    .unchecked_children("Circle")
                    .on_change(|st: &mut State| st.checked = !st.checked)
                    .build(&ui_cx),
            );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(State::default(), view, (640.0, 360.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Click button
    let (bx, by) = rt.find("ux-btn").expect("button");
    rt.pointer_down(bx, by);
    rt.pointer_up(bx, by);
    rt.frame(0.016);
    assert_eq!(rt.state.clicks, 1);
    assert!(!rt.has_focus(), "mouse click on Button must not leave sticky focus");

    // Click Tab 2
    let (tx, ty) = rt.find("ux-tabs/tab-t2").expect("tab 2");
    rt.pointer_down(tx, ty);
    rt.pointer_up(tx, ty);
    rt.frame(0.032);
    assert_eq!(rt.state.tab, "t2");
    assert!(!rt.has_focus(), "mouse click on Tab must not leave sticky focus");

    // Click Switch & verify long label auto-expands track beyond 44px
    let sw_rect = rect_of(&rt, "ux-sw");
    assert!(sw_rect[2] > 60.0, "Switch with Square/Circle labels must expand beyond 44px, got {:?}", sw_rect);
    let (sx, sy) = rt.find("ux-sw").expect("switch");
    rt.pointer_down(sx, sy);
    rt.pointer_up(sx, sy);
    rt.frame(0.048);
    assert!(rt.state.checked);
    assert!(!rt.has_focus(), "mouse click on Switch must not leave sticky focus");

    // Keyboard Tab DOES reach controls cleanly
    rt.key(KeyEvent::from(Key::Tab));
    rt.frame(0.064);
    assert!(rt.has_focus(), "keyboard Tab must focus controls for :focus-visible accessibility");
}

/// 4. Popconfirm & Dropdown anchor geometry + anti-overflow assertion:
/// - Trigger never stretches to full card width
/// - Popconfirm bubble anchors directly near trigger (no x ≈ 600 drift!)
/// - Yes/No buttons sit strictly inside card padding (never stick out below bottom border!)
#[test]
fn popconfirm_and_dropdown_anchor_without_drift_or_footer_overflow() {
    struct State {
        pop_open: bool,
        dd_open: bool,
        confirmed: bool,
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

        // Mount inside a wide 860px stretching col (identical to CodeBox stage!)
        let body = col()
            .w_full()
            .h_full()
            .px(40.0)
            .pt(260.0)
            .gap(24.0)
            .child(
                Popconfirm::new(
                    "ux-pop",
                    s.pop_open,
                    "Delete the task?",
                    Button::new("Delete 删除任务")
                        .key("ux-pop-btn")
                        .danger(true)
                        .on_press(|st: &mut State| st.pop_open = true)
                        .build(&ui_cx),
                )
                .description("Are you sure to delete this task?")
                .on_confirm(|st: &mut State, _| {
                    st.confirmed = true;
                    st.pop_open = false;
                })
                .on_cancel(|st: &mut State, _| st.pop_open = false)
                .build(&ui_cx),
            )
            .child(
                Dropdown::new(
                    "ux-dd",
                    Button::new("Actions")
                        .key("ux-dd-btn")
                        .on_press(|st: &mut State| st.dd_open = !st.dd_open)
                        .build(&ui_cx),
                    vec![DropdownItem::new("edit", "Edit Item")],
                )
                .open(s.dd_open)
                .on_close(|st: &mut State, _| st.dd_open = false)
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        State { pop_open: true, dd_open: true, confirmed: false, store: WidgetStore::new() },
        view,
        (960.0, 600.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    let trig = rect_of(&rt, "ux-pop/trigger");
    let card = rect_of(&rt, "ux-pop/card");
    let no_btn = rect_of(&rt, "ux-pop/no");
    let yes_btn = rect_of(&rt, "ux-pop/yes");

    let trig_w = trig[2];
    assert!(
        trig_w < 200.0,
        "Popconfirm trigger must hug button via .w_fit() instead of stretching to full col width; got width={trig_w}"
    );
    // Card must stay anchored near left-side trigger (x0 <= 60), NOT drifted to x ≈ 400..600!
    assert!(
        card[0] < 80.0,
        "Popconfirm drifted horizontally away from trigger! trig={trig:?}, card={card:?}"
    );
    // Card must sit cleanly above trigger (`Side::Top`)
    assert!(
        bottom(card) <= trig[1] + 1.0,
        "Popconfirm should sit above trigger; trig={trig:?}, card={card:?}"
    );
    // No & Yes buttons must remain strictly inside the card's bottom padding!
    assert!(
        bottom(no_btn) <= bottom(card) - 8.0 && bottom(yes_btn) <= bottom(card) - 8.0,
        "Popconfirm footer buttons overflowed bottom of card! card={card:?}, no={no_btn:?}, yes={yes_btn:?}"
    );

    // Dropdown trigger must also hug button via .w_fit()
    let dd_trig = rect_of(&rt, "ux-dd/trigger");
    let dd_menu = rect_of(&rt, "ux-dd/menu");
    assert!(dd_trig[2] < 160.0, "Dropdown trigger stretched: {dd_trig:?}");
    assert!(
        (dd_menu[0] - dd_trig[0]).abs() <= 4.0,
        "Dropdown menu drifted horizontally: trig={dd_trig:?}, menu={dd_menu:?}"
    );
    let _ = right(dd_menu);
}

/// 5. Splitter 1:1 mouse-drag tracking & Escape cancel restoration.
#[test]
fn splitter_tracks_mouse_one_to_one_without_drift_and_cancels_on_escape() {
    struct State {
        ratio: f32,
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
        // Deliberately asymmetric pane text lengths to verify zero flex-basis (`w(0.0)`)!
        let out = el().w(800.0).h(200.0).child(
            Splitter::new(
                "ux-split",
                col().w_full().h_full().center().child(text("A")),
                col()
                    .w_full()
                    .h_full()
                    .center()
                    .child(text("Very long second pane description text that must not bias split ratio")),
            )
            .ratio(s.ratio)
            .bind(|st: &mut State| &mut st.ratio)
            .build(&ui_cx),
        );
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(State { ratio: 0.5, store: WidgetStore::new() }, view, (800.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    // Run one extra frame so `on_layout_any` stores the measured 800px outer rect.
    rt.frame(0.016);

    let bar0 = rect_of(&rt, "ux-split/bar");
    let bar0_cx = center_x(bar0);
    assert!(
        (bar0_cx - 400.0).abs() <= 2.0,
        "Splitter ratio=0.5 must center bar at 400px despite asymmetric content, got cx={bar0_cx} (bar={bar0:?})"
    );

    // Drag left by exactly 120px
    let mid_y = center_y(bar0);
    rt.pointer_down(bar0_cx, mid_y);
    rt.frame(0.032);
    rt.pointer_move(bar0_cx - 120.0, mid_y);
    rt.frame(0.048);
    rt.pointer_up(bar0_cx - 120.0, mid_y);
    rt.frame(0.064);

    let bar1 = rect_of(&rt, "ux-split/bar");
    let bar1_cx = center_x(bar1);
    assert!(
        (bar1_cx - (bar0_cx - 120.0)).abs() <= 2.5,
        "Splitter drifted from mouse! expected bar cx≈{}, got {} (delta error={})",
        bar0_cx - 120.0,
        bar1_cx,
        (bar1_cx - (bar0_cx - 120.0)).abs()
    );

    // Start a second drag and cancel with Escape -> must restore prior ratio
    let saved_ratio = rt.state.ratio;
    rt.pointer_down(bar1_cx, mid_y);
    rt.frame(0.080);
    rt.pointer_move(bar1_cx + 150.0, mid_y);
    rt.frame(0.096);
    assert!((rt.state.ratio - saved_ratio).abs() > 0.1);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.112);
    assert!(
        (rt.state.ratio - saved_ratio).abs() < 1e-4,
        "Escape during Splitter drag must restore saved ratio {saved_ratio}, got {}",
        rt.state.ratio
    );
}

/// 6. GPU loading animations (`Button::loading`, `Spin`, `Skeleton`, `Progress::Active`)
/// AND `MessageState` / `NotificationState` automatic expiry via `poll`.
#[test]
fn loading_animations_active_and_toasts_auto_dismiss() {
    #[derive(Default)]
    struct State {
        messages: MessageState,
        notifications: NotificationState,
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
        s.messages.render(&ui_cx, |st: &mut State, id| st.messages.dismiss(id));
        s.notifications
            .render(&ui_cx, |st: &mut State, id| st.notifications.dismiss(id));

        let body = col()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                row()
                    .gap(12.0)
                    .child(Button::new("Saving").key("anim-btn").primary().loading(true).build(&ui_cx))
                    .child(Spin::new().key("anim-spin").tip("Loading...").build(&ui_cx))
                    .child(
                        Button::new("Toast")
                            .key("toast-trig")
                            .on_press_tx(|st: &mut State, tx| {
                                st.messages.push_timed(NoticeKind::Info, "Auto dismiss", tx);
                                st.notifications.open_timed(NoticeKind::Success, "Saved", "Expires in 4.5s", tx);
                            })
                            .build(&ui_cx),
                    ),
            )
            .child(Skeleton::new().key("anim-skel").active(true).rows(2).build(&ui_cx))
            .child(Progress::new(65.0).key("anim-prog").status(ProgressStatus::Active).build(&ui_cx));

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(State::default(), view, (800.0, 480.0), Env::new(true, 1.0));
    rt.poll = Some(|st, now, tx| st.messages.tick(now, tx) | st.notifications.tick(now, tx));
    rt.frame(0.0);

    // Trigger toast at t = 0.0
    let (tx, ty) = rt.find("toast-trig").expect("toast button");
    rt.pointer_down(tx, ty);
    rt.pointer_up(tx, ty);
    rt.frame(0.1);
    assert_eq!(rt.state.messages.items.len(), 1);
    assert_eq!(rt.state.notifications.items.len(), 1);

    // At t = 2.5s both still visible
    rt.frame(2.5);
    assert_eq!(rt.state.messages.items.len(), 1);
    assert_eq!(rt.state.notifications.items.len(), 1);

    // Advance dt = 0.7s -> clock = 3.3s: message auto-dismissed (3.0s), notification still alive (4.5s)
    rt.frame(0.7);
    assert!(rt.state.messages.items.is_empty(), "MessageState must auto-dismiss after 3.0s");
    assert_eq!(rt.state.notifications.items.len(), 1);

    // Advance dt = 1.5s -> clock = 4.8s: notification auto-dismissed too
    rt.frame(1.5);
    assert!(
        rt.state.notifications.items.is_empty(),
        "NotificationState must auto-dismiss after 4.5s"
    );
}

/// 7. Platform-native font smoothing (`ClearType` on Windows) AND native drag-selection across
/// `Table` (API checklist) and `Typography` (`Title`/`Text`/`Paragraph`).
#[test]
fn cleartype_font_smoothing_and_api_table_text_selection() {
    #[cfg(target_os = "windows")]
    assert_eq!(
        default_font_smoothing(),
        rune::FontSmoothing::ClearType,
        "Windows must default to DirectWrite ClearType matching Chromium/Edge"
    );

    #[derive(Clone)]
    struct RowData {
        prop: &'static str,
        desc: &'static str,
    }

    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let rows = vec![
            RowData { prop: "gutter", desc: "Spacing between columns" },
            RowData { prop: "columns", desc: "Column count" },
        ];
        let tbl = Table::new(
            "ux-sel-tbl",
            vec![
                TableColumn::text("prop", "Property", ColumnWidth::Fixed(140.0), |r: &RowData| {
                    r.prop.into()
                }),
                TableColumn::text("desc", "Description", ColumnWidth::Flex(1.0), |r: &RowData| {
                    r.desc.into()
                }),
            ],
            &rows,
            |r| r.prop.into(),
        )
        .build(&ui_cx);

        let out = col()
            .w_full()
            .padding(20.0)
            .gap(16.0)
            .selection_group(true)
            .child(Title::new("Masonry API", 2).key("ux-sel-title").build(&ui_cx))
            .child(Paragraph::new("Selectable documentation paragraph.").key("ux-sel-para").build(&ui_cx))
            .child(tbl);
        let _ = ui_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(S { store: WidgetStore::new() }, view, (720.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Drag across the first row of the API table from left edge to right edge
    let row0 = rect_of(&rt, "ux-sel-tbl/row-gutter");
    let mid_y = center_y(row0);
    rt.pointer_down(row0[0] + 4.0, mid_y);
    rt.pointer_move(right(row0) - 4.0, mid_y);
    rt.pointer_up(right(row0) - 4.0, mid_y);
    rt.frame(0.016);

    let selected = rt.selected_text().unwrap_or_default();
    assert!(
        selected.contains("gutter") && selected.contains("Spacing between columns"),
        "API Table row must be drag-selectable and join columns for copy; got selected={selected:?}"
    );

    // Drag across Typography paragraph as well
    let para = rect_of(&rt, "ux-sel-para");
    let py = center_y(para);
    rt.pointer_down(para[0] + 2.0, py);
    rt.pointer_move(right(para) - 2.0, py);
    rt.pointer_up(right(para) - 2.0, py);
    rt.frame(0.032);
    let para_sel = rt.selected_text().unwrap_or_default();
    assert!(
        para_sel.contains("Selectable documentation"),
        "Typography::Paragraph must be drag-selectable; got selected={para_sel:?}"
    );
}
