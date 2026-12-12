//! Dedicated doc pages for Feedback (11: `alert`, `drawer`, `message`, `modal`, `notification`, `popconfirm`, `progress`, `result`, `skeleton`, `spin`, `watermark`) & Other (3: `affix`, `app`, `config-provider`).

use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    match meta.slug {
        "alert" => doc_alert(meta, s, theme),
        "drawer" => doc_drawer(meta, s, theme, layer),
        "message" => doc_message(meta, s, theme),
        "modal" => doc_modal(meta, s, theme, layer),
        "notification" => doc_notification(meta, s, theme),
        "popconfirm" => doc_popconfirm(meta, s, theme, layer),
        "progress" => doc_progress(meta, s, theme),
        "result" => doc_result(meta, s, theme),
        "skeleton" => doc_skeleton(meta, s, theme),
        "spin" => doc_spin(meta, s, theme),
        "watermark" => doc_watermark(meta, s, theme),
        "affix" => doc_affix(meta, s, theme),
        "app" => doc_app(meta, s, theme),
        _ => doc_config_provider(meta, s, theme),
    }
}

fn doc_alert(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(12.0)
        .child(Alert::new("Success Tips").success().show_icon(true).build(theme))
        .child(Alert::new("Informational Notes").info().show_icon(true).build(theme))
        .child(Alert::new("Warning").warning().show_icon(true).build(theme))
        .child(Alert::new("Error").error().show_icon(true).build(theme));

    let d2 = col()
        .gap(12.0)
        .children(s.alert_visible.then(|| {
            Alert::new("Error Description (可关闭警告提示)")
                .key("al-doc-closable")
                .error()
                .show_icon(true)
                .description("带辅助描述时采用 20px 24px 宽内边距与 24px 线性图标，支持文本拖选与右上角关闭。")
                .on_close(|st: &mut GalleryState, _| st.alert_visible = false)
                .build(theme)
        }))
        .children((!s.alert_visible).then(|| {
            Button::new("恢复显示 Alert")
                .key("al-doc-restore")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| st.alert_visible = true)
                .build(theme)
        }))
        .child(
            Alert::new("Warning Banner · 顶部无圆角通栏公告")
                .warning()
                .banner(true)
                .action(
                    Button::new("Detail")
                        .key("al-doc-action")
                        .size(ComponentSize::Small)
                        .on_press_tx(|st: &mut GalleryState, tx| {
                            st.messages.push_timed(NoticeKind::Info, "已查看公告详情", tx);
                        })
                        .build(theme),
                )
                .build(theme),
        );

    render_doc_page(
        meta, s, theme, true,
        vec![
            CodeBoxSpec::new("alert-types", "四种样式与图标", "单行模式采用 8px 12px 内边距与 16px 实心图标，严格对应各语义色阶的 step-1 背景与 step-3 描边。", "Alert::new(\"Success Tips\").success().show_icon(true).build(&theme)", d1),
            CodeBoxSpec::new("alert-closable", "辅助性描述、可关闭与通栏横幅", "含 description 时切换 20px 24px 内边距与 24px 线性图标；支持 banner 无边框模式与右侧 action。", "Alert::new(\"Error\").error().show_icon(true).description(\"Detail...\").on_close(...).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("alert_type", "指定警告提示的样式", "AlertType (Success | Info | Warning | Error)", "Info"),
            ApiRow::new("description", "警告提示的辅助性文字介绍", "Option<String>", "None"),
            ApiRow::new("show_icon / banner", "显示前置状态图标 / 顶部通栏无圆角横幅模式", "bool", "false"),
            ApiRow::new("action / on_close", "右侧自定义操作区 / 点击关闭按钮回调", "Option<El> / Fn(&mut S, &mut Tx)", "None"),
        ],
        vec![
            TokenRow::new("default_padding", "单行警告条内边距", "(f32, f32)", "8px 12px"),
            TokenRow::new("with_description_padding", "含辅助描述时的内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("with_description_icon_size", "含描述时的线性图标尺寸", "f32", "24.0"),
            TokenRow::new("container_border_radius", "警告容器圆角", "f32", "borderRadiusLG (8.0)"),
        ],
    )
}

fn doc_drawer(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let place_key = match s.drawer_placement {
        DrawerPlacement::Right => "Right",
        DrawerPlacement::Left => "Left",
        DrawerPlacement::Top => "Top",
        DrawerPlacement::Bottom => "Bottom",
    };
    let demo = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            RadioGroup::new(
                "drw-place-rg",
                vec![
                    ChoiceOption::new("Right", "right"),
                    ChoiceOption::new("Left", "left"),
                    ChoiceOption::new("Top", "top"),
                    ChoiceOption::new("Bottom", "bottom"),
                ],
                place_key,
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| {
                st.drawer_placement = match v {
                    "Left" => DrawerPlacement::Left,
                    "Top" => DrawerPlacement::Top,
                    "Bottom" => DrawerPlacement::Bottom,
                    _ => DrawerPlacement::Right,
                };
            })
            .build(theme),
        )
        .child(
            Button::new("Open Drawer 打开抽屉")
                .key("drw-doc-open")
                .primary()
                .on_press(|st: &mut GalleryState| st.drawer_open = true)
                .build(theme),
        );

    let sel = theme.primary.base.alpha(0.22);
    Drawer::new(
        "drw-doc-panel",
        s.drawer_open,
        "Basic Drawer · 侧滑详情抽屉",
        col()
            .gap(12.0)
            .child(text("Some contents... 支持 Right / Left / Top / Bottom 四方向原生滑入过渡动画。").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel).wrap())
            .child(text("头部为 16px 24px（左侧关闭按钮 + 标题 + 右侧 extra），底部操作栏为 10px 16px，支持 Escape 与遮罩关闭。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap()),
    )
    .placement(s.drawer_placement)
    .focus_return("drw-doc-open")
    .extra(
        row()
            .gap(8.0)
            .child(Button::new("Cancel").key("drw-doc-cancel").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.drawer_open = false).build(theme))
            .child(Button::new("OK").key("drw-doc-ok").primary().size(ComponentSize::Small).on_press_tx(|st: &mut GalleryState, tx| { st.drawer_open = false; st.messages.push_timed(NoticeKind::Success, "抽屉变更已提交", tx); }).build(theme)),
    )
    .footer(row().w_full().justify_end().gap(8.0).child(text("Footer · 10px 16px").font(theme.font_sm()).color(theme.color_text_tertiary)))
    .on_close(|st: &mut GalleryState, _| st.drawer_open = false)
    .build(theme, layer);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("drw-placement", "基础抽屉与自定义方位", "选择停靠方位后点击 Open Drawer 呼出边缘滑出面板，展示头尾分割线与 extra 操作区。", "Drawer::new(\"drw\", s.drawer_open, \"Basic Drawer\", body)\n    .placement(s.drawer_placement)\n    .extra(actions)\n    .footer(footer)\n    .on_close(|st, _| st.drawer_open = false)\n    .build(&theme, &mut layer);", demo)],
        vec![
            ApiRow::new("placement", "抽屉滑出方向与对应滑动过渡", "DrawerPlacement (Right | Left | Top | Bottom)", "Right"),
            ApiRow::new("size", "左右抽屉宽度或上下抽屉高度", "f32", "378.0"),
            ApiRow::new("extra / footer", "抽屉右上角操作区 / 底部固定区", "Option<El>", "None"),
            ApiRow::new("focus_return", "关闭后归还焦点的触发器 key", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("footer_padding_block", "抽屉底部区垂直内边距", "f32", "10.0"),
            TokenRow::new("footer_padding_inline", "抽屉底部区水平内边距", "f32", "16.0"),
            TokenRow::new("color_split", "头尾 1px 分割线颜色", "Color", "colorSplit"),
        ],
    )
}

