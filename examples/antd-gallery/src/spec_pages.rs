//! Mode A — `设计` (Ant Design v6 Design Specification: `介绍`, `设计价值观`, `色彩`, `字体与排版`, `布局与栅格`).

use antd_rune::prelude::*;
use rune::{Cursor, El, TextStyle, col, el, row, text};

use crate::state::{GalleryChromeTokens, GalleryState};

pub fn render_spec_page(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let body = match s.active_spec.as_str() {
        "values" => render_values(cx),
        "colors" => render_colors(s, cx),
        "typography" => render_typography(s, cx),
        "layout" => render_layout_spec(s, cx),
        _ => render_introduce(s, cx),
    };

    let right_pad = if theme.screens().xl { 44.0 } else { 0.0 };
    col()
        .key("gal-doc-top")
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .pr(right_pad)
        .pb(40.0)
        .gap(24.0)
        .child(body)
}

fn render_introduce(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let chrome_tok = cx.theme_ext::<GalleryChromeTokens>();
    let hero = Card::new()
        .key("spec-intro-hero")
        .child(
            col()
                .gap(12.0)
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(Tag::new(concat!("Ant Design Rune v", env!("CARGO_PKG_VERSION"))).preset(PresetColor::Blue).solid(true).build(cx))
                        .child(Tag::new("Native WGPU / Rune").color(TagColor::Success).build(cx)),
                )
                .child(
                    text("介绍 - Ant Design Rune 企业级原生 UI 设计体系")
                        .font(TextStyle::new(30.0, 600.0).lh(38.0))
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22)),
                )
                .child(
                    text("蚂蚁集团的企业级产品是一个庞大且复杂的体系。基于『确定性』和『自然』的设计价值观，Ant Design 通过模块化解决方案与三层 Design Token 派生架构，降低冗余的生产成本，让设计者专注于更好的用户体验。")
                        .font(theme.font_lg())
                        .color(theme.color_text_secondary)
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22))
                        .wrap(),
                ),
        )
        .build(cx);

    // Interactive Token Playground
    let size_key = match s.size {
        ComponentSize::Small => "Small",
        ComponentSize::Middle => "Middle",
        ComponentSize::Large => "Large",
    };

    let density_key = match theme.density {
        DensityProfile::Standard => "Standard",
        DensityProfile::Compact => "Compact",
        DensityProfile::DesktopCompact => "DesktopCompact",
        DensityProfile::IdeDense => "IdeDense",
    };
    let custom_slot = Slot::render(move |slot_cx| {
        let tok = slot_cx.theme_ext::<GalleryChromeTokens>();
        row()
            .key("spec-slot-badge")
            .px(8.0)
            .py(3.0)
            .radius(slot_cx.theme().border_radius_sm)
            .fill(tok.hero_bg)
            .border(1.0, slot_cx.theme().primary.border)
            .gap(6.0)
            .center_y()
            .child(
                text(format!("CustomToken: {} · {:.0}px", tok.density_label, tok.control_height))
                    .font(slot_cx.theme().font_tabular(slot_cx.theme().font_size_sm))
                    .color(tok.density_badge_fg),
            )
    });
    let parts_btn = Button::new("PartModifiers")
        .key("spec-parts-btn")
        .map_root(|e, t| e.border(1.5, t.primary.base).radius(t.border_radius_lg))
        .map_part(ButtonPart::Label, |e, _| e)
        .on_press(|st: &mut GalleryState| st.feedback.message.info("ButtonPart::Root modifier invoked"))
        .build(cx);

    let playground = Card::new()
        .key("spec-token-playground")
        .title("交互式 Design Token 实验室 (ConfigProvider Live Playground)")
        .extra(Tag::new(format!("{} · {}", antd_rune::to_hex(theme.primary.base), chrome_tok.density_label)).preset(s.preset).build(cx))
        .child(
            col()
                .gap(16.0)
                .child(
                    Row::new()
                        .gutter(16.0, 12.0)
                        .col(Col::new(
                            8,
                            col()
                                .gap(6.0)
                                .child(text("品牌主色 (SeedToken::colorPrimary)").font(theme.font_sm()).color(theme.color_text_secondary))
                                .child(
                                    row().flex_wrap().gap(6.0).children(PresetColor::ALL.iter().map(|&(p, name)| {
                                        let active = s.preset == p;
                                        let seed = p.seed();
                                        let chk_c = if antd_rune::relative_luminance(seed) > 0.55 {
                                            theme.color_text
                                        } else {
                                            theme.color_text_light_solid
                                        };
                                        let mut chip = el()
                                            .key(format!("spec-seed-{name}"))
                                            .role("button")
                                            .label(format!("选择主色 {name}"))
                                            .w(22.0)
                                            .h(22.0)
                                            .center()
                                            .radius(4.0)
                                            .fill(seed)
                                            .border(
                                                1.0,
                                                if active { seed } else { theme.color_border_secondary },
                                            )
                                            .cursor(Cursor::Pointer)
                                            .focusable(true)
                                            .keyboard_focus_only()
                                            .on_press(move |st: &mut GalleryState| st.preset = p);
                                        if active {
                                            chip = chip.child(
                                                AntIcon::new(&antd_rune::icons::CHECK)
                                                    .size(11.0)
                                                    .color(chk_c)
                                                    .build(cx),
                                            );
                                        }
                                        chip
                                    })),
                                ),
                        ).xs(24).lg(8))
                        .col(Col::new(
                            8,
                            col()
                                .gap(6.0)
                                .child(text("控件尺寸 (ComponentSize)").font(theme.font_sm()).color(theme.color_text_secondary))
                                .child(
                                    Segmented::new(
                                        "spec-size-seg",
                                        vec![
                                            SegmentedOption::new("Small", "紧凑 24px"),
                                            SegmentedOption::new("Middle", "默认 32px"),
                                            SegmentedOption::new("Large", "宽松 40px"),
                                        ],
                                        size_key,
                                    )
                                    .on_change(|st: &mut GalleryState, v, _| {
                                        st.size = match v {
                                            "Small" => ComponentSize::Small,
                                            "Large" => ComponentSize::Large,
                                            _ => ComponentSize::Middle,
                                        };
                                    })
                                    .build(cx),
                                ),
                        ).xs(24).lg(8))
                        .col(Col::new(
                            8,
                            col()
                                .gap(6.0)
                                .child(
                                    text(format!("圆角半径 borderRadius: {:.0}px", s.border_radius))
                                        .font(theme.font_sm())
                                        .color(theme.color_text_secondary),
                                )
                                .child(
                                    Slider::new("spec-radius-slider", s.border_radius)
                                        .range(0.0, 16.0)
                                        .step(2.0)
                                        .marks(vec![(0.0, "0"), (6.0, "6px"), (12.0, "12px"), (16.0, "16px")])
                                        .on_change(|st: &mut GalleryState, v, _| st.border_radius = v)
                                        .build(cx),
                                ),
                        ).xs(24).lg(8))
                        .build(cx),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(12.0)
                        .center_y()
                        .child(text("桌面布局密度 (DensityProfile):").font(theme.font_sm()).color(theme.color_text_secondary))
                        .child(
                            Segmented::new(
                                "spec-density-seg",
                                vec![
                                    SegmentedOption::new("Standard", "Standard 32px"),
                                    SegmentedOption::new("Compact", "Compact 28px"),
                                    SegmentedOption::new("DesktopCompact", "Desktop 26px"),
                                    SegmentedOption::new("IdeDense", "IdeDense 24px"),
                                ],
                                density_key,
                            )
                            .on_change(|st: &mut GalleryState, v, _| {
                                st.density = match v {
                                    "Compact" => DensityProfile::Compact,
                                    "DesktopCompact" => DensityProfile::DesktopCompact,
                                    "IdeDense" => DensityProfile::IdeDense,
                                    _ => DensityProfile::Standard,
                                };
                                st.compact = st.density.is_compact();
                            })
                            .build(cx),
                        ),
                )
                .child(Divider::new().text("实时派生预览 (Seed -> Map -> Alias + CustomToken / Slot / PartModifiers)").build(cx))
                .child(
                    row()
                        .flex_wrap()
                        .gap(12.0)
                        .center_y()
                        .child(Button::new("主按钮 Primary").key("spec-play-btn").primary().on_press(|st: &mut GalleryState| st.feedback.message.success("Token 实时生效！")).build(cx))
                        .child(Button::new("次按钮 Outlined").build(cx))
                        .child(Button::new("填充按钮 Filled").variant(ButtonVariant::Filled).color(ButtonColor::Primary).build(cx))
                        .child(parts_btn)
                        .child(custom_slot.render_el(cx))
                        .child(Tag::new("派生标签").preset(s.preset).build(cx))
                        .child(Badge::status(BadgeStatus::Processing, "色彩算法在线").build(cx))
                        .child(
                            Button::new("浏览全部 71 个组件 ->")
                                .key("spec-jump-overview")
                                .link_btn()
                                .on_press(|st: &mut GalleryState| st.open_doc("overview"))
                                .build(cx),
                        ),
                ),
        )
        .build(cx);

    let pillars = Row::new()
        .gutter(16.0, 16.0)
        .col(Col::new(6, Card::new().key("sp-1").title("确定性").child(text("保持克制与高可预测的视觉与交互规则，降低企业协同熵增。").font(theme.font_base()).color(theme.color_text_secondary).wrap()).build(cx)).xs(24).sm(12).lg(6))
        .col(Col::new(6, Card::new().key("sp-2").title("意义感").child(text("围绕用户工作流目标组织界面反馈，使每一次交互清晰有力。").font(theme.font_base()).color(theme.color_text_secondary).wrap()).build(cx)).xs(24).sm(12).lg(6))
        .col(Col::new(6, Card::new().key("sp-3").title("生长性").child(text("Seed -> Map -> Alias 三层 Token 体系支撑多品牌与多端演进。").font(theme.font_base()).color(theme.color_text_secondary).wrap()).build(cx)).xs(24).sm(12).lg(6))
        .col(Col::new(6, Card::new().key("sp-4").title("自然").child(text("符合直觉的视觉层次、HSV 自然光感色板与灵动阻尼物理动效。").font(theme.font_base()).color(theme.color_text_secondary).wrap()).build(cx)).xs(24).sm(12).lg(6))
        .build(cx);

    col().w_full().gap(20.0).child(hero).child(pillars).child(playground)
}

