//! Dedicated 1:1 Official Ant Design v6.7.3 documentation page and all 9 interactive demos
//! for `Menu` (`.ref/ant-design/components/menu/demo/*.tsx`).

use std::cell::RefCell;

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::state::GalleryState;

#[derive(Clone, Debug)]
struct MenuDocLocal {
    collapsed: bool,
    tooltip_collapsed: bool,
    tooltip_enabled: bool,
    theme_dark: bool,
    submenu_theme_dark: bool,
    switch_vertical: bool,
    switch_dark: bool,
}

impl Default for MenuDocLocal {
    fn default() -> Self {
        Self {
            collapsed: false,
            tooltip_collapsed: false,
            tooltip_enabled: true,
            theme_dark: true,
            submenu_theme_dark: false,
            switch_vertical: false,
            switch_dark: false,
        }
    }
}

thread_local! {
    static MENU_LOCAL: RefCell<MenuDocLocal> = RefCell::new(MenuDocLocal::default());
}

fn grouped_nav_items(include_divider_and_group: bool) -> Vec<MenuItem> {
    let mut items = vec![
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            vec![
                MenuItem::group(
                    "g1",
                    "Item 1",
                    vec![MenuItem::new("1", "Option 1"), MenuItem::new("2", "Option 2")],
                ),
                MenuItem::group(
                    "g2",
                    "Item 2",
                    vec![MenuItem::new("3", "Option 3"), MenuItem::new("4", "Option 4")],
                ),
            ],
        )
        .icon(&icons::MAIL),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            vec![
                MenuItem::new("5", "Option 5"),
                MenuItem::new("6", "Option 6"),
                MenuItem::submenu(
                    "sub3",
                    "Submenu",
                    vec![MenuItem::new("7", "Option 7"), MenuItem::new("8", "Option 8")],
                ),
            ],
        )
        .icon(&icons::APPSTORE),
    ];
    if include_divider_and_group {
        items.push(MenuItem::divider("div-1"));
    }
    items.push(
        MenuItem::submenu(
            "sub4",
            "Navigation Three",
            vec![
                MenuItem::new("9", "Option 9"),
                MenuItem::new("10", "Option 10"),
                MenuItem::new("11", "Option 11"),
                MenuItem::new("12", "Option 12"),
            ],
        )
        .icon(&icons::SETTING),
    );
    if include_divider_and_group {
        items.push(MenuItem::group(
            "grp",
            "Group",
            vec![MenuItem::new("13", "Option 13"), MenuItem::new("14", "Option 14")],
        ));
    }
    items
}

fn collapsed_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("1", "Option 1").icon(&icons::PIE_CHART),
        MenuItem::new("2", "Option 2").icon(&icons::DESKTOP),
        MenuItem::new("3", "Option 3").icon(&icons::CONTAINER),
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            vec![
                MenuItem::new("5", "Option 5"),
                MenuItem::new("6", "Option 6"),
                MenuItem::new("7", "Option 7"),
                MenuItem::new("8", "Option 8"),
            ],
        )
        .icon(&icons::MAIL),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            vec![
                MenuItem::new("9", "Option 9"),
                MenuItem::new("10", "Option 10"),
                MenuItem::submenu(
                    "sub3",
                    "Submenu",
                    vec![MenuItem::new("11", "Option 11"), MenuItem::new("12", "Option 12")],
                ),
            ],
        )
        .icon(&icons::APPSTORE),
    ]
}

fn accordion_items() -> Vec<MenuItem> {
    vec![
        MenuItem::submenu(
            "1",
            "Navigation One",
            vec![
                MenuItem::new("11", "Option 1"),
                MenuItem::new("12", "Option 2"),
                MenuItem::new("13", "Option 3"),
                MenuItem::new("14", "Option 4"),
            ],
        )
        .icon(&icons::MAIL),
        MenuItem::submenu(
            "2",
            "Navigation Two",
            vec![
                MenuItem::new("21", "Option 1"),
                MenuItem::new("22", "Option 2"),
                MenuItem::submenu(
                    "23",
                    "Submenu",
                    vec![
                        MenuItem::new("231", "Option 1"),
                        MenuItem::new("232", "Option 2"),
                        MenuItem::new("233", "Option 3"),
                    ],
                ),
                MenuItem::submenu(
                    "24",
                    "Submenu 2",
                    vec![
                        MenuItem::new("241", "Option 1"),
                        MenuItem::new("242", "Option 2"),
                        MenuItem::new("243", "Option 3"),
                    ],
                ),
            ],
        )
        .icon(&icons::APPSTORE),
        MenuItem::submenu(
            "3",
            "Navigation Three",
            vec![
                MenuItem::new("31", "Option 1"),
                MenuItem::new("32", "Option 2"),
                MenuItem::new("33", "Option 3"),
                MenuItem::new("34", "Option 4"),
            ],
        )
        .icon(&icons::SETTING),
    ]
}

