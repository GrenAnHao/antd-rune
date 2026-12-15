//! Desktop Suite Showcase E2E verification for `antd-gallery`.

#![forbid(unsafe_code)]

use std::path::PathBuf;

use antd_gallery::{
    build_app,
    catalog::ALL_COMPONENTS,
    desktop_docs::DESKTOP_SUITES,
    state::{GalleryState, TopNavMode},
};
use antd_rune::testing::{
    assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus},
    drivers::{click_key, key_center, right_click_key},
};
use rune::{Env, Key, KeyEvent, Mods};

fn rect_of(rt: &rune::Runtime<GalleryState>, key: &str) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected live element `{key}`"))
        .rect
}

#[test]
fn tier1_catalog_stays_at_71_and_desktop_demos_collect_cleanly() {
    assert_eq!(ALL_COMPONENTS.len(), 71, "Tier-1 catalog count must remain strictly 71");
    assert_eq!(DESKTOP_SUITES.len(), 6, "Expected 6 desktop suite documentation routes");

    let all_demos = antd_gallery::collect_all_demos();
    for suite in DESKTOP_SUITES {
        let count = all_demos.iter().filter(|(slug, _, _)| slug == suite.slug).count();
        assert!(count >= 2, "expected >=2 demos collected for desktop suite `{}`", suite.slug);
    }
}

#[test]
fn desktop_navigation_all_6_suites_locale_switch_and_responsive_bounds() {
    let mut rt = build_app().headless_runtime((1280.0, 900.0), Env::new(false, 1.0));
    rt.frame(0.0);
    assert_eq!(rt.state.top_mode, TopNavMode::Components);

    // Click top navbar `桌面` (`nav-link-desktop`) to open Desktop Workbench Overview.
    click_key(&mut rt, "nav-link-desktop");
    for _ in 0..4 {
        rt.frame(0.016);
    }
    let dark_1280 = rect_of(&rt, "gal-dark-sw");
    assert!(dark_1280[0] + dark_1280[2] <= 1280.5, "gal-dark-sw overflow at 1280px: {dark_1280:?}");
    assert_eq!(rt.state.top_mode, TopNavMode::Desktop);
    assert_eq!(rt.state.active_desktop, "desktop");
    assert!(rt.find("desktop-overview-page").is_some());
    assert!(rt.find("wb-desktop-frame").is_some());
    assert_no_duplicate_keys(&rt);
    assert_no_sticky_mouse_focus(&rt);

    // Visit every Desktop suite via Sider menu and verify zh-CN <-> en-US switching + clean render.
    for suite in DESKTOP_SUITES {
        click_key(&mut rt, &format!("gal-desktop-menu/item-{}", suite.slug));
        for _ in 0..3 {
            rt.frame(0.016);
        }
        assert_eq!(rt.state.top_mode, TopNavMode::Desktop);
        assert_eq!(rt.state.active_desktop, suite.slug);
        assert!(rt.find(&format!("doc-page-{}", suite.slug)).is_some());
        assert_no_duplicate_keys(&rt);
        assert_no_sticky_mouse_focus(&rt);
    }

    // Live locale toggle -> en-US updates copy across Desktop suite immediately.
    click_key(&mut rt, "gal-locale-btn");
    rt.frame(0.016);
    assert_eq!(rt.state.locale.lang_tag(), "en-US");
    assert!(
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some("Save Snapshot")),
        "expected English button copy on dock workspace after switching to en-US"
    );

    // Responsive check at 480px: top navbar buttons must stay inside 480.5px and Desktop remains reachable in mobile drawer.
    rt.set_viewport((480.0, 900.0), 1.0);
    rt.frame(0.016);
    let dark_480 = rect_of(&rt, "gal-dark-sw");
    let loc_480 = rect_of(&rt, "gal-locale-btn");
    assert!(dark_480[0] + dark_480[2] <= 480.5, "gal-dark-sw overflow at 480px: {dark_480:?}");
    assert!(loc_480[0] + loc_480[2] <= 480.5, "gal-locale-btn overflow at 480px: {loc_480:?}");
    assert!(rt.find("nav-mobile-menu-btn").is_some());
    click_key(&mut rt, "nav-mobile-menu-btn");
    rt.frame(0.016);
    assert!(rt.find("gal-drawer-mode-seg/desktop").is_some());
    assert_no_duplicate_keys(&rt);
}

