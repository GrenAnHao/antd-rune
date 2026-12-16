//! Dedicated 1:1 Official Ant Design v6.7.3 `Layout 布局` documentation page.

use antd_rune::icons;
use antd_rune::layout::{Breakpoint, Content, Footer, Header, Layout, LayoutPart, Sider, SiderTheme};
use antd_rune::prelude::*;
use rune::{El, ScrollSpec, col, el, row, text};

use crate::catalog::ComponentMeta;
use crate::code_box::{ApiRow, CodeBoxSpec, TokenRow, render_doc_page};
use crate::docs::{mutate_doc, read_doc};
use crate::state::GalleryState;

#[derive(Clone, Default)]
struct LayoutDocState {
    sider_collapsed: bool,
    custom_collapsed: bool,
    overlay_collapsed: bool,
    resp_broken: bool,
}

pub fn render(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    doc_layout(meta, s, cx)
}

pub fn doc_layout(meta: &ComponentMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st: LayoutDocState = read_doc(cx, "state");
    let block_lbl = |s_txt: &str, fg: rune::Color| {
        text(s_txt.to_owned()).font(theme.font_base()).color(fg)
    };

    // 1. Basic (`demo/basic.tsx`)
    let d_basic = el().w_full().h(200.0).child(
        Layout::new()
            .key("lay-doc-basic")
            .child(Header::new().height(44.0).bg(theme.primary.border).child(block_lbl("Header", theme.color_text)).build(cx))
            .child(Content::new().bg(theme.primary.base).child(block_lbl("Content", hex(0xFFFFFF))).build(cx))
            .child(Footer::new().bg(theme.primary.border).child(block_lbl("Footer", theme.color_text)).build(cx))
            .build(cx),
    );

    // 2. Top (`demo/top.tsx`)
    let d_top = el().w_full().h(210.0).child(
        Layout::new()
            .key("lay-doc-top")
            .child(
                Header::new()
                    .height(48.0)
                    .bg(hex(0x001529))
                    .child(
                        row()
                            .gap(16.0)
                            .center_y()
                            .child(Tag::new("LOGO").preset(PresetColor::Blue).build(cx))
                            .child(block_lbl("nav 1", hex(0xFFFFFF)))
                            .child(block_lbl("nav 2", hex(0xFFFFFF).alpha(0.65)))
                            .child(block_lbl("nav 3", hex(0xFFFFFF).alpha(0.65))),
                    )
                    .build(cx),
            )
            .child(Content::new().child(block_lbl("Content area below top header", theme.color_text)).build(cx))
            .child(Footer::new().child(block_lbl("Ant Design Rune ©2026", theme.color_text_tertiary)).build(cx))
            .build(cx),
    );

    // 3. Top-Side (`demo/top-side.tsx`)
    let d_top_side = el().w_full().h(240.0).child(
        Layout::new()
            .key("lay-doc-top-side")
            .child(Header::new().height(44.0).bg(hex(0x001529)).child(block_lbl("Top Header", hex(0xFFFFFF))).build(cx))
            .child(
                Content::new()
                    .padding(16.0)
                    .child(
                        Layout::new()
                            .has_sider(true)
                            .child(
                                Sider::new("lay-ts-sider")
                                    .width(150.0)
                                    .sider_theme(SiderTheme::Light)
                                    .child(col().padding(12.0).gap(6.0).child(block_lbl("subnav 1", theme.color_text)).child(block_lbl("subnav 2", theme.color_text_secondary)))
                                    .build(cx),
                            )
                            .child(Content::new().bg(theme.color_bg_container).child(block_lbl("Nested Content", theme.color_text)).build(cx))
                            .build(cx),
                    )
                    .build(cx),
            )
            .build(cx),
    );

    // 4. Top-Side-2 (`demo/top-side-2.tsx`)
    let d_top_side_2 = el().w_full().h(240.0).child(
        Layout::new()
            .key("lay-doc-top-side-2")
            .child(Header::new().height(44.0).bg(hex(0x001529)).child(block_lbl("Header", hex(0xFFFFFF))).build(cx))
            .child(
                Layout::new()
                    .has_sider(true)
                    .child(
                        Sider::new("lay-ts2-sider")
                            .width(150.0)
                            .sider_theme(SiderTheme::Light)
                            .child(col().padding(12.0).gap(6.0).child(block_lbl("Menu A", theme.color_text)).child(block_lbl("Menu B", theme.color_text_secondary)))
                            .build(cx),
                    )
                    .child(
                        Layout::new()
                            .child(Content::new().bg(theme.color_bg_container).child(block_lbl("Main Content", theme.color_text)).build(cx))
                            .build(cx),
                    )
                    .build(cx),
            )
            .build(cx),
    );

    // 5. Sider collapsible (`demo/side.tsx`, `demo/fixed-sider.tsx`)
    let d_sider = el().w_full().h(260.0).child(
        Layout::new()
            .key("lay-doc-sider")
            .has_sider(true)
            .child(
                Sider::new("lay-sider-main")
                    .width(180.0)
                    .collapsed_width(64.0)
                    .collapsible(true)
                    .collapsed(st.sider_collapsed)
                    .on_collapse(|gs: &mut GalleryState| {
                        mutate_doc::<LayoutDocState>(gs, "layout", "state", |l| l.sider_collapsed = !l.sider_collapsed);
                    })
                    .child(
                        col()
                            .w_full()
                            .padding(8.0)
                            .gap(4.0)
                            .child(
                                row()
                                    .w_full()
                                    .h(36.0)
                                    .px(12.0)
                                    .gap(8.0)
                                    .center_y()
                                    .radius(theme.border_radius)
                                    .fill(theme.primary.base)
                                    .child(AntIcon::new(&icons::PIE_CHART).size(14.0).color(hex(0xFFFFFF)).build(cx))
                                    .children((!st.sider_collapsed).then(|| block_lbl("Option 1", hex(0xFFFFFF)))),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .h(36.0)
                                    .px(12.0)
                                    .gap(8.0)
                                    .center_y()
                                    .child(AntIcon::new(&icons::DESKTOP).size(14.0).color(hex(0xFFFFFF).alpha(0.65)).build(cx))
                                    .children((!st.sider_collapsed).then(|| block_lbl("Option 2", hex(0xFFFFFF).alpha(0.65)))),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .h(36.0)
                                    .px(12.0)
                                    .gap(8.0)
                                    .center_y()
                                    .child(AntIcon::new(&icons::FILE_TEXT).size(14.0).color(hex(0xFFFFFF).alpha(0.65)).build(cx))
                                    .children((!st.sider_collapsed).then(|| block_lbl("Files", hex(0xFFFFFF).alpha(0.65)))),
                            ),
                    )
                    .build(cx),
            )
            .child(
                Layout::new()
                    .child(Header::new().height(42.0).bg(theme.color_bg_container).build(cx))
                    .child(
                        Content::new()
                            .padding(14.0)
                            .child(
                                col()
                                    .w_full()
                                    .gap(10.0)
                                    .child(text("User  /  Bill").font(theme.font_sm()).color(theme.color_text_secondary))
                                    .child(
                                        el().w_full()
                                            .padding(16.0)
                                            .radius(theme.border_radius_lg)
                                            .fill(theme.color_bg_container)
                                            .child(block_lbl("Bill is a cat.", theme.color_text)),
                                    ),
                            )
                            .build(cx),
                    )
                    .child(Footer::new().child(text("Ant Design Rune ©2026").font(theme.font_sm()).color(theme.color_text_tertiary)).build(cx))
                    .build(cx),
            )
            .build(cx),
    );

    // 6. Custom trigger (`demo/custom-trigger.tsx`)
    let d_custom_trigger = el().w_full().h(200.0).child(
        Layout::new()
            .key("lay-doc-ct")
            .has_sider(true)
            .child(
                Sider::new("lay-ct-sider")
                    .width(150.0)
                    .collapsed_width(54.0)
                    .hide_trigger(true)
                    .collapsed(st.custom_collapsed)
                    .child(col().padding(12.0).child(block_lbl("Nav", hex(0xFFFFFF))))
                    .build(cx),
            )
            .child(
                Layout::new()
                    .child(
                        Header::new()
                            .height(44.0)
                            .child(
                                Button::icon_only(if st.custom_collapsed { &icons::MENU_UNFOLD } else { &icons::MENU_FOLD })
                                    .key("lay-ct-btn")
                                    .text_btn()
                                    .on_press(|gs: &mut GalleryState| {
                                        mutate_doc::<LayoutDocState>(gs, "layout", "state", |l| {
                                            l.custom_collapsed = !l.custom_collapsed;
                                        });
                                    })
                                    .build(cx),
                            )
                            .build(cx),
                    )
                    .child(Content::new().child(block_lbl("Click header icon trigger", theme.color_text)).build(cx))
                    .build(cx),
            )
            .build(cx),
    );

    // 7. Collapsible overlay (`demo/collapsible-overlay.tsx`)
    let d_overlay = el().w_full().h(200.0).clip_x().child(
        Layout::new()
            .key("lay-doc-overlay")
            .has_sider(true)
            .child(
                Sider::new("lay-ov-sider")
                    .width(160.0)
                    .collapsed_width(0.0)
                    .collapsible(true)
                    .overlay(true)
                    .collapsed(st.overlay_collapsed)
                    .on_collapse(|gs: &mut GalleryState| {
                        mutate_doc::<LayoutDocState>(gs, "layout", "state", |l| {
                            l.overlay_collapsed = !l.overlay_collapsed;
                        });
                    })
                    .child(col().padding(14.0).gap(6.0).child(block_lbl("Overlay Menu", hex(0xFFFFFF))).child(block_lbl("Floats over content", hex(0xFFFFFF).alpha(0.75))))
                    .build(cx),
            )
            .child(
                Layout::new()
                    .child(Header::new().height(42.0).child(block_lbl("Content stays full width under overlay", theme.color_text)).build(cx))
                    .child(Content::new().child(block_lbl("Toggle the zero-width floating tab on the left", theme.color_text_secondary)).build(cx))
                    .build(cx),
            )
            .build(cx),
    );

    // 8. Responsive & Fixed (`demo/responsive.tsx`, `demo/fixed.tsx`)
    let d_responsive = col()
        .gap(8.0)
        .child(Text::new(format!("Breakpoint collapsed: {}", st.resp_broken)).secondary().build(cx))
        .child(
            el().w_full().h(190.0).child(
                Layout::new()
                    .key("lay-doc-resp")
                    .has_sider(true)
                    .child(
                        Sider::new("lay-resp-sider")
                            .width(150.0)
                            .collapsed_width(0.0)
                            .collapsible(true)
                            .breakpoint(Breakpoint::Lg)
                            .on_breakpoint(|gs: &mut GalleryState, broken, _| {
                                mutate_doc::<LayoutDocState>(gs, "layout", "state", |l| l.resp_broken = broken);
                            })
                            .child(col().padding(12.0).child(block_lbl("Responsive", hex(0xFFFFFF))))
                            .build(cx),
                    )
                    .child(
                        Layout::new()
                            .child(Header::new().height(44.0).bg(theme.color_bg_container).build(cx))
                            .child(
                                Content::new()
                                    .padding(16.0)
                                    .child(
                                        el().w_full()
                                            .pl(32.0)
                                            .child(block_lbl("Auto collapses below Lg (992px)", theme.color_text)),
                                    )
                                    .build(cx),
                            )
                            .build(cx),
                    )
                    .build(cx),
            ),
        );

    let mut hdr_parts = PartModifiers::default();
    hdr_parts.push_part(LayoutPart::Header, |el, t| el.border_sides([0.0, 0.0, 1.0, 0.0], t.primary.border));
    let d_fixed = el().w_full().h(190.0).child(
        Layout::new()
            .key("lay-doc-fixed")
            .child(
                Header::new()
                    .height(44.0)
                    .sticky(true)
                    .parts(hdr_parts)
                    .child(block_lbl("Sticky Fixed Header (boxShadowTertiary)", theme.color_text))
                    .build(cx),
            )
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .padding(14.0)
                    .gap(8.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .children((1..=6).map(|i| block_lbl(&format!("Scrollable body line {i}"), theme.color_text_secondary))),
            )
            .build(cx),
    );

    let demos = vec![
        CodeBoxSpec::new("layout-basic", "基本结构 (basic)", "Header / Content / Footer 典型页面结构。", "Layout::new().child(Header::new().build(cx)).child(Content::new().build(cx)).build(cx)", d_basic),
        CodeBoxSpec::new("layout-top", "上中下布局 (top)", "导航置于顶部通栏的经典布局。", "Layout::new().child(Header::new().build(cx)).child(Content::new().build(cx)).build(cx)", d_top),
        CodeBoxSpec::new("layout-top-side", "顶部-侧边布局 (top-side)", "顶部导航加居中内嵌侧边栏的内容区域布局。", "Layout::new().child(Header).child(Content::new().child(Layout::new().has_sider(true)))", d_top_side),
        CodeBoxSpec::new("layout-top-side-2", "顶部-侧边全高布局 (top-side-2)", "顶部通栏下左右分割侧边菜单与主工作区。", "Layout::new().child(Header).child(Layout::new().has_sider(true))", d_top_side_2),
        CodeBoxSpec::new("layout-sider", "侧边栏可收起 (side & fixed-sider)", "点击底部触发条可平稳收起/展开侧边栏。", "Sider::new(\"k\").collapsible(true).build(cx)", d_sider),
        CodeBoxSpec::new("layout-custom-trigger", "自定义触发器 (custom-trigger)", "使用 hide_trigger(true) 并配合顶部图标按钮切换折叠态。", "Sider::new(\"k\").hide_trigger(true).collapsed(c).build(cx)", d_custom_trigger),
        CodeBoxSpec::new("layout-collapsible-overlay", "悬浮覆盖侧边栏 (collapsible-overlay)", "设置 overlay(true) 与 collapsed_width(0.0)，展开时不挤压右侧主内容区。", "Sider::new(\"k\").overlay(true).collapsed_width(0.0).collapsible(true).build(cx)", d_overlay),
        CodeBoxSpec::new("layout-responsive", "响应式侧边栏 (responsive)", "通过 breakpoint(Breakpoint::Lg) 在窄屏自动收起，支持 on_breakpoint 回调。", "Sider::new(\"k\").breakpoint(Breakpoint::Lg).on_breakpoint(...).build(cx)", d_responsive),
        CodeBoxSpec::new("layout-fixed", "固定头部 (fixed)", "Header::sticky(true) 搭配内部独立滚动正文容器。", "Header::new().sticky(true).build(cx)", d_fixed),
    ];

    let apis = vec![
        ApiRow::new("Layout::has_sider", "子元素是否包含 Sider（决定水平或垂直流）", "bool", "false"),
        ApiRow::new("Header::sticky", "固定头部阴影修饰", "bool", "false"),
        ApiRow::new("Sider::collapsible / overlay", "开启折叠交互与浮层覆盖模式", "bool", "false"),
        ApiRow::new("Sider::breakpoint / on_breakpoint", "响应式自动收起断点及回调", "Option<Breakpoint>", "None"),
        ApiRow::new("LayoutPart", "Root/Header/Sider/Content/Footer/Trigger 部件覆盖", "PartModifiers<LayoutPart>", "Default"),
    ];

    let tokens = vec![
        TokenRow::new("layout_sider_bg", "深色 Sider 默认背景色", "Color", "#001529"),
        TokenRow::new("layout_header_height", "顶部导航默认高度", "f32", "64.0"),
    ];

    render_doc_page(meta, s, cx, true, demos, apis, tokens)
}
