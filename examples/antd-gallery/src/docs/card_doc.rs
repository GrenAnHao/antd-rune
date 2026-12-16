//! Dedicated 1:1 Official Ant Design v6.7.3 `Card 卡片` documentation page.

use antd_rune::data_display::card::{Card, CardGrid, CardMeta, CardTab, CardType};
use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, text};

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
            tab_2: "app".into(),
        }
    }
}

fn card_more_link(key: &str, theme: &AntTheme) -> El {
    el().key(key)
        .role("link")
        .label("More")
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(2.0, 1.0, theme.primary.border)
        .hover_group_pointer()
        .child(
            text("More")
                .font(theme.font_base())
                .color(theme.primary.base)
                .group_color(theme.primary.hover),
        )
}

fn card_paragraphs(lines: &[&str], theme: &AntTheme) -> El {
    let sel = theme.primary.base.alpha(0.22);
    col().w_full().pt(14.0).pb(14.0).gap(14.0).children(
        lines.iter().map(|line| {
            text(*line)
                .font(theme.font_base())
                .color(theme.color_text)
                .selectable(true)
                .selection_color(sel)
        }),
    )
}

fn meta_actions(prefix: &str, interactive: bool, cx: &UiCtx) -> Vec<El> {
    let theme = cx.theme();
    let specs: [(&str, &rune::Icon, &str); 3] = [
        ("setting", &icons::SETTING, "Setting"),
        ("edit", &icons::EDIT, "Edit"),
        ("ellipsis", &icons::ELLIPSIS, "More"),
    ];
    specs
        .into_iter()
        .map(|(slug, ic, name)| {
            let icon_el = AntIcon::new(ic)
                .size(15.0)
                .color(theme.color_text_secondary)
                .group_color(theme.primary.base)
                .build(cx);
            let mut btn = el()
                .key(format!("{prefix}-{slug}"))
                .role("button")
                .label(name)
                .w_full()
                .h_full()
                .center()
                .cursor(Cursor::Pointer)
                .child(icon_el);
            if interactive {
                btn = btn
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(move |gs: &mut GalleryState| {
                        gs.feedback.message.info(format!("Card action: {name}"));
                    });
            }
            btn
        })
        .collect()
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_card(meta, s, cx)
}