fn render_values(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .gap(20.0)
        .child(text("设计价值观 (Design Values)").font(TextStyle::new(30.0, 600.0).lh(38.0)).color(theme.color_text))
        .child(
            text("Ant Design 设计价值观为设计者提供评价设计好坏的内在标准，并启示实操性的设计原则与设计模式：确定性、意义感、生长性、自然。")
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        )
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .col(Col::new(12, Card::new().key("val-c1").title("1. 确定性 (Certainty)").child(Descriptions::new(vec![
                    DescriptionItem::text_ctx("设计原则", "保持克制 · 面向对象 · 模块化封装", cx),
                    DescriptionItem::text_ctx("色彩对比度", "正文 >= 7:1 (AAA)，次级文本 >= 4.5:1 (AA)", cx),
                    DescriptionItem::text_ctx("空间律动", "基于 8px 基础栅格单元与 4px 微调步长", cx),
                ]).column(1).bordered(true).build(cx)).build(cx)).xs(24).lg(12))
                .col(Col::new(12, Card::new().key("val-c2").title("2. 自然 (Naturalness)").child(Descriptions::new(vec![
                    DescriptionItem::text_ctx("视觉色彩", "模拟自然界光线明暗旋转 HSV 色相与饱和度", cx),
                    DescriptionItem::text_ctx("无障碍原生", "全组件 AccessKit ARIA 语义树与键盘焦点归还", cx),
                    DescriptionItem::text_ctx("零延迟渲染", "Rune WGPU 保留树直绘，无虚拟 DOM 对账开销", cx),
                ]).column(1).bordered(true).build(cx)).build(cx)).xs(24).lg(12))
                .build(cx),
        )
}

