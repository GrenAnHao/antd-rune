//! Dedicated doc pages for all 7 Navigation components (`anchor`, `breadcrumb`, `dropdown`, `menu`, `pagination`, `steps`, `tabs`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

pub fn render(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    match meta.slug {
        "anchor" => doc_anchor(meta, s, theme),
        "breadcrumb" => doc_breadcrumb(meta, s, theme),
        "dropdown" => doc_dropdown(meta, s, theme, layer),
        "menu" => doc_menu(meta, s, theme),
        "pagination" => doc_pagination(meta, s, theme),
        "steps" => doc_steps(meta, s, theme),
        _ => doc_tabs(meta, s, theme),
    }
}

fn doc_anchor(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let vert = Anchor::new(
        "anc-demo-vert",
        s.active_anchor.clone(),
        vec![
            AnchorLink::new("when-to-use", "何时使用", "sec-when-to-use"),
            AnchorLink::new("demos", "代码演示", "sec-demos").children(vec![
                AnchorLink::new("anchor-vert", "垂直目录锚点", "cb-anchor-vert"),
                AnchorLink::new("anchor-horiz", "水平顶部锚点", "cb-anchor-horiz"),
            ]),
            AnchorLink::new("api", "API 参考", "sec-api"),
            AnchorLink::new("tokens", "主题变量", "sec-tokens"),
        ],
    )
    .on_click(|st: &mut GalleryState, k, _| st.active_anchor = k.to_owned())
    .build(theme);

    let horiz = Anchor::new(
        "anc-demo-horiz",
        s.active_anchor.clone(),
        vec![
            AnchorLink::new("when-to-use", "Part 1 · 何时使用", "sec-when-to-use"),
            AnchorLink::new("demos", "Part 2 · 代码演示", "sec-demos"),
            AnchorLink::new("tokens", "Part 3 · 主题变量", "sec-tokens"),
        ],
    )
    .direction(AnchorDirection::Horizontal)
    .on_click(|st: &mut GalleryState, k, _| st.active_anchor = k.to_owned())
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new(
                "anchor-vert",
                "垂直目录锚点与嵌套缩进",
                "连续 2px 左侧导轨配合嵌套子级缩进，点击锚点自动滚动至页面目标区块并切换主色激活条。",
                "Anchor::new(\"toc\", active, vec![\n    AnchorLink::new(\"demos\", \"代码演示\", \"sec-demos\")\n        .children(vec![AnchorLink::new(\"sub\", \"子项\", \"cb-1\")]),\n]).build(&theme)",
                vert,
            ),
            CodeBoxSpec::new(
                "anchor-horiz",
                "水平顶部锚点",
                "通过 AnchorDirection::Horizontal 将锚点切换为横向底部 2px 高亮导航条。",
                "Anchor::new(\"toc-h\", active, links)\n    .direction(AnchorDirection::Horizontal)\n    .build(&theme)",
                horiz,
            ),
        ],
        vec![
            ApiRow::new("direction", "导航排列方向", "AnchorDirection (Vertical | Horizontal)", "Vertical"),
            ApiRow::new("AnchorLink::children", "嵌套二级目录链接", "Vec<AnchorLink>", "[]"),
            ApiRow::new("on_click", "点击目录项触发的回调", "Fn(&mut S, &str, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("color_primary", "当前激活锚点文字与 2px 指示条颜色", "Color", "#1677FF"),
            TokenRow::new("color_split", "垂直导轨与水平底边分割线颜色", "Color", "rgba(5,5,5,0.06)"),
            TokenRow::new("padding_xxs", "锚点项纵向内边距 (linkPaddingBlock)", "f32", "4.0"),
        ],
    )
}

