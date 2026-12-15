//! Instance-isolated, scoped widget state and layout measurement store with frame-epoch GC.
//!
//! Replaces process/thread-global `thread_local!` widget caches with an explicit,
//! window-scoped [`WidgetStore`] handle that preserves uncontrolled widget state across
//! frames and automatically reclaims unmounted entries after a configurable grace window.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

/// Default number of unaccessed frame epochs before an unmounted entry is garbage-collected.
pub const DEFAULT_GRACE_EPOCHS: u64 = 4;

type StoreKey = (Rc<str>, String, TypeId);

struct StoreEntry {
    last_seen_epoch: u64,
    value: Box<dyn Any>,
}

/// Private wrapper type so trigger-width measurements never collide with a widget's own `f32` state.
#[derive(Clone, Copy, Debug)]
struct TriggerWidth(f32);

struct WidgetStoreInner {
    current_epoch: u64,
    grace_epochs: u64,
    entries: HashMap<StoreKey, StoreEntry>,
    preserved_scopes: HashSet<String>,
    scope_intern: HashSet<Rc<str>>,
}

impl WidgetStoreInner {
    fn new(grace_epochs: u64) -> Self {
        Self {
            current_epoch: 0,
            grace_epochs,
            entries: HashMap::new(),
            preserved_scopes: HashSet::new(),
            scope_intern: HashSet::new(),
        }
    }

    fn intern_scope(&mut self, scope: &str) -> Rc<str> {
        if let Some(existing) = self.scope_intern.get(scope) {
            return Rc::clone(existing);
        }
        let rc: Rc<str> = Rc::from(scope);
        self.scope_intern.insert(Rc::clone(&rc));
        rc
    }

    fn lookup_scope(&self, scope: &str) -> Option<Rc<str>> {
        self.scope_intern.get(scope).cloned()
    }

    fn entry_mut<T: 'static>(&mut self, scope: &str, key: &str) -> Option<&mut StoreEntry> {
        let rc_scope = self.lookup_scope(scope)?;
        self.entries.get_mut(&(rc_scope, key.to_owned(), TypeId::of::<T>()))
    }

    fn make_key<T: 'static>(&mut self, scope: &str, key: &str) -> StoreKey {
        (self.intern_scope(scope), key.to_owned(), TypeId::of::<T>())
    }

    fn prune_interned_scopes(&mut self) {
        // Each live entry in `entries` holds a clone of its interned `Rc<str>`, so
        // `strong_count == 1` guarantees no remaining store entry references that scope.
        self.scope_intern.retain(|s| Rc::strong_count(s) > 1);
    }
}

fn scope_matches_prefix(scope: &str, prefix: &str) -> bool {
    if prefix.is_empty() {
        return true;
    }
    if prefix.ends_with('/')
        || prefix.ends_with("::")
        || prefix.ends_with(':')
        || prefix.ends_with('.')
        || prefix.ends_with('-')
        || prefix.ends_with('_')
    {
        return scope.starts_with(prefix);
    }
    match scope.strip_prefix(prefix) {
        Some(rest) => {
            rest.is_empty()
                || rest.starts_with('/')
                || rest.starts_with("::")
                || rest.starts_with(':')
                || rest.starts_with('.')
        }
        None => false,
    }
}

/// Lightweight, single-thread handle to an application or window instance's widget state store.
///
/// Cloning a [`WidgetStore`] creates another handle to the same underlying storage (cheap `Rc`
/// clone) so UI event closures can update uncontrolled widget state without knowing the root
/// application state type `S`. Distinct windows or headless test runtimes create separate
/// [`WidgetStore`] instances and remain completely isolated from one another.
#[derive(Clone)]
pub struct WidgetStore {
    inner: Rc<RefCell<WidgetStoreInner>>,
}

impl Default for WidgetStore {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for WidgetStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.inner.borrow();
        f.debug_struct("WidgetStore")
            .field("current_epoch", &inner.current_epoch)
            .field("grace_epochs", &inner.grace_epochs)
            .field("active_entries", &inner.entries.len())
            .field("preserved_scopes", &inner.preserved_scopes.len())
            .finish()
    }
}

