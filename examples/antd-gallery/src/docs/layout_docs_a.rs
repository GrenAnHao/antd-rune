//! Dedicated 1:1 Official Ant Design v6 docs for Layout Part A (`divider`, `flex`, `grid`, `layout`).

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

thread_local! {
    static FLEX_VERTICAL: RefCell<bool> = const { RefCell::new(false) };
    static FLEX_JUSTIFY: RefCell<String> = RefCell::new("space-between".into());
    static FLEX_ALIGN: RefCell<String> = RefCell::new("center".into());
    static FLEX_GAP_MODE: RefCell<String> = RefCell::new("small".into());
    static FLEX_GAP_CUSTOM: RefCell<f32> = const { RefCell::new(18.0) };
    static GRID_VGUTTER: RefCell<f32> = const { RefCell::new(12.0) };
    static GRID_COL_COUNT: RefCell<f32> = const { RefCell::new(4.0) };
    static LAYOUT_CUSTOM_COLLAPSED: RefCell<bool> = const { RefCell::new(false) };
    static LAYOUT_TOP_MENU: RefCell<String> = RefCell::new("nav1".into());
    static LAYOUT_SIDER_MENU: RefCell<String> = RefCell::new("m1".into());
}

pub fn doc_divider(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let para = "Ant Design 企业级中后台设计体系标准段落文本，用于区隔章节与视觉分组。";

    // 1. Horizontal (solid + dashed)
    let d_horiz = col()
        .w_full()
        .gap(2.0)
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-h-solid").build(theme))
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-h-dashed").dashed(true).build(theme))
        .child(Paragraph::new(para).build(theme));

    // 2. With text & orientationMargin
    let d_text = col()
        .w_full()
        .gap(2.0)
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-t-center").text("Text").build(theme))
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-t-left").orientation(DividerOrientation::Left).text("Left Text").build(theme))
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-t-right").orientation(DividerOrientation::Right).text("Right Text").build(theme))
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-t-m0").orientation(DividerOrientation::Left).orientation_margin(0.0).text("Left Text with 0 orientationMargin").build(theme))
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().key("div-t-r50").orientation(DividerOrientation::Right).orientation_margin(50.0).text("Right Text with 50px orientationMargin").build(theme));

    // 3. Size (v5.25.0: small / medium / large)
    let d_size = col()
        .w_full()
        .child(Text::new("上方文本段落 — Small (8px) 间距").secondary().build(theme))
        .child(Divider::new().key("div-sz-sm").size(ComponentSize::Small).build(theme))
        .child(Text::new("中间文本段落 — Medium (16px) 间距").secondary().build(theme))
        .child(Divider::new().key("div-sz-md").size(ComponentSize::Middle).build(theme))
        .child(Text::new("下方文本段落 — Large (24px) 间距").secondary().build(theme))
        .child(Divider::new().key("div-sz-lg").size(ComponentSize::Large).build(theme))
        .child(Text::new("底部正文内容").secondary().build(theme));

    // 4. Plain text style
    let d_plain = col()
        .w_full()
        .gap(2.0)
        .child(Paragraph::new(para).build(theme))
        .child(Divider::new().plain(true).text("Text").build(theme))
        .child(Divider::new().orientation(DividerOrientation::Left).plain(true).text("Left Text").build(theme))
        .child(Divider::new().orientation(DividerOrientation::Right).plain(true).text("Right Text").build(theme));

    // 5. Variant (v5.20.0: solid / dotted / dashed with custom borderColor)
    let green = hex(0x7CB305);
    let d_variant = col()
        .w_full()
        .gap(2.0)
        .child(Divider::new().key("div-v-solid").variant(DividerVariant::Solid).color(green).text("Solid").build(theme))
        .child(Divider::new().key("div-v-dotted").variant(DividerVariant::Dotted).color(green).text("Dotted").build(theme))
        .child(Divider::new().key("div-v-dashed").variant(DividerVariant::Dashed).color(green).text("Dashed").build(theme));

    // 6. Vertical inline divider
    let d_vert = row()
        .center_y()
        .child(Text::new("Text").build(theme))
        .child(Divider::vertical().build(theme))
        .child(Link::new("编辑").on_press(|st: &mut GalleryState| st.messages.info("点击 编辑")).build(theme))
        .child(Divider::vertical().build(theme))
        .child(Link::new("发布").on_press(|st: &mut GalleryState| st.messages.info("点击 发布")).build(theme))
        .child(Divider::vertical().dashed(true).build(theme))
        .child(Link::new("归档").on_press(|st: &mut GalleryState| st.messages.info("点击 归档")).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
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

pub fn doc_flex(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let is_vert = FLEX_VERTICAL.with(|c| *c.borrow());
    let just_str = FLEX_JUSTIFY.with(|c| c.borrow().clone());
    let align_str = FLEX_ALIGN.with(|c| c.borrow().clone());
    let gap_mode = FLEX_GAP_MODE.with(|c| c.borrow().clone());
    let gap_px = FLEX_GAP_CUSTOM.with(|c| *c.borrow());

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
            .on_change(|_st: &mut GalleryState, v, _| {
                FLEX_VERTICAL.with(|c| *c.borrow_mut() = v == "vertical");
            })
            .build(theme),
        )
        .child(
            Flex::new()
                .key("flex-basic-box")
                .vertical(is_vert)
                .full_width(true)
                .children((0..4).map(|i| {
                    let c = if i % 2 == 0 { theme.primary.base } else { theme.primary.hover };
                    if is_vert {
                        el().w_full().h(36.0).fill(c)
                    } else {
                        el().w(0.0).grow(1.0).h(54.0).fill(c)
                    }
                }))
                .build(theme),
        );

    // 2. Align & Justify interactive matrix (demo/align.tsx)
    let d_align = col()
        .w_full()
        .gap(10.0)
        .child(Text::new("Select justify:").secondary().build(theme))
        .child(
            Segmented::new(
                "flex-just-seg",
                vec![
                    SegmentedOption::new("flex-start", "start"),
                    SegmentedOption::new("center", "center"),
                    SegmentedOption::new("flex-end", "end"),
                    SegmentedOption::new("space-between", "between"),
                    SegmentedOption::new("space-around", "around"),
                    SegmentedOption::new("space-evenly", "evenly"),
                ],
                just_str,
            )
            .size(ComponentSize::Small)
            .on_change(|_st: &mut GalleryState, v, _| {
                FLEX_JUSTIFY.with(|c| *c.borrow_mut() = v.to_owned());
            })
            .build(theme),
        )
        .child(Text::new("Select align:").secondary().build(theme))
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
            .size(ComponentSize::Small)
            .on_change(|_st: &mut GalleryState, v, _| {
                FLEX_ALIGN.with(|c| *c.borrow_mut() = v.to_owned());
            })
            .build(theme),
        )
        .child(
            el().w_full()
                .h(108.0)
                .px(12.0)
                .radius(theme.border_radius)
                .border(1.0, theme.primary.base)
                .child(
                    Flex::new()
                        .key("flex-align-stage")
                        .full_width(true)
                        .justify(justify)
                        .align(align)
                        .child(Button::new("Primary").primary().size(ComponentSize::Small).build(theme))
                        .child(Button::new("Primary").primary().size(ComponentSize::Small).build(theme))
                        .child(Button::new("Primary").primary().size(ComponentSize::Small).build(theme))
                        .child(Button::new("Primary").primary().size(ComponentSize::Small).build(theme))
                        .build(theme)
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
            .on_change(|_st: &mut GalleryState, v, _| {
                FLEX_GAP_MODE.with(|c| *c.borrow_mut() = v.to_owned());
            })
            .build(theme),
        )
        .children((gap_mode == "customize").then(|| {
            Slider::new("flex-gap-sl", gap_px)
                .range(0.0, 48.0)
                .step(2.0)
                .on_change(|_st: &mut GalleryState, v, _| {
                    FLEX_GAP_CUSTOM.with(|c| *c.borrow_mut() = v);
                })
                .build(theme)
        }))
        .child(
            Flex::new()
                .gap(gap)
                .wrap(true)
                .child(Button::new("Primary").primary().build(theme))
                .child(Button::new("Default").build(theme))
                .child(Button::new("Dashed").dashed().build(theme))
                .child(Button::new("Link").link_btn().build(theme))
                .build(theme),
        );

    // 4. Wrap (demo/wrap.tsx) + Combination card (demo/combination.tsx)
    let d_wrap = Flex::new()
        .wrap(true)
        .gap(FlexGap::Small)
        .children((1..=14).map(|i| Button::new(format!("Button {i}")).primary().size(ComponentSize::Small).build(theme)))
        .build(theme);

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
                        .child(AntIcon::new(&icons::ANT_DESIGN).size(42.0).color(theme.primary.base).build(theme)),
                )
                .child(
                    Flex::new()
                        .vertical(true)
                        .justify(FlexJustify::SpaceBetween)
                        .align(FlexAlign::End)
                        .child(Title::new("“antd is an enterprise-class UI design language and GPU UI library.”", 5).build(theme))
                        .child(
                            Button::new("Get Started")
                                .primary()
                                .on_press(|st: &mut GalleryState| st.open_doc("overview"))
                                .build(theme),
                        )
                        .build(theme)
                        .grow(1.0)
                        .min_w(0.0)
                        .padding(16.0),
                )
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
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

