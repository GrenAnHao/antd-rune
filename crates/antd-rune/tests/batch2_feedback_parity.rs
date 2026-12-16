#![forbid(unsafe_code)]

//! Batch 2 headless interaction, motion, collision, drag, and parity tests covering Tasks 2.1
//! (`Tooltip`, `Popover`, `Popconfirm`), 2.2 (`Modal`, `Drawer`), and 2.3 (`Message`,
//! `Notification`, `Alert`, `Spin`, `Progress`, `ResultView`, `Skeleton`, `Watermark`).

use std::rc::Rc;

use antd_rune::data_display::popover::PopoverPart;
use antd_rune::data_display::tooltip::{TooltipGroup, TooltipPart};
use antd_rune::prelude::*;
use antd_rune::testing::RuneTestHarness;
use antd_rune::testing::drivers::{
    drag_and_cancel_with_escape_dt, drag_key, hover_bridge, key_center,
};
use rune::{App, AppSpec, Cx, El, Env, Key, KeyEvent, col, el, row, text};

fn rect_of_info(elements: &[rune::ElementInfo], key: &str) -> [f32; 4] {
    elements
        .iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("missing live element `{key}`"))
        .rect
}

fn any_elem<'a>(elements: &'a [rune::ElementInfo], key: &str) -> Option<&'a rune::ElementInfo> {
    elements.iter().find(|e| e.key.as_deref() == Some(key))
}

fn all_texts(elements: &[rune::ElementInfo]) -> String {
    elements.iter().filter_map(|e| e.text.as_deref()).collect::<Vec<_>>().join(" | ")
}

