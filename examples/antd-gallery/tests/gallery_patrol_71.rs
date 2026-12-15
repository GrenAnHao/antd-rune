#![forbid(unsafe_code)]

use antd_gallery::{
    build_app,
    catalog::ALL_COMPONENTS,
    state::{GalleryState, TopNavMode, base_state},
};
use antd_rune::testing::RuneTestHarness;
use rune::Runtime;

fn all_patrol_slugs() -> Vec<&'static str> {
    let mut slugs = Vec::with_capacity(ALL_COMPONENTS.len() + 3);
    slugs.push("overview");
    slugs.push("changelog");
    for comp in &ALL_COMPONENTS {
        slugs.push(comp.slug);
    }
    slugs.push("border-beam");
    slugs
}

fn gallery_harness(viewport: (f32, f32)) -> RuneTestHarness<GalleryState> {
    let mut h = RuneTestHarness::with_cx(
        base_state(),
        |st, cx, _ui| antd_gallery::view(st, cx),
        viewport,
    );
    h.set_wrap_ant_app(false);
    h.set_configure_cx(false);
    let store = h.store();
    let host = h.host();
    {
        let st = h.state_mut();
        st.store = store;
        st.host = host;
    }
    h.pump_rendered_frames(1, 1.0 / 60.0);
    h
}

fn rect_of(h: &RuneTestHarness<GalleryState>, key: &str) -> [f32; 4] {
    h.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("expected live element `{key}`"))
        .rect
}

fn has_live_text(h: &RuneTestHarness<GalleryState>, needle: &str) -> bool {
    h.elements()
        .into_iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
}

fn has_live_text_containing(h: &RuneTestHarness<GalleryState>, needle: &str) -> bool {
    h.elements().into_iter().any(|e| {
        !e.exiting
            && e.text
                .as_deref()
                .is_some_and(|txt| txt.contains(needle))
    })
}

fn assert_layout_fits(h: &RuneTestHarness<GalleryState>, width: f32, slug: &str) {
    let mut keys_to_fit = vec![
        "gal-shell".to_owned(),
        "gal-scroll".to_owned(),
        "gal-doc-top".to_owned(),
        "gal-dark-sw".to_owned(),
        "gal-locale-btn".to_owned(),
    ];
    for optional in [
        "gal-sider",
        "nav-mobile-menu-btn",
        "gal-compact-sw",
        "sec-when",
        "sec-demos",
        "sec-api",
        "sec-tokens",
    ] {
        if h.find(optional).is_some() {
            keys_to_fit.push(optional.to_owned());
        }
    }
    if width >= 1200.0 && slug != "overview" && slug != "changelog" {
        keys_to_fit.push(format!("doc-toc-{slug}"));
    }
    for key in keys_to_fit {
        let r = rect_of(h, &key);
        assert!(
            r[0] >= -0.5 && r[0] + r[2] <= width + 0.5,
            "[{slug} @ {width}px] `{key}` overflows viewport {width}px: {r:?}"
        );
    }

    let shell_overflows: Vec<_> = h
        .overflow_warnings()
        .into_iter()
        .filter(|w| !w.path.contains("/doc-page-") && !w.path.contains("/ov-"))
        .collect();
    assert!(
        shell_overflows.is_empty(),
        "[{slug} @ {width}px] unexpected shell/chrome overflow warnings: {shell_overflows:?}"
    );
}

fn assert_no_visible_focus_rings(h: &RuneTestHarness<GalleryState>, context: &str) {
    let visible: Vec<_> = h
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.focus_visible)
        .map(|e| format!("{:?} ({})", e.key, e.path))
        .collect();
    assert!(
        visible.is_empty(),
        "[{context}] sticky focus ring detected while pointer-interacting: {visible:?}"
    );
}

