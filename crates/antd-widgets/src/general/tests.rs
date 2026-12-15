//! Unit tests for `general/` (`Button`, `ButtonPart`, `ButtonGroup`, `FloatButton`,
//! `FloatButtonGroup`, `Typography` lazy `AntLocale` + `WidgetStore` isolation/GC).

use std::rc::Rc;
use std::sync::Arc;

use rune::{Cx, El, Env, Icon, Runtime, col, el, row};

use super::*;
use antd_primitives::app_root::configure_cx;
use crate::context::UiCtx;
use crate::host::HeadlessHost;
use crate::icons;
use crate::locale::AntLocale;
use crate::primitives::{IconSource, PartModifiers};
use crate::store::{DEFAULT_GRACE_EPOCHS, WidgetStore};
use crate::theme::{AntTheme, ConfigProvider};

fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn button_supports_icon_source_part_modifiers_and_store_backed_wave() {
    #[derive(Clone)]
    struct BtnState {
        store: WidgetStore,
        presses: usize,
        loading: bool,
        mount_btn: bool,
    }

    fn view(s: &BtnState, cx: &mut Cx<BtnState>) -> El {
        let theme = ConfigProvider::new().motion(true).resolve();
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let dyn_icon: IconSource = Arc::new(Icon {
            name: "dyn-dot",
            view: 16.0,
            body: r#"<circle cx="8" cy="8" r="5" fill="currentColor"/>"#,
        })
        .into();
        let mods = PartModifiers::new()
            .map_root(|e, t| e.fill(t.success.bg))
            .map_part(ButtonPart::Label, |e, _| e.key("part-lbl"))
            .map_part(ButtonPart::Icon, |e, _| e.key("part-ic"))
            .map_part(ButtonPart::LoadingIcon, |e, _| e.key("part-load"));

        let mut root = col().padding(16.0).gap(8.0);
        if s.mount_btn {
            root = root.child(
                Button::new("Deploy")
                    .key("part-btn")
                    .icon(dyn_icon)
                    .loading(s.loading)
                    .parts(mods)
                    .map_part(ButtonPart::Root, |e, _| e.radius(14.0))
                    .on_press(|st: &mut BtnState| st.presses += 1)
                    .build(&ui_cx),
            );
        } else {
            root = root.child(el().key("empty-slot").size(40.0, 20.0));
        }
        let _ = ui_cx.finish_frame();
        root
    }

    let store = WidgetStore::new();
    let mut rt = Runtime::new(
        BtnState {
            store: store.clone(),
            presses: 0,
            loading: false,
            mount_btn: true,
        },
        view,
        (320.0, 160.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.duplicate_keys().is_empty());

    let btn_el = find_el(&rt, "part-btn").expect("part-btn");
    assert_eq!(btn_el.fill, AntTheme::light().success.bg);
    assert!(find_el(&rt, "part-ic").is_some());
    assert!(find_el(&rt, "part-lbl").is_some());
    assert!(find_el(&rt, "part-btn/wave-1").is_none());

    // Clicking button triggers store-backed wave without leaving sticky focus.
    rt.click("part-btn");
    rt.frame(0.016);
    assert_eq!(rt.state.presses, 1);
    assert!(!rt.has_focus());
    assert!(find_el(&rt, "part-btn/wave-1").is_some());

    // Loading state swaps ButtonPart::Icon for ButtonPart::LoadingIcon.
    rt.update(|st, _| st.loading = true);
    rt.frame(0.016);
    assert!(find_el(&rt, "part-load").is_some());
    assert!(find_el(&rt, "part-ic").is_none());
    for _ in 0..20 {
        rt.frame(0.02);
    }
    assert!(rt.elements().into_iter().all(|e| e.key.as_deref() != Some("part-ic")));

    // Unmounting button lets epoch GC reclaim wave state cleanly.
    rt.update(|st, _| st.mount_btn = false);
    for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
        rt.invalidate();
        rt.frame(0.016);
    }
    assert_eq!(store.active_entry_count(), 0);
}

