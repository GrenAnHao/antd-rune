//! Unified rendering context (`UiCtx`) carrying active theme, locale, 4-tier overlay sink,
//! instance-isolated widget state store, desktop host, hierarchical scope, and memoized
//! overlay capture/replay (`UiCtx::memo`).

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt;
use std::hash::Hash;
use std::rc::Rc;

use rune::{El, IntoMemoKey};

use crate::host::{DesktopHost, NoopHost};
use crate::locale::{AntLocale, CustomLocale};
use crate::overlay::{CaptureFrame, OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
use crate::store::WidgetStore;
use crate::theme::{AntTheme, CustomToken};

#[derive(Clone, Default)]
struct MemoOverlayCache {
    slice: OverlaySlice,
    nested_keys: Vec<(Rc<str>, String)>,
}

struct CaptureGuard {
    overlays: Rc<RefCell<OverlayCollector>>,
    active: bool,
}

impl CaptureGuard {
    fn begin(overlays: Rc<RefCell<OverlayCollector>>, memo_path: String) -> Self {
        overlays.borrow_mut().begin_capture_with_path(memo_path);
        Self {
            overlays,
            active: true,
        }
    }

    fn finish(mut self) -> CaptureFrame {
        self.active = false;
        self.overlays
            .borrow_mut()
            .end_capture_frame()
            .unwrap_or_default()
    }
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = self.overlays.borrow_mut().end_capture_frame();
        }
    }
}

/// Refreshes `last_seen_epoch` in `WidgetStore` for every cached descendant memo subtree
/// while an ancestor `cx.memo` hits cache, mirroring `rune::memo`'s `keep_nested_rows` so
/// Epoch GC never reclaims nested overlay caches prematurely.
fn touch_nested_memo_entries(store: &WidgetStore, root_nested: &[(Rc<str>, String)]) {
    let mut stack: Vec<(Rc<str>, String)> = root_nested.to_vec();
    let mut visited: Vec<(Rc<str>, String)> = Vec::new();
    while let Some((scope, key)) = stack.pop() {
        if visited
            .iter()
            .any(|(s, k)| s.as_ref() == scope.as_ref() && k == &key)
        {
            continue;
        }
        if let Some(entry) = store.get::<MemoOverlayCache>(scope.as_ref(), &key) {
            for child in entry.nested_keys {
                stack.push(child);
            }
        }
        visited.push((scope, key));
    }
}

/// Lightweight, single-thread render context shared across every component build call.
///
/// Cloning or deriving scoped sub-contexts via [`Self::with_theme`], [`Self::with_locale`],
/// [`Self::with_host`], or [`Self::with_scope`] shares the same underlying [`OverlayCollector`]
/// and [`WidgetStore`], so nested widgets and callbacks can emit overlays styled/localized with
/// their innermost enclosing scope without threading separate overlay parameters.
#[derive(Clone)]
pub struct UiCtx {
    theme: Rc<AntTheme>,
    locale: Rc<AntLocale>,
    overlays: Rc<RefCell<OverlayCollector>>,
    store: WidgetStore,
    host: Rc<dyn DesktopHost>,
    scope: Rc<str>,
}

impl fmt::Debug for UiCtx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiCtx")
            .field("scope", &self.scope)
            .field("dark", &self.theme.dark)
            .field("density", &self.theme.density)
            .field("lang_tag", &self.locale.lang_tag())
            .field("overlays", &*self.overlays.borrow())
            .field("store", &self.store)
            .finish()
    }
}

impl Default for UiCtx {
    fn default() -> Self {
        Self::standalone(&AntTheme::light())
    }
}

impl UiCtx {
    /// Creates a root [`UiCtx`] with a fresh [`OverlayCollector`] and root (`""`) scope.
    pub fn new(
        theme: AntTheme,
        locale: AntLocale,
        store: WidgetStore,
        host: Rc<dyn DesktopHost>,
    ) -> Self {
        Self {
            theme: Rc::new(theme),
            locale: Rc::new(locale),
            overlays: Rc::new(RefCell::new(OverlayCollector::new())),
            store,
            host,
            scope: Rc::from(""),
        }
    }

    /// Constructs a [`UiCtx`] from explicit shared handles (for restoring or custom hosts).
    pub fn from_parts(
        theme: Rc<AntTheme>,
        locale: Rc<AntLocale>,
        overlays: Rc<RefCell<OverlayCollector>>,
        store: WidgetStore,
        host: Rc<dyn DesktopHost>,
        scope: impl Into<Rc<str>>,
    ) -> Self {
        Self {
            theme,
            locale,
            overlays,
            store,
            host,
            scope: scope.into(),
        }
    }

    /// Creates an isolated ephemeral [`UiCtx`] for static snapshots and standalone widget tests.
    pub fn standalone(theme: &AntTheme) -> Self {
        Self::standalone_with(theme, &AntLocale::en_us())
    }

