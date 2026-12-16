//! Part 5 of Feedback & Other doc pages: extra Parity demos for `alert`, `drawer`, `message`,
//! `modal`, and `notification`.

use antd_rune::prelude::*;
use rune::{TextEdit, col, row, text};

use crate::code_box::CodeBoxSpec;
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct Part5State {
    smooth_open: bool,
    boundary_err: Option<String>,
    drw_basic_open: bool,
    drw_resize_open: bool,
    drw_resize_px: f32,
    drw_resize_place: DrawerPlacement,
    drw_cur_open: bool,
    drw_form_open: bool,
    drw_parent_open: bool,
    drw_child_open: bool,
    form_name: TextEdit,
    form_url: TextEdit,
    msg_stack_enabled: bool,
    msg_stack_threshold: usize,
    msg_seq: usize,
    mod_mask_mode: Option<u8>, // 0 dimmed, 1 blur, 2 none
    mod_ftr_open: bool,
    mod_drag_open: bool,
    mod_locale_open: bool,
    mod_btn_props_open: bool,
    mod_queue: ModalConfirmQueue,
    ntf_stack_enabled: bool,
    ntf_stack_threshold: usize,
}

impl Part5State {
    fn read(cx: &UiCtx) -> Self {
        let mut s: Self = read_doc(cx, "p5");
        if s.drw_resize_px < 180.0 {
            s.drw_resize_px = 256.0;
        }
        if s.msg_stack_threshold == 0 {
            s.msg_stack_threshold = 3;
        }
        if s.ntf_stack_threshold == 0 {
            s.ntf_stack_threshold = 3;
        }
        s
    }
}