#[derive(Clone)]
struct NeutralRow {
    token: &'static str,
    role: &'static str,
    light_val: &'static str,
    dark_val: &'static str,
    sample: rune::Color,
}

fn render_colors(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let ramp_box = |label: &str, ramp: &antd_rune::ColorRamp| {
        col()
            .w_full()
            .gap(6.0)
            .child(
                row()
                    .justify_between()
                    .center_y()
                    .child(text(label.to_owned()).font(theme.font_strong()).color(theme.color_text))
                    .child(Text::new(antd_rune::to_hex(ramp.base)).code(true).build(cx)),
            )
            .child(
                row().w_full().gap(4.0).children(ramp.steps.iter().enumerate().map(|(i, &c)| {
                    let hex_str = antd_rune::to_hex(c);
                    let fg = if i >= 5 { rune::Color::WHITE } else { hex(0x1F1F1F) };
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .h(54.0)
                        .padding(6.0)
                        .radius(theme.border_radius_sm)
                        .fill(c)
                        .justify_between()
                        .child(text(format!("{}", i + 1)).font(TextStyle::new(11.0, 600.0)).color(fg))
                        .child(text(hex_str).font(TextStyle::new(10.0, 400.0).mono()).color(fg).truncate())
                })),
            )
    };

    let neutral_rows = vec![
        NeutralRow { token: "colorText", role: "一级文本色 (88% / 85%)", light_val: "rgba(0,0,0,0.88)", dark_val: "rgba(255,255,255,0.85)", sample: theme.color_text },
        NeutralRow { token: "colorTextSecondary", role: "二级文本色 (65%)", light_val: "rgba(0,0,0,0.65)", dark_val: "rgba(255,255,255,0.65)", sample: theme.color_text_secondary },
        NeutralRow { token: "colorTextTertiary", role: "三级辅助/图标色 (45%)", light_val: "rgba(0,0,0,0.45)", dark_val: "rgba(255,255,255,0.45)", sample: theme.color_text_tertiary },
        NeutralRow { token: "colorBorder", role: "一级描边色", light_val: "#D9D9D9", dark_val: "#424242", sample: theme.color_border },
        NeutralRow { token: "colorBorderSecondary", role: "二级容器分割描边", light_val: "#F0F0F0", dark_val: "#303030", sample: theme.color_border_secondary },
        NeutralRow { token: "colorBgContainer", role: "组件容器表面背景", light_val: "#FFFFFF", dark_val: "#141414", sample: theme.color_bg_container },
        NeutralRow { token: "colorBgElevated", role: "浮层/弹窗抬升表面", light_val: "#FFFFFF", dark_val: "#1F1F1F", sample: theme.color_bg_elevated },
        NeutralRow { token: "colorBgLayout", role: "页面底层画布背景", light_val: "#F5F5F5", dark_val: "#000000", sample: theme.color_bg_layout },
    ];

    let neutral_tbl = Table::new(
        "spec-neutral-tbl",
        vec![
            TableColumn::custom("sw", "实时色样", ColumnWidth::Fixed(86.0), |r: &NeutralRow, _, cell_cx| {
                el().w(44.0).h(22.0).radius(4.0).fill(r.sample).border(1.0, cell_cx.theme().color_border)
            }),
            TableColumn::custom("tok", "Design Token", ColumnWidth::Fixed(186.0), |r: &NeutralRow, _, cell_cx| {
                Text::new(r.token).code(true).build(cell_cx)
            }),
            TableColumn::text("role", "语义用途", ColumnWidth::Flex(1.4), |r: &NeutralRow| r.role.into()),
            TableColumn::text("lt", "亮色算法 (Default)", ColumnWidth::Fixed(156.0), |r: &NeutralRow| r.light_val.into()),
            TableColumn::text("dk", "暗色算法 (Dark)", ColumnWidth::Fixed(164.0), |r: &NeutralRow| r.dark_val.into()),
        ],
        &neutral_rows,
        |r| r.token.into(),
    )
    .bordered(true)
    .size(ComponentSize::Small)
    .build(cx);

    col()
        .w_full()
        .gap(20.0)
        .child(text("全局样式 - 色彩 (Colors)").font(TextStyle::new(30.0, 600.0).lh(38.0)).color(theme.color_text))
        .child(
            text("Ant Design 的色彩体系包含系统级色彩体系与产品级色彩体系。基于 @ant-design/colors 的动态 HSV 曲线算法（色相旋转 ±2° + 饱和度/明度阶梯插值），任意主色可自动推导出 10 级亮/暗色阶。")
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        )
        .child(
            Card::new()
                .key("spec-ramps-card")
                .title("10 级功能色与品牌色梯度 (10-Step HSV Color Palettes)")
                .child(
                    col()
                        .gap(16.0)
                        .child(ramp_box("品牌主色 Primary (Step 1..10)", &theme.primary))
                        .child(ramp_box("成功色 Polar Green (Success)", &theme.success))
                        .child(ramp_box("警戒色 Calendula Gold (Warning)", &theme.warning))
                        .child(ramp_box("错误色 Dust Red (Error)", &theme.error)),
                )
                .build(cx),
        )
        .child(
            Card::new()
                .key("spec-neutral-card")
                .title("中性色与对比度梯度表 (Neutral Color & Contrast System)")
                .child(neutral_tbl)
                .build(cx),
        )
}

