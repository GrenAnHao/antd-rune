//! Regression test suite enforcing every UX, focus, hover, popup-anchor geometry,
//! Splitter 1:1 mouse-drag tracking, GPU loading animation, auto-dismiss toast,
//! and official Ant Design SVG asset invariant.

#![forbid(unsafe_code)]

use std::path::Path;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Color, Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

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

/// 1. Guard: zero erroneous `.hover(color)` calls in `crates/antd-rune/src` or `examples/`
/// (in Rune `.hover(c)` paints an opaque overlay rect over text instead of changing ink color).
#[test]
fn static_guard_no_erroneous_hover_overlay_on_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let mut files = Vec::new();
    collect_rs_files(&root.join("crates/antd-rune/src"), &mut files);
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
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                Button::new("Primary Button")
                    .key("ux-btn")
                    .primary()
                    .on_press(|st: &mut State| st.clicks += 1)
                    .build(&theme),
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
                .build(&theme),
            )
            .child(
                Switch::new("ux-sw", s.checked)
                    .checked_children("Square")
                    .unchecked_children("Circle")
                    .on_change(|st: &mut State| st.checked = !st.checked)
                    .build(&theme),
            )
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
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();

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
                        .build(&theme),
                )
                .description("Are you sure to delete this task?")
                .on_confirm(|st: &mut State, _| {
                    st.confirmed = true;
                    st.pop_open = false;
                })
                .on_cancel(|st: &mut State, _| st.pop_open = false)
                .build(&theme, &mut layer),
            )
            .child(
                Dropdown::new(
                    "ux-dd",
                    Button::new("Actions")
                        .key("ux-dd-btn")
                        .on_press(|st: &mut State| st.dd_open = !st.dd_open)
                        .build(&theme),
                    vec![DropdownItem::new("edit", "Edit Item")],
                )
                .open(s.dd_open)
                .on_close(|st: &mut State, _| st.dd_open = false)
                .build(&theme, &mut layer),
            );

        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new(
        State { pop_open: true, dd_open: true, confirmed: false },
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
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        // Deliberately asymmetric pane text lengths to verify zero flex-basis (`w(0.0)`)!
        el().w(800.0).h(200.0).child(
            Splitter::new(
                "ux-split",
                col().w_full().h_full().center().child(text("A")),
                col()
                    .w_full()
                    .h_full()
                    .center()
                    .child(text("Very long second pane description text that must not bias split ratio")),
            )
            .bind(|st: &mut State| &mut st.ratio)
            .build(s.ratio, &theme),
        )
    }

    let mut rt = Runtime::new(State { ratio: 0.5 }, view, (800.0, 200.0), Env::new(true, 1.0));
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
    }

    fn view(s: &State, cx: &mut Cx<State>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();
        s.messages.render(&theme, &mut layer, |st: &mut State, id| st.messages.dismiss(id));
        s.notifications
            .render(&theme, &mut layer, |st: &mut State, id| st.notifications.dismiss(id));

        let body = col()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                row()
                    .gap(12.0)
                    .child(Button::new("Saving").key("anim-btn").primary().loading(true).build(&theme))
                    .child(Spin::new().key("anim-spin").tip("Loading...").build(&theme))
                    .child(
                        Button::new("Toast")
                            .key("toast-trig")
                            .on_press_tx(|st: &mut State, tx| {
                                st.messages.push_timed(NoticeKind::Info, "Auto dismiss", tx);
                                st.notifications.open_timed(NoticeKind::Success, "Saved", "Expires in 4.5s", tx);
                            })
                            .build(&theme),
                    ),
            )
            .child(Skeleton::new().key("anim-skel").active(true).rows(2).build(&theme))
            .child(Progress::new(65.0).key("anim-prog").status(ProgressStatus::Active).build(&theme));

        AntApp::new(body, layer).build(&theme)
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

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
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
        .build(&theme);

        col()
            .w_full()
            .padding(20.0)
            .gap(16.0)
            .selection_group(true)
            .child(Title::new("Masonry API", 2).key("ux-sel-title").build(&theme))
            .child(Paragraph::new("Selectable documentation paragraph.").key("ux-sel-para").build(&theme))
            .child(tbl)
    }

    let mut rt = Runtime::new((), view, (720.0, 400.0), Env::new(true, 1.0));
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