pub(super) fn alert_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part5State::read(cx);
    let smooth_vis = !st.smooth_open;

    let d_basic = Alert::new("Success Text").success().build(cx);
    let d_icon = col()
        .gap(10.0)
        .child(Alert::new("Informational Notes").info().show_icon(true).build(cx))
        .child(
            Alert::new("Success Tips")
                .success()
                .show_icon(true)
                .description("Detailed description and advice about successful copywriting.")
                .build(cx),
        );
    let d_loop = col()
        .gap(10.0)
        .child(
            Alert::loop_banner(
                "al-loop-cyc",
                vec![
                    "Notice 1: Cluster nodes synced cleanly to Ant Design Rune.".into(),
                    "Notice 2: GPU transition loop keeps idle frames at 0 FPS.".into(),
                    "Notice 3: Hover banner at any time to pause rotation.".into(),
                ],
                2.5,
            )
            .build(cx),
        )
        .child(
            Alert::new("I can be a marquee loop banner, pausing cleanly while pointer hovers.")
                .key("al-loop-marq")
                .banner(true)
                .marquee(true)
                .build(cx),
        );

    let d_smooth = col()
        .gap(12.0)
        .child(
            Alert::new("Alert Message Text")
                .key("al-smooth-demo")
                .success()
                .open(smooth_vis)
                .smooth_close(true)
                .on_close(|g: &mut GalleryState, _| {
                    mutate_doc::<Part5State>(g, "alert", "p5", |d| d.smooth_open = true);
                })
                .build(cx),
        )
        .child(text("click the close button to see the effect").font(theme.font_base()).color(theme.color_text))
        .child(
            row().child(
                Switch::new("al-smooth-sw", smooth_vis)
                    .label("Alert visibility")
                    .disabled(smooth_vis)
                    .on_change(|g: &mut GalleryState| {
                        mutate_doc::<Part5State>(g, "alert", "p5", |d| d.smooth_open = !d.smooth_open);
                    })
                    .build(cx),
            ),
        );

    let d_err_boundary = AlertErrorBoundary::new(
        "al-err-bnd",
        st.boundary_err,
        Button::new("Click to throw an error")
            .key("al-throw-btn")
            .danger(true)
            .on_press(|g: &mut GalleryState| {
                mutate_doc::<Part5State>(g, "alert", "p5", |d| {
                    d.boundary_err = Some("Error: An Uncaught Error simulated in demo".into());
                });
            })
            .build(cx),
    )
    .on_reset(|g: &mut GalleryState, _| {
        mutate_doc::<Part5State>(g, "alert", "p5", |d| d.boundary_err = None);
    })
    .build(cx);

    let d_align = col()
        .w(360.0)
        .gap(10.0)
        .child(
            Alert::new("Long alert title wraps to multiple lines when the alert container is narrow enough.")
                .key("al-align-1")
                .info()
                .show_icon(true)
                .closable(true)
                .first_line_aligned(true)
                .build(cx),
        )
        .child(
            Alert::new("Long alert title wraps to multiple lines when the alert container is narrow enough.")
                .key("al-align-2")
                .success()
                .show_icon(true)
                .closable(true)
                .first_line_aligned(true)
                .action(Button::new("Action").key("al-align-act").size(ComponentSize::Small).text_btn().build(cx))
                .build(cx),
        );

    vec![
        CodeBoxSpec::new("alert-basic", "基本提示", "最简单的用法，适用于简短的警告提示。", "Alert::new(\"Success Text\").success().build(cx)", d_basic),
        CodeBoxSpec::new("alert-icon", "带图标展示", "可口的图标让信息类型更加醒目。", "Alert::new(\"Informational Notes\").info().show_icon(true).build(cx)", d_icon),
        CodeBoxSpec::new("alert-loop-banner", "轮播与跑马灯公告", "支持多条消息定时轮播或横幅跑马灯，鼠标悬停自动暂停。", "Alert::loop_banner(\"id\", items, 2.5).build(cx)", d_loop),
        CodeBoxSpec::new("alert-smooth-closed", "平滑关闭与恢复", "通过 smooth_close(true) 保持固定树深，关闭时高度平滑归零裁切。", "Alert::new(\"Text\").smooth_close(true).open(visible).build(cx)", d_smooth),
        CodeBoxSpec::new("alert-error-boundary", "错误边界捕获 (ErrorBoundary)", "捕获异常态并渲染带 Reset 操作的 Error Alert。", "AlertErrorBoundary::new(\"eb\", err, child).on_reset(...).build(cx)", d_err_boundary),
        CodeBoxSpec::new("alert-custom-title-alignment", "多行标题首行对齐", "多行文本自动换行时图标、Action 与关闭按钮保持首行齐平。", "Alert::new(long_title).first_line_aligned(true).build(cx)", d_align),
    ]
}

