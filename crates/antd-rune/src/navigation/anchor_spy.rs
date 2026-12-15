//! `WidgetStore`-backed two-way scroll-spy state and target lookup helpers for `Anchor`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Live, ScrollPos, ScrollSource};

use super::AnchorLink;
use crate::store::WidgetStore;

#[derive(Clone, Debug)]
pub(super) struct ClickLock {
    pub(super) key: String,
    /// Unclamped desired scroll Y when gliding via `scroll_to_glide`, or `None` for instant fallback.
    pub(super) target_y: Option<f32>,
    /// Previous distance to clamped target (detects external programmatic scroll hijacking mid-glide).
    pub(super) prev_dist: Option<f32>,
    /// `true` once the glide lands (or instant scroll settles).
    pub(super) settled: bool,
    /// Scroll offset where the click scroll came to rest.
    pub(super) settled_scroll_y: Option<f32>,
}

pub(super) struct AnchorSpyState {
    pub(super) initialized: bool,
    pub(super) links: Vec<(String, String)>,
    pub(super) link_offsets: HashMap<String, f32>,
    pub(super) target_offset: f32,
    pub(super) bounds: f32,
    pub(super) has_viewport: bool,
    pub(super) vp_rect: Live<[f32; 4]>,
    pub(super) scroll_y: f32,
    pub(super) scroll_max: f32,
    pub(super) target_content_y: HashMap<String, f32>,
    pub(super) last_prop_active: String,
    pub(super) current_active: String,
    pub(super) click_lock: Option<ClickLock>,
}

impl Default for AnchorSpyState {
    fn default() -> Self {
        Self {
            initialized: false,
            links: Vec::new(),
            link_offsets: HashMap::new(),
            target_offset: 0.0,
            bounds: 5.0,
            has_viewport: false,
            vp_rect: Live::new([0.0; 4]),
            scroll_y: 0.0,
            scroll_max: 0.0,
            target_content_y: HashMap::new(),
            last_prop_active: String::new(),
            current_active: String::new(),
            click_lock: None,
        }
    }
}

/// Shared handle stored inside [`WidgetStore`] at `(scope, anchor_id)`.
#[derive(Clone, Default)]
pub(super) struct AnchorSpyHandle(pub(super) Rc<RefCell<AnchorSpyState>>);

/// Reverse index stored at `(scope, "__antd_anchor_target/<target_key>")` so cross-anchor
/// demos (e.g. a static TOC clicking a target owned by the doc page anchor) resolve targets
/// cleanly inside the active `WidgetStore`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AnchorTargetOwner(String);

fn target_owner_key(target_key: &str) -> String {
    format!("__antd_anchor_target/{target_key}")
}

pub(super) fn ensure_spy(store: &WidgetStore, scope: &str, anchor_id: &str) -> AnchorSpyHandle {
    store.get_or_insert_with(scope, anchor_id, AnchorSpyHandle::default)
}

pub(super) fn register_target_owner(
    store: &WidgetStore,
    scope: &str,
    target_key: &str,
    anchor_id: &str,
) {
    store.set(
        scope,
        target_owner_key(target_key),
        AnchorTargetOwner(anchor_id.to_owned()),
    );
}

pub(super) fn flatten_links(
    items: &[AnchorLink],
    out: &mut Vec<(String, String)>,
    offsets: &mut HashMap<String, f32>,
) {
    for item in items {
        out.push((item.key.clone(), item.target_key.clone()));
        if let Some(off) = item.target_offset {
            offsets.insert(item.key.clone(), off.max(0.0));
        }
        if !item.children.is_empty() {
            flatten_links(&item.children, out, offsets);
        }
    }
}

