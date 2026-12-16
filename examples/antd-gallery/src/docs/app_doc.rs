//! Dedicated 1:1 Official Ant Design v6.7.3 `App 包裹组件` documentation page.

use antd_rune::prelude::*;
use rune::{El, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct AppDocState {
    modal_open: bool,
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_app(meta, s, cx)
}

pub fn doc_app(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: AppDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("Open message")
                .key("app-doc-toast")
                .primary()
                .on_press_tx(|gs: &mut GalleryState, tx| {
                    gs.feedback.message.push_timed(
                        NoticeKind::Success,
                        "Success!",
                        tx,
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Open modal")
                .key("app-doc-modal")
                .primary()
                .on_press(|gs: &mut GalleryState| {
                    mutate_doc::<AppDocState>(gs, "app", "state", |a| a.modal_open = true);
                })
                .build(cx),
        )
        .child(
            Button::new("Open notification")
                .key("app-doc-notif")
                .primary()
                .on_press_tx(|gs: &mut GalleryState, tx| {
                    gs.feedback.notification.open_placed(
                        NoticeKind::Info,
                        NotificationPlacement::TopLeft,
                        "Notification topLeft",
                        "Hello, Ant Design!!",
                        4.5,
                        tx,
                    );
                })
                .build(cx),
        );

    // 2. Config (`demo/config.tsx`)
    let d_config = row()
        .flex_wrap()
        .gap(8.0)
        .child(
            Button::new("Message for only one")
                .key("app-cfg-msg")
                .primary()
                .on_press_tx(|gs: &mut GalleryState, tx| {
                    gs.feedback.message.push_or_update(
                        "app-single",
                        NoticeKind::Success,
                        "Success!",
                        3.0,
                        tx,
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Notification for bottomLeft")
                .key("app-cfg-ntf")
                .primary()
                .on_press_tx(|gs: &mut GalleryState, tx| {
                    gs.feedback.notification.open_placed(
                        NoticeKind::Info,
                        NotificationPlacement::BottomLeft,
                        "Notification",
                        "Hello, Ant Design!!",
                        4.5,
                        tx,
                    );
                })
                .build(cx),
        );

    Modal::method(
        ModalConfirmKind::Warning,
        "app-doc-modal-dlg",
        st.modal_open,
        "This is a warning message",
        text("some messages... some messages... (via AppFeedback::open_modal)")
            .font(theme.font_base())
            .color(theme.color_text_secondary)
            .wrap(),
    )
    .focus_return("app-doc-modal")
    .on_ok(|gs: &mut GalleryState, _| mutate_doc::<AppDocState>(gs, "app", "state", |a| a.modal_open = false))
    .on_cancel(|gs: &mut GalleryState, _| mutate_doc::<AppDocState>(gs, "app", "state", |a| a.modal_open = false))
    .build(cx);

    let demos = vec![
        CodeBoxSpec::new("app-basic", "基本方法 (basic)", "调用 AppFeedback 触发上下文一致的全局 message、modal 与 notification。", "AntApp::new(body).build(cx)", d_basic),
        CodeBoxSpec::new("app-config", "全局配置 (config)", "通过 with_message_max_count(1) 与 with_notification_placement 配置默认策略。", "AppFeedback::new().with_message_max_count(1).with_notification_placement(BottomLeft)", d_config),
    ];

    let apis = vec![
        ApiRow::new("AntApp::new(body)", "根应用容器并按四层 z-order 渲染浮层", "El", "-"),
        ApiRow::new("AppFeedback::with_message_max_count", "限制并发全局 Message 最大条数", "usize", "-"),
        ApiRow::new("AppFeedback::with_notification_placement", "配置全局默认 Notification 弹出角落", "NotificationPlacement", "TopRight"),
        ApiRow::new("AppFeedback::message_timed / notify_timed / open_modal", "统一上下文触发消息、通知与确认框", "fn", "-"),
    ];

    let tokens = vec![
        TokenRow::new("color_bg_layout", "根视图背景画布色调", "Color", "#F5F5F5 / #000000"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
