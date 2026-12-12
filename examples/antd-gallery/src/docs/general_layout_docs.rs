//! Dedicated doc pages for General (`float-button`, `icon`, `typography`) & Layout (`divider`, `flex`, `grid`, `layout`, `masonry`, `space`, `splitter`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    match meta.slug {
        "float-button" => doc_float_button(meta, s, theme),
        "icon" => doc_icon(meta, s, theme),
        "typography" => doc_typography(meta, s, theme),
        "divider" => doc_divider(meta, s, theme),
        "flex" => doc_flex(meta, s, theme),
        "grid" => doc_grid(meta, s, theme),
        "layout" => doc_layout(meta, s, theme),
        "masonry" => doc_masonry(meta, s, theme),
        "space" => doc_space(meta, s, theme),
        _ => doc_splitter(meta, s, theme),
    }
}

fn doc_float_button(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let shape = if s.float_shape_square { FloatButtonShape::Square } else { FloatButtonShape::Circle };
    let d1 = col()
        .gap(12.0)
        .child(
            Switch::new("fb-shape-sw", s.float_shape_square)
                .checked_children("Square")
                .unchecked_children("Circle")
                .label("切换悬浮按钮形状")
                .on_change(|st: &mut GalleryState| st.float_shape_square = !st.float_shape_square)
                .build(theme),
        )
        .child(
            row()
                .gap(20.0)
                .center_y()
                .child(FloatButton::new().key("fb-d1").shape(shape).icon(&icons::QUESTION_CIRCLE).tooltip("帮助中心").on_press(|st: &mut GalleryState| st.messages.info("打开帮助中心")).build(theme))
                .child(FloatButton::new().key("fb-d2").primary().shape(shape).icon(&icons::FILE_TEXT).badge(5).tooltip("文档消息").build(theme))
                .child(FloatButton::new().key("fb-d3").shape(FloatButtonShape::Square).icon(&icons::FILE_TEXT).description("DOC").build(theme))
                .child(FloatButton::back_top().key("fb-d4").on_press(|st: &mut GalleryState| st.messages.success("已回到顶部")).build(theme)),
        );

    let d2 = row()
        .w_full()
        .min_h(136.0)
        .gap(16.0)
        .justify_between()
        .items_end()
        .child(Text::new("点击右下角主按钮展开/折叠悬浮菜单组").secondary().build(theme))
        .child(
            FloatButtonGroup::new("fb-doc-grp")
                .open(s.float_group_open)
                .shape(shape)
                .trigger_icon(&icons::MORE)
                .item(FloatButton::new().key("fb-gi-1").icon(&icons::STAR).tooltip("收藏").build(theme))
                .item(FloatButton::new().key("fb-gi-2").icon(&icons::SETTING).tooltip("偏好设置").build(theme))
                .on_toggle(|st: &mut GalleryState| st.float_group_open = !st.float_group_open)
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("fb-basic", "基本用法与形状徽标", "支持 Circle / Square 两种形状、主色高亮、描述文案、右上角徽标数及 BackTop 快捷按钮。", "FloatButton::new().primary().icon(&icons::QUESTION_CIRCLE).badge(5).build(&theme)\nFloatButton::back_top().build(&theme)", d1),
            CodeBoxSpec::new("fb-group", "浮动按钮菜单组 (FloatButtonGroup)", "点击触发器向上展开一组关联快捷动作按钮，再次点击收起。", "FloatButtonGroup::new(\"fb-grp\").open(s.float_group_open)\n    .on_toggle(|st: &mut State| st.float_group_open = !st.float_group_open).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("button_type", "按钮视觉类型", "FloatButtonType (Default | Primary)", "Default"),
            ApiRow::new("shape", "按钮圆角形状", "FloatButtonShape (Circle | Square)", "Circle"),
            ApiRow::new("description", "方形按钮底部简短文字", "Option<String>", "None"),
            ApiRow::new("badge", "右上角数字徽标", "Option<u32>", "None"),
        ],
        vec![TokenRow::new("box_shadow_secondary", "悬浮抬升多层阴影", "[Shadow; 3]", "0 6px 16px rgba(0,0,0,0.08)")],
    )
}