#[test]
fn task21_tooltip_shift_force_align_group_glide_disabled_and_parts() {
    #[derive(Default)]
    struct S {
        placement: Placement,
        shifted_up: bool,
    }

    let placements = [
        Placement::Top, Placement::TopLeft, Placement::TopRight,
        Placement::Bottom, Placement::BottomLeft, Placement::BottomRight,
        Placement::Left, Placement::LeftTop, Placement::LeftBottom,
        Placement::Right, Placement::RightTop, Placement::RightBottom,
    ];

    for pl in placements {
        let mut h = RuneTestHarness::new(
            S { placement: pl, shifted_up: false },
            |st, ui_cx| {
                col()
                    .w_full()
                    .h_full()
                    .justify_between()
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .child(
                                Tooltip::new(
                                    "edge-tip",
                                    "Edge collision clamping tooltip text across viewport bounds",
                                    Button::new("Corner").key("edge-btn").build(ui_cx),
                                )
                                .placement(st.placement)
                                .open(true)
                                .map_part(TooltipPart::Popup, |e, _| e.label("Custom Tip"))
                                .build(ui_cx),
                            )
                            .child(el().w(10.0).h(10.0)),
                    )
                    .child(
                        Tooltip::optional("dis-tip", None, Button::new("Muted").key("dis-btn").build(ui_cx))
                            .build(ui_cx),
                    )
            },
            (320.0, 220.0),
        );
        h.pump_rendered_frames(2, 0.016);
        let elems = h.elements();
        let tip = any_elem(&elems, "edge-tip/tip").expect("tooltip popup present");
        assert!(tip.rect[0] >= 0.0 && tip.rect[1] >= 0.0, "{pl:?}: clipped negative {:?}", tip.rect);
        assert!(tip.rect[0] + tip.rect[2] <= 320.5 && tip.rect[1] + tip.rect[3] <= 220.5, "{pl:?}: escaped viewport {:?}", tip.rect);
        assert!(tip.rect[2] >= 150.0 && tip.rect[2] <= 250.5, "{pl:?}: bubble width collapse {:?}", tip.rect);
        let tip_txt = elems.iter().find(|e| e.text.as_deref() == Some("Edge collision clamping tooltip text across viewport bounds")).expect("tooltip text element");
        assert!(tip_txt.rect[2] <= tip.rect[2] - 15.0 + 0.5, "{pl:?}: wrapped text must fit inside bubble ({:?} vs {:?})", tip_txt.rect, tip.rect);
        assert!(h.overflow_warnings().is_empty(), "{pl:?}: overflow: {:?}", h.overflow_warnings());
        assert!(any_elem(&elems, "dis-tip/tip").is_none(), "None title must suppress tooltip");
        h.assert_no_duplicate_keys();
    }

    let mut hg = RuneTestHarness::new(
        S { placement: Placement::Top, shifted_up: false },
        |st, ui_cx| {
            let grp = TooltipGroup::new("sh-grp").mouse_enter_delay(0.05).mouse_leave_delay(0.20);
            col()
                .w_full()
                .padding(32.0)
                .gap(16.0)
                .children(st.shifted_up.then(|| el().key("spacer").w_full().h(64.0)))
                .child(
                    row()
                        .gap(32.0)
                        .child(
                            grp.tooltip("g1", "Shared Tooltip A", Button::new("Btn A").key("btn-a").build(ui_cx))
                                .build(ui_cx),
                        )
                        .child(
                            grp.tooltip("g2", "Shared Tooltip B", Button::new("Btn B").key("btn-b").build(ui_cx))
                                .placement(Placement::Bottom)
                                .build(ui_cx),
                        ),
                )
                .child(
                    Tooltip::new("fa-tip", "Aligned", Button::new("ForceAlignTarget").key("fa-btn").build(ui_cx))
                        .open(true)
                        .placement(Placement::Top)
                        .build(ui_cx),
                )
        },
        (560.0, 360.0),
    );
    hg.pump_rendered_frames(2, 0.016);
    let y_before = rect_of_info(&hg.elements(), "fa-tip/tip")[1];
    hg.update_state(|st, _| st.shifted_up = true);
    hg.pump_rendered_frames(2, 0.016);
    let y_after = rect_of_info(&hg.elements(), "fa-tip/tip")[1];
    assert!(y_after > y_before + 48.0, "force-align must re-track y: {y_before} -> {y_after}");

    let (ax, ay) = key_center(hg.runtime(), "g1/trigger");
    hg.runtime_mut().pointer_move(ax, ay);
    hg.step(0.08);
    let rect_a = rect_of_info(&hg.elements(), "sh-grp/tip");
    assert!(all_texts(&hg.elements()).contains("Shared Tooltip A"));

    let (bx, by) = key_center(hg.runtime(), "g2/trigger");
    hg.runtime_mut().pointer_move(bx, by);
    hg.step(0.016);
    assert!(all_texts(&hg.elements()).contains("Shared Tooltip B"));
    hg.pump_secs(0.35, 0.016);
    let rect_b = rect_of_info(&hg.elements(), "sh-grp/tip");
    assert!(rect_b[0] > rect_a[0] + 16.0, "shared tooltip glide: {rect_a:?} -> {rect_b:?}");

    hg.runtime_mut().pointer_move(520.0, 320.0);
    hg.pump_secs(0.50, 0.016);
    assert!(hg.elements().iter().all(|e| e.key.as_deref() != Some("sh-grp/tip")));
    assert!(!hg.animating());
}

