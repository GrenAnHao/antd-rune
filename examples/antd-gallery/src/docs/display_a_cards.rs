//! Data Display Part A docs submodule: `card`, `carousel`, `collapse`, `descriptions`.

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct CardsDemoState {
    card_tab1: String,
    card_tab2: String,
    car_dot_pos: DotPosition,
    car_arrows: bool,
    car_autoplay: bool,
    car_fade: bool,
    collapse_size: ComponentSize,
    desc_size: ComponentSize,
    desc_bordered: bool,
    desc_vertical_bordered: bool,
}

impl Default for CardsDemoState {
    fn default() -> Self {
        Self {
            card_tab1: "tab1".into(),
            card_tab2: "app".into(),
            car_dot_pos: DotPosition::Top,
            car_arrows: true,
            car_autoplay: true,
            car_fade: true,
            collapse_size: ComponentSize::Middle,
            desc_size: ComponentSize::Middle,
            desc_bordered: true,
            desc_vertical_bordered: true,
        }
    }
}

fn read_c(cx: &UiCtx) -> CardsDemoState {
    read_doc(cx, "state")
}

fn mutate_c(g: &mut GalleryState, slug: &str, f: impl FnOnce(&mut CardsDemoState)) {
    mutate_doc::<CardsDemoState>(g, slug, "state", f);
}

fn labeled_switch(sw: El, label: &str, theme: &AntTheme) -> El {
    row()
        .gap(6.0)
        .center_y()
        .child(sw)
        .child(text(label).font(theme.font_sm()).color(theme.color_text_secondary))
}