fn doc_message(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Success").key("msg-btn-ok").primary().on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Success, "This is a success message", tx)).build(theme))
        .child(Button::new("Info").key("msg-btn-info").on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Info, "This is an info prompt", tx)).build(theme))
        .child(Button::new("Warning").key("msg-btn-warn").on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Warning, "This is a warning message", tx)).build(theme))
        .child(Button::new("Error").key("msg-btn-err").danger(true).on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Error, "This is an error message", tx)).build(theme));

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("msg-types", "四种全局提示反馈类型", "点击按钮从顶部滑入 9px 12px 悬浮胶囊（16px 实心图标），3.0s 后自动消失或点击立即关闭。", "st.messages.push_timed(NoticeKind::Success, \"This is a success message\", tx);", demo)],
        vec![
            ApiRow::new("MessageState::push_timed", "压入定时全局提示（默认 3.0s 自动过期）", "(&mut self, NoticeKind, impl Into<String>, &mut Tx)", "-"),
            ApiRow::new("MessageState::success / info / warning / error", "压入对应语义类型的全局提示", "(&mut self, impl Into<String>)", "-"),
            ApiRow::new("MessageState::dismiss", "根据 id 移除指定提示条目", "(&mut self, u64)", "-"),
        ],
        vec![
            TokenRow::new("content_bg", "全局提示胶囊背景色", "Color", "colorBgElevated"),
            TokenRow::new("content_padding", "提示胶囊内边距", "(f32, f32)", "9px 12px"),
            TokenRow::new("DEFAULT_DURATION_SECS", "默认自动关闭时长", "f64", "3.0"),
        ],
    )
}