fn assert_idle_zero_fps(rt: &mut Runtime<GalleryState>, label: &str) {
    // Allow initial mount + layout/ResizeObserver/scroll-spy callbacks + spring settle
    // (up to 90 frames / 1.5s, requiring >= 4 settle frames).
    for _ in 0..4 {
        let _ = rt.frame(1.0 / 60.0);
    }
    for _ in 0..90 {
        if !rt.animating() && rt.next_wake().is_none() {
            break;
        }
        let _ = rt.frame(1.0 / 60.0);
    }
    assert!(
        !rt.animating(),
        "[{label}] expected animations settled, still animating"
    );
    assert!(
        rt.next_wake().is_none(),
        "[{label}] expected 0-FPS idle (next_wake == None), got {:?}",
        rt.next_wake()
    );
    let commits_before = rt.present_view_commits();
    for step in 0..3 {
        let _ = rt.frame(1.0 / 60.0);
        let commits_after = rt.present_view_commits();
        assert_eq!(
            commits_after, commits_before,
            "[{label}] expected zero view commits during idle frame #{step}"
        );
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "[{label}] resumed animating on idle check #{step}"
        );
    }
}

#[test]
fn patrol_all_71_components_responsive_480_720_1280_and_zero_duplicate_keys() {
    let slugs = all_patrol_slugs();
    assert_eq!(slugs.len(), 74, "overview + changelog + 71 + border-beam = 74");

    let mut h = gallery_harness((1280.0, 900.0));

    for width in [1280.0_f32, 720.0_f32, 480.0_f32] {
        h.set_viewport(width, 900.0);
        for &slug in &slugs {
            h.state_mut().open_doc(slug);
            h.pump_rendered_frames(2, 1.0 / 60.0);
            h.settle_all();

            h.assert_no_duplicate_keys();
            assert_layout_fits(&h, width, slug);

            let is_comp_doc = slug != "overview" && slug != "changelog";
            if width >= 768.0 {
                assert!(
                    h.find("gal-sider").is_some(),
                    "[{slug} @ {width}px] inline gal-sider must be mounted"
                );
                assert!(
                    h.find("nav-mobile-menu-btn").is_none(),
                    "[{slug} @ {width}px] mobile menu button must be hidden"
                );
            } else {
                assert!(
                    h.find("gal-sider").is_none(),
                    "[{slug} @ {width}px] inline gal-sider must collapse below 768px"
                );
                assert!(
                    h.find("nav-mobile-menu-btn").is_some(),
                    "[{slug} @ {width}px] mobile menu button must appear below 768px"
                );
            }

            if is_comp_doc {
                let toc_key = format!("doc-toc-{slug}");
                if width >= 1200.0 {
                    assert!(
                        h.find(&toc_key).is_some(),
                        "[{slug} @ {width}px] right TOC `{toc_key}` must appear"
                    );
                } else {
                    assert!(
                        h.find(&toc_key).is_none(),
                        "[{slug} @ {width}px] right TOC `{toc_key}` must hide below 1200px"
                    );
                }
            }
        }
    }

    // Verify 480px mobile Drawer open -> navigate -> auto-close flow cleanly.
    h.set_viewport(480.0, 900.0);
    h.state_mut().open_doc("button");
    h.pump_rendered_frames(2, 1.0 / 60.0);
    h.click_key("nav-mobile-menu-btn");
    h.pump_frames(20, 1.0 / 60.0);
    assert!(h.state().mobile_nav_open);
    assert!(h.find("gal-mobile-nav-drawer").is_some());
    h.assert_no_duplicate_keys();
    assert_no_visible_focus_rings(&h, "drawer-open");

    h.click_key("gal-menu/item-overview");
    h.pump_frames(20, 1.0 / 60.0);
    assert_eq!(h.state().active_doc, "overview");
    assert!(!h.state().mobile_nav_open, "Drawer must auto-close on nav selection");
    h.assert_no_duplicate_keys();
    h.assert_no_sticky_mouse_focus();
}

