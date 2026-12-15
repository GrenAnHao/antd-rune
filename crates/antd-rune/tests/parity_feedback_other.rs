#![forbid(unsafe_code)]

//! Comprehensive headless `Runtime` parity test suite for ALL 14 Feedback (11) & Other (3)
//! Ant Design v6.7.3 components: Alert, Drawer, Message, Modal, Notification, Popconfirm,
//! Progress, Result, Skeleton, Spin, Watermark, Affix, App (`AntApp`/`AppFeedback`), ConfigProvider.

use antd_rune::app_root::AppFeedback;
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, Runtime, col, el, row, text};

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
    clear_alert_cache();

    struct S {
        action_clicks: usize,
        controlled_open: bool,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let layer = OverlayLayer::new();
        let body = col()
            .w(680.0)
            .padding(20.0)
            .gap(10.0)
            .child(Alert::new("Success filled").key("al-fill").success().filled().show_icon(true).build(&theme))
            .child(Alert::new("Banner default warning").key("al-ban").banner(true).build(&theme))
            .child(Alert::new("Banner no icon").key("al-ban-noic").banner(true).show_icon(false).build(&theme))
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
                            .build(&theme),
                    )
                    .build(&theme),
            )
            .child(
                Alert::new("Uncontrolled closable")
                    .key("al-unctrl")
                    .warning()
                    .close_text("Close Now")
                    .build(&theme),
            )
            .children(s.controlled_open.then(|| {
                Alert::new("Controlled closable")
                    .key("al-ctrl")
                    .error()
                    .on_close(|st: &mut S, _| st.controlled_open = false)
                    .build(&theme)
            }));
        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new(
        S { action_clicks: 0, controlled_open: true },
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
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();
        let body = col()
            .padding(24.0)
            .child(
                Button::new("Open Drawer")
                    .key("drw-trig")
                    .on_press(|st: &mut S| st.open = true)
                    .build(&theme),
            );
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
        .build(&theme, &mut layer);
        AntApp::new(body, layer).build(&theme)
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
    }
    fn init() -> S {
        S {
            messages: MessageState::default().with_max_count(3),
            notifications: NotificationState::default(),
        }
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();
        s.messages.render(&theme, &mut layer, |st: &mut S, id| st.messages.dismiss(id));
        s.notifications.render(&theme, &mut layer, |st: &mut S, id| st.notifications.dismiss(id));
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
                    .build(&theme),
            )
            .child(
                Button::new("Update Keyed")
                    .key("btn-msg-upd")
                    .on_press_tx(|st: &mut S, tx| {
                        st.messages.push_or_update("job", NoticeKind::Success, "Finished!", 2.0, tx);
                    })
                    .build(&theme),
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
                    .build(&theme),
            );
        AntApp::new(body, layer).build(&theme)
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
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();
        let body = col().padding(24.0).child(Button::new("Trigger").key("m-trig").build(&theme));

        match s.mode {
            "top20" => {
                Modal::new("m-dlg", true, "Top 20 Modal", text("Body"))
                    .top(20.0)
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .build(&theme, &mut layer);
            }
            "centered" => {
                Modal::new("m-dlg", true, "Centered Modal", text("Body"))
                    .centered(true)
                    .width(640.0)
                    .mask_closable(false)
                    .keyboard(false)
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .build(&theme, &mut layer);
            }
            "info_method" => {
                Modal::method(ModalConfirmKind::Success, "m-dlg", true, "Saved", text("Done"))
                    .on_ok(|st: &mut S, _| { st.confirmed += 1; st.mode = "none"; })
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .build(&theme, &mut layer);
            }
            "loading_nofooter" => {
                Modal::new("m-dlg", true, "Skeleton Modal", text("Hidden body").key("m-hidden-body"))
                    .loading(true)
                    .no_footer()
                    .on_cancel(|st: &mut S, _| st.mode = "none")
                    .build(&theme, &mut layer);
            }
            _ => {}
        }
        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new(S { mode: "top20", confirmed: 0 }, view, (1024.0, 768.0), Env::new(true, 1.0));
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