fn doc_modal(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let sel = theme.primary.base.alpha(0.22);
    let demo = row()
        .gap(12.0)
        .child(Button::new("Open Modal").key("mod-doc-open").primary().on_press(|st: &mut GalleryState| st.modal_open = true).build(theme))
        .child(Button::new("Danger Confirm Modal").key("mod-doc-danger").danger(true).on_press(|st: &mut GalleryState| st.confirm_modal_open = true).build(theme));

    Modal::new(
        "mod-doc-basic",
        s.modal_open,
        "Basic Modal",
        col()
            .gap(8.0)
            .child(text("Some contents...").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel))
            .child(text("采用 20px 24px 标准内边距与缩放淡入过渡，支持焦点陷阱、Escape 取消、点击遮罩关闭及 focus_return 归还焦点。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap()),
    )
    .focus_return("mod-doc-open")
    .on_cancel(|st: &mut GalleryState, _| st.modal_open = false)
    .on_ok(|st: &mut GalleryState, tx| { st.modal_open = false; st.messages.push_timed(NoticeKind::Success, "Modal 确认成功", tx); })
    .build(theme, layer);

    Modal::new(
        "mod-doc-del",
        s.confirm_modal_open,
        "Are you sure delete this cluster?",
        text("删除后关联实例快照将无法恢复，请谨慎确认。").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap(),
    )
    .ok_text("Yes, Delete")
    .ok_danger(true)
    .focus_return("mod-doc-danger")
    .on_cancel(|st: &mut GalleryState, _| st.confirm_modal_open = false)
    .on_ok(|st: &mut GalleryState, tx| { st.confirm_modal_open = false; st.messages.push_timed(NoticeKind::Warning, "已执行删除确认", tx); })
    .build(theme, layer);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("modal-basic", "标准模态对话框与危险确认框", "挂载至 OverlayLayer::modals 层级，内置缩放淡入动画、模态焦点锁定与键盘 Escape 退出。", "Modal::new(\"basic-modal\", s.modal_open, \"Basic Modal\", body)\n    .focus_return(\"mod-doc-open\")\n    .on_cancel(|st, _| st.modal_open = false)\n    .on_ok(|st, _| st.modal_open = false)\n    .build(&theme, &mut layer);", demo)],
        vec![
            ApiRow::new("width", "对话框像素宽度", "f32", "520.0"),
            ApiRow::new("ok_danger / confirm_loading", "确认按钮危险红态 / 异步提交加载态", "bool", "false"),
            ApiRow::new("mask_closable", "点击半透明遮罩是否允许关闭", "bool", "true"),
            ApiRow::new("focus_return", "关闭后自动归还焦点的触发器 key", "impl Into<String>", "None"),
        ],
        vec![
            TokenRow::new("content_padding", "模态弹窗容器内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("content_bg", "弹窗表面抬升色", "Color", "colorBgElevated"),
            TokenRow::new("color_bg_mask", "背景遮罩色", "Color", "rgba(0,0,0,0.45)"),
        ],
    )
}

