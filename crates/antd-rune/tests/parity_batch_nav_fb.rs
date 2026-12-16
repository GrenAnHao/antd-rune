//! Comprehensive headless `RuneTestHarness` parity test suite for the 12 Navigation + Feedback
//! components: `breadcrumb`, `pagination`, `steps`, `alert`, `drawer`, `message`, `notification`,
//! `popconfirm`, `progress`, `result`, `skeleton`, and `watermark`.
#![forbid(unsafe_code)]

use antd_rune::icons;
use antd_rune::prelude::*;
use antd_rune::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
use antd_rune::testing::drivers::{click_key, drag_and_cancel_with_escape, key_center, press_hold_release};
use antd_rune::testing::{RuneTestHarness, run_matrix};
use rune::{Key, KeyEvent, Mods, Runtime, col, el, row, text};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
}

fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

fn send_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    let ev = KeyEvent { key, mods: Mods::default() };
    rt.key(ev.clone());
    let _ = rt.key_up(ev);
    let _ = rt.frame(1.0 / 60.0);
}

#[test]
fn nav_breadcrumb_params_spacing_and_overlay_dropdown() {
    #[derive(Default)]
    struct St {
        selected: String,
    }
    let view = |_: &St, cx: &UiCtx| {
        col()
            .w(640.0)
            .padding(16.0)
            .gap(12.0)
            .child(
                Breadcrumb::new()
                    .key("bc-ov")
                    .item(BreadcrumbItem::new("Ant Design"))
                    .item(BreadcrumbItem::new("Component").href("/component"))
                    .item(
                        BreadcrumbItem::new("General")
                            .key("bc-ov-dd")
                            .menu(vec![
                                DropdownItem::new("general", "General"),
                                DropdownItem::new("layout", "Layout"),
                                DropdownItem::new("navigation", "Navigation"),
                            ])
                            .on_menu_select(|s: &mut St, k, _| s.selected = k.to_owned()),
                    )
                    .item(BreadcrumbItem::new("Button"))
                    .build(cx),
            )
            .child(
                Breadcrumb::new()
                    .key("bc-params")
                    .param("id", "42")
                    .item(BreadcrumbItem::new("Users"))
                    .item(BreadcrumbItem::new(":id").key("bc-id-link").href("/users/:id"))
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(St::default(), view, (720.0, 320.0));
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_no_duplicate_keys(h.runtime());
    assert!(h.overflow_warnings().is_empty());

    // Param substitution renders "42" inside clickable last link.
    let id_el = find_el(h.runtime(), "bc-id-link");
    assert_eq!(id_el.role, "link");
    assert!(
        h.elements().into_iter().any(|e| !e.exiting && e.text.as_deref() == Some("42")),
        "expected :id param substituted to 42"
    );

    // Click dropdown breadcrumb trigger and select "Navigation".
    press_hold_release(h.runtime_mut(), "bc-ov-dd", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(
        h.elements().into_iter().any(|e| !e.exiting && e.text.as_deref() == Some("Navigation")),
        "expected dropdown overlay item `Navigation` visible"
    );
    let nav_pos = h
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.text.as_deref() == Some("Navigation"))
        .map(|e| (e.rect[0] + e.rect[2] * 0.5, e.rect[1] + e.rect[3] * 0.5))
        .expect("Navigation menu item rect");
    h.runtime_mut().pointer_move(nav_pos.0, nav_pos.1);
    let _ = h.step(1.0 / 60.0);
    h.runtime_mut().pointer_down(nav_pos.0, nav_pos.1);
    let _ = h.step(1.0 / 60.0);
    h.runtime_mut().pointer_up(nav_pos.0, nav_pos.1);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_eq!(h.state().selected, "navigation");
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.animating());
}

#[test]
fn nav_pagination_switch_and_custom_size_changer_zero_overflow() {
    struct St {
        ctrl_page: usize,
        comp_size: usize,
    }
    let view = |st: &St, cx: &UiCtx| {
        let custom_sc = InputNumber::new("pg-t-sz", st.comp_size as f64)
            .width(100.0)
            .min(1.0)
            .precision(0)
            .on_change(|s: &mut St, v, _| s.comp_size = (v.round() as usize).max(1))
            .build(cx);
        col()
            .w(680.0)
            .padding(16.0)
            .gap(16.0)
            .child(Pagination::new("pg-t-basic", 1, 50).build(cx))
            .child(
                Pagination::new("pg-t-ctrl", st.ctrl_page, 50)
                    .on_change(|s: &mut St, p, _| s.ctrl_page = p)
                    .build(cx),
            )
            .child(
                Pagination::new("pg-t-comp", 3, 500)
                    .page_size(st.comp_size)
                    .show_size_changer(true)
                    .custom_size_changer(custom_sc)
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(St { ctrl_page: 3, comp_size: 10 }, view, (720.0, 320.0));
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_no_duplicate_keys(h.runtime());
    assert!(
        h.overflow_warnings().is_empty(),
        "pagination custom sizeChanger must not overflow: {:?}",
        h.overflow_warnings()
    );

    press_hold_release(h.runtime_mut(), "pg-t-basic/page-2", 2, 1.0 / 60.0);
    press_hold_release(h.runtime_mut(), "pg-t-ctrl/page-2", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_eq!(h.state().ctrl_page, 2);
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.animating());
}

#[test]
fn nav_steps_clickable_max_count_and_navigation_zero_overflow() {
    struct St {
        cur: usize,
    }
    let view = |st: &St, cx: &UiCtx| {
        let click_items = vec![
            StepItem::new("Step 1").content("This is a content."),
            StepItem::new("Step 2").content("This is a content."),
            StepItem::new("Step 3").content("This is a content."),
        ];
        let mc_items: Vec<StepItem> = (1..=7).map(|i| StepItem::new(format!("Step {i}"))).collect();
        let nav_items = vec![
            StepItem::new("Step 1").sub_title("00:00:05").status(StepStatus::Finish).content("This is a content."),
            StepItem::new("Step 2").sub_title("00:01:02").status(StepStatus::Process).content("This is a content."),
            StepItem::new("Step 3").sub_title("waiting for longlong time").status(StepStatus::Wait).content("This is a content."),
        ];
        col()
            .w(680.0)
            .padding(16.0)
            .gap(20.0)
            .child(
                Steps::new("st-click", st.cur, click_items)
                    .on_change(|s: &mut St, idx, _| s.cur = idx)
                    .build(cx),
            )
            .child(Steps::new("st-mc", 3, mc_items).max_count(5).build(cx))
            .child(
                Steps::new("st-nav", 0, nav_items)
                    .steps_style(StepsStyle::Navigation)
                    .small(true)
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(St { cur: 0 }, view, (720.0, 460.0));
    h.pump_until_idle(1.0 / 60.0, 60);
    assert_no_duplicate_keys(h.runtime());
    assert!(
        h.overflow_warnings().is_empty(),
        "Steps max_count and Navigation subtitle must wrap with zero overflow: {:?}",
        h.overflow_warnings()
    );

    click_key(h.runtime_mut(), "st-click/step-1");
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_eq!(h.state().cur, 1);
    click_key(h.runtime_mut(), "st-click/step-2");
    h.pump_until_idle(1.0 / 60.0, 120);
    assert_eq!(h.state().cur, 2);
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.animating());
}

#[test]
fn fb_alert_smooth_close_and_error_boundary() {
    struct St {
        open: bool,
        err: Option<String>,
    }
    let view = |st: &St, cx: &UiCtx| {
        col()
            .w(560.0)
            .padding(16.0)
            .gap(16.0)
            .child(
                Alert::new("Alert Message Text")
                    .key("al-t-sm")
                    .success()
                    .open(st.open)
                    .smooth_close(true)
                    .on_close(|s: &mut St, _| s.open = false)
                    .build(cx),
            )
            .child(
                AlertErrorBoundary::new(
                    "al-t-eb",
                    st.err.clone(),
                    row().child(
                        Button::new("Throw")
                            .key("al-t-throw")
                            .danger(true)
                            .on_press(|s: &mut St| s.err = Some("Simulated error".into()))
                            .build(cx),
                    ),
                )
                .on_reset(|s: &mut St, _| s.err = None)
                .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(St { open: true, err: None }, view, (640.0, 360.0));
    h.pump_until_idle(1.0 / 60.0, 40);
    let h_before = find_el(h.runtime(), "al-t-sm").rect[3];
    assert!(h_before >= 34.0);

    click_key(h.runtime_mut(), "al-t-sm-close");
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.state().open);
    let h_after = find_el(h.runtime(), "al-t-sm").rect[3];
    assert!(h_after < 2.0, "smooth_close Alert must collapse height, got {h_after}");

    click_key(h.runtime_mut(), "al-t-throw");
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(has_key(h.runtime(), "al-t-eb/error"));
    click_key(h.runtime_mut(), "al-t-eb/reset");
    h.pump_until_idle(1.0 / 60.0, 120);
    assert!(!has_key(h.runtime(), "al-t-eb/error"));
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.animating());
}

#[test]
fn fb_drawer_resizable_escape_rollback_and_multilevel_push() {
    struct St {
        open_rs: bool,
        rs_w: f32,
        open_p: bool,
        open_c: bool,
    }
    let view = |st: &St, cx: &UiCtx| {
        Drawer::new("drw-t-rs", st.open_rs, "Resizable", text("Resize me"))
            .size(st.rs_w)
            .resizable_range(200.0, 560.0)
            .focus_return("drw-t-open-rs")
            .on_resize(|s: &mut St, w, _| s.rs_w = w)
            .on_close(|s: &mut St, _| s.open_rs = false)
            .build(cx);

        Drawer::new(
            "drw-t-parent",
            st.open_p,
            "Parent",
            row().child(
                Button::new("Child")
                    .key("drw-t-open-c")
                    .on_press(|s: &mut St| s.open_c = true)
                    .build(cx),
            ),
        )
        .size(480.0)
        .closable(false)
        .pushed(st.open_c)
        .on_close(|s: &mut St, _| {
            s.open_p = false;
            s.open_c = false;
        })
        .build(cx);

        Drawer::new("drw-t-child", st.open_c, "Child", text("Level 2"))
            .size(300.0)
            .closable(false)
            .parent_key("drw-t-parent")
            .on_close(|s: &mut St, _| s.open_c = false)
            .build(cx);

        row()
            .padding(16.0)
            .gap(12.0)
            .child(
                Button::new("Open Resizable")
                    .key("drw-t-open-rs")
                    .on_press(|s: &mut St| s.open_rs = true)
                    .build(cx),
            )
            .child(
                Button::new("Open Multi")
                    .key("drw-t-open-p")
                    .on_press(|s: &mut St| s.open_p = true)
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(
        St { open_rs: false, rs_w: 256.0, open_p: false, open_c: false },
        view,
        (960.0, 600.0),
    );
    h.pump_until_idle(1.0 / 60.0, 40);

    click_key(h.runtime_mut(), "drw-t-open-rs");
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(has_key(h.runtime(), "drw-t-rs"));
    let start_w = h.state().rs_w;

    // Escape mid-drag rolls back width to start_w without dismissing drawer.
    drag_and_cancel_with_escape(h.runtime_mut(), "drw-t-rs/resize-handle", (-80.0, 0.0), 6);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(
        (h.state().rs_w - start_w).abs() < 1.0,
        "Escape during resize drag must roll back width ({} vs {start_w})",
        h.state().rs_w
    );
    assert!(has_key(h.runtime(), "drw-t-rs"));

    // Escape when idle closes the drawer.
    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 60);
    assert!(!h.state().open_rs);

    // Multi-level drawer push offset.
    click_key(h.runtime_mut(), "drw-t-open-p");
    h.pump_until_idle(1.0 / 60.0, 60);
    let x_unpushed = h.presented("drw-t-parent").expect("parent presented").0[0];
    click_key(h.runtime_mut(), "drw-t-open-c");
    h.pump_until_idle(1.0 / 60.0, 60);
    let x_pushed = h.presented("drw-t-parent").expect("parent pushed").0[0];
    assert!(
        x_unpushed - x_pushed > 150.0,
        "child drawer must push parent left (~180px), got delta={}",
        x_unpushed - x_pushed
    );
    assert!(!h.animating());
}

#[test]
fn fb_message_offset_and_notification_progress_hover_pause() {
    #[derive(Default)]
    struct St {
        msg: MessageState,
        ntf: NotificationState,
    }
    let view = |st: &St, cx: &UiCtx| {
        st.msg.render(cx, |s: &mut St, id| s.msg.dismiss(id));
        st.ntf.render(cx, |s: &mut St, id| s.ntf.dismiss(id));
        row()
            .padding(16.0)
            .gap(10.0)
            .child(
                Button::new("Msg")
                    .key("fb-msg-btn")
                    .on_press_tx(|s: &mut St, tx| {
                        s.msg.push_or_update("m1", NoticeKind::Info, "Hello", 3.0, tx);
                    })
                    .build(cx),
            )
            .child(
                Button::new("Notif")
                    .key("fb-ntf-btn")
                    .on_press_tx(|s: &mut St, tx| {
                        s.ntf.open_entry(
                            NotificationSpec::new(NoticeKind::Success, "Title", "Body")
                                .duration(4.0)
                                .show_progress(true)
                                .pause_on_hover(true),
                            tx,
                        );
                    })
                    .build(cx),
            )
    };
    let mut h = RuneTestHarness::new(St::default(), view, (800.0, 500.0));
    h.pump_until_idle(1.0 / 60.0, 40);

    click_key(h.runtime_mut(), "fb-msg-btn");
    h.pump_until_idle(1.0 / 60.0, 40);
    let msg_stack = find_el(h.runtime(), "antd-message-stack");
    assert!(
        (msg_stack.rect[1] - 8.0).abs() <= 1.0,
        "Message stack top offset must match official DEFAULT_OFFSET=8, got {}",
        msg_stack.rect[1]
    );

    click_key(h.runtime_mut(), "fb-ntf-btn");
    h.pump_until_idle(1.0 / 60.0, 40);
    let prog = find_el(h.runtime(), "antd-notif-prog-1");
    assert!(
        (prog.rect[3] - 2.0).abs() <= 0.5,
        "Notification progress bar height must be 2px, got {}",
        prog.rect[3]
    );
    let (nx, ny) = key_center(h.runtime(), "antd-notif-1");
    h.runtime_mut().pointer_move(nx, ny);
    let _ = h.step(1.0 / 60.0);
    assert!(h.state().ntf.is_hovered(1), "hovering notification must mark paused");
    assert_no_sticky_mouse_focus(h.runtime());
}

#[test]
fn fb_popconfirm_flips_arrow_near_top_edge_and_dismisses_on_escape() {
    let view = |_: &(), cx: &UiCtx| {
        row().padding(12.0).child(
            Popconfirm::uncontrolled(
                "pc-top-edge",
                "Delete the task",
                Button::new("Delete").key("pc-top-btn").danger(true).build(cx),
            )
            .description("Are you sure to delete this task?")
            .placement(Placement::Top)
            .map_part(PopconfirmPart::Arrow, |e, _| e.key("pc-top-arrow"))
            .build(cx),
        )
    };
    let mut h = RuneTestHarness::new((), view, (640.0, 360.0));
    h.pump_until_idle(1.0 / 60.0, 30);

    press_hold_release(h.runtime_mut(), "pc-top-btn", 2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 40);
    let trig = find_el(h.runtime(), "pc-top-edge/trigger");
    let card = find_el(h.runtime(), "pc-top-edge/card");
    let arrow = find_el(h.runtime(), "pc-top-arrow");

    // Near top edge, anchored_fit flips the card BELOW the trigger, and the arrow must be at the TOP of the card.
    assert!(
        card.rect[1] >= trig.rect[1] + trig.rect[3] - 2.0,
        "card must flip below top-edge trigger: card={:?} trig={:?}",
        card.rect,
        trig.rect
    );
    let card_mid_y = card.rect[1] + card.rect[3] * 0.5;
    assert!(
        arrow.rect[1] < card_mid_y,
        "flipped Popconfirm arrow must sit at top of card pointing up at trigger: arrow={:?} card={:?}",
        arrow.rect,
        card.rect
    );

    send_key(h.runtime_mut(), Key::Escape);
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(!has_key(h.runtime(), "pc-top-edge/card"));
    assert_no_sticky_mouse_focus(h.runtime());
    assert!(!h.animating());
}

#[test]
fn fb_progress_result_skeleton_watermark_and_8way_matrix() {
    struct St {
        wm_modal: bool,
    }
    let view = |st: &St, cx: &UiCtx| {
        col()
            .w(720.0)
            .padding(16.0)
            .gap(16.0)
            .child(Progress::new(75.0).key("p-c").progress_type(ProgressType::Circle).size(120.0).build(cx))
            .child(
                ResultView::new(ResultStatus::NotFound404, "404")
                    .key("r-404")
                    .sub_title("Sorry, the page you visited does not exist.")
                    .extra(Button::new("Back Home").primary().build(cx))
                    .build(cx),
            )
            .child(Skeleton::new().key("sk-2").active(false).avatar(true).rows(2).build(cx))
            .child(
                Watermark::new("Ant Design", el())
                    .key("wm-t")
                    .inherit(true)
                    .build_scoped(cx, |wcx| {
                        Modal::new("wm-t-dlg", st.wm_modal, "Modal", el().w_full().h(120.0))
                            .on_cancel(|s: &mut St, _| s.wm_modal = false)
                            .build(wcx);
                        row().child(
                            Button::new("Open WM Modal")
                                .key("wm-t-open")
                                .on_press(|s: &mut St| s.wm_modal = true)
                                .build(wcx),
                        )
                    }),
            )
    };
    let mut h = RuneTestHarness::new(St { wm_modal: false }, view, (800.0, 900.0));
    h.pump_until_idle(1.0 / 60.0, 40);
    assert_no_duplicate_keys(h.runtime());
    assert!(has_key(h.runtime(), "p-c"));
    assert!(has_key(h.runtime(), "r-404"));
    assert!(has_key(h.runtime(), "sk-2"));

    // Portal watermark inheritance opens Modal with watermark stamps inside.
    click_key(h.runtime_mut(), "wm-t-open");
    h.pump_until_idle(1.0 / 60.0, 40);
    assert!(has_key(h.runtime(), "wm-t-dlg"));
    assert!(
        h.elements()
            .into_iter()
            .filter(|e| !e.exiting && e.text.as_deref() == Some("Ant Design"))
            .count()
            >= 12
    );

    // Verify 8-way Light/Dark x Standard/IdeDense x en-US/zh-CN matrix renders cleanly.
    let report = run_matrix(
        (760.0, 640.0),
        || (),
        |_, cx| {
            col()
                .w(680.0)
                .padding(12.0)
                .gap(12.0)
                .child(
                    Breadcrumb::new()
                        .key("mx-bc")
                        .item(BreadcrumbItem::new("Home").icon(&icons::HOME))
                        .item(BreadcrumbItem::new("Detail"))
                        .build(cx),
                )
                .child(Pagination::new("mx-pg", 2, 50).build(cx))
                .child(
                    Steps::new("mx-st", 1, vec![StepItem::new("One"), StepItem::new("Two")])
                        .build(cx),
                )
                .child(Alert::new("Notice").key("mx-al").info().show_icon(true).build(cx))
                .child(Progress::new(60.0).key("mx-pr").build(cx))
                .child(Skeleton::new().key("mx-sk").active(false).rows(2).build(cx))
        },
        |h, _variant| {
            h.pump_until_idle(1.0 / 60.0, 20);
            assert_no_duplicate_keys(h.runtime());
            assert!(h.overflow_warnings().is_empty());
        },
    );
    assert_eq!(report.variants.len(), 8);
}
