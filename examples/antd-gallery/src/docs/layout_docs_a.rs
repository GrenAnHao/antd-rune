//! Dedicated 1:1 Official Ant Design v6 docs for Layout Part A (`divider`, `flex`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct FlexLocal { is_vert: bool, just_str: String, align_str: String, gap_mode: String, gap_px: f32 }
impl Default for FlexLocal {
    fn default() -> Self {
        Self { is_vert: false, just_str: "flex-start".into(), align_str: "flex-start".into(), gap_mode: "small".into(), gap_px: 18.0 }
    }
}

pub fn doc_divider(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let para = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed nonne merninisti licere mihi ista probare, quae sunt a te dicta? Refert tamen, quo modo.";

    // 1. Horizontal (solid + dashed)
    let d_horiz = col()
        .w_full()
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-h-solid").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-h-dashed").dashed(true).build(cx))
        .child(Paragraph::new(para).build(cx));

    // 2. With text & orientationMargin
    let d_text = col()
        .w_full()
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-t-center").text("Text").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-t-left").orientation(DividerOrientation::Left).text("Left Text").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-t-right").orientation(DividerOrientation::Right).text("Right Text").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-t-m0").orientation(DividerOrientation::Left).orientation_margin(0.0).text("Left Text margin with 0").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-t-r50").orientation(DividerOrientation::Right).orientation_margin(50.0).text("Right Text margin with 50px").build(cx))
        .child(Paragraph::new(para).build(cx));

    // 3. Size (v5.25.0: small / medium / large)
    let d_size = col()
        .w_full()
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-sz-sm").size(ComponentSize::Small).build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-sz-md").size(ComponentSize::Middle).build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-sz-lg").size(ComponentSize::Large).build(cx))
        .child(Paragraph::new(para).build(cx));

    // 4. Plain text style
    let d_plain = col()
        .w_full()
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().plain(true).text("Text").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().orientation(DividerOrientation::Left).plain(true).text("Left Text").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().orientation(DividerOrientation::Right).plain(true).text("Right Text").build(cx))
        .child(Paragraph::new(para).build(cx));

    // 5. Variant (v5.20.0: solid / dotted / dashed with custom borderColor)
    let green = hex(0x7CB305);
    let d_variant = col()
        .w_full()
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-v-solid").variant(DividerVariant::Solid).color(green).text("Solid").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-v-dotted").variant(DividerVariant::Dotted).color(green).text("Dotted").build(cx))
        .child(Paragraph::new(para).build(cx))
        .child(Divider::new().key("div-v-dashed").variant(DividerVariant::Dashed).color(green).text("Dashed").build(cx))
        .child(Paragraph::new(para).build(cx));

    // 6. Vertical inline divider
    let d_vert = row()
        .center_y()
        .child(Text::new("Text").build(cx))
        .child(Divider::vertical().build(cx))
        .child(Link::new("Link").key("div-v-lnk1").on_press(|st: &mut GalleryState| st.feedback.message.info("Clicked Link 1")).build(cx))
        .child(Divider::vertical().build(cx))
        .child(Link::new("Link").key("div-v-lnk2").on_press(|st: &mut GalleryState| st.feedback.message.info("Clicked Link 2")).build(cx));

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("div-horiz", "水平分割线", "默认为水平实线分割线，开启 dashed(true) 切换为虚线样式。", "Divider::new().build(&theme)\nDivider::new().dashed(true).build(&theme)", d_horiz),
            CodeBoxSpec::new("div-text", "带文字的分割线", "分割线中带有文字，支持 Left / Center / Right 方位以及 orientation_margin 精确边缘距离。", "Divider::new().orientation(DividerOrientation::Left).orientation_margin(0.0).text(\"Left\").build(&theme)", d_text),
            CodeBoxSpec::new("div-size", "设置分割线的间距大小", "通过 size(ComponentSize::{Small, Middle, Large}) 分别设置 8px / 16px / 24px 纵向间距。", "Divider::new().size(ComponentSize::Small).build(&theme)", d_size).ribbon("5.25.0"),
            CodeBoxSpec::new("div-plain", "分割文字使用正文样式", "开启 plain(true) 使分割线内的文字呈现普通正文 14px / 400 字重。", "Divider::new().plain(true).text(\"Plain Text\").build(&theme)", d_plain),
            CodeBoxSpec::new("div-variant", "变体 (Solid / Dotted / Dashed)", "支持 Solid 实线、Dotted 点线与 Dashed 虚线变体，并支持 .color(...) 自定义描边色。", "Divider::new().variant(DividerVariant::Dotted).color(hex(0x7CB305)).text(\"Dotted\").build(&theme)", d_variant).ribbon("5.20.0"),
            CodeBoxSpec::new("div-vert", "垂直分割线", "使用 Divider::vertical() 设置为行内垂直分割线，适用于表格操作列。", "Divider::vertical().build(&theme)", d_vert),
        ],
        vec![
            ApiRow::new("orientation / title_placement", "嵌套标题位置", "DividerOrientation (Left | Center | Right)", "Center"),
            ApiRow::new("orientation_margin", "标题距最近左右边界的像素宽度（0 隐藏该侧线条）", "Option<f32>", "None (5%)"),
            ApiRow::new("variant", "分割线变体（实线、虚线、点线）(5.20.0)", "DividerVariant (Solid | Dashed | Dotted)", "Solid"),
            ApiRow::new("size", "水平分割线纵向间距大小 (5.25.0)", "Option<ComponentSize>", "Middle"),
            ApiRow::new("dashed / plain", "是否虚线 / 文字是否使用正文样式", "bool", "false"),
            ApiRow::new("color", "自定义分割线描边颜色", "Option<Color>", "theme.color_split"),
        ],
        vec![
            TokenRow::new("color_split", "分割线描边颜色", "Color", "rgba(5,5,5,0.06)"),
            TokenRow::new("margin_xs / margin / margin_lg", "Small / Middle / Large 纵向外边距", "f32", "8 / 16 / 24"),
            TokenRow::new("font_size_lg", "非 plain 嵌入标题字号", "f32", "16.0"),
        ],
    )
}