fn doc_icon(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let catalog = icons::all_icons();
    let total_icons = catalog.len();
    let grid = row().w_full().flex_wrap().gap(10.0).children(catalog.into_iter().take(36).map(|(name, ic)| {
        let copy_name = name;
        col()
            .key(format!("ic-tile-{name}"))
            .role("button")
            .label(name)
            .w(134.0)
            .py(14.0)
            .px(8.0)
            .gap(8.0)
            .center()
            .radius(theme.border_radius)
            .fill(theme.color_fill_quaternary)
            .hover_group_pointer()
            .hover_fill(theme.primary.bg)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(move |st: &mut GalleryState| {
                st.messages.success(format!("已复制图标名: {copy_name}"));
            })
            .child(
                AntIcon::new(ic)
                    .size(22.0)
                    .color(theme.color_text)
                    .group_color(theme.primary.base)
                    .build(theme),
            )
            .child(
                text(name)
                    .w_full()
                    .align(rune::Align::Center)
                    .font(theme.font_sm())
                    .color(theme.color_text_secondary)
                    .group_color(theme.primary.base)
                    .truncate(),
            )
    }));

    let tinted = row()
        .gap(24.0)
        .center_y()
        .child(AntIcon::new(&icons::CHECK_CIRCLE_FILLED).size(24.0).color(theme.success.base).build(theme))
        .child(AntIcon::new(&icons::INFO_CIRCLE_FILLED).size(24.0).color(theme.primary.base).build(theme))
        .child(AntIcon::new(&icons::EXCLAMATION_CIRCLE_FILLED).size(24.0).color(theme.warning.base).build(theme))
        .child(AntIcon::new(&icons::HEART_FILLED).size(24.0).color(PresetColor::Pink.seed()).build(theme))
        .child(AntIcon::new(&icons::STAR_FILLED).size(26.0).color(PresetColor::Gold.seed()).build(theme))
        .child(AntIcon::new(&icons::SYNC).size(22.0).color(theme.primary.base).spin(true).build(theme))
        .child(AntIcon::new(&icons::LOADING).size(22.0).color(theme.primary.base).spin(true).build(theme))
        .child(AntIcon::new(&icons::SETTING).size(22.0).color(theme.color_text_secondary).spin(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new("icon-catalog", "官方 @ant-design/icons-svg 矢量图标库 (点击复制名称)", "直接复用 Ant Design 官方 1024×1024 SVG 路径（已内置 188 个常用 Outlined / Filled 图标），由 GPU 原生光栅化，零字体依赖。", "AntIcon::new(&icons::SEARCH).size(20.0).color(theme.primary.base).build(&theme)", grid),
            CodeBoxSpec::new("icon-color", "语义着色与 GPU 原生旋转动效 (spin)", "通过 .size(px)、.color(Color) 与 .spin(true) 绑定主题色与 60/120fps 持续旋转动画。", "AntIcon::new(&icons::SYNC).size(22.0).color(theme.primary.base).spin(true).build(&theme)", tinted),
        ],
        vec![
            ApiRow::new("size", "图标渲染像素宽高", "f32", "16.0"),
            ApiRow::new("color", "图标着色（默认继承 colorText）", "Option<Color>", "theme.color_text"),
            ApiRow::new("spin", "是否开启 1.0s 持续 GPU 旋转动画", "bool", "false"),
            ApiRow::new("rotate", "静态顺时针旋转角度（度）", "Option<f32>", "None"),
            ApiRow::new("label", "无障碍 img 角色可读名称", "Option<String>", "None"),
        ],
        vec![
            TokenRow::new("font_size_icon", "标准内联图标基准尺寸", "f32", "12.0 / 14.0"),
            TokenRow::new("icons::all_icons()", "官方同步内置图标总数", "usize", if total_icons > 0 { "188" } else { "0" }),
        ],
    )
}

