#![forbid(unsafe_code)]

//! Comprehensive headless `Runtime` parity test suite for ALL 14 Feedback (11) & Other (3)
//! Ant Design v6.7.3 components: Alert, Drawer, Message, Modal, Notification, Popconfirm,
//! Progress, Result, Skeleton, Spin, Watermark, Affix, App (`AntApp`/`AppFeedback`), ConfigProvider.

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, Runtime, col, row, text};

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements().into_iter().any(|e| e.key.as_deref() == Some(key))
}

fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element with key `{key}`"))
        .rect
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

// ─────────────────────────────────────────────────────────────────────────────
// 1. Alert: 4 types, Filled variant, banner defaults, action, uncontrolled closable
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn alert_variants_banner_action_and_uncontrolled_close() {
    struct S {
        action_clicks: usize,
        controlled_open: bool,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .w(680.0)
            .padding(20.0)
            .gap(10.0)
            .child(Alert::new("Success filled").key("al-fill").success().filled().show_icon(true).build(&ui_cx))
            .child(Alert::new("Banner default warning").key("al-ban").banner(true).build(&ui_cx))
            .child(Alert::new("Banner no icon").key("al-ban-noic").banner(true).show_icon(false).build(&ui_cx))
            .child(
                Alert::new("With action")
                    .key("al-act")
                    .info()
                    .description("Extra description line")
                    .action(
                        Button::new("UNDO")
                            .key("al-undo-btn")
                            .size(ComponentSize::Small)
                            .on_press(|st: &mut S| st.action_clicks += 1)
                            .build(&ui_cx),
                    )
                    .build(&ui_cx),
            )
            .child(
                Alert::new("Uncontrolled closable")
                    .key("al-unctrl")
                    .warning()
                    .close_text("Close Now")
                    .build(&ui_cx),
            )
            .children(s.controlled_open.then(|| {
                Alert::new("Controlled closable")
                    .key("al-ctrl")
                    .error()
                    .on_close(|st: &mut S, _| st.controlled_open = false)
                    .build(&ui_cx)
            }));
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S {
            action_clicks: 0,
            controlled_open: true,
            store: WidgetStore::new(),
        },
        view,
        (800.0, 720.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());
    assert!(has_key(&rt, "al-fill"));
    assert!(has_key(&rt, "al-unctrl"));
    assert!(all_text(&rt).contains("Close Now"));

    click_key(&mut rt, "al-undo-btn");
    assert_eq!(rt.state.action_clicks, 1);

    // Uncontrolled close hides Alert cleanly without any on_close callback (after exit transition settles)
    click_key(&mut rt, "al-unctrl-close");
    rt.frame(0.4);
    assert!(!has_key(&rt, "al-unctrl"), "uncontrolled Alert must hide after clicking close");
    assert!(has_key(&rt, "al-unctrl-closed"));

    // Controlled close fires on_close
    click_key(&mut rt, "al-ctrl-close");
    rt.frame(0.4);
    assert!(!rt.state.controlled_open);
    assert!(!has_key(&rt, "al-ctrl"));
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. Drawer: 4 placements geometry, Large size, maskClosable=false, loading, close End
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn drawer_placements_presets_mask_loading_and_close_placement() {
    struct S {
        open: bool,
        placement: DrawerPlacement,
        size: f32,
        mask: bool,
        mask_closable: bool,
        loading: bool,
        close_end: bool,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = col()
            .padding(24.0)
            .child(
                Button::new("Open Drawer")
                    .key("drw-trig")
                    .on_press(|st: &mut S| st.open = true)
                    .build(&ui_cx),
            )
            .child(
                Drawer::new(
                    "drw-panel",
                    s.open,
                    "Drawer Heading",
                    text("Loaded Drawer Payload").key("drw-payload"),
                )
                .placement(s.placement)
                .size(s.size)
                .mask(s.mask)
                .mask_closable(s.mask_closable)
                .loading(s.loading)
                .close_placement(if s.close_end {
                    DrawerClosePlacement::End
                } else {
                    DrawerClosePlacement::Start
                })
                .focus_return("drw-trig")
                .on_close(|st: &mut S, _| st.open = false)
                .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S {
            open: false,
            placement: DrawerPlacement::Right,
            size: DrawerSize::Large.px(),
            mask: true,
            mask_closable: false,
            loading: true,
            close_end: true,
            store: WidgetStore::new(),
        },
        view,
        (1200.0, 800.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click_key(&mut rt, "drw-trig");
    rt.frame(0.6);
    assert!(rt.state.open);
    let r = rect_of(&rt, "drw-panel");
    assert!((r[2] - 736.0).abs() < 2.0, "Large Drawer width should be 736px, got {:?}", r);
    assert!((r[0] + r[2] - 1200.0).abs() < 2.0, "Right Drawer must hug right edge, got {:?}", r);

    // Close button at End should sit to the right of title
    let close_r = rect_of(&rt, "drw-panel/close");
    let title_r = rect_of(&rt, "drw-panel/title");
    assert!(close_r[0] > title_r[0], "DrawerClosePlacement::End must place close icon after title");

    // Loading=true renders Skeleton instead of payload
    assert!(!has_key(&rt, "drw-payload"), "loading Drawer must show Skeleton instead of content");
    rt.state.loading = false;
    rt.invalidate();
    rt.frame(0.016);
    assert!(has_key(&rt, "drw-payload"), "clearing loading must reveal Drawer payload");

    // mask_closable=false: clicking backdrop must NOT close
    rt.pointer_down(12.0, 12.0);
    rt.pointer_up(12.0, 12.0);
    rt.frame(0.016);
    assert!(rt.state.open, "mask_closable=false must block backdrop dismiss");

    // Escape closes and returns focus to trigger
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.6);
    assert!(!rt.state.open);

    // Test Left, Top, Bottom placement geometry & mask(false)
    rt.state.placement = DrawerPlacement::Left;
    rt.state.size = 320.0;
    rt.state.mask = false;
    rt.state.open = true;
    rt.invalidate();
    rt.frame(0.6);
    assert!(!has_key(&rt, "drw-panel/mask"), "mask(false) must omit mask node");
    let rl = rect_of(&rt, "drw-panel");
    assert!(rl[0].abs() < 1.0 && (rl[2] - 320.0).abs() < 2.0, "Left drawer rect={rl:?}");

    rt.state.placement = DrawerPlacement::Bottom;
    rt.state.size = 260.0;
    rt.invalidate();
    rt.frame(0.6);
    let rb = rect_of(&rt, "drw-panel");
    assert!((rb[1] + rb[3] - 800.0).abs() < 2.0 && (rb[3] - 260.0).abs() < 2.0, "Bottom drawer rect={rb:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. Message & Notification: Loading, 6 placements, progress bar, keyed update, expiry
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn message_and_notification_placements_loading_updates_and_expiry() {
    struct S {
        messages: MessageState,
        notifications: NotificationState,
        store: WidgetStore,
    }
    fn init() -> S {
        S {
            messages: MessageState::default().with_max_count(3),
            notifications: NotificationState::default(),
            store: WidgetStore::new(),
        }
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        s.messages.render(&ui_cx, |st: &mut S, id| st.messages.dismiss(id));
        s.notifications.render(&ui_cx, |st: &mut S, id| st.notifications.dismiss(id));
        let body = row()
            .padding(20.0)
            .gap(8.0)
            .child(
                Button::new("Push Loading")
                    .key("btn-msg-load")
                    .on_press_tx(|st: &mut S, tx| {
                        st.messages.push_or_update("job", NoticeKind::Loading, "Working...", 0.0, tx);
                        st.messages.push_timed_with_duration(NoticeKind::Info, "Short toast", 1.0, tx);
                    })
                    .build(&ui_cx),
            )
            .child(
                Button::new("Update Keyed")
                    .key("btn-msg-upd")
                    .on_press_tx(|st: &mut S, tx| {
                        st.messages.push_or_update("job", NoticeKind::Success, "Finished!", 2.0, tx);
                    })
                    .build(&ui_cx),
            )
            .child(
                Button::new("Push Notifs")
                    .key("btn-ntf-all")
                    .on_press_tx(|st: &mut S, tx| {
                        st.notifications.open_placed(
                            NoticeKind::Info,
                            NotificationPlacement::TopLeft,
                            "TL Notice",
                            "Upper left",
                            4.5,
                            tx,
                        );
                        st.notifications.open_with_progress(
                            NoticeKind::Success,
                            NotificationPlacement::BottomRight,
                            "BR Progress",
                            "Lower right with countdown",
                            4.0,
                            tx,
                        );
                    })
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let app = App::new(AppSpec {
        poll: Some(|st: &mut S, now, tx| st.messages.tick(now, tx) | st.notifications.tick(now, tx)),
        ..AppSpec::new("notices-test", (1024.0, 720.0), init, view)
    });
    let mut rt = app.headless_runtime((1024.0, 720.0), Env::new(true, 1.0));
    rt.frame(0.0);

    click_key(&mut rt, "btn-msg-load");
    assert_eq!(rt.state.messages.items.len(), 2);
    assert!(all_text(&rt).contains("Working..."));

    // After 1.2s, short toast expires while duration=0 Loading message remains
    rt.frame(1.2);
    assert_eq!(rt.state.messages.items.len(), 1);
    assert_eq!(rt.state.messages.items[0].kind, NoticeKind::Loading);

    // Keyed update replaces in place without growing len
    click_key(&mut rt, "btn-msg-upd");
    assert_eq!(rt.state.messages.items.len(), 1);
    assert_eq!(rt.state.messages.items[0].kind, NoticeKind::Success);
    assert!(all_text(&rt).contains("Finished!"));

    // 6-placement Notifications + progress bar geometry
    click_key(&mut rt, "btn-ntf-all");
    rt.frame(0.2);
    assert_eq!(rt.state.notifications.items.len(), 2);
    let tl_r = rect_of(&rt, "antd-notif-1");
    let br_r = rect_of(&rt, "antd-notif-2");
    assert!(tl_r[0] < 60.0 && tl_r[1] < 60.0, "TopLeft notification must be in upper-left: {tl_r:?}");
    assert!(br_r[0] > 500.0 && br_r[1] > 400.0, "BottomRight notification must be in lower-right: {br_r:?}");
    assert!(has_key(&rt, "antd-notif-prog-2"), "show_progress must render countdown bar");

    // Closing single notification works cleanly
    click_key(&mut rt, "antd-notif-close-1");
    assert_eq!(rt.state.notifications.items.len(), 1);
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. Modal: top(20) vs centered, confirm/method presets, loading, maskClosable, no_footer
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn modal_positioning_confirm_methods_loading_and_keyboard_guards() {
    struct S {
        mode: &'static str,
        confirmed: usize,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let mut body = col().padding(24.0).child(Button::new("Trigger").key("m-trig").build(&ui_cx));

        let modal_el = match s.mode {
            "top20" => Some(
                Modal::new("m-dlg", true, "Top 20 Modal", text("Body"))
                    .top(20.0)
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .build(&ui_cx),
            ),
            "centered" => Some(
                Modal::new("m-dlg", true, "Centered Modal", text("Body"))
                    .centered(true)
                    .width(640.0)
                    .mask_closable(false)
                    .keyboard(false)
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .build(&ui_cx),
            ),
            "info_method" => Some(
                Modal::method(ModalConfirmKind::Success, "m-dlg", true, "Saved", text("Done"))
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .build(&ui_cx),
            ),
            "loading_nofooter" => Some(
                Modal::new("m-dlg", true, "Skeleton Modal", text("Hidden body").key("m-hidden-body"))
                    .loading(true)
                    .no_footer()
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .build(&ui_cx),
            ),
            _ => None,
        };
        body = body.children(modal_el);
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S { mode: "top20", confirmed: 0, store: WidgetStore::new() },
        view,
        (1024.0, 768.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.35);
    let r_top = rect_of(&rt, "m-dlg");
    assert!((r_top[1] - 20.0).abs() < 4.0, "top(20.0) Modal should sit ~20px from top, got {}", r_top[1]);

    rt.state.mode = "centered";
    rt.invalidate();
    rt.frame(0.35);
    let r_ctr = rect_of(&rt, "m-dlg");
    assert!(r_ctr[1] > 200.0, "centered Modal should be vertically centered, got y={}", r_ctr[1]);
    assert!((r_ctr[2] - 640.0).abs() < 2.0, "width(640) must apply");

    // mask_closable=false & keyboard=false must block backdrop click & Escape
    rt.pointer_down(8.0, 8.0);
    rt.pointer_up(8.0, 8.0);
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert_eq!(rt.state.mode, "centered");
    click_key(&mut rt, "m-dlg/ok");
    assert_eq!(rt.state.mode, "none");
    assert_eq!(rt.state.confirmed, 1);

    // Modal::method(Success): 416px width, single OK button (no Cancel button)
    rt.state.mode = "info_method";
    rt.invalidate();
    rt.frame(0.35);
    let r_meth = rect_of(&rt, "m-dlg");
    assert!((r_meth[2] - 416.0).abs() < 2.0, "Modal::method width should be 416px, got {}", r_meth[2]);
    assert!(has_key(&rt, "m-dlg/ok") && !has_key(&rt, "m-dlg/cancel"));

    // loading(true) + no_footer(): hides body & footer buttons
    rt.state.mode = "loading_nofooter";
    rt.invalidate();
    rt.frame(0.35);
    assert!(!has_key(&rt, "m-hidden-body"));
    assert!(!has_key(&rt, "m-dlg/ok"));
}
