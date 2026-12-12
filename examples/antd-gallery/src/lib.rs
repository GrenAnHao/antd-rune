//! 1:1 Official Ant Design v6.7.0 Documentation & 71-Component Overview Site (`antd-gallery`).

#![forbid(unsafe_code)]

pub mod catalog;
pub mod catalog_more;
pub mod code_box;
pub mod docs;
pub mod miniatures;
pub mod miniatures_display;
pub mod navbar;
pub mod official_covers;
pub mod overview_page;
pub mod spec_pages;
pub mod state;

use antd_rune::prelude::*;
use rune::{AppSpec, Cx, El, ScrollSpec, col};

use catalog::{ALL_COMPONENTS, CATEGORY_GROUPS, SPEC_PAGES};
use state::{GalleryState, SCENES, TopNavMode, init_state};

pub fn view(s: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let theme = s.theme().with_viewport(cx.window_size().0);
    let scr = theme.screens();
    let is_mobile = scr.is_mobile();
    configure_cx(cx, &theme);
    let mut layer = OverlayLayer::new();

    s.messages.render(&theme, &mut layer, |st: &mut GalleryState, id| {
        st.messages.dismiss(id);
    });
    s.notifications.render(&theme, &mut layer, |st: &mut GalleryState, id| {
        st.notifications.dismiss(id);
    });

    // 1. Top 64px Official Ant Design Navbar
    let top_navbar = navbar::render_navbar(s, &theme, &mut layer);

    let menu_indent = if scr.xl { 32.0 } else { 20.0 };
    // 2. Left Responsive Sidebar (`>= 768px` inline Sider; `< 768px` off-canvas Mobile Drawer per `.dumi/theme/slots/Sidebar`)
    let sider_menu = match s.top_mode {
        TopNavMode::Design => {
            let items: Vec<MenuItem> = SPEC_PAGES
                .iter()
                .map(|&(slug, zh, _)| MenuItem::new(slug, zh))
                .collect();
            Menu::new("gal-spec-menu", items)
                .menu_theme(MenuTheme::Light)
                .inline_indent(menu_indent)
                .selected(s.active_spec.clone())
                .on_select(|st: &mut GalleryState, k, tx| {
                    st.open_spec(k);
                    tx.scroll_into_view("gal-doc-top");
                })
                .build(&theme)
        }
        TopNavMode::Components => {
            let mut items = vec![
                MenuItem::new("overview", "组件总览"),
                MenuItem::new("changelog", "更新日志").tag("v6.7.0"),
            ];

            for cat in CATEGORY_GROUPS {
                let children: Vec<MenuItem> = ALL_COMPONENTS
                    .iter()
                    .filter(|c| c.category == cat.key)
                    .map(|comp| {
                        let mut item = MenuItem::new(comp.slug, comp.en).sub_label(comp.zh);
                        if let Some(ver) = comp.version_tag {
                            item = item.tag(ver);
                        }
                        item
                    })
                    .collect();
                items.push(MenuItem::group(cat.key, cat.zh, children));
            }

            Menu::new("gal-menu", items)
                .menu_theme(MenuTheme::Light)
                .inline_indent(menu_indent)
                .selected(s.active_doc.clone())
                .on_select(|st: &mut GalleryState, k, tx| {
                    st.open_doc(k);
                    tx.scroll_into_view("gal-doc-top");
                })
                .build(&theme)
        }
    };

    let sider_w = if scr.xl { 280.0 } else if scr.lg { 232.0 } else { 208.0 };
    let mut inline_sider = None;
    if is_mobile {
        if s.mobile_nav_open {
            let drawer_w = (scr.width * 0.82).clamp(260.0, 320.0);
            Drawer::new(
                "gal-mobile-nav-drawer",
                true,
                "Ant Design 导航",
                col()
                    .w_full()
                    .gap(4.0)
                    .child(navbar::render_drawer_controls(s, &theme))
                    .child(col().w_full().pt(6.0).pb(24.0).child(sider_menu)),
            )
            .placement(DrawerPlacement::Left)
            .size(drawer_w)
            .body_padding(0.0)
            .focus_return("nav-mobile-menu-btn")
            .on_close(|st: &mut GalleryState, _| st.mobile_nav_open = false)
            .build(&theme, &mut layer);
        }
    } else {
        let sider_scroll = col()
            .key("gal-sider-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .pt(20.0)
            .pb(48.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(sider_menu);
        inline_sider = Some(
            Sider::new("gal-sider")
                .width(sider_w)
                .sider_theme(SiderTheme::Light)
                .child(sider_scroll)
                .build(&theme),
        );
    }

    // 3. Main Documentation Content Area
    let page_body = match s.top_mode {
        TopNavMode::Design => spec_pages::render_spec_page(s, &theme),
        TopNavMode::Components => match s.active_doc.as_str() {
            "overview" => overview_page::render_overview(s, &theme),
            "changelog" => overview_page::render_changelog(&theme),
            slug => docs::render_component_doc(slug, s, &theme, &mut layer),
        },
    };

    let (body_pl, body_pr, body_pt, body_pb) = if scr.xl {
        (48.0, 20.0, 28.0, 40.0)
    } else if scr.md {
        (24.0, 24.0, 22.0, 36.0)
    } else {
        (16.0, 16.0, 16.0, 32.0)
    };
    let scroll_body = col()
        .key("gal-scroll")
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .min_h(0.0)
        .fill(theme.color_bg_container)
        .pl(body_pl)
        .pr(body_pr)
        .pt(body_pt)
        .pb(body_pb)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(page_body);

    let show_back_top = s.top_mode == TopNavMode::Components && s.active_doc != "overview";
    let mut content_wrap = Content::new().padding(0.0).child(scroll_body).build(&theme);
    if show_back_top {
        let bt_off = if is_mobile { 16.0 } else { 24.0 };
        content_wrap = content_wrap.child(
            FloatButton::back_top()
                .key("gal-back-top")
                .pinned(bt_off, bt_off)
                .on_press_tx(|_: &mut GalleryState, tx| tx.scroll_into_view("gal-doc-top"))
                .build(&theme),
        );
    }

    let body_layout = if let Some(sider) = inline_sider {
        Layout::new()
            .has_sider(true)
            .child(sider)
            .child(content_wrap)
            .build(&theme)
    } else {
        content_wrap
    };

    let shell = Layout::new()
        .key("gal-shell")
        .child(top_navbar)
        .child(body_layout)
        .build(&theme);

    AntApp::new(shell, layer).build(&theme)
}

pub fn build_app() -> rune::App<GalleryState> {
    rune::text::set_language(Some("zh-CN"));
    rune::App::new(AppSpec {
        scenes: SCENES,
        families: default_font_families(),
        poll: Some(|st, now, tx| st.messages.tick(now, tx) | st.notifications.tick(now, tx)),
        ..AppSpec::new(
            "Ant Design 6.7.0 — 官方设计规范与组件总览 (antd-rune)",
            (1280.0, 820.0),
            init_state,
            view,
        )
    })
    .font_smoothing(default_font_smoothing())
    .script_fallback(*b"Hani", "Microsoft YaHei, PingFang SC, Noto Sans CJK SC")
}