    /// Creates an isolated ephemeral [`UiCtx`] with explicit `theme` and `locale`.
    pub fn standalone_with(theme: &AntTheme, locale: &AntLocale) -> Self {
        Self::new(
            theme.clone(),
            locale.clone(),
            WidgetStore::new(),
            Rc::new(NoopHost),
        )
    }

    /// Active [`AntTheme`] for the current scope.
    pub fn theme(&self) -> &AntTheme {
        &self.theme
    }

    /// Shared `Rc<AntTheme>` for cheap zero-copy context derivations.
    pub fn theme_rc(&self) -> &Rc<AntTheme> {
        &self.theme
    }

    /// Active [`AntLocale`] for the current scope.
    pub fn locale(&self) -> &AntLocale {
        &self.locale
    }

    /// Shared `Rc<AntLocale>` for cheap zero-copy context derivations.
    pub fn locale_rc(&self) -> &Rc<AntLocale> {
        &self.locale
    }

    /// Resolves a registered [`CustomToken`] extension or falls back to `T::derive(self.theme())`.
    pub fn theme_ext<T: CustomToken + 'static>(&self) -> Rc<T> {
        self.theme.ext::<T>()
    }

    /// Resolves a registered [`CustomLocale`] extension or derives `T::for_locale(lang_tag)`.
    pub fn locale_ext<T: CustomLocale + 'static>(&self) -> Rc<T> {
        self.locale.ext::<T>()
    }

    /// Instance-isolated [`WidgetStore`] shared across this window/app tree.
    pub fn store(&self) -> &WidgetStore {
        &self.store
    }

    /// Desktop host capability handle (`FileDialogProvider`, `ClipboardProvider`, `WindowControlProvider`).
    pub fn host(&self) -> &Rc<dyn DesktopHost> {
        &self.host
    }

    /// Shared 4-tier [`OverlayCollector`] for the current frame.
    pub fn overlays(&self) -> &Rc<RefCell<OverlayCollector>> {
        &self.overlays
    }

    /// Returns a lightweight cloneable [`OverlaySink`] handle backed by this context's collector.
    pub fn overlay_sink(&self) -> OverlaySink {
        OverlaySink::from_rc(Rc::clone(&self.overlays))
    }

    /// Active hierarchical scope path (empty `""` at root, `"a/b"` inside nested scopes).
    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// Joins `local` onto [`Self::scope`] using `'/'` separators.
    pub fn scoped_key(&self, local: &str) -> String {
        let base = self.scope.trim_matches('/');
        let leaf = local.trim_start_matches('/');
        match (base.is_empty(), leaf.is_empty()) {
            (true, true) => String::new(),
            (true, false) => leaf.to_owned(),
            (false, true) => base.to_owned(),
            (false, false) => format!("{base}/{leaf}"),
        }
    }

    /// Derives a child [`UiCtx`] with a new [`AntTheme`] while sharing `overlays`, `store`, and `host`.
    pub fn with_theme(&self, theme: AntTheme) -> Self {
        self.with_theme_rc(Rc::new(theme))
    }

    /// Zero-copy variant of [`Self::with_theme`] sharing an existing `Rc<AntTheme>`.
    pub fn with_theme_rc(&self, theme: Rc<AntTheme>) -> Self {
        Self {
            theme,
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
        }
    }

    /// Derives a child [`UiCtx`] with a new [`AntLocale`] while sharing `overlays`, `store`, and `host`.
    pub fn with_locale(&self, locale: AntLocale) -> Self {
        self.with_locale_rc(Rc::new(locale))
    }

    /// Zero-copy variant of [`Self::with_locale`] sharing an existing `Rc<AntLocale>`.
    pub fn with_locale_rc(&self, locale: Rc<AntLocale>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale,
            overlays: Rc::clone(&self.overlays),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
        }
    }

    /// Derives a child [`UiCtx`] with a replaced [`DesktopHost`] while sharing `overlays` and `store`.
    pub fn with_host(&self, host: Rc<dyn DesktopHost>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            store: self.store.clone(),
            host,
            scope: Rc::clone(&self.scope),
        }
    }

    /// Derives a child [`UiCtx`] appending `segment` to [`Self::scope`] while sharing `overlays`,
    /// `store`, and `host`.
    pub fn with_scope(&self, segment: &str) -> Self {
        let seg = segment.trim_matches('/');
        if seg.is_empty() {
            return self.clone();
        }
        let next_scope: Rc<str> = if self.scope.is_empty() {
            Rc::from(seg)
        } else {
            Rc::from(format!("{}/{seg}", self.scope.trim_end_matches('/')))
        };
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: next_scope,
        }
    }

    /// Emits a popup overlay (`Select`, `Dropdown`, `Tooltip`, `Popover`, `DatePicker`, etc.).
    pub fn push_popup(&self, el: El) {
        self.overlays.borrow_mut().push_popup(el);
    }

    /// Emits a modal/drawer overlay above popups.
    pub fn push_modal(&self, el: El) {
        self.overlays.borrow_mut().push_modal(el);
    }

    /// Emits a notification overlay above modals.
    pub fn push_notification(&self, el: El) {
        self.overlays.borrow_mut().push_notification(el);
    }

    /// Emits a global message toast overlay at the top z-order tier.
    pub fn push_message(&self, el: El) {
        self.overlays.borrow_mut().push_message(el);
    }

    /// Emits an overlay into an explicit [`OverlayTier`].
    pub fn push_overlay(&self, tier: OverlayTier, el: El) {
        self.overlays.borrow_mut().push(tier, el);
    }

    /// Moves all 4 tiers from a legacy [`OverlayLayer`] into this context's active sink/capture frame.
    pub fn extend_overlays(&self, layer: OverlayLayer) {
        self.overlays.borrow_mut().extend_layer(layer);
    }

    /// Drains all collected overlays from the root collector in [`OverlayLayer`] form.
    pub fn drain_overlays(&self) -> OverlayLayer {
        self.overlays.borrow_mut().drain_layer()
    }

    /// Drains all collected overlays flattened in `popups -> modals -> notifications -> messages` order.
    pub fn drain_overlay_elements(&self) -> Vec<El> {
        self.overlays.borrow_mut().drain_elements()
    }

    /// Snapshots the currently collected root overlays without draining them.
    pub fn snapshot_overlays(&self) -> OverlayLayer {
        self.overlays.borrow().snapshot_layer()
    }

    /// Advances the [`WidgetStore`] frame epoch and sweeps expired unmounted entries.
    pub fn finish_frame(&self) -> usize {
        self.store.finish_frame()
    }

    /// Memoizes a subtree via [`rune::memo`] while intercepting, caching, and replaying any
    /// overlays emitted by `build` so cache hits never drop active popups, modals, notifications,
    /// or messages (and `verify_memo_hit` never double-emits).
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn memo<D: Hash>(
        &self,
        id: impl IntoMemoKey,
        deps: D,
        build: impl FnOnce(&UiCtx) -> El,
    ) -> El {
        let local_id = id.memo_key_str();
        let scope_str = self.scope();
        let rune_key: Cow<'_, str> = if scope_str.is_empty() {
            Cow::Borrowed(local_id)
        } else {
            Cow::Owned(self.scoped_key(local_id))
        };
        let store_key = self.overlays.borrow().child_memo_store_key(local_id);

        let mut captured: Option<CaptureFrame> = None;
        let el = rune::memo(rune_key.as_ref(), deps, || {
            let guard = CaptureGuard::begin(Rc::clone(&self.overlays), store_key.clone());
            let built = build(self);
            captured = Some(guard.finish());
            built
        });

        match captured {
            Some(frame) => {
                // Closure executed (cache miss, PrepStep::Plain, or debug `verify_memo_hit`).
                // Record the captured slice & emit it ONCE into the enclosing collector target.
                let has_overlays = !frame.slice.is_empty();
                if has_overlays || !frame.nested_keys.is_empty() {
                    self.store.set(
                        scope_str,
                        &store_key,
                        MemoOverlayCache {
                            slice: frame.slice.clone(),
                            nested_keys: frame.nested_keys,
                        },
                    );
                } else {
                    self.store.remove::<MemoOverlayCache>(scope_str, &store_key);
                }
                let mut collector = self.overlays.borrow_mut();
                collector.record_nested_memo_key(Rc::clone(&self.scope), store_key);
                if has_overlays {
                    collector.push_slice(&frame.slice);
                }
            }
            None => {
                // `rune::memo` skipped the closure on cache hit: replay cached overlays and keep
                // both this cache entry and any nested memo caches alive across frame epochs.
                if let Some(cached) = self.store.get::<MemoOverlayCache>(scope_str, &store_key) {
                    if !cached.nested_keys.is_empty() {
                        touch_nested_memo_entries(&self.store, &cached.nested_keys);
                    }
                    let mut collector = self.overlays.borrow_mut();
                    collector.record_nested_memo_key(Rc::clone(&self.scope), store_key);
                    if !cached.slice.is_empty() {
                        collector.push_slice(&cached.slice);
                    }
                } else {
                    self.overlays
                        .borrow_mut()
                        .record_nested_memo_key(Rc::clone(&self.scope), store_key);
                }
            }
        }

        el
    }
}

#[cfg(test)]
mod tests {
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
            AntApp::from_ctx(el().key("body").size(200.0, 200.0)).build_ctx(outer_cx)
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
            AntApp::from_ctx(el().key("tier-body").size(300.0, 200.0)).build_ctx(cx)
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

        AntApp::from_ctx(content).build_ctx(&cx)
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
                st.0.render_ctx(&cx, noop_dismiss, noop_dismiss, noop_close);
                AntApp::from_ctx(el().size(400.0, 300.0)).build_ctx(&cx)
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
}