pub(super) fn drawer_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part5State::read(cx);

    let d_basic = row().child(
        Button::new("Open")
            .key("drw-basic-btn")
            .primary()
            .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_basic_open = true))
            .build(cx),
    );

    let d_extra_box = row()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Open Drawer with Extra Actions")
                .key("drw-extra-btn")
                .on_press(|g: &mut GalleryState| g.drawer_open = true)
                .build(cx),
        )
        .child(text("展示头部右上角 Cancel / OK 操作按钮。").font(theme.font_sm()).color(theme.color_text_secondary));

    Drawer::new(
        "drw-basic-panel",
        st.drw_basic_open,
        "Basic Drawer",
        col()
            .gap(12.0)
            .child(text("Some contents...").font(theme.font_base()).color(theme.color_text))
            .child(text("Some contents...").font(theme.font_base()).color(theme.color_text))
            .child(text("Some contents...").font(theme.font_base()).color(theme.color_text)),
    )
    .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_basic_open = false))
    .build(cx);

    let pl_key = match st.drw_resize_place {
        DrawerPlacement::Top => "top",
        DrawerPlacement::Left => "left",
        DrawerPlacement::Bottom => "bottom",
        DrawerPlacement::Right => "right",
    };
    let d_resize = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    RadioGroup::new(
                        "drw-rs-rg",
                        vec![
                            ChoiceOption::new("top", "top"),
                            ChoiceOption::new("right", "right"),
                            ChoiceOption::new("bottom", "bottom"),
                            ChoiceOption::new("left", "left"),
                        ],
                        pl_key,
                    )
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_doc::<Part5State>(g, "drawer", "p5", |d| {
                            d.drw_resize_px = 256.0;
                            d.drw_resize_place = match v {
                                "top" => DrawerPlacement::Top,
                                "left" => DrawerPlacement::Left,
                                "bottom" => DrawerPlacement::Bottom,
                                _ => DrawerPlacement::Right,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(
                    Button::new("Open Drawer")
                        .key("drw-rs-open")
                        .primary()
                        .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_resize_open = true))
                        .build(cx),
                ),
        )
        .child(text(format!("Current size: {:.0}px", st.drw_resize_px)).font(theme.font_base()).color(theme.color_text));

    Drawer::new(
        "drw-rs-panel",
        st.drw_resize_open,
        "Resizable Drawer",
        col()
            .gap(12.0)
            .child(text("Drag the edge to resize the drawer").font(theme.font_base()).color(theme.color_text).wrap())
            .child(text(format!("Current size: {:.0}px", st.drw_resize_px)).font(theme.font_base()).color(theme.color_text)),
    )
    .placement(st.drw_resize_place)
    .size(st.drw_resize_px)
    .resizable_range(200.0, 640.0)
    .on_resize(|g: &mut GalleryState, sz, _| {
        mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_resize_px = sz);
    })
    .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_resize_open = false))
    .build(cx);

    let d_current = col()
        .key("drw-cur-host")
        .w_full()
        .h(200.0)
        .padding(24.0)
        .gap(12.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_fill_alter)
        .border(1.0, theme.color_border_secondary)
        .clip_soft(0.0)
        .child(text("Render in this container (render_in_current = true)").font(theme.font_base()).color(theme.color_text))
        .child(
            row().child(
                Button::new("Open Local Drawer")
                    .key("drw-cur-open")
                    .primary()
                    .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_cur_open = true))
                    .build(cx),
            ),
        )
        .child(
            Drawer::new(
                "drw-cur-panel",
                st.drw_cur_open,
                "Local Drawer",
                text("Scoped inside drw-cur-host without blocking the outer page.").font(theme.font_base()).color(theme.color_text).wrap(),
            )
            .size(220.0)
            .container_key("drw-cur-host")
            .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_cur_open = false))
            .build(cx),
        );

    let d_form = row().child(
        Button::new("+ New account (Form in Drawer)")
            .key("drw-form-btn")
            .primary()
            .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_form_open = true))
            .build(cx),
    );

    Drawer::new(
        "drw-form-panel",
        st.drw_form_open,
        "Create a new account",
        col()
            .gap(12.0)
            .child(text("Name").font(theme.font_sm()).color(theme.color_text_secondary))
            .child(
                Input::new("drw-f-name", &st.form_name)
                    .placeholder("Please enter user name")
                    .build(cx),
            )
            .child(text("Url").font(theme.font_sm()).color(theme.color_text_secondary))
            .child(
                Input::new("drw-f-url", &st.form_url)
                    .placeholder("https://example.com")
                    .build(cx),
            ),
    )
    .size(560.0)
    .extra(
        row()
            .gap(8.0)
            .child(Button::new("Cancel").key("drw-form-cancel").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_form_open = false)).build(cx))
            .child(Button::new("Submit").key("drw-form-ok").primary().on_press_tx(|g: &mut GalleryState, tx| { mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_form_open = false); g.feedback.message.push_timed(NoticeKind::Success, "Form submitted", tx); }).build(cx)),
    )
    .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_form_open = false))
    .build(cx);

    let d_multi = row().child(
        Button::new("Open drawer")
            .key("drw-ml-open")
            .primary()
            .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_parent_open = true))
            .build(cx),
    );

    Drawer::new(
        "drw-ml-parent",
        st.drw_parent_open,
        "Multi-level drawer",
        row().child(
            Button::new("Two-level drawer")
                .key("drw-ml-child-btn")
                .primary()
                .on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_child_open = true))
                .build(cx),
        ),
    )
    .size(520.0)
    .closable(false)
    .pushed(st.drw_child_open)
    .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| { d.drw_parent_open = false; d.drw_child_open = false; }))
    .build(cx);

    Drawer::new(
        "drw-ml-child",
        st.drw_child_open,
        "Two-level Drawer",
        text("This is two-level drawer").font(theme.font_base()).color(theme.color_text),
    )
    .size(320.0)
    .closable(false)
    .parent_key("drw-ml-parent")
    .on_close(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "drawer", "p5", |d| d.drw_child_open = false))
    .build(cx);

    vec![
        CodeBoxSpec::new("drw-basic", "基础抽屉", "基础右侧滑出抽屉。", "Drawer::new(\"drw\", open, \"Basic Drawer\", body).build(cx)", d_basic),
        CodeBoxSpec::new("drw-extra", "右上角附加操作按钮 (extra)", "通过 extra(El) 在抽屉标题栏右侧置入取消/提交操作区。", "Drawer::new(\"drw\", open, \"Title\", body).extra(actions).build(cx)", d_extra_box),
        CodeBoxSpec::new("drw-resizable", "边缘拖拽调整尺寸", "1:1 DragSession 边沿拖拽调宽/调高，拖动过程无滞后且 Escape 自动回退。", "Drawer::new(\"drw\", open, \"Title\", body).resizable_range(200.0, 640.0).on_resize(...).build(cx)", d_resize),
        CodeBoxSpec::new("drw-render-in-current", "渲染在当前容器内", "render_in_current + container_key 将抽屉挂载与模态作用域限制在局部容器。", "Drawer::new(\"drw\", open, \"Local\", body).container_key(\"host\").build(cx)", d_current),
        CodeBoxSpec::new("drw-form", "抽屉表单", "在抽屉内组织表单控件与右上角提交按钮。", "Drawer::new(\"drw\", open, \"Create account\", form).size(560.0).extra(actions).build(cx)", d_form),
        CodeBoxSpec::new("drw-multi-level", "多层抽屉推进", "打开二级抽屉时父抽屉自动平滑后退 180px。", "Drawer::new(\"child\", c_open, \"Two-level\", body).parent_key(\"parent\").build(cx)", d_multi),
    ]
}

