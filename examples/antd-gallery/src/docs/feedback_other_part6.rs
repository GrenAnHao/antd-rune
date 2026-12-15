//! Part 6 of Feedback & Other doc pages: extra Parity demos for `popconfirm`, `progress`,
//! `result`, `skeleton`, `spin`, and `watermark`.

use antd_rune::prelude::*;
use rune::{col, el, row, text};

use crate::code_box::CodeBoxSpec;
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct Part6State {
    popc_shift_open: bool,
    skel_list_loading: bool,
    spin_delay_on: bool,
    wm_modal_open: bool,
    wm_drawer_open: bool,
    wm_noinherit_drawer: bool,
}

impl Part6State {
    fn read(cx: &UiCtx) -> Self {
        read_doc(cx, "p6")
    }
}

pub(super) fn popconfirm_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part6State::read(cx);

    let d_locale = Popconfirm::uncontrolled(
        "popc-loc-demo",
        "Are you sure?",
        Button::new("Localized Popconfirm").key("popc-loc-btn").build(cx),
    )
    .ok_text("Yes")
    .cancel_text("No")
    .build(cx);

    let d_promise = Popconfirm::uncontrolled(
        "popc-promise-demo",
        "Title",
        Button::new("Open Popconfirm with Promise (1.2s)").key("popc-promise-btn").primary().build(cx),
    )
    .description("Open Popconfirm with Promise")
    .async_confirm(1.2)
    .build(cx);

    let d_shift = col()
        .key("popc-shift-box")
        .w(280.0)
        .h(120.0)
        .padding(12.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .fill(theme.color_fill_alter)
        .justify_between()
        .child(
            Popconfirm::new(
                "popc-shift-demo",
                st.popc_shift_open,
                "Edge clamped confirmation?",
                Button::new("Shift Popconfirm")
                    .key("popc-shift-btn")
                    .size(ComponentSize::Small)
                    .on_press(|g: &mut GalleryState| {
                        mutate_doc::<Part6State>(g, "popconfirm", "p6", |d| d.popc_shift_open = !d.popc_shift_open);
                    })
                    .build(cx),
            )
            .placement(Placement::TopLeft)
            .boundary_key("popc-shift-box")
            .on_confirm(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "popconfirm", "p6", |d| d.popc_shift_open = false))
            .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "popconfirm", "p6", |d| d.popc_shift_open = false))
            .build(cx),
        )
        .child(text("boundary_key 限定边界内防裁切。").font(theme.font_sm()).color(theme.color_text_secondary));

    vec![
        CodeBoxSpec::new("popc-locale", "国际化与自定义按钮文案", "支持 AntLocale 默认文本或通过 ok_text / cancel_text 覆写按钮文字。", "Popconfirm::uncontrolled(\"p\", \"Sure?\", btn).ok_text(\"Yes\").cancel_text(\"No\").build(cx)", d_locale),
        CodeBoxSpec::new("popc-shift", "边缘对齐防裁切 (shift)", "限定 boundary_key 时自动翻转平移以保持在视口/容器内。", "Popconfirm::new(\"p\", open, \"Sure?\", btn).boundary_key(\"box\").build(cx)", d_shift),
        CodeBoxSpec::new("popc-promise", "异步 Promise 自动 Loading 关闭", "非受控 async_confirm(secs) 自动显示确认按钮 Loading 并在完成后自动关闭。", "Popconfirm::uncontrolled(\"p\", \"Title\", btn).async_confirm(1.2).build(cx)", d_promise),
    ]
}