fn doc_notification(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = row()
        .flex_wrap()
        .gap(10.0)
        .child(Button::new("Success").key("ntf-ok").primary().on_press_tx(|st: &mut GalleryState, tx| st.notifications.open_timed(NoticeKind::Success, "发布成功", "集群灰度节点已全部切换至 v6.7.3 正式流量。", tx)).build(theme))
        .child(Button::new("Info").key("ntf-info").on_press_tx(|st: &mut GalleryState, tx| st.notifications.open_timed(NoticeKind::Info, "系统提示", "Design Token 色彩空间已同步为线性 sRGB。", tx)).build(theme))
        .child(Button::new("Warning").key("ntf-warn").on_press_tx(|st: &mut GalleryState, tx| st.notifications.open_timed(NoticeKind::Warning, "配额预警", "GPU 渲染缓冲池已使用 82%。", tx)).build(theme))
        .child(Button::new("Error").key("ntf-err").danger(true).on_press_tx(|st: &mut GalleryState, tx| st.notifications.open_timed(NoticeKind::Error, "连接超时", "上游遥测网关响应超过 500ms 阈值。", tx)).build(theme));

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("ntf-basic", "右上角通知提醒框", "宽度 384px、内边距 20px 24px、24px 状态图标，支持文字拖选与 4.5s 自动右侧滑出。", "st.notifications.open_timed(NoticeKind::Success, \"发布成功\", \"集群灰度节点已全部就绪。\", tx);", demo)],
        vec![
            ApiRow::new("NotificationState::open_timed", "弹出右上角定时通知卡片（4.5s 自动关闭）", "(NoticeKind, title, description, &mut Tx)", "-"),
            ApiRow::new("NotificationState::open", "压入通知卡片（由 poll tick 自动计时）", "(NoticeKind, title, description)", "-"),
            ApiRow::new("NotificationState::dismiss", "按 id 关闭指定通知卡片", "(&mut self, u64)", "-"),
        ],
        vec![
            TokenRow::new("width", "通知卡片标准宽度", "f32", "384.0"),
            TokenRow::new("notification_padding", "通知卡片内边距", "(f32, f32)", "20px 24px"),
            TokenRow::new("notification_icon_size", "通知状态图标尺寸", "f32", "24.0"),
        ],
    )
}

fn doc_popconfirm(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let demo = Popconfirm::new(
        "popc-doc-main",
        s.popconfirm_open,
        "Delete the task?",
        Button::new("Delete 删除任务")
            .key("popc-doc-trig")
            .danger(true)
            .on_press(|st: &mut GalleryState| st.popconfirm_open = !st.popconfirm_open)
            .build(theme),
    )
    .description("Are you sure to delete this task?")
    .on_confirm(|st: &mut GalleryState, tx| { st.popconfirm_open = false; st.messages.push_timed(NoticeKind::Success, "Click on Yes · 删除已确认", tx); })
    .on_cancel(|st: &mut GalleryState, tx| { st.popconfirm_open = false; st.messages.push_timed(NoticeKind::Info, "Click on No · 已取消", tx); })
    .build(theme, layer);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("popc-basic", "锚定式气泡二次确认", "触发器使用 .w_fit() 紧贴按钮零偏移，上方弹出带 8×8 菱形箭头、警告图标与 No / Yes 小按钮的轻量确认气泡，支持 Escape 关闭。", "Popconfirm::new(\"popc\", s.open, \"Delete the task?\", trigger)\n    .description(\"Are you sure to delete this task?\")\n    .on_confirm(...)\n    .on_cancel(...)\n    .build(&theme, &mut layer)", demo)],
        vec![
            ApiRow::new("placement", "气泡锚定方位", "Placement", "Top"),
            ApiRow::new("description", "补充说明文案", "Option<String>", "None"),
            ApiRow::new("ok_text / cancel_text", "确认与取消按钮文案", "String", "\"Yes\" / \"No\""),
            ApiRow::new("on_confirm / on_cancel", "点击 Yes / No 或按 Escape 回调", "Fn(&mut S, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("color_warning", "左侧警告感叹号图标色", "Color", "#FAAD14"),
            TokenRow::new("border_radius_lg", "气泡卡片圆角", "f32", "8.0"),
        ],
    )
}

