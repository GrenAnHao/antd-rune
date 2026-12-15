//! Dedicated 1:1 Official Ant Design v6.7.3 `Card 卡片` documentation page.

use antd_rune::data_display::card::{Card, CardGrid, CardMeta, CardPart, CardTab, CardType};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct CardDocState {
    loading: bool,
    tab_1: String,
    tab_2: String,
}

impl Default for CardDocState {
    fn default() -> Self {
        Self {
            loading: true,
            tab_1: "tab1".into(),
            tab_2: "article".into(),
        }
    }
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_card(meta, s, cx)
}

pub fn doc_card(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: CardDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = row()
        .gap(16.0)
        .flex_wrap()
        .child(
            el().w(300.0).child(
                Card::new()
                    .key("card-doc-basic-md")
                    .title("Default size card")
                    .extra(Button::new("More").key("card-basic-more").link_btn().size(ComponentSize::Small).build(cx))
                    .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                    .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                    .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                    .build(cx),
            ),
        )
        .child(
            el().w(300.0).child(
                Card::new()
                    .key("card-doc-basic-sm")
                    .size(ComponentSize::Small)
                    .title("Small size card")
                    .extra(Button::new("More").key("card-sm-more").link_btn().size(ComponentSize::Small).build(cx))
                    .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                    .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                    .build(cx),
            ),
        );

    // 2. Borderless (`demo/border-less.tsx`)
    let d_borderless = el()
        .w_full()
        .padding(24.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_layout)
        .child(
            el().w(300.0).child(
                Card::new()
                    .key("card-doc-borderless")
                    .variant(Variant::Borderless)
                    .title("Card title")
                    .child(text("Borderless card on layout surface").font(theme.font_base()).color(theme.color_text))
                    .child(text("Elevated subtle shadow").font(theme.font_base()).color(theme.color_text_secondary))
                    .build(cx),
            ),
        );

    // 3. Simple (`demo/simple.tsx`)
    let d_simple = el().w(300.0).child(
        Card::new()
            .key("card-doc-simple")
            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
            .build(cx),
    );

    // 4. Flexible Content (`demo/flexible-content.tsx`)
    let cover_banner = col()
        .w_full()
        .h(140.0)
        .center()
        .gradient(hex(0x69B1FF), hex(0x1677FF))
        .gap(4.0)
        .child(AntIcon::new(&icons::PICTURE).size(28.0).color(hex(0xFFFFFF)).build(cx))
        .child(text("Europe Street Beat").font(theme.font_strong()).color(hex(0xFFFFFF)));
    let d_flexible = el().w(260.0).child(
        Card::new()
            .key("card-doc-flex")
            .hoverable(true)
            .cover(cover_banner)
            .child(
                CardMeta::new("Europe Street beat")
                    .description("www.instagram.com")
                    .build(cx),
            )
            .build(cx),
    );

    // 5. In Column (`demo/in-column.tsx`)
    let d_in_column = el()
        .w_full()
        .padding(20.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_layout)
        .child(
            Row::new()
                .gutter(16.0, 16.0)
                .cols(vec![
                    Col::new(
                        8,
                        Card::new()
                            .key("card-col-1")
                            .title("Card title")
                            .variant(Variant::Borderless)
                            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                            .build(cx),
                    ),
                    Col::new(
                        8,
                        Card::new()
                            .key("card-col-2")
                            .title("Card title")
                            .variant(Variant::Borderless)
                            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                            .build(cx),
                    ),
                    Col::new(
                        8,
                        Card::new()
                            .key("card-col-3")
                            .title("Card title")
                            .variant(Variant::Borderless)
                            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
                            .build(cx),
                    ),
                ])
                .build(cx),
        );

    // 6. Loading (`demo/loading.tsx`)
    let d_loading = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("card-load-sw", !st.loading)
                        .on_change(|gs: &mut GalleryState| {
                            mutate_doc::<CardDocState>(gs, "card", "state", |d| d.loading = !d.loading);
                        })
                        .build(cx),
                )
                .child(Text::new(if st.loading { "Loading skeleton active" } else { "Loaded content" }).build(cx)),
        )
        .child(
            el().w(340.0).child(
                Card::new()
                    .key("card-doc-loading")
                    .loading(st.loading)
                    .child(
                        CardMeta::new("Card title")
                            .avatar(Avatar::icon(&icons::USER).size(AvatarSize::Default).build(cx))
                            .description("This is the loaded description content.")
                            .build(cx),
                    )
                    .action(AntIcon::new(&icons::SETTING).size(15.0).color(theme.color_text_secondary).build(cx))
                    .action(AntIcon::new(&icons::EDIT).size(15.0).color(theme.color_text_secondary).build(cx))
                    .action(AntIcon::new(&icons::ELLIPSIS).size(15.0).color(theme.color_text_secondary).build(cx))
                    .build(cx),
            ),
        );

    // 7. Grid Card (`demo/grid-card.tsx`)
    let grid_cell = |lbl: &str| text(lbl).font(theme.font_base()).color(theme.color_text);
    let d_grid = Card::new()
        .key("card-doc-grid")
        .title("Card Title")
        .body_padding(0.0)
        .grids(vec![
            CardGrid::new(grid_cell("Content")).key("cg-1"),
            CardGrid::new(grid_cell("Static")).key("cg-2").hoverable(false),
            CardGrid::new(grid_cell("Content")).key("cg-3"),
            CardGrid::new(grid_cell("Content")).key("cg-4"),
            CardGrid::new(grid_cell("Content")).key("cg-5"),
            CardGrid::new(grid_cell("Content")).key("cg-6"),
            CardGrid::new(grid_cell("Content")).key("cg-7"),
        ])
        .build(cx);

    // 8. Inner (`demo/inner.tsx`)
    let d_inner = Card::new()
        .key("card-doc-inner")
        .title("Card title")
        .child(
            Card::new()
                .key("card-doc-inner-1")
                .card_type(CardType::Inner)
                .title("Inner Card title")
                .extra(Button::new("More").key("card-inner-m1").link_btn().size(ComponentSize::Small).build(cx))
                .child(text("Inner Card content").font(theme.font_base()).color(theme.color_text))
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-doc-inner-2")
                .card_type(CardType::Inner)
                .title("Inner Card title 2")
                .extra(Button::new("More").key("card-inner-m2").link_btn().size(ComponentSize::Small).build(cx))
                .child(text("Inner Card content 2").font(theme.font_base()).color(theme.color_text))
                .build(cx),
        )
        .build(cx);

    // 9. Tabs (`demo/tabs.tsx`)
    let tab1_body = match st.tab_1.as_str() {
        "tab2" => "content2 — detailed specification tab",
        _ => "content1 — summary panel overview",
    };
    let tab2_body = match st.tab_2.as_str() {
        "app" => "app content",
        "project" => "project content",
        _ => "article content",
    };
    let d_tabs = col()
        .gap(16.0)
        .child(
            Card::new()
                .key("card-doc-tabs-1")
                .title("Card title")
                .extra(Button::new("More").key("card-tabs-more").link_btn().size(ComponentSize::Small).build(cx))
                .tab_list(vec![CardTab::new("tab1", "tab1"), CardTab::new("tab2", "tab2")])
                .active_tab_key(st.tab_1)
                .on_tab_change(|gs: &mut GalleryState, k, _| {
                    mutate_doc::<CardDocState>(gs, "card", "state", |d| d.tab_1 = k.to_owned());
                })
                .child(text(tab1_body).font(theme.font_base()).color(theme.color_text))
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
                .active_tab_key(st.tab_2)
                .tab_extra(Text::new("Extra").secondary().build(cx))
                .on_tab_change(|gs: &mut GalleryState, k, _| {
                    mutate_doc::<CardDocState>(gs, "card", "state", |d| d.tab_2 = k.to_owned());
                })
                .child(text(tab2_body).font(theme.font_base()).color(theme.color_text))
                .build(cx),
        );

    // 10. Meta + Actions (`demo/meta.tsx`)
    let mut parts = PartModifiers::default();
    parts.push_part(CardPart::Header, |el, t| el.fill(t.color_fill_alter));
    let d_meta = el().w(300.0).child(
        Card::new()
            .key("card-doc-meta")
            .cover(
                col()
                    .w_full()
                    .h(120.0)
                    .center()
                    .fill(theme.primary.bg)
                    .child(AntIcon::new(&icons::ANT_DESIGN).size(40.0).color(theme.primary.base).build(cx)),
            )
            .parts(parts)
            .action(AntIcon::new(&icons::SETTING).size(15.0).color(theme.color_text_secondary).build(cx))
            .action(AntIcon::new(&icons::EDIT).size(15.0).color(theme.color_text_secondary).build(cx))
            .action(AntIcon::new(&icons::ELLIPSIS).size(15.0).color(theme.color_text_secondary).build(cx))
            .child(
                CardMeta::new("Card title")
                    .avatar(Avatar::text("U").size(AvatarSize::Default).build(cx))
                    .description("This is the description")
                    .build(cx),
            )
            .build(cx),
    );

    let demos = vec![
        CodeBoxSpec::new("card-basic", "典型卡片 (basic)", "包含标题、内容、操作区域，支持 Small 紧凑尺寸。", "Card::new().title(\"Default size card\").extra(more).child(...).build(cx)", d_basic),
        CodeBoxSpec::new("card-borderless", "无边框 (border-less)", "在灰色背景上使用无边框并带投影的卡片。", "Card::new().variant(Variant::Borderless).title(\"Card title\").build(cx)", d_borderless),
        CodeBoxSpec::new("card-simple", "简洁卡片 (simple)", "只包含内容区域的极简卡片。", "Card::new().child(content).build(cx)", d_simple),
        CodeBoxSpec::new("card-flexible-content", "更灵活的内容展示 (flexible-content)", "结合 cover 封面图、hoverable 浮起交互与 CardMeta。", "Card::new().hoverable(true).cover(banner).child(CardMeta::new(...).build(cx)).build(cx)", d_flexible),
        CodeBoxSpec::new("card-in-column", "栅格卡片 (in-column)", "在概览页与 24 栅格系统搭配的多列卡片布局。", "Row::new().gutter(16.0, 16.0).cols(vec![Col::new(8, card), ...]).build(cx)", d_in_column),
        CodeBoxSpec::new("card-loading", "预加载的卡片 (loading)", "数据读入前显示骨架屏占位块，支持点击 Switch 切换状态。", "Card::new().loading(loading).child(meta).build(cx)", d_loading),
        CodeBoxSpec::new("card-grid-card", "网格型内嵌卡片 (grid-card)", "使用 CardGrid::new(child).width_pct(25.0) 划分四等分网格，支持禁用单格悬停。", "Card::new().title(\"Card Title\").grids(cells).build(cx)", d_grid),
        CodeBoxSpec::new("card-inner", "内部卡片 (inner)", "通过 card_type(CardType::Inner) 在多区块卡片内部嵌套层级容器。", "Card::new().card_type(CardType::Inner).title(\"Inner Card title\").build(cx)", d_inner),
        CodeBoxSpec::new("card-tabs", "带页签的卡片 (tabs)", "通过 tab_list 与 on_tab_change 实现带页签切换的多视图卡片。", "Card::new().tab_list(tabs).active_tab_key(key).on_tab_change(...).build(cx)", d_tabs),
        CodeBoxSpec::new("card-meta", "支持更多内容配置 (meta)", "组合封面、底部操作栏 actions 与 CardMeta（头像/标题/描述）。", "Card::new().cover(el).action(ic).child(CardMeta::new(...).build(cx)).build(cx)", d_meta),
    ];

    let apis = vec![
        ApiRow::new("title / extra", "卡片标题与右上角操作区域", "Option<String> / Option<El>", "None"),
        ApiRow::new("variant / card_type", "边框形态与内嵌卡片类型", "Variant / CardType", "Outlined / Default"),
        ApiRow::new("size", "卡片尺寸（Middle / Small）", "ComponentSize", "Middle"),
        ApiRow::new("loading / hoverable", "骨架预加载与悬停阴影交互", "bool", "false"),
        ApiRow::new("cover / actions / grids", "封面插槽、底部操作栏与网格分格", "El / Vec<El> / Vec<CardGrid>", "-"),
        ApiRow::new("tab_list / active_tab_key / on_tab_change", "页签列表、受控键及切换回调", "Vec<CardTab> / Option<String>", "-"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<CardPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("card_padding_lg", "标准卡片内边距", "f32", "24.0"),
        TokenRow::new("border_radius_lg", "卡片圆角大小", "f32", "8.0"),
        TokenRow::new("color_bg_container", "卡片容器背景色", "Color", "#FFFFFF"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