pub(super) fn progress_extra_boxes(s: &GalleryState, cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();

    let d_dyn = col()
        .gap(12.0)
        .child(Progress::new(s.progress_pct).build(cx))
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Progress::new(s.progress_pct).progress_type(ProgressType::Circle).size(84.0).build(cx))
                .child(
                    ButtonGroup::new()
                        .child(Button::new("-10%").key("prog-dyn-dec").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct - 10.0).max(0.0)).build(cx))
                        .child(Button::new("+10%").key("prog-dyn-inc").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct + 10.0).min(100.0)).build(cx))
                        .build(cx),
                ),
        );

    let d_seg = col()
        .gap(12.0)
        .child(Progress::new(60.0).success_percent(30.0).build(cx))
        .child(Progress::new(85.0).segments(vec![(30.0, theme.success.base), (60.0, theme.primary.base), (85.0, theme.warning.base)]).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .child(Progress::new(60.0).progress_type(ProgressType::Circle).success_percent(30.0).size(88.0).build(cx))
                .child(Progress::new(60.0).progress_type(ProgressType::Dashboard).success_percent(30.0).size(88.0).build(cx)),
        );

    let d_size = col()
        .gap(10.0)
        .child(Progress::new(50.0).line_size(300.0, 20.0).build(cx))
        .child(Progress::new(50.0).line_size(200.0, 12.0).build(cx))
        .child(Progress::new(50.0).small(true).build(cx))
        .child(
            row()
                .gap(14.0)
                .center_y()
                .child(Progress::new(50.0).progress_type(ProgressType::Circle).size(80.0).build(cx))
                .child(Progress::new(50.0).progress_type(ProgressType::Circle).size(32.0).show_info(false).build(cx)),
        );

    let d_info_pos = col()
        .gap(10.0)
        .child(Progress::new(40.0).info_position(ProgressPercentAlign::Start, ProgressPercentType::Outer).build(cx))
        .child(Progress::new(55.0).info_position(ProgressPercentAlign::Center, ProgressPercentType::Outer).build(cx))
        .child(Progress::new(60.0).info_position(ProgressPercentAlign::End, ProgressPercentType::Inner).build(cx))
        .child(Progress::new(80.0).info_position(ProgressPercentAlign::Start, ProgressPercentType::Inner).build(cx));

    vec![
        CodeBoxSpec::new("prog-dynamic", "动态展示", "会动的进度条才是好进度条，支持线形与环形同步变更。", "Progress::new(pct).build(cx)", d_dyn),
        CodeBoxSpec::new("prog-segment", "多色彩分段与成功叠层", "支持 success_percent 与多段 segments 自定义分段色。", "Progress::new(60.0).success_percent(30.0).build(cx)", d_seg),
        CodeBoxSpec::new("prog-size", "多种尺寸规格 (size)", "line_size(width, height) 支持自由配置线宽与高度。", "Progress::new(50.0).line_size(300.0, 20.0).build(cx)", d_size),
        CodeBoxSpec::new("prog-info-position", "进度数值内外与对齐方位", "支持 Start / Center / End × Outer / Inner 组合定位。", "Progress::new(60.0).info_position(ProgressPercentAlign::End, ProgressPercentType::Inner).build(cx)", d_info_pos),
    ]
}

pub(super) fn result_preset_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let mk = |status: ResultStatus, title: &str, sub: &str, btn: &str| {
        ResultView::new(status, title)
            .sub_title(sub)
            .extra(Button::new(btn).primary().build(cx))
            .build(cx)
    };
    vec![
        CodeBoxSpec::new(
            "res-success",
            "Success 成功结果",
            "用于展示一系列操作任务已成功完成。",
            "ResultView::new(ResultStatus::Success, \"Successfully Purchased...\").build(cx)",
            mk(ResultStatus::Success, "Successfully Purchased Cloud Server ECS!", "Order number: 2017182818828182881 Cloud server configuration takes 1-5 minutes.", "Go Console"),
        ),
        CodeBoxSpec::new(
            "res-info",
            "Info 提示结果",
            "展示处理结果。",
            "ResultView::new(ResultStatus::Info, \"Your operation has been executed\").build(cx)",
            mk(ResultStatus::Info, "Your operation has been executed", "Cluster sync queued.", "Go Console"),
        ),
        CodeBoxSpec::new(
            "res-warning",
            "Warning 警告结果",
            "警告类型的结果。",
            "ResultView::new(ResultStatus::Warning, \"There are some problems...\").build(cx)",
            mk(ResultStatus::Warning, "There are some problems with your operation.", "Please check your quota.", "Go Console"),
        ),
        CodeBoxSpec::new(
            "res-403",
            "403 无权限",
            "你没有此页面的访问权限。",
            "ResultView::new(ResultStatus::Forbidden403, \"403\").build(cx)",
            mk(ResultStatus::Forbidden403, "403", "Sorry, you are not authorized to access this page.", "Back Home"),
        ),
        CodeBoxSpec::new(
            "res-404",
            "404 页面不存在",
            "此页面未找到。",
            "ResultView::new(ResultStatus::NotFound404, \"404\").build(cx)",
            mk(ResultStatus::NotFound404, "404", "Sorry, the page you visited does not exist.", "Back Home"),
        ),
        CodeBoxSpec::new(
            "res-500",
            "500 服务器错误",
            "服务器发生了错误。",
            "ResultView::new(ResultStatus::ServerError500, \"500\").build(cx)",
            mk(ResultStatus::ServerError500, "500", "Sorry, something went wrong.", "Back Home"),
        ),
    ]
}