#[test]
fn patrol_live_locale_switch_completeness_across_pages() {
    let mut h = gallery_harness((1280.0, 900.0));
    let slugs = all_patrol_slugs();

    // Starts in zh-CN
    assert_eq!(h.state().locale.lang_tag(), "zh-CN");
    assert!(has_live_text(&h, "设计"));
    assert!(has_live_text(&h, "组件"));
    assert!(has_live_text(&h, "组件总览"));
    assert_eq!(h.state().fps.live_text.get().as_ref(), "0 FPS · 按需");

    // Live toggle to en-US via navbar button
    h.click_key("gal-locale-btn");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().locale.lang_tag(), "en-US");
    assert!(has_live_text(&h, "Design"));
    assert!(has_live_text(&h, "Components"));
    assert!(has_live_text(&h, "Component Overview"));
    assert_eq!(h.state().fps.live_text.get().as_ref(), "0 FPS · Idle");
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    // Patrol all 74 pages in en-US verifying translated doc chrome + widget copy
    for &slug in &slugs {
        h.state_mut().open_doc(slug);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.settle_all();
        h.assert_no_duplicate_keys();

        if slug == "overview" {
            assert!(has_live_text(&h, "Component Overview"));
        } else if slug == "changelog" {
            assert!(has_live_text(&h, "Changelog"));
        } else {
            assert!(
                has_live_text(&h, "When To Use")
                    && has_live_text(&h, "Examples")
                    && has_live_text(&h, "Design Token"),
                "[{slug}] missing en-US doc section headings"
            );
        }
    }

    // Check key localized built-in widget text in en-US
    h.state_mut().open_doc("empty");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert!(has_live_text_containing(&h, "No data"));

    // Live toggle back to zh-CN via navbar button
    h.click_key("gal-locale-btn");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().locale.lang_tag(), "zh-CN");
    assert!(has_live_text(&h, "设计"));
    assert!(has_live_text(&h, "组件"));
    assert!(has_live_text(&h, "何时使用"));
    assert!(has_live_text(&h, "代码演示"));
    assert!(has_live_text(&h, "主题变量 (Design Token)"));
    assert!(has_live_text_containing(&h, "暂无数据"));
    h.assert_no_sticky_mouse_focus();
    h.assert_no_duplicate_keys();

    // Mobile 480px Drawer locale toggle round-trip
    h.set_viewport(480.0, 900.0);
    h.click_key("nav-mobile-menu-btn");
    h.pump_frames(20, 1.0 / 60.0);
    assert!(h.find("gal-drawer-locale-btn").is_some());
    h.click_key("gal-drawer-locale-btn");
    h.pump_rendered_frames(1, 1.0 / 60.0);
    assert_eq!(h.state().locale.lang_tag(), "en-US");
    assert!(has_live_text(&h, "Ant Design Rune Navigation"));
    h.assert_no_duplicate_keys();
    assert_no_visible_focus_rings(&h, "drawer-locale-toggle");

    // Close Drawer and verify mouse focus clears cleanly
    h.click_key("gal-mobile-nav-drawer/close");
    h.pump_frames(20, 1.0 / 60.0);
    assert!(!h.state().mobile_nav_open);
    h.assert_no_sticky_mouse_focus();
}