pub(super) fn message_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part5State::read(cx);

    let d_stack = col()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Switch::new("msg-stk-sw", st.msg_stack_enabled)
                        .label("Stack enabled")
                        .on_change(|g: &mut GalleryState| {
                            let mut cfg = (false, 3);
                            mutate_doc::<Part5State>(g, "message", "p5", |d| {
                                d.msg_stack_enabled = !d.msg_stack_enabled;
                                cfg = (d.msg_stack_enabled, d.msg_stack_threshold);
                            });
                            g.feedback.message.set_stack(cfg.0, cfg.1);
                        })
                        .build(cx),
                )
                .child(text(format!("Stack threshold: {}", st.msg_stack_threshold)).font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("Push Stacked Message")
                        .key("msg-stk-push")
                        .primary()
                        .on_press_tx(|g: &mut GalleryState, tx| {
                            let mut n = 0;
                            let mut thresh = 3;
                            mutate_doc::<Part5State>(g, "message", "p5", |d| {
                                d.msg_seq += 1;
                                n = d.msg_seq;
                                thresh = d.msg_stack_threshold.max(3);
                            });
                            g.feedback.message.set_stack(true, thresh);
                            g.feedback.message.open_custom(
                                None,
                                NoticeKind::Info,
                                format!("Message #{n}: Hover stack to expand collapsed messages."),
                                0.0,
                                None,
                                MessageStyle::default(),
                                None,
                                tx,
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Clear Stack")
                        .key("msg-stk-clr")
                        .on_press(|g: &mut GalleryState| g.feedback.message.destroy_all())
                        .build(cx),
                ),
        );

    let d_then = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("Thenable Sequence (Step)")
                .key("msg-then-btn")
                .primary()
                .on_press_tx(|g: &mut GalleryState, tx| {
                    g.feedback.message.push_or_update("thenable-seq", NoticeKind::Loading, "Action in progress..", 0.0, tx);
                    g.feedback.message.push_timed_with_duration(NoticeKind::Success, "Loading finished", 2.0, tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Custom Icon & Style")
                .key("msg-style-btn")
                .on_press_tx(|g: &mut GalleryState, tx| {
                    g.feedback.message.open_custom(
                        Some("msg-custom-sty".into()),
                        NoticeKind::Success,
                        "Custom themed notification pill",
                        3.5,
                        Some(IconSource::from(&antd_rune::icons::SMILE)),
                        MessageStyle {
                            bg: Some(hex(0xF0F5FF)),
                            text_color: Some(hex(0x1D39C4)),
                            border: Some((1.0, hex(0xADC6FF))),
                            top_offset: None,
                        },
                        None,
                        tx,
                    );
                })
                .build(cx),
        );

    vec![
        CodeBoxSpec::new("msg-stack", "消息折叠堆叠 (stack)", "超出阈值自动折叠并展示 +N 计数，悬停平滑展开。", "st.feedback.message.set_stack(true, 3);", d_stack),
        CodeBoxSpec::new("msg-thenable", "链式进度与自定义样式", "支持同 key 原地切换、IconSource 自定义图标与 MessageStyle 背景/文字/边框覆盖。", "st.feedback.message.open_custom(..., custom_icon, style, None, tx);", d_then),
    ]
}

pub(super) fn modal_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part5State::read(cx);

    for (idx, item) in st.mod_queue.items.iter().enumerate() {
        let item_id = item.id;
        let q_mask = if idx == 0 {
            ModalMaskStyle::Dimmed
        } else {
            ModalMaskStyle::None
        };
        let body = col()
            .gap(8.0)
            .child(
                text(item.content.search_text().unwrap_or_default().to_owned())
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .wrap(),
            )
            .child(
                Button::new("Click to destroy all")
                    .key(format!("mod-q-da-{item_id}"))
                    .size(ComponentSize::Small)
                    .danger(true)
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_queue.destroy_all());
                    })
                    .build(cx),
            );
        Modal::method(
            item.kind,
            format!("mod-doc-q-{item_id}"),
            true,
            item.title.clone(),
            body,
        )
        .mask_style(q_mask)
        .on_ok(move |g: &mut GalleryState, _| {
            mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_queue.destroy(item_id));
        })
        .on_cancel(move |g: &mut GalleryState, _| {
            mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_queue.destroy(item_id));
        })
        .build(cx);
    }

    let d_mask = row()
        .flex_wrap()
        .gap(8.0)
        .child(Button::new("Blur Mask").key("mod-m-blur").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_mask_mode = Some(1))).build(cx))
        .child(Button::new("Dimmed Mask").key("mod-m-dim").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_mask_mode = Some(0))).build(cx))
        .child(Button::new("No Mask").key("mod-m-none").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_mask_mode = Some(2))).build(cx));

    if let Some(m_mode) = st.mod_mask_mode {
        let style = match m_mode {
            1 => ModalMaskStyle::Blur(8.0),
            2 => ModalMaskStyle::None,
            _ => ModalMaskStyle::Dimmed,
        };
        Modal::new("mod-mask-dlg", true, "Mask Variant", text("Frosted Blur / Dimmed / Transparent mask showcase.").font(theme.font_base()).color(theme.color_text))
            .mask_style(style)
            .on_ok(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_mask_mode = None))
            .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_mask_mode = None))
            .build(cx);
    }

    let d_extras = row()
        .flex_wrap()
        .gap(8.0)
        .child(Button::new("footerRender").key("mod-ftr-r-btn").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_ftr_open = true)).build(cx))
        .child(Button::new("Draggable (modalRender)").key("mod-drag-btn").primary().on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_drag_open = true)).build(cx))
        .child(Button::new("Button Props (Disabled)").key("mod-bp-btn").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_btn_props_open = true)).build(cx))
        .child(Button::new("Custom Locale").key("mod-loc-btn").on_press(|g: &mut GalleryState| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_locale_open = true)).build(cx));

    let d_queue = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("Push Manual Update Modal")
                .key("mod-q-manual")
                .on_press(|g: &mut GalleryState| {
                    mutate_doc::<Part5State>(g, "modal", "p5", |d| {
                        let id = d.mod_queue.success("This is a notification message", "Manual modal #1 opened in queue.");
                        d.mod_queue.update(id, |inst| {
                            inst.content = Slot::from("Updated via ModalConfirmQueue::update() in-place.");
                        });
                    });
                })
                .build(cx),
        )
        .child(
            Button::new("Stack 3 Confirms (confirm-router)")
                .key("mod-q-stack")
                .primary()
                .on_press(|g: &mut GalleryState| {
                    mutate_doc::<Part5State>(g, "modal", "p5", |d| {
                        for i in 1..=3 {
                            d.mod_queue.confirm(format!("Confirm #{i}"), format!("Queued confirm step {i} of 3."));
                        }
                    });
                })
                .build(cx),
        );

    Modal::new("mod-ftr-r-dlg", st.mod_ftr_open, "Custom footerRender", text("Custom button inserted alongside built-in CancelBtn & OkBtn.").font(theme.font_base()).color(theme.color_text))
        .footer_render(|cancel_btn, ok_btn, cx| {
            row()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .justify_end()
                .child(Button::new("Custom Button").key("mod-ftr-ext").on_press_tx(|g: &mut GalleryState, tx| g.feedback.message.push_timed(NoticeKind::Info, "Custom footer action", tx)).build(cx))
                .child(cancel_btn)
                .child(ok_btn)
        })
        .on_ok(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_ftr_open = false))
        .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_ftr_open = false))
        .build(cx);

    Modal::new("mod-drag-dlg", st.mod_drag_open, "Draggable Modal", text("Drag the title bar inside viewport bounds. Press Escape during drag to roll back.").font(theme.font_base()).color(theme.color_text).wrap())
        .draggable(true)
        .modal_render(|dlg, _| dlg)
        .on_ok(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_drag_open = false))
        .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_drag_open = false))
        .build(cx);

    Modal::new("mod-bp-dlg", st.mod_btn_props_open, "Disabled Action Buttons", text("Demonstrates ok_disabled(true) and cancel_disabled(false).").font(theme.font_base()).color(theme.color_text))
        .ok_disabled(true)
        .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_btn_props_open = false))
        .build(cx);

    Modal::new("mod-loc-dlg", st.mod_locale_open, "Locale Labels", text("Bla bla ...").font(theme.font_base()).color(theme.color_text))
        .ok_text("确认")
        .cancel_text("取消")
        .on_ok(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_locale_open = false))
        .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part5State>(g, "modal", "p5", |d| d.mod_locale_open = false))
        .build(cx);

    vec![
        CodeBoxSpec::new("modal-mask", "遮罩风格 (Dimmed / Blur / None)", "支持毛玻璃 backdrop_blur 遮罩、半透明暗化与无遮罩三种模式。", "Modal::new(\"m\", open, \"Title\", body).mask_style(ModalMaskStyle::Blur(8.0)).build(cx)", d_mask),
        CodeBoxSpec::new("modal-render", "可拖拽头部、footerRender、按钮属性与多语言", "标题栏 1:1 视口内拖拽（Escape 回退）、footer_render(cancel, ok) 扩充按钮及按钮禁用/文案覆盖。", "Modal::new(\"m\", open, \"Draggable\", body).draggable(true).footer_render(|c, o, cx| ...).build(cx)", d_extras),
        CodeBoxSpec::new("modal-queue", "命令式确认堆栈、原地更新与全部销毁", "ModalConfirmQueue 支持多确认窗堆叠、update 原地更新与 destroy_all 一键清空。", "queue.confirm(\"Confirm\", \"Body\"); queue.destroy_all();", d_queue),
    ]
}