fn doc_breadcrumb(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Breadcrumb::new()
        .key("bc-doc-basic")
        .item(
            BreadcrumbItem::new("Home")
                .on_press(|st: &mut GalleryState| st.messages.info("导航至 Home")),
        )
        .item(
            BreadcrumbItem::new("Application Center")
                .on_press(|st: &mut GalleryState| st.messages.info("导航至 Application Center")),
        )
        .item(
            BreadcrumbItem::new("Application List")
                .on_press(|st: &mut GalleryState| st.messages.info("导航至 Application List")),
        )
        .item(BreadcrumbItem::new("An Application"))
        .build(theme);

    let d2 = Breadcrumb::new()
        .key("bc-doc-icon")
        .separator(">")
        .item(
            BreadcrumbItem::new("首页")
                .icon(&icons::HOME)
                .on_press(|st: &mut GalleryState| st.messages.info("返回首页")),
        )
        .item(
            BreadcrumbItem::new("组件总览")
                .icon(&icons::APPSTORE)
                .on_press(|st: &mut GalleryState| st.open_doc("overview")),
        )
        .item(BreadcrumbItem::new("Breadcrumb 面包屑"))
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new(
                "bc-basic",
                "基本用法与悬停胶囊态",
                "可点击的上级节点悬停时呈现圆角背景胶囊并加深文字至一级色，末级自动标识当前页。",
                "Breadcrumb::new()\n    .item(BreadcrumbItem::new(\"Home\").on_press(|st| ...))\n    .item(BreadcrumbItem::new(\"An Application\"))\n    .build(&theme)",
                d1,
            ),
            CodeBoxSpec::new(
                "bc-icon-sep",
                "带图标与自定义分隔符",
                "支持为路径节点配置前置官方矢量图标及自定义分隔符（如 `>`），图标与文字基线精确居中对齐。",
                "Breadcrumb::new()\n    .separator(\">\")\n    .item(BreadcrumbItem::new(\"首页\").icon(&icons::HOME))\n    .build(&theme)",
                d2,
            ),
        ],
        vec![
            ApiRow::new("separator", "自定义层级分隔符字符串", "&str", "\"/\""),
            ApiRow::new("BreadcrumbItem::icon", "节点前置矢量图标", "&'static Icon", "None"),
            ApiRow::new("BreadcrumbItem::on_press", "可点击上级路径点击回调", "Fn(&mut S)", "-"),
        ],
        vec![
            TokenRow::new("color_text_tertiary", "上级路径与分隔符颜色 (itemColor)", "Color", "rgba(0,0,0,0.45)"),
            TokenRow::new("color_text", "末级与悬停链接文字颜色 (lastItemColor)", "Color", "rgba(0,0,0,0.88)"),
            TokenRow::new("color_bg_text_hover", "链接项悬停胶囊背景色", "Color", "rgba(0,0,0,0.06)"),
        ],
    )
}