#[test]
fn float_button_group_is_store_isolated_and_supports_icon_source() {
    #[derive(Clone)]
    struct FbState {
        store: WidgetStore,
        custom_hits: usize,
    }

    fn view(s: &FbState, cx: &mut Cx<FbState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let root_cx = UiCtx::new(
            theme,
            AntLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let left_cx = root_cx.with_scope("left");
        let right_cx = root_cx.with_scope("right");
        let dyn_ic: IconSource = Arc::new(Icon {
            name: "dyn-plus",
            view: 16.0,
            body: r#"<path d="M8 2v12M2 8h12" stroke="currentColor" stroke-width="2"/>"#,
        })
        .into();

        let out = row()
            .padding(24.0)
            .gap(48.0)
            .child(
                FloatButtonGroup::new("shared-grp")
                    .item(
                        FloatButton::new()
                            .key("left-item")
                            .icon(dyn_ic)
                            .on_press(|st: &mut FbState| st.custom_hits += 1)
                            .build(&left_cx),
                    )
                    .build(&left_cx),
            )
            .child(
                FloatButtonGroup::new("shared-grp")
                    .item(
                        FloatButton::new()
                            .key("right-item")
                            .icon(&icons::EDIT)
                            .build(&right_cx),
                    )
                    .build(&right_cx),
            );
        let _ = root_cx.finish_frame();
        out
    }

    let mut rt = Runtime::new(
        FbState {
            store: WidgetStore::new(),
            custom_hits: 0,
        },
        view,
        (400.0, 200.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(find_el(&rt, "left-item").is_none());
    assert!(find_el(&rt, "right-item").is_none());

    // Opening left scoped group must not open identically keyed right scoped group.
    let (lx, ly) = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("shared-grp/trigger"))
        .map(|e| (e.rect[0] + e.rect[2] * 0.5, e.rect[1] + e.rect[3] * 0.5))
        .expect("left trigger");
    rt.pointer_down(lx, ly);
    rt.pointer_up(lx, ly);
    rt.frame(0.016);
    assert!(find_el(&rt, "left-item").is_some());
    assert!(find_el(&rt, "right-item").is_none());

    rt.click("left-item");
    rt.frame(0.016);
    assert_eq!(rt.state.custom_hits, 1);
}

#[test]
fn typography_resolves_lazy_locale_and_isolates_copy_expand_store() {
    #[derive(Clone)]
    struct TypoState {
        store: WidgetStore,
        host: Rc<HeadlessHost>,
        zh: bool,
    }

    fn view(s: &TypoState, cx: &mut Cx<TypoState>) -> El {
        let theme = AntTheme::light();
        configure_cx(cx, &theme);
        let locale = if s.zh {
            AntLocale::zh_cn()
        } else {
            AntLocale::en_us()
        };
        let ui_cx = UiCtx::new(
            theme,
            locale,
            s.store.clone(),
            Rc::clone(&s.host) as Rc<dyn crate::host::DesktopHost>,
        );
        let long_txt = "Ant Design enterprise desktop typography with lazy locale tooltip resolution and scoped WidgetStore persistence across multiple lines.";
        let out = col()
            .w(240.0)
            .padding(12.0)
            .gap(8.0)
            .child(Title::new("Doc", 3).key("ty-title").build(&ui_cx))
            .child(
                Text::new("cargo test")
                    .key("ty-copy-default")
                    .copyable_default()
                    .build(&ui_cx),
            )
            .child(
                Text::new("override")
                    .key("ty-copy-override")
                    .copy_tooltips("Grab", "Grabbed!")
                    .build(&ui_cx),
            )
            .child(
                Paragraph::new(long_txt)
                    .key("ty-para-default")
                    .ellipsis_lines(1)
                    .expandable(true)
                    .build(&ui_cx),
            )
            .child(
                Paragraph::new(long_txt)
                    .key("ty-para-override")
                    .ellipsis_lines(1)
                    .expandable(true)
                    .symbol("Show more", "Show less")
                    .build(&ui_cx),
            )
            .child(Link::new("Guide").key("ty-link").build(&ui_cx));
        let _ = ui_cx.finish_frame();
        out
    }

    let host = Rc::new(HeadlessHost::new());
    let mut rt = Runtime::new(
        TypoState {
            store: WidgetStore::new(),
            host: Rc::clone(&host),
            zh: false,
        },
        view,
        (360.0, 420.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    // en-US defaults vs explicit overrides
    assert_eq!(
        find_el(&rt, "ty-copy-default-copy")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Copy")
    );
    assert_eq!(
        find_el(&rt, "ty-copy-override-copy")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Grab")
    );
    assert_eq!(
        find_el(&rt, "ty-para-default-expand")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Expand")
    );
    assert_eq!(
        find_el(&rt, "ty-para-override-expand")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Show more")
    );

    // Clicking copy updates DesktopHost clipboard and switches tooltip to Copied; expand switches to Collapse.
    rt.click("ty-copy-default-copy");
    rt.click("ty-para-default-expand");
    rt.frame(0.016);
    assert_eq!(host.clipboard_text().as_deref(), Some("cargo test"));
    assert_eq!(
        find_el(&rt, "ty-copy-default-copy")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Copied")
    );
    assert_eq!(
        find_el(&rt, "ty-para-default-expand")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Collapse")
    );

    // Switching locale to zh-CN updates default copy/expand labels immediately while preserving explicit overrides.
    rt.update(|st, _| st.zh = true);
    rt.frame(0.016);
    assert_eq!(
        find_el(&rt, "ty-copy-default-copy")
            .and_then(|e| e.label)
            .as_deref(),
        Some("复制成功")
    );
    assert_eq!(
        find_el(&rt, "ty-copy-override-copy")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Grab")
    );
    assert_eq!(
        find_el(&rt, "ty-para-default-expand")
            .and_then(|e| e.label)
            .as_deref(),
        Some("收起")
    );
    assert_eq!(
        find_el(&rt, "ty-para-override-expand")
            .and_then(|e| e.label)
            .as_deref(),
        Some("Show more")
    );
}