#[test]
fn task21_popover_hover_bridge_and_nested_hover_with_click() {
    #[derive(Default)]
    struct S {
        hovered: bool,
        clicked: bool,
    }

    let mut h = RuneTestHarness::new(
        S::default(),
        |st, ui_cx| {
            let inner = Popover::new(
                "hwc-clk",
                Button::new("Hover and click").key("hwc-btn").build(ui_cx),
                text("Click card content").key("hwc-clk-body"),
            )
            .title("Click title")
            .trigger_mode(PopoverTrigger::Click)
            .open(st.clicked)
            .on_open_change(|s: &mut S, next, _| {
                s.hovered = false;
                s.clicked = next;
            })
            .build(ui_cx);

            let outer = Popover::new("hwc-hov", inner, text("Hover card content").key("hwc-hov-body"))
                .title("Hover title")
                .trigger_mode(PopoverTrigger::Hover)
                .mouse_enter_delay(0.08)
                .mouse_leave_delay(0.10)
                .open(st.hovered)
                .on_open_change(|s: &mut S, next, _| {
                    s.hovered = next;
                    if next {
                        s.clicked = false;
                    }
                })
                .map_part(PopoverPart::Card, |e, _| e.label("Outer Hover Card"))
                .build(ui_cx);

            let pure_hov = Popover::new(
                "pure-hov",
                Button::new("Bridge Target").key("pure-btn").build(ui_cx),
                el().key("pure-body").w_full().h(36.0).child(text("Bridged")),
            )
            .title("Bridge Popover")
            .trigger_mode(PopoverTrigger::Hover)
            .mouse_enter_delay(0.08)
            .mouse_leave_delay(0.10)
            .placement(Placement::Bottom)
            .build(ui_cx);

            col().padding(80.0).gap(32.0).child(outer).child(pure_hov)
        },
        (600.0, 480.0),
    );
    h.pump_rendered_frames(2, 0.016);

    hover_bridge(h.runtime_mut(), "pure-hov/trigger", "pure-hov/card", 8, 0.016);
    assert!(h.find("pure-hov/card").is_some(), "hover bridge must preserve card across gap");
    h.runtime_mut().pointer_move(580.0, 460.0);
    h.pump_secs(0.35, 0.016);
    assert!(h.find("pure-hov/card").is_none());

    let (hx, hy) = key_center(h.runtime(), "hwc-hov/trigger");
    h.runtime_mut().pointer_move(hx, hy);
    h.step(0.14);
    assert!(h.state().hovered && !h.state().clicked);
    assert!(h.find("hwc-hov/card").is_some());

    h.click_key("hwc-clk/hit");
    h.step(0.05);
    assert!(h.state().clicked && !h.state().hovered);
    assert!(h.find("hwc-clk/card").is_some());
    assert!(h.find("hwc-hov/card").is_none());
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();
}

#[test]
fn task21_popconfirm_async_lifecycle_and_conditional_trigger() {
    #[derive(Default)]
    struct S {
        cond_direct: bool,
        cond_open: bool,
        confirmed: usize,
    }

    let mut h = RuneTestHarness::new(
        S { cond_direct: true, cond_open: false, confirmed: 0 },
        |st, ui_cx| {
            let async_pc = Popconfirm::uncontrolled(
                "pc-async",
                "Async Confirm",
                Button::new("Promise Trigger").key("pc-async-btn").build(ui_cx),
            )
            .description("Resolves after 0.35s")
            .async_confirm(0.35)
            .on_confirm(|s: &mut S, _| s.confirmed += 1)
            .map_part(PopconfirmPart::Card, |e, _| e.label("Async Confirm Card"))
            .build(ui_cx);

            let cond_pc = Popconfirm::new(
                "pc-cond",
                st.cond_open,
                "Delete task?",
                Button::new("Conditional").key("pc-cond-btn").build(ui_cx),
            )
            .on_open_change(|s: &mut S, next, _| {
                if next && s.cond_direct {
                    s.confirmed += 10;
                } else {
                    s.cond_open = next;
                }
            })
            .on_confirm(|s: &mut S, _| {
                s.confirmed += 1;
                s.cond_open = false;
            })
            .build(ui_cx);

            col().padding(80.0).gap(24.0).child(async_pc).child(cond_pc)
        },
        (520.0, 360.0),
    );
    h.pump_rendered_frames(2, 0.016);

    h.click_key("pc-cond-btn");
    assert_eq!(h.state().confirmed, 10);
    assert!(h.find("pc-cond/card").is_none());

    h.update_state(|s, _| s.cond_direct = false);
    h.click_key("pc-cond-btn");
    assert!(h.find("pc-cond/card").is_some());
    h.click_key("pc-cond/yes");
    h.pump_secs(0.30, 0.016);
    assert_eq!(h.state().confirmed, 11);

    h.click_key("pc-async-btn");
    h.step(0.05);
    assert!(h.find("pc-async/card").is_some());
    h.click_key("pc-async/yes");
    h.pump_secs(0.15, 0.016);
    assert!(h.find("pc-async/card").is_some(), "must stay open during async loading");
    h.pump_secs(0.45, 0.016);
    assert!(h.find("pc-async/card").is_none(), "must auto-close once promise settles");
    assert_eq!(h.state().confirmed, 12);
    assert!(!h.animating(), "settled Popconfirm must return to 0-FPS idle");
}