fn doc_typography(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let titles = col()
        .gap(6.0)
        .child(Title::new("h1. Ant Design", 1).build(theme))
        .child(Title::new("h2. Ant Design", 2).build(theme))
        .child(Title::new("h3. Ant Design", 3).build(theme))
        .child(Title::new("h4. Ant Design", 4).build(theme))
        .child(Title::new("h5. Ant Design", 5).build(theme));

    let texts = col()
        .gap(8.0)
        .child(Text::new("Ant Design (default)").build(theme))
        .child(Text::new("Ant Design (secondary)").secondary().build(theme))
        .child(Text::new("Ant Design (success)").text_type(TextType::Success).build(theme))
        .child(Text::new("Ant Design (warning)").text_type(TextType::Warning).build(theme))
        .child(Text::new("Ant Design (danger)").text_type(TextType::Danger).build(theme))
        .child(
            row()
                .flex_wrap()
                .center_y()
                .gap(10.0)
                .child(Text::new("Ant Design (mark)").mark(true).build(theme))
                .child(Text::new("Ant Design (code)").code(true).build(theme))
                .child(Text::new("Ctrl + K").keyboard(true).build(theme))
                .child(Text::new("Deleted").delete(true).build(theme)),
        )
        .child(
            Text::new(format!("可复制文本 (已复制 {} 次)", s.copied_count))
                .copyable(|st: &mut GalleryState, _| {
                    st.copied_count += 1;
                    st.messages.success("文本已拷贝");
                })
                .build(theme),
        )
        .child(Link::new("https://ant-design.antgroup.com").underline(true).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("typo-title", "标题组件 (Title H1..H5)", "展示不同级别的标题，严格对应 38 / 30 / 24 / 20 / 16 字阶与 600 字重。", "Title::new(\"h1. Ant Design\", 1).build(&theme)", titles),
            CodeBoxSpec::new("typo-text", "文本修饰与可复制交互", "内置语义色彩、code 代码块、keyboard 键帽、mark 荧光标记与一键拷贝按钮。", "Text::new(\"cargo run\").code(true).build(&theme)\nText::new(\"Copy me\").copyable(|st, _| ...).build(&theme)", texts),
        ],
        vec![
            ApiRow::new("Title::new(text, level)", "1..=5 级标题", "(&str, u8)", "level = 1"),
            ApiRow::new("Text::text_type", "语义状态色彩", "TextType (Default | Secondary | Success | Warning | Danger)", "Default"),
            ApiRow::new("code / keyboard / mark", "代码胶囊、键盘按键、高亮标记样式", "bool", "false"),
            ApiRow::new("copyable", "右侧附带一键复制图标与点击回调", "Fn(&mut S, &str)", "-"),
        ],
        vec![TokenRow::new("font_size_heading_1..5", "一级至五级标题字号", "f32", "38 / 30 / 24 / 20 / 16")],
    )
}

fn doc_divider(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let horiz = col()
        .gap(4.0)
        .child(Text::new("蚂蚁企业级设计体系标准段落文本，上方为常规实线分割。").build(theme))
        .child(Divider::new().build(theme))
        .child(Divider::new().text("居中标题 Center").build(theme))
        .child(Divider::new().orientation(DividerOrientation::Left).text("左对齐 Left").plain(true).build(theme))
        .child(Divider::new().orientation(DividerOrientation::Right).text("右对齐 Dashed").dashed(true).build(theme));

    let vert = row()
        .center_y()
        .child(Link::new("编辑").build(theme))
        .child(Divider::vertical().build(theme))
        .child(Link::new("发布").build(theme))
        .child(Divider::vertical().build(theme))
        .child(Link::new("归档").build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("div-horiz", "水平分割线与文字位置", "默认为水平分割线，可在中间或左右两侧加入文字，支持 dashed 虚线与 plain 正文样式。", "Divider::new().orientation(DividerOrientation::Left).text(\"Left\").build(&theme)", horiz),
            CodeBoxSpec::new("div-vert", "垂直行内分割线", "使用 Divider::vertical() 分隔表格行内多个操作链接。", "Divider::vertical().build(&theme)", vert),
        ],
        vec![
            ApiRow::new("orientation", "嵌套标题位置", "DividerOrientation (Left | Center | Right)", "Center"),
            ApiRow::new("dashed / plain", "是否虚线 / 文字使用普通正文字重", "bool", "false"),
        ],
        vec![TokenRow::new("color_split", "分割线描边颜色", "Color", "rgba(5,5,5,0.06)")],
    )
}