fn theme_items() -> Vec<MenuItem> {
    vec![
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            vec![
                MenuItem::new("1", "Option 1"),
                MenuItem::new("2", "Option 2"),
                MenuItem::new("3", "Option 3"),
                MenuItem::new("4", "Option 4"),
            ],
        )
        .icon(&icons::MAIL),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            vec![
                MenuItem::new("5", "Option 5"),
                MenuItem::new("6", "Option 6"),
                MenuItem::submenu(
                    "sub3",
                    "Submenu",
                    vec![MenuItem::new("7", "Option 7"), MenuItem::new("8", "Option 8")],
                ),
            ],
        )
        .icon(&icons::APPSTORE),
        MenuItem::submenu(
            "sub4",
            "Navigation Three",
            vec![
                MenuItem::new("9", "Option 9"),
                MenuItem::new("10", "Option 10"),
                MenuItem::new("11", "Option 11"),
                MenuItem::new("12", "Option 12"),
            ],
        )
        .icon(&icons::SETTING),
    ]
}

pub fn doc_menu(meta: &ComponentMeta, s: &GalleryState, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
    let st = MENU_LOCAL.with(|c| c.borrow().clone());

    // 1. Horizontal Navigation (demo/horizontal.tsx)
    let d_horiz = Menu::new(
        "menu-doc-horiz",
        vec![
            MenuItem::new("mail", "Navigation One").icon(&icons::MAIL),
            MenuItem::new("app", "Navigation Two").icon(&icons::APPSTORE).disabled(true),
            MenuItem::submenu(
                "SubMenu",
                "Navigation Three - Submenu",
                vec![
                    MenuItem::group(
                        "g1",
                        "Item 1",
                        vec![MenuItem::new("setting:1", "Option 1"), MenuItem::new("setting:2", "Option 2")],
                    ),
                    MenuItem::group(
                        "g2",
                        "Item 2",
                        vec![MenuItem::new("setting:3", "Option 3"), MenuItem::new("setting:4", "Option 4")],
                    ),
                ],
            )
            .icon(&icons::SETTING),
            MenuItem::new("alipay", "Navigation Four - Link").href("https://ant.design"),
        ],
    )
    .mode(MenuMode::Horizontal)
    .selected("mail")
    .build_with_layer(theme, layer);

    // 2. Inline Menu (demo/inline.tsx)
    let d_inline = Menu::new("menu-doc-inline", grouped_nav_items(true))
        .width(256.0)
        .default_open_keys(&["sub1".into()])
        .selected("1")
        .build(theme);

    // 3. Inline Collapsed (demo/inline-collapsed.tsx)
    let d_collapsed = col()
        .w(256.0)
        .items_start()
        .child(
            el().mb(16.0).child(
                Button::new("")
                    .key("menu-col-toggle")
                    .primary()
                    .icon(if st.collapsed { &icons::MENU_UNFOLD } else { &icons::MENU_FOLD })
                    .on_press(|_: &mut GalleryState| {
                        MENU_LOCAL.with(|c| {
                            let mut l = c.borrow_mut();
                            l.collapsed = !l.collapsed;
                        });
                    })
                    .build(theme)
                    .w(46.0),
            ),
        )
        .child(
            Menu::new("menu-doc-collapsed", collapsed_items())
                .width(256.0)
                .mode(MenuMode::Inline)
                .menu_theme(MenuTheme::Dark)
                .inline_collapsed(st.collapsed)
                .default_open_keys(&["sub1".into()])
                .selected("1")
                .build_with_layer(theme, layer),
        );

    // 4. Tooltip on Collapsed Menu (demo/tooltip.tsx)
    let d_tooltip = col()
        .w(256.0)
        .items_start()
        .child(
            row()
                .gap(8.0)
                .mb(16.0)
                .center_y()
                .child(
                    Button::icon_only(if st.tooltip_collapsed { &icons::MENU_UNFOLD } else { &icons::MENU_FOLD })
                        .key("menu-tip-col-toggle")
                        .primary()
                        .on_press(|_: &mut GalleryState| {
                            MENU_LOCAL.with(|c| {
                                let mut l = c.borrow_mut();
                                l.tooltip_collapsed = !l.tooltip_collapsed;
                            });
                        })
                        .build(theme),
                )
                .child(
                    Switch::new("menu-tip-sw", st.tooltip_enabled)
                        .checked_children("Tooltip On")
                        .unchecked_children("Tooltip Off")
                        .on_change(|_: &mut GalleryState| {
                            MENU_LOCAL.with(|c| {
                                let mut l = c.borrow_mut();
                                l.tooltip_enabled = !l.tooltip_enabled;
                            });
                        })
                        .build(theme),
                ),
        )
        .child(
            Menu::new("menu-doc-tooltip", collapsed_items())
                .width(256.0)
                .mode(MenuMode::Inline)
                .menu_theme(MenuTheme::Dark)
                .inline_collapsed(st.tooltip_collapsed)
                .tooltip(if st.tooltip_enabled { MenuTooltip::Placement(Placement::Left) } else { MenuTooltip::Disabled })
                .default_open_keys(&["sub1".into()])
                .selected("1")
                .build_with_layer(theme, layer),
        );

    // 5. Multi-Level Accordion (demo/sider-current.tsx)
    let d_accordion = Menu::new("menu-doc-acc", accordion_items())
        .width(256.0)
        .accordion(true)
        .default_open_keys(&["2".into(), "23".into()])
        .selected("231")
        .build(theme);

    // 6. Vertical Menu with Cascading Hover Popups (demo/vertical.tsx)
    let d_vertical = Menu::new("menu-doc-vertical", grouped_nav_items(false))
        .width(256.0)
        .mode(MenuMode::Vertical)
        .build_with_layer(theme, layer);

    // 7. Theme Switch (demo/theme.tsx)
    let d_theme = col()
        .gap(20.0)
        .items_start()
        .child(
            Switch::new("menu-thm-sw", st.theme_dark)
                .checked_children("Dark")
                .unchecked_children("Light")
                .on_change(|_: &mut GalleryState| {
                    MENU_LOCAL.with(|c| {
                        let mut l = c.borrow_mut();
                        l.theme_dark = !l.theme_dark;
                    });
                })
                .build(theme),
        )
        .child(
            Menu::new("menu-doc-theme", theme_items())
                .width(256.0)
                .menu_theme(if st.theme_dark { MenuTheme::Dark } else { MenuTheme::Light })
                .default_open_keys(&["sub1".into()])
                .selected("1")
                .build(theme),
        );

    // 8. SubMenu Theme Override (demo/submenu-theme.tsx)
    let sub_t = if st.submenu_theme_dark { MenuTheme::Dark } else { MenuTheme::Light };
    let d_sub_theme = col()
        .gap(20.0)
        .items_start()
        .child(
            Switch::new("menu-subthm-sw", st.submenu_theme_dark)
                .checked_children("Dark")
                .unchecked_children("Light")
                .on_change(|_: &mut GalleryState| {
                    MENU_LOCAL.with(|c| {
                        let mut l = c.borrow_mut();
                        l.submenu_theme_dark = !l.submenu_theme_dark;
                    });
                })
                .build(theme),
        )
        .child(
            Menu::new(
                "menu-doc-sub-theme",
                vec![
                    MenuItem::submenu(
                        "sub1",
                        "Navigation One",
                        vec![
                            MenuItem::new("1", "Option 1"),
                            MenuItem::new("2", "Option 2"),
                            MenuItem::new("3", "Option 3"),
                        ],
                    )
                    .icon(&icons::MAIL)
                    .theme(sub_t),
                    MenuItem::new("5", "Option 5"),
                    MenuItem::new("6", "Option 6"),
                ],
            )
            .width(256.0)
            .mode(MenuMode::Vertical)
            .menu_theme(MenuTheme::Dark)
            .open_keys(&["sub1".into()])
            .selected("1")
            .popup_in_parent(true)
            .on_open_change(|_: &mut GalleryState, _, _| {})
            .build_with_layer(theme, layer),
        );

    // 9. Dynamic Mode & Theme Switch (demo/switch-mode.tsx)
    let d_switch = col()
        .gap(16.0)
        .items_start()
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Switch::new("menu-sw-mode", st.switch_vertical)
                        .label("Change Mode")
                        .on_change(|_: &mut GalleryState| {
                            MENU_LOCAL.with(|c| {
                                let mut l = c.borrow_mut();
                                l.switch_vertical = !l.switch_vertical;
                            });
                        })
                        .build(theme),
                )
                .child(text("Change Mode").font(theme.font_base()).color(theme.color_text))
                .child(Divider::vertical().build(theme))
                .child(
                    Switch::new("menu-sw-theme", st.switch_dark)
                        .label("Change Style")
                        .on_change(|_: &mut GalleryState| {
                            MENU_LOCAL.with(|c| {
                                let mut l = c.borrow_mut();
                                l.switch_dark = !l.switch_dark;
                            });
                        })
                        .build(theme),
                )
                .child(text("Change Style").font(theme.font_base()).color(theme.color_text)),
        )
        .child(
            Menu::new(
                "menu-doc-switch",
                vec![
                    MenuItem::new("1", "Navigation One").icon(&icons::MAIL),
                    MenuItem::new("2", "Navigation Two").icon(&icons::CALENDAR),
                    MenuItem::submenu(
                        "sub1",
                        "Navigation Two",
                        vec![
                            MenuItem::new("3", "Option 3"),
                            MenuItem::new("4", "Option 4"),
                            MenuItem::submenu(
                                "sub1-2",
                                "Submenu",
                                vec![MenuItem::new("5", "Option 5"), MenuItem::new("6", "Option 6")],
                            ),
                        ],
                    )
                    .icon(&icons::APPSTORE),
                    MenuItem::submenu(
                        "sub2",
                        "Navigation Three",
                        vec![
                            MenuItem::new("7", "Option 7"),
                            MenuItem::new("8", "Option 8"),
                            MenuItem::new("9", "Option 9"),
                            MenuItem::new("10", "Option 10"),
                        ],
                    )
                    .icon(&icons::SETTING),
                    MenuItem::new("link", "Ant Design").icon(&icons::LINK_ICON).href("https://ant.design"),
                ],
            )
            .width(256.0)
            .mode(if st.switch_vertical { MenuMode::Vertical } else { MenuMode::Inline })
            .menu_theme(if st.switch_dark { MenuTheme::Dark } else { MenuTheme::Light })
            .default_open_keys(&["sub1".into()])
            .selected("1")
            .build_with_layer(theme, layer),
        );

    render_doc_page(
        meta,
        s,
        theme,
        true,
        vec![
            CodeBoxSpec::new("menu-horiz", "顶部导航", "水平顶部导航菜单，支持内缩 2px 指示条、悬浮子菜单浮层与响应式溢出省略 (...)。", "Menu::new(\"top\", items).mode(MenuMode::Horizontal).build_with_layer(&theme, &mut layer)", d_horiz),
            CodeBoxSpec::new("menu-inline", "内嵌菜单", "垂直菜单，子菜单内嵌在菜单区域中（全宽 #FAFAFA 背景带、24px 缩进与分组）。", "Menu::new(\"inline\", items).width(256.0).default_open_keys(&[\"sub1\".into()]).selected(\"1\").build(&theme)", d_inline),
            CodeBoxSpec::new("menu-collapsed", "缩起内嵌菜单", "内嵌菜单可以被缩起/展开至 80px 图标栏，悬停子菜单弹出右侧浮层。", "Menu::new(\"col\", items).menu_theme(MenuTheme::Dark).inline_collapsed(col).build_with_layer(&theme, &mut layer)", d_collapsed),
            CodeBoxSpec::new("menu-tooltip", "菜单项提示", "inline 折叠时为叶子菜单项提供深色悬浮 Tooltip（可配置禁用或展示方向）。", "Menu::new(\"tip\", items).inline_collapsed(col).tooltip(MenuTooltip::Placement(Placement::Left)).build_with_layer(&theme, &mut layer)", d_tooltip),
            CodeBoxSpec::new("menu-accordion", "只展开当前父级菜单", "同级手风琴展开逻辑：点击子菜单自动收起同级其他已展开的父菜单，保持层级状态。", "Menu::new(\"acc\", items).accordion(true).default_open_keys(&[\"2\".into(), \"23\".into()]).build(&theme)", d_accordion),
            CodeBoxSpec::new("menu-vertical", "垂直菜单", "子菜单以浮层形式弹出在右侧（支持多级级联子菜单与无间隙悬停桥接）。", "Menu::new(\"vert\", items).width(256.0).mode(MenuMode::Vertical).build_with_layer(&theme, &mut layer)", d_vertical),
            CodeBoxSpec::new("menu-theme", "主题", "内建两套主题 Light 和 Dark，默认 Light；暗色悬停仅提亮文案且无底框。", "Menu::new(\"thm\", items).menu_theme(MenuTheme::Dark).build(&theme)", d_theme),
            CodeBoxSpec::new("menu-submenu-theme", "子菜单主题", "你可以通过 MenuItem::theme 单独控制弹出子菜单的主题颜色，与父级 Menu 独立。", "MenuItem::submenu(\"sub1\", \"Navigation One\", children).theme(MenuTheme::Light)", d_sub_theme),
            CodeBoxSpec::new("menu-switch", "切换菜单类型", "展示动态切换 Inline / Vertical 模式与 Light / Dark 主题的综合示例。", "Menu::new(\"sw\", items).mode(mode).menu_theme(theme_mode).build_with_layer(&theme, &mut layer)", d_switch),
        ],
        vec![
            ApiRow::new("mode", "菜单类型", "MenuMode (Inline | Vertical | Horizontal)", "Inline"),
            ApiRow::new("menu_theme", "主题颜色", "MenuTheme (Light | Dark)", "Light"),
            ApiRow::new("width / inline_collapsed", "固定宽度 / 折叠至 80px 图标栏", "Option<f32> / bool", "None / false"),
            ApiRow::new("inline_indent", "inline 模式的菜单缩进宽度", "f32", "24.0"),
            ApiRow::new("default_open_keys / open_keys", "初始或受控展开的 SubMenu key 列表", "Vec<String>", "[]"),
            ApiRow::new("selected / selected_keys / multiple", "单选或多选当前选中的菜单项", "String / Vec<String> / bool", "- / false"),
            ApiRow::new("trigger_sub_menu_action", "SubMenu 展开/关闭的触发行为", "MenuTriggerAction (Hover | Click)", "Hover"),
            ApiRow::new("tooltip", "inline 折叠时叶子项的悬浮提示配置", "MenuTooltip (Auto | Disabled | Placement)", "Auto"),
            ApiRow::new("build_with_layer", "启用浮动子菜单、级联弹出层、溢出与折叠提示", "Fn(&AntTheme, &mut OverlayLayer) -> El", "-"),
            ApiRow::new("MenuItem::theme / href / title / dashed", "子菜单独立主题、链接、折叠提示与虚线分割线", "Builder", "-"),
        ],
        vec![
            TokenRow::new("itemHeight", "垂直/内嵌菜单项高度 (menu_item_height)", "f32", "40.0 / 32.0(Compact)"),
            TokenRow::new("horizontalLineHeight", "水平菜单栏高度", "f32", "46.0"),
            TokenRow::new("collapsedWidth", "折叠态宽度 (controlHeightLG * 2)", "f32", "80.0"),
            TokenRow::new("dropdownWidth", "弹出子菜单最小宽度", "f32", "160.0"),
            TokenRow::new("itemSelectedBg", "亮色激活项胶囊背景色", "Color", "#E6F4FF"),
            TokenRow::new("darkItemBg / darkSubMenuItemBg", "暗色菜单背景 / 暗色子菜单嵌套背景", "Color", "#001529 / #000C17"),
        ],
    )
}