pub fn doc_flex(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let local: FlexLocal = read_doc(cx, "flex");
    let is_vert = local.is_vert;
    let just_str = local.just_str;
    let align_str = local.align_str;
    let gap_mode = local.gap_mode;
    let gap_px = local.gap_px;

    let justify = match just_str.as_str() {
        "center" => FlexJustify::Center,
        "flex-end" => FlexJustify::End,
        "space-between" => FlexJustify::SpaceBetween,
        "space-around" => FlexJustify::SpaceAround,
        "space-evenly" => FlexJustify::SpaceEvenly,
        _ => FlexJustify::Start,
    };
    let align = match align_str.as_str() {
        "flex-start" => FlexAlign::Start,
        "flex-end" => FlexAlign::End,
        _ => FlexAlign::Center,
    };
    let gap = match gap_mode.as_str() {
        "small" => FlexGap::Small,
        "middle" => FlexGap::Middle,
        "large" => FlexGap::Large,
        _ => FlexGap::Px(gap_px),
    };

    // 1. Basic horizontal/vertical toggle (demo/basic.tsx)
    let d_basic = col()
        .w_full()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "flex-dir-rg",
                vec![
                    ChoiceOption::new("horizontal", "horizontal"),
                    ChoiceOption::new("vertical", "vertical"),
                ],
                if is_vert { "vertical" } else { "horizontal" },
            )
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<FlexLocal>(st, "flex", "flex", |f| f.is_vert = v == "vertical");
            })
            .build(cx),
        )
        .child(
            Flex::new()
                .key("flex-basic-box")
                .vertical(is_vert)
                .full_width(true)
                .children((0..4).map(|i| {
                    let c = if i % 2 == 0 { theme.primary.base.alpha(0.75) } else { theme.primary.base };
                    if is_vert {
                        el().w(170.0).h(54.0).fill(c)
                    } else {
                        el().w(0.0).grow(1.0).h(54.0).fill(c)
                    }
                }))
                .build(cx),
        );

    // 2. Align & Justify interactive matrix (demo/align.tsx)
    let d_align = col()
        .w_full()
        .gap(12.0)
        .child(Paragraph::new("Select justify :").build(cx))
        .child(
            Segmented::new(
                "flex-just-seg",
                vec![
                    SegmentedOption::new("flex-start", "flex-start"),
                    SegmentedOption::new("center", "center"),
                    SegmentedOption::new("flex-end", "flex-end"),
                    SegmentedOption::new("space-between", "space-between"),
                    SegmentedOption::new("space-around", "space-around"),
                    SegmentedOption::new("space-evenly", "space-evenly"),
                ],
                just_str,
            )
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<FlexLocal>(st, "flex", "flex", |f| f.just_str = v.to_owned());
            })
            .build(cx),
        )
        .child(Paragraph::new("Select align :").build(cx))
        .child(
            Segmented::new(
                "flex-align-seg",
                vec![
                    SegmentedOption::new("flex-start", "flex-start"),
                    SegmentedOption::new("center", "center"),
                    SegmentedOption::new("flex-end", "flex-end"),
                ],
                align_str,
            )
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<FlexLocal>(st, "flex", "flex", |f| f.align_str = v.to_owned());
            })
            .build(cx),
        )
        .child(
            el().w_full()
                .h(120.0)
                .radius(theme.border_radius)
                .border(1.0, hex(0x40A9FF))
                .child(
                    Flex::new()
                        .key("flex-align-stage")
                        .full_width(true)
                        .justify(justify)
                        .align(align)
                        .child(Button::new("Primary").key("flex-al-b1").primary().build(cx))
                        .child(Button::new("Primary").key("flex-al-b2").primary().build(cx))
                        .child(Button::new("Primary").key("flex-al-b3").primary().build(cx))
                        .child(Button::new("Primary").key("flex-al-b4").primary().build(cx))
                        .build(cx)
                        .h_full(),
                ),
        );

    // 3. Gap (small / middle / large / custom Slider, demo/gap.tsx)
    let d_gap = col()
        .w_full()
        .gap(10.0)
        .child(
            RadioGroup::new(
                "flex-gap-rg",
                vec![
                    ChoiceOption::new("small", "small"),
                    ChoiceOption::new("middle", "middle"),
                    ChoiceOption::new("large", "large"),
                    ChoiceOption::new("customize", "customize"),
                ],
                gap_mode.clone(),
            )
            .on_change(|st: &mut GalleryState, v, _| {
                mutate_doc::<FlexLocal>(st, "flex", "flex", |f| f.gap_mode = v.to_owned());
            })
            .build(cx),
        )
        .children((gap_mode == "customize").then(|| {
            Slider::new("flex-gap-sl", gap_px)
                .range(0.0, 48.0)
                .step(2.0)
                .on_change(|st: &mut GalleryState, v, _| {
                    mutate_doc::<FlexLocal>(st, "flex", "flex", |f| f.gap_px = v);
                })
                .build(cx)
        }))
        .child(
            Flex::new()
                .gap(gap)
                .wrap(true)
                .child(Button::new("Primary").primary().build(cx))
                .child(Button::new("Default").build(cx))
                .child(Button::new("Dashed").dashed().build(cx))
                .child(Button::new("Link").link_btn().build(cx))
                .build(cx),
        );

    // 4. Wrap (demo/wrap.tsx) + Combination card (demo/combination.tsx)
    let d_wrap = Flex::new()
        .wrap(true)
        .gap(FlexGap::Small)
        .children((1..=14).map(|i| Button::new(format!("Button {i}")).primary().size(ComponentSize::Small).build(cx)))
        .build(cx);

    let d_combo = el()
        .w_full()
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .fill(theme.color_bg_container)
        .clip_x()
        .child(
            Flex::new()
                .full_width(true)
                .justify(FlexJustify::SpaceBetween)
                .child(
                    el().w(168.0)
                        .h(120.0)
                        .fill(theme.primary.bg)
                        .center()
                        .child(AntIcon::new(&icons::ANT_DESIGN).size(42.0).color(theme.primary.base).build(cx)),
                )
                .child(
                    Flex::new()
                        .vertical(true)
                        .justify(FlexJustify::SpaceBetween)
                        .align(FlexAlign::End)
                        .child(Title::new("“antd is an enterprise-class UI design language and GPU UI library.”", 5).build(cx))
                        .child(
                            Button::new("Get Started")
                                .primary()
                                .on_press(|st: &mut GalleryState| st.open_doc("overview"))
                                .build(cx),
                        )
                        .build(cx)
                        .grow(1.0)
                        .min_w(0.0)
                        .padding(16.0),
                )
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("flex-basic", "基本布局 (水平 / 垂直切换)", "通过 vertical(true | false) 实时切换水平或垂直弹性排列方向。", "Flex::new().vertical(is_vert).full_width(true).children(...).build(&theme)", d_basic),
            CodeBoxSpec::new("flex-align", "主轴与交叉轴对齐方式", "实时切换 6 种 FlexJustify 与 3 种 FlexAlign 组合预览对齐效果。", "Flex::new().justify(FlexJustify::SpaceBetween).align(FlexAlign::Center).build(&theme)", d_align),
            CodeBoxSpec::new("flex-gap", "设置间隙 (预设与自定义像素)", "支持 Small (8px) / Middle (16px) / Large (24px) 及 FlexGap::Px(f32) 自由滑块调节。", "Flex::new().gap(FlexGap::Middle).build(&theme)", d_gap),
            CodeBoxSpec::new("flex-wrap", "自动换行 (Wrap)", "开启 .wrap(true) 使超长按钮组根据容器宽度自动换行。", "Flex::new().wrap(true).gap(FlexGap::Small).children(...).build(&theme)", d_wrap),
            CodeBoxSpec::new("flex-combo", "嵌套组合卡片布局", "水平与垂直 Flex 嵌套组合实现图文分栏卡片与底部右对齐按钮。", "Flex::new().child(cover).child(Flex::new().vertical(true).justify(FlexJustify::SpaceBetween)...).build(&theme)", d_combo),
        ],
        vec![
            ApiRow::new("vertical", "主轴是否垂直方向", "bool", "false"),
            ApiRow::new("wrap", "是否多行自动换行", "bool", "false"),
            ApiRow::new("justify", "主轴对齐方式", "FlexJustify (Start | Center | End | SpaceBetween | SpaceAround | SpaceEvenly)", "Start"),
            ApiRow::new("align", "交叉轴对齐方式", "FlexAlign (Stretch | Start | Center | End | Baseline)", "Stretch"),
            ApiRow::new("gap", "预设或自定义像素间距", "FlexGap (Small | Middle | Large | Px(f32))", "None"),
            ApiRow::new("full_width", "是否横向撑满父容器 (w_full)", "bool", "false"),
        ],
        vec![TokenRow::new("padding_xs / padding / padding_lg", "Small / Middle / Large 对应间距", "f32", "8 / 16 / 24")],
    )
}