fn doc_flex(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let block = |i: usize| {
        el().w(68.0)
            .h(36.0)
            .radius(4.0)
            .fill(if i % 2 == 0 { theme.primary.base } else { theme.primary.hover })
            .center()
            .child(text(format!("Box {i}")).font(theme.font_sm()).color(rune::Color::WHITE))
    };
    let d1 = col()
        .gap(12.0)
        .child(Flex::new().justify(FlexJustify::SpaceBetween).align(FlexAlign::Center).child(block(1)).child(block(2)).child(block(3)).build(theme))
        .child(Flex::new().justify(FlexJustify::Center).gap(FlexGap::Large).child(block(4)).child(block(5)).build(theme));

    let d2 = Flex::new()
        .vertical(true)
        .gap(FlexGap::Small)
        .child(Alert::new("垂直弹性列 Item 1").alert_type(AlertType::Info).build(theme))
        .child(Alert::new("垂直弹性列 Item 2").success().build(theme))
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("flex-align", "主轴对齐与间距", "通过 FlexJustify 与 FlexGap 快速控制子项的分布与间距（Small / Middle / Large）。", "Flex::new().justify(FlexJustify::SpaceBetween).gap(FlexGap::Middle).build(&theme)", d1),
            CodeBoxSpec::new("flex-vert", "垂直方向弹性容器", "开启 .vertical(true) 构建自适应纵向堆叠布局。", "Flex::new().vertical(true).gap(FlexGap::Small).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("vertical", "主轴是否垂直方向", "bool", "false"),
            ApiRow::new("justify", "主轴对齐方式", "FlexJustify", "Start"),
            ApiRow::new("align", "交叉轴对齐方式", "FlexAlign", "Stretch"),
            ApiRow::new("gap", "预设或自定义像素间距", "FlexGap (Small | Middle | Large | Custom(f32))", "Small"),
        ],
        vec![TokenRow::new("padding_xs / sm / lg", "Small / Middle / Large 对应间距", "f32", "8 / 16 / 24")],
    )
}

fn doc_grid(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let cell = |txt: &str, dark: bool| {
        el().w_full()
            .py(10.0)
            .radius(4.0)
            .fill(if dark { theme.primary.base } else { theme.primary.hover })
            .center()
            .child(text(txt.to_owned()).font(theme.font_sm()).color(rune::Color::WHITE))
    };
    let d1 = col()
        .gap(10.0)
        .child(
            Slider::new("grid-doc-gutter", s.grid_gutter)
                .range(0.0, 32.0)
                .step(4.0)
                .marks(vec![(0.0, "0"), (8.0, "8"), (16.0, "16"), (24.0, "24"), (32.0, "32")])
                .on_change(|st: &mut GalleryState, v, _| st.grid_gutter = v)
                .build(theme),
        )
        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(12, cell("col-12", true))).col(Col::new(12, cell("col-12", false))).build(theme))
        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(8, cell("col-8", true))).col(Col::new(8, cell("col-8", false))).col(Col::new(8, cell("col-8", true))).build(theme))
        .child(Row::new().gutter(s.grid_gutter, 8.0).col(Col::new(6, cell("col-6", true))).col(Col::new(6, cell("col-6", false))).col(Col::new(6, cell("col-6", true))).col(Col::new(6, cell("col-6", false))).build(theme));

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("grid-basic", "24 栅格基础排版与动态区块间隔", "拖动上方滑块实时调节 Row::gutter(horizontal, vertical)，Col(span) 按 24 等分比例自适应伸缩。", "Row::new().gutter(16.0, 16.0)\n    .col(Col::new(6, card_a))\n    .col(Col::new(18, card_b))\n    .build(&theme)", d1)],
        vec![
            ApiRow::new("Row::gutter", "水平与垂直栅格间距", "(f32, f32)", "(0.0, 0.0)"),
            ApiRow::new("Col::new(span, child)", "栅格占位格数（1..=24）", "(u8, El)", "-"),
        ],
        vec![TokenRow::new("grid_columns", "栅格总列数常量", "u8", "24")],
    )
}