fn render_typography(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let scales = [
        ("Heading 1 (38 / 46)", 38.0, 46.0, 600.0, "Ant Design 设计体系 H1"),
        ("Heading 2 (30 / 38)", 30.0, 38.0, 600.0, "Ant Design 组件总览 H2"),
        ("Heading 3 (24 / 32)", 24.0, 32.0, 600.0, "代码演示与交互范式 H3"),
        ("Heading 4 (20 / 28)", 20.0, 28.0, 600.0, "分类与卡片区块标题 H4"),
        ("Heading 5 (16 / 24)", 16.0, 24.0, 600.0, "小节与弹窗标题 H5"),
        ("Body Large (16 / 24)", 16.0, 24.0, 400.0, "大号正文排版：企业级中后台阅读体验（16px / 行高 24px）"),
        ("Body Base (14 / 22)", 14.0, 22.0, 400.0, "标准基础字阶：Ant Design 默认最佳阅读字号 14px，搭配 22px 行高（fontSize + 8px）"),
        ("Caption Small (12 / 20)", 12.0, 20.0, 400.0, "辅助说明与徽标字阶：12px 字号 / 20px 行高"),
    ];

    col()
        .w_full()
        .gap(20.0)
        .child(text("字体与排版 (Typography)").font(TextStyle::new(30.0, 600.0).lh(38.0)).color(theme.color_text))
        .child(
            text("Ant Design 的字阶和行高决定着一套字体系统的动态与秩序之美。基础字号为 14px，行高遵循 lineHeight = fontSize + 8px 自然呼吸公式。")
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        )
        .child(
            Card::new()
                .key("spec-typo-scale")
                .title("字阶与行高实时预览 (38 / 30 / 24 / 20 / 16 / 14 / 12)")
                .child(
                    col().gap(14.0).children(scales.into_iter().map(|(meta, sz, lh, wt, sample)| {
                        row()
                            .w_full()
                            .pb(10.0)
                            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                            .center_y()
                            .gap(16.0)
                            .child(el().w(180.0).child(Text::new(meta).code(true).build(cx)))
                            .child(text(sample).font(TextStyle::new(sz, wt).lh(lh)).color(theme.color_text))
                    })),
                )
                .build(cx),
        )
}

