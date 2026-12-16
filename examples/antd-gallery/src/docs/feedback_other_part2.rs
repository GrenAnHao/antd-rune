//! Part 2 of Feedback & Other doc pages: `modal`, `notification`, `popconfirm`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use super::{mutate_demo, read_demo};
use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

// ─────────────────────────────────────────────────────────────────────────────
// 4. Modal
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_modal(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (async_open, async_loading, load_open, load_busy, top20_open, centered_open, footer_open, width_open, method_kind) = (
        d.mod_async_open,
        d.mod_async_loading,
        d.mod_load_open,
        d.mod_load_busy,
        d.mod_top20_open,
        d.mod_centered_open,
        d.mod_footer_open,
        d.mod_width_open,
        d.mod_method_kind,
    );
    let sel = theme.primary.base.alpha(0.22);

    let d1 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Open Modal").key("mod-doc-open").primary().on_press(|st: &mut GalleryState| st.modal_open = true).build(cx))
        .child(Button::new("Danger Confirm Modal").key("mod-doc-danger").danger(true).on_press(|st: &mut GalleryState| st.confirm_modal_open = true).build(cx));

    let d2 = row()
        .flex_wrap()
        .gap(8.0)
        .child(Button::new("Confirm").key("mod-meth-confirm").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_method_kind = Some(ModalConfirmKind::Confirm))).build(cx))
        .child(Button::new("Info").key("mod-meth-info").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_method_kind = Some(ModalConfirmKind::Info))).build(cx))
        .child(Button::new("Success").key("mod-meth-success").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_method_kind = Some(ModalConfirmKind::Success))).build(cx))
        .child(Button::new("Warning").key("mod-meth-warning").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_method_kind = Some(ModalConfirmKind::Warning))).build(cx))
        .child(Button::new("Error").key("mod-meth-error").danger(true).on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_method_kind = Some(ModalConfirmKind::Error))).build(cx));

    let d3 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Async confirmLoading").key("mod-async-btn").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| { d.mod_async_open = true; d.mod_async_loading = false; })).build(cx))
        .child(Button::new("Loading Skeleton Modal").key("mod-skel-btn").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| { d.mod_load_open = true; d.mod_load_busy = true; })).build(cx));

    let d4 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("20px to Top").key("mod-top20-btn").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_top20_open = true)).build(cx))
        .child(Button::new("Vertically Centered").key("mod-center-btn").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_centered_open = true)).build(cx))
        .child(Button::new("Custom Footer").key("mod-footer-btn").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_footer_open = true)).build(cx))
        .child(Button::new("Width 860px").key("mod-width-btn").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_width_open = true)).build(cx));

    Modal::new(
        "mod-doc-basic",
        s.modal_open,
        "Basic Modal",
        col()
            .gap(8.0)
            .child(text("Some contents...").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel))
            .child(text("采用 20px 24px 标准内边距、默认距顶部 100px 与缩放淡入过渡，支持焦点陷阱、Escape 取消、点击遮罩关闭及 focus_return 归还焦点。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap()),
    )
    .focus_return("mod-doc-open")
    .on_cancel(|st: &mut GalleryState, _| st.modal_open = false)
    .on_ok(|st: &mut GalleryState, tx| { st.modal_open = false; st.feedback.message.push_timed(NoticeKind::Success, "Modal 确认成功", tx); })
    .build(cx);

    Modal::confirm(
        "mod-doc-del",
        s.confirm_modal_open,
        "Are you sure delete this cluster?",
        text("删除后关联实例快照将无法恢复，请谨慎确认。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap(),
    )
    .ok_text("Yes, Delete")
    .ok_danger(true)
    .mask_closable(true)
    .focus_return("mod-doc-danger")
    .on_cancel(|st: &mut GalleryState, _| st.confirm_modal_open = false)
    .on_ok(|st: &mut GalleryState, tx| { st.confirm_modal_open = false; st.feedback.message.push_timed(NoticeKind::Warning, "已执行删除确认", tx); })
    .build(cx);

    if let Some(kind) = method_kind {
        let (title, body) = match kind {
            ModalConfirmKind::Confirm => ("Do you want to delete these items?", "When clicked the OK button, this dialog will confirm the deletion."),
            ModalConfirmKind::Info => ("This is a notification message", "Some messages... some messages..."),
            ModalConfirmKind::Success => ("Success", "All cluster nodes upgraded cleanly to Ant Design v6.7.3."),
            ModalConfirmKind::Warning => ("This is a warning message", "GPU buffer pool utilization reached 82%."),
            ModalConfirmKind::Error => ("This is an error message", "Unable to reach upstream telemetry gateway."),
        };
        Modal::method(kind, "mod-doc-method", true, title, text(body).font(theme.font_base()).color(theme.color_text_secondary).wrap())
            .ok_danger(kind == ModalConfirmKind::Error)
            .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_method_kind = None))
            .on_ok(move |st: &mut GalleryState, tx| {
                mutate_demo(st, "modal", |d| d.mod_method_kind = None);
                st.feedback.message.push_timed(NoticeKind::Success, format!("Modal::{kind:?} 已确认"), tx);
            })
            .build(cx);
    }

    Modal::new(
        "mod-doc-async",
        async_open,
        "Async Confirm Modal",
        col()
            .gap(10.0)
            .child(text(if async_loading { "正在提交异步任务 (confirmLoading = true)..." } else { "点击下方 OK 按钮进入 confirmLoading 加载状态。" }).font(theme.font_base()).color(theme.color_text).wrap())
            .children(async_loading.then(|| {
                Button::new("Simulate Complete & Close")
                    .key("mod-async-finish")
                    .size(ComponentSize::Small)
                    .on_press_tx(|st: &mut GalleryState, tx| {
                        mutate_demo(st, "modal", |d| { d.mod_async_loading = false; d.mod_async_open = false; });
                        st.feedback.message.push_timed(NoticeKind::Success, "异步提交完成", tx);
                    })
                    .build(cx)
            })),
    )
    .confirm_loading(async_loading)
    .focus_return("mod-async-btn")
    .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| { d.mod_async_open = false; d.mod_async_loading = false; }))
    .on_ok(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_async_loading = true))
    .build(cx);

    Modal::new("mod-doc-skel", load_open, "Loading Modal", text("异步内容已加载完成：Some contents...").font(theme.font_base()).color(theme.color_text).wrap())
        .loading(load_busy)
        .footer(
            row()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .justify_end()
                .child(Button::new(if load_busy { "Finish Loading" } else { "Reload" }).key("mod-skel-toggle").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_load_busy = !d.mod_load_busy)).build(cx))
                .child(Button::new("Close").key("mod-skel-close").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_load_open = false)).build(cx)),
        )
        .focus_return("mod-skel-btn")
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_load_open = false))
        .build(cx);

    Modal::new("mod-doc-top20", top20_open, "20px to Top", text("通过 .top(20.0) 将对话框定位在距视口顶部 20px 处。").font(theme.font_base()).color(theme.color_text).wrap())
        .top(20.0)
        .focus_return("mod-top20-btn")
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_top20_open = false))
        .on_ok(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_top20_open = false))
        .build(cx);

    Modal::new("mod-doc-centered", centered_open, "Vertically Centered Modal", text("通过 .centered(true) 垂直居中展示对话框。").font(theme.font_base()).color(theme.color_text).wrap())
        .centered(true)
        .focus_return("mod-center-btn")
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_centered_open = false))
        .on_ok(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_centered_open = false))
        .build(cx);

    Modal::new("mod-doc-footer", footer_open, "Custom Footer Modal", text("自定义页脚可完全替换默认按钮组合，或使用 .no_footer() 隐藏页脚。").font(theme.font_base()).color(theme.color_text).wrap())
        .centered(true)
        .footer(
            row()
                .w_full()
                .pt(12.0)
                .gap(8.0)
                .justify_end()
                .child(Button::new("Return").key("mod-ftr-ret").on_press(|st: &mut GalleryState| mutate_demo(st, "modal", |d| d.mod_footer_open = false)).build(cx))
                .child(Button::new("Submit").key("mod-ftr-sub").primary().on_press_tx(|st: &mut GalleryState, tx| { mutate_demo(st, "modal", |d| d.mod_footer_open = false); st.feedback.message.push_timed(NoticeKind::Success, "Custom footer submitted", tx); }).build(cx))
                .child(Button::new("Docs Link").key("mod-ftr-lnk").link_btn().on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Info, "https://ant.design/components/modal", tx)).build(cx)),
        )
        .focus_return("mod-footer-btn")
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_footer_open = false))
        .build(cx);

    Modal::new("mod-doc-width", width_open, "Modal 860px Width", text("通过 .width(860.0) 自定义宽对话框，窄屏下自动约束在 viewport_width - 32px 以内。").font(theme.font_base()).color(theme.color_text).wrap())
        .width(860.0)
        .centered(true)
        .focus_return("mod-width-btn")
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_width_open = false))
        .on_ok(|st: &mut GalleryState, _| mutate_demo(st, "modal", |d| d.mod_width_open = false))
        .build(cx);

    let mut mod_demos = vec![
        CodeBoxSpec::new("modal-basic", "基本对话框与危险确认", "标准 520px 模态对话框与 416px Modal::confirm 危险删除确认框。", "Modal::new(\"basic\", s.open, \"Basic Modal\", body)\n    .focus_return(\"mod-doc-open\")\n    .on_cancel(...).on_ok(...)\n    .build(&theme, &mut layer);", d1),
        CodeBoxSpec::new("modal-methods", "确认对话框与语义静态方法", "416px 紧凑布局，内置 22px 语义状态图标（Confirm / Info / Success / Warning / Error）。", "Modal::method(ModalConfirmKind::Success, \"m\", open, \"Success\", body).build(&theme, &mut layer);", d2),
        CodeBoxSpec::new("modal-async", "异步关闭与 Skeleton 加载态", "confirm_loading 触发确认按钮旋转态；v5.18 loading(true) 自动在内容区展示骨架屏。", "Modal::new(\"m\", open, \"Title\", body).confirm_loading(loading).build(&theme, &mut layer);", d3),
        CodeBoxSpec::new("modal-pos-width", "自定义位置、页脚与宽度", "支持 top(20.0) 距顶偏移、centered(true) 垂直居中、custom footer 与 width(860.0) 宽幅窗口。", "Modal::new(\"m\", open, \"Centered\", body).centered(true).width(860.0).build(&theme, &mut layer);", d4),
    ];
    mod_demos.extend(super::part5::modal_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        mod_demos,
        vec![
            ApiRow::new("width / centered / top", "像素宽度 / 垂直居中 / 距顶部偏移", "f32 / bool / f32", "520.0 / false / 100.0"),
            ApiRow::new("Modal::confirm / method", "416px 紧凑确认与语义弹窗预设", "ModalConfirmKind", "-"),
            ApiRow::new("ok_danger / confirm_loading", "确认按钮危险红态 / 异步提交加载态", "bool", "false"),
            ApiRow::new("loading / footer / no_footer", "骨架屏占位 / 自定义页脚 / 隐藏页脚", "bool / Option<El>", "false / default"),
            ApiRow::new("mask / mask_closable / keyboard", "显示遮罩 / 点击遮罩关闭 / Escape 关闭", "bool", "true / true / true"),
            ApiRow::new("focus_return", "关闭后自动归还焦点的触发器 key", "impl Into<String>", "None"),
        ],
        vec![
            TokenRow::new("contentPadding", "模态弹窗容器内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("contentBg", "弹窗表面抬升色", "Color", "colorBgElevated"),
            TokenRow::new("titleFontSize", "弹窗标题字号", "f32", "fontSizeHeading5 (16.0)"),
            TokenRow::new("colorBgMask", "背景遮罩色", "Color", "rgba(0,0,0,0.45)"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. Notification
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_notification(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let d1 = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Success").key("ntf-ok").primary().on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_timed(NoticeKind::Success, "发布成功", "集群灰度节点已全部切换至 Ant Design Rune 正式流量。", tx)).build(cx))
        .child(Button::new("Info").key("ntf-info").on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_timed(NoticeKind::Info, "系统提示", "Design Token 色彩空间已同步为线性 sRGB。", tx)).build(cx))
        .child(Button::new("Warning").key("ntf-warn").on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_timed(NoticeKind::Warning, "配额预警", "GPU 渲染缓冲池已使用 82%。", tx)).build(cx))
        .child(Button::new("Error").key("ntf-err").danger(true).on_press_tx(|st: &mut GalleryState, tx| st.feedback.notification.open_timed(NoticeKind::Error, "连接超时", "上游遥测网关响应超过 500ms 阈值。", tx)).build(cx));

    let place_btn = |key: &'static str, lbl: &'static str, pl: NotificationPlacement| {
        Button::new(lbl)
            .key(key)
            .size(ComponentSize::Small)
            .on_press_tx(move |st: &mut GalleryState, tx| {
                st.feedback.notification.open_placed(NoticeKind::Info, pl, format!("Notification {lbl}"), "Notification positioned at the selected edge.", 4.5, tx);
            })
            .build(cx)
    };
    let d2 = col()
        .gap(10.0)
        .child(row().flex_wrap().gap(8.0).child(place_btn("ntf-pl-tl", "topLeft", NotificationPlacement::TopLeft)).child(place_btn("ntf-pl-t", "top", NotificationPlacement::Top)).child(place_btn("ntf-pl-tr", "topRight", NotificationPlacement::TopRight)))
        .child(row().flex_wrap().gap(8.0).child(place_btn("ntf-pl-bl", "bottomLeft", NotificationPlacement::BottomLeft)).child(place_btn("ntf-pl-b", "bottom", NotificationPlacement::Bottom)).child(place_btn("ntf-pl-br", "bottomRight", NotificationPlacement::BottomRight)));

    let d3 = row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("Show Progress Bar")
                .key("ntf-prog-btn")
                .primary()
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.feedback.notification.open_with_progress(NoticeKind::Success, NotificationPlacement::TopRight, "Auto-Close Progress", "底部进度条实时展示剩余 4.5s 自动关闭倒计时。", 4.5, tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Never Auto Close (0s)")
                .key("ntf-persist-btn")
                .on_press_tx(|st: &mut GalleryState, tx| {
                    st.feedback.notification.open_placed(NoticeKind::Warning, NotificationPlacement::TopRight, "Persistent Notification", "duration = 0.0 不会自动关闭，请点击右上角关闭按钮。", 0.0, tx);
                })
                .build(cx),
        )
        .child(
            Button::new("Update Keyed Notice")
                .key("ntf-update-btn")
                .on_press_tx(|st: &mut GalleryState, tx| {
                    let mut step = 0;
                    mutate_demo(st, "notification", |d| { d.ntf_update_step = (d.ntf_update_step + 1) % 2; step = d.ntf_update_step; });
                    if step == 1 {
                        st.feedback.notification.open_or_update("sync-task", NoticeKind::Loading, NotificationPlacement::TopRight, "Synchronizing...", "正在同步远端配置快照，再次点击原地更新为完成态。", 0.0, tx);
                    } else {
                        st.feedback.notification.open_or_update("sync-task", NoticeKind::Success, NotificationPlacement::TopRight, "Sync Completed", "同一 key 的通知卡片已原地切换为成功状态！", 4.5, tx);
                    }
                })
                .build(cx),
        )
        .child(Button::new("Destroy All").key("ntf-clear-btn").danger(true).on_press(|st: &mut GalleryState| st.feedback.notification.destroy_all()).build(cx));

    let mut ntf_demos = vec![
        CodeBoxSpec::new("ntf-basic", "带有图标的通知提醒框", "宽度 384px、内边距 20px 24px、24px 状态图标，支持文字拖选与 4.5s 自动关闭。", "st.feedback.notification.open_timed(NoticeKind::Success, \"发布成功\", \"集群灰度节点已全部就绪。\", tx);", d1),
        CodeBoxSpec::new("ntf-placement", "六方位弹出位置 (Placement)", "支持 top / topLeft / topRight / bottom / bottomLeft / bottomRight 六个独立停靠方位与对应方向滑入过渡。", "st.feedback.notification.open_placed(NoticeKind::Info, NotificationPlacement::BottomLeft, \"Title\", \"Desc\", 4.5, tx);", d2),
        CodeBoxSpec::new("ntf-progress", "进度条、常驻通知与原地更新", "支持 showProgress 自动关闭倒计时条、duration = 0 常驻通知、open_or_update 按 key 原地更新。", "st.feedback.notification.open_with_progress(NoticeKind::Success, NotificationPlacement::TopRight, \"Title\", \"Desc\", 4.5, tx);", d3).ribbon("5.18.0"),
    ];
    ntf_demos.extend(super::part5::notification_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        ntf_demos,
        vec![
            ApiRow::new("open_timed / open_placed", "弹出定时通知（可指定 6 方位与延时）", "(NoticeKind, NotificationPlacement, title, desc, f64, &mut Tx)", "TopRight / 4.5s"),
            ApiRow::new("open_with_progress", "弹出带底部倒计时进度条的通知卡片", "(NoticeKind, NotificationPlacement, title, desc, f64, &mut Tx)", "-"),
            ApiRow::new("open_or_update", "按唯一 key 插入或原地更新通知卡片", "(key, NoticeKind, placement, title, desc, f64, &mut Tx)", "-"),
            ApiRow::new("dismiss / destroy_all", "关闭单条或清空全部通知", "(&mut self, u64) / (&mut self)", "-"),
        ],
        vec![
            TokenRow::new("width", "通知卡片标准宽度", "f32", "384.0"),
            TokenRow::new("notificationPadding", "通知卡片内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("notificationIconSize", "通知状态图标尺寸", "f32", "24.0"),
            TokenRow::new("zIndexPopup", "通知浮层层级", "i32", "1050"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. Popconfirm
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_popconfirm(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (active_pl, icon_open, disabled, cond_open, cond_direct, async_open, async_loading) = (
        d.popc_place,
        d.popc_icon_open,
        d.popc_disabled,
        d.popc_cond_open,
        d.popc_cond_direct,
        d.popc_async_open,
        d.popc_async_loading,
    );

    let d1 = Popconfirm::new(
        "popc-doc-main",
        s.popconfirm_open,
        "Delete the task",
        Button::new("Delete")
            .key("popc-doc-trig")
            .danger(true)
            .on_press(|st: &mut GalleryState| st.popconfirm_open = !st.popconfirm_open)
            .build(cx),
    )
    .description("Are you sure to delete this task?")
    .ok_text("Yes")
    .cancel_text("No")
    .on_confirm(|st: &mut GalleryState, tx| { st.popconfirm_open = false; st.feedback.message.push_timed(NoticeKind::Success, "Click on Yes", tx); })
    .on_cancel(|st: &mut GalleryState, tx| { st.popconfirm_open = false; st.feedback.message.push_timed(NoticeKind::Error, "Click on No", tx); })
    .build(cx);

    let make_pl = |code: &'static str, pl: Placement| {
        Popconfirm::new(
            format!("popc-pl-{code}"),
            active_pl == Some(pl),
            "Are you sure to delete this task?",
            Button::new(code)
                .key(format!("popc-pl-btn-{code}"))
                .size(ComponentSize::Small)
                .on_press(move |st: &mut GalleryState| mutate_demo(st, "popconfirm", |d| d.popc_place = if d.popc_place == Some(pl) { None } else { Some(pl) }))
                .build(cx),
        )
        .description(format!("Placement: {code}"))
        .placement(pl)
        .on_confirm(move |st: &mut GalleryState, tx| {
            mutate_demo(st, "popconfirm", |d| d.popc_place = None);
            st.feedback.message.push_timed(NoticeKind::Success, format!("Confirmed ({code})"), tx);
        })
        .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "popconfirm", |d| d.popc_place = None))
        .build(cx)
    };

    let d2 = col()
        .gap(8.0)
        .items_center()
        .child(row().gap(8.0).child(make_pl("TL", Placement::TopLeft)).child(make_pl("Top", Placement::Top)).child(make_pl("TR", Placement::TopRight)))
        .child(
            row()
                .w_full()
                .max_w(360.0)
                .justify_between()
                .child(col().gap(8.0).child(make_pl("LT", Placement::LeftTop)).child(make_pl("Left", Placement::Left)).child(make_pl("LB", Placement::LeftBottom)))
                .child(col().gap(8.0).items_end().child(make_pl("RT", Placement::RightTop)).child(make_pl("Right", Placement::Right)).child(make_pl("RB", Placement::RightBottom))),
        )
        .child(row().gap(8.0).child(make_pl("BL", Placement::BottomLeft)).child(make_pl("Bottom", Placement::Bottom)).child(make_pl("BR", Placement::BottomRight)));

    let d3 = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Popconfirm::new(
                "popc-doc-icon",
                icon_open,
                "Delete the task?",
                Button::new("Custom Icon + Danger OK").key("popc-icon-trig").danger(true).on_press(|st: &mut GalleryState| mutate_demo(st, "popconfirm", |d| d.popc_icon_open = !d.popc_icon_open)).build(cx),
            )
            .description("Are you sure to delete this task?")
            .icon(AntIcon::new(&icons::QUESTION_CIRCLE).size(14.0).color(theme.error.base).build(cx))
            .ok_text("Confirm Delete")
            .cancel_text("Keep")
            .ok_danger(true)
            .on_confirm(|st: &mut GalleryState, tx| { mutate_demo(st, "popconfirm", |d| d.popc_icon_open = false); st.feedback.message.push_timed(NoticeKind::Warning, "已通过自定义 Icon 确认框删除", tx); })
            .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "popconfirm", |d| d.popc_icon_open = false))
            .build(cx),
        )
        .child(
            Popconfirm::uncontrolled("popc-doc-uncontrolled", "Uncontrolled Popconfirm", Button::new("Uncontrolled (Zero State)").key("popc-unctrl-trig").build(cx))
                .description("无需手动维护 open 状态，点击按钮自动开关。")
                .on_confirm(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "非受控 Popconfirm 确认成功", tx))
                .build(cx),
        );

    let d4 = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Popconfirm::new(
                        "popc-doc-cond",
                        cond_open,
                        "Delete the task?",
                        Button::new(if disabled { "Disabled Popconfirm" } else { "Conditional Delete" })
                            .key("popc-cond-trig")
                            .disabled(disabled)
                            .on_press_tx(move |st: &mut GalleryState, tx| {
                                if cond_direct {
                                    st.feedback.message.push_timed(NoticeKind::Success, "条件满足，跳过弹窗直接执行！", tx);
                                } else {
                                    mutate_demo(st, "popconfirm", |d| d.popc_cond_open = true);
                                }
                            })
                            .build(cx),
                    )
                    .description("关闭 Direct Execute 后需二次确认。")
                    .disabled(disabled)
                    .on_confirm(|st: &mut GalleryState, tx| { mutate_demo(st, "popconfirm", |d| d.popc_cond_open = false); st.feedback.message.push_timed(NoticeKind::Success, "Next step.", tx); })
                    .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "popconfirm", |d| d.popc_cond_open = false))
                    .build(cx),
                )
                .child(
                    Popconfirm::new(
                        "popc-doc-async",
                        async_open,
                        "Async Close",
                        Button::new("Async Loading OK").key("popc-async-trig").primary().on_press(|st: &mut GalleryState| mutate_demo(st, "popconfirm", |d| { d.popc_async_open = true; d.popc_async_loading = false; })).build(cx),
                    )
                    .description(if async_loading { "Submitting... 再次点击 Yes 完成关闭。" } else { "点击 Yes 触发按钮 Loading 状态。" })
                    .ok_loading(async_loading)
                    .on_confirm(move |st: &mut GalleryState, tx| {
                        if async_loading {
                            mutate_demo(st, "popconfirm", |d| { d.popc_async_open = false; d.popc_async_loading = false; });
                            st.feedback.message.push_timed(NoticeKind::Success, "异步确认完成", tx);
                        } else {
                            mutate_demo(st, "popconfirm", |d| d.popc_async_loading = true);
                        }
                    })
                    .on_cancel(|st: &mut GalleryState, _| mutate_demo(st, "popconfirm", |d| { d.popc_async_open = false; d.popc_async_loading = false; }))
                    .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(row().gap(6.0).center_y().child(Switch::new("popc-sw-dis", disabled).label("disabled 阻止弹出").on_change(|st: &mut GalleryState| mutate_demo(st, "popconfirm", |d| d.popc_disabled = !d.popc_disabled)).build(cx)).child(text("disabled 阻止弹出").font(theme.font_sm()).color(theme.color_text_secondary)))
                .child(row().gap(6.0).center_y().child(Switch::new("popc-sw-dir", cond_direct).label("Direct Execute (跳过确认)").on_change(|st: &mut GalleryState| mutate_demo(st, "popconfirm", |d| d.popc_cond_direct = !d.popc_cond_direct)).build(cx)).child(text("Direct Execute").font(theme.font_sm()).color(theme.color_text_secondary))),
        );

    let mut popc_demos = vec![
        CodeBoxSpec::new("popc-basic", "基本气泡确认框", "触发器使用 .w_fit() 紧贴按钮，配合 .anchored_fit 零偏移锚定、8×8 菱形箭头、Escape 与 focus_return 归还焦点。", "Popconfirm::new(\"popc\", s.open, \"Delete the task?\", trigger)\n    .description(\"Are you sure to delete this task?\")\n    .on_confirm(...).on_cancel(...)\n    .build(&theme, &mut layer)", d1),
        CodeBoxSpec::new("popc-placements", "十二方位与箭头自动对齐", "覆盖 Top/Bottom/Left/Right 及 8 个斜角方位，箭头严格对齐触发器边缘。", "Popconfirm::new(\"p\", open, \"Title\", btn).placement(Placement::TopLeft).build(&theme, &mut layer)", d2),
        CodeBoxSpec::new("popc-icon", "自定义图标、okDanger 与非受控模式", "支持 icon(El) 替换警告图标、ok_danger(true) 红色主按钮，以及 Popconfirm::uncontrolled 零状态开箱即用。", "Popconfirm::uncontrolled(\"p\", \"Title\", btn)\n    .icon(AntIcon::new(&icons::QUESTION_CIRCLE).color(theme.error.base).build(&theme))\n    .ok_danger(true).build(&theme, &mut layer)", d3),
        CodeBoxSpec::new("popc-cond", "条件触发、禁用与异步加载", "disabled(true) 阻止弹出；ok_loading(true) 展示确认按钮加载态。", "Popconfirm::new(\"p\", open, \"Title\", btn).disabled(dis).ok_loading(loading).build(&theme, &mut layer)", d4),
    ];
    popc_demos.extend(super::part6::popconfirm_extra_boxes(cx));

    render_doc_page(
        meta, s, cx, true,
        popc_demos,
        vec![
            ApiRow::new("placement", "12 个气泡锚定方位（自动拟合视口）", "Placement", "Top"),
            ApiRow::new("description / icon", "补充说明文案 / 自定义左侧图标", "Option<String> / Option<El>", "None / Warning"),
            ApiRow::new("ok_text / cancel_text", "确认与取消按钮文案", "String", "\"Yes\" / \"No\""),
            ApiRow::new("ok_type / ok_danger / ok_loading", "确认按钮样式类型 / 危险红态 / 异步加载态", "ButtonType / bool / bool", "Primary / false"),
            ApiRow::new("show_cancel / disabled", "显示取消按钮 / 阻止弹出确认框", "bool / bool", "true / false"),
            ApiRow::new("Popconfirm::uncontrolled", "无需外部 open 状态的非受控构造器", "(key, title, trigger)", "-"),
        ],
        vec![
            TokenRow::new("colorWarning", "默认警告感叹号图标色", "Color", "#FAAD14"),
            TokenRow::new("borderRadiusLG", "气泡卡片圆角", "f32", "8.0"),
            TokenRow::new("zIndexPopup", "气泡浮层层级", "i32", "1060"),
        ],
    )
}