/// Official Ant Design v6 `getInternalCurrentAnchor` selection rule with click-lock,
/// per-link `targetOffset`, and short-bottom-section support.
fn compute_active(spy: &AnchorSpyState) -> Option<String> {
    if let Some(lock) = &spy.click_lock {
        return Some(lock.key.clone());
    }
    if spy.links.is_empty() || spy.target_content_y.is_empty() {
        return None;
    }

    // When scrolled all the way to the bottom of a scrollable container, highlight the last
    // bound target even if it is shorter than the viewport and cannot reach `target_offset`.
    if spy.has_viewport
        && spy.scroll_max > 0.5
        && spy.scroll_y >= spy.scroll_max - 2.0
        && let Some((k, _)) = spy
            .links
            .iter()
            .rev()
            .find(|(_, tk)| spy.target_content_y.contains_key(tk))
    {
        return Some(k.clone());
    }

    let mut best: Option<(&str, f32)> = None;
    let mut first_bound: Option<&str> = None;

    for (link_key, target_key) in &spy.links {
        let Some(&content_y) = spy.target_content_y.get(target_key) else {
            continue;
        };
        if first_bound.is_none() {
            first_bound = Some(link_key.as_str());
        }
        let eff_offset = spy
            .link_offsets
            .get(link_key)
            .copied()
            .unwrap_or(spy.target_offset);
        let threshold = eff_offset + spy.bounds;
        let top = content_y - spy.scroll_y;
        if top <= threshold && best.is_none_or(|(_, best_top)| top > best_top) {
            best = Some((link_key.as_str(), top));
        }
    }

    best.map(|(k, _)| k.to_owned())
        .or_else(|| first_bound.map(str::to_owned))
}

/// Records a target's latest window-space `y` and returns `Some(new_active)` ONLY if the
/// active anchor changed (allowing callers to call `tx.live_only()` when unchanged).
pub(super) fn record_target_and_eval(
    store: &WidgetStore,
    scope: &str,
    anchor_id: &str,
    target_key: &str,
    target_window_y: f32,
) -> Option<String> {
    let _ = store.contains::<AnchorTargetOwner>(scope, &target_owner_key(target_key));
    let handle = ensure_spy(store, scope, anchor_id);
    let mut spy = handle.0.borrow_mut();

    let vp_top = if spy.has_viewport {
        let vp = spy.vp_rect.get();
        // Skip while a nested scroll container is completely culled offscreen (`[0; 4]`).
        if vp[2] <= 0.0 || vp[3] <= 0.0 {
            return None;
        }
        vp[1]
    } else {
        0.0
    };

    let content_y = (target_window_y - vp_top) + spy.scroll_y;
    spy.target_content_y.insert(target_key.to_owned(), content_y);

    let next = compute_active(&spy)?;
    if next != spy.current_active {
        spy.current_active = next.clone();
        Some(next)
    } else {
        None
    }
}

pub(super) fn on_viewport_scroll(
    store: &WidgetStore,
    scope: &str,
    anchor_id: &str,
    pos: ScrollPos,
) {
    let handle = ensure_spy(store, scope, anchor_id);
    let mut spy = handle.0.borrow_mut();
    spy.scroll_y = pos.offset[1];
    spy.scroll_max = pos.max[1];

    match pos.source {
        // Any direct user input (wheel, trackpad, scrollbar drag, keys) immediately takes over.
        ScrollSource::Direct | ScrollSource::Momentum => {
            spy.click_lock = None;
        }
        ScrollSource::Programmatic => {
            let mut clear_lock = false;
            if let Some(lock) = &mut spy.click_lock {
                if !lock.settled {
                    if let Some(target_y) = lock.target_y {
                        let clamped = target_y.clamp(0.0, pos.max[1]);
                        let dist = (pos.offset[1] - clamped).abs();
                        if lock.prev_dist.is_some_and(|prev| dist > prev + 2.0) {
                            // External programmatic scroll (e.g. BackTop) moved away mid-glide.
                            clear_lock = true;
                        } else {
                            lock.prev_dist = Some(dist);
                            if dist <= 1.5 {
                                lock.settled = true;
                                lock.settled_scroll_y = Some(pos.offset[1]);
                            }
                        }
                    } else {
                        lock.settled = true;
                        lock.settled_scroll_y = Some(pos.offset[1]);
                    }
                } else if lock
                    .settled_scroll_y
                    .is_some_and(|y| (pos.offset[1] - y).abs() > 1.5)
                {
                    clear_lock = true;
                }
            }
            if clear_lock {
                spy.click_lock = None;
            }
        }
        ScrollSource::None => {
            if let Some(lock) = &mut spy.click_lock
                && !lock.settled
            {
                match lock.target_y {
                    Some(target_y) => {
                        let clamped = target_y.clamp(0.0, pos.max[1]);
                        let dist = (pos.offset[1] - clamped).abs();
                        lock.prev_dist = Some(dist);
                        if dist <= 1.5 {
                            lock.settled = true;
                            lock.settled_scroll_y = Some(pos.offset[1]);
                        }
                    }
                    None => {
                        lock.settled = true;
                        lock.settled_scroll_y = Some(pos.offset[1]);
                    }
                }
            }
        }
        _ => {}
    }
}