pub(super) fn notification_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part5State::read(cx);

    let d_btn_icon = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("With Action Button")
                .key("ntf-with-btn")
                .primary()
                .on_press_tx(|g: &mut GalleryState, tx| {
                    let actions = Slot::render(|bcx| {
                        row()
                            .gap(8.0)
                            .child(Button::new("Destroy All").key("ntf-act-da").size(ComponentSize::Small).link_btn().on_press(|s: &mut GalleryState| s.feedback.notification.destroy_all()).build(bcx))
                            .child(Button::new("Confirm").key("ntf-act-ok").size(ComponentSize::Small).primary().on_press(|s: &mut GalleryState| s.feedback.notification.dismiss_by_key("ntf-with-btn-key")).build(bcx))
                    });
                    g.feedback.notification.open_entry(
                        NotificationSpec::new(NoticeKind::Info, "Notification Title", "Custom footer buttons and pause-on-hover countdown.")
                            .key("ntf-with-btn-key")
                            .duration(6.0)
                            .show_progress(true)
                            .pause_on_hover(true)
                            .actions(actions),
                        tx,
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Custom Icon")
                .key("ntf-cicon-btn")
                .on_press_tx(|g: &mut GalleryState, tx| {
                    g.feedback.notification.open_entry(
                        NotificationSpec::new(NoticeKind::Info, "Custom Smile Icon", "Custom IconSource rendered with theme primary hue.")
                            .icon(IconSource::from(&antd_rune::icons::SMILE)),
                        tx,
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Pause vs No-Pause Progress")
                .key("ntf-pause-btn")
                .on_press_tx(|g: &mut GalleryState, tx| {
                    g.feedback.notification.open_entry(
                        NotificationSpec::new(NoticeKind::Success, "Pause on Hover = true", "Hovering this card pauses countdown progress.")
                            .duration(5.0)
                            .show_progress(true)
                            .pause_on_hover(true),
                        tx,
                    );
                })
                .build(cx),
        );

    let d_stack = col()
        .gap(10.0)
        .child(
            row()
                .gap(10.0)
                .center_y()
                .child(
                    Switch::new("ntf-stk-sw", st.ntf_stack_enabled)
                        .label("Stack enabled")
                        .on_change(|g: &mut GalleryState| {
                            let mut cfg = (false, 3);
                            mutate_doc::<Part5State>(g, "notification", "p5", |d| {
                                d.ntf_stack_enabled = !d.ntf_stack_enabled;
                                cfg = (d.ntf_stack_enabled, d.ntf_stack_threshold);
                            });
                            g.feedback.notification.set_stack(cfg.0, cfg.1);
                        })
                        .build(cx),
                )
                .child(text(format!("Threshold: {}", st.ntf_stack_threshold)).font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .child(
            row().child(
                Button::new("Open the notification box")
                    .key("ntf-stk-open")
                    .primary()
                    .on_press_tx(|g: &mut GalleryState, tx| {
                        let mut thresh = 3;
                        mutate_doc::<Part5State>(g, "notification", "p5", |d| {
                            thresh = d.ntf_stack_threshold.max(3);
                        });
                        g.feedback.notification.set_stack(true, thresh);
                        g.feedback.notification.open_placed(
                            NoticeKind::Info,
                            NotificationPlacement::TopRight,
                            "Notification Title",
                            "Hover notification stack to expand cards.",
                            0.0,
                            tx,
                        );
                    })
                    .build(cx),
            ),
        );

    vec![
        CodeBoxSpec::new("ntf-with-btn", "自定义按钮、图标与悬停暂停进度", "支持 actions Slot、自定义 IconSource 以及悬停自动冻结倒计时（离开后精准续时）。", "NotificationSpec::new(...).show_progress(true).pause_on_hover(true).actions(btn_slot)", d_btn_icon),
        CodeBoxSpec::new("ntf-stack", "堆叠折叠模式 (stack)", "超出阈值自动压缩堆叠并提示折叠计数，悬停平滑展开全部通知卡片。", "st.feedback.notification.set_stack(true, 3);", d_stack),
    ]
}