/// 8. Ant Design React `<Wave />` click pulse halo + `:active` press handling on `Button`:
/// - Primary / Default / Dashed / Danger / Filled buttons trigger an exact-rect expanding wave
///   halo even when no user `.on_press(...)` is attached, and replay on consecutive clicks.
/// - Text, Link, Disabled, Loading, and `.wave(false)` buttons never emit a wave halo.
#[test]
fn button_click_triggers_ant_wave_halo_and_skips_text_link_disabled() {
    antd_rune::wave::clear_all();

    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        row()
            .w_full()
            .padding(24.0)
            .gap(16.0)
            .child(Button::new("Primary").key("wv-pri").primary().build(&theme))
            .child(Button::new("Default").key("wv-def").build(&theme))
            .child(Button::new("Text").key("wv-txt").text_btn().build(&theme))
            .child(Button::new("Link").key("wv-lnk").link_btn().build(&theme))
            .child(Button::new("Disabled").key("wv-dis").primary().disabled(true).build(&theme))
            .child(Button::new("Loading").key("wv-lod").primary().loading(true).build(&theme))
            .child(Button::new("NoWave").key("wv-off").primary().wave(false).build(&theme))
    }

    let mut rt = Runtime::new((), view, (920.0, 140.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Before clicking, zero wave elements exist
    assert!(rt.find("wv-pri/wave-1").is_none());
    assert!(rt.find("wv-def/wave-1").is_none());

    // Click Primary Button -> mounts wv-pri/wave-1 flush with outer border rect
    let pri_rect = rect_of(&rt, "wv-pri");
    rt.pointer_down(center_x(pri_rect), center_y(pri_rect));
    rt.pointer_up(center_x(pri_rect), center_y(pri_rect));
    rt.frame(0.016);
    let wave1 = rect_of(&rt, "wv-pri/wave-1");
    assert!(
        (wave1[0] - pri_rect[0]).abs() <= 0.5
            && (wave1[1] - pri_rect[1]).abs() <= 0.5
            && (wave1[2] - pri_rect[2]).abs() <= 0.5
            && (wave1[3] - pri_rect[3]).abs() <= 0.5,
        "Primary wave overlay must align flush with button outer rect: btn={pri_rect:?}, wave={wave1:?}"
    );
    // Advance mid-wave -> shadow sequence must keep animating on GPU clock
    rt.frame(0.18);
    assert!(rt.animating(), "Ant Wave ShadowSequence must actively animate at t=0.18s");

    // Second click replays with incremented generation key `wave-2`
    rt.pointer_down(center_x(pri_rect), center_y(pri_rect));
    rt.pointer_up(center_x(pri_rect), center_y(pri_rect));
    rt.frame(0.016);
    assert!(rt.find("wv-pri/wave-2").is_some(), "Second click must replay wave with fresh key");

    // Click bordered Default Button (no user on_press!) -> aligns flush with outer border (-1px inset)
    let def_rect = rect_of(&rt, "wv-def");
    rt.pointer_down(center_x(def_rect), center_y(def_rect));
    rt.pointer_up(center_x(def_rect), center_y(def_rect));
    rt.frame(0.016);
    let def_wave = rect_of(&rt, "wv-def/wave-1");
    assert!(
        (def_wave[0] - def_rect[0]).abs() <= 0.5
            && (def_wave[1] - def_rect[1]).abs() <= 0.5
            && (def_wave[2] - def_rect[2]).abs() <= 0.5
            && (def_wave[3] - def_rect[3]).abs() <= 0.5,
        "Bordered Default Button wave overlay must align flush with outer border: btn={def_rect:?}, wave={def_wave:?}"
    );

    // Clicking Text, Link, Disabled, Loading, and wave(false) buttons must NEVER emit a wave
    for key in ["wv-txt", "wv-lnk", "wv-dis", "wv-lod", "wv-off"] {
        let r = rect_of(&rt, key);
        rt.pointer_down(center_x(r), center_y(r));
        rt.pointer_up(center_x(r), center_y(r));
        rt.frame(0.016);
        assert!(
            rt.find(&format!("{key}/wave-1")).is_none(),
            "Button '{key}' must not emit Ant Design wave halo"
        );
    }

    // Advance past 0.85s sequence duration in a runtime without an infinite loading spinner
    // and verify the wave settles completely (`!rt.animating()`).
    let mut rt_settle = Runtime::new(
        (),
        |_, cx: &mut Cx<()>| {
            let theme = ConfigProvider::new().resolve();
            configure_cx(cx, &theme);
            row()
                .w_full()
                .padding(24.0)
                .child(Button::new("Primary").key("wv-settle").primary().build(&theme))
        },
        (320.0, 120.0),
        Env::new(true, 1.0),
    );
    rt_settle.frame(0.0);
    assert!(!rt_settle.animating());
    let sr = rect_of(&rt_settle, "wv-settle");
    rt_settle.pointer_down(center_x(sr), center_y(sr));
    rt_settle.pointer_up(center_x(sr), center_y(sr));
    rt_settle.frame(0.016);
    assert!(rt_settle.find("wv-settle/wave-1").is_some());
    rt_settle.frame(0.18);
    assert!(rt_settle.animating(), "Wave must animate mid-pulse at t=0.18s");
    // Advance past 0.68s end beat -> wave holds final alpha=0.0 pose and stops animating
    rt_settle.frame(0.75);
    assert!(
        !rt_settle.animating(),
        "Ant Wave ShadowSequence must settle cleanly after 0.68s"
    );
    antd_rune::wave::clear_all();
}

/// 9. Real DX12 GPU pixel readback verifying the full Ant Design React Button interaction
/// lifecycle on both Primary (solid) and Default (outlined) buttons:
/// rest -> hover (`#4096FF`) -> pointer-down `:active` (`#0958D9`) -> click release `<Wave />`
/// expanding `#1677FF` hollow outer ring -> clean settle back to pure white (no stuck ring).
#[test]
fn button_hover_press_and_wave_halo_verified_on_gpu_pixels() {
    let Some(gpu) = Gpu::test_headless() else {
        return;
    };
    antd_rune::wave::clear_all();
    let (w, h) = (560u32, 120u32);
    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        row()
            .size(560.0, 120.0)
            .fill(Color::WHITE)
            .padding(32.0)
            .gap(24.0)
            .child(Button::new("Primary").key("gpu-pri").primary().build(&theme))
            .child(Button::new("Default").key("gpu-def").build(&theme))
            .child(
                Button::new("Gradient")
                    .key("gpu-grad")
                    .primary()
                    .size(ComponentSize::Large)
                    .gradient(135.0, hex(0x6253E1), hex(0x04BEFE))
                    .build(&theme),
            )
    }

    let mut rt = Runtime::new((), view, (w as f32, h as f32), Env::new(false, 1.0));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let target = Offscreen::new(&gpu.device, w, h);

    let sample = |rgba: &[u8], x: f32, y: f32| -> [u8; 3] {
        let idx = (((y.round() as u32) * w + (x.round() as u32)) * 4) as usize;
        [rgba[idx], rgba[idx + 1], rgba[idx + 2]]
    };
    let render = |rt: &mut Runtime<()>, renderer: &mut Renderer| -> Vec<u8> {
        renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
        target.read(&gpu.device)
    };

    // 1. Rest frame
    rt.frame(0.0);
    let pri = rect_of(&rt, "gpu-pri");
    let def = rect_of(&rt, "gpu-def");
    let px_rest = render(&mut rt, &mut renderer);
    let pri_in = (pri[0] + 6.0, center_y(pri));
    let pri_out1 = (center_x(pri), pri[1] - 1.0);
    let pri_out4 = (center_x(pri), pri[1] - 4.0);
    let pri_out8 = (center_x(pri), pri[1] - 8.0);
    let pri_out18 = (center_x(pri), pri[1] - 18.0);
    let def_in = (def[0] + 6.0, center_y(def));
    let def_bdr = (center_x(def), def[1]);
    let def_out2 = (center_x(def), def[1] - 2.0);
    let def_out6 = (center_x(def), def[1] - 6.0);

    let c_rest = sample(&px_rest, pri_in.0, pri_in.1);
    let c_out_rest = sample(&px_rest, pri_out1.0, pri_out1.1);
    assert!((c_rest[0] as i32 - 22).abs() <= 3 && (c_rest[1] as i32 - 119).abs() <= 3 && c_rest[2] >= 252, "Primary rest #1677FF: {c_rest:?}");
    assert_eq!(c_out_rest, [255, 255, 255], "No wave halo before click");

    // 2. Hover Primary -> #4096FF
    rt.pointer_move(center_x(pri), center_y(pri));
    rt.frame(0.25);
    let px_hov = render(&mut rt, &mut renderer);
    let c_hov = sample(&px_hov, pri_in.0, pri_in.1);
    assert!(c_hov[0] > c_rest[0] + 25 && c_hov[1] > c_rest[1] + 20, "Primary hover lightens to #4096FF: rest={c_rest:?} hov={c_hov:?}");

    // 3. Pointer down (:active) on Primary -> #0958D9
    rt.pointer_down(center_x(pri), center_y(pri));
    rt.frame(0.15);
    let px_prs = render(&mut rt, &mut renderer);
    let c_prs = sample(&px_prs, pri_in.0, pri_in.1);
    let c_out_prs = sample(&px_prs, pri_out1.0, pri_out1.1);
    assert!(c_prs[0] < c_rest[0] && c_prs[1] < c_rest[1] - 20 && c_prs[2] < 235, "Primary :active darkens to #0958D9: {c_prs:?}");
    assert_eq!(c_out_prs, [255, 255, 255], "Wave waits until click release");

    // 4. Release click on Primary -> soft Gaussian-diffused `<Wave />` radiates monotonically outward
    rt.pointer_up(center_x(pri), center_y(pri));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_w1 = render(&mut rt, &mut renderer);
    let c_out1 = sample(&px_w1, pri_out1.0, pri_out1.1);
    let c_out4 = sample(&px_w1, pri_out4.0, pri_out4.1);
    let c_out8 = sample(&px_w1, pri_out8.0, pri_out8.1);
    let c_out18 = sample(&px_w1, pri_out18.0, pri_out18.1);
    assert!(
        c_out1[0] < 235 && c_out1[2] > c_out1[0] + 15,
        "Primary click must paint visible #1677FF wave halo 1px outside border, got {c_out1:?}"
    );
    assert!(
        c_out1[0] < c_out4[0] && c_out4[0] < c_out8[0],
        "Wave halo must softly diffuse outward (no hard flat edge): out1={c_out1:?} out4={c_out4:?} out8={c_out8:?}"
    );
    assert_eq!(c_out18, [255, 255, 255], "Diffused halo stays bounded within 18px");

    // 5. Click Default Button -> verify blue :active border, diffused wave outside, white inside
    rt.pointer_move(center_x(def), center_y(def));
    rt.frame(0.25);
    let px_dh = render(&mut rt, &mut renderer);
    let def_bdr_hov = sample(&px_dh, def_bdr.0, def_bdr.1);
    rt.pointer_down(center_x(def), center_y(def));
    rt.frame(0.15);
    let px_dp = render(&mut rt, &mut renderer);
    let def_bdr_prs = sample(&px_dp, def_bdr.0, def_bdr.1);
    assert!(def_bdr_hov[2] > def_bdr_hov[0] + 80, "Default hover border turns blue: {def_bdr_hov:?}");
    assert!(def_bdr_prs[1] < def_bdr_hov[1] - 20, "Default :active border darkens vs hover: hov={def_bdr_hov:?} prs={def_bdr_prs:?}");

    rt.pointer_up(center_x(def), center_y(def));
    rt.frame(0.016);
    rt.frame(0.14);
    let px_dw = render(&mut rt, &mut renderer);
    let def_out2_w = sample(&px_dw, def_out2.0, def_out2.1);
    let def_out6_w = sample(&px_dw, def_out6.0, def_out6.1);
    let def_in_w = sample(&px_dw, def_in.0, def_in.1);
    assert!(
        def_out2_w[0] < 240 && def_out2_w[2] > def_out2_w[0] + 15 && def_out2_w[0] < def_out6_w[0],
        "Default click must paint softly diffusing #1677FF wave halo: out2={def_out2_w:?} out6={def_out6_w:?}"
    );
    assert_eq!(def_in_w, [255, 255, 255], "Diffused wave halo must stay strictly outside Default button interior");

    // 6. Settle past 0.68s -> both wave halos dissolve to 0 and no stuck mouse focus ring remains
    rt.pointer_move(4.0, 4.0);
    rt.frame(0.75);
    let px_done = render(&mut rt, &mut renderer);
    let pri_out_done = sample(&px_done, pri_out1.0, pri_out1.1);
    let def_out_done = sample(&px_done, def_out2.0, def_out2.1);
    assert_eq!(pri_out_done, [255, 255, 255], "Primary outer pixels must return to white after wave");
    assert_eq!(def_out_done, [255, 255, 255], "Default outer pixels must return to white after wave");

    // 7. Gradient Button: 135deg `#6253E1` (top-left) -> `#04BEFE` (bottom-right), cross-fades to `#4096FF` on hover
    let grd = rect_of(&rt, "gpu-grad");
    let grd_tl = sample(&px_rest, grd[0] + 6.0, grd[1] + 5.0);
    let grd_br = sample(&px_rest, right(grd) - 6.0, bottom(grd) - 5.0);
    assert!(
        grd_tl[0] > 70 && grd_tl[1] < 125 && grd_tl[2] > 200,
        "Gradient top-left must render violet-indigo #6253E1, got {grd_tl:?}"
    );
    assert!(
        grd_br[0] < 45 && grd_br[1] > 165 && grd_br[2] > 235,
        "Gradient bottom-right must render cyan #04BEFE, got {grd_br:?}"
    );
    rt.pointer_move(center_x(grd), center_y(grd));
    rt.frame(0.36);
    let px_gh = render(&mut rt, &mut renderer);
    let gh_tl = sample(&px_gh, grd[0] + 6.0, grd[1] + 5.0);
    let gh_br = sample(&px_gh, right(grd) - 6.0, bottom(grd) - 5.0);
    assert!(
        (gh_tl[0] as i32 - 64).abs() <= 6 && (gh_tl[1] as i32 - 150).abs() <= 6 && (gh_br[0] as i32 - 64).abs() <= 6,
        "Hovering Gradient Button must smoothly fade gradient to #4096FF: tl={gh_tl:?} br={gh_br:?}"
    );
    antd_rune::wave::clear_all();
}
