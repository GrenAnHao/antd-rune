//! Part 3 of Feedback & Other doc pages: `progress`, `result`, `skeleton`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use super::{mutate_demo, read_demo};
use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

// ─────────────────────────────────────────────────────────────────────────────
// 7. Progress
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_progress(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (dash_gap, dash_place) = (d.prog_dash_gap, d.prog_dash_place);

    let d1 = col()
        .gap(12.0)
        .child(Progress::new(s.progress_pct).build(cx))
        .child(Progress::new(50.0).status(ProgressStatus::Active).build(cx))
        .child(Progress::new(70.0).status(ProgressStatus::Exception).build(cx))
        .child(Progress::new(100.0).build(cx))
        .child(Progress::new(50.0).show_info(false).build(cx))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .child(Button::new("-10%").key("prog-dec").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct - 10.0).max(0.0)).build(cx))
                        .child(Button::new("+10%").key("prog-inc").size(ComponentSize::Small).on_press(|st: &mut GalleryState| st.progress_pct = (st.progress_pct + 10.0).min(100.0)).build(cx))
                        .build(cx),
                )
                .child(text(format!("当前动态进度：{:.0}%", s.progress_pct)).font(theme.font_sm()).color(theme.color_text_secondary)),
        );

    let d2 = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(18.0)
                .center_y()
                .child(Progress::new(s.progress_pct).progress_type(ProgressType::Circle).size(96.0).build(cx))
                .child(Progress::new(70.0).progress_type(ProgressType::Circle).status(ProgressStatus::Exception).size(96.0).build(cx))
                .child(Progress::new(100.0).progress_type(ProgressType::Circle).size(96.0).build(cx))
                .child(Progress::new(75.0).progress_type(ProgressType::Circle).size(68.0).build(cx)),
        )
        .child(
            col()
                .gap(8.0)
                .child(Progress::new(30.0).small(true).build(cx))
                .child(Progress::new(50.0).small(true).status(ProgressStatus::Active).build(cx))
                .child(Progress::new(70.0).small(true).status(ProgressStatus::Exception).build(cx))
                .child(Progress::new(100.0).small(true).build(cx)),
        );

    let gap_key = if (dash_gap - 50.0).abs() < 1.0 { "50" } else if (dash_gap - 100.0).abs() < 1.0 { "100" } else { "75" };
    let place_key = match dash_place {
        ProgressGapPlacement::Bottom => "bottom",
        ProgressGapPlacement::Top => "top",
        ProgressGapPlacement::Start => "start",
        ProgressGapPlacement::End => "end",
    };
    let d3 = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(text("gapDegree:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(
                    Segmented::new(
                        "prog-dash-gap-seg",
                        vec![SegmentedOption::new("50", "50°"), SegmentedOption::new("75", "75°"), SegmentedOption::new("100", "100°")],
                        gap_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "progress", |d| d.prog_dash_gap = match v { "50" => 50.0, "100" => 100.0, _ => 75.0 }))
                    .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(text("gapPlacement:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(
                    Segmented::new(
                        "prog-dash-pl-seg",
                        vec![
                            SegmentedOption::new("bottom", "bottom"),
                            SegmentedOption::new("top", "top"),
                            SegmentedOption::new("start", "start"),
                            SegmentedOption::new("end", "end"),
                        ],
                        place_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|st: &mut GalleryState, v, _| {
                        mutate_demo(st, "progress", |d| {
                            d.prog_dash_place = match v {
                                "top" => ProgressGapPlacement::Top,
                                "start" => ProgressGapPlacement::Start,
                                "end" => ProgressGapPlacement::End,
                                _ => ProgressGapPlacement::Bottom,
                            };
                        });
                    })
                    .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(20.0)
                .center_y()
                .child(Progress::new(s.progress_pct).progress_type(ProgressType::Dashboard).gap_degree(dash_gap).gap_placement(dash_place).size(104.0).build(cx))
                .child(Progress::new(75.0).progress_type(ProgressType::Dashboard).gap_degree(30.0).size(104.0).build(cx)),
        );

    let (c_blue, c_green, c_gold, c_coral) = (hex(0x108EE9), hex(0x87D068), hex(0xFFE58F), hex(0xFFCCC7));
    let d4 = col()
        .gap(14.0)
        .child(Progress::new(99.9).stroke_gradient(c_blue, c_green).build(cx))
        .child(Progress::new(50.0).status(ProgressStatus::Active).stroke_gradient(c_blue, c_green).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(Progress::new(90.0).progress_type(ProgressType::Circle).size(88.0).stroke_gradient(c_blue, c_green).build(cx))
                .child(Progress::new(93.0).progress_type(ProgressType::Circle).size(88.0).stroke_gradient_stops(vec![(0.0, c_green), (0.5, c_gold), (1.0, c_coral)]).build(cx))
                .child(Progress::new(90.0).progress_type(ProgressType::Dashboard).size(88.0).stroke_gradient(c_blue, c_green).build(cx)),
        );

    let d5 = col()
        .gap(12.0)
        .child(Progress::new(50.0).steps(3).build(cx))
        .child(Progress::new(s.progress_pct).steps(5).stroke_color(theme.success.base).build(cx))
        .child(Progress::new(60.0).steps(5).step_colors(vec![theme.success.base, theme.success.base, theme.error.base]).build(cx))
        .child(Progress::new(60.0).success_percent(30.0).build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(Progress::new(60.0).progress_type(ProgressType::Circle).steps(8).size(84.0).build(cx))
                .child(Progress::new(60.0).progress_type(ProgressType::Circle).success_percent(30.0).size(84.0).build(cx)),
        );

    let d6 = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(Progress::new(75.0).progress_type(ProgressType::Circle).size(88.0).format_fn(|p, _| format!("{p:.0} Days")).build(cx))
                .child(Progress::new(100.0).progress_type(ProgressType::Circle).size(88.0).format("Done").build(cx))
                .child(Progress::new(75.0).progress_type(ProgressType::Circle).stroke_linecap(ProgressLineCap::Butt).size(88.0).build(cx)),
        )
        .child(Progress::new(60.0).percent_position(ProgressPercentAlign::End, ProgressPercentType::Inner).build(cx))
        .child(Progress::new(45.0).percent_position(ProgressPercentAlign::Start, ProgressPercentType::Outer).stroke_linecap(ProgressLineCap::Square).build(cx));

    let mut prog_demos = vec![
        CodeBoxSpec::new("prog-line", "标准进度条与动态调节", "默认 8px 胶囊轨道，Active 态含 2.4s GPU 扫光动画，100% 自动切换绿色完成图标。", "Progress::new(50.0).status(ProgressStatus::Active).build(&theme)", d1),
        CodeBoxSpec::new("prog-circle", "进度圈与小型进度条", "360° 圆角环形进度圈（含完成/异常居中图标）与 6px Small 紧凑线形条。", "Progress::new(75.0).progress_type(ProgressType::Circle).size(96.0).build(&theme)", d2),
        CodeBoxSpec::new("prog-dashboard", "仪表盘与缺口方位", "交互式切换 gapDegree 与四方向 gapPlacement (bottom / top / start / end)。", "Progress::new(70.0).progress_type(ProgressType::Dashboard).gap_degree(75.0).gap_placement(ProgressGapPlacement::Bottom).build(&theme)", d3),
        CodeBoxSpec::new("prog-gradient", "自定义渐变色进度条与环", "线形使用原生 GPU 线性渐变，环形/仪表盘采用 sRGB 空间多段插值无暗沉渐变。", "Progress::new(99.9).stroke_gradient(hex(0x108EE9), hex(0x87D068)).build(&theme)", d4),
        CodeBoxSpec::new("prog-steps", "步骤条、步骤圈与分段进度", "支持 steps 离散砖块（含逐格独立配色）、圆形步骤环及 success_percent 双段叠层。", "Progress::new(60.0).steps(5).step_colors(vec![green, green, red]).build(&theme)\nProgress::new(60.0).success_percent(30.0).build(&theme)", d5),
        CodeBoxSpec::new("prog-format", "自定义文字、边缘形状与数值位置", "支持 format_fn 自定义文案、Butt/Square 端点形状以及 Inner/Outer 数值位置。", "Progress::new(75.0).progress_type(ProgressType::Circle).format_fn(|p, _| format!(\"{p:.0} Days\")).build(&theme)", d6),
    ];
    prog_demos.extend(super::part6::progress_extra_boxes(s, cx));

    render_doc_page(
        meta, s, cx, true,
        prog_demos,
        vec![
            ApiRow::new("progress_type", "进度形态", "ProgressType (Line | Circle | Dashboard)", "Line"),
            ApiRow::new("status", "状态色、Active 扫光与完成/错误图标", "ProgressStatus (Normal | Success | Exception | Active)", "Normal"),
            ApiRow::new("stroke_color / stroke_gradient", "纯色或线性/环形多段渐变色", "Color / Vec<(f32, Color)>", "colorInfo"),
            ApiRow::new("steps / step_colors", "步骤段数（支持线形与环形）与逐段色表", "Option<usize> / Option<Vec<Color>>", "None"),
            ApiRow::new("success_percent", "成功已完成分段百分比", "Option<f32>", "None"),
            ApiRow::new("gap_degree / gap_placement", "仪表盘缺口角度与缺口方位", "f32 / ProgressGapPlacement", "75.0 / Bottom"),
            ApiRow::new("format / percent_position", "自定义文案函数 / 数值内外与水平位置", "Fn / (Align, Type)", "Outer End"),
            ApiRow::new("stroke_linecap / rail_color", "边缘形状 / 未完成轨道背景色", "ProgressLineCap / Color", "Round / colorFillSecondary"),
        ],
        vec![
            TokenRow::new("defaultColor", "默认进度条填充色", "Color", "colorInfo (#1677FF)"),
            TokenRow::new("remainingColor", "未完成轨道填充色", "Color", "colorFillSecondary"),
            TokenRow::new("lineBorderRadius", "线形胶囊圆角", "f32", "100 (capsule)"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. Result
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_result(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let (cur, title, sub, primary_lbl) = match s.result_status {
        ResultStatus::Success => ("Success", "Successfully Purchased Cloud Server ECS!", "Order number: 202612128828182881 · Cloud server configuration takes 1-5 minutes.", "Go Console"),
        ResultStatus::Warning => ("Warning", "There are some problems with your operation.", "Please review your quota settings before continuing deployment.", "Go Console"),
        ResultStatus::Error => ("Error", "Submission Failed", "Please check and modify the following information before resubmitting.", "Try Again"),
        ResultStatus::Forbidden403 | ResultStatus::Http403 => ("403", "403", "Sorry, you are not authorized to access this page.", "Back Home"),
        ResultStatus::NotFound404 | ResultStatus::Http404 => ("404", "404", "Sorry, the page you visited does not exist.", "Back Home"),
        ResultStatus::ServerError500 | ResultStatus::Http500 => ("500", "500", "Sorry, something went wrong.", "Back Home"),
        ResultStatus::Info => ("Info", "Your operation has been executed", "Cluster configuration sync has been queued and will finish shortly.", "Go Console"),
    };

    let mut result_card = ResultView::new(s.result_status, title)
        .sub_title(sub)
        .extra(Button::new(primary_lbl).key("res-go-btn").primary().on_press_tx(move |st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Info, format!("Result Action: {primary_lbl}"), tx)).build(cx))
        .extra(Button::new("Buy Again").key("res-buy-btn").on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "已重新发起操作请求", tx)).build(cx));

    if s.result_status == ResultStatus::Error {
        let sel = theme.primary.base.alpha(0.22);
        result_card = result_card
            .child(text("The content you submitted has the following error:").font(theme.font_lg_strong()).color(theme.color_text).selectable(true).selection_color(sel))
            .child(row().gap(8.0).center_y().child(AntIcon::new(&icons::CLOSE_CIRCLE).size(14.0).color(theme.error.base).build(cx)).child(text("Your account has been frozen.").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel)))
            .child(row().gap(8.0).center_y().child(AntIcon::new(&icons::CLOSE_CIRCLE).size(14.0).color(theme.error.base).build(cx)).child(text("Your account is not yet eligible to apply.").font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel)));
    }

    let d1 = col()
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
            .build(cx),
        )
        .child(result_card.build(cx));

    let d2 = ResultView::new(ResultStatus::Info, "Great, we have done all the operations!")
        .icon(AntIcon::new(&icons::SMILE).size(72.0).color(theme.primary.base).build(cx))
        .extra(Button::new("Next").key("res-custom-next").primary().on_press_tx(|st: &mut GalleryState, tx| st.feedback.message.push_timed(NoticeKind::Success, "进入下一步流程", tx)).build(cx))
        .build(cx);

    let mut res_demos = super::part6::result_preset_boxes(cx);
    res_demos.push(CodeBoxSpec::new("res-basic", "多状态结果页交互切换与错误明细", "内置 72px 官方实心状态图标与 403/404/500 多色矢量插画，切换 Error 态展示官方底部错误明细卡片。", "ResultView::new(ResultStatus::NotFound404, \"404\")\n    .sub_title(\"Sorry, the page you visited does not exist.\")\n    .extra(Button::new(\"Back Home\").primary().build(&theme))\n    .build(&theme)", d1));
    res_demos.push(CodeBoxSpec::new("res-custom", "自定义 Icon 结果页", "通过 .icon(El) 覆盖默认状态图形，展示自定义 Smile 图标与操作按钮。", "ResultView::new(ResultStatus::Info, \"Great!\")\n    .icon(AntIcon::new(&icons::SMILE).size(72.0).color(theme.primary.base).build(&theme))\n    .build(&theme)", d2));

    render_doc_page(
        meta, s, cx, false,
        res_demos,
        vec![
            ApiRow::new("status", "结果语义或 HTTP 异常状态码", "ResultStatus (Success | Info | Warning | Error | 403 | 404 | 500)", "Info"),
            ApiRow::new("title / sub_title", "24px 主标题与 14px 次级说明（支持拖选）", "String / Option<String>", "-"),
            ApiRow::new("icon", "自定义中心状态图标或插画节点", "Option<El>", "None"),
            ApiRow::new("extra / child", "底部居中操作按钮区 / 错误明细内容区", "Vec<El>", "[]"),
        ],
        vec![
            TokenRow::new("iconFontSize", "结果大图标像素尺寸", "f32", "72.0"),
            TokenRow::new("titleFontSize", "标题字号", "f32", "24.0"),
            TokenRow::new("subtitleFontSize", "副标题字号", "f32", "14.0"),
            TokenRow::new("extraMargin", "操作区顶部间距", "f32", "24.0"),
        ],
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. Skeleton
// ─────────────────────────────────────────────────────────────────────────────

pub(super) fn doc_skeleton(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let d = read_demo(cx);
    let (skel_round, skel_active, el_active, el_block, el_size, el_btn_shape, el_av_shape) = (
        d.skel_round,
        d.skel_active,
        d.skel_el_active,
        d.skel_el_block,
        d.skel_el_size,
        d.skel_el_btn_shape,
        d.skel_el_av_shape,
    );
    let sel = theme.primary.base.alpha(0.22);

    let d1 = col()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .child(row().gap(6.0).center_y().child(Switch::new("skel-sw-act", skel_active).label("Active 扫光动画").on_change(|st: &mut GalleryState| mutate_demo(st, "skeleton", |d| d.skel_active = !d.skel_active)).build(cx)).child(text("Active 扫光").font(theme.font_sm()).color(theme.color_text_secondary)))
                .child(row().gap(6.0).center_y().child(Switch::new("skel-sw-rnd", skel_round).label("Round 圆角段落").on_change(|st: &mut GalleryState| mutate_demo(st, "skeleton", |d| d.skel_round = !d.skel_round)).build(cx)).child(text("Round 圆角").font(theme.font_sm()).color(theme.color_text_secondary))),
        )
        .child(Skeleton::new().active(skel_active).round(skel_round).avatar(true).rows(4).build(cx));

    let d2 = col()
        .gap(16.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Switch::new("skel-doc-sw", s.skeleton_loading).checked_children("Skeleton").unchecked_children("Content").label("切换骨架屏与真实内容").on_change(|st: &mut GalleryState| st.skeleton_loading = !st.skeleton_loading).build(cx))
                .child(text("切换骨架屏与真实内容").font(theme.font_sm()).color(theme.color_text_secondary)),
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
                .build(cx),
        );

    let sz_key = match el_size { ComponentSize::Small => "Small", ComponentSize::Middle => "Middle", ComponentSize::Large => "Large" };
    let btn_sh_key = match el_btn_shape { SkeletonShape::Default => "Default", SkeletonShape::Round => "Round", SkeletonShape::Circle => "Circle", SkeletonShape::Square => "Square" };
    let av_sh_key = match el_av_shape { SkeletonShape::Square => "Square", _ => "Circle" };
    let d3 = col()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(SkeletonButton::new().active(el_active).size(el_size).shape(el_btn_shape).block(el_block).build(cx))
                .child(SkeletonAvatar::new().active(el_active).size(el_size).shape(el_av_shape).build(cx))
                .child(SkeletonInput::new().active(el_active).size(el_size).block(el_block).build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(SkeletonImage::new().active(el_active).build(cx))
                .child(SkeletonNode::new().active(el_active).child(AntIcon::new(&icons::BAR_CHART).size(36.0).color(theme.color_text_quaternary).build(cx)).build(cx)),
        )
        .child(el().w_full().h(1.0).fill(theme.color_split))
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(row().gap(6.0).center_y().child(Switch::new("skel-el-act", el_active).label("Active").on_change(|st: &mut GalleryState| mutate_demo(st, "skeleton", |d| d.skel_el_active = !d.skel_el_active)).build(cx)).child(text("Active").font(theme.font_sm()).color(theme.color_text_secondary)))
                .child(row().gap(6.0).center_y().child(Switch::new("skel-el-blk", el_block).label("Block").on_change(|st: &mut GalleryState| mutate_demo(st, "skeleton", |d| d.skel_el_block = !d.skel_el_block)).build(cx)).child(text("Block").font(theme.font_sm()).color(theme.color_text_secondary)))
                .child(
                    Segmented::new("skel-el-sz", vec![SegmentedOption::new("Small", "Small"), SegmentedOption::new("Middle", "Middle"), SegmentedOption::new("Large", "Large")], sz_key)
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "skeleton", |d| d.skel_el_size = match v { "Small" => ComponentSize::Small, "Large" => ComponentSize::Large, _ => ComponentSize::Middle }))
                        .build(cx),
                )
                .child(
                    Segmented::new("skel-el-bsh", vec![SegmentedOption::new("Default", "Default"), SegmentedOption::new("Round", "Round"), SegmentedOption::new("Circle", "Circle"), SegmentedOption::new("Square", "Square")], btn_sh_key)
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "skeleton", |d| d.skel_el_btn_shape = match v { "Round" => SkeletonShape::Round, "Circle" => SkeletonShape::Circle, "Square" => SkeletonShape::Square, _ => SkeletonShape::Default }))
                        .build(cx),
                )
                .child(
                    Segmented::new("skel-el-ash", vec![SegmentedOption::new("Circle", "Avatar Circle"), SegmentedOption::new("Square", "Avatar Square")], av_sh_key)
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, v, _| mutate_demo(st, "skeleton", |d| d.skel_el_av_shape = if v == "Square" { SkeletonShape::Square } else { SkeletonShape::Circle }))
                        .build(cx),
                ),
        );

    let mut skel_demos = super::part6::skeleton_extra_boxes(cx);
    skel_demos.extend([
        CodeBoxSpec::new("skel-complex", "复杂组合、动画与圆角段落", "支持 avatar 头像占位、4 行段落条、active 1.4s GPU 扫光与 round 胶囊圆角。", "Skeleton::new().active(true).round(true).avatar(true).rows(4).build(&theme)", d1),
        CodeBoxSpec::new("skel-sub", "包含子组件切换", "loading(true) 渲染占位骨架，关闭开关后无缝切换为真实正文。", "Skeleton::new().loading(s.loading).avatar(true).rows(3).child(article).build(&theme)", d2),
        CodeBoxSpec::new("skel-element", "按钮 / 头像 / 输入框 / 图像 / 自定义节点", "独立原子骨架组件 SkeletonButton / SkeletonAvatar / SkeletonInput / SkeletonImage / SkeletonNode，实时调节尺寸与形状。", "SkeletonButton::new().active(true).shape(SkeletonShape::Round).build(&theme)\nSkeletonInput::new().active(true).build(&theme)\nSkeletonImage::new().active(true).build(&theme)", d3),
    ]);

    render_doc_page(
        meta, s, cx, true,
        skel_demos,
        vec![
            ApiRow::new("loading / active / round", "显示骨架态 / 1.4s 扫光动画 / 胶囊圆角", "bool", "true / true / false"),
            ApiRow::new("avatar / title / rows", "头像占位 / 标题条 / 段落行数", "bool / bool / usize", "false / true / 3"),
            ApiRow::new("SkeletonButton / Avatar", "独立按钮与头像占位（支持 size / shape / block）", "struct", "Middle / Default"),
            ApiRow::new("SkeletonInput / Image / Node", "独立输入框、图像与自定义节点占位", "struct", "96x96"),
        ],
        vec![
            TokenRow::new("gradientFromColor", "骨架占位条基底色", "Color", "colorFillSecondary"),
            TokenRow::new("titleHeight / paragraphLiHeight", "标题与段落条高度", "f32", "16.0"),
            TokenRow::new("blockRadius", "默认矩形圆角", "f32", "borderRadiusSM (4.0)"),
        ],
    )
}
