use std::cell::Cell;

use rune::memo::MemoVerifyMode;
use rune::{Color, Cx, Env, Runtime, Tx, col, el, text};

use super::*;
use crate::app_root::{AntApp, AppFeedback};
use crate::feedback::ModalConfirmKind;
use crate::host::HeadlessHost;
use crate::locale::is_zh_cn_tag;
use crate::theme::{ConfigProvider, DensityProfile};
use crate::types::PresetColor;

#[derive(Clone, Debug, PartialEq)]
struct PanelSurfaceToken {
    surface: Color,
}

impl CustomToken for PanelSurfaceToken {
    fn derive(theme: &AntTheme) -> Self {
        Self { surface: theme.color_bg_elevated }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PanelCopyLocale {
    badge: &'static str,
}

impl CustomLocale for PanelCopyLocale {
    fn for_locale(lang_tag: &str) -> Self {
        if is_zh_cn_tag(lang_tag) {
            Self { badge: "深色面板" }
        } else {
            Self { badge: "Light Panel" }
        }
    }
}

#[test]
fn nested_with_theme_and_with_locale_overlays_preserve_outer_context() {
    let host = HeadlessHost::new().with_clipboard_text("copied");
    let outer_theme = AntTheme::light();
    let outer_cx = UiCtx::new(
        outer_theme.clone(),
        AntLocale::en_us(),
        WidgetStore::new(),
        Rc::new(host),
    );

    let inner_cx = outer_cx
        .with_theme(AntTheme::dark())
        .with_locale(AntLocale::zh_cn())
        .with_scope("sidebar")
        .with_scope("nav");

    assert_eq!(outer_cx.scope(), "");
    assert_eq!(inner_cx.scope(), "sidebar/nav");
    assert_eq!(inner_cx.scoped_key("menu"), "sidebar/nav/menu");
    assert!(Rc::ptr_eq(outer_cx.overlays(), inner_cx.overlays()));
    assert!(!outer_cx.theme().dark);
    assert_eq!(outer_cx.locale().lang_tag(), "en-US");
    assert!(inner_cx.theme().dark);
    assert_eq!(inner_cx.locale().lang_tag(), "zh-CN");
    assert_eq!(inner_cx.theme_ext::<PanelSurfaceToken>().surface, inner_cx.theme().color_bg_elevated);
    assert_eq!(outer_cx.theme_ext::<PanelSurfaceToken>().surface, outer_cx.theme().color_bg_elevated);
    assert_eq!(inner_cx.locale_ext::<PanelCopyLocale>().badge, "深色面板");
    assert_eq!(outer_cx.locale_ext::<PanelCopyLocale>().badge, "Light Panel");
    assert_eq!(inner_cx.host().read_clipboard_text().as_deref(), Some("copied"));

    fn scoped_view(outer_cx: &UiCtx, _: &mut Cx<UiCtx>) -> El {
        let inner_cx = outer_cx
            .with_theme(AntTheme::dark())
            .with_locale(AntLocale::zh_cn())
            .with_scope("sidebar");
        inner_cx.push_popup(
            col()
                .key("inner-popup")
                .fill(inner_cx.theme().color_bg_elevated)
                .child(text(inner_cx.locale().modal.ok_text.clone()).key("inner-popup-label")),
        );
        outer_cx.push_popup(
            col()
                .key("outer-popup")
                .fill(outer_cx.theme().color_bg_elevated)
                .child(text(outer_cx.locale().modal.ok_text.clone()).key("outer-popup-label")),
        );
        // Outer context tokens & locale remain untouched after deriving & emitting from inner_cx.
        assert!(!outer_cx.theme().dark);
        assert_eq!(outer_cx.locale().lang_tag(), "en-US");
        AntApp::new(el().key("body").size(200.0, 200.0)).build(outer_cx)
    }

    let mut rt = Runtime::new(outer_cx, scoped_view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let els = rt.elements();
    let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
    assert_eq!(by_key("inner-popup").fill, AntTheme::dark().color_bg_elevated);
    assert_eq!(by_key("inner-popup-label").text.as_deref(), Some("确定"));
    assert_eq!(by_key("outer-popup").fill, outer_theme.color_bg_elevated);
    assert_eq!(by_key("outer-popup-label").text.as_deref(), Some("OK"));
}

#[test]
fn four_tier_z_order_popups_modals_notifications_messages() {
    fn tier_view(cx: &UiCtx, _: &mut Cx<UiCtx>) -> El {
        let box_at = |k: &'static str| {
            el().key(k).pin(Some(20.0), Some(20.0), None, None).size(120.0, 80.0)
        };
        cx.push_message(box_at("tier-msg"));
        cx.push_notification(box_at("tier-notif"));
        cx.push_modal(box_at("tier-modal-1"));
        cx.push_popup(box_at("tier-popup-1"));
        cx.push_popup(box_at("tier-popup-2"));
        cx.push_modal(box_at("tier-modal-2"));
        AntApp::new(el().key("tier-body").size(300.0, 200.0)).build(cx)
    }

    let store = WidgetStore::new();
    let cx = UiCtx::new(
        AntTheme::light(),
        AntLocale::en_us(),
        store.clone(),
        Rc::new(HeadlessHost::new()),
    );
    assert_eq!(store.current_epoch(), 0);

    let mut rt = Runtime::new(cx, tier_view, (300.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(store.current_epoch(), 1);

    let ordered: Vec<String> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.key.filter(|k| k.starts_with("tier-")))
        .collect();
    assert_eq!(
        ordered,
        vec![
            "tier-body",
            "tier-popup-1",
            "tier-popup-2",
            "tier-modal-1",
            "tier-modal-2",
            "tier-notif",
            "tier-msg",
        ]
    );

    let hit_stack: Vec<String> = rt
        .elements_at(50.0, 50.0)
        .into_iter()
        .filter_map(|p| p.key().map(str::to_owned))
        .collect();
    assert_eq!(
        hit_stack,
        vec![
            "tier-msg",
            "tier-notif",
            "tier-modal-2",
            "tier-modal-1",
            "tier-popup-2",
            "tier-popup-1",
            "tier-body",
            "antd-app-root",
        ]
    );
}

#[derive(Clone)]
struct MemoRuntimeState {
    mount_memo: bool,
    outer_deps: u32,
    inner_deps: u32,
    redraw_nonce: u32,
    outer_builds: Rc<Cell<usize>>,
    inner_builds: Rc<Cell<usize>>,
    store: WidgetStore,
    host: Rc<dyn DesktopHost>,
}

fn memo_test_view(s: &MemoRuntimeState, _: &mut Cx<MemoRuntimeState>) -> El {
    let mut theme = AntTheme::light();
    theme.motion = false;
    let cx = UiCtx::new(theme, AntLocale::en_us(), s.store.clone(), Rc::clone(&s.host));

    let content = if s.mount_memo {
        cx.memo("outer-memo", s.outer_deps, |sub_cx| {
            s.outer_builds.set(s.outer_builds.get() + 1);
            sub_cx.push_popup(
                el().key("memo-popup")
                    .pin(Some(10.0), Some(10.0), None, None)
                    .size(80.0, 32.0)
                    .child(text("Popup from memo").key("memo-popup-txt")),
            );
            let inner = sub_cx.with_scope("nested").memo("inner-memo", s.inner_deps, |inner_cx| {
                s.inner_builds.set(s.inner_builds.get() + 1);
                inner_cx.push_modal(
                    el().key("memo-modal")
                        .pin(Some(20.0), Some(50.0), None, None)
                        .size(100.0, 40.0)
                        .child(text("Modal from nested memo").key("memo-modal-txt")),
                );
                el().size(100.0, 30.0)
            });
            col().gap(4.0).child(inner)
        })
    } else {
        el().key(format!("unmounted-body-{}", s.redraw_nonce)).size(100.0, 30.0)
    };

    AntApp::new(content).build(&cx)
}

#[test]
fn memo_cache_hit_replays_overlays_and_avoids_duplicate_emit_under_verification() {
    let outer_builds = Rc::new(Cell::new(0));
    let inner_builds = Rc::new(Cell::new(0));
    let store = WidgetStore::new();
    let state = MemoRuntimeState {
        mount_memo: true,
        outer_deps: 1,
        inner_deps: 1,
        redraw_nonce: 0,
        outer_builds: Rc::clone(&outer_builds),
        inner_builds: Rc::clone(&inner_builds),
        store: store.clone(),
        host: Rc::new(HeadlessHost::new()),
    };
    let mut rt = Runtime::new(state, memo_test_view, (320.0, 240.0), Env::new(true, 1.0));
    let count_key = |rt: &Runtime<MemoRuntimeState>, k: &str| {
        rt.elements().into_iter().filter(|e| e.key.as_deref() == Some(k)).count()
    };

    rt.verify_memos(MemoVerifyMode::OFF);
    rt.frame(0.0);
    assert_eq!((outer_builds.get(), inner_builds.get()), (1, 1));
    assert!(rt.duplicate_keys().is_empty());
    assert_eq!((count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")), (1, 1));

    // Frames 2..=8 (> DEFAULT_GRACE_EPOCHS): force view re-runs with unchanged memo deps so
    // `rune::memo` hits cache and skips closures, yet `cx.memo` replays both overlays and
    // preserves nested `WidgetStore` entries across frame epochs.
    for n in 1..=7 {
        rt.update(|st, _| st.redraw_nonce = n);
        rt.frame(0.016);
        assert_eq!((outer_builds.get(), inner_builds.get()), (1, 1));
        assert_eq!((count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")), (1, 1));
    }

    // Invalidate outer only: outer rebuilds while inner hits cache and keeps `memo-modal`.
    rt.update(|st, _| st.outer_deps = 2);
    rt.frame(0.016);
    assert_eq!((outer_builds.get(), inner_builds.get()), (2, 1));
    assert_eq!((count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")), (1, 1));

    // Strict verification re-runs closure on hit: must neither miss nor double-emit overlays.
    rt.verify_memos(MemoVerifyMode::STRICT);
    rt.update(|st, _| st.redraw_nonce += 1);
    rt.frame(0.016);
    assert!(rt.stale_memo_reuses().is_empty(), "{:?}", rt.stale_memo_reuses());
    assert!(rt.duplicate_keys().is_empty());
    assert_eq!((count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")), (1, 1));

    // Unmount memo subtree and advance past grace window -> WidgetStore reclaims cached slices.
    rt.verify_memos(MemoVerifyMode::OFF);
    rt.update(|st, _| st.mount_memo = false);
    for _ in 0..=crate::store::DEFAULT_GRACE_EPOCHS + 1 {
        rt.update(|st, _| st.redraw_nonce += 1);
        rt.frame(0.016);
    }
    assert_eq!(store.active_entry_count(), 0);
}

#[test]
fn config_provider_locale_and_app_feedback_lazy_resolution() {
    let provider = ConfigProvider::new()
        .primary(PresetColor::Purple.seed())
        .density(DensityProfile::DesktopCompact)
        .locale(AntLocale::zh_cn());
    assert_eq!(provider.configured_locale().map(AntLocale::lang_tag), Some("zh-CN"));
    let (theme, locale) = provider.into_ctx_parts();
    assert_eq!(theme.primary.base, PresetColor::Purple.seed());
    assert_eq!(theme.density, DensityProfile::DesktopCompact);
    assert_eq!(locale.lang_tag(), "zh-CN");

    let dark_en = UiCtx::standalone(&AntTheme::dark().with_viewport(960.0));
    let dark_zh = ConfigProvider::new().locale(AntLocale::zh_cn()).apply_to_ctx(&dark_en);
    assert!(dark_zh.theme().dark);
    assert_eq!(dark_zh.theme().viewport_width, 960.0);
    assert_eq!(dark_zh.locale().lang_tag(), "zh-CN");

    let inherited = ConfigProvider::from_ctx(&dark_zh)
        .primary(PresetColor::Cyan.seed())
        .apply_to_ctx(&dark_zh);
    assert!(inherited.theme().dark);
    assert_eq!(inherited.theme().seed.color_primary, PresetColor::Cyan.seed());
    assert_ne!(inherited.theme().primary.base, dark_zh.theme().primary.base);
    assert_eq!(inherited.locale().lang_tag(), "zh-CN");

    fn noop_dismiss(_: &mut (AppFeedback, AntLocale), _: u64) {}
    fn noop_close(_: &mut (AppFeedback, AntLocale), _: &mut Tx) {}
    fn fb_texts(fb: AppFeedback, locale: AntLocale) -> Vec<String> {
        fn view(st: &(AppFeedback, AntLocale), _: &mut Cx<(AppFeedback, AntLocale)>) -> El {
            let cx = UiCtx::standalone_with(&AntTheme::light(), &st.1);
            st.0.render(&cx, noop_dismiss, noop_dismiss, noop_close);
            AntApp::new(el().size(400.0, 300.0)).build(&cx)
        }
        let mut rt = Runtime::new((fb, locale), view, (800.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.elements().into_iter().filter_map(|e| e.text).collect()
    }

    let mut confirm_fb = AppFeedback::new();
    confirm_fb.open_modal(ModalConfirmKind::Confirm, "Confirm", "Proceed?");
    let en = fb_texts(confirm_fb.clone(), AntLocale::en_us());
    assert!(en.iter().any(|t| t == "OK") && en.iter().any(|t| t == "Cancel"));
    let zh = fb_texts(confirm_fb, AntLocale::zh_cn());
    // `Button` applies Ant Design's 2-Han-char `autoInsertSpace` rule ("确定" -> "确 定").
    assert!(zh.iter().any(|t| t == "确 定") && zh.iter().any(|t| t == "取 消"));

    let mut warn_fb = AppFeedback::new();
    warn_fb.open_modal(ModalConfirmKind::Warning, "Notice", "Watch out");
    assert!(fb_texts(warn_fb, AntLocale::zh_cn()).iter().any(|t| t == "知道了"));

    let mut fb_custom = AppFeedback::new();
    fb_custom.open_modal_with_labels(
        ModalConfirmKind::Warning,
        "Notice",
        "Custom label",
        Some("Got it".into()),
        None,
    );
    assert!(fb_texts(fb_custom, AntLocale::zh_cn()).iter().any(|t| t == "Got it"));
}

#[test]
fn nested_field_context_merges_and_preserves_outer_scope() {
    let root = UiCtx::standalone(&AntTheme::light());
    assert_eq!(root.field_status(), None);
    assert!(!root.field_disabled());
    assert_eq!(root.field_size(), None);

    let outer = root.with_field_context(FieldScope {
        status: Some(ValidateStatus::Warning),
        disabled: false,
        size: Some(ComponentSize::Small),
    });
    assert_eq!(outer.field_status(), Some(ValidateStatus::Warning));
    assert!(!outer.field_disabled());
    assert_eq!(outer.field_size(), Some(ComponentSize::Small));
    assert_eq!(root.field_status(), None);

    // Child overrides `status`, leaves `size` inheriting from parent, and flips `disabled` on.
    let disabled_child = outer.with_field_context(FieldScope {
        status: Some(ValidateStatus::Error),
        disabled: true,
        size: None,
    });
    assert_eq!(disabled_child.field_status(), Some(ValidateStatus::Error));
    assert!(disabled_child.field_disabled());
    assert_eq!(disabled_child.field_size(), Some(ComponentSize::Small));

    // Monotonic disabled inheritance: nested `disabled: false` cannot re-enable a disabled parent.
    let inner = disabled_child
        .with_field_context(FieldScope {
            status: None,
            disabled: false,
            size: Some(ComponentSize::Large),
        })
        .with_theme(AntTheme::dark())
        .with_locale(AntLocale::zh_cn())
        .with_scope("field");
    assert_eq!(inner.field_status(), Some(ValidateStatus::Error));
    assert!(inner.field_disabled());
    assert_eq!(inner.field_size(), Some(ComponentSize::Large));
    assert_eq!(outer.field_status(), Some(ValidateStatus::Warning));
    assert!(!outer.field_disabled());
    assert_eq!(outer.field_size(), Some(ComponentSize::Small));
}