#[test]
fn task22_modal_draggable_mask_blur_footer_render_queue_and_exit_retention() {
    #[derive(Default)]
    struct S {
        open: bool,
        queue: ModalConfirmQueue,
        extra_clicks: usize,
    }

    let mut h = RuneTestHarness::new(
        S::default(),
        |st, ui_cx| {
            st.queue.render(|s: &mut S| &mut s.queue, ui_cx);

            Modal::new("dlg-drag", st.open, "Draggable Header", text("Modal body").key("dlg-body"))
                .centered(true)
                .mask_style(ModalMaskStyle::Blur(8.0))
                .draggable(true)
                .focus_return("open-mod-btn")
                .modal_render(|dlg, _| dlg.label("Wrapped By ModalRender"))
                .footer_render(|cancel_btn, ok_btn, cx| {
                    row()
                        .w_full()
                        .pt(12.0)
                        .gap(8.0)
                        .justify_end()
                        .child(
                            Button::new("Extra")
                                .key("dlg-extra-btn")
                                .on_press(|s: &mut S| s.extra_clicks += 1)
                                .build(cx),
                        )
                        .child(cancel_btn)
                        .child(ok_btn)
                })
                .on_cancel(|s: &mut S, _| s.open = false)
                .on_ok(|s: &mut S, _| s.open = false)
                .map_part(ModalPart::Dialog, |e, _| e)
                .build(ui_cx);

            col()
                .padding(32.0)
                .gap(12.0)
                .child(
                    Button::new("Open Draggable Modal")
                        .key("open-mod-btn")
                        .on_press(|s: &mut S| s.open = true)
                        .build(ui_cx),
                )
                .child(
                    Button::new("Stack Queue")
                        .key("open-q-btn")
                        .on_press(|s: &mut S| {
                            let id = s.queue.confirm("Step 1", "Body 1");
                            s.queue.update(id, |inst| inst.title = Slot::from("Step 1 Updated"));
                            s.queue.info("Step 2", "Body 2");
                        })
                        .build(ui_cx),
                )
        },
        (800.0, 600.0),
    );
    h.pump_rendered_frames(2, 0.016);

    // Open via keyboard first (Tab -> Enter) to verify focus_return after Escape dismiss
    h.runtime_mut().key(KeyEvent::from(Key::Tab));
    h.step(0.016);
    h.runtime_mut().key(KeyEvent::from(Key::Enter));
    h.pump_secs(0.30, 0.016);
    assert!(h.state().open && h.find("dlg-extra-btn").is_some());
    assert!(any_elem(&h.elements(), "dlg-drag/mask").is_some_and(|e| e.backdrop_blur > 0.0));
    h.runtime_mut().key(KeyEvent::from(Key::Escape));
    h.pump_secs(0.25, 0.016);
    assert!(!h.state().open);
    h.assert_focus_returned("open-mod-btn");

    // Reopen via click to verify footer extra button, 1:1 drag + Escape rollback + exit retention
    h.click_key("open-mod-btn");
    h.pump_secs(0.30, 0.016);
    h.click_key("dlg-extra-btn");
    assert_eq!(h.state().extra_clicks, 1);

    let rest_r = rect_of_info(&h.elements(), "dlg-drag");
    drag_key(h.runtime_mut(), "dlg-drag/title", (90.0, 40.0), 6);
    h.pump_rendered_frames(2, 0.016);
    let moved_r = rect_of_info(&h.elements(), "dlg-drag");
    assert!((moved_r[0] - (rest_r[0] + 90.0)).abs() <= 2.0, "moved={moved_r:?}, rest={rest_r:?}");
    assert!((moved_r[1] - (rest_r[1] + 40.0)).abs() <= 2.0, "moved={moved_r:?}, rest={rest_r:?}");

    drag_and_cancel_with_escape_dt(h.runtime_mut(), "dlg-drag/title", (-60.0, -30.0), 5, 0.016);
    h.pump_rendered_frames(2, 0.016);
    assert!(h.state().open, "Escape mid-drag must cancel drag without closing Modal");
    let rolled_r = rect_of_info(&h.elements(), "dlg-drag");
    assert!((rolled_r[0] - moved_r[0]).abs() <= 2.0, "Escape rollback failed: {rolled_r:?}");

    h.runtime_mut().key(KeyEvent::from(Key::Escape));
    h.step(0.05);
    assert!(!h.state().open);
    assert!(h.elements().iter().any(|e| e.key.as_deref() == Some("dlg-drag") && e.exiting));
    h.pump_secs(0.25, 0.016);
    assert!(any_elem(&h.elements(), "dlg-drag").is_none());

    h.click_key("open-q-btn");
    h.pump_secs(0.25, 0.016);
    assert!(all_texts(&h.elements()).contains("Step 1 Updated"));
    assert!(all_texts(&h.elements()).contains("Step 2"));
    assert_eq!(h.state().queue.len(), 2);
    h.update_state(|s, _| s.queue.destroy_all());
    h.pump_secs(0.25, 0.016);
    assert!(h.state().queue.is_empty());
    assert!(!all_texts(&h.elements()).contains("Step 1 Updated"));
}