fn doc_progress(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = col()
        .gap(12.0)
        .child(Progress::new(s.progress_pct).build(theme))
        .child(Progress::new(50.0).status(ProgressStatus::Active).build(theme))
        .child(Progress::new(65.0).small(true).build(theme))
        .child(Progress::new(100.0).build(theme))
        .child(Progress::new(70.0).status(ProgressStatus::Exception).build(theme))
        .child(Progress::new(s.progress_pct).steps(5).stroke_color(theme.success.base).build(theme))
        .child(
            ButtonGroup::new()
                .child(Button::new("-10%").key("prog-dec").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct - 10.0).max(0.0)).build(theme))
                .child(Button::new("+10%").key("prog-inc").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct + 10.0).min(100.0)).build(theme))
                .build(theme),
        );

    let d2 = row()
        .flex_wrap()
        .gap(20.0)
        .center_y()
        .child(Progress::new(s.progress_pct).progress_type(ProgressType::Circle).size(88.0).build(theme))
        .child(Progress::new(100.0).progress_type(ProgressType::Circle).size(88.0).build(theme))
        .child(Progress::new(70.0).progress_type(ProgressType::Circle).status(ProgressStatus::Exception).size(88.0).build(theme))
        .child(Progress::new(s.progress_pct).progress_type(ProgressType::Dashboard).size(88.0).build(theme));

    render_doc_page(
        meta, s, theme, true,
        vec![
            CodeBoxSpec::new("prog-line", "标准进度条、流光激活态与分段步骤条", "默认 8px（Small 6px）胶囊轨道；Active 态内置 2.4s GPU 扫光动画，100% 自动切换绿色完成图标。", "Progress::new(50.0).status(ProgressStatus::Active).build(&theme)\nProgress::new(65.0).small(true).build(&theme)\nProgress::new(80.0).steps(5).build(&theme)", d1),
            CodeBoxSpec::new("prog-circle", "进度圈与仪表盘 (Circle & Dashboard)", "360° 圆角环形进度圈（含完成/异常居中图标）与底部 75° 缺口仪表盘矢量弧线。", "Progress::new(75.0).progress_type(ProgressType::Dashboard).size(88.0).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("progress_type", "进度形态", "ProgressType (Line | Circle | Dashboard)", "Line"),
            ApiRow::new("status", "状态颜色、Active 扫光与完成/错误图标", "ProgressStatus (Normal | Success | Exception | Active)", "Normal"),
            ApiRow::new("small / stroke_width", "Small 紧凑 6px 线高 / 自定义线宽", "bool / Option<f32>", "false / 8.0"),
            ApiRow::new("steps / gap_degree", "分段步骤数 / 仪表盘底部缺口角度", "Option<usize> / f32", "None / 75.0"),
        ],
        vec![
            TokenRow::new("default_color", "默认进度条填充色", "Color", "colorInfo (#1677FF)"),
            TokenRow::new("remaining_color", "未完成轨道填充色", "Color", "colorFillSecondary"),
        ],
    )
}

fn doc_result(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let (cur, title, sub, primary_lbl) = match s.result_status {
        ResultStatus::Success => ("Success", "Successfully Purchased Cloud Server ECS!", "Order number: 202612128828182881 · Cloud server configuration takes 1-5 minutes.", "Go Console"),
        ResultStatus::Warning => ("Warning", "There are some problems with your operation.", "Please review your quota settings before continuing deployment.", "Go Console"),
        ResultStatus::Error => ("Error", "Submission Failed", "Please check and modify the following information before resubmitting.", "Try Again"),
        ResultStatus::Forbidden403 | ResultStatus::Http403 => ("403", "403", "Sorry, you are not authorized to access this page.", "Back Home"),
        ResultStatus::NotFound404 | ResultStatus::Http404 => ("404", "404", "Sorry, the page you visited does not exist.", "Back Home"),
        ResultStatus::ServerError500 | ResultStatus::Http500 => ("500", "500", "Sorry, something went wrong.", "Back Home"),
        ResultStatus::Info => ("Info", "Your operation has been executed", "Cluster configuration sync has been queued and will finish shortly.", "Go Console"),
    };
    let demo = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "res-status-seg",
                vec![
                    SegmentedOption::new("Success", "Success"),
                    SegmentedOption::new("Info", "Info"),
                    SegmentedOption::new("Warning", "Warning"),
                    SegmentedOption::new("Error", "Error"),
                    SegmentedOption::new("403", "403"),
                    SegmentedOption::new("404", "404"),
                    SegmentedOption::new("500", "500"),
                ],
                cur,
            )
            .on_change(|st: &mut GalleryState, v, _| {
                st.result_status = match v {
                    "Info" => ResultStatus::Info,
                    "Warning" => ResultStatus::Warning,
                    "Error" => ResultStatus::Error,
                    "403" => ResultStatus::Forbidden403,
                    "404" => ResultStatus::NotFound404,
                    "500" => ResultStatus::ServerError500,
                    _ => ResultStatus::Success,
                };
            })
            .build(theme),
        )
        .child(
            ResultView::new(s.result_status, title)
                .sub_title(sub)
                .extra(Button::new(primary_lbl).key("res-go-btn").primary().build(theme))
                .extra(Button::new("Buy Again").key("res-buy-btn").build(theme))
                .build(theme),
        );

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("res-basic", "多状态操作结果与 403/404/500 异常页", "内置 72px 官方实心状态图标与 403 / 404 / 500 多色矢量插画，标题与副标题均支持鼠标拖选。", "ResultView::new(ResultStatus::NotFound404, \"404\")\n    .sub_title(\"Sorry, the page you visited does not exist.\")\n    .extra(Button::new(\"Back Home\").primary().build(&theme))\n    .build(&theme)", demo)],
        vec![
            ApiRow::new("status", "结果语义或 HTTP 异常状态码", "ResultStatus (Success | Info | Warning | Error | 403 | 404 | 500)", "Info"),
            ApiRow::new("title / sub_title", "24px 主标题与 14px 次级说明（支持拖选）", "String / Option<String>", "-"),
            ApiRow::new("extra", "底部居中操作按钮区（8px 间距）", "Vec<El>", "[]"),
        ],
        vec![
            TokenRow::new("icon_font_size", "结果大图标像素尺寸", "f32", "72.0"),
            TokenRow::new("title_font_size", "标题字号", "f32", "24.0"),
            TokenRow::new("subtitle_font_size", "副标题字号", "f32", "14.0"),
        ],
    )
}

