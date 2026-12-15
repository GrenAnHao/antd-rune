#![forbid(unsafe_code)]

//! Split portion of headless `Runtime` parity test suite covering Feedback overlays and Other
//! Ant Design v6.7.3 components: Popconfirm, Progress, Result, Skeleton, Spin, Watermark, Affix,
//! App (`AntApp`/`AppFeedback`), ConfigProvider.

use std::rc::Rc;

use antd_rune::app_root::AppFeedback;
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, Runtime, col, el, row};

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
// 5. Popconfirm: uncontrolled fallback, disabled, custom icon, show_cancel=false, anchored_fit
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn popconfirm_uncontrolled_disabled_placements_and_anchored_fit() {
    struct S {
        confirms: usize,
        cancels: usize,
        store: WidgetStore,
    }
    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );
        let body = row()
            .w_full()
            .padding(120.0)
            .gap(40.0)
            .child(
                Popconfirm::uncontrolled(
                    "pc-u",
                    "Confirm delete?",
                    Button::new("Delete").key("pc-u-btn").danger(true).build(&ui_cx),
                )
                .description("Cannot undo.")
                .placement(Placement::BottomRight)
                .icon(AntIcon::new(&icons::QUESTION_CIRCLE).size(14.0).color(theme.error.base).build(&ui_cx))
                .ok_danger(true)
                .on_confirm(|st: &mut S, _| st.confirms += 1)
                .on_cancel(|st: &mut S, _| st.cancels += 1)
                .build(&ui_cx),
            )
            .child(
                Popconfirm::uncontrolled("pc-dis", "Should not open", Button::new("Locked").build(&ui_cx))
                    .disabled(true)
                    .build(&ui_cx),
            )
            .child(
                Popconfirm::uncontrolled("pc-nocan", "Acknowledge", Button::new("Ack").build(&ui_cx))
                    .show_cancel(false)
                    .build(&ui_cx),
            );
        AntApp::new(body).build(&ui_cx)
    }

    let mut rt = Runtime::new(
        S { confirms: 0, cancels: 0, store: WidgetStore::new() },
        view,
        (900.0, 600.0),
        Env::new(true, 1.0),
    );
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
        store: WidgetStore,
    }
    fn init() -> S {
        S {
            spin_fs: false,
            wm_clicks: 0,
            res_clicks: 0,
            fb: AppFeedback::new()
                .with_message_max_count(1)
                .with_notification_placement(NotificationPlacement::BottomLeft),
            store: WidgetStore::new(),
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
        let ui_cx = UiCtx::new(
            theme.clone(),
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(antd_rune::HeadlessHost::new()),
        );

        s.fb.render(
            &ui_cx,
            |st: &mut S, id| st.fb.message.dismiss(id),
            |st: &mut S, id| st.fb.notification.dismiss(id),
            |st: &mut S, _| st.fb.close_modal(),
        );

        let body = col()
            .w_full()
            .padding(16.0)
            .gap(10.0)
            .child(
                Spin::new()
                    .key("fs-spin")
                    .spinning(s.spin_fs)
                    .tip("Fullscreen Spin")
                    .fullscreen(true)
                    .on_close(|st: &mut S, _| st.spin_fs = false)
                    .build(&ui_cx),
            )
            .child(
                Progress::new(75.0)
                    .key("p-grad")
                    .stroke_gradient(hex(0x108EE9), hex(0x87D068))
                    .percent_position(ProgressPercentAlign::End, ProgressPercentType::Inner)
                    .build(&ui_cx),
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
                            .build(&ui_cx),
                    )
                    .child(
                        Progress::new(60.0)
                            .key("p-dash")
                            .progress_type(ProgressType::Dashboard)
                            .gap_degree(100.0)
                            .gap_placement(ProgressGapPlacement::Top)
                            .success_percent(30.0)
                            .size(72.0)
                            .build(&ui_cx),
                    )
                    .child(
                        Progress::new(60.0)
                            .key("p-csteps")
                            .progress_type(ProgressType::Circle)
                            .steps(8)
                            .size(72.0)
                            .build(&ui_cx),
                    )
                    .child(Spin::new().key("sp-pct").percent(65.0).size(ComponentSize::Large).build(&ui_cx)),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(SkeletonButton::new().key("sk-btn").shape(SkeletonShape::Round).active(true).build(&ui_cx))
                    .child(SkeletonAvatar::new().key("sk-av").shape(SkeletonShape::Square).build(&ui_cx))
                    .child(SkeletonInput::new().key("sk-in").build(&ui_cx))
                    .child(SkeletonImage::new().key("sk-img").size(64.0, 64.0).build(&ui_cx))
                    .child(SkeletonNode::new().key("sk-node").size(64.0, 64.0).build(&ui_cx)),
            )
            .child(
                Watermark::multi_line(
                    ["Ant Design", "Confidential"],
                    el().w_full().h(64.0).padding(12.0).child(
                        Button::new("Under Watermark")
                            .key("wm-under-btn")
                            .on_press(|st: &mut S| st.wm_clicks += 1)
                            .build(&ui_cx),
                    ),
                )
                .rotate(-18.0)
                .opacity(0.2)
                .font_size(14.0)
                .gap_xy(80.0, 48.0)
                .build(&ui_cx),
            )
            .child(
                Affix::new(
                    row()
                        .gap(8.0)
                        .child(Button::new("Open FS Spin").key("btn-fs-spin").on_press(|st: &mut S| st.spin_fs = true).build(&ui_cx))
                        .child(
                            Button::new("Trigger AppFeedback")
                                .key("btn-app-fb")
                                .on_press_tx(|st: &mut S, tx| {
                                    st.fb.message_timed(NoticeKind::Info, "First", tx);
                                    st.fb.message_timed(NoticeKind::Success, "Second only", tx);
                                    st.fb.notify_timed(NoticeKind::Warning, "App Notice", "BottomLeft", tx);
                                    st.fb.open_modal(ModalConfirmKind::Warning, "App Modal", "Confirm body");
                                })
                                .build(&ui_cx),
                        ),
                )
                .offset_bottom(24.0)
                .affixed(true)
                .build(&ui_cx),
            )
            .child(
                ResultView::new(ResultStatus::Info, "Custom Icon Result")
                    .icon(AntIcon::new(&icons::SMILE).size(64.0).color(theme.primary.base).build(&ui_cx))
                    .extra(Button::new("Next").key("res-next").primary().on_press(|st: &mut S| st.res_clicks += 1).build(&ui_cx))
                    .build(&ui_cx),
            );

        AntApp::new(body).build(&ui_cx)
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
        let ui_cx = UiCtx::standalone(&theme);
        let body = col()
            .w(600.0)
            .padding(16.0)
            .gap(12.0)
            .child(Progress::new(70.0).progress_type(ProgressType::Circle).size(96.0).build(&ui_cx))
            .child(
                Progress::new(75.0)
                    .progress_type(ProgressType::Dashboard)
                    .gap_degree(75.0)
                    .size(96.0)
                    .build(&ui_cx),
            )
            .child(
                Progress::new(90.0)
                    .progress_type(ProgressType::Circle)
                    .stroke_gradient(hex(0x108EE9), hex(0x87D068))
                    .size(88.0)
                    .build(&ui_cx),
            )
            .child(
                Progress::new(60.0)
                    .progress_type(ProgressType::Circle)
                    .steps(8)
                    .size(84.0)
                    .build(&ui_cx),
            )
            .child(Spin::new().percent(65.0).size(ComponentSize::Large).build(&ui_cx))
            .child(FloatButton::back_top().progress(0.6).build(&ui_cx));
        AntApp::new(body).build(&ui_cx)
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
