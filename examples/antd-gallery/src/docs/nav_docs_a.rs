//! Dedicated 1:1 Official Ant Design v6 docs for Navigation Part A (`anchor`, `breadcrumb`).

use antd_rune::icons;
use antd_rune::prelude::*;
use rune::{Color, El, ScrollSpec, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone)]
struct AnchorChangeLog {
    active: String,
    count: usize,
}

impl Default for AnchorChangeLog {
    fn default() -> Self {
        Self { active: "chg-1".into(), count: 0 }
    }
}

fn anchor_section(
    anchor_id: &str,
    target_key: &str,
    title: &str,
    subtitle: &str,
    height: f32,
    tint: Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    Anchor::bind_target(
        cx,
        anchor_id,
        target_key,
        col()
            .key(target_key.to_owned())
            .w_full()
            .h(height)
            .px(16.0)
            .py(16.0)
            .gap(6.0)
            .fill(tint)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
            .child(text(title).font(theme.font_strong()).color(theme.color_text))
            .child(text(subtitle).font(theme.font_sm()).color(theme.color_text_secondary).wrap()),
    )
}

pub fn doc_anchor(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let tint_a = if theme.dark { hex(0xFF4D4F).alpha(0.14) } else { hex(0xFF4D4F).alpha(0.06) };
    let tint_b = if theme.dark { hex(0x52C41A).alpha(0.14) } else { hex(0x52C41A).alpha(0.06) };
    let tint_c = if theme.dark { hex(0x1677FF).alpha(0.14) } else { hex(0x1677FF).alpha(0.06) };
    let tint_d = if theme.dark { hex(0xFAAD14).alpha(0.14) } else { hex(0xFAAD14).alpha(0.08) };

    // 1. Basic Vertical Anchor with embedded two-way scrollable container (demo/basic.tsx)
    let vert_scroll = Anchor::bind_viewport(
        cx,
        "anc-demo-vert",
        col()
            .key("anc-demo-vert-scroll")
            .grow(1.0)
            .min_w(0.0)
            .h(200.0)
            .radius(theme.border_radius)
            .border(1.0, theme.color_border_secondary)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(anchor_section("anc-demo-vert", "anc-v-p1", "Part 1", "在左侧滚动或点击右侧锚点，状态自动双向同步。", 184.0, tint_a, cx))
            .child(anchor_section("anc-demo-vert", "anc-v-p2", "Part 2", "滚动到 Part 2 时，右侧 2px 主色指示条自动跟随切换。", 184.0, tint_b, cx))
            .child(anchor_section("anc-demo-vert", "anc-v-p3", "Part 3", "点击 Part 3 定位到底部区间，并保持选中不回弹。", 184.0, tint_c, cx)),
    );
    let vert = row()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .items_start()
        .child(vert_scroll)
        .child(
            el().w(108.0).child(
                Anchor::new(
                    "anc-demo-vert",
                    "part-1",
                    vec![
                        AnchorLink::new("part-1", "Part 1", "anc-v-p1"),
                        AnchorLink::new("part-2", "Part 2", "anc-v-p2"),
                        AnchorLink::new("part-3", "Part 3", "anc-v-p3"),
                    ],
                )
                .affix(false)
                .show_ink_in_fixed(true)
                .build(cx),
            ),
        );

    // 2. Horizontal Anchor with embedded two-way scrollable container (demo/horizontal.tsx)
    let horiz_scroll = Anchor::bind_viewport(
        cx,
        "anc-demo-horiz",
        col()
            .key("anc-demo-horiz-scroll")
            .w_full()
            .h(168.0)
            .radius(theme.border_radius)
            .border(1.0, theme.color_border_secondary)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(anchor_section("anc-demo-horiz", "anc-h-p1", "Part 1", "横向顶部锚点导航：支持滚轮滚动自动高亮对应项。", 152.0, tint_b, cx))
            .child(anchor_section("anc-demo-horiz", "anc-h-p2", "Part 2", "点击任意横向标签即可精准滚动到对应内容区域顶部。", 152.0, tint_c, cx))
            .child(anchor_section("anc-demo-horiz", "anc-h-p3", "Part 3", "支持嵌套滚动隔离：滚动本容器不影响整页 TOC 状态。", 152.0, tint_d, cx)),
    );
    let horiz = col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            Anchor::new(
                "anc-demo-horiz",
                "part-1",
                vec![
                    AnchorLink::new("part-1", "Part 1", "anc-h-p1"),
                    AnchorLink::new("part-2", "Part 2", "anc-h-p2"),
                    AnchorLink::new("part-3", "Part 3", "anc-h-p3"),
                ],
            )
            .direction(AnchorDirection::Horizontal)
            .affix(false)
            .show_ink_in_fixed(true)
            .build(cx),
        )
        .child(horiz_scroll);

    // 3. onChange + nested children two-way demo (demo/onChange.tsx)
    let log: AnchorChangeLog = read_doc(cx, "onchange");
    let (chg_active, chg_count) = (log.active, log.count);
    let record_chg = |st: &mut GalleryState, k: &str, _: &mut rune::Tx| {
        mutate_doc::<AnchorChangeLog>(st, "anchor", "onchange", |l| {
            l.active = k.to_owned();
            l.count += 1;
        });
    };
    let mk_chg_sec = |tk: &str, title: &str, desc: &str, tint: Color| {
        Anchor::bind_target_tx(
            cx,
            "anc-demo-onchange",
            tk,
            col()
                .key(tk.to_owned())
                .w_full()
                .h(180.0)
                .px(14.0)
                .py(14.0)
                .gap(4.0)
                .fill(tint)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.color_border_secondary)
                .child(text(title).font(theme.font_strong()).color(theme.color_text))
                .child(text(desc).font(theme.font_sm()).color(theme.color_text_secondary).wrap()),
            record_chg,
        )
    };
    let chg_scroll = Anchor::bind_viewport(
        cx,
        "anc-demo-onchange",
        col()
            .key("anc-demo-onchange-scroll")
            .grow(1.0)
            .min_w(0.0)
            .h(196.0)
            .radius(theme.border_radius)
            .border(1.0, theme.color_border_secondary)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(mk_chg_sec("anc-c-1", "Basic", "点击或滚动均会触发 onChange 回调并递增上方计数。", tint_a))
            .child(mk_chg_sec("anc-c-2", "Nested Section", "一级父目录区块，下方包含嵌套二级子目录。", tint_b))
            .child(mk_chg_sec("anc-c-2-1", "Sub Item A", "二级嵌套锚点：滚入视口顶部后自动激活子级高亮。", tint_c))
            .child(mk_chg_sec("anc-c-3", "API Summary", "滚动到底部时自动高亮最后一个锚点。", tint_d)),
    );
    let onchange_demo = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            row().flex_wrap().gap(8.0).center_y()
                .child(Tag::new(format!("当前激活: #{chg_active}")).preset(PresetColor::Blue).build(cx))
                .child(Tag::new(format!("onChange 次数: {chg_count}")).build(cx)),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(14.0)
                .items_start()
                .child(chg_scroll)
                .child(
                    el().w(124.0).child(
                        Anchor::new(
                            "anc-demo-onchange",
                            "chg-1",
                            vec![
                                AnchorLink::new("chg-1", "Basic", "anc-c-1"),
                                AnchorLink::new("chg-2", "Nested", "anc-c-2").children(vec![
                                    AnchorLink::new("chg-2-1", "Sub Item A", "anc-c-2-1"),
                                ]),
                                AnchorLink::new("chg-3", "API", "anc-c-3"),
                            ],
                        )
                        .affix(false)
                        .show_ink_in_fixed(true)
                        .on_change(record_chg)
                        .build(cx),
                    ),
                ),
        );

    // 4. Static Anchor + Custom onClick synced with the full doc page TOC (demo/static.tsx & demo/onClick.tsx)
    let onclick_anc = Anchor::new(
        "anc-demo-click",
        s.active_anchor.clone(),
        vec![
            AnchorLink::new("when-to-use", "何时使用", "sec-when-to-use"),
            AnchorLink::new("demos", "代码演示", "sec-demos"),
            AnchorLink::new("api", "API 参考", "sec-api"),
            AnchorLink::new("tokens", "主题变量", "sec-tokens"),
        ],
    )
    .affix(false)
    .show_ink_in_fixed(true)
    .target_offset(16.0)
    .on_click(|st: &mut GalleryState, k, _| {
        st.active_anchor = k.to_owned();
        st.feedback.message.info(format!("Anchor onClick: #{k}"));
    })
    .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("anchor-vert", "基本垂直锚点", "对照官方 basic.tsx：点击右侧锚点滚动左侧内容，手动滚轮滚动左侧内容也会实时同步激活锚点。", "let vp = Anchor::bind_viewport(\"toc\", scroll_el);\nlet sec = Anchor::bind_target(\"toc\", \"part-1\", sec_el);\nAnchor::new(\"toc\", \"part-1\", links).build(&theme)", vert),
            CodeBoxSpec::new("anchor-horiz", "横向 Anchor", "对照官方 horizontal.tsx：通过 AnchorDirection::Horizontal 展示横向底部 2px 高亮条并与下方滚动区双向联动。", "Anchor::new(\"toc-h\", \"part-1\", links).direction(AnchorDirection::Horizontal).build(&theme)", horiz),
            CodeBoxSpec::new("anchor-onchange", "监听锚点改变", "支持嵌套子级缩进，点击跳转或滚轮滚动切换区间时均触发 onChange 回调并实时更新状态标签。", "Anchor::bind_target_tx(\"toc\", \"sec\", el, on_change);\nAnchor::new(\"toc\", \"chg-1\", links).on_change(on_change).build(&theme)", onchange_demo),
            CodeBoxSpec::new("anchor-onclick", "静态与 onClick", "设置 affix(false) 与 show_ink_in_fixed(true) 静态展示，并与整页文档滚动状态及全局消息联动。", "Anchor::new(\"click\", active, links).affix(false).show_ink_in_fixed(true).on_click(|st, k, _| ...).build(&theme)", onclick_anc),
        ],
        vec![
            ApiRow::new("direction", "导航排列方向", "AnchorDirection (Vertical | Horizontal)", "Vertical"),
            ApiRow::new("affix", "固定模式开关（true 时自动附着 sticky_top）", "bool", "true"),
            ApiRow::new("offset_top", "距离窗口顶部触发固定偏移量", "f32", "0.0"),
            ApiRow::new("target_offset", "锚点点击滚动落点与滚动监听激活偏移量", "Option<f32>", "offset_top"),
            ApiRow::new("bounds", "锚点区域边界容差（pt）", "f32", "5.0"),
            ApiRow::new("show_ink_in_fixed", "affix=false 时是否显示高亮指示条", "bool", "false"),
            ApiRow::new("AnchorLink::children", "嵌套二级目录链接（仅垂直模式）", "Vec<AnchorLink>", "[]"),
            ApiRow::new("on_click", "点击目录项触发的回调", "Fn(&mut S, &str, &mut Tx)", "None"),
            ApiRow::new("on_change", "激活锚点变化时触发（配合 bind_target_tx 响应滚动）", "Fn(&mut S, &str, &mut Tx)", "None"),
            ApiRow::new("Anchor::bind_viewport", "绑定垂直滚动容器以启用精确滚动监听与外层滚动隔离", "fn(anchor_key, El) -> El", "-"),
            ApiRow::new("Anchor::bind_target / bind_target_tx", "绑定内容区块以在滚动时自动同步锚点高亮或回调状态", "fn(anchor_key, target_key, El, ...) -> El", "-"),
        ],
        vec![
            TokenRow::new("color_primary", "当前激活锚点文字与 2px 指示条颜色", "Color", "#1677FF"),
            TokenRow::new("color_split", "垂直导轨与水平底边分割线颜色", "Color", "rgba(5,5,5,0.06)"),
            TokenRow::new("padding_xxs", "锚点项纵向内边距 (linkPaddingBlock)", "f32", "4.0"),
        ],
    )
}