fn doc_dropdown(
    meta: &ComponentMeta,
    s: &GalleryState,
    theme: &AntTheme,
    layer: &mut OverlayLayer,
) -> El {
    let items = vec![
        DropdownItem::new("1st", "1st menu item").icon(&icons::FILE_TEXT),
        DropdownItem::new("2nd", "2nd menu item").icon(&icons::SETTING),
        DropdownItem::new("3rd", "3rd item (disabled)").disabled(true),
        DropdownItem::new("danger", "Danger action").danger(true).divider_before(),
    ];

    let d1 = Dropdown::new(
        "dd-doc-basic",
        Button::new("Click Dropdown")
            .key("dd-doc-trig")
            .icon(&icons::DOWN)
            .icon_end(true)
            .on_press(|st: &mut GalleryState| st.dropdown_open = !st.dropdown_open)
            .build(theme),
        items.clone(),
    )
    .open(s.dropdown_open)
    .on_close(|st: &mut GalleryState, _| st.dropdown_open = false)
    .on_select(|st: &mut GalleryState, k, _| st.messages.info(format!("选中菜单项: {k}")))
    .build(theme, layer);

    let d2 = DropdownButton::new("dd-doc-split", "Submit Release", items)
        .button_type(ButtonType::Primary)
        .open(s.dropdown_btn_open)
        .on_press(|st: &mut GalleryState| st.messages.success("执行主按钮默认操作"))
        .on_toggle(|st: &mut GalleryState| st.dropdown_btn_open = !st.dropdown_btn_open)
        .on_close(|st: &mut GalleryState, _| st.dropdown_btn_open = false)
        .on_select(|st: &mut GalleryState, k, _| st.messages.info(format!("更多操作: {k}")))
        .build(theme, layer);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new(
                "dd-basic",
                "基本下拉菜单与危险项",
                "在 OverlayLayer::popups 挂载 8px 圆角浮层，支持 Escape 关闭、平滑过渡动效、分割线、禁用项与官方红底白字危险悬停态。",
                "Dropdown::new(\"dd\", trigger, items)\n    .open(s.dropdown_open)\n    .on_close(|st, _| st.dropdown_open = false)\n    .build(&theme, &mut layer)",
                d1,
            ),
            CodeBoxSpec::new(
                "dd-button",
                "带下拉框的分体按钮 (DropdownButton)",
                "左边是高频默认主操作按钮，右边是收纳次级动作的下拉触发器，点击菜单项后自动关闭浮层。",
                "DropdownButton::new(\"dd-btn\", \"Submit Release\", items)\n    .button_type(ButtonType::Primary)\n    .build(&theme, &mut layer)",
                d2,
            ),
        ],
        vec![
            ApiRow::new("open", "菜单是否展开", "bool", "false"),
            ApiRow::new("placement", "菜单弹出方位（12 种）", "Placement", "BottomLeft"),
            ApiRow::new("arrow", "是否展示指向触发器的 45° 菱形箭头", "bool", "false"),
            ApiRow::new("on_select / on_close", "选中菜单项或 Escape/点击空白关闭回调", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("color_bg_elevated", "浮层容器背景色", "Color", "#FFFFFF / #1F1F1F"),
            TokenRow::new("border_radius_lg", "下拉浮层圆角半径", "f32", "8.0"),
            TokenRow::new("box_shadow_secondary", "官方三层浮层投影", "Vec<Shadow>", "boxShadowSecondary"),
            TokenRow::new("color_fill_tertiary", "普通下拉项悬停背景色 (controlItemBgHover)", "Color", "rgba(0,0,0,0.04)"),
        ],
    )
}