fn doc_layout(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let preview = el()
        .w_full()
        .h(200.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .clip_x()
        .clip_y()
        .child(
            Layout::new()
                .has_sider(true)
                .child(
                    Sider::new("doc-demo-sider")
                        .width(156.0)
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
                                ],
                            )
                            .menu_theme(MenuTheme::Dark)
                            .inline_collapsed(s.sider_collapsed)
                            .selected("m1")
                            .build(theme),
                        )
                        .build(theme),
                )
                .child(
                    Layout::new()
                        .child(Header::new().height(42.0).child(text("Header 顶栏").font(theme.font_strong()).color(theme.color_text)).build(theme))
                        .child(Content::new().padding(14.0).child(text("Content 主内容区（点击左下角折叠按钮体验 Sider 收起）").font(theme.font_base()).color(theme.color_text_secondary)).build(theme))
                        .child(Footer::new().child(text("Ant Design ©2026 Created by Ant UED").font(theme.font_sm()).color(theme.color_text_tertiary)).build(theme))
                        .build(theme),
                )
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("layout-sider", "侧边可折叠企业级布局 (Sider + Header + Content + Footer)", "深色侧边栏默认采用官方 #001529 海军蓝配色（折叠条 #002140），支持点击底部触发条动态收起。", "Layout::new().has_sider(true).child(sider).child(main_layout).build(&theme)", preview)],
        vec![
            ApiRow::new("Layout::has_sider", "声明子元素包含水平排列的 Sider", "bool", "false"),
            ApiRow::new("Sider::collapsible", "是否开启底部可折叠触发条", "bool", "false"),
            ApiRow::new("Sider::sider_theme", "侧边栏亮色 (#FFFFFF) 或暗色 (#001529)", "SiderTheme (Light | Dark)", "Dark"),
        ],
        vec![TokenRow::new("layout_sider_bg_dark", "暗色侧边栏背景色", "Color", "#001529")],
    )
}

fn doc_masonry(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let heights = [
        (56.0, "卡片 1 · 56px", theme.primary.bg),
        (92.0, "卡片 2 · 92px", theme.success.bg),
        (68.0, "卡片 3 · 68px", theme.warning.bg),
        (84.0, "卡片 4 · 84px", theme.info.bg),
        (52.0, "卡片 5 · 52px", theme.error.bg),
        (76.0, "卡片 6 · 76px", theme.primary.bg),
    ];
    let mut m = Masonry::new(3).gutter(12.0);
    for (i, (h, lbl, bg)) in heights.into_iter().enumerate() {
        m = m.item(
            el().key(format!("mas-tile-{i}"))
                .w_full()
                .h(h)
                .radius(theme.border_radius_lg)
                .fill(bg)
                .border(1.0, theme.color_border_secondary)
                .center()
                .child(text(lbl).font(theme.font_strong()).color(theme.color_text)),
        );
    }

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("masonry-basic", "不等高三列瀑布流", "Masonry 自动将不同高度的卡片分配至当前累计高度最短的列，消除传统网格行高留白。", "Masonry::new(3).gutter(12.0).item(card_a).item(card_b).build(&theme)", m.build(theme)).ribbon("6.0.0")],
        vec![
            ApiRow::new("Masonry::new(columns)", "瀑布流列数", "usize", "3"),
            ApiRow::new("gutter", "列与行之间的像素间距", "f32", "16.0"),
        ],
        vec![TokenRow::new("padding", "默认卡片间距", "f32", "16.0")],
    )
}

