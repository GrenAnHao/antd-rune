//! Dedicated 1:1 Ant Design v6 `Dropdown` & `DropdownButton` headless parity tests:
//! - Default `Hover` trigger with enter/leave delay & zero-gap hover bridge + multi-trigger switching
//! - `Click` trigger ignoring hover, outside scrim dismiss, Escape, zero sticky focus
//! - `ContextMenu` trigger opening at secondary-press window point `(x, y)`
//! - `DropdownItem::group` + cascading `DropdownItem::submenu` hover/click & disabled submenu
//! - Controlled `Hover` (`on_open_change` with `DropdownOpenSource::Trigger | Menu`)
//! - `DropdownButton` isolating left primary action from right trigger hover/click

#![forbid(unsafe_code)]

use std::rc::Rc;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected mounted element `{key}`"))
        .rect
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn center_of(rect: [f32; 4]) -> (f32, f32) {
    (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)
}

fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
    let steps = ((total_secs / 0.02).ceil() as usize).max(1);
    let dt = f64::from(total_secs) / (steps as f64);
    for _ in 0..steps {
        rt.frame(dt);
    }
}

#[test]
fn dropdown_hover_trigger_bridge_switching_and_click_isolation() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
        picked: Option<String>,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let trig = |k: &'static str, lbl: &'static str| {
            row()
                .key(k)
                .role("link")
                .label(lbl)
                .px(8.0)
                .py(4.0)
                .child(text(lbl).font(theme.font_base()).color(theme.primary.base))
        };

        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                row()
                    .gap(32.0)
                    .child(
                        Dropdown::new(
                            "hov-a",
                            trig("hov-a-tr", "Hover A"),
                            vec![
                                DropdownItem::new("a1", "Alpha 1"),
                                DropdownItem::new("a2", "Alpha 2"),
                            ],
                        )
                        .on_select(|st: &mut S, k, _| st.picked = Some(k.to_owned()))
                        .build(&ui_cx),
                    )
                    .child(
                        Dropdown::new(
                            "hov-b",
                            trig("hov-b-tr", "Hover B"),
                            vec![DropdownItem::new("b1", "Beta 1")],
                        )
                        .build(&ui_cx),
                    )
                    .child(
                        Dropdown::new(
                            "clk-c",
                            Button::new("Click Only").key("clk-c-btn").build(&ui_cx),
                            vec![DropdownItem::new("c1", "Gamma 1")],
                        )
                        .trigger(DropdownTrigger::Click)
                        .build(&ui_cx),
                    ),
            )
            .child(
                el().key("empty-bg")
                    .w(200.0)
                    .h(80.0)
                    .on_press(|_: &mut S| {}),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (800.0, 480.0), Env::new(false, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. Default Hover dropdown waits for mouse_enter_delay (0.15s) before opening.
    let (ax, ay) = center_of(rect_of(&rt, "hov-a/trigger"));
    rt.pointer_move(ax, ay);
    step_time(&mut rt, 0.05);
    assert!(!has_key(&rt, "hov-a/menu"), "hover dropdown must respect enter delay");
    step_time(&mut rt, 0.14);
    assert!(has_key(&rt, "hov-a/menu"), "hover dropdown must open after 0.15s");

    // 2. Moving across the 4px gap into the menu card keeps it open continuously.
    let trig_rect = rect_of(&rt, "hov-a/trigger");
    let menu_rect = rect_of(&rt, "hov-a/menu");
    let bridge_y = (trig_rect[1] + trig_rect[3] + menu_rect[1]) * 0.5;
    rt.pointer_move(ax, bridge_y);
    step_time(&mut rt, 0.06);
    assert!(has_key(&rt, "hov-a/menu"), "hover bridge must stay open across gap");

    let (mx, my) = center_of(menu_rect);
    rt.pointer_move(mx, my);
    step_time(&mut rt, 0.16);
    assert!(has_key(&rt, "hov-a/menu"), "moving onto menu card must stay open past leave delay");

    // 3. Moving back from menu card onto trigger uses 0ms re-enter so it never flickers closed.
    rt.pointer_move(ax, ay);
    step_time(&mut rt, 0.02);
    assert!(has_key(&rt, "hov-a/menu"), "moving back onto trigger must not flicker");
    step_time(&mut rt, 0.16);
    assert!(has_key(&rt, "hov-a/menu"));

    // 4. Hovering adjacent trigger B seamlessly closes A and opens B (no scrim blocking!).
    let (bx, by) = center_of(rect_of(&rt, "hov-b/trigger"));
    rt.pointer_move(bx, by);
    step_time(&mut rt, 0.22);
    assert!(!has_key(&rt, "hov-a/menu"), "A must close after leave delay when moving to B");
    assert!(has_key(&rt, "hov-b/menu"), "B must open smoothly without scrim blocking");

    // Moving completely outside closes B after leave delay.
    rt.pointer_move(750.0, 440.0);
    step_time(&mut rt, 0.16);
    assert!(!has_key(&rt, "hov-b/menu"));

    // 5. Reopen A by hover, click item -> fires on_select & closes.
    rt.pointer_move(ax, ay);
    step_time(&mut rt, 0.20);
    assert!(has_key(&rt, "hov-a/menu"));
    rt.click("hov-a/item-1");
    step_time(&mut rt, 0.06);
    assert_eq!(rt.state.picked.as_deref(), Some("a2"));
    assert!(!has_key(&rt, "hov-a/menu"));

    // 6. Click-only dropdown ignores 0.25s hover, opens on click without sticky focus, dismisses on scrim/Escape.
    let (cx, cy) = center_of(rect_of(&rt, "clk-c/trigger"));
    rt.pointer_move(cx, cy);
    step_time(&mut rt, 0.25);
    assert!(!has_key(&rt, "clk-c/menu"), "click-only dropdown must ignore hover");

    rt.click("clk-c-btn");
    step_time(&mut rt, 0.06);
    assert!(has_key(&rt, "clk-c/menu"));
    assert!(!rt.has_focus(), "mouse click must not leave sticky focus");

    // Outside click dismisses via scrim.
    let (ex, ey) = center_of(rect_of(&rt, "empty-bg"));
    rt.pointer_move(ex, ey);
    rt.pointer_down(ex, ey);
    rt.frame(0.016);
    rt.pointer_up(ex, ey);
    step_time(&mut rt, 0.06);
    assert!(!has_key(&rt, "clk-c/menu"), "outside click must close click dropdown");

    // Escape dismisses click dropdown.
    rt.click("clk-c-btn");
    step_time(&mut rt, 0.06);
    assert!(has_key(&rt, "clk-c/menu"));
    rt.key(KeyEvent::from(Key::Escape));
    step_time(&mut rt, 0.06);
    assert!(!has_key(&rt, "clk-c/menu"));
}

#[test]
fn dropdown_context_menu_submenu_controlled_hover_and_dropdown_button() {
    struct S {
        store: WidgetStore,
        picked: Option<String>,
        ctrl_open: bool,
        sources: Vec<DropdownOpenSource>,
        btn_hits: usize,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let body = col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .child(
                row()
                    .gap(24.0)
                    .child(
                        Dropdown::new(
                            "sub-dd",
                            Button::new("Cascading").key("sub-dd-btn").build(&ui_cx),
                            vec![
                                DropdownItem::group(
                                    "grp",
                                    "Group Title",
                                    vec![DropdownItem::new("g1", "Group Item 1")],
                                ),
                                DropdownItem::submenu(
                                    "nested",
                                    "Sub Menu",
                                    vec![
                                        DropdownItem::new("n1", "Nested 1"),
                                        DropdownItem::new("n2", "Nested 2"),
                                    ],
                                ),
                                DropdownItem::submenu(
                                    "dis-sub",
                                    "Disabled Sub",
                                    vec![DropdownItem::new("d1", "Hidden")],
                                )
                                .disabled(true),
                            ],
                        )
                        .on_select(|st: &mut S, k, _| st.picked = Some(k.to_owned()))
                        .build(&ui_cx),
                    )
                    .child(
                        Dropdown::new(
                            "ctrl-dd",
                            Button::new("Controlled Hover").key("ctrl-btn").build(&ui_cx),
                            vec![
                                DropdownItem::new("stay", "Stay"),
                                DropdownItem::new("close", "Close"),
                            ],
                        )
                        .open(s.ctrl_open)
                        .on_open_change(|st: &mut S, next, src, _| {
                            st.sources.push(src);
                            if src == DropdownOpenSource::Trigger || next {
                                st.ctrl_open = next;
                            }
                        })
                        .on_select(|st: &mut S, k, _| {
                            if k == "close" {
                                st.ctrl_open = false;
                            }
                        })
                        .build(&ui_cx),
                    )
                    .child(
                        DropdownButton::new(
                            "split-dd",
                            "Primary Action",
                            vec![DropdownItem::new("sp1", "Split Opt")],
                        )
                        .icon(&icons::ELLIPSIS)
                        .on_press(|st: &mut S| st.btn_hits += 1)
                        .on_select(|st: &mut S, k, _| st.picked = Some(k.to_owned()))
                        .build(&ui_cx),
                    ),
            )
            .child(
                Dropdown::new(
                    "ctx-dd",
                    el().key("ctx-area")
                        .w(300.0)
                        .h(120.0)
                        .fill(theme.color_bg_layout)
                        .center()
                        .child(text("Right Click Here")),
                    vec![
                        DropdownItem::new("ctx-1", "Copy"),
                        DropdownItem::new("ctx-2", "Paste"),
                    ],
                )
                .trigger(DropdownTrigger::ContextMenu)
                .on_select(|st: &mut S, k, _| st.picked = Some(k.to_owned()))
                .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S {
            store: WidgetStore::new(),
            picked: None,
            ctrl_open: false,
            sources: Vec::new(),
            btn_hits: 0,
        },
        view,
        (900.0, 560.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.frame(0.016);

    // 1. Cascading submenu: hover trigger -> hover submenu row -> submenu opens on right & selects item.
    let (sx, sy) = center_of(rect_of(&rt, "sub-dd/trigger"));
    rt.pointer_move(sx, sy);
    step_time(&mut rt, 0.20);
    assert!(has_key(&rt, "sub-dd/menu"));
    assert!(!has_key(&rt, "sub-dd/submenu-nested"));

    // Hover disabled submenu -> stays closed.
    let (dx, dy) = center_of(rect_of(&rt, "sub-dd/sub-row-dis-sub"));
    rt.pointer_move(dx, dy);
    step_time(&mut rt, 0.12);
    assert!(!has_key(&rt, "sub-dd/submenu-dis-sub"));

    // Hover active submenu -> opens submenu to the right.
    let sub_row = rect_of(&rt, "sub-dd/sub-row-nested");
    let (rx, ry) = center_of(sub_row);
    rt.pointer_move(rx, ry);
    step_time(&mut rt, 0.12);
    assert!(has_key(&rt, "sub-dd/submenu-nested"), "hovering submenu row must open submenu card");
    let sub_card = rect_of(&rt, "sub-dd/submenu-nested");
    assert!(sub_card[0] >= sub_row[0] + sub_row[2], "submenu must open to the right of row");

    // Move cursor into submenu card and wait past leave delay -> stays open & selects nested item.
    let (nx, ny) = center_of(sub_card);
    rt.pointer_move(nx, ny);
    step_time(&mut rt, 0.18);
    assert!(has_key(&rt, "sub-dd/menu") && has_key(&rt, "sub-dd/submenu-nested"));
    rt.click("sub-dd/sub-nested-item-1");
    step_time(&mut rt, 0.06);
    assert_eq!(rt.state.picked.as_deref(), Some("n2"));
    assert!(!has_key(&rt, "sub-dd/menu"));

    // 2. Controlled Hover with on_open_change(open, source): click "Stay" stays open, click "Close" closes, leave closes.
    let (cx, cy) = center_of(rect_of(&rt, "ctrl-dd/trigger"));
    rt.pointer_move(cx, cy);
    step_time(&mut rt, 0.20);
    assert!(rt.state.ctrl_open);
    assert_eq!(rt.state.sources.last(), Some(&DropdownOpenSource::Trigger));
    rt.click("ctrl-dd/item-0");
    step_time(&mut rt, 0.06);
    assert!(rt.state.ctrl_open, "clicking Stay ignores Menu close and stays open");
    assert_eq!(rt.state.sources.last(), Some(&DropdownOpenSource::Menu));
    rt.pointer_move(cx, cy);
    step_time(&mut rt, 0.04);
    rt.pointer_move(850.0, 500.0);
    step_time(&mut rt, 0.18);
    assert!(!rt.state.ctrl_open, "pointer leave must emit Trigger close and hide controlled menu");

    // 3. DropdownButton: hovering/clicking left button fires action without opening menu; hovering right opens menu.
    let (lx, ly) = center_of(rect_of(&rt, "split-dd/action"));
    rt.pointer_move(lx, ly);
    step_time(&mut rt, 0.22);
    assert!(!has_key(&rt, "split-dd/menu"), "hovering left button must NOT open dropdown");
    rt.click("split-dd/action");
    step_time(&mut rt, 0.04);
    assert_eq!(rt.state.btn_hits, 1);
    assert!(!has_key(&rt, "split-dd/menu"));

    let (rx2, ry2) = center_of(rect_of(&rt, "split-dd/more"));
    rt.pointer_move(rx2, ry2);
    step_time(&mut rt, 0.22);
    assert!(has_key(&rt, "split-dd/menu"), "hovering right icon button must open dropdown");
    rt.click("split-dd/item-0");
    step_time(&mut rt, 0.06);
    assert_eq!(rt.state.picked.as_deref(), Some("sp1"));
    assert!(!has_key(&rt, "split-dd/menu"));

    // 4. ContextMenu: ignores hover and left-click; secondary click opens anchored at (px, py).
    let ctx_area = rect_of(&rt, "ctx-area");
    let px = ctx_area[0] + 95.0;
    let py = ctx_area[1] + 55.0;
    rt.pointer_move(px, py);
    step_time(&mut rt, 0.22);
    assert!(!has_key(&rt, "ctx-dd/menu"), "contextMenu must ignore hover");
    rt.pointer_down(px, py);
    rt.frame(0.016);
    rt.pointer_up(px, py);
    step_time(&mut rt, 0.06);
    assert!(!has_key(&rt, "ctx-dd/menu"), "contextMenu must ignore left click");

    rt.secondary_down(px, py);
    rt.frame(0.016);
    rt.secondary_up(px, py);
    step_time(&mut rt, 0.06);
    assert!(has_key(&rt, "ctx-dd/menu"), "right click must open contextMenu");
    let ctx_menu = rect_of(&rt, "ctx-dd/menu");
    assert!(
        (ctx_menu[0] - px).abs() <= 6.0 && (ctx_menu[1] - py).abs() <= 10.0,
        "contextMenu must anchor near right-click point ({px}, {py}), got {ctx_menu:?}"
    );
    rt.click("ctx-dd/item-1");
    step_time(&mut rt, 0.06);
    assert_eq!(rt.state.picked.as_deref(), Some("ctx-2"));
    assert!(!has_key(&rt, "ctx-dd/menu"));
}

#[test]
fn dropdown_hover_noop_inside_menu_uses_live_only_zero_commits() {
    #[derive(Default)]
    struct S {
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let dd = Dropdown::new(
            "live-dd",
            row().key("live-tr").px(12.0).py(6.0).child(rune::text("Menu").font(theme.font_base())),
            vec![
                DropdownItem::new("i1", "First"),
                DropdownItem::new("i2", "Second"),
            ],
        )
        .build(&ui_cx);
        AntApp::new(col().w_full().h_full().padding(24.0).child(dd)).build(&ui_cx)
    }

    let mut rt = Runtime::new(S::default(), view, (640.0, 420.0), Env::new(false, 1.0));
    step_time(&mut rt, 0.08);
    let (tx, ty) = center_of(rect_of(&rt, "live-tr"));
    rt.pointer_move(tx, ty);
    step_time(&mut rt, 0.25);
    assert!(has_key(&rt, "live-dd/menu"), "hover trigger must open dropdown");

    let commits_open = rt.stats.commits;
    let (m1x, m1y) = center_of(rect_of(&rt, "live-dd/item-0"));
    rt.pointer_move(m1x, m1y);
    step_time(&mut rt, 0.08);
    let (m2x, m2y) = center_of(rect_of(&rt, "live-dd/item-1"));
    rt.pointer_move(m2x, m2y);
    step_time(&mut rt, 0.08);
    assert_eq!(
        rt.stats.commits, commits_open,
        "hovering items inside an open hover Dropdown must stay zero-commit via tx.live_only()"
    );
}