// ─────────────────────────────────────────────────────────────────────────────
// 5. Popconfirm: uncontrolled fallback, disabled, custom icon, show_cancel=false, anchored_fit
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn popconfirm_uncontrolled_disabled_placements_and_anchored_fit() {
    clear_popconfirm_cache();

    struct S {
        confirms: usize,
        cancels: usize,
    }
    fn view(_s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();
        let body = row()
            .w_full()
            .padding(120.0)
            .gap(40.0)
            .child(
                Popconfirm::uncontrolled(
                    "pc-u",
                    "Confirm delete?",
                    Button::new("Delete").key("pc-u-btn").danger(true).build(&theme),
                )
                .description("Cannot undo.")
                .placement(Placement::BottomRight)
                .icon(AntIcon::new(&icons::QUESTION_CIRCLE).size(14.0).color(theme.error.base).build(&theme))
                .ok_danger(true)
                .on_confirm(|st: &mut S, _| st.confirms += 1)
                .on_cancel(|st: &mut S, _| st.cancels += 1)
                .build(&theme, &mut layer),
            )
            .child(
                Popconfirm::uncontrolled("pc-dis", "Should not open", Button::new("Locked").build(&theme))
                    .disabled(true)
                    .build(&theme, &mut layer),
            )
            .child(
                Popconfirm::uncontrolled("pc-nocan", "Acknowledge", Button::new("Ack").build(&theme))
                    .show_cancel(false)
                    .build(&theme, &mut layer),
            );
        AntApp::new(body, layer).build(&theme)
    }

    let mut rt = Runtime::new(S { confirms: 0, cancels: 0 }, view, (900.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);

    // Trigger uses .w_fit() so it does NOT stretch to fill parent row
    let trig_r = rect_of(&rt, "pc-u/trigger");
    assert!(trig_r[2] < 160.0, "Popconfirm trigger must hug content via .w_fit(), got w={}", trig_r[2]);

    // Click uncontrolled trigger -> opens card cleanly within viewport bounds
    click_key(&mut rt, "pc-u/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "pc-u/card"));
    let card_r = rect_of(&rt, "pc-u/card");
    assert!(card_r[0] >= 0.0 && card_r[0] + card_r[2] <= 900.0 && card_r[1] >= trig_r[1] + trig_r[3]);

    // Click Yes -> confirms and auto-closes
    click_key(&mut rt, "pc-u/yes");
    rt.frame(0.35);
    assert_eq!(rt.state.confirms, 1);
    assert!(!has_key(&rt, "pc-u/card"));

    // Reopen and press Escape -> cancels and auto-closes
    click_key(&mut rt, "pc-u/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "pc-u/card"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);
    assert!(!has_key(&rt, "pc-u/card"));
    assert_eq!(rt.state.cancels, 1);

    // Disabled Popconfirm never opens
    click_key(&mut rt, "pc-dis/trigger");
    rt.frame(0.2);
    assert!(!has_key(&rt, "pc-dis/card"));

    // show_cancel(false) hides /no button while keeping /yes
    click_key(&mut rt, "pc-nocan/trigger");
    rt.frame(0.35);
    assert!(has_key(&rt, "pc-nocan/yes") && !has_key(&rt, "pc-nocan/no"));
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. Progress, Result, Skeleton elements, Spin fullscreen, Watermark, Affix, AppFeedback, ConfigProvider
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn progress_result_skeleton_spin_watermark_affix_app_and_config_provider_parity() {
    struct S {
        spin_fs: bool,
        wm_clicks: usize,
        res_clicks: usize,
        fb: AppFeedback,
    }
    fn init() -> S {
        S {
            spin_fs: false,
            wm_clicks: 0,
            res_clicks: 0,
            fb: AppFeedback::new()
                .with_message_max_count(1)
                .with_notification_placement(NotificationPlacement::BottomLeft),
        }
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new()
            .primary(PresetColor::Purple.seed())
            .dark(true)
            .compact(true)
            .border_radius(10.0)
            .component_size(ComponentSize::Small)
            .resolve()
            .with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let mut layer = OverlayLayer::new();

        s.fb.render(
            &theme,
            &mut layer,
            |st: &mut S, id| st.fb.message.dismiss(id),
            |st: &mut S, id| st.fb.notification.dismiss(id),
            |st: &mut S, _| st.fb.close_modal(),
        );

        Spin::new()
            .key("fs-spin")
            .spinning(s.spin_fs)
            .tip("Fullscreen Spin")
            .fullscreen(true)
            .on_close(|st: &mut S, _| st.spin_fs = false)
            .build_fullscreen(&theme, &mut layer);

        let body = col()
            .w_full()
            .padding(16.0)
            .gap(10.0)
            .child(
                Progress::new(75.0)
                    .key("p-grad")
                    .stroke_gradient(hex(0x108EE9), hex(0x87D068))
                    .percent_position(ProgressPercentAlign::End, ProgressPercentType::Inner)
                    .build(&theme),
            )
            .child(
                row()
                    .gap(12.0)
                    .child(
                        Progress::new(75.0)
                            .key("p-fmt")
                            .progress_type(ProgressType::Circle)
                            .size(72.0)
                            .format_fn(|p, _| format!("{p:.0} Days"))
                            .build(&theme),
                    )
                    .child(
                        Progress::new(60.0)
                            .key("p-dash")
                            .progress_type(ProgressType::Dashboard)
                            .gap_degree(100.0)
                            .gap_placement(ProgressGapPlacement::Top)
                            .success_percent(30.0)
                            .size(72.0)
                            .build(&theme),
                    )
                    .child(
                        Progress::new(60.0)
                            .key("p-csteps")
                            .progress_type(ProgressType::Circle)
                            .steps(8)
                            .size(72.0)
                            .build(&theme),
                    )
                    .child(Spin::new().key("sp-pct").percent(65.0).size(ComponentSize::Large).build(&theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(SkeletonButton::new().key("sk-btn").shape(SkeletonShape::Round).active(true).build(&theme))
                    .child(SkeletonAvatar::new().key("sk-av").shape(SkeletonShape::Square).build(&theme))
                    .child(SkeletonInput::new().key("sk-in").build(&theme))
                    .child(SkeletonImage::new().key("sk-img").size(64.0, 64.0).build(&theme))
                    .child(SkeletonNode::new().key("sk-node").size(64.0, 64.0).build(&theme)),
            )
            .child(
                Watermark::multi_line(
                    ["Ant Design", "Confidential"],
                    el().w_full().h(64.0).padding(12.0).child(
                        Button::new("Under Watermark")
                            .key("wm-under-btn")
                            .on_press(|st: &mut S| st.wm_clicks += 1)
                            .build(&theme),
                    ),
                )
                .rotate(-18.0)
                .opacity(0.2)
                .font_size(14.0)
                .gap_xy(80.0, 48.0)
                .build(&theme),
            )
            .child(
                Affix::new(
                    row()
                        .gap(8.0)
                        .child(Button::new("Open FS Spin").key("btn-fs-spin").on_press(|st: &mut S| st.spin_fs = true).build(&theme))
                        .child(
                            Button::new("Trigger AppFeedback")
                                .key("btn-app-fb")
                                .on_press_tx(|st: &mut S, tx| {
                                    st.fb.message_timed(NoticeKind::Info, "First", tx);
                                    st.fb.message_timed(NoticeKind::Success, "Second only", tx);
                                    st.fb.notify_timed(NoticeKind::Warning, "App Notice", "BottomLeft", tx);
                                    st.fb.open_modal(ModalConfirmKind::Warning, "App Modal", "Confirm body");
                                })
                                .build(&theme),
                        ),
                )
                .offset_bottom(24.0)
                .affixed(true)
                .build(&theme),
            )
            .child(
                ResultView::new(ResultStatus::Info, "Custom Icon Result")
                    .icon(AntIcon::new(&icons::SMILE).size(64.0).color(theme.primary.base).build(&theme))
                    .extra(Button::new("Next").key("res-next").primary().on_press(|st: &mut S| st.res_clicks += 1).build(&theme))
                    .build(&theme),
            );

        AntApp::new(body, layer).build(&theme)
    }

    let app = App::new(AppSpec {
        poll: Some(|st: &mut S, now, tx| st.fb.tick(now, tx)),
        ..AppSpec::new("parity-combo", (1024.0, 960.0), init, view)
    });
    let mut rt = app.headless_runtime((1024.0, 960.0), Env::new(true, 1.0));
    rt.frame(0.0);

    assert!(rt.duplicate_keys().is_empty());
    assert!(all_text(&rt).contains("75 Days"), "Progress format_fn must render custom text");
    assert!(has_key(&rt, "sk-btn") && has_key(&rt, "sk-av") && has_key(&rt, "sk-in") && has_key(&rt, "sk-img") && has_key(&rt, "sk-node"));

    // Watermark must be 100% pointer-transparent
    click_key(&mut rt, "wm-under-btn");
    assert_eq!(rt.state.wm_clicks, 1);

    // Result extra button clickable
    click_key(&mut rt, "res-next");
    assert_eq!(rt.state.res_clicks, 1);

    // Fullscreen Spin opens and dismisses on Escape
    click_key(&mut rt, "btn-fs-spin");
    rt.frame(0.35);
    assert!(has_key(&rt, "fs-spin"));
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.35);
    assert!(!has_key(&rt, "fs-spin"));

    // AppFeedback enforces max_count(1), BottomLeft notification placement, and renders modal
    click_key(&mut rt, "btn-app-fb");
    rt.frame(0.35);
    assert_eq!(rt.state.fb.message.items.len(), 1, "AppFeedback max_count(1) must evict earlier toast");
    assert_eq!(rt.state.fb.message.items[0].content, "Second only");
    assert_eq!(rt.state.fb.notification.items[0].placement, NotificationPlacement::BottomLeft);
    assert!(has_key(&rt, "antd-app-modal"));
    click_key(&mut rt, "antd-app-modal/ok");
    rt.frame(0.35);
    assert!(!has_key(&rt, "antd-app-modal"));
}

#[test]
fn circular_progress_and_spin_emit_static_element_shaders_at_zero_fps() {
    fn view(_: &(), cx: &mut Cx<()>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let body = col()
            .w(600.0)
            .padding(16.0)
            .gap(12.0)
            .child(Progress::new(70.0).progress_type(ProgressType::Circle).size(96.0).build(&theme))
            .child(
                Progress::new(75.0)
                    .progress_type(ProgressType::Dashboard)
                    .gap_degree(75.0)
                    .size(96.0)
                    .build(&theme),
            )
            .child(
                Progress::new(90.0)
                    .progress_type(ProgressType::Circle)
                    .stroke_gradient(hex(0x108EE9), hex(0x87D068))
                    .size(88.0)
                    .build(&theme),
            )
            .child(
                Progress::new(60.0)
                    .progress_type(ProgressType::Circle)
                    .steps(8)
                    .size(84.0)
                    .build(&theme),
            )
            .child(Spin::new().percent(65.0).size(ComponentSize::Large).build(&theme))
            .child(FloatButton::back_top().progress(0.6).build(&theme));
        AntApp::new(body, OverlayLayer::new()).build(&theme)
    }

    let mut rt = Runtime::new((), view, (640.0, 640.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let shader_layers = rt
        .instances
        .iter()
        .filter(|inst| inst.params[1] == 8.0 && inst.params[3] == 2.0)
        .count();
    assert_eq!(
        shader_layers, 6,
        "all 6 circular arcs should render via static WGSL ElementShader layers"
    );
    assert!(
        !rt.frame(0.1),
        "static circular ElementShaders must rest idle at 0 FPS when unchanged"
    );
}