fn doc_menu(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let horiz = Menu::new(
        "menu-doc-horiz",
        vec![
            MenuItem::new("overview", "Navigation One").icon(&icons::MAIL),
            MenuItem::new("app", "Navigation Two").icon(&icons::APPSTORE),
            MenuItem::new("dis", "Disabled").disabled(true),
        ],
    )
    .mode(MenuMode::Horizontal)
    .selected(s.horiz_menu_selected.clone())
    .on_select(|st: &mut GalleryState, k, _| st.horiz_menu_selected = k.to_owned())
    .build(theme);

    let inline = Menu::new(
        "menu-doc-inline",
        vec![
            MenuItem::new("mail", "Navigation One").icon(&icons::MAIL).badge("v6.7"),
            MenuItem::submenu(
                "sub-nav",
                "Navigation Two",
                vec![
                    MenuItem::new("opt-1", "Option 1"),
                    MenuItem::new("opt-2", "Option 2"),
                ],
            )
            .icon(&icons::APPSTORE),
            MenuItem::group(
                "grp-sys",
                "系统分组 Group",
                vec![
                    MenuItem::new("opt-3", "Option 3").icon(&icons::SETTING),
                    MenuItem::new("opt-danger", "Danger Action").icon(&icons::DELETE).danger(true),
                ],
            ),
        ],
    )
    .selected(s.inline_menu_selected.clone())
    .open_keys(&s.menu_open_keys)
    .on_select(|st: &mut GalleryState, k, _| st.inline_menu_selected = k.to_owned())
    .on_open_change(|st: &mut GalleryState, k, _| {
        if let Some(p) = st.menu_open_keys.iter().position(|x| x == k) {
            st.menu_open_keys.remove(p);
        } else {
            st.menu_open_keys.push(k.to_owned());
        }
    })
    .build(theme);

    let dark_menu = Menu::new(
        "menu-doc-dark",
        vec![
            MenuItem::new("mail", "Dashboard").icon(&icons::DASHBOARD),
            MenuItem::submenu(
                "sub-nav",
                "Navigation Two",
                vec![
                    MenuItem::new("opt-1", "Option 1"),
                    MenuItem::new("opt-2", "Option 2"),
                ],
            )
            .icon(&icons::APPSTORE),
            MenuItem::new("opt-3", "Settings").icon(&icons::SETTING),
        ],
    )
    .menu_theme(MenuTheme::Dark)
    .selected(s.inline_menu_selected.clone())
    .open_keys(&s.menu_open_keys)
    .on_select(|st: &mut GalleryState, k, _| st.inline_menu_selected = k.to_owned())
    .on_open_change(|st: &mut GalleryState, k, _| {
        if let Some(p) = st.menu_open_keys.iter().position(|x| x == k) {
            st.menu_open_keys.remove(p);
        } else {
            st.menu_open_keys.push(k.to_owned());
        }
    })
    .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new(
                "menu-horiz",
                "顶部水平导航菜单",
                "官方 46px 水平顶栏导航，悬停与激活态呈现主色文字及底部 2px 指示条。",
                "Menu::new(\"top\", items)\n    .mode(MenuMode::Horizontal)\n    .selected(s.active)\n    .build(&theme)",
                horiz,
            ),
            CodeBoxSpec::new(
                "menu-inline",
                "内嵌侧边菜单与分组分割线",
                "8px 圆角胶囊高亮、24px 子菜单层级缩进、选中子项时父级标题自动高亮，并保留分组缩进分割线。",
                "Menu::new(\"side\", items)\n    .selected(s.sel)\n    .open_keys(&s.open)\n    .build(&theme)",
                inline,
            ),
            CodeBoxSpec::new(
                "menu-dark",
                "暗色侧边主题 (MenuTheme::Dark)",
                "采用官方 #001529 主背景与 #000C17 子菜单背景，选中项填充主色高亮。",
                "Menu::new(\"dark\", items)\n    .menu_theme(MenuTheme::Dark)\n    .selected(s.sel)\n    .build(&theme)",
                dark_menu,
            ),
        ],
        vec![
            ApiRow::new("mode", "菜单类型", "MenuMode (Inline | Vertical | Horizontal)", "Inline"),
            ApiRow::new("menu_theme", "主题配色", "MenuTheme (Light | Dark)", "Light"),
            ApiRow::new("inline_indent", "顶层内嵌项与分组起始左缩进", "f32", "16.0"),
            ApiRow::new("inline_collapsed", "内嵌菜单是否收起为图标栏", "bool", "false"),
            ApiRow::new("MenuItem::group / submenu", "创建分组标题或可折叠子菜单", "(key, label, children)", "-"),
        ],
        vec![
            TokenRow::new("menu_item_height", "垂直/内嵌菜单项高度 (itemHeight)", "f32", "40.0 / 32.0(Compact)"),
            TokenRow::new("primary.bg", "亮色菜单激活项胶囊背景色 (itemSelectedBg)", "Color", "#E6F4FF"),
            TokenRow::new("menu_dark_bg", "暗色菜单主背景色 (darkItemBg)", "Color", "#001529"),
            TokenRow::new("menu_dark_item_bg", "暗色子菜单嵌套背景色 (darkSubMenuItemBg)", "Color", "#000C17"),
        ],
    )
}