fn render_layout_spec(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let cell = |lbl: &str, odd: bool| {
        el().w_full()
            .h(36.0)
            .radius(4.0)
            .fill(if odd { theme.primary.base } else { theme.primary.hover })
            .center()
            .child(text(lbl).font(theme.font_sm()).color(rune::Color::WHITE))
    };

    col()
        .w_full()
        .gap(20.0)
        .child(text("布局与栅格 (Layout & 24-Column Grid)").font(TextStyle::new(30.0, 600.0).lh(38.0)).color(theme.color_text))
        .child(
            text("Ant Design 采用 8px 作为空间模度基数，并通过 24 栅格体系实现高信息密度企业界面的严整对齐。")
                .font(theme.font_base())
                .color(theme.color_text_secondary)
                .wrap(),
        )
        .child(
            Card::new()
                .key("spec-grid-live")
                .title(format!("24 栅格实时 Gutter 预览 (当前间距: {:.0}px)", s.grid_gutter))
                .child(
                    col()
                        .gap(14.0)
                        .child(
                            Slider::new("spec-gutter-slider", s.grid_gutter)
                                .range(0.0, 32.0)
                                .step(4.0)
                                .marks(vec![(0.0, "0px"), (8.0, "8px"), (16.0, "16px"), (24.0, "24px"), (32.0, "32px")])
                                .on_change(|st: &mut GalleryState, v, _| st.grid_gutter = v)
                                .build(cx),
                        )
                        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(12, cell("col-12 (50%)", true))).col(Col::new(12, cell("col-12 (50%)", false))).build(cx))
                        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(8, cell("col-8", true))).col(Col::new(8, cell("col-8", false))).col(Col::new(8, cell("col-8", true))).build(cx))
                        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(6, cell("col-6", true))).col(Col::new(6, cell("col-6", false))).col(Col::new(6, cell("col-6", true))).col(Col::new(6, cell("col-6", false))).build(cx)),
                )
                .build(cx),
        )
}
