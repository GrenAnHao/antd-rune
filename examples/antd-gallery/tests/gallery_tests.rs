#![forbid(unsafe_code)]

use antd_gallery::{
    build_app,
    catalog::{ALL_COMPONENTS, CATEGORY_GROUPS, SPEC_PAGES},
    state::{SCENES, TopNavMode},
};
use rune::{Env, Key, KeyEvent};

#[test]
fn catalog_has_exact_71_components_across_7_official_categories() {
    assert_eq!(ALL_COMPONENTS.len(), 71);
    let expected = [
        ("general", 4usize),
        ("layout", 7),
        ("navigation", 7),
        ("data-entry", 18),
        ("data-display", 21),
        ("feedback", 11),
        ("other", 3),
    ];
    for ((cat_key, count), meta) in expected.into_iter().zip(CATEGORY_GROUPS) {
        assert_eq!(meta.key, cat_key);
        assert_eq!(meta.count, count);
        let actual = ALL_COMPONENTS.iter().filter(|c| c.category == cat_key).count();
        assert_eq!(actual, count, "category `{cat_key}` count mismatch");
    }
}

#[test]
fn all_gallery_scenes_render_without_duplicate_keys() {
    for &(scene_name, setup_fn) in SCENES {
        let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
        setup_fn(&mut rt.state);
        rt.frame(0.0);
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys in scene `{scene_name}`: {:?}",
            rt.duplicate_keys()
        );
        assert!(
            !rt.elements().is_empty(),
            "expected rendered elements in scene `{scene_name}`"
        );
    }
}

#[test]
fn all_71_component_doc_pages_and_5_spec_pages_render_without_duplicate_keys() {
    // Tall headless viewport so every one of the 71 sidebar menu items is directly clickable without clipping.
    let mut rt = build_app().headless_runtime((1280.0, 4200.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());

    // Changelog page
    rt.click("gal-menu/item-changelog");
    rt.frame(0.016);
    assert_eq!(rt.state.active_doc, "changelog");
    assert!(rt.duplicate_keys().is_empty());

    // Iterate through clicking/selecting ALL 71 component doc slugs headlessly!
    for comp in &ALL_COMPONENTS {
        let menu_item_key = format!("gal-menu/item-{}", comp.slug);
        rt.click(&menu_item_key);
        rt.frame(0.016);
        assert_eq!(
            rt.state.active_doc, comp.slug,
            "sidebar item `{menu_item_key}` did not activate `{}`",
            comp.slug
        );
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys on component doc `{}`: {:?}",
            comp.slug,
            rt.duplicate_keys()
        );

        // Expand all Rust snippets on this page and verify zero duplicate keys.
        let expand_key = format!("doc-expand-all-{}", comp.slug);
        rt.click(&expand_key);
        rt.frame(0.016);
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys with expanded snippets on `{}`: {:?}",
            comp.slug,
            rt.duplicate_keys()
        );
        rt.click(&expand_key);
        rt.frame(0.016);
    }

    // Switch to `设计` mode and iterate through all 5 Design Specification pages.
    rt.click("nav-link-design");
    rt.frame(0.016);
    assert_eq!(rt.state.top_mode, TopNavMode::Design);
    for &(spec_slug, _, _) in &SPEC_PAGES {
        rt.click(&format!("gal-spec-menu/item-{spec_slug}"));
        rt.frame(0.016);
        assert_eq!(rt.state.active_spec, spec_slug);
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys on spec page `{spec_slug}`: {:?}",
            rt.duplicate_keys()
        );
    }
}