fn doc_pagination(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Pagination::new("pg-doc-full", s.page, 500)
        .show_total(format!("共 500 条 · 当前第 {} 页", s.page))
        .quick_jumper_label("跳至", "页")
        .on_change(|st: &mut GalleryState, p, _| st.page = p)
        .build(theme);

    let d2 = col()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .center_y()
                .child(
                    Pagination::new("pg-doc-simple", s.page_simple, 50)
                        .simple(true)
                        .on_change(|st: &mut GalleryState, p, _| st.page_simple = p)
                        .build(theme),
                )
                .child(
                    Pagination::new("pg-doc-sm", s.page, 80)
                        .size(ComponentSize::Small)
                        .on_change(|st: &mut GalleryState, p, _| st.page = p)
                        .build(theme),
                ),
        )
        .child(
            Pagination::new("pg-doc-disabled", 2, 50)
                .disabled(true)
                .build(theme),
        );

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new(
                "pg-more",
                "标准分页、±5 跨跳与快速跳转",
                "32px 正方形页码按钮，总页数超过 7 页自动折叠省略号，支持点击 ••• ±5 页快进及聚焦快速跳转框键入页码。",
                "Pagination::new(\"pg\", s.page, 500)\n    .show_total(\"共 500 条\")\n    .quick_jumper_label(\"跳至\", \"页\")\n    .on_change(|st, p, _| st.page = p)\n    .build(&theme)",
                d1,
            ),
            CodeBoxSpec::new(
                "pg-simple",
                "简洁模式、24px 迷你尺寸与禁用态",
                "工具栏或紧凑表格可使用 simple(true) 键盘翻页框、ComponentSize::Small（24px）及 disabled(true)。",
                "Pagination::new(\"pg-s\", s.page, 50).simple(true).build(&theme)\nPagination::new(\"pg-sm\", s.page, 80).size(ComponentSize::Small).build(&theme)",
                d2,
            ),
        ],
        vec![
            ApiRow::new("page_size", "每页条数", "usize", "10"),
            ApiRow::new("size", "分页按钮尺寸 (32px / 24px / 40px)", "ComponentSize", "Middle"),
            ApiRow::new("simple", "简洁翻页模式 (1 / 5)", "bool", "false"),
            ApiRow::new("show_total", "左侧展示可选中数据总量说明", "impl Into<String>", "None"),
            ApiRow::new("show_quick_jumper", "显示快速跳转页码输入框", "bool", "false"),
        ],
        vec![
            TokenRow::new("control_height", "标准页码按钮尺寸 (itemSize)", "f32", "32.0"),
            TokenRow::new("control_height_sm", "小号页码按钮尺寸 (itemSizeSM)", "f32", "24.0"),
            TokenRow::new("color_primary", "激活页码描边与文字颜色", "Color", "#1677FF"),
            TokenRow::new("color_bg_container", "激活页码按钮背景色 (itemActiveBg)", "Color", "#FFFFFF / #141414"),
        ],
    )
}

fn doc_steps(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let items = vec![
        StepItem::new("已完成").description("Token 校验通过"),
        StepItem::new("进行中").sub_title("Left 00:08").description("GPU 管线构建"),
        StepItem::new("等待部署").description("生产灰度校验"),
    ];
    let d1 = col()
        .gap(16.0)
        .child(
            Steps::new("steps-doc-main", s.step, items.clone())
                .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
                .build(theme),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("上一步")
                        .key("steps-prev-btn")
                        .disabled(s.step == 0)
                        .on_press(|st: &mut GalleryState| st.step = st.step.saturating_sub(1))
                        .build(theme),
                )
                .child(
                    Button::new("下一步")
                        .key("steps-next-btn")
                        .primary()
                        .disabled(s.step >= 2)
                        .on_press(|st: &mut GalleryState| st.step = (st.step + 1).min(2))
                        .build(theme),
                ),
        );

    let err_items = vec![
        StepItem::new("Finished").description("This is a description."),
        StepItem::new("In Error")
            .status(StepStatus::Error)
            .description("Verification failed."),
        StepItem::new("Waiting").description("Pending retry."),
    ];
    let d2 = col()
        .gap(20.0)
        .child(Steps::new("steps-doc-err", 1, err_items).small(true).build(theme))
        .child(
            Steps::new("steps-doc-nav", s.step, items.clone())
                .steps_style(StepsStyle::Navigation)
                .on_change(|st: &mut GalleryState, idx, _| st.step = idx)
                .build(theme),
        );

    let d3 = Steps::new("steps-doc-dot", s.step, items)
        .steps_style(StepsStyle::Dot)
        .direction(StepsDirection::Vertical)
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new(
                "steps-basic",
                "可点击切换标准步骤条 (32px)",
                "32px 序号圆圈、完成对勾、主色进行中与零基准比例连接线（垂直居中于图标中线），点击节点或按钮推进步骤。",
                "Steps::new(\"steps\", s.step, items)\n    .on_change(|st, i, _| st.step = i)\n    .build(&theme)",
                d1,
            ),
            CodeBoxSpec::new(
                "steps-err-nav",
                "迷你尺寸 (24px) 错误态与导航步骤条",
                "支持 small(true) 24px 迷你序号圆、StepStatus::Error 红色错误关闭图标与 StepsStyle::Navigation 底部指示栏。",
                "Steps::new(\"steps-err\", 1, err_items).small(true).build(&theme)\nSteps::new(\"steps-nav\", s.step, items).steps_style(StepsStyle::Navigation).build(&theme)",
                d2,
            ),
            CodeBoxSpec::new(
                "steps-dot",
                "垂直点状步骤条 (Dot & Vertical)",
                "8px / 10px 激活圆点居中对齐 2px 垂直导轨，适合时间流与侧栏流程指引。",
                "Steps::new(\"steps-dot\", s.step, items)\n    .steps_style(StepsStyle::Dot)\n    .direction(StepsDirection::Vertical)\n    .build(&theme)",
                d3,
            ),
        ],
        vec![
            ApiRow::new("direction", "水平或垂直方向", "StepsDirection (Horizontal | Vertical)", "Horizontal"),
            ApiRow::new("steps_style", "步骤视觉形态", "StepsStyle (Default | Dot | Navigation)", "Default"),
            ApiRow::new("small", "启用 24px 迷你尺寸", "bool", "false"),
            ApiRow::new("StepItem::status", "覆盖单步状态", "Option<StepStatus>", "None"),
            ApiRow::new("on_change", "点击切换步骤回调", "Fn(&mut S, usize, &mut Tx)", "-"),
        ],
        vec![
            TokenRow::new("icon_size", "标准步骤圆形序号尺寸", "f32", "32.0"),
            TokenRow::new("icon_size_sm", "迷你步骤圆形序号尺寸", "f32", "24.0"),
            TokenRow::new("color_primary", "进行中填充与完成连线主色", "Color", "#1677FF"),
            TokenRow::new("color_error", "错误状态图标与文字颜色", "Color", "#FF4D4F"),
        ],
    )
}

