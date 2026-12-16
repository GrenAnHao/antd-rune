//! 1:1 Official Ant Design v6.7.3 Documentation & 71-Component Overview Site (`antd-gallery`).

#![forbid(unsafe_code)]

pub mod catalog;
pub mod catalog_more;
pub mod code_box;
pub mod desktop_docs;
pub mod dev_knobs;
pub mod docs;
pub mod fps;
pub mod miniatures;
pub mod miniatures_display;
pub mod navbar;
pub mod official_covers;
pub mod overview_page;
pub mod spec_pages;
pub mod state;

use std::rc::Rc;

use antd_rune::prelude::*;
use rune::{AppSpec, Cx, El, ScrollSpec, col};

use catalog::{ALL_COMPONENTS, CATEGORY_GROUPS, SPEC_PAGES};
use desktop_docs::DESKTOP_SUITES;
use state::{GalleryShellLocale, GalleryState, TopNavMode, SCENES, base_state, init_state};

pub const APP_BRAND: &str = "Ant Design Rune";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_VERSION_TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// Collects `(slug, id, title)` for every `CodeBoxSpec` demo across all 71 component pages.
pub fn collect_all_demos() -> Vec<(String, String, String)> {
    let s = base_state();
    let theme = s.theme().with_viewport(1280.0);
    let cx = UiCtx::new(
        theme,
        s.locale.clone(),
        s.store.clone(),
        Rc::clone(&s.host),
    );
    code_box::begin_demo_capture();
    for comp in &ALL_COMPONENTS {
        let doc_cx = cx.with_scope(&format!("doc/{}", comp.slug));
        let _ = docs::render_component_doc(comp.slug, &s, &doc_cx);
    }
    let bb_cx = cx.with_scope("doc/border-beam");
    let _ = docs::render_component_doc("border-beam", &s, &bb_cx);
    for suite in &DESKTOP_SUITES {
        let desk_cx = cx.with_scope(&format!("doc/{}", suite.slug));
        let _ = docs::render_component_doc(suite.slug, &s, &desk_cx);
    }
    code_box::take_demo_capture()
}