fn doc_space(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let gap = match s.space_size.as_str() {
        "Small" => FlexGap::Small,
        "Large" => FlexGap::Large,
        _ => FlexGap::Middle,
    };
    let d1 = col()
        .gap(12.0)
        .child(
            RadioGroup::new(
                "space-sz-rg",
                vec![
                    ChoiceOption::new("Small", "Small"),
                    ChoiceOption::new("Middle", "Middle"),
                    ChoiceOption::new("Large", "Large"),
                ],
                s.space_size.clone(),
            )
            .option_type(RadioOptionType::Button)
            .on_change(|st: &mut GalleryState, v, _| st.space_size = v.to_owned())
            .build(theme),
        )
        .child(
            Space::new()
                .size(gap)
                .split(true)
                .child(Button::new("Primary").primary().build(theme))
                .child(Button::new("Default").build(theme))
                .child(Button::new("Dashed").dashed().build(theme))
                .build(theme),
        );

    let r = theme.border_radius;
    let d2 = SpaceCompact::new()
        .child(
            Button::new("拷贝")
                .icon(&icons::COPY)
                .corners([r, 0.0, 0.0, r])
                .border_sides([1.0, 0.0, 1.0, 1.0])
                .build(theme),
        )
        .child(
            Button::new("编辑")
                .icon(&icons::EDIT)
                .corners([0.0; 4])
                .border_sides([1.0, 0.0, 1.0, 1.0])
                .build(theme),
        )
        .child(
            Button::new("导出")
                .primary()
                .icon(&icons::DOWNLOAD)
                .corners([0.0, r, r, 0.0])
                .build(theme),
        )
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("space-basic", "间距尺寸与分隔符", "实时切换 Small / Middle / Large 三档间距，并开启 .split(true) 自动插入分隔竖线。", "Space::new().size(FlexGap::Middle).split(true).child(a).child(b).build(&theme)", d1),
            CodeBoxSpec::new("space-compact", "紧凑组合模式 (SpaceCompact)", "零间隙无缝拼接多个相关按钮或输入控件。", "SpaceCompact::new().child(btn1).child(btn2).build(&theme)", d2),
        ],
        vec![
            ApiRow::new("size", "间距大小", "FlexGap (Small | Middle | Large)", "Small"),
            ApiRow::new("split", "是否在相邻子元素间渲染分割线", "bool", "false"),
        ],
        vec![TokenRow::new("padding_xs / sm / lg", "三档标准间距像素值", "f32", "8 / 16 / 24")],
    )
}

fn doc_splitter(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let box_el = el()
        .w_full()
        .h(168.0)
        .radius(theme.border_radius_lg)
        .border(1.0, theme.color_border_secondary)
        .clip_x()
        .child(
            Splitter::new(
                "doc-splitter",
                col()
                    .w_full()
                    .h_full()
                    .center()
                    .fill(theme.color_fill_quaternary)
                    .gap(4.0)
                    .child(text("左侧面板 First").font(theme.font_strong()).color(theme.color_text))
                    .child(Tag::new(format!("{:.0}%", s.split_ratio * 100.0)).preset(PresetColor::Blue).build(theme)),
                col()
                    .w_full()
                    .h_full()
                    .center()
                    .fill(theme.color_bg_container)
                    .gap(4.0)
                    .child(text("右侧面板 Second（拖拽中间分隔条）").font(theme.font_strong()).color(theme.color_text))
                    .child(Tag::new(format!("{:.0}%", (1.0 - s.split_ratio) * 100.0)).build(theme)),
            )
            .bind(|st: &mut GalleryState| &mut st.split_ratio)
            .build(s.split_ratio, theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![CodeBoxSpec::new("splitter-basic", "水平可拖拽分隔面板", "按住中央分隔手柄左右拖拽实时改变两侧面板宽度比例。", "Splitter::new(\"split\", pane_a, pane_b)\n    .bind(|st: &mut State| &mut st.split_ratio)\n    .build(s.split_ratio, &theme)", box_el)],
        vec![
            ApiRow::new("layout", "水平或垂直切分方向", "SplitterLayout (Horizontal | Vertical)", "Horizontal"),
            ApiRow::new("bind", "双向绑定比例状态字段 (0.1..=0.9)", "Fn(&mut S) -> &mut f32", "-"),
        ],
        vec![TokenRow::new("color_split", "分隔线基础色（悬停高亮为 colorPrimary）", "Color", "rgba(5,5,5,0.06)")],
    )
}