fn doc_skeleton(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let sel = theme.primary.base.alpha(0.22);
    let demo = col()
        .gap(16.0)
        .child(
            Switch::new("skel-doc-sw", s.skeleton_loading)
                .checked_children("Skeleton")
                .unchecked_children("Content")
                .label("切换骨架屏状态")
                .on_change(|st: &mut GalleryState| st.skeleton_loading = !st.skeleton_loading)
                .build(theme),
        )
        .child(
            Skeleton::new()
                .loading(s.skeleton_loading)
                .active(true)
                .avatar(true)
                .rows(3)
                .child(
                    col()
                        .gap(6.0)
                        .selection_group(true)
                        .child(text("Ant Design, a design language").font(theme.font_lg_strong()).color(theme.color_text).selectable(true).selection_color(sel))
                        .child(text("We supply a series of design principles, practical patterns and high quality GPU components.").font(theme.font_base()).color(theme.color_text_secondary).selectable(true).selection_color(sel).wrap()),
                )
                .build(theme),
        );

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("skel-sub", "包含头像的动态扫光骨架切换", "1.4s GPU 渐变扫光占位（38% 标题条 + 16px 段落条 + 61% 末行），关闭开关切换为真实正文。", "Skeleton::new().loading(s.loading).active(true).avatar(true).rows(3).child(article).build(&theme)", demo)],
        vec![
            ApiRow::new("loading / active", "显示骨架态 / 开启 1.4s GPU 扫光动画", "bool", "true / true"),
            ApiRow::new("avatar / rows", "是否包含 40px 圆形头像占位 / 段落条行数", "bool / usize", "false / 3"),
        ],
        vec![
            TokenRow::new("gradient_from_color", "骨架占位条基底色", "Color", "colorFillSecondary"),
            TokenRow::new("title_height / paragraph_li_height", "标题与段落条高度", "f32", "16.0"),
        ],
    )
}