#[test]
fn task22_drawer_resizable_escape_rollback_multilevel_push_render_in_current() {
    #[derive(Default)]
    struct S {
        open: bool,
        child_open: bool,
        local_open: bool,
        outer_clicks: usize,
        inner_clicks: usize,
        resized_to: Option<f32>,
    }

    let mut h = RuneTestHarness::new(
        S { open: true, ..S::default() },
        |st, ui_cx| {
            Drawer::new(
                "drw-parent",
                st.open,
                "Parent Drawer",
                col()
                    .gap(12.0)
                    .child(
                        Button::new("Open Child")
                            .key("drw-open-child")
                            .on_press(|s: &mut S| s.child_open = true)
                            .build(ui_cx),
                    )
                    .child(
                        Drawer::new("drw-child", st.child_open, "Child", text("Nested"))
                            .size(260.0)
                            .parent_key("drw-parent")
                            .on_close(|s: &mut S, _| s.child_open = false)
                            .build(ui_cx),
                    ),
            )
            .size(320.0)
            .resizable_range(220.0, 600.0)
            .focus_return("drw-opener")
            .on_resize(|s: &mut S, sz, _| s.resized_to = Some(sz))
            .on_close(|s: &mut S, _| s.open = false)
            .map_part(DrawerPart::Panel, |e, _| e)
            .build(ui_cx);

            col()
                .padding(24.0)
                .gap(16.0)
                .child(
                    row()
                        .gap(12.0)
                        .child(
                            Button::new("Opener")
                                .key("drw-opener")
                                .on_press(|s: &mut S| s.open = true)
                                .build(ui_cx),
                        )
                        .child(
                            Button::new("Outside Action")
                                .key("outside-btn")
                                .on_press(|s: &mut S| s.outer_clicks += 1)
                                .build(ui_cx),
                        ),
                )
                .child(
                    col()
                        .key("local-box")
                        .w(360.0)
                        .h(180.0)
                        .padding(16.0)
                        .clip_soft(0.0)
                        .child(
                            Button::new("Inside Action")
                                .key("inside-btn")
                                .on_press(|s: &mut S| s.inner_clicks += 1)
                                .build(ui_cx),
                        )
                        .child(
                            Drawer::new("drw-local", st.local_open, "Local", text("In container"))
                                .size(180.0)
                                .container_key("local-box")
                                .on_close(|s: &mut S, _| s.local_open = false)
                                .build(ui_cx),
                        ),
                )
        },
        (900.0, 640.0),
    );
    h.pump_secs(0.30, 0.016);

    let w0 = rect_of_info(&h.elements(), "drw-parent")[2];
    assert!((w0 - 320.0).abs() <= 1.5, "initial width={w0}");
    drag_key(h.runtime_mut(), "drw-parent/resize-handle", (-80.0, 0.0), 6);
    h.pump_rendered_frames(2, 0.016);
    let w1 = rect_of_info(&h.elements(), "drw-parent")[2];
    assert!((w1 - 400.0).abs() <= 2.5, "resized width expected ~400, got {w1}");

    drag_and_cancel_with_escape_dt(h.runtime_mut(), "drw-parent/resize-handle", (-100.0, 0.0), 5, 0.016);
    h.pump_rendered_frames(2, 0.016);
    assert!(h.state().open);
    let w_roll = rect_of_info(&h.elements(), "drw-parent")[2];
    assert!((w_roll - w1).abs() <= 2.5, "Escape must restore {w1}, got {w_roll}");

    let x_before = rect_of_info(&h.elements(), "drw-parent")[0];
    h.click_key("drw-open-child");
    h.pump_secs(0.35, 0.016);
    let x_pushed = rect_of_info(&h.elements(), "drw-parent")[0];
    assert!((x_before - x_pushed - 180.0).abs() <= 4.0, "push: {x_before} -> {x_pushed}");

    h.update_state(|s, _| {
        s.child_open = false;
        s.open = false;
        s.local_open = true;
    });
    h.step(0.05);
    assert!(h.elements().iter().any(|e| e.key.as_deref() == Some("drw-parent") && e.exiting));
    h.pump_secs(0.30, 0.016);

    let host_r = rect_of_info(&h.elements(), "local-box");
    let local_r = rect_of_info(&h.elements(), "drw-local");
    assert!(
        local_r[0] >= host_r[0] - 0.5 && local_r[0] + local_r[2] <= host_r[0] + host_r[2] + 0.5,
        "render-in-current must stay bounded inside host: host={host_r:?}, local={local_r:?}"
    );
    h.click_key("outside-btn");
    assert_eq!(h.state().outer_clicks, 1, "outer controls must stay interactive");
    h.click_key("inside-btn");
    assert_eq!(h.state().inner_clicks, 0, "inside-host control must stay inert under local scrim");
}