pub fn doc_card(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_c(cx);

    let d_basic = col()
        .gap(12.0)
        .child(
            Card::new()
                .key("card-doc-std")
                .title("Default size card")
                .extra(
                    Button::new("More")
                        .key("card-doc-more-1")
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("已点击 Default Card More"))
                        .build(cx),
                )
                .hoverable(true)
                .child(text("Card content · 56px 头部高度与 24px 标准内边距").font(theme.font_base()).color(theme.color_text).wrap())
                .child(text("Card content · 支持标题文字选中与 hoverable 阴影抬升").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-doc-sm")
                .size(ComponentSize::Small)
                .title("Small size card")
                .extra(
                    Button::new("More")
                        .key("card-doc-more-2")
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("已点击 Small Card More"))
                        .build(cx),
                )
                .child(text("Small card · 38px 头部高度与 12px 紧凑内边距").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        );

    let d_borderless = el()
        .w_full()
        .padding(20.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_layout)
        .child(
            Card::new()
                .key("card-doc-borderless")
                .title("Card title")
                .variant(Variant::Borderless)
                .child(text("在灰色背景上使用 Variant::Borderless 无边框卡片。").font(theme.font_base()).color(theme.color_text).wrap())
                .child(text("Card content").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        );

    let cover_banner = col()
        .w_full()
        .h(120.0)
        .linear_gradient(0.75, &[(0.0, theme.primary.base), (1.0, PresetColor::Purple.seed())])
        .center()
        .gap(6.0)
        .child(AntIcon::new(&icons::PICTURE).size(28.0).color(Color::WHITE).build(cx))
        .child(text("Europe Street Beat · Cover").font(theme.font_strong()).color(Color::WHITE));

    let d_cover_meta = col()
        .gap(10.0)
        .child(labeled_switch(
            Switch::new("card-load-sw", s.card_loading)
                .checked_children("Loading")
                .unchecked_children("Loaded")
                .label("切换卡片骨架态")
                .on_change(|g: &mut GalleryState| g.card_loading = !g.card_loading)
                .build(cx),
            "骨架加载态",
            theme,
        ))
        .child(
            Card::new()
                .key("card-doc-meta")
                .hoverable(true)
                .loading(s.card_loading)
                .cover(cover_banner)
                .action(
                    Button::icon_only(&icons::SETTING)
                        .key("card-act-set")
                        .text_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Card Action: Settings"))
                        .build(cx),
                )
                .action(
                    Button::icon_only(&icons::EDIT)
                        .key("card-act-edit")
                        .text_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Card Action: Edit"))
                        .build(cx),
                )
                .action(
                    Button::icon_only(&icons::ELLIPSIS)
                        .key("card-act-more")
                        .text_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Card Action: More"))
                        .build(cx),
                )
                .child(
                    CardMeta::new("Ant Design Rune Card")
                        .avatar(Avatar::text("AD").bg(theme.primary.base).build(cx))
                        .description("封面图、CardMeta 信息块、预加载骨架与可交互底部等宽操作栏。")
                        .build(cx),
                )
                .build(cx),
        );

    let d_inner = Card::new()
        .key("card-doc-outer")
        .title("Card title")
        .child(
            Card::new()
                .key("card-doc-inner-1")
                .card_type(CardType::Inner)
                .title("Inner Card title")
                .extra(
                    Button::new("More")
                        .key("card-in-more-1")
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Inner Card #1"))
                        .build(cx),
                )
                .child(text("Inner Card content · colorFillAlter 嵌套头部与紧凑间距").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-doc-inner-2")
                .card_type(CardType::Inner)
                .title("Inner Card title #2")
                .extra(
                    Button::new("More")
                        .key("card-in-more-2")
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Inner Card #2"))
                        .build(cx),
                )
                .child(text("Inner Card content · 适用于多层级信息区块归类").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        )
        .build(cx);

    let tab1_body = match st.card_tab1.as_str() {
        "tab2" => "content2 · 展示第二个页签下的动态配置摘要。",
        _ => "content1 · 展示第一个页签下的主要卡片正文。",
    };
    let tab2_body = match st.card_tab2.as_str() {
        "article" => "article content · 官方设计文档与组件规范。",
        "project" => "project content · 原生 GPU 渲染管线项目清单。",
        _ => "app content · 应用服务拓扑与监控指标。",
    };
    let d_tabs = col()
        .gap(12.0)
        .child(
            Card::new()
                .key("card-doc-tabs-1")
                .title("Card title")
                .extra(
                    Button::new("More")
                        .key("card-tabs-more")
                        .link_btn()
                        .size(ComponentSize::Small)
                        .on_press(|g: &mut GalleryState| g.feedback.message.info("Tabbed Card More"))
                        .build(cx),
                )
                .tab_list(vec![CardTab::new("tab1", "tab1"), CardTab::new("tab2", "tab2")])
                .active_tab_key(st.card_tab1.clone())
                .on_tab_change(|g: &mut GalleryState, k, _| mutate_c(g, "card", |d| d.card_tab1 = k.to_owned()))
                .child(text(tab1_body).font(theme.font_base()).color(theme.color_text).wrap())
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-doc-tabs-2")
                .tab_list(vec![
                    CardTab::new("article", "article"),
                    CardTab::new("app", "app"),
                    CardTab::new("project", "project"),
                ])
                .active_tab_key(st.card_tab2.clone())
                .on_tab_change(|g: &mut GalleryState, k, _| mutate_c(g, "card", |d| d.card_tab2 = k.to_owned()))
                .child(text(tab2_body).font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("card-basic", "典型尺寸卡片与悬停抬升", "展示标准卡片（56px 头部 / 24px 内边距）与小尺寸卡片（38px / 12px），支持 hoverable 抬升。", "Card::new().title(\"Default size card\").hoverable(true).child(body).build(&theme)", d_basic),
            CodeBoxSpec::new("card-borderless", "无边框卡片 (Borderless)", "在灰色背景上使用 Variant::Borderless，去除外描边并以柔和投影区隔层级。", "Card::new().title(\"Card title\").variant(Variant::Borderless).child(body).build(&theme)", d_borderless),
            CodeBoxSpec::new("card-cover-meta", "封面、预加载骨架与 CardMeta 操作栏", "组合 .cover(...)、loading 骨架开关、CardMeta 与可点击底部等宽操作栏。", "Card::new().cover(cover).loading(s.loading).action(btn).child(CardMeta::new(\"Title\").build(&theme)).build(&theme)", d_cover_meta),
            CodeBoxSpec::new("card-inner", "内部卡片 (CardType::Inner)", "可以放在普通卡片内部，展示多层级结构的内容。", "Card::new().card_type(CardType::Inner).title(\"Inner Card title\").child(body).build(&theme)", d_inner),
            CodeBoxSpec::new("card-tabs", "带页签的卡片 (tab_list)", "可承载更多内容，支持标题+页签组合或纯页签头部切换（省略回调时自动非受控切换）。", "Card::new().tab_list(tabs).active_tab_key(active).on_tab_change(...).child(body).build(&theme)", d_tabs),
        ],
        vec![
            ApiRow::new("size", "卡片尺寸（Middle: 56px/24px | Small: 38px/12px）", "ComponentSize", "Middle"),
            ApiRow::new("card_type", "卡片类型（Default 或嵌套 Inner）", "CardType (Default | Inner)", "Default"),
            ApiRow::new("variant", "卡片边框形态", "Variant (Outlined | Borderless)", "Outlined"),
            ApiRow::new("cover / action", "顶部封面区域 / 底部等宽操作按钮", "El", "-"),
            ApiRow::new("tab_list / active_tab_key", "页签标题列表与当前激活页签键", "Vec<CardTab> / String", "-"),
            ApiRow::new("hoverable / loading", "悬停阴影 / 内容骨架加载态", "bool", "false"),
        ],
        vec![
            TokenRow::new("headerHeight / SM", "标准 / 小号卡片头部最小高度", "f32", "56.0 / 38.0"),
            TokenRow::new("bodyPadding / SM", "标准 / 小号卡片内容内边距", "f32", "24.0 / 12.0"),
            TokenRow::new("actionsBg", "底部操作栏背景色", "Color", "colorBgContainer"),
        ],
    )
}

pub fn doc_carousel(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_c(cx);
    let slide = |txt: &'static str, bg: Color| {
        el().fill(bg)
            .center()
            .child(text(txt).font(TextStyle::new(20.0, 600.0)).color(Color::WHITE))
    };
    let make_slides = || {
        vec![
            slide("1 · Ant Design v6 Token Engine", theme.primary.base),
            slide("2 · Native WGPU DX12 / Metal / Vulkan", hex(0x364D79)),
            slide("3 · Zero Virtual-DOM Reconciliation", theme.success.base),
            slide("4 · Full AccessKit ARIA Tree", PresetColor::Purple.seed()),
        ]
    };

    let d_basic = Carousel::new("car-doc-main", s.carousel_idx, make_slides())
        .height(160.0)
        .arrows(true)
        .on_change(|g: &mut GalleryState, idx, _| g.carousel_idx = idx)
        .build(cx);

    let pos_key = match st.car_dot_pos {
        DotPosition::Top => "top",
        DotPosition::Bottom => "bottom",
        DotPosition::Left => "left",
        DotPosition::Right => "right",
    };
    let d_placement = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "car-pos-seg",
                vec![
                    SegmentedOption::new("top", "Top"),
                    SegmentedOption::new("bottom", "Bottom"),
                    SegmentedOption::new("left", "Left"),
                    SegmentedOption::new("right", "Right"),
                ],
                pos_key,
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_c(g, "carousel", |d| {
                    d.car_dot_pos = match v {
                        "bottom" => DotPosition::Bottom,
                        "left" => DotPosition::Left,
                        "right" => DotPosition::Right,
                        _ => DotPosition::Top,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Carousel::new("car-doc-pos", 0, make_slides())
                .height(150.0)
                .arrows(false)
                .dot_position(st.car_dot_pos)
                .build(cx),
        );

    let d_auto = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(labeled_switch(Switch::new("car-sw-arrows", st.car_arrows).label("Arrows").on_change(|g: &mut GalleryState| mutate_c(g, "carousel", |d| d.car_arrows = !d.car_arrows)).build(cx), "切换箭头", theme))
                .child(labeled_switch(Switch::new("car-sw-auto", st.car_autoplay).label("Autoplay").on_change(|g: &mut GalleryState| mutate_c(g, "carousel", |d| d.car_autoplay = !d.car_autoplay)).build(cx), "自动播放", theme))
                .child(labeled_switch(Switch::new("car-sw-fade", st.car_fade).label("Fade").on_change(|g: &mut GalleryState| mutate_c(g, "carousel", |d| d.car_fade = !d.car_fade)).build(cx), "渐显", theme)),
        )
        .child(
            Carousel::new("car-doc-auto", 1, make_slides())
                .height(150.0)
                .arrows(st.car_arrows)
                .autoplay(st.car_autoplay)
                .fade(st.car_fade)
                .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("car-basic", "基本轮播与切换箭头", "点击左右边缘箭头或底部 16px → 24px 胶囊指示条切换面板。", "Carousel::new(\"car\", s.idx, slides).height(160.0).arrows(true).on_change(...).build(&theme)", d_basic),
            CodeBoxSpec::new("car-placement", "指示点位置 (Top / Bottom / Left / Right)", "切换上方分段控制器，实时演示四个方位的水平/垂直胶囊指示条（非受控点击切换）。", "Carousel::new(\"car-pos\", 0, slides).dot_position(DotPosition::Left).arrows(false).build(&theme)", d_placement),
            CodeBoxSpec::new("car-autoplay", "切换箭头、自动播放与渐显 (Fade)", "通过开关组合控制 arrows、autoplay 状态徽标与 fade 透明度过渡效果。", "Carousel::new(\"car-auto\", 0, slides).arrows(true).autoplay(true).fade(true).build(&theme)", d_auto),
        ],
        vec![
            ApiRow::new("height", "走马灯视口像素高度", "f32", "160.0"),
            ApiRow::new("arrows / dots", "是否显示左右切换箭头 / 指示点", "bool", "true / true"),
            ApiRow::new("dot_position", "指示点位置（Top | Bottom | Left | Right）", "DotPosition", "Bottom"),
            ApiRow::new("autoplay / fade", "自动切换标识与淡入过渡效果", "bool", "false"),
            ApiRow::new("on_change", "切换面板索引回调（省略时自动启用非受控回退）", "Fn(&mut S, usize, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("dotWidth / dotActiveWidth", "未激活 / 激活指示条宽度", "f32", "16.0 / 24.0"),
            TokenRow::new("dotHeight / dotOffset", "指示条高度与边缘偏移", "f32", "3.0 / 12.0"),
            TokenRow::new("arrowSize / arrowOffset", "切换箭头大小与边缘距离", "f32", "16.0 / 8.0"),
        ],
    )
}

pub fn doc_collapse(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_c(cx);
    let sample_panels = || {
        vec![
            CollapsePanel::new("1", "This is panel header 1", text("A dog is a type of domesticated animal. Known for its loyalty and faithfulness.").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .extra(AntIcon::new(&icons::SETTING).size(14.0).color(theme.color_text_tertiary).build(cx)),
            CollapsePanel::new("2", "This is panel header 2", text("SeedToken -> MapToken -> AliasToken -> ComponentTokens deterministic derivation.").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            CollapsePanel::new("3", "This is panel header 3 (Disabled)", text("Disabled panel body.").font(theme.font_base()).color(theme.color_text_secondary).wrap())
                .disabled(true),
        ]
    };

    let d_basic = Collapse::new("col-doc-bdr", s.collapse_keys.clone(), sample_panels())
        .on_toggle(|g: &mut GalleryState, k, _| Collapse::toggle_key(&mut g.collapse_keys, k, false))
        .build(cx);

    let d_accordion = Collapse::new(
        "col-doc-acc",
        vec!["a1".into()],
        vec![
            CollapsePanel::new("a1", "Accordion Panel 1", text("手风琴模式下每次只展开一个面板，点击其他面板自动收起当前项。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            CollapsePanel::new("a2", "Accordion Panel 2", text("支持全键盘导航与 .keyboard_focus_only() 零鼠标焦点残留。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
            CollapsePanel::new("a3", "Accordion Panel 3 (No Arrow)", text("该项通过 CollapsePanel::show_arrow(false) 隐藏展开箭头。").font(theme.font_base()).color(theme.color_text_secondary).wrap()).show_arrow(false),
        ],
    )
    .accordion(true)
    .build(cx);

    let sz_key = match st.collapse_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };
    let d_size = col()
        .gap(12.0)
        .child(
            Segmented::new(
                "col-sz-seg",
                vec![
                    SegmentedOption::new("small", "Small"),
                    SegmentedOption::new("middle", "Middle"),
                    SegmentedOption::new("large", "Large"),
                ],
                sz_key,
            )
            .on_change(|g: &mut GalleryState, v, _| {
                mutate_c(g, "collapse", |d| {
                    d.collapse_size = match v {
                        "small" => ComponentSize::Small,
                        "large" => ComponentSize::Large,
                        _ => ComponentSize::Middle,
                    };
                });
            })
            .build(cx),
        )
        .child(
            Collapse::new(
                "col-doc-sz",
                vec!["s1".into()],
                vec![
                    CollapsePanel::new("s1", "Size-aware Header 1", text("Small (8/12px)、Middle (12/16px)、Large (16/20px) 三档官方尺寸。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                    CollapsePanel::new("s2", "Size-aware Header 2", text("点击上方尺寸分段器实时查看内边距与字号变化。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                ],
            )
            .size(st.collapse_size)
            .expand_icon_end(true)
            .build(cx),
        );

    let d_style = col()
        .gap(14.0)
        .child(
            Collapse::new(
                "col-doc-nobdr",
                vec!["nb1".into()],
                vec![
                    CollapsePanel::new("nb1", "Borderless 简洁风格 1", text("bordered(false) 移除外边框，仅保留底色与底部轻量分割线。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                    CollapsePanel::new("nb2", "Borderless 简洁风格 2", text("适合嵌套在背景统一的详情卡片中。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                ],
            )
            .bordered(false)
            .build(cx),
        )
        .child(
            Collapse::new(
                "col-doc-gh",
                vec!["gh1".into()],
                vec![
                    CollapsePanel::new("gh1", "Ghost 幽灵面板 1", text("透明背景且无外边框与分隔线，适合嵌入侧栏或轻量手风琴。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                    CollapsePanel::new("gh2", "Ghost 幽灵面板 2", text("点击头部实时展开或收起。").font(theme.font_base()).color(theme.color_text_secondary).wrap()),
                ],
            )
            .ghost(true)
            .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("col-basic", "折叠面板 (多展开 / extra / disabled)", "支持同时展开多个面板，带附加设置图标与禁用态面板。", "Collapse::new(\"col\", s.keys.clone(), panels).on_toggle(...).build(&theme)", d_basic),
            CodeBoxSpec::new("col-accordion", "手风琴模式 (accordion) 与隐藏箭头", "开启 .accordion(true) 后每次只允许打开一个面板，单项可通过 .show_arrow(false) 隐藏箭头。", "Collapse::new(\"acc\", vec![\"a1\".into()], panels).accordion(true).build(&theme)", d_accordion),
            CodeBoxSpec::new("col-size", "面板尺寸 (Small / Middle / Large) 与右置箭头", "提供三档官方尺寸，并支持 .expand_icon_end(true) 将展开图标置于右侧。", "Collapse::new(\"col-sz\", keys, panels).size(ComponentSize::Small).expand_icon_end(true).build(&theme)", d_size),
            CodeBoxSpec::new("col-ghost", "简洁风格 (borderless) 与幽灵面板 (ghost)", "分别展示无外框简洁风格与完全透明的幽灵风格折叠面板。", "Collapse::new(\"col-gh\", keys, panels).ghost(true).build(&theme)", d_style),
        ],
        vec![
            ApiRow::new("accordion", "手风琴模式（每次仅展开一个面板）", "bool", "false"),
            ApiRow::new("bordered / ghost", "是否带边框 / 是否透明无边框幽灵态", "bool", "true / false"),
            ApiRow::new("size", "面板尺寸（Small | Middle | Large）", "ComponentSize", "Middle"),
            ApiRow::new("expand_icon_end", "将展开箭头图标放置于右侧", "bool", "false"),
            ApiRow::new("CollapsePanel::extra / disabled / show_arrow", "附加节点、禁用态与隐藏箭头", "Option<El> / bool", "None / false / true"),
        ],
        vec![
            TokenRow::new("headerBg", "折叠头部填充色", "Color", "colorFillAlter (#FAFAFA)"),
            TokenRow::new("headerPadding / SM / LG", "标准 / 小号 / 大号头部内边距", "String", "12px 16px / 8px 12px / 16px 20px"),
            TokenRow::new("contentPadding / SM / LG", "内容区域内边距", "f32", "16.0 / 12.0 / 20.0"),
        ],
    )
}

pub fn doc_descriptions(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_c(cx);
    let sz_key = match st.desc_size {
        ComponentSize::Small => "small",
        ComponentSize::Middle => "middle",
        ComponentSize::Large => "large",
    };

    let d_basic = Descriptions::new(vec![
        DescriptionItem::text("UserName", "Zhou Maomao", theme),
        DescriptionItem::text("Telephone", "1810000000", theme),
        DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme),
        DescriptionItem::text("Remark", "empty", theme),
        DescriptionItem::text("Address", "No. 18, Wantang Road, Xihu District, Hangzhou", theme).span(2),
    ])
    .title("User Info")
    .column(3)
    .build(cx);

    let d_bordered = col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Segmented::new(
                        "desc-sz-seg",
                        vec![
                            SegmentedOption::new("large", "Default (Large)"),
                            SegmentedOption::new("middle", "Middle"),
                            SegmentedOption::new("small", "Small"),
                        ],
                        sz_key,
                    )
                    .on_change(|g: &mut GalleryState, v, _| {
                        mutate_c(g, "descriptions", |d| {
                            d.desc_size = match v {
                                "small" => ComponentSize::Small,
                                "large" => ComponentSize::Large,
                                _ => ComponentSize::Middle,
                            };
                        });
                    })
                    .build(cx),
                )
                .child(labeled_switch(
                    Switch::new("desc-bdr-sw", st.desc_bordered)
                        .label("Bordered")
                        .on_change(|g: &mut GalleryState| mutate_c(g, "descriptions", |d| d.desc_bordered = !d.desc_bordered))
                        .build(cx),
                    "显示边框",
                    theme,
                )),
        )
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("Product", "Cloud Database", theme),
                DescriptionItem::text("Billing Mode", "Prepaid", theme),
                DescriptionItem::text("Automatic Renewal", "YES", theme),
                DescriptionItem::custom("Status", Badge::status(BadgeStatus::Processing, "Running").build(cx)).span(2),
                DescriptionItem::text("Negotiated Amount", "$80.00", theme),
                DescriptionItem::text("Config Info", "Data disk type: MongoDB · Replication: 3x · Region: East China 1", theme).span(3),
            ])
            .title("Custom Size & Bordered")
            .extra(
                Button::new("Edit")
                    .key("desc-edit-btn")
                    .primary()
                    .size(ComponentSize::Small)
                    .on_press(|g: &mut GalleryState| g.feedback.message.info("进入描述列表编辑模式"))
                    .build(cx),
            )
            .column(3)
            .bordered(st.desc_bordered)
            .size(st.desc_size)
            .build(cx),
        );

    let d_vertical = col()
        .gap(12.0)
        .child(labeled_switch(
            Switch::new("desc-vbdr-sw", st.desc_vertical_bordered)
                .label("垂直带边框 (vertical-border)")
                .on_change(|g: &mut GalleryState| mutate_c(g, "descriptions", |d| d.desc_vertical_bordered = !d.desc_vertical_bordered))
                .build(cx),
            "垂直带边框",
            theme,
        ))
        .child(
            Descriptions::new(vec![
                DescriptionItem::text("UserName", "Zhou Maomao", theme),
                DescriptionItem::text("Telephone", "1810000000", theme),
                DescriptionItem::text("Live", "Hangzhou, Zhejiang", theme),
                DescriptionItem::text("Address", "No. 18, Wantang Road, Xihu District, Hangzhou, Zhejiang, China", theme).span(2),
                DescriptionItem::text("Remark", "empty", theme),
            ])
            .title("Vertical Descriptions")
            .layout(DescriptionsLayout::Vertical)
            .bordered(st.desc_vertical_bordered)
            .column(3)
            .build(cx),
        );

    render_doc_page(
        meta,
        s,
        cx,
        false,
        vec![
            CodeBoxSpec::new("desc-basic", "基本无边框描述列表与列合并 (span)", "三列等宽布局并自动附加冒号，末项通过 .span(2) 跨两列展示长地址。", "Descriptions::new(items).title(\"User Info\").column(3).build(&theme)", d_basic),
            CodeBoxSpec::new("desc-bordered", "带边框与自定义尺寸 (Large / Middle / Small)", "实时切换尺寸与 bordered 网格线，展示 colorFillAlter 标签列、Status 状态徽标与 span(3) 整行合并。", "Descriptions::new(items).bordered(true).size(ComponentSize::Small).column(3).build(&theme)", d_bordered),
            CodeBoxSpec::new("desc-vertical", "垂直布局与垂直带边框", "切换 Switch 对比无边框垂直堆叠与带边框表头行式垂直网格。", "Descriptions::new(items).layout(DescriptionsLayout::Vertical).bordered(true).build(&theme)", d_vertical),
        ],
        vec![
            ApiRow::new("title / extra", "描述列表标题与右上角附加操作", "Option<String> / Option<El>", "None"),
            ApiRow::new("column", "一行的 DescriptionItems 数量 (1..=6)", "usize", "3"),
            ApiRow::new("bordered / colon", "是否展示边框网格 / 无边框时是否显示冒号", "bool", "false / true"),
            ApiRow::new("layout", "描述布局（Horizontal | Vertical）", "DescriptionsLayout", "Horizontal"),
            ApiRow::new("size", "表格密度尺寸（Large | Middle | Small）", "ComponentSize", "Middle"),
            ApiRow::new("DescriptionItem::span", "包含列的数量", "usize", "1"),
        ],
        vec![
            TokenRow::new("labelBg", "带边框模式下标签背景色", "Color", "colorFillAlter (#FAFAFA)"),
            TokenRow::new("labelColor / contentColor", "标签与正文文字颜色", "Color", "colorTextTertiary / colorText"),
            TokenRow::new("titleMarginBottom", "标题与主体间距", "f32", "12.0"),
        ],
    )
}