fn doc_spin(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = row()
        .gap(24.0)
        .center_y()
        .child(Spin::new().size(ComponentSize::Small).build(theme))
        .child(Spin::new().size(ComponentSize::Middle).build(theme))
        .child(Spin::new().size(ComponentSize::Large).build(theme));

    let d2 = col()
        .gap(12.0)
        .child(
            Switch::new("spin-doc-sw", s.spin_active)
                .label("切换卡片加载遮罩")
                .on_change(|st: &mut GalleryState| st.spin_active = !st.spin_active)
                .build(theme),
        )
        .child(
            Spin::new()
                .spinning(s.spin_active)
                .tip("Loading...")
                .wrap_content(
                    Alert::new("Alert message title")
                        .info()
                        .description("Further details about the context of this alert.")
                        .build(theme),
                    theme,
                ),
        );

    render_doc_page(
        meta, s, theme, true,
        vec![
            CodeBoxSpec::new("spin-sizes", "三种规格四瓣指示器", "1.2s GPU 旋转叠加 0.4s 交错透明度呼吸：Small (14px) / Middle (20px) / Large (32px)。", "Spin::new().size(ComponentSize::Large).build(&theme)", d1),
            CodeBoxSpec::new("spin-nested", "卡片容器内嵌加载遮罩 (wrap_content)", "开启 spinning 时自动柔化底层内容并居中覆盖半透明遮罩与高对比 tip 标签。", "Spin::new().spinning(s.loading).tip(\"Loading...\").wrap_content(card, &theme)", d2),
        ],
        vec![
            ApiRow::new("spinning", "是否为加载中状态", "bool", "true"),
            ApiRow::new("size", "指示器尺寸规格", "ComponentSize (Small | Middle | Large)", "Middle"),
            ApiRow::new("tip / wrap_content", "加载描述文案 / 包裹任意内容并叠加遮罩", "Option<String> / fn", "None"),
        ],
        vec![
            TokenRow::new("dot_size_sm", "小号指示器尺寸", "f32", "14.0"),
            TokenRow::new("dot_size", "默认指示器尺寸", "f32", "20.0"),
            TokenRow::new("dot_size_lg", "大号指示器尺寸", "f32", "32.0"),
        ],
    )
}

fn doc_watermark(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = Watermark::new(
        "Ant Design v6.7.3",
        col()
            .w_full()
            .h(184.0)
            .padding(24.0)
            .gap(12.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(text("鼠标穿透的 -22° 倾斜平铺水印层，内部按钮与文本交互均不受任何阻挡。").font(theme.font_base()).color(theme.color_text_secondary).wrap())
            .child(
                Button::new("水印下可点击按钮")
                    .key("wm-doc-btn")
                    .size(ComponentSize::Small)
                    .on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Success, "水印层完全穿透，点击生效！", tx))
                    .build(theme),
            ),
    )
    .build(theme);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("wm-basic", "基本平铺防泄密水印", "自动以 -22° 交错排布低透明度品牌或操作员标识文本，裁剪边界且不拦截鼠标事件。", "Watermark::new(\"Ant Design v6.7.3\", container).build(&theme)", demo)],
        vec![ApiRow::new("gap", "相邻水印标签间距", "f32", "96.0")],
        vec![
            TokenRow::new("rotate", "官方默认倾斜角度", "f32", "-22deg"),
            TokenRow::new("watermark_alpha", "水印文字不透明度", "f32", "0.12"),
        ],
    )
}

fn doc_affix(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = Affix::new(
        row()
            .w_full()
            .px(16.0)
            .py(12.0)
            .justify_between()
            .center_y()
            .child(text(if s.affixed { "状态：已吸顶固钉 (Elevated)" } else { "状态：常规文档流" }).font(theme.font_base()).color(theme.color_text_secondary))
            .child(Button::new(if s.affixed { "Unpin 取消固钉" } else { "Affix Top 切换固钉态" }).key("aff-doc-btn").primary().on_press(|st: &mut GalleryState| st.affixed = !st.affixed).build(theme)),
    )
    .affixed(s.affixed)
    .build(theme);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("affix-basic", "固定状态抬升容器", "固钉激活时自动附加 colorBgElevated 浮层表面、方向感知分割线与三级投影。", "Affix::new(bar).affixed(s.affixed).offset_top(0.0).build(&theme)", demo)],
        vec![
            ApiRow::new("affixed", "是否处于吸顶/吸底触发态", "bool", "false"),
            ApiRow::new("offset_top / offset_bottom", "吸顶或吸底偏移阈值（自动切换分割线边）", "Option<f32>", "Some(0.0) / None"),
        ],
        vec![
            TokenRow::new("color_bg_elevated", "固钉激活态抬升背景色", "Color", "colorBgElevated"),
            TokenRow::new("box_shadow_tertiary", "固钉激活态抬升投影", "[Shadow; 3]", "boxShadowTertiary"),
        ],
    )
}