pub fn doc_grid(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let vg = GRID_VGUTTER.with(|c| *c.borrow());
    let col_cnt = GRID_COL_COUNT.with(|c| *c.borrow()) as usize;

    let cell = |txt: &str, dark: bool, h: f32| {
        el().w_full()
            .h(h)
            .radius(4.0)
            .fill(if dark { theme.primary.base } else { theme.primary.hover })
            .center()
            .child(text(txt.to_owned()).font(theme.font_sm()).color(rune::Color::WHITE))
    };

    // 1. Basic 24-grid
    let d_basic = col()
        .w_full()
        .gap(8.0)
        .child(Row::new().col(Col::new(24, cell("col", true, 36.0))).build(theme))
        .child(Row::new().col(Col::new(12, cell("col-12", true, 36.0))).col(Col::new(12, cell("col-12", false, 36.0))).build(theme))
        .child(Row::new().col(Col::new(8, cell("col-8", true, 36.0))).col(Col::new(8, cell("col-8", false, 36.0))).col(Col::new(8, cell("col-8", true, 36.0))).build(theme))
        .child(Row::new().col(Col::new(6, cell("col-6", true, 36.0))).col(Col::new(6, cell("col-6", false, 36.0))).col(Col::new(6, cell("col-6", true, 36.0))).col(Col::new(6, cell("col-6", false, 36.0))).build(theme));

    // 2. Offset & Push/Pull & Order sorting
    let d_offset_sort = col()
        .w_full()
        .gap(10.0)
        .child(Text::new("左右偏移 (Col::offset)").secondary().build(theme))
        .child(Row::new().col(Col::new(8, cell("col-8", true, 34.0))).col(Col::new(8, cell("col-8 offset-8", false, 34.0)).offset(8)).build(theme))
        .child(Row::new().col(Col::new(6, cell("col-6 offset-6", true, 34.0)).offset(6)).col(Col::new(6, cell("col-6 offset-6", false, 34.0)).offset(6)).build(theme))
        .child(Text::new("栅格排序 (Col::push / pull 与 Col::order)").secondary().build(theme))
        .child(Row::new().col(Col::new(18, cell("col-18 col-push-6", true, 34.0)).push(6)).col(Col::new(6, cell("col-6 col-pull-18", false, 34.0)).pull(18)).build(theme))
        .child(Row::new().gutter(8.0, 0.0).col(Col::new(6, cell("1 col-order-4", true, 34.0)).order(4)).col(Col::new(6, cell("2 col-order-3", false, 34.0)).order(3)).col(Col::new(6, cell("3 col-order-2", true, 34.0)).order(2)).col(Col::new(6, cell("4 col-order-1", false, 34.0)).order(1)).build(theme));

    // 3. Vertical Alignment (Start / Center / End)
    let d_align = col()
        .w_full()
        .gap(10.0)
        .child(Text::new("Align Top / Middle / Bottom").secondary().build(theme))
        .child(
            Row::new()
                .gutter(8.0, 0.0)
                .align(FlexAlign::Center)
                .col(Col::new(6, cell("h=64", true, 64.0)))
                .col(Col::new(6, cell("h=34", false, 34.0)))
                .col(Col::new(6, cell("h=50", true, 50.0)))
                .col(Col::new(6, cell("h=28", false, 28.0)))
                .build(theme),
        );

    // 4. Responsive + Live ScreenMap / useBreakpoint tags
    let scr = theme.screens();
    let bp_tags = row()
        .flex_wrap()
        .gap(6.0)
        .center_y()
        .child(Text::new(format!("当前视口 {:.0}px · 命中断点:", scr.width)).secondary().build(theme))
        .children([
            ("xs", scr.xs),
            ("sm", scr.sm),
            ("md", scr.md),
            ("lg", scr.lg),
            ("xl", scr.xl),
            ("xxl", scr.xxl),
        ].into_iter().map(|(name, active)| {
            Tag::new(name)
                .preset(if active { PresetColor::Blue } else { PresetColor::Geekblue })
                .bordered(active)
                .build(theme)
        }));
    let d_resp = col()
        .w_full()
        .gap(10.0)
        .child(bp_tags)
        .child(
            Row::new()
                .gutter(12.0, 12.0)
                .col(Col::new(24, cell("xs=24 sm=12 md=8 lg=6", true, 36.0)).xs(24).sm(12).md(8).lg(6))
                .col(Col::new(24, cell("xs=24 sm=12 md=8 lg=6", false, 36.0)).xs(24).sm(12).md(8).lg(6))
                .col(Col::new(24, cell("xs=24 sm=12 md=8 lg=6", true, 36.0)).xs(24).sm(12).md(8).lg(6))
                .col(Col::new(24, cell("xs=24 sm=12 md=8 lg=6", false, 36.0)).xs(24).sm(12).md(8).lg(6))
                .build(theme),
        );

    // 5. Interactive Playground (Horizontal Gutter, Vertical Gutter, Column Count)
    let span = (24 / col_cnt.max(1)).max(2) as u8;
    let d_play = col()
        .w_full()
        .gap(10.0)
        .child(Text::new(format!("Horizontal Gutter: {:.0}px", s.grid_gutter)).secondary().build(theme))
        .child(
            Slider::new("grid-doc-gutter", s.grid_gutter)
                .range(0.0, 32.0)
                .step(4.0)
                .marks(vec![(0.0, "0"), (8.0, "8"), (16.0, "16"), (24.0, "24"), (32.0, "32")])
                .on_change(|st: &mut GalleryState, v, _| st.grid_gutter = v)
                .build(theme),
        )
        .child(Text::new(format!("Vertical Gutter: {:.0}px", vg)).secondary().build(theme))
        .child(
            Slider::new("grid-doc-vgutter", vg)
                .range(0.0, 32.0)
                .step(4.0)
                .marks(vec![(0.0, "0"), (8.0, "8"), (16.0, "16"), (24.0, "24"), (32.0, "32")])
                .on_change(|_st: &mut GalleryState, v, _| GRID_VGUTTER.with(|c| *c.borrow_mut() = v))
                .build(theme),
        )
        .child(Text::new(format!("Column Count: {col_cnt} (span={span})")).secondary().build(theme))
        .child(
            Slider::new("grid-doc-cols", col_cnt as f32)
                .range(2.0, 6.0)
                .step(1.0)
                .marks(vec![(2.0, "2"), (3.0, "3"), (4.0, "4"), (6.0, "6")])
                .on_change(|_st: &mut GalleryState, v, _| {
                    let snapped = match v.round() as usize {
                        5 => 6,
                        n => n.clamp(2, 6),
                    };
                    GRID_COL_COUNT.with(|c| *c.borrow_mut() = snapped as f32);
                })
                .build(theme),
        )
        .child(
            Row::new()
                .gutter(s.grid_gutter, vg)
                .cols((0..(col_cnt * 2)).map(|i| Col::new(span, cell(&format!("Col {}", i + 1), i % 2 == 0, 34.0))))
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("grid-basic", "基础 24 栅格", "从堆叠到水平排列，使用单一的 Row 和 Col 栅格组件按 24 等分比例排布。", "Row::new().col(Col::new(12, a)).col(Col::new(12, b)).build(&theme)", d_basic),
            CodeBoxSpec::new("grid-offset-sort", "左右偏移与栅格排序 (offset / push / pull / order)", "支持 offset 左侧留白、push/pull 列位互换以及 order 顺序重排。", "Col::new(18, a).push(6)\nCol::new(6, b).pull(18)", d_offset_sort),
            CodeBoxSpec::new("grid-align", "垂直对齐 (Row::align)", "子列高度不一时，通过 Row::align(FlexAlign::Center) 实现垂直居中对齐。", "Row::new().align(FlexAlign::Center).col(...).build(&theme)", d_align),
            CodeBoxSpec::new("grid-responsive", "响应式布局与 ScreenMap (useBreakpoint)", "参照 Bootstrap 6 档断点 xs/sm/md/lg/xl/xxl 自动适配，实时展示当前窗口命中的断点。", "Col::new(24, card).xs(24).sm(12).md(8).lg(6)", d_resp),
            CodeBoxSpec::new("grid-playground", "栅格配置器 (Playground)", "拖动滑块实时调节水平/垂直 gutter 与列数，即时预览 24 栅格多行排版效果。", "Row::new().gutter(gx, gy).cols(...).build(&theme)", d_play),
        ],
        vec![
            ApiRow::new("Row::gutter", "水平与垂直栅格间距 (gx, gy)", "(f32, f32)", "(0.0, 0.0)"),
            ApiRow::new("Row::align", "行内子列垂直对齐方式", "FlexAlign", "Stretch"),
            ApiRow::new("Col::new(span, child)", "栅格占位格数（0 隐藏，1..=24）", "(u8, El)", "-"),
            ApiRow::new("Col::offset / push / pull / order", "左偏移、右推、左拉、排序权重", "u8 / u8 / u8 / i32", "0"),
            ApiRow::new("Col::xs / sm / md / lg / xl / xxl", "各响应式断点列宽覆盖", "u8", "-"),
        ],
        vec![
            TokenRow::new("grid_columns", "栅格总列数常量", "u8", "24"),
            TokenRow::new("Breakpoint::SM..XXL", "官方响应式断点阈值 (px)", "f32", "576 / 768 / 992 / 1200 / 1600"),
        ],
    )
}