pub(super) fn skeleton_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part6State::read(cx);
    let loading = !st.skel_list_loading;

    let d_basic = Skeleton::new().active(false).rows(3).build(cx);
    let d_active = Skeleton::new().active(true).rows(3).build(cx);
    let d_list = col()
        .gap(12.0)
        .child(
            row().gap(8.0).center_y()
                .child(
                    Switch::new("skel-list-sw", loading)
                        .label("Loading")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<Part6State>(g, "skeleton", "p6", |d| d.skel_list_loading = !d.skel_list_loading);
                        })
                        .build(cx),
                )
                .child(text("Switch off to show loaded list cards").font(theme.font_sm()).color(theme.color_text_secondary)),
        )
        .children((0..3).map(|i| {
            Skeleton::new()
                .key(format!("skel-list-{i}"))
                .loading(loading)
                .active(true)
                .avatar(true)
                .rows(2)
                .child(
                    col()
                        .padding(8.0)
                        .gap(4.0)
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split)
                        .child(text(format!("ant design part {}", i + 1)).font(theme.font_lg_strong()).color(theme.color_text))
                        .child(text("Ant Design, a design language for background applications.").font(theme.font_base()).color(theme.color_text_secondary)),
                )
                .build(cx)
        }));

    vec![
        CodeBoxSpec::new("skel-basic", "基本用法", "最简单的占位效果（无动画静态骨架）。", "Skeleton::new().active(false).build(cx)", d_basic),
        CodeBoxSpec::new("skel-active", "动画效果", "显示 1.4s 线性渐变扫光动画（自动遵循 theme.motion 开关）。", "Skeleton::new().active(true).build(cx)", d_active),
        CodeBoxSpec::new("skel-list", "列表骨架切换", "在列表条目中切换骨架占位与实际卡片内容。", "Skeleton::new().loading(loading).avatar(true).child(item).build(cx)", d_list),
    ]
}