pub fn doc_card(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: CardDocState = read_doc(cx, "state");

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = col()
        .gap(16.0)
        .child(
            el().w(300.0).child(
                Card::new()
                    .key("card-doc-basic-md")
                    .title("Default size card")
                    .extra(card_more_link("card-basic-more", theme))
                    .child(card_paragraphs(&["Card content", "Card content", "Card content"], theme))
                    .build(cx),
            ),
        )
        .child(
            el().w(300.0).child(
                Card::new()
                    .key("card-doc-basic-sm")
                    .size(ComponentSize::Small)
                    .title("Small size card")
                    .extra(card_more_link("card-sm-more", theme))
                    .child(card_paragraphs(&["Card content", "Card content", "Card content"], theme))
                    .build(cx),
            ),
        );

    // 2. Borderless (`demo/border-less.tsx`)
    let d_borderless = el().w(300.0).child(
        Card::new()
            .key("card-doc-borderless")
            .variant(Variant::Borderless)
            .title("Card title")
            .child(card_paragraphs(&["Card content", "Card content", "Card content"], theme))
            .build(cx),
    );

    // 3. Simple (`demo/simple.tsx`)
    let d_simple = el().w(300.0).child(
        Card::new()
            .key("card-doc-simple")
            .child(card_paragraphs(&["Card content", "Card content", "Card content"], theme))
            .build(cx),
    );

    // 4. Flexible Content (`demo/flexible-content.tsx`)
    let cover_banner = col()
        .w_full()
        .h(150.0)
        .center()
        .gradient(hex(0x69B1FF), hex(0x1677FF))
        .child(AntIcon::new(&icons::PICTURE).size(36.0).color(hex(0xFFFFFF)).build(cx));
    let d_flexible = el().w(240.0).child(
        Card::new()
            .key("card-doc-flex")
            .hoverable(true)
            .variant(Variant::Borderless)
            .cover(cover_banner)
            .child(
                CardMeta::new("Europe Street beat")
                    .description("www.instagram.com")
                    .build(cx),
            )
            .build(cx),
    );

    // 5. In Column (`demo/in-column.tsx`)
    let in_col_card = |k: &str| {
        Card::new()
            .key(k)
            .title("Card title")
            .variant(Variant::Borderless)
            .child(text("Card content").font(theme.font_base()).color(theme.color_text))
            .build(cx)
    };
    let d_in_column = Row::new()
        .gutter(16.0, 16.0)
        .cols(vec![
            Col::new(8, in_col_card("card-col-1")),
            Col::new(8, in_col_card("card-col-2")),
            Col::new(8, in_col_card("card-col-3")),
        ])
        .build(cx);

    // 6. Loading (`demo/loading.tsx`)
    let load_card = |k: &str, seed: &str| {
        let mut cb = Card::new().key(k).loading(st.loading).child(
            CardMeta::new("Card title")
                .avatar(Avatar::icon(&icons::USER).size(AvatarSize::Default).build(cx))
                .description_el(
                    col()
                        .gap(14.0)
                        .child(text("This is the description").font(theme.font_base()).color(theme.color_text_tertiary))
                        .child(text("This is the description").font(theme.font_base()).color(theme.color_text_tertiary)),
                )
                .build(cx),
        );
        for act in [
            AntIcon::new(&icons::EDIT).size(15.0).color(theme.color_text_secondary).group_color(theme.primary.base).build(cx),
            AntIcon::new(&icons::SETTING).size(15.0).color(theme.color_text_secondary).group_color(theme.primary.base).build(cx),
            AntIcon::new(&icons::ELLIPSIS).size(15.0).color(theme.color_text_secondary).group_color(theme.primary.base).build(cx),
        ] {
            let _ = seed;
            cb = cb.action(act);
        }
        el().w(300.0).child(cb.build(cx))
    };
    let d_loading = col()
        .gap(16.0)
        .items_start()
        .child(
            Switch::new("card-load-sw", !st.loading)
                .label("Show card content")
                .on_change(|gs: &mut GalleryState| {
                    mutate_doc::<CardDocState>(gs, "card", "state", |d| d.loading = !d.loading);
                })
                .build(cx),
        )
        .child(load_card("card-doc-loading-1", "1"))
        .child(load_card("card-doc-loading-2", "2"));

    // 7. Grid Card (`demo/grid-card.tsx`)
    let grid_cell = || text("Content").font(theme.font_base()).color(theme.color_text);
    let d_grid = Card::new()
        .key("card-doc-grid")
        .title("Card Title")
        .body_padding(0.0)
        .grids(vec![
            CardGrid::new(grid_cell()).key("cg-1"),
            CardGrid::new(grid_cell()).key("cg-2").hoverable(false),
            CardGrid::new(grid_cell()).key("cg-3"),
            CardGrid::new(grid_cell()).key("cg-4"),
            CardGrid::new(grid_cell()).key("cg-5"),
            CardGrid::new(grid_cell()).key("cg-6"),
            CardGrid::new(grid_cell()).key("cg-7"),
        ])
        .build(cx);

    // 8. Inner (`demo/inner.tsx`)
    let inner_card = |k: &str, mk: &str| {
        Card::new()
            .key(k)
            .card_type(CardType::Inner)
            .title("Inner Card title")
            .extra(card_more_link(mk, theme))
            .child(text("Inner Card content").font(theme.font_base()).color(theme.color_text))
            .build(cx)
    };
    let d_inner = Card::new()
        .key("card-doc-inner")
        .title("Card title")
        .child(
            col()
                .w_full()
                .gap(16.0)
                .child(inner_card("card-doc-inner-1", "card-inner-m1"))
                .child(inner_card("card-doc-inner-2", "card-inner-m2")),
        )
        .build(cx);

    // 9. Tabs (`demo/tabs.tsx`)
    let tab1_body = match st.tab_1.as_str() {
        "tab2" => "content2",
        _ => "content1",
    };
    let tab2_body = match st.tab_2.as_str() {
        "article" => "article content",
        "project" => "project content",
        _ => "app content",
    };
    let d_tabs = col()
        .w_full()
        .gap(44.0)
        .child(
            Card::new()
                .key("card-doc-tabs-1")
                .title("Card title")
                .extra(card_more_link("card-tabs-more", theme))
                .tab_list(vec![CardTab::new("tab1", "tab1"), CardTab::new("tab2", "tab2")])
                .active_tab_key(st.tab_1)
                .on_tab_change(|gs: &mut GalleryState, k, _| {
                    mutate_doc::<CardDocState>(gs, "card", "state", |d| d.tab_1 = k.to_owned());
                })
                .child(card_paragraphs(&[tab1_body], theme))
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
                .tab_size(ComponentSize::Middle)
                .tab_extra(card_more_link("card-tabs-more-2", theme))
                .on_tab_change(|gs: &mut GalleryState, k, _| {
                    mutate_doc::<CardDocState>(gs, "card", "state", |d| d.tab_2 = k.to_owned());
                })
                .child(card_paragraphs(&[tab2_body], theme))
                .build(cx),
        );

    // 10. Meta + Actions (`demo/meta.tsx`)
    let mut meta_card = Card::new()
        .key("card-doc-meta")
        .cover(
            col()
                .w_full()
                .h(180.0)
                .center()
                .fill(theme.primary.bg)
                .child(AntIcon::new(&icons::ANT_DESIGN).size(42.0).color(theme.primary.base).build(cx)),
        )
        .child(
            CardMeta::new("Card title")
                .avatar(Avatar::text("U").size(AvatarSize::Default).build(cx))
                .description("This is the description")
                .build(cx),
        );
    for act in meta_actions("card-meta-act", true, cx) {
        meta_card = meta_card.action(act);
    }
    let d_meta = el().w(300.0).child(meta_card.build(cx));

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
        ApiRow::new("tab_list / active_tab_key / tab_size / on_tab_change", "页签列表、受控键、尺寸及切换回调", "Vec<CardTab> / Option<String>", "-"),
        ApiRow::new("parts", "语义子部件样式注入", "PartModifiers<CardPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("card_padding_lg", "标准卡片内边距", "f32", "24.0"),
        TokenRow::new("border_radius_lg", "卡片圆角大小", "f32", "8.0"),
        TokenRow::new("color_bg_container", "卡片容器背景色", "Color", "#FFFFFF"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