pub fn doc_breadcrumb(
    meta: &ComponentMeta,
    s: &GalleryState,
    cx: &UiCtx,
) -> El {
    // 1. Basic (demo/basic.tsx)
    let d_basic = Breadcrumb::new()
        .key("bc-doc-basic")
        .item(BreadcrumbItem::new("Home").on_press(|st: &mut GalleryState| st.feedback.message.info("导航至 Home")))
        .item(BreadcrumbItem::new("Application Center").on_press(|st: &mut GalleryState| st.feedback.message.info("导航至 Application Center")))
        .item(BreadcrumbItem::new("Application List").on_press(|st: &mut GalleryState| st.feedback.message.info("导航至 Application List")))
        .item(BreadcrumbItem::new("An Application"))
        .build(cx);

    // 2. With Icon (demo/withIcon.tsx)
    let d_icon = Breadcrumb::new()
        .key("bc-doc-icon")
        .item(BreadcrumbItem::new("").icon(&icons::HOME).on_press(|st: &mut GalleryState| st.feedback.message.info("返回首页")))
        .item(BreadcrumbItem::new("Application List").icon(&icons::USER).on_press(|st: &mut GalleryState| st.feedback.message.info("打开 Application List")))
        .item(BreadcrumbItem::new("Application"))
        .build(cx);

    // 3. Custom global separator (demo/separator.tsx)
    let d_sep = Breadcrumb::new()
        .key("bc-doc-sep")
        .separator(">")
        .item(BreadcrumbItem::new("Home").on_press(|st: &mut GalleryState| st.feedback.message.info("Home")))
        .item(BreadcrumbItem::new("Application Center").on_press(|st: &mut GalleryState| st.feedback.message.info("Application Center")))
        .item(BreadcrumbItem::new("Application List").on_press(|st: &mut GalleryState| st.feedback.message.info("Application List")))
        .item(BreadcrumbItem::new("An Application"))
        .build(cx);

    // 4. With Dropdown overlay menu (demo/overlay.tsx)
    let d_overlay = Breadcrumb::new()
        .key("bc-doc-overlay")
        .item(BreadcrumbItem::new("Ant Design").on_press(|st: &mut GalleryState| st.open_doc("overview")))
        .item(
            BreadcrumbItem::new("Component")
                .menu(vec![
                    DropdownItem::new("general", "General 通用"),
                    DropdownItem::new("layout", "Layout 布局"),
                    DropdownItem::new("navigation", "Navigation 导航"),
                ])
                .on_menu_select(|st: &mut GalleryState, k, _| {
                    st.feedback.message.info(format!("面包屑下拉选择: {k}"));
                }),
        )
        .item(BreadcrumbItem::new("General"))
        .item(BreadcrumbItem::new("Button"))
        .build(cx);

    // 5. Independent per-item separator (demo/separator-component.tsx)
    let d_sep_ind = Breadcrumb::new()
        .key("bc-doc-sep-ind")
        .item(BreadcrumbItem::new("Location").separator(":"))
        .item(BreadcrumbItem::new("Application Center").separator("/").on_press(|st: &mut GalleryState| st.feedback.message.info("Application Center")))
        .item(BreadcrumbItem::new("Application List").separator("/").on_press(|st: &mut GalleryState| st.feedback.message.info("Application List")))
        .item(BreadcrumbItem::new("An Application"))
        .build(cx);

    render_doc_page(
        meta,
        s,
        cx,
        true,
        vec![
            CodeBoxSpec::new("bc-basic", "基本用法与悬停胶囊态", "可点击的上级节点悬停时呈现圆角背景胶囊并加深文字至一级色，末级自动标识当前页。", "Breadcrumb::new().item(BreadcrumbItem::new(\"Home\").on_press(...)).item(BreadcrumbItem::new(\"An Application\")).build(&theme)", d_basic),
            CodeBoxSpec::new("bc-icon", "带有图标的", "图标放在文字前面，图标与文字基线精确居中对齐。", "Breadcrumb::new().item(BreadcrumbItem::new(\"\").icon(&icons::HOME)).build(&theme)", d_icon),
            CodeBoxSpec::new("bc-sep", "自定义分隔符", "使用 .separator(\">\") 统一替换默认 `/` 分隔符。", "Breadcrumb::new().separator(\">\").item(...).build(&theme)", d_sep),
            CodeBoxSpec::new("bc-overlay", "带下拉菜单的面包屑", "路径节点支持 .menu(items) 挂载下拉菜单，点击 Component 弹出同级目录选择浮层。", "Breadcrumb::new().item(BreadcrumbItem::new(\"Component\").menu(items)).build_with_overlay(&theme, layer)", d_overlay),
            CodeBoxSpec::new("bc-sep-ind", "独立的分隔符", "每个 BreadcrumbItem 可通过 .separator(\":\") 自定义各自后随分隔符。", "Breadcrumb::new().item(BreadcrumbItem::new(\"Location\").separator(\":\")).build(&theme)", d_sep_ind),
        ],
        vec![
            ApiRow::new("separator", "全局默认层级分隔符字符串", "&str", "\"/\""),
            ApiRow::new("BreadcrumbItem::icon", "节点前置矢量图标", "&'static Icon", "None"),
            ApiRow::new("BreadcrumbItem::separator", "单个节点后随的独立分隔符", "Option<String>", "None"),
            ApiRow::new("BreadcrumbItem::menu / on_menu_select", "附带下拉菜单项与选中回调（配合 build_with_overlay）", "Vec<DropdownItem>", "[]"),
            ApiRow::new("BreadcrumbItem::on_press", "可点击上级路径点击回调", "Fn(&mut S)", "-"),
        ],
        vec![
            TokenRow::new("color_text_tertiary", "上级路径与分隔符颜色 (itemColor)", "Color", "rgba(0,0,0,0.45)"),
            TokenRow::new("color_text", "末级与悬停链接文字颜色 (lastItemColor)", "Color", "rgba(0,0,0,0.88)"),
            TokenRow::new("color_bg_text_hover", "链接项悬停胶囊背景色", "Color", "rgba(0,0,0,0.06)"),
        ],
    )
}