pub fn doc_layout(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let custom_col = LAYOUT_CUSTOM_COLLAPSED.with(|c| *c.borrow());
    let top_sel = LAYOUT_TOP_MENU.with(|c| c.borrow().clone());
    let sider_sel = LAYOUT_SIDER_MENU.with(|c| c.borrow().clone());

    let hdr_blue = hex(0x4096FF);
    let body_blue = hex(0x0958D9);
    let sider_blue = hex(0x1677FF);
    let bar_lbl = |txt: &str| text(txt.to_owned()).font(theme.font_sm()).color(rune::Color::WHITE);

    // 1. Classic 4 layout blueprints (demo/basic.tsx)
    let make_blueprint = |child: El| {
        el().w_full()
            .h(120.0)
            .radius(theme.border_radius)
            .clip_soft(0.0)
            .child(child)
    };
    let d_basic = Row::new()
        .gutter(12.0, 12.0)
        .col(Col::new(12, make_blueprint(
            Layout::new()
                .child(Header::new().height(28.0).bg(hdr_blue).child(bar_lbl("Header")).build(theme))
                .child(Content::new().padding(8.0).bg(body_blue).child(el().w_full().h_full().center().child(bar_lbl("Content"))).build(theme))
                .child(Footer::new().bg(hdr_blue).child(bar_lbl("Footer")).build(theme))
                .build(theme),
        )))
        .col(Col::new(12, make_blueprint(
            Layout::new()
                .child(Header::new().height(28.0).bg(hdr_blue).child(bar_lbl("Header")).build(theme))
                .child(
                    Layout::new()
                        .has_sider(true)
                        .child(el().w(68.0).h_full().fill(sider_blue).center().child(bar_lbl("Sider")))
                        .child(Content::new().padding(8.0).bg(body_blue).child(el().w_full().h_full().center().child(bar_lbl("Content"))).build(theme))
                        .build(theme),
                )
                .child(Footer::new().bg(hdr_blue).child(bar_lbl("Footer")).build(theme))
                .build(theme),
        )))
        .build(theme);

    // 2. Top-Content-Footer with Menu & Breadcrumb (demo/top.tsx)
    let d_top = el()
        .w_full()
        .h(184.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .clip_soft(0.0)
        .child(
            Layout::new()
                .child(
                    Header::new()
                        .height(46.0)
                        .bg(hex(0x001529))
                        .child(
                            Menu::new(
                                "ly-top-menu",
                                vec![
                                    MenuItem::new("nav1", "nav 1"),
                                    MenuItem::new("nav2", "nav 2"),
                                    MenuItem::new("nav3", "nav 3"),
                                ],
                            )
                            .mode(MenuMode::Horizontal)
                            .menu_theme(MenuTheme::Dark)
                            .selected(top_sel.clone())
                            .on_select(|_st: &mut GalleryState, k, _| LAYOUT_TOP_MENU.with(|c| *c.borrow_mut() = k.to_owned()))
                            .build(theme),
                        )
                        .build(theme),
                )
                .child(
                    Content::new()
                        .padding(14.0)
                        .child(
                            Breadcrumb::new()
                                .item(BreadcrumbItem::new("Home"))
                                .item(BreadcrumbItem::new("List"))
                                .item(BreadcrumbItem::new(format!("Active: {top_sel}")))
                                .build(theme),
                        )
                        .child(el().w_full().grow(1.0).mt(8.0).padding(12.0).radius(theme.border_radius).fill(theme.color_bg_container).child(Text::new("上中下导航主内容容器").secondary().build(theme)))
                        .build(theme),
                )
                .child(Footer::new().child(text("Ant Design ©2026 Created by Ant UED").font(theme.font_sm()).color(theme.color_text_tertiary)).build(theme))
                .build(theme),
        );

    // 3. Collapsible Dark Sider (demo/side.tsx)
    let d_side = el()
        .w_full()
        .h(208.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .clip_soft(0.0)
        .child(
            Layout::new()
                .has_sider(true)
                .child(
                    Sider::new("doc-demo-sider")
                        .width(164.0)
                        .collapsed_width(56.0)
                        .collapsed(s.sider_collapsed)
                        .collapsible(true)
                        .sider_theme(SiderTheme::Dark)
                        .on_collapse(|st: &mut GalleryState| st.sider_collapsed = !st.sider_collapsed)
                        .child(
                            Menu::new(
                                "doc-sider-menu",
                                vec![
                                    MenuItem::new("m1", "工作台").icon(&icons::DASHBOARD),
                                    MenuItem::new("m2", "集群监控").icon(&icons::APPSTORE),
                                    MenuItem::new("m3", "系统设置").icon(&icons::SETTING),
                                ],
                            )
                            .menu_theme(MenuTheme::Dark)
                            .inline_collapsed(s.sider_collapsed)
                            .selected(sider_sel.clone())
                            .on_select(|_st: &mut GalleryState, k, _| LAYOUT_SIDER_MENU.with(|c| *c.borrow_mut() = k.to_owned()))
                            .build(theme),
                        )
                        .build(theme),
                )
                .child(
                    Layout::new()
                        .child(Header::new().height(42.0).child(text("Header 顶栏").font(theme.font_strong()).color(theme.color_text)).build(theme))
                        .child(Content::new().padding(14.0).child(text(format!("当前选中侧栏项: {sider_sel}（点击左下角折叠条体验 Sider 收起）")).font(theme.font_base()).color(theme.color_text_secondary)).build(theme))
                        .child(Footer::new().child(text("Ant Design ©2026 Created by Ant UED").font(theme.font_sm()).color(theme.color_text_tertiary)).build(theme))
                        .build(theme),
                )
                .build(theme),
        );

    // 4. Custom Trigger in Header (demo/custom-trigger.tsx)
    let d_custom = el()
        .w_full()
        .h(184.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .clip_soft(0.0)
        .child(
            Layout::new()
                .has_sider(true)
                .child(
                    Sider::new("doc-custom-sider")
                        .width(156.0)
                        .collapsed_width(56.0)
                        .collapsed(custom_col)
                        .collapsible(true)
                        .hide_trigger(true)
                        .sider_theme(SiderTheme::Light)
                        .child(
                            Menu::new(
                                "doc-custom-sider-menu",
                                vec![
                                    MenuItem::new("u1", "nav 1").icon(&icons::USER),
                                    MenuItem::new("u2", "nav 2").icon(&icons::CAMERA),
                                    MenuItem::new("u3", "nav 3").icon(&icons::UPLOAD),
                                ],
                            )
                            .inline_collapsed(custom_col)
                            .selected("u1")
                            .build(theme),
                        )
                        .build(theme),
                )
                .child(
                    Layout::new()
                        .child(
                            Header::new()
                                .height(46.0)
                                .child(
                                    Button::icon_only(if custom_col { &icons::MENU_UNFOLD } else { &icons::MENU_FOLD })
                                        .key("ly-custom-trig-btn")
                                        .text_btn()
                                        .tooltip("切换侧边栏折叠")
                                        .on_press(|_st: &mut GalleryState| {
                                            LAYOUT_CUSTOM_COLLAPSED.with(|c| {
                                                let mut b = c.borrow_mut();
                                                *b = !*b;
                                            });
                                        })
                                        .build(theme),
                                )
                                .child(Text::new("自定义顶栏触发器 (hide_trigger(true))").secondary().build(theme))
                                .build(theme),
                        )
                        .child(Content::new().padding(14.0).child(Text::new("点击顶栏折叠图标动态展开/收起亮色侧边栏。").secondary().build(theme)).build(theme))
                        .build(theme),
                )
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("layout-basic", "基本结构", "典型的页面级整体布局骨架：上中下与顶部-侧边嵌套组合。", "Layout::new().child(Header::new().build(&theme)).child(Content::new().build(&theme)).build(&theme)", d_basic),
            CodeBoxSpec::new("layout-top", "上中下导航布局", "最基本的上-中-下布局，顶栏嵌入暗色水平 Menu，下方配合 Breadcrumb 与 Content。", "Layout::new().child(Header::new().child(menu).build(&theme)).child(Content::new()...).build(&theme)", d_top),
            CodeBoxSpec::new("layout-sider", "侧边可折叠企业级布局", "深色侧边栏默认采用官方 #001529 海军蓝配色（折叠条 #002140），支持点击底部触发条平滑动画收起。", "Sider::new(\"sider\").collapsible(true).sider_theme(SiderTheme::Dark).build(&theme)", d_side),
            CodeBoxSpec::new("layout-custom-trigger", "自定义触发器 (Light Sider)", "设置 .hide_trigger(true) 隐藏默认底部触发条，并在 Header 中放置 MENU_FOLD / MENU_UNFOLD 按钮控制折叠。", "Sider::new(\"sider\").hide_trigger(true).sider_theme(SiderTheme::Light).build(&theme)", d_custom),
        ],
        vec![
            ApiRow::new("Layout::has_sider", "声明子元素包含水平排列的 Sider", "bool", "false"),
            ApiRow::new("Sider::collapsible / hide_trigger", "是否可折叠 / 隐藏内置底部触发条", "bool", "false"),
            ApiRow::new("Sider::collapsed / default_collapsed", "受控或非受控默认收起状态", "Option<bool> / bool", "None / false"),
            ApiRow::new("Sider::width / collapsed_width", "展开与收起状态像素宽度", "f32", "200.0 / 64.0"),
            ApiRow::new("Sider::sider_theme / reverse_arrow", "侧边栏亮色/暗色主题与翻转箭头方向", "SiderTheme / bool", "Dark / false"),
            ApiRow::new("Sider::breakpoint", "触发响应式自动折叠的视口断点", "Option<Breakpoint>", "None"),
        ],
        vec![
            TokenRow::new("layout_sider_bg", "暗色侧边栏背景色 (siderBg)", "Color", "#001529"),
            TokenRow::new("layout_header_height", "顶栏默认高度 (headerHeight)", "f32", "64.0"),
            TokenRow::new("color_bg_layout", "页面底布背景色 (bodyBg)", "Color", "#F5F5F5 / #000000"),
        ],
    )
}