pub fn view(s: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let page_w = (cx.window_size().0 - s.knobs.side_room()).max(320.0);
    let theme = s.theme().with_viewport(page_w);
    let scr = theme.screens();
    let is_mobile = scr.is_mobile();
    configure_cx(cx, &theme);
    let ui_ctx = UiCtx::new(
        theme,
        s.locale.clone(),
        s.store.clone(),
        Rc::clone(&s.host),
    );
    let ui = &ui_ctx;
    let theme = ui.theme();
    let shell_loc = ui.locale_ext::<GalleryShellLocale>();

    s.feedback.render(
        ui,
        |st: &mut GalleryState, id| st.feedback.message.dismiss(id),
        |st: &mut GalleryState, id| st.feedback.notification.dismiss(id),
        |st: &mut GalleryState, _| st.feedback.close_modal(),
    );

    if s.isolate_demo.is_some() {
        let iso_slug = if s.top_mode == TopNavMode::Desktop {
            s.active_desktop.as_str()
        } else {
            s.active_doc.as_str()
        };
        let doc_cx = ui.with_scope(&format!("doc/{iso_slug}"));
        let stage = docs::render_component_doc(iso_slug, s, &doc_cx);
        let root = AntApp::new(stage).build(ui);
        #[cfg(feature = "dev-knobs")]
        let root = if s.knobs.side_room() > 0.0 {
            dev_knobs::wrap_side(root, &s.knobs, theme.dark, |st: &mut GalleryState| {
                &mut st.knobs.inner
            })
        } else {
            root
        };
        return root;
    }

    // 1. Top 64px Official Ant Design Navbar
    let top_navbar = navbar::render_navbar(s, ui);

    let menu_indent: f32 = if scr.xl { 32.0 } else { 20.0 };
    // 2. Left Responsive Sidebar (`>= 768px` inline Sider; `< 768px` off-canvas Mobile Drawer per `.dumi/theme/slots/Sidebar`)
    let active_key = match s.top_mode {
        TopNavMode::Design => s.active_spec.as_str(),
        TopNavMode::Components => s.active_doc.as_str(),
        TopNavMode::Desktop => s.active_desktop.as_str(),
    };
    let memo_key = (
        s.top_mode,
        active_key,
        ui.locale().lang_tag().to_owned(),
        menu_indent.to_bits(),
        theme.dark,
        theme.density,
        theme.motion,
        theme.primary.base.r.to_bits(),
        theme.primary.base.g.to_bits(),
        theme.primary.base.b.to_bits(),
        theme.border_radius.to_bits(),
        theme.font_size.to_bits(),
    );
    let sider_menu = ui.memo("gal-sider-menu", memo_key, |sub_cx| {
        let loc = sub_cx.locale_ext::<GalleryShellLocale>();
        let inner = match s.top_mode {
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
                        tx.scroll_to_y("gal-scroll", 0.0);
                    })
                    .build(sub_cx)
            }
            TopNavMode::Components => {
                let mut items = vec![
                    MenuItem::new("overview", loc.overview_title),
                    MenuItem::new("changelog", loc.changelog_title).tag(APP_VERSION_TAG),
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
                    .group_divider(true)
                    .selected(s.active_doc.clone())
                    .on_select(|st: &mut GalleryState, k, tx| {
                        st.open_doc(k);
                        tx.scroll_to_y("gal-scroll", 0.0);
                    })
                    .build(sub_cx)
            }
            TopNavMode::Desktop => {
                let mut items = vec![
                    MenuItem::new("desktop", loc.desktop_overview_title).tag("tier2-desktop"),
                ];
                let suite_items: Vec<MenuItem> = DESKTOP_SUITES
                    .iter()
                    .map(|m| MenuItem::new(m.slug, m.en).sub_label(m.zh))
                    .collect();
                items.push(MenuItem::group("desktop-suites", "Desktop Suite", suite_items));

                Menu::new("gal-desktop-menu", items)
                    .menu_theme(MenuTheme::Light)
                    .inline_indent(menu_indent)
                    .group_divider(true)
                    .selected(s.active_desktop.clone())
                    .on_select(|st: &mut GalleryState, k, tx| {
                        st.open_desktop(k);
                        tx.scroll_to_y("gal-scroll", 0.0);
                    })
                    .build(sub_cx)
            }
        };
        col().w_full().child(inner)
    });

    let sider_w = if scr.xl { 280.0 } else if scr.lg { 232.0 } else { 208.0 };
    let mut inline_sider = None;
    if is_mobile {
        if s.mobile_nav_open {
            let drawer_w = (scr.width * 0.82).clamp(260.0, 320.0);
            Drawer::new(
                "gal-mobile-nav-drawer",
                true,
                shell_loc.mobile_nav_title,
                col()
                    .w_full()
                    .gap(4.0)
                    .child(navbar::render_drawer_controls(s, ui))
                    .child(col().w_full().pt(6.0).pb(24.0).child(sider_menu)),
            )
            .placement(DrawerPlacement::Left)
            .size(drawer_w)
            .body_padding(0.0)
            .focus_return("nav-mobile-menu-btn")
            .on_close(|st: &mut GalleryState, _| st.mobile_nav_open = false)
            .build(ui);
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
                .build(ui),
        );
    }

    // 3. Main Documentation Content Area
    let page_body = match s.top_mode {
        TopNavMode::Design => spec_pages::render_spec_page(s, ui),
        TopNavMode::Components => match s.active_doc.as_str() {
            "overview" => overview_page::render_overview(s, ui),
            "changelog" => overview_page::render_changelog(ui),
            slug => {
                let doc_cx = ui.with_scope(&format!("doc/{slug}"));
                docs::render_component_doc(slug, s, &doc_cx)
            }
        },
        TopNavMode::Desktop => {
            let doc_cx = ui.with_scope(&format!("doc/{}", s.active_desktop));
            desktop_docs::render_desktop_doc(&s.active_desktop, s, &doc_cx)
        }
    };

    let (body_pl, body_pr, body_pt, body_pb) = if scr.xl {
        (48.0, 20.0, 28.0, 40.0)
    } else if scr.md {
        (24.0, 24.0, 22.0, 36.0)
    } else {
        (16.0, 16.0, 16.0, 32.0)
    };
    let anchor_slug = match s.top_mode {
        TopNavMode::Components if s.active_doc != "overview" && s.active_doc != "changelog" => {
            Some(s.active_doc.as_str())
        }
        TopNavMode::Desktop if s.active_desktop != "desktop" => Some(s.active_desktop.as_str()),
        _ => None,
    };
    let mut scroll_body = col()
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
    if let Some(slug) = anchor_slug {
        let doc_cx = ui.with_scope(&format!("doc/{slug}"));
        scroll_body = Anchor::bind_viewport(&doc_cx, format!("doc-anchor-{slug}"), scroll_body);
    }

    let show_back_top = matches!(s.top_mode, TopNavMode::Components | TopNavMode::Desktop)
        && !(s.top_mode == TopNavMode::Components && s.active_doc == "overview");
    let mut content_wrap = Content::new().padding(0.0).child(scroll_body).build(ui);
    if show_back_top {
        let bt_off = if is_mobile { 16.0 } else { 24.0 };
        content_wrap = content_wrap.child(
            FloatButton::back_top()
                .key("gal-back-top")
                .pinned(bt_off, bt_off)
                .on_press_tx(|_: &mut GalleryState, tx| {
                    tx.scroll_to_glide("gal-scroll", 0.0, 0.0, Anchor::smooth_glide());
                })
                .build(ui),
        );
    }

    let body_layout = if let Some(sider) = inline_sider {
        Layout::new()
            .has_sider(true)
            .transparent()
            .child(sider)
            .child(content_wrap)
            .build(ui)
    } else {
        content_wrap
    };

    let shell = Layout::new()
        .key("gal-shell")
        .transparent()
        .child(top_navbar)
        .child(body_layout)
        .build(ui);

    let root = AntApp::new(shell).transparent().build(ui);
    #[cfg(feature = "dev-knobs")]
    let root = dev_knobs::wrap_side(root, &s.knobs, theme.dark, |st: &mut GalleryState| {
        &mut st.knobs.inner
    });
    root
}

pub fn build_app() -> rune::App<GalleryState> {
    rune::text::set_language(Some("zh-CN"));
    rune::App::new(AppSpec {
        scenes: SCENES,
        families: default_font_families(),
        poll: Some(|st, now, tx| {
            st.feedback.tick(now, tx)
                | st.fps.tick(now, st.isolate_demo.is_some(), tx)
        }),
        on_key: Some(|st, ev, tx| st.knobs.on_key(ev, tx)),
        setup: Some(|st, waker| st.host_handle.set_waker(waker)),
        ..AppSpec::new(
            concat!("Ant Design Rune v", env!("CARGO_PKG_VERSION"), " — 设计规范与组件总览"),
            (1280.0, 820.0),
            init_state,
            view,
        )
    })
    .ambient_fps(165.0)
    .font_smoothing(default_font_smoothing())
    .script_fallback(*b"Hani", "Microsoft YaHei, PingFang SC, Noto Sans CJK SC")
}