#[test]
fn desktop_interactive_controls_work_inside_gallery() {
    let mut rt = build_app().headless_runtime((1280.0, 960.0), Env::new(false, 1.0));
    rt.state.open_desktop("desktop-command-palette");
    rt.frame(0.0);

    // Open CommandPalette via trigger button, then close with Escape.
    click_key(&mut rt, "dcp-open-btn");
    for _ in 0..3 {
        rt.frame(0.016);
    }
    assert!(rt.state.desktop.palette_open);
    assert!(rt.find("dcp-palette-overlay-dialog").is_some());
    rt.key(KeyEvent::from(Key::Escape));
    for _ in 0..3 {
        rt.frame(0.016);
    }
    assert!(!rt.state.desktop.palette_open);

    // Open CommandPalette via Mod+K chord.
    let mod_flags = antd_rune::desktop::KeyChord::mod_key('k')
        .mods_for(antd_rune::desktop::PlatformTarget::current());
    rt.key(KeyEvent {
        key: Key::Command('k'),
        mods: mod_flags,
    });
    for _ in 0..3 {
        rt.frame(0.016);
    }
    assert!(rt.state.desktop.palette_open);
    rt.key(KeyEvent { key: Key::Escape, mods: Mods::NONE });
    rt.frame(0.016);

    // FileDropZone typed drop wiring (`GalleryState`) must handle valid + invalid drops without downcast panic.
    rt.state.open_desktop("desktop-file-picker");
    rt.invalidate();
    rt.frame(0.016);
    let dz_center = Some(key_center(&rt, "dfp-drop-zone"));
    rt.drop_files(vec![PathBuf::from("icons.svg"), PathBuf::from("tokens.json")], dz_center);
    rt.frame(0.016);
    assert_eq!(rt.state.desktop.dropped_files.len(), 2);
    assert!(rt.state.desktop.drop_error.is_none());

    rt.drop_files(vec![PathBuf::from("bad.exe")], dz_center);
    rt.frame(0.016);
    assert!(rt.state.desktop.drop_error.is_some());

    // VirtualDataGrid 100k mounts bounded O(viewport) rows & ContextMenu opens cleanly.
    rt.state.open_desktop("desktop-data-grid");
    rt.invalidate();
    rt.frame(0.016);
    let row_count = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with("ddg-main-grid-row-")))
        .count();
    assert!(row_count > 0 && row_count < 80, "100k grid must mount O(viewport) rows, got {row_count}");

    rt.state.open_desktop("desktop-context-menu");
    rt.invalidate();
    rt.frame(0.016);
    right_click_key(&mut rt, "dcm-surface-inner");
    rt.frame(0.016);
    assert!(rt.find("dcm-primary-menu/menu").is_some());
    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(0.016);
    assert!(rt.find("dcm-primary-menu/menu").is_none());
    assert_no_duplicate_keys(&rt);
}

#[test]
fn gallery_open_page_and_locale_methods_route_cleanly() {
    let mut rt = build_app().headless_runtime((1280.0, 820.0), Env::new(false, 1.0));
    rt.state.set_locale_tag("en-US");
    rt.state.open_page("desktop-dock-workspace");
    rt.frame(0.0);
    assert_eq!(rt.state.top_mode, TopNavMode::Desktop);
    assert_eq!(rt.state.active_desktop, "desktop-dock-workspace");
    assert_eq!(rt.state.locale.lang_tag(), "en-US");

    // Isolate mode works directly for desktop suites (`parity` Tier-2 runner path).
    rt.state.isolate_demo = Some("ddw-split-dock".into());
    rt.invalidate();
    rt.frame(0.016);
    assert!(rt.find("parity-root").is_some());
    assert!(rt.find("ddw-ws-shell").is_some());
    assert_no_duplicate_keys(&rt);
}