pub(super) fn spin_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part6State::read(cx);

    let d_delay = col()
        .gap(12.0)
        .child(
            Spin::new()
                .key("spin-doc-delay")
                .spinning(st.spin_delay_on)
                .delay(500)
                .content(
                    Alert::new("Alert message title")
                        .info()
                        .description("Further details about the context of this alert.")
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("spin-delay-sw", st.spin_delay_on)
                        .label("Loading state (500ms debounce)")
                        .on_change(|g: &mut GalleryState| {
                            mutate_doc::<Part6State>(g, "spin", "p6", |d| d.spin_delay_on = !d.spin_delay_on);
                        })
                        .build(cx),
                )
                .child(text("延迟 500ms 显示 Spin，快速关闭可取消闪烁").font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    vec![CodeBoxSpec::new(
        "spin-delay",
        "延迟防抖 (delay = 500ms)",
        "延迟显示 loading 效果。当 spinning 状态在 delay 时间内结束时，不会显示 loading 闪烁。",
        "Spin::new().spinning(s.loading).delay(500).content(alert).build(cx)",
        d_delay,
    )]
}

pub(super) fn watermark_extra_boxes(cx: &UiCtx) -> Vec<CodeBoxSpec> {
    let theme = cx.theme();
    let st = Part6State::read(cx);

    let d_multi = Watermark::multi_line(
        ["Ant Design", "Happy Working"],
        el().w_full()
            .h(180.0)
            .padding(24.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(text("Multi-line watermark array.").font(theme.font_base()).color(theme.color_text_secondary)),
    )
    .build(cx);

    let d_img = Watermark::brand_logo(
        130.0,
        30.0,
        el().w_full()
            .h(180.0)
            .padding(24.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_container)
            .border(1.0, theme.color_border_secondary)
            .child(text("Image logo watermark rendered cleanly offline via IconSource.").font(theme.font_base()).color(theme.color_text_secondary)),
    )
    .opacity(0.28)
    .build(cx);

    let placeholder = || {
        el().w_full()
            .h(140.0)
            .center()
            .radius(theme.border_radius)
            .fill(theme.color_fill_alter)
            .child(text("A mock height").font(theme.font_base()).color(theme.color_text_secondary))
    };

    let d_portal = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(Button::new("Show in Modal (inherit=true)").key("wm-portal-mod").primary().on_press(|g: &mut GalleryState| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_modal_open = true)).build(cx))
                .child(Button::new("Show in Drawer (inherit=true)").key("wm-portal-drw").primary().on_press(|g: &mut GalleryState| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_drawer_open = true)).build(cx))
                .child(Button::new("Drawer (inherit=false)").key("wm-portal-nodrw").on_press(|g: &mut GalleryState| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_noinherit_drawer = true)).build(cx)),
        )
        .child(
            Watermark::new("Ant Design", el())
                .key("wm-p-inh")
                .inherit(true)
                .build_scoped(cx, |wcx| {
                    Modal::new("wm-p-dlg", st.wm_modal_open, "Watermark Modal", placeholder())
                        .on_ok(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_modal_open = false))
                        .on_cancel(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_modal_open = false))
                        .build(wcx);
                    Drawer::new("wm-p-drw", st.wm_drawer_open, "Watermark Drawer", placeholder())
                        .on_close(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_drawer_open = false))
                        .build(wcx);
                    el().w_full().h(64.0).padding(12.0).radius(theme.border_radius).border(1.0, theme.color_border_secondary).child(text("Scoped area with inherit=true").font(theme.font_sm()).color(theme.color_text_secondary))
                }),
        )
        .child(
            Watermark::new("Ant Design", el())
                .key("wm-p-noinh")
                .inherit(false)
                .build_scoped(cx, |wcx| {
                    Drawer::new("wm-p-nodrw", st.wm_noinherit_drawer, "No-Inherit Drawer", placeholder())
                        .on_close(|g: &mut GalleryState, _| mutate_doc::<Part6State>(g, "watermark", "p6", |d| d.wm_noinherit_drawer = false))
                        .build(wcx);
                    el().w_full().h(48.0).padding(12.0).radius(theme.border_radius).border(1.0, theme.color_border_secondary).child(text("Scoped area with inherit=false").font(theme.font_sm()).color(theme.color_text_secondary))
                }),
        );

    vec![
        CodeBoxSpec::new("wm-multi-line", "多行水印", "通过 multi_line 构造多行文本印章。", "Watermark::multi_line([\"Ant Design\", \"Happy Working\"], box).build(cx)", d_multi),
        CodeBoxSpec::new("wm-image", "图片水印", "使用 brand_logo / with_image 渲染矢量图形水印。", "Watermark::brand_logo(130.0, 30.0, box).build(cx)", d_img),
        CodeBoxSpec::new("wm-portal", "弹窗/抽屉水印继承 (inherit)", "build_scoped 默认将水印透传至内部打开的 Modal / Drawer（inherit(false) 可关闭）。", "Watermark::new(\"Ant\", el()).inherit(true).build_scoped(cx, |wcx| { ... })", d_portal),
    ]
}