#[test]
fn task23_message_notification_stack_key_update_and_pause_on_hover() {
    struct S {
        msg: MessageState,
        ntf: NotificationState,
        action_clicks: usize,
        store: WidgetStore,
    }

    fn view(s: &S, cx: &mut Cx<S>) -> El {
        let theme = ConfigProvider::new().resolve().with_viewport(cx.window_size().0);
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::new(HeadlessHost::new()));
        s.msg.render(&ui_cx, |st: &mut S, id| st.msg.dismiss(id));
        s.ntf.render(&ui_cx, |st: &mut S, id| st.ntf.dismiss(id));
        AntApp::new(
            col()
                .padding(16.0)
                .gap(8.0)
                .child(
                    Button::new("Fire")
                        .key("fire-btn")
                        .on_press_tx(|st: &mut S, tx| {
                            st.msg.push_or_update("job", NoticeKind::Loading, "Job running", 0.0, tx);
                            let act = Slot::render(|bcx| {
                                Button::new("Act")
                                    .key("ntf-btn-act")
                                    .on_press(|sub: &mut S| sub.action_clicks += 1)
                                    .build(bcx)
                            });
                            st.ntf.open_entry(
                                NotificationSpec::new(NoticeKind::Success, "Progress Notice", "Hover pauses")
                                    .key("p-ntf")
                                    .duration(2.0)
                                    .show_progress(true)
                                    .pause_on_hover(true)
                                    .actions(act),
                                tx,
                            );
                        })
                        .build(&ui_cx),
                )
                .child(
                    Button::new("Stack")
                        .key("stk-btn")
                        .on_press_tx(|st: &mut S, tx| {
                            st.msg.set_stack(true, 2);
                            for i in 1..=4 {
                                st.msg.push_timed(NoticeKind::Info, format!("M{i}"), tx);
                            }
                            st.ntf.set_stack(true, 2);
                            for i in 1..=3 {
                                st.ntf.open_placed(
                                    NoticeKind::Info,
                                    NotificationPlacement::BottomLeft,
                                    format!("N{i}"),
                                    "Body",
                                    0.0,
                                    tx,
                                );
                            }
                        })
                        .build(&ui_cx),
                ),
        )
        .build(&ui_cx)
    }

    let app = App::new(AppSpec {
        poll: Some(|st: &mut S, now, tx| {
            let a = st.msg.tick(now, tx);
            let b = st.ntf.tick(now, tx);
            a || b
        }),
        ..AppSpec::new(
            "notice-test",
            (900.0, 640.0),
            || S {
                msg: MessageState::default(),
                ntf: NotificationState::default(),
                action_clicks: 0,
                store: WidgetStore::new(),
            },
            view,
        )
    });
    let mut rt = app.headless_runtime((900.0, 640.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let (fx, fy) = key_center(&rt, "fire-btn");
    rt.pointer_down(fx, fy);
    rt.pointer_up(fx, fy);
    rt.frame(0.016);
    let msg_id = rt.state.msg.items[0].id;
    let ntf_id = rt.state.ntf.items[0].id;
    let ntf_key = format!("antd-notif-{ntf_id}");

    for _ in 0..8 {
        rt.frame(0.06);
    }
    let (nx, ny) = key_center(&rt, &ntf_key);
    rt.pointer_move(nx, ny);
    rt.frame(0.05);
    assert!(rt.state.ntf.is_hovered(ntf_id));
    for _ in 0..40 {
        rt.frame(0.10);
    }
    assert_eq!(rt.state.ntf.items.len(), 1, "pauseOnHover must freeze expiry");
    assert!(rt.next_wake().is_none(), "paused notification must settle with 0-FPS idle");

    let (bx, by) = key_center(&rt, "ntf-btn-act");
    rt.pointer_down(bx, by);
    rt.pointer_up(bx, by);
    rt.frame(0.016);
    assert_eq!(rt.state.action_clicks, 1);

    rt.pointer_move(10.0, 10.0);
    for _ in 0..35 {
        rt.frame(0.08);
    }
    assert!(rt.state.ntf.items.is_empty(), "notification must resume and expire cleanly");

    rt.update(|st, tx| st.msg.push_or_update("job", NoticeKind::Success, "Done!", 2.0, tx));
    rt.frame(0.016);
    assert_eq!(rt.state.msg.items[0].id, msg_id);
    assert_eq!(rt.state.msg.items[0].content, "Done!");

    let (sx, sy) = key_center(&rt, "stk-btn");
    rt.pointer_down(sx, sy);
    rt.pointer_up(sx, sy);
    rt.frame(0.016);
    assert!(any_elem(&rt.elements(), "antd-msg-stack-badge").is_some());
}

#[test]
fn task23_alert_spin_delay_progress_result_skeleton_watermark_parity() {
    #[derive(Default)]
    struct S {
        alert_open: bool,
        spin_on: bool,
        err: Option<String>,
        wm_modal: bool,
        wm_clicks: usize,
    }

    let mut h = RuneTestHarness::new(
        S { alert_open: true, ..S::default() },
        |st, ui_cx| {
            let alert = Alert::new("Smooth Close Alert")
                .key("al-smooth")
                .open(st.alert_open)
                .smooth_close(true)
                .first_line_aligned(true)
                .on_close(|s: &mut S, _| s.alert_open = false)
                .build(ui_cx);

            let loop_b = Alert::loop_banner("al-loop", vec!["Msg 1".into(), "Msg 2".into()], 0.20)
                .build(ui_cx);

            let eb = AlertErrorBoundary::new(
                "eb",
                st.err.clone(),
                Button::new("Throw")
                    .key("eb-throw")
                    .on_press(|s: &mut S| s.err = Some("Boom".into()))
                    .build(ui_cx),
            )
            .on_reset(|s: &mut S, _| s.err = None)
            .build(ui_cx);

            let sp = Spin::new()
                .key("sp-delay").spinning(st.spin_on).delay(400).tip("DelayedTip")
                .content(el().key("sp-inner").w(180.0).h(48.0).child(text("Wrapped")))
                .build(ui_cx);

            let prog = Progress::new(80.0)
                .key("prog-seg").success_percent(30.0).segments(vec![(50.0, hex(0x1677FF))])
                .steps(4).stroke_linecap(ProgressLineCap::Butt)
                .info_position(ProgressPercentAlign::Start, ProgressPercentType::Outer)
                .line_size(240.0, 12.0).build(ui_cx);

            let skel = Skeleton::new().key("skel-act").active(true).build(ui_cx);
            let res_404 = ResultView::new(ResultStatus::NotFound404, "404").key("res-404").build(ui_cx);
            let res_custom = ResultView::new(ResultStatus::Info, "Custom")
                .key("res-cust").icon_source(&antd_rune::icons::SMILE).build(ui_cx);

            let wm = Watermark::brand_logo(120.0, 30.0, el()).key("wm-root").inherit(true).build_scoped(ui_cx, |wcx| {
                Modal::new("wm-dlg", st.wm_modal, "Scoped WM", text("Inside WM"))
                    .on_cancel(|s: &mut S, _| s.wm_modal = false).build(wcx);
                Button::new("Under WM").key("wm-under").on_press(|s: &mut S| s.wm_clicks += 1).build(wcx)
            });

            col().w(640.0).padding(16.0).gap(8.0)
                .child(alert).child(loop_b).child(eb).child(sp).child(prog)
                .child(skel).child(res_404).child(res_custom).child(wm)
        },
        (800.0, 1200.0),
    );
    h.pump_rendered_frames(2, 0.016);

    assert!(all_texts(&h.elements()).contains("Msg 1"));
    h.pump_secs(0.24, 0.016);
    assert!(all_texts(&h.elements()).contains("Msg 2"), "loop_banner must advance Msg 1 -> Msg 2");

    assert!(any_elem(&h.elements(), "sp-delay/container").is_some());
    assert!(any_elem(&h.elements(), "sp-delay/veil").is_some());
    assert!(any_elem(&h.elements(), "sp-delay/section").is_some());
    assert!(!all_texts(&h.elements()).contains("DelayedTip"));

    h.update_state(|s, _| s.spin_on = true);
    h.pump_secs(0.18, 0.016);
    assert!(!all_texts(&h.elements()).contains("DelayedTip"), "delay must hold before 400ms");
    h.update_state(|s, _| s.spin_on = false);
    h.pump_secs(0.35, 0.016);
    assert!(!all_texts(&h.elements()).contains("DelayedTip"), "early cancel must suppress");

    h.update_state(|s, _| s.spin_on = true);
    h.pump_secs(0.55, 0.016);
    assert!(all_texts(&h.elements()).contains("DelayedTip"), "spinner must show after 400ms");
    h.update_state(|s, _| s.spin_on = false);
    h.pump_secs(0.35, 0.016);

    let h_open = rect_of_info(&h.elements(), "al-smooth")[3];
    assert!(h_open > 20.0);
    h.click_key("al-smooth-close");
    h.pump_secs(0.35, 0.016);
    let h_closed = rect_of_info(&h.elements(), "al-smooth")[3];
    assert!(h_closed < 0.5, "smooth_close must collapse height to ~0: {h_closed}");

    h.click_key("eb-throw");
    assert!(all_texts(&h.elements()).contains("Boom"));
    h.click_key("eb/reset");
    assert!(!all_texts(&h.elements()).contains("Boom"));

    h.click_key("wm-under");
    assert_eq!(h.state().wm_clicks, 1);
    h.update_state(|s, _| s.wm_modal = true);
    h.pump_secs(0.25, 0.016);
    assert!(any_elem(&h.elements(), "wm-dlg").is_some());
    h.update_state(|s, _| s.wm_modal = false);
    h.pump_secs(0.25, 0.016);

    h.set_motion(false);
    h.pump_secs(0.05, 0.016);
    assert!(!h.animating(), "reduced motion must settle shimmer/loop animations to 0-FPS idle");
}
