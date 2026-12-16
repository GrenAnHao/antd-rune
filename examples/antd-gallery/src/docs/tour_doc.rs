//! Dedicated 1:1 Official Ant Design v6.7.3 `Tour 漫游式引导` documentation page.

use antd_rune::data_display::tour::{TourGap, TourPart};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct TourDocLocal {
    active_demo: u8,
    step: usize,
    variant_mode: u8,
    gap_offset: f32,
    gap_radius: f32,
}

impl TourDocLocal {
    fn gap_offset_or_default(&self) -> f32 {
        if self.gap_offset == 0.0 { 6.0 } else { self.gap_offset }
    }
    fn gap_radius_val(&self) -> f32 {
        if self.gap_offset == 0.0 { 2.0 } else { self.gap_radius }
    }
}

fn open_local_tour(g: &mut GalleryState, mode: u8, variant_mode: u8) {
    g.tour_open = false;
    mutate_doc::<TourDocLocal>(g, "tour", "state", |d| {
        d.active_demo = mode;
        d.step = 0;
        if variant_mode > 0 {
            d.variant_mode = variant_mode;
        }
    });
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_tour(meta, s, cx)
}

pub fn doc_tour(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: TourDocLocal = read_doc(cx, "state");

    // 1. Basic (`tour-basic` preserved with Tour::bind_target spotlight)
    let d_basic = col()
        .w_full()
        .items_start()
        .child(
            Button::new("Begin Tour")
                .key("tour-doc-start")
                .primary()
                .on_press(|g: &mut GalleryState| {
                    g.tour_open = true;
                    g.tour_step = 0;
                    mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0);
                })
                .build(cx),
        )
        .child(Divider::new().build(cx))
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Tour::bind_target(
                    cx,
                    "tour-doc-up",
                    Button::new("Upload").key("tour-doc-up").build(cx),
                ))
                .child(Tour::bind_target(
                    cx,
                    "tour-doc-save",
                    Button::new("Save").key("tour-doc-save").primary().build(cx),
                ))
                .child(Tour::bind_target(
                    cx,
                    "tour-doc-more",
                    Button::icon_only(&icons::ELLIPSIS).key("tour-doc-more").build(cx),
                )),
        );

    let tour_cover = col()
        .w_full()
        .h(92.0)
        .linear_gradient(0.7, &[(0.0, theme.primary.base), (1.0, PresetColor::Cyan.seed())])
        .center()
        .gap(4.0)
        .child(AntIcon::new(&icons::ROCKET).size(24.0).color(Color::WHITE).build(cx))
        .child(text("Ant Design v6 Onboarding").font(theme.font_strong()).color(Color::WHITE));

    Tour::new(
        "tour-doc-overlay",
        s.tour_open,
        s.tour_step,
        vec![
            TourStep::new("Upload File", "Put your files here.")
                .target("tour-doc-up")
                .placement(Placement::BottomLeft)
                .cover(tour_cover),
            TourStep::new("Save", "Save your changes.")
                .target("tour-doc-save")
                .placement(Placement::Top),
            TourStep::new("Other Actions", "Click to see other actions.")
                .target("tour-doc-more")
                .placement(Placement::Right),
        ],
    )
    .focus_return("tour-doc-start")
    .on_step(|g: &mut GalleryState, step, _| g.tour_step = step)
    .on_close(|g: &mut GalleryState, _| g.tour_open = false)
    .build(cx);

    // 2. Preserved `tour-variants`
    let d_variants = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(Tour::bind_target(
            cx,
            "tour-doc-nonmodal",
            Button::new("非模态引导 (mask=false)")
                .key("tour-doc-nonmodal")
                .on_press(|g: &mut GalleryState| open_local_tour(g, 1, 1))
                .build(cx),
        ))
        .child(Tour::bind_target(
            cx,
            "tour-doc-primary",
            Button::new("自定义紫色遮罩 + Primary")
                .key("tour-doc-primary")
                .primary()
                .on_press(|g: &mut GalleryState| open_local_tour(g, 1, 2))
                .build(cx),
        ))
        .child(Tour::bind_target(
            cx,
            "tour-doc-place",
            Button::new("方位演示 (Top / Right / Center)")
                .key("tour-doc-place")
                .on_press(|g: &mut GalleryState| open_local_tour(g, 1, 3))
                .build(cx),
        ));

    if local.active_demo == 1 {
        let (v_mask, v_color, v_type, v_steps) = match local.variant_mode {
            1 => (
                false,
                None,
                TourType::Default,
                vec![
                    TourStep::new("非模态引导 Step 1", "mask(false) 不阻塞背后按钮点击操作。").target("tour-doc-nonmodal").placement(Placement::Top),
                    TourStep::new("非模态引导 Step 2", "点击 Finish 或按 Escape 随时关闭。").target("tour-doc-primary").placement(Placement::Bottom),
                ],
            ),
            2 => (
                true,
                Some(rgba(40, 0, 255, 0.35)),
                TourType::Primary,
                vec![
                    TourStep::new("Primary 品牌卡片 + 紫蓝遮罩", "TourType::Primary 展示品牌主色卡片，mask_color 自定义半透明遮罩色彩。").target("tour-doc-primary").placement(Placement::Top),
                    TourStep::new("单步关闭遮罩 (step.mask(false))", "单一步骤可独立覆盖遮罩开关。").target("tour-doc-place").placement(Placement::Bottom).mask(false),
                ],
            ),
            _ => (
                true,
                None,
                TourType::Default,
                vec![
                    TourStep::new("Top 锚定", "placement(Placement::Top) 定位于目标正上方。").target("tour-doc-place").placement(Placement::Top),
                    TourStep::new("Right 锚定", "placement(Placement::Right) 定位于目标右侧。").target("tour-doc-nonmodal").placement(Placement::Right),
                    TourStep::new("居中无目标步骤", "不设置 target 时引导卡片自动在屏幕居中展示。"),
                ],
            ),
        };
        let mut tv = Tour::new("tour-doc-var", true, local.step, v_steps)
            .mask(v_mask)
            .tour_type(v_type)
            .on_step(|g: &mut GalleryState, step, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = step))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0));
        if let Some(mc) = v_color {
            tv = tv.mask_color(mc);
        }
        tv.build(cx);
    }

    // 3. Standalone `tour-non-modal`, `tour-placement`, `tour-mask`, `tour-indicator`, `tour-actions-render`, `tour-gap`
    let mk_target_bar = |prefix: &'static str, mode: u8, btn_txt: &'static str| {
        col()
            .w_full()
            .items_start()
            .child(
                Button::new(btn_txt)
                    .key(format!("{prefix}-start"))
                    .primary()
                    .on_press(move |g: &mut GalleryState| open_local_tour(g, mode, 0))
                    .build(cx),
            )
            .child(Divider::new().build(cx))
            .child(
                row()
                    .flex_wrap()
                    .gap(8.0)
                    .center_y()
                    .child(Tour::bind_target(
                        cx,
                        format!("{prefix}-t1"),
                        Button::new("Upload").key(format!("{prefix}-t1")).build(cx),
                    ))
                    .child(Tour::bind_target(
                        cx,
                        format!("{prefix}-t2"),
                        Button::new("Save").key(format!("{prefix}-t2")).primary().build(cx),
                    ))
                    .child(Tour::bind_target(
                        cx,
                        format!("{prefix}-t3"),
                        Button::icon_only(&icons::ELLIPSIS).key(format!("{prefix}-t3")).build(cx),
                    )),
            )
    };

    let d_non_modal = mk_target_bar("tour-nm", 2, "Begin non-modal Tour");
    let d_placement = mk_target_bar("tour-pl", 3, "Begin Tour");
    let d_mask = mk_target_bar("tour-mk", 4, "Begin Tour");
    let d_indicator = mk_target_bar("tour-ind", 5, "Begin Tour");
    let d_actions = mk_target_bar("tour-act", 6, "Begin Tour");

    let cur_offset = local.gap_offset_or_default();
    let cur_radius = local.gap_radius_val();
    let off_key = if (cur_offset - 2.0).abs() < 0.5 {
        "2"
    } else if (cur_offset - 14.0).abs() < 0.5 {
        "14"
    } else {
        "6"
    };
    let rad_key = if cur_radius < 0.5 {
        "0"
    } else if cur_radius > 6.0 {
        "12"
    } else {
        "2"
    };
    let d_gap = col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(text("Gap Offset:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(
                    Segmented::new(
                        "tour-gap-off-seg",
                        vec![
                            SegmentedOption::new("2", "2px"),
                            SegmentedOption::new("6", "6px"),
                            SegmentedOption::new("14", "14px"),
                        ],
                        off_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|g: &mut GalleryState, v, _| {
                        let px = match v { "2" => 2.0, "14" => 14.0, _ => 6.0 };
                        mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.gap_offset = px);
                    })
                    .build(cx),
                )
                .child(text("Gap Radius:").font(theme.font_sm()).color(theme.color_text_secondary))
                .child(
                    Segmented::new(
                        "tour-gap-rad-seg",
                        vec![
                            SegmentedOption::new("0", "0px"),
                            SegmentedOption::new("2", "2px"),
                            SegmentedOption::new("12", "12px"),
                        ],
                        rad_key,
                    )
                    .size(ComponentSize::Small)
                    .on_change(|g: &mut GalleryState, v, _| {
                        let px = match v { "0" => 0.0, "12" => 12.0, _ => 2.0 };
                        mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.gap_radius = px);
                    })
                    .build(cx),
                ),
        )
        .child(mk_target_bar("tour-gp", 7, "Begin Gap Tour"));

    match local.active_demo {
        2 => {
            Tour::new(
                "tour-doc-nm",
                true,
                local.step,
                vec![
                    TourStep::new("Upload File", "Put your files here.").target("tour-nm-t1").placement(Placement::BottomLeft),
                    TourStep::new("Save", "Save your changes.").target("tour-nm-t2").placement(Placement::BottomLeft),
                    TourStep::new("Other Actions", "Click to see other actions.").target("tour-nm-t3").placement(Placement::BottomLeft),
                ],
            )
            .mask(false)
            .tour_type(TourType::Primary)
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        3 => {
            Tour::new(
                "tour-doc-pl",
                true,
                local.step,
                vec![
                    TourStep::new("Center", "未绑定 target 时显示在视口正中央。"),
                    TourStep::new("Right", "定位在目标元素右侧。").target("tour-pl-t1").placement(Placement::Right),
                    TourStep::new("Top", "定位在目标元素顶部。").target("tour-pl-t2").placement(Placement::Top),
                ],
            )
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        4 => {
            Tour::new(
                "tour-doc-mk",
                true,
                local.step,
                vec![
                    TourStep::new("全局青色遮罩", "mask_color 定制聚光灯外围透光遮罩色彩。").target("tour-mk-t1"),
                    TourStep::new("单步紫蓝遮罩", "step.mask_color 仅针对当前步骤替换遮罩色。").target("tour-mk-t2").mask_color(rgba(40, 0, 255, 0.4)),
                    TourStep::new("单步关闭遮罩", "step.mask(false) 临时关闭本步遮罩。").target("tour-mk-t1").mask(false),
                ],
            )
            .mask_color(rgba(80, 200, 220, 0.4))
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        5 => {
            Tour::new(
                "tour-doc-ind",
                true,
                local.step,
                vec![
                    TourStep::new("自定义指示器 1", "indicators_render 返回数字进度文本替代圆点。").target("tour-ind-t1"),
                    TourStep::new("自定义指示器 2", "同步感知 current 与 total 步数。").target("tour-ind-t2"),
                ],
            )
            .indicators_render(|cur, total, cx| {
                text(format!("{} / {}", cur + 1, total))
                    .font(cx.theme().font_sm())
                    .color(cx.theme().primary.base)
            })
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        6 => {
            Tour::new(
                "tour-doc-act",
                true,
                local.step,
                vec![
                    TourStep::new("自定义操作栏 1", "actions_render 包裹默认动作区并追加“跳过引导”按钮。").target("tour-act-t1"),
                    TourStep::new("自定义操作栏 2", "通过 ActionsRenderInfo 访问 current 与 total。").target("tour-act-t2"),
                ],
            )
            .actions_render(|origin, info, cx| {
                row()
                    .gap(6.0)
                    .center_y()
                    .child(
                        Button::new("Skip")
                            .key(format!("tour-act-skip-{}", info.current))
                            .size(ComponentSize::Small)
                            .on_press(|g: &mut GalleryState| {
                                mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0);
                            })
                            .build(cx),
                    )
                    .child(origin)
            })
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        7 => {
            let gcfg = TourGap::default().offset(cur_offset).radius(cur_radius);
            Tour::new(
                "tour-doc-gp",
                true,
                local.step,
                vec![
                    TourStep::new("可调聚光灯间距", format!("当前 Gap offset={cur_offset}px, radius={cur_radius}px。")).target("tour-gp-t1"),
                    TourStep::new("平滑尺寸插值", "切换步骤时聚光灯挖孔从 Target A 平滑滑移并缩放至 Target B。").target("tour-gp-t2"),
                ],
            )
            .gap(gcfg)
            .parts(PartModifiers::<TourPart>::default())
            .on_step(|g: &mut GalleryState, st, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.step = st))
            .on_close(|g: &mut GalleryState, _| mutate_doc::<TourDocLocal>(g, "tour", "state", |d| d.active_demo = 0))
            .build(cx);
        }
        _ => {}
    }

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("tour-basic", "基本漫游引导（聚光灯滑移 / 封面 / Escape）", "点击 Begin Tour 依次锚定 Upload / Save / More，支持聚光灯挖孔平滑过渡、封面与焦点归还。", "Tour::new(\"tour\", s.open, s.step, steps).focus_return(\"start\").on_step(...).build(cx)", d_basic),
            CodeBoxSpec::new("tour-variants", "模态变体与品牌主色 (Primary & Color Mask)", "快速体验非模态、Primary 主色引导卡片及多层方位组合。", "Tour::new(\"tour\", open, step, steps).mask(false).tour_type(TourType::Primary).build(cx)", d_variants),
            CodeBoxSpec::new("tour-non-modal", "非模态引导 (mask = false)", "对照官方 non-modal.tsx：无遮罩阻挡，允许用户在引导期间直接操作背后页面控件。", "Tour::new(\"nm\", open, step, steps).mask(false).build(cx)", d_non_modal),
            CodeBoxSpec::new("tour-placement", "引导方位控制 (Placement)", "对照官方 placement.tsx：支持居中无目标及 Right / Top / Bottom 等十二方位。", "TourStep::new(\"Right\", desc).target(\"id\").placement(Placement::Right)", d_placement),
            CodeBoxSpec::new("tour-mask", "自定义遮罩颜色与单步覆盖 (Mask)", "对照官方 mask.tsx：支持全局 .mask_color(...) 与单步 .mask(false) / .mask_color(...)。", "Tour::new(\"mk\", open, step, steps).mask_color(rgba(80,200,220,0.4)).build(cx)", d_mask),
            CodeBoxSpec::new("tour-indicator", "自定义步骤指示器 (indicatorsRender)", "对照官方 indicator.tsx：自定义进度文案或自定义进度节点渲染。", "Tour::new(\"ind\", open, step, steps).indicators_render(|cur, total, cx| ...).build(cx)", d_indicator),
            CodeBoxSpec::new("tour-actions-render", "自定义操作栏 (actionsRender)", "对照官方 actions-render.tsx：包覆默认按钮并在动作区追加额外操作按钮。", "Tour::new(\"act\", open, step, steps).actions_render(|orig, info, cx| ...).build(cx)", d_actions),
            CodeBoxSpec::new("tour-gap", "可调节聚光灯高亮间距与圆角 (TourGap)", "对照官方 gap.tsx：实时调节聚光灯镂空边界留白 offset 与圆角 radius。", "Tour::new(\"gp\", open, step, steps).gap(TourGap::default().offset(14.0).radius(12.0)).build(cx)", d_gap),
        ],
        vec![
            ApiRow::new("Tour::bind_target", "绑定目标布局矩形以启用聚光灯平滑滑移挖孔", "fn(&UiCtx, target_key, El) -> El", "-"),
            ApiRow::new("gap / TourStep::gap", "聚光灯挖孔边界留白 (offset_x/y) 与圆角 (radius)", "TourGap", "6.0 / 2.0"),
            ApiRow::new("mask / mask_color", "是否开启暗色挖孔遮罩（false 即非模态）及自定义遮罩色", "bool / Option<Color>", "true / colorBgMask"),
            ApiRow::new("tour_type", "卡片风格（Default 中性 | Primary 主色）", "TourType", "Default"),
            ApiRow::new("actions_render / indicators_render", "自定义底部操作区与步骤指示器渲染", "Fn(..., &UiCtx) -> El", "None"),
            ApiRow::new("parts", "语义化结构样式覆盖", "PartModifiers<TourPart>", "Default"),
            ApiRow::new("focus_return / on_step / on_close", "关闭归还焦点、切换步骤与完成/Escape 回调", "String / Fn", "-"),
        ],
        vec![
            TokenRow::new("border_radius_lg", "引导卡片圆角（定宽 320px）", "f32", "8.0"),
            TokenRow::new("closeBtnSize", "关闭按钮槽位尺寸", "f32", "22.0"),
            TokenRow::new("box_shadow_secondary", "引导卡片抬升阴影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)"),
        ],
    )
}