impl WidgetStore {
    /// Creates an empty [`WidgetStore`] with the default grace window ([`DEFAULT_GRACE_EPOCHS`] = 4).
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(WidgetStoreInner::new(DEFAULT_GRACE_EPOCHS))),
        }
    }

    /// Builder variant of [`Self::set_grace_epochs`].
    pub fn with_grace_epochs(self, grace: u64) -> Self {
        self.set_grace_epochs(grace);
        self
    }

    /// Returns the current frame epoch counter.
    pub fn current_epoch(&self) -> u64 {
        self.inner.borrow().current_epoch
    }

    /// Returns the configured GC grace window in frame epochs.
    pub fn grace_epochs(&self) -> u64 {
        self.inner.borrow().grace_epochs
    }

    /// Updates how many unaccessed frame epochs an unpreserved entry survives before GC.
    pub fn set_grace_epochs(&self, grace: u64) {
        self.inner.borrow_mut().grace_epochs = grace;
    }

    /// Returns the total number of typed entries currently retained in the store.
    pub fn active_entry_count(&self) -> usize {
        self.inner.borrow().entries.len()
    }

    /// Removes all stored entries and resets preserved scopes (preserving epoch configuration).
    pub fn clear(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.entries.clear();
        inner.preserved_scopes.clear();
        inner.scope_intern.clear();
    }

    /// Marks `prefix` (and its child sub-scopes) as exempt from epoch garbage collection.
    ///
    /// Useful for containers such as keep-alive tabs that intentionally hide mounted subtrees
    /// across multiple frames without losing their uncontrolled state. Calling this repeatedly
    /// with the same prefix is idempotent.
    pub fn preserve_scope(&self, prefix: &str) {
        self.inner.borrow_mut().preserved_scopes.insert(prefix.to_owned());
    }

    /// Removes a previously registered GC exemption for `prefix`.
    ///
    /// Entries under `prefix` whose `last_seen_epoch` has already aged past `grace_epochs` will
    /// be collected on the next [`Self::finish_frame`] unless accessed again before then.
    pub fn release_scope(&self, prefix: &str) {
        self.inner.borrow_mut().preserved_scopes.remove(prefix);
    }

    /// Returns `true` if `scope` matches any currently preserved scope prefix.
    pub fn is_scope_preserved(&self, scope: impl AsRef<str>) -> bool {
        let scope = scope.as_ref();
        self.inner
            .borrow()
            .preserved_scopes
            .iter()
            .any(|prefix| scope_matches_prefix(scope, prefix))
    }

    /// Reads a typed entry and touches its `last_seen_epoch` if present.
    pub fn get<T: Clone + 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
    ) -> Option<T> {
        let mut inner = self.inner.borrow_mut();
        let epoch = inner.current_epoch;
        let entry = inner.entry_mut::<T>(scope.as_ref(), key.as_ref())?;
        entry.last_seen_epoch = epoch;
        entry.value.downcast_ref::<T>().cloned()
    }

    /// Reads a typed entry, or initializes and inserts it using `init` if absent, touching `last_seen_epoch`.
    pub fn get_or_insert_with<T: Clone + 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
        init: impl FnOnce() -> T,
    ) -> T {
        let scope_str = scope.as_ref();
        let key_str = key.as_ref();
        {
            let mut inner = self.inner.borrow_mut();
            let epoch = inner.current_epoch;
            if let Some(entry) = inner.entry_mut::<T>(scope_str, key_str) {
                entry.last_seen_epoch = epoch;
                if let Some(val) = entry.value.downcast_ref::<T>() {
                    return val.clone();
                }
            }
        }
        // Run `init` outside the `RefCell` borrow so re-entrant reads cannot panic.
        let initial = init();
        let mut inner = self.inner.borrow_mut();
        let epoch = inner.current_epoch;
        let store_key = inner.make_key::<T>(scope_str, key_str);
        let entry = inner.entries.entry(store_key).or_insert_with(|| StoreEntry {
            last_seen_epoch: epoch,
            value: Box::new(initial),
        });
        entry.last_seen_epoch = epoch;
        entry
            .value
            .downcast_ref::<T>()
            .cloned()
            .expect("WidgetStore entry TypeId invariant violated")
    }

    /// Writes or replaces a typed entry and updates its `last_seen_epoch` to the current epoch.
    pub fn set<T: 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
        value: T,
    ) {
        let mut inner = self.inner.borrow_mut();
        let epoch = inner.current_epoch;
        let store_key = inner.make_key::<T>(scope.as_ref(), key.as_ref());
        inner.entries.insert(
            store_key,
            StoreEntry {
                last_seen_epoch: epoch,
                value: Box::new(value),
            },
        );
    }

    /// Updates an existing entry in-place (initializing with `init` if absent), touches `last_seen_epoch`,
    /// and returns a clone of the updated value.
    pub fn update<T: Clone + 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
        init: impl FnOnce() -> T,
        f: impl FnOnce(&mut T),
    ) -> T {
        let scope_str = scope.as_ref();
        let key_str = key.as_ref();
        {
            let mut inner = self.inner.borrow_mut();
            let epoch = inner.current_epoch;
            if let Some(entry) = inner.entry_mut::<T>(scope_str, key_str) {
                entry.last_seen_epoch = epoch;
                if let Some(val) = entry.value.downcast_mut::<T>() {
                    f(val);
                    return val.clone();
                }
            }
        }
        let mut val = init();
        f(&mut val);
        let ret = val.clone();
        let mut inner = self.inner.borrow_mut();
        let epoch = inner.current_epoch;
        let store_key = inner.make_key::<T>(scope_str, key_str);
        inner.entries.insert(
            store_key,
            StoreEntry {
                last_seen_epoch: epoch,
                value: Box::new(val),
            },
        );
        ret
    }

    /// Removes a typed entry if present, returning `true` when an entry was removed.
    pub fn remove<T: 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
    ) -> bool {
        let mut inner = self.inner.borrow_mut();
        let Some(rc_scope) = inner.lookup_scope(scope.as_ref()) else {
            return false;
        };
        let removed = inner
            .entries
            .remove(&(rc_scope, key.as_ref().to_owned(), TypeId::of::<T>()))
            .is_some();
        if removed {
            inner.prune_interned_scopes();
        }
        removed
    }

    /// Returns `true` if a typed entry exists, touching its `last_seen_epoch` when present.
    pub fn contains<T: 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
    ) -> bool {
        let mut inner = self.inner.borrow_mut();
        let epoch = inner.current_epoch;
        let Some(entry) = inner.entry_mut::<T>(scope.as_ref(), key.as_ref()) else {
            return false;
        };
        entry.last_seen_epoch = epoch;
        true
    }

    /// Resolves unified controlled/uncontrolled widget state.
    ///
    /// When `controlled` is `Some(value)`, caller truth strictly wins: `default_fn` is not
    /// evaluated, `value` is synced into the store so stale uncontrolled state cannot override
    /// controlled props, and `value.clone()` is returned.
    ///
    /// When `controlled` is `None`, falls back to scoped uncontrolled storage via
    /// [`Self::get_or_insert_with`].
    pub fn resolve_state<T: Clone + 'static>(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
        controlled: Option<&T>,
        default_fn: impl FnOnce() -> T,
    ) -> T {
        match controlled {
            Some(val) => {
                let cloned = val.clone();
                self.set(scope, key, cloned.clone());
                cloned
            }
            None => self.get_or_insert_with(scope, key, default_fn),
        }
    }

    /// Advances the frame epoch counter by 1 and sweeps unpreserved entries older than `grace_epochs`.
    ///
    /// Returns the number of entries reclaimed during this sweep.
    pub fn finish_frame(&self) -> usize {
        let mut inner_ref = self.inner.borrow_mut();
        let inner = &mut *inner_ref;
        inner.current_epoch = inner.current_epoch.saturating_add(1);
        let epoch = inner.current_epoch;
        let grace = inner.grace_epochs;
        let before = inner.entries.len();
        let preserved_scopes = &inner.preserved_scopes;
        inner.entries.retain(|(scope, _, _), entry| {
            let preserved = preserved_scopes
                .iter()
                .any(|prefix| scope_matches_prefix(scope, prefix));
            preserved || epoch.saturating_sub(entry.last_seen_epoch) <= grace
        });
        let swept = before.saturating_sub(inner.entries.len());
        inner.prune_interned_scopes();
        swept
    }

    /// Returns the last measured trigger width for `(scope, key)`, touching its epoch if present.
    pub fn trigger_width(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
    ) -> Option<f32> {
        self.get::<TriggerWidth>(scope, key).map(|w| w.0)
    }

    /// Records the laid-out width of a trigger element at `(scope, key)`.
    ///
    /// Returns `true` if no prior width was recorded or if the width changed by more than `0.5px`.
    pub fn set_trigger_width(
        &self,
        scope: impl AsRef<str>,
        key: impl AsRef<str>,
        width: f32,
    ) -> bool {
        let scope_str = scope.as_ref();
        let key_str = key.as_ref();
        let prev = self.get::<TriggerWidth>(scope_str, key_str);
        self.set(scope_str, key_str, TriggerWidth(width));
        prev.is_none_or(|p| (p.0 - width).abs() > 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    struct FilterState {
        open: bool,
        selected: Option<String>,
    }

    #[test]
    fn dual_instance_isolation_with_identical_keys() {
        let win_a = WidgetStore::new();
        let win_b = WidgetStore::new();

        // A cloned handle shares storage within the same window instance.
        let win_a_handler = win_a.clone();
        win_a_handler.update(
            "root",
            "status-filter",
            FilterState::default,
            |st| {
                st.open = true;
                st.selected = Some("active".to_string());
            },
        );

        let state_a = win_a.resolve_state("root", "status-filter", None, FilterState::default);
        let state_b = win_b.resolve_state("root", "status-filter", None, FilterState::default);

        assert_eq!(
            state_a,
            FilterState {
                open: true,
                selected: Some("active".to_string()),
            }
        );
        assert_eq!(state_b, FilterState::default());
        assert_ne!(state_a, state_b);
    }

    #[test]
    fn scoped_prefix_and_type_isolation() {
        let store = WidgetStore::new();

        store.set("orders/toolbar", "filter", "pending".to_string());
        store.set("users/toolbar", "filter", "verified".to_string());
        store.set("orders/toolbar", "filter", 42_u32);

        assert_eq!(
            store.get::<String>("orders/toolbar", "filter").as_deref(),
            Some("pending")
        );
        assert_eq!(
            store.get::<String>("users/toolbar", "filter").as_deref(),
            Some("verified")
        );
        assert_eq!(store.get::<u32>("orders/toolbar", "filter"), Some(42));
        assert_eq!(store.get::<u32>("users/toolbar", "filter"), None);
    }

    #[test]
    fn controlled_override_vs_uncontrolled_persistence() {
        let store = WidgetStore::new();

        // Uncontrolled: initializes from default_fn and persists updates.
        let v0 = store.resolve_state("root", "select-1", None, || "alpha".to_string());
        assert_eq!(v0, "alpha");

        store.update(
            "root",
            "select-1",
            || "alpha".to_string(),
            |val| *val = "beta".to_string(),
        );
        let v1 = store.resolve_state("root", "select-1", None, || "fallback".to_string());
        assert_eq!(v1, "beta");

        // Controlled: caller truth wins and default_fn is never invoked.
        let controlled_val = "caller-locked".to_string();
        let v2 = store.resolve_state("root", "select-1", Some(&controlled_val), || {
            panic!("default_fn must not run when controlled value is provided")
        });
        assert_eq!(v2, "caller-locked");

        // Simulates a rejected edit in controlled mode: stale internal value cannot override caller truth.
        store.set("root", "select-1", "stale-internal".to_string());
        let v3 = store.resolve_state("root", "select-1", Some(&controlled_val), || {
            "unused".to_string()
        });
        assert_eq!(v3, "caller-locked");
    }

    #[test]
    fn thousand_key_unmount_gc_reclamation() {
        let store = WidgetStore::new();
        assert_eq!(store.grace_epochs(), DEFAULT_GRACE_EPOCHS);

        for i in 0..1000 {
            store.set("table/rows", format!("row-{i}"), i as u64);
        }
        for i in 0..3 {
            store.set("root", format!("mounted-{i}"), true);
        }
        assert_eq!(store.active_entry_count(), 1003);

        // Touch only the 3 mounted keys across the 4-frame grace window; the 1000 unmounted keys survive.
        for frame in 1..=DEFAULT_GRACE_EPOCHS {
            let swept = store.finish_frame();
            assert_eq!(swept, 0);
            assert_eq!(store.current_epoch(), frame);
            assert_eq!(store.active_entry_count(), 1003);
            for i in 0..3 {
                assert_eq!(store.get::<bool>("root", format!("mounted-{i}")), Some(true));
            }
        }

        // Frame 5 exceeds `grace_epochs == 4`: all 1000 unmounted entries are reclaimed.
        let swept = store.finish_frame();
        assert_eq!(swept, 1000);
        assert_eq!(store.active_entry_count(), 3);

        // Verify custom grace window.
        store.set_grace_epochs(1);
        assert_eq!(store.grace_epochs(), 1);
        store.set("root", "ephemeral", 7_i32);
        assert_eq!(store.finish_frame(), 3); // the 3 un-touched mounted keys had epoch 4 -> swept at epoch 6 (6 - 4 > 1)
        assert_eq!(store.active_entry_count(), 1); // ephemeral touched at epoch 5 survives epoch 6 (6 - 5 <= 1)
        assert_eq!(store.finish_frame(), 1); // ephemeral swept at epoch 7 (7 - 5 > 1)
        assert_eq!(store.active_entry_count(), 0);
    }

    #[test]
    fn preserve_scope_survival_and_release() {
        let store = WidgetStore::new();
        store.set("tabs/tab-1", "scroll", 120.0_f32);
        store.set("tabs/tab-1/nested", "open", true);
        store.set("tabs/tab-10", "scroll", 45.0_f32);
        store.set("ephemeral", "open", true);

        store.preserve_scope("tabs/tab-1");
        assert!(store.is_scope_preserved("tabs/tab-1"));
        assert!(store.is_scope_preserved("tabs/tab-1/nested"));
        assert!(!store.is_scope_preserved("tabs/tab-10"));

        for _ in 0..6 {
            store.finish_frame();
        }

        assert_eq!(store.get::<f32>("tabs/tab-1", "scroll"), Some(120.0));
        assert_eq!(store.get::<bool>("tabs/tab-1/nested", "open"), Some(true));
        // Sibling "tabs/tab-10" and unpreserved "ephemeral" were swept.
        assert!(!store.contains::<f32>("tabs/tab-10", "scroll"));
        assert!(!store.contains::<bool>("ephemeral", "open"));

        // Releasing the preserved scope lets stale untouched entries be collected once aged out.
        store.release_scope("tabs/tab-1");
        assert!(!store.is_scope_preserved("tabs/tab-1"));
        for _ in 0..=DEFAULT_GRACE_EPOCHS {
            store.finish_frame();
        }
        assert_eq!(store.active_entry_count(), 0);
    }

    #[test]
    fn accessors_and_trigger_width_isolation() {
        let store = WidgetStore::new();
        assert!(!store.contains::<i32>("s", "k"));
        assert!(!store.remove::<i32>("s", "k"));

        let first = store.get_or_insert_with("s", "k", || 10_i32);
        assert_eq!(first, 10);
        assert!(store.contains::<i32>("s", "k"));
        assert!(store.remove::<i32>("s", "k"));
        assert!(!store.contains::<i32>("s", "k"));

        // Trigger width does not collide with user f32 state on the same (scope, key).
        store.set("s", "select-trigger", 99.0_f32);
        assert_eq!(store.trigger_width("s", "select-trigger"), None);
        assert!(store.set_trigger_width("s", "select-trigger", 240.0));
        assert!(!store.set_trigger_width("s", "select-trigger", 240.2));
        assert!(store.set_trigger_width("s", "select-trigger", 260.0));
        assert_eq!(store.trigger_width("s", "select-trigger"), Some(260.0));
        assert_eq!(store.get::<f32>("s", "select-trigger"), Some(99.0));

        store.clear();
        assert_eq!(store.active_entry_count(), 0);
    }
}