#[test]
fn patrol_widget_store_epoch_gc_zero_leak_across_all_74_pages() {
    let mut h = gallery_harness((1280.0, 900.0));
    h.state_mut().open_doc("overview");
    h.pump_grace_epochs(1.0 / 60.0);
    h.settle_all();
    let baseline = h.store().active_entry_count();

    let mut peak = baseline;
    for &slug in &all_patrol_slugs() {
        h.state_mut().open_doc(slug);
        h.pump_rendered_frames(2, 1.0 / 60.0);
        peak = peak.max(h.store().active_entry_count());
    }
    assert!(
        peak > baseline,
        "expected transient WidgetStore entries across 74 pages: peak={peak} baseline={baseline}"
    );

    h.state_mut().open_doc("overview");
    h.pump_grace_epochs(1.0 / 60.0);
    h.settle_all();
    h.assert_store_gc_clean(baseline);

    // Second pass across heavy stateful pages across all 5 batches + code-expand interactions
    let stateful_slugs = [
        "cascader",
        "date-picker",
        "time-picker",
        "select",
        "auto-complete",
        "tree-select",
        "form",
        "tree",
        "table",
        "transfer",
        "upload",
        "collapse",
        "segmented",
        "steps",
        "pagination",
        "image",
        "qrcode",
        "badge",
        "tag",
        "typography",
        "calendar",
        "config-provider",
    ];
    for &slug in &stateful_slugs {
        h.state_mut().open_doc(slug);
        h.pump_rendered_frames(2, 1.0 / 60.0);
        let expand_key = format!("doc-expand-all-{slug}");
        h.click_key(&expand_key);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.click_key(&expand_key);
        h.pump_rendered_frames(1, 1.0 / 60.0);
    }

    h.state_mut().open_doc("overview");
    h.pump_grace_epochs(1.0 / 60.0);
    h.settle_all();
    h.assert_store_gc_clean(baseline);
}

#[test]
fn patrol_transitions_and_static_pages_settle_to_zero_fps_idle() {
    let mut rt = build_app().headless_runtime((1280.0, 900.0), rune::Env::new(false, 1.0));
    rt.frame(0.0);
    assert_idle_zero_fps(&mut rt, "overview-initial");

    // 1. Top navbar tab slide transition (`组件` -> `设计` -> `组件`) settles to 0-FPS idle
    // Note: `Design / introduce` renders a live `Badge::status(Processing)` pulse, so returning to
    // `Components / overview` must settle completely back to 0-FPS idle.
    rt.click("nav-link-design");
    rt.frame(0.05);
    assert_eq!(rt.state.top_mode, TopNavMode::Design);

    rt.click("nav-link-components");
    assert_eq!(rt.state.top_mode, TopNavMode::Components);
    assert_idle_zero_fps(&mut rt, "nav-components");

    // 2. Brand swatch & theme switch transitions settle to 0-FPS idle
    rt.click("gal-preset-Purple");
    assert_idle_zero_fps(&mut rt, "brand-swatch");

    rt.click("gal-dark-sw");
    assert_idle_zero_fps(&mut rt, "dark-switch-on");
    rt.click("gal-dark-sw");
    assert_idle_zero_fps(&mut rt, "dark-switch-off");

    // 3. Pages with intentional continuous shader/loop demos vs static-idle pages
    // (`alert` loop banner, `app` border-beam, `badge` processing wave, `border-beam` shader,
    // `carousel` autoplay, `icon` LoadingOutlined spin, `progress` active stripe, `qrcode`
    // loading Spin, `select` loading Spin, `skeleton` active sweep, `spin` indicator,
    // `steps` icon spin, `typography` shimmer, `upload` active transfer progress).
    let continuous_demo_pages = [
        "alert",
        "app",
        "badge",
        "border-beam",
        "carousel",
        "icon",
        "progress",
        "qrcode",
        "select",
        "skeleton",
        "spin",
        "steps",
        "typography",
        "upload",
    ];

    for slug in all_patrol_slugs() {
        rt.state.open_doc(slug);
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        assert!(rt.duplicate_keys().is_empty(), "duplicate keys on `{slug}`");

        if !continuous_demo_pages.contains(&slug) {
            assert_idle_zero_fps(&mut rt, slug);
        }
    }

    // 4. Leaving continuous-animation pages returns cleanly to 0-FPS idle
    for active_slug in ["border-beam", "spin", "badge"] {
        rt.state.open_doc(active_slug);
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        rt.state.open_doc("overview");
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        assert_idle_zero_fps(&mut rt, &format!("return-from-{active_slug}"));
    }
    assert_eq!(rt.state.fps.live_text.get().as_ref(), "0 FPS · 按需");
}