fn doc_tabs(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme) -> El {
    let d1 = Tabs::new(
        "tabs-doc-line",
        s.active_tab.clone(),
        vec![
            TabPane::new(
                "tab-1",
                "Tab 1",
                text("Content of Tab Pane 1 · 线条式页签支持图标、禁用态与底部 2px 激活指示条。")
                    .font(theme.font_base())
                    .color(theme.color_text_secondary),
            )
            .icon(&icons::HOME),
            TabPane::new(
                "tab-2",
                "Tab 2",
                text("Content of Tab Pane 2 · GPU 原生切换零闪烁。")
                    .font(theme.font_base())
                    .color(theme.color_text_secondary),
            )
            .icon(&icons::APPSTORE),
            TabPane::new("tab-3", "Disabled", text("Disabled")).disabled(true),
        ],
    )
    .extra(
        Button::new("Extra Action")
            .key("tabs-doc-extra")
            .size(ComponentSize::Small)
            .on_press(|st: &mut GalleryState| st.messages.info("触发 Tabs 右侧附加操作"))
            .build(theme),
    )
    .on_change(|st: &mut GalleryState, k, _| st.active_tab = k.to_owned())
    .build(theme);

    let d_card = Tabs::new(
        "tabs-doc-card",
        s.active_tab.clone(),
        vec![
            TabPane::new(
                "tab-1",
                "Card Tab 1",
                text("Content of Card Tab Pane 1 · 激活卡片底边与容器背景无缝融合。")
                    .font(theme.font_base())
                    .color(theme.color_text_secondary),
            ),
            TabPane::new(
                "tab-2",
                "Card Tab 2",
                text("Content of Card Tab Pane 2 · 官方 40px 高度与 8px 顶部圆角。")
                    .font(theme.font_base())
                    .color(theme.color_text_secondary),
            ),
            TabPane::new("tab-3", "Disabled", text("Disabled")).disabled(true),
        ],
    )
    .tabs_type(TabsType::Card)
    .on_change(|st: &mut GalleryState, k, _| st.active_tab = k.to_owned())
    .build(theme);

    let active_edit_key = s
        .editable_tabs
        .iter()
        .find(|(k, _)| k == &s.card_tab)
        .map(|(k, _)| k.clone())
        .or_else(|| s.editable_tabs.first().map(|(k, _)| k.clone()))
        .unwrap_or_else(|| "et-1".into());

    let panes: Vec<TabPane> = s
        .editable_tabs
        .iter()
        .map(|(k, lbl)| {
            TabPane::new(
                k.clone(),
                lbl.clone(),
                text(format!("当前活动卡片页签: {lbl} ({k}) — 支持点击右侧 + 新增与 × 关闭页签。"))
                    .font(theme.font_base())
                    .color(theme.color_text_secondary),
            )
        })
        .collect();

    let d2 = Tabs::new("tabs-doc-edit", active_edit_key, panes)
        .tabs_type(TabsType::EditableCard)
        .on_change(|st: &mut GalleryState, k, _| st.card_tab = k.to_owned())
        .on_add(|st: &mut GalleryState, _| {
            let idx = st.next_tab_idx;
            st.next_tab_idx += 1;
            let k = format!("et-{idx}");
            st.editable_tabs.push((k.clone(), format!("New Tab {idx}")));
            st.card_tab = k;
        })
        .on_close(|st: &mut GalleryState, k, _| {
            if st.editable_tabs.len() > 1 {
                st.editable_tabs.retain(|(tk, _)| tk != k);
                if st.card_tab == k {
                    if let Some((first_k, _)) = st.editable_tabs.first() {
                        st.card_tab = first_k.clone();
                    }
                }
            }
        })
        .build(theme);

    render_doc_page(
        meta,
        s,
        theme,
        false,
        vec![
            CodeBoxSpec::new(
                "tabs-line",
                "线条式标签页与附加操作 (Line)",
                "官方 32px 标签间距与底部 2px #1677FF 墨水指示条，支持前置图标、禁用项与右侧 extra 附加插槽。",
                "Tabs::new(\"tabs\", s.active_tab.clone(), panes)\n    .extra(Button::new(\"Extra Action\").size(ComponentSize::Small).build(&theme))\n    .on_change(|st, k, _| st.active_tab = k.to_owned())\n    .build(&theme)",
                d1,
            ),
            CodeBoxSpec::new(
                "tabs-card",
                "卡片式标签页 (Card)",
                "40px 高度卡片页签、8px 顶部圆角、2px 卡片间距，激活页签自动取消底边实现与面板无缝融合。",
                "Tabs::new(\"card-tabs\", active, panes)\n    .tabs_type(TabsType::Card)\n    .build(&theme)",
                d_card,
            ),
            CodeBoxSpec::new(
                "tabs-editable",
                "新增和关闭卡片页签 (EditableCard)",
                "支持点击右侧 40×40 `+` 按钮动态创建标签页，以及点击页签内 `×` 图标关闭。",
                "Tabs::new(\"edit-tabs\", active, panes)\n    .tabs_type(TabsType::EditableCard)\n    .on_add(...)\n    .on_close(...)\n    .build(&theme)",
                d2,
            ),
        ],
        vec![
            ApiRow::new("tabs_type", "页签基本样式", "TabsType (Line | Card | EditableCard)", "Line"),
            ApiRow::new("position", "页签停靠方位", "TabPosition (Top | Bottom | Left | Right)", "Top"),
            ApiRow::new("size", "页签尺寸 (Small / Middle / Large)", "ComponentSize", "Middle"),
            ApiRow::new("extra", "页签条右侧附加内容", "El", "None"),
            ApiRow::new("on_add / on_close", "EditableCard 新增与关闭页签回调", "Fn(&mut S, ...)", "-"),
        ],
        vec![
            TokenRow::new("tabs_ink_bar_color", "线条页签激活底部 2px 墨水条颜色", "Color", "#1677FF"),
            TokenRow::new("control_height_lg", "卡片式页签标准高度 (cardHeight)", "f32", "40.0"),
            TokenRow::new("color_fill_alter", "未激活卡片页签背景色 (cardBg)", "Color", "#FAFAFA / #1D1D1D"),
            TokenRow::new("border_radius_lg", "卡片式页签顶部圆角半径", "f32", "8.0"),
        ],
    )
}