fn doc_app(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let demo = BorderBeam::new(
        row()
            .w_full()
            .padding(18.0)
            .gap(16.0)
            .justify_between()
            .center_y()
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(4.0)
                    .child(text("AntApp + OverlayLayer + BorderBeam").font(theme.font_lg_strong()).color(theme.color_text))
                    .child(text("统一包裹根视图并按 Popups -> Modals -> Notifications -> Messages 四层顺序合成全部浮层，外框为 6s GPU 旋转流光 BorderBeam。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            )
            .child(
                row()
                    .gap(8.0)
                    .child(Button::new("全局 Toast").key("app-doc-toast").primary().on_press_tx(|st: &mut GalleryState, tx| st.messages.push_timed(NoticeKind::Success, "由 AntApp 顶层 OverlayLayer 渲染！", tx)).build(theme))
                    .child(Button::new("全局通知").key("app-doc-notif").on_press_tx(|st: &mut GalleryState, tx| st.notifications.open_timed(NoticeKind::Info, "AntApp 通知", "浮层在根容器 OverlayLayer 统一合成。", tx)).build(theme)),
            ),
    )
    .border_width(2.0)
    .duration(6.0)
    .build(theme);

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("app-root", "应用根容器与 GPU 流光边框 (AntApp & BorderBeam)", "无全局静态可变状态，所有浮层作为纯函数视图输出挂载至 AntApp；BorderBeam 使用 GPU 旋转锥形渐变实现连续流光。", "AntApp::new(shell, layer).build(&theme)\nBorderBeam::new(card).border_width(2.0).duration(6.0).build(&theme)", demo)],
        vec![
            ApiRow::new("AntApp::new(content, layer)", "合成主视图与四层浮层栈", "(El, OverlayLayer)", "-"),
            ApiRow::new("BorderBeam::border_width", "流光描边宽度", "f32", "1.5"),
            ApiRow::new("BorderBeam::colors / duration", "自定义流光双色 / 旋转周期（秒）", "(Color, Color) / f64", "primary -> hover / 6.0"),
        ],
        vec![TokenRow::new("color_bg_layout", "应用底层根背景色", "Color", "#F5F5F5 / #000000")],
    )
}

fn doc_config_provider(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let local_purple = ConfigProvider::new()
        .primary(PresetColor::Purple.seed())
        .dark(s.dark)
        .compact(true)
        .border_radius(10.0)
        .resolve();

    let demo = col()
        .gap(14.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Button::new("全局当前主题按钮").key("cfg-global-btn").primary().build(theme))
                .child(Tag::new(format!("Global Primary: {}", antd_rune::to_hex(theme.primary.base))).preset(s.preset).build(theme)),
        )
        .child(
            Card::new()
                .key("cfg-nested-card")
                .title("嵌套局部 ConfigProvider (Purple #722ED1 + Compact + Radius 10px)")
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(Button::new("局部紫色主按钮").key("cfg-local-btn").primary().build(&local_purple))
                        .child(Button::new("Filled 按钮").variant(ButtonVariant::Filled).color(ButtonColor::Primary).build(&local_purple))
                        .child(Tag::new("Nested Compact Token").preset(PresetColor::Purple).build(&local_purple)),
                )
                .build(&local_purple),
        );

    render_doc_page(
        meta, s, theme, false,
        vec![CodeBoxSpec::new("cfg-nested", "全局与局部子树主题嵌套覆盖", "无需 React Context 级联开销，在任意局部子树构造独立 ConfigProvider::new()...resolve() 即可覆盖品牌色、算法与圆角。", "let local = ConfigProvider::new().primary(PresetColor::Purple.seed()).compact(true).resolve();\nButton::new(\"Local\").primary().build(&local)", demo)],
        vec![
            ApiRow::new("primary", "设置品牌主色种子 (SeedToken::colorPrimary)", "Color", "#1677FF"),
            ApiRow::new("algorithms", "组合 Default / Dark / Compact 算法", "Vec<ThemeAlgorithm>", "[Default]"),
            ApiRow::new("border_radius / component_size", "覆盖全局圆角基准与默认控件尺寸", "f32 / ComponentSize", "6.0 / Middle"),
            ApiRow::new("motion", "开关全局动画（遵循 Reduce Motion）", "bool", "true"),
        ],
        vec![
            TokenRow::new("color_primary", "全局品牌种子主色", "Color", "#1677FF"),
            TokenRow::new("border_radius", "基础圆角基准", "f32", "6.0"),
        ],
    )
}