#[test]
fn overview_card_navigation_button_demos_search_and_theme_toggles_work() {
    let mut rt = build_app().headless_runtime((1280.0, 1800.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert_eq!(rt.state.active_doc, "overview");

    // Toggle Dark and Compact mode switches in navbar.
    rt.click("gal-dark-sw");
    rt.frame(0.016);
    assert!(rt.state.dark);
    assert!(rt.duplicate_keys().is_empty());

    rt.click("gal-compact-sw");
    rt.frame(0.016);
    assert!(rt.state.compact);
    assert!(rt.duplicate_keys().is_empty());

    // Filter overview via underlined "搜索组件" input, then click Button preview card.
    rt.click("ov-search-input");
    rt.frame(0.016);
    for ch in "Button".chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        rt.frame(0.016);
    }
    assert!(rt.state.overview_search.text.contains("Button"));
    assert!(rt.duplicate_keys().is_empty());

    rt.click("ov-card-button");
    rt.frame(0.016);
    assert_eq!(rt.state.active_doc, "button");
    assert!(rt.duplicate_keys().is_empty());

    // Interact with Button doc page CodeBox demos (icon position, size, copy, code toggle).
    rt.click("btn-pos-rg/start");
    rt.frame(0.016);
    assert_eq!(rt.state.btn_icon_pos, "start");

    rt.click("btn-size-rg/Small");
    rt.frame(0.016);
    assert_eq!(rt.state.btn_size_demo, antd_rune::ComponentSize::Small);

    rt.click("cb-copy-button-sugar");
    rt.frame(0.016);
    assert_eq!(rt.state.copied_count, 1);
    assert!(!rt.state.messages.items.is_empty());

    rt.click("cb-code-button-sugar");
    rt.frame(0.016);
    assert!(rt.state.expanded_code.iter().any(|x| x == "button-sugar"));
    assert!(rt.duplicate_keys().is_empty());
}

#[test]
fn responsive_breakpoints_reflow_layout_without_overflow_and_drawer_works() {
    let mut rt = build_app().headless_runtime((1440.0, 2600.0), Env::new(false, 1.0));
    rt.state.open_doc("button");
    rt.frame(0.0);

    let rect_of = |rt: &rune::Runtime<antd_gallery::state::GalleryState>, key: &str| -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected `{key}`"))
            .rect
    };

    // 1. XL Desktop (1440px): inline Sider (280px), right TOC visible, 2-col demos
    assert!(rt.find("gal-sider").is_some());
    assert!(rt.find("doc-toc-button").is_some());
    assert!(rt.find("demos-grid-2c-button").is_some());
    assert!(rt.find("nav-mobile-menu-btn").is_none());
    let sider_xl = rect_of(&rt, "gal-sider");
    assert!((sider_xl[2] - 280.0).abs() <= 1.0, "XL sider width={sider_xl:?}");

    // 2. LG Compact Desktop (1024px): narrow Sider (232px), TOC hidden, 1-col demos, zero navbar overflow
    rt.set_viewport((1024.0, 2600.0), 1.0);
    rt.frame(0.016);
    assert!(rt.find("gal-sider").is_some());
    assert!(rt.find("doc-toc-button").is_none(), "TOC must hide below 1200px");
    assert!(rt.find("demos-grid-1c-button").is_some(), "Demos must stack 1-col below 1120px");
    let dark_lg = rect_of(&rt, "gal-dark-sw");
    assert!(dark_lg[0] + dark_lg[2] <= 1024.5, "Navbar controls must stay inside 1024px: {dark_lg:?}");

    // 3. Narrow Window (720px, matching user screenshot): Sider collapses into Drawer, 1-col full-width cards, Gradient Button inside card
    rt.set_viewport((720.0, 3400.0), 1.0);
    rt.frame(0.016);
    assert!(rt.find("gal-sider").is_none(), "Inline sider must hide below 768px");
    assert!(rt.find("nav-mobile-menu-btn").is_some(), "Mobile hamburger menu button must appear");
    assert!(rt.find("demos-grid-1c-button").is_some(), "Button demos must stack 1-col at 720px");
    let dark_720 = rect_of(&rt, "gal-dark-sw");
    assert!(dark_720[0] + dark_720[2] <= 720.5, "Navbar dark switch must stay inside 720px: {dark_720:?}");
    let grad_card = rect_of(&rt, "cb-button-linear-gradient");
    let grad_btn = rect_of(&rt, "btn-grad-primary");
    assert!(
        grad_card[2] >= 640.0 && grad_btn[0] >= grad_card[0] && grad_btn[0] + grad_btn[2] <= grad_card[0] + grad_card[2] + 0.5,
        "Gradient Button must stay completely inside full-width card at 720px: card={grad_card:?} btn={grad_btn:?}"
    );

    // 4. Mobile (480px): hamburger opens left Drawer, clicking sidebar item switches page & closes Drawer
    rt.set_viewport((480.0, 900.0), 1.0);
    rt.frame(0.016);
    let dark_480 = rect_of(&rt, "gal-dark-sw");
    assert!(dark_480[0] + dark_480[2] <= 480.5, "Navbar must fit cleanly at 480px: {dark_480:?}");
    rt.click("nav-mobile-menu-btn");
    rt.frame(0.016);
    assert!(rt.state.mobile_nav_open);
    assert!(rt.find("gal-mobile-nav-drawer").is_some(), "Mobile Drawer must mount on hamburger click");
    rt.click("gal-menu/item-overview");
    rt.frame(0.016);
    assert_eq!(rt.state.active_doc, "overview");
    assert!(!rt.state.mobile_nav_open, "Selecting a nav item must auto-close Mobile Drawer");
    // Overview cards stack 1-column at 480px (< 576px xs breakpoint)
    let c0 = rect_of(&rt, "ov-card-button");
    let c1 = rect_of(&rt, "ov-card-float-button");
    assert!(c0[2] >= 420.0 && c1[1] > c0[1] + c0[3], "Overview cards must stack 1-col at 480px: c0={c0:?} c1={c1:?}");
    assert!(rt.duplicate_keys().is_empty());
}
