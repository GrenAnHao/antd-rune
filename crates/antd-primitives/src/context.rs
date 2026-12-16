//! Unified rendering context (`UiCtx`) carrying active theme, locale, 4-tier overlay sink,
//! instance-isolated widget state store, desktop host, hierarchical scope, and memoized
//! overlay capture/replay (`UiCtx::memo`).

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt;
use std::hash::Hash;
use std::rc::Rc;

use rune::{El, IntoMemoKey, Tx};

use crate::host::{ClipboardData, DesktopHost, HostState, NoopHost};
use antd_tokens::locale::{AntLocale, CustomLocale};
use crate::overlay::{CaptureFrame, OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
use crate::store::WidgetStore;
use antd_tokens::theme::{AntTheme, CustomToken};
use antd_tokens::types::{ComponentSize, ValidateStatus};

pub type PasteTargetFn = Rc<dyn Fn(HostState<'_>, &ClipboardData, &mut Tx)>;

/// Form / Space / Field-group inherited control defaults carried across [`UiCtx`] boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldScope {
    /// Inherited validation status override (for example from `FormItem::status`).
    pub status: Option<ValidateStatus>,
    /// Inherited disabled state (monotonic: once disabled by an ancestor, descendants stay disabled).
    pub disabled: bool,
    /// Inherited control size override (for example from `Form::size` or `Space.Compact`).
    pub size: Option<ComponentSize>,
}

impl FieldScope {
    fn merge(parent: Self, child: Self) -> Self {
        Self {
            status: child.status.or(parent.status),
            disabled: parent.disabled || child.disabled,
            size: child.size.or(parent.size),
        }
    }
}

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
    paste_handlers: Rc<RefCell<Vec<PasteTargetFn>>>,
    store: WidgetStore,
    host: Rc<dyn DesktopHost>,
    scope: Rc<str>,
    field_scope: FieldScope,
}

impl fmt::Debug for UiCtx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiCtx")
            .field("scope", &self.scope)
            .field("dark", &self.theme.dark)
            .field("density", &self.theme.density)
            .field("lang_tag", &self.locale.lang_tag())
            .field("field_scope", &self.field_scope)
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
            paste_handlers: Rc::new(RefCell::new(Vec::new())),
            store,
            host,
            scope: Rc::from(""),
            field_scope: FieldScope::default(),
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
            paste_handlers: Rc::new(RefCell::new(Vec::new())),
            store,
            host,
            scope: scope.into(),
            field_scope: FieldScope::default(),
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
            paste_handlers: Rc::clone(&self.paste_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            field_scope: self.field_scope,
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
            paste_handlers: Rc::clone(&self.paste_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            field_scope: self.field_scope,
        }
    }

    /// Derives a child [`UiCtx`] with a replaced [`DesktopHost`] while sharing `overlays` and `store`.
    pub fn with_host(&self, host: Rc<dyn DesktopHost>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            store: self.store.clone(),
            host,
            scope: Rc::clone(&self.scope),
            field_scope: self.field_scope,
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
            paste_handlers: Rc::clone(&self.paste_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: next_scope,
            field_scope: self.field_scope,
        }
    }

    /// Derives a child [`UiCtx`] merging inherited form/field constraints (`status`, `disabled`,
    /// `size`) with `self`'s active [`FieldScope`].
    pub fn with_field_context(&self, scope: FieldScope) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            field_scope: FieldScope::merge(self.field_scope, scope),
        }
    }

    /// Effective inherited validation status from enclosing [`Self::with_field_context`] scopes.
    pub fn field_status(&self) -> Option<ValidateStatus> {
        self.field_scope.status
    }

    /// Effective inherited disabled state from enclosing [`Self::with_field_context`] scopes.
    pub fn field_disabled(&self) -> bool {
        self.field_scope.disabled
    }

    /// Effective inherited component size from enclosing [`Self::with_field_context`] scopes.
    pub fn field_size(&self) -> Option<ComponentSize> {
        self.field_scope.size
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

    /// Registers a frame-scoped root paste observer invoked when no text input is focused.
    pub fn register_paste_handler(
        &self,
        f: impl Fn(HostState<'_>, &ClipboardData, &mut Tx) + 'static,
    ) {
        self.paste_handlers.borrow_mut().push(Rc::new(f));
    }

    /// Drains all registered root paste handlers for the current frame.
    pub fn drain_paste_handlers(&self) -> Vec<PasteTargetFn> {
        std::mem::take(&mut *self.paste_handlers.borrow_mut())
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
#[path = "context_tests.rs"]
mod tests;