pub(super) fn sync_links_in_store(
    store: &WidgetStore,
    scope: &str,
    anchor_id: &str,
    active_key: &str,
    items: &[AnchorLink],
    target_offset: f32,
    bounds: f32,
) -> String {
    let handle = ensure_spy(store, scope, anchor_id);
    let mut spy = handle.0.borrow_mut();

    let s = &mut *spy;
    s.links.clear();
    s.link_offsets.clear();
    flatten_links(items, &mut s.links, &mut s.link_offsets);
    spy.target_offset = target_offset.max(0.0);
    spy.bounds = bounds.max(0.0);

    if !spy.initialized {
        spy.initialized = true;
        spy.last_prop_active = active_key.to_owned();
        spy.current_active = active_key.to_owned();
    } else if spy.last_prop_active != active_key {
        spy.last_prop_active = active_key.to_owned();
        spy.current_active = active_key.to_owned();
        if spy.click_lock.as_ref().is_some_and(|l| l.key != active_key) {
            spy.click_lock = None;
        }
    }

    spy.current_active.clone()
}

pub(super) fn read_active_key(store: &WidgetStore, scope: &str, anchor_key: &str) -> Option<String> {
    let handle = store.get::<AnchorSpyHandle>(scope, anchor_key)?;
    let spy = handle.0.borrow();
    spy.initialized.then(|| spy.current_active.clone())
}

pub(super) fn handle_link_press(
    store: &WidgetStore,
    scope: &str,
    anchor_id: &str,
    link_key: &str,
    target: &str,
    eff_offset: f32,
) -> (bool, Option<f32>) {
    let own_handle = ensure_spy(store, scope, anchor_id);
    let own_y = own_handle.0.borrow().target_content_y.get(target).copied();

    let dest_y = if let Some(cy) = own_y {
        Some((cy - eff_offset).max(0.0))
    } else {
        let tk = target_owner_key(target);
        let owner = store
            .get::<AnchorTargetOwner>(scope, &tk)
            .map(|o| (scope, o.0))
            .or_else(|| {
                (!scope.is_empty())
                    .then(|| store.get::<AnchorTargetOwner>("", &tk).map(|o| ("", o.0)))
                    .flatten()
            });
        if let Some((owner_scope, owner_id)) = owner
            && owner_id != anchor_id
            && let Some(owner_handle) = store.get::<AnchorSpyHandle>(owner_scope, &owner_id)
        {
            let mut owner_spy = owner_handle.0.borrow_mut();
            let resolved_y = owner_spy
                .target_content_y
                .get(target)
                .copied()
                .map(|cy| (cy - eff_offset).max(0.0));
            if let Some((owner_link, _)) = owner_spy.links.iter().find(|(_, t)| t == target) {
                let owner_link = owner_link.clone();
                owner_spy.current_active = owner_link.clone();
                owner_spy.click_lock = Some(ClickLock {
                    key: owner_link,
                    target_y: resolved_y,
                    prev_dist: None,
                    settled: false,
                    settled_scroll_y: None,
                });
            }
            resolved_y
        } else {
            None
        }
    };

    let mut spy = own_handle.0.borrow_mut();
    let changed = spy.current_active != link_key;
    spy.current_active = link_key.to_owned();
    spy.click_lock = Some(ClickLock {
        key: link_key.to_owned(),
        target_y: dest_y,
        prev_dist: None,
        settled: false,
        settled_scroll_y: None,
    });
    (changed, dest_y)
}
