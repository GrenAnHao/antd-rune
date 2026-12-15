//! Ant Design `Anchor` table-of-contents navigation (`Navigation`) with 1:1 two-way scroll-spy,
//! smooth scroll glide (`ScrollGlide`, ~450ms critically damped), and sliding ink bar (`matched`).
//!
//! - **Click → Smooth Scroll**: Clicking an anchor link smoothly glides the nearest enclosing
//!   vertical scroll viewport so the target aligns `target_offset` pt below the viewport top
//!   (`Tx::scroll_to_glide`, matching official Ant Design's 450ms `scrollTo`; respects system
//!   Reduced Motion automatically) while smoothly sliding the 2px `#1677FF` ink indicator over
//!   300ms `ease-in-out`.
//! - **Scroll → Active**: Pairing the scroll viewport with [`Anchor::bind_viewport`] and each
//!   section with [`Anchor::bind_target`] (uncontrolled) or [`Anchor::bind_target_tx`] (controlled)
//!   tracks target positions in real time (zero view rebuilds while staying inside the same section)
//!   and smoothly slides the active ink bar as sections cross the threshold.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{
    Anim, Curve, Cursor, Easing, El, Live, ScrollGlide, ScrollPos, ScrollSource, Spring, Tx, col,
    el, row, text,
};
use rune_headless::StrHandler;

use crate::theme::AntTheme;

/// Smooth critically-damped glide spring (~450ms visual settle, matching Ant Design `scrollTo`).
const ANCHOR_SCROLL_SPRING: Spring = Spring::new(0.36, 0.0);
/// Ink bar slide transition duration (`motionDurationSlow` = 0.3s `ease-in-out`).
const ANCHOR_INK_DURATION: f32 = 0.3;

#[derive(Clone, Debug)]
struct ClickLock {
    key: String,
    /// Unclamped desired scroll Y when gliding via `scroll_to_glide`, or `None` for instant fallback.
    target_y: Option<f32>,
    /// Previous distance to clamped target (detects external programmatic scroll hijacking mid-glide).
    prev_dist: Option<f32>,
    /// `true` once the glide lands (or instant scroll settles).
    settled: bool,
    /// Scroll offset where the click scroll came to rest.
    settled_scroll_y: Option<f32>,
}

struct AnchorSpyState {
    initialized: bool,
    links: Vec<(String, String)>,
    target_offset: f32,
    bounds: f32,
    has_viewport: bool,
    vp_rect: Live<[f32; 4]>,
    scroll_y: f32,
    scroll_max: f32,
    target_content_y: HashMap<String, f32>,
    last_prop_active: String,
    current_active: String,
    click_lock: Option<ClickLock>,
}

impl Default for AnchorSpyState {
    fn default() -> Self {
        Self {
            initialized: false,
            links: Vec::new(),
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

thread_local! {
    /// Per-`Anchor` two-way scroll-spy & uncontrolled active state.
    static ANCHOR_SPY: RefCell<HashMap<String, AnchorSpyState>> = RefCell::new(HashMap::new());
}

fn flatten_links(items: &[AnchorLink], out: &mut Vec<(String, String)>) {
    for item in items {
        out.push((item.key.clone(), item.target_key.clone()));
        if !item.children.is_empty() {
            flatten_links(&item.children, out);
        }
    }
}

/// Official Ant Design v6 `getInternalCurrentAnchor` selection rule with click-lock and
/// short-bottom-section support.
fn compute_active(spy: &AnchorSpyState) -> Option<String> {
    if let Some(lock) = &spy.click_lock {
        return Some(lock.key.clone());
    }
    if spy.links.is_empty() || spy.target_content_y.is_empty() {
        return None;
    }

    // When scrolled all the way to the bottom of a scrollable container, highlight the last
    // bound target even if it is shorter than the viewport and cannot reach `target_offset`.
    if spy.has_viewport && spy.scroll_max > 0.5 && spy.scroll_y >= spy.scroll_max - 2.0 {
        if let Some((k, _)) = spy
            .links
            .iter()
            .rev()
            .find(|(_, tk)| spy.target_content_y.contains_key(tk))
        {
            return Some(k.clone());
        }
    }

    let threshold = spy.target_offset + spy.bounds;
    let mut best: Option<(&str, f32)> = None;
    let mut first_bound: Option<&str> = None;

    for (link_key, target_key) in &spy.links {
        let Some(&content_y) = spy.target_content_y.get(target_key) else {
            continue;
        };
        if first_bound.is_none() {
            first_bound = Some(link_key.as_str());
        }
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
fn record_target_and_eval(anchor_id: &str, target_key: &str, target_window_y: f32) -> Option<String> {
    ANCHOR_SPY.with(|map| {
        let mut map = map.borrow_mut();
        let spy = map.entry(anchor_id.to_owned()).or_default();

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

        let next = compute_active(spy)?;
        if next != spy.current_active {
            spy.current_active = next.clone();
            Some(next)
        } else {
            None
        }
    })
}

fn on_viewport_scroll(anchor_id: &str, pos: ScrollPos) {
    ANCHOR_SPY.with(|map| {
        let mut map = map.borrow_mut();
        let spy = map.entry(anchor_id.to_owned()).or_default();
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
                if let Some(lock) = &mut spy.click_lock {
                    if !lock.settled {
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
            }
            _ => {}
        }
    });
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnchorDirection {
    #[default]
    Vertical,
    Horizontal,
}

/// One TOC link entry in `Anchor`.
#[derive(Clone)]
pub struct AnchorLink {
    pub key: String,
    pub title: String,
    pub target_key: String,
    pub children: Vec<AnchorLink>,
}

impl AnchorLink {
    pub fn new(key: impl Into<String>, title: impl Into<String>, target_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            target_key: target_key.into(),
            children: Vec::new(),
        }
    }

    pub fn children(mut self, children: Vec<AnchorLink>) -> Self {
        self.children = children;
        self
    }
}

/// Sticky or static outline indicator (`Anchor`) with smooth glide scroll, sliding ink bar, and
/// two-way scroll-spy support.
pub struct Anchor {
    key: String,
    active_key: String,
    direction: AnchorDirection,
    affix: bool,
    show_ink_in_fixed: bool,
    offset_top: f32,
    target_offset: Option<f32>,
    bounds: f32,
    items: Vec<AnchorLink>,
    on_click: Option<StrHandler>,
    on_change: Option<StrHandler>,
}

impl Anchor {
    pub fn new(key: impl Into<String>, active_key: impl Into<String>, items: Vec<AnchorLink>) -> Self {
        Self {
            key: key.into(),
            active_key: active_key.into(),
            direction: AnchorDirection::Vertical,
            affix: true,
            show_ink_in_fixed: false,
            offset_top: 0.0,
            target_offset: None,
            bounds: 5.0,
            items,
            on_click: None,
            on_change: None,
        }
    }

    pub fn direction(mut self, dir: AnchorDirection) -> Self {
        self.direction = dir;
        self
    }

    /// Fixed affix mode (`true` by default; attaches `.sticky_top(offset_top)` when placed inside
    /// a vertical scroll viewport). Set `false` for static non-affixed TOC.
    pub fn affix(mut self, affix: bool) -> Self {
        self.affix = affix;
        self
    }

    /// Whether to show the active indicator rail/ink when `affix(false)`.
    pub fn show_ink_in_fixed(mut self, show: bool) -> Self {
        self.show_ink_in_fixed = show;
        self
    }

    /// Pixels to offset from the top of the scroll container when `affix(true)` (default `0.0`).
    /// Also used as the default `target_offset` when [`Self::target_offset`] is not explicitly set.
    pub fn offset_top(mut self, offset: f32) -> Self {
        self.offset_top = offset.max(0.0);
        self
    }

    /// Explicit scroll landing & scroll-spy threshold offset from viewport top (defaults to `offset_top`).
    pub fn target_offset(mut self, offset: f32) -> Self {
        self.target_offset = Some(offset.max(0.0));
        self
    }

    /// Bounding tolerance area of anchor in points (official Ant Design default: `5.0`).
    pub fn bounds(mut self, bounds: f32) -> Self {
        self.bounds = bounds.max(0.0);
        self
    }

    /// Fired whenever an anchor link is clicked (receives the clicked link `key`).
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_click = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Fired when the active anchor link changes on click (pair with [`Anchor::bind_target_tx`]
    /// to receive scroll-driven active link changes in app state `S`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(move |s: rune::StateAccess<'_>, k, tx| {
            f(s.downcast::<S>(), k, tx);
        }));
        self
    }

    /// Binds a vertical scroll container to `anchor_key` so scroll-spy measures section positions
    /// relative to that viewport (immune to outer scrolling) and releases click-lock on user scroll.
    pub fn bind_viewport(anchor_key: impl Into<String>, el: El) -> El {
        let anchor_id = anchor_key.into();
        let vp_rect = ANCHOR_SPY.with(|map| {
            let mut map = map.borrow_mut();
            let spy = map.entry(anchor_id.clone()).or_default();
            spy.has_viewport = true;
            spy.vp_rect.clone()
        });

        el.drawn_rect_into(&vp_rect)
            .chain_scroll_offset(move |pos: ScrollPos| {
                on_viewport_scroll(&anchor_id, pos);
            })
    }

    /// Binds a content section element to `anchor_key` for **uncontrolled** two-way scroll-spy.
    ///
    /// Automatically updates `Anchor`'s active highlight when scrolling crosses `target_key`,
    /// calling `tx.live_only()` on frames where the active link does not change (0 idle rebuilds).
    pub fn bind_target(anchor_key: impl Into<String>, target_key: impl Into<String>, el: El) -> El {
        let anchor_id = anchor_key.into();
        let target_id = target_key.into();
        el.on_layout_any(move |rect, tx| {
            if record_target_and_eval(&anchor_id, &target_id, rect[1]).is_some() {
                tx.animated();
            } else {
                tx.live_only();
            }
        })
    }

    /// Binds a content section element to `anchor_key` for **controlled** two-way scroll-spy.
    ///
    /// Invokes `on_change(state, new_active_key, tx)` ONLY when scrolling switches the active link;
    /// calls `tx.live_only()` on all other scroll frames so scrolling incurs zero redundant view runs.
    pub fn bind_target_tx<S: 'static>(
        anchor_key: impl Into<String>,
        target_key: impl Into<String>,
        el: El,
        on_change: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> El {
        let anchor_id = anchor_key.into();
        let target_id = target_key.into();
        el.chain_on_layout_tx::<S>(move |st, rect, tx| {
            if let Some(next) = record_target_and_eval(&anchor_id, &target_id, rect[1]) {
                tx.animated();
                on_change(st, &next, tx);
            } else {
                tx.live_only();
            }
        })
    }

    /// Synchronizes an anchor's link list & offsets even when the `Anchor` widget itself is
    /// responsively hidden (e.g. narrow viewports), keeping scroll-spy state up to date.
    pub fn sync_links(
        anchor_key: impl Into<String>,
        active_key: &str,
        items: &[AnchorLink],
        target_offset: f32,
        bounds: f32,
    ) -> String {
        let anchor_id = anchor_key.into();
        ANCHOR_SPY.with(|map| {
            let mut map = map.borrow_mut();
            let spy = map.entry(anchor_id).or_default();

            spy.links.clear();
            flatten_links(items, &mut spy.links);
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
        })
    }

    /// Returns the currently active link key tracked for `anchor_key`, if initialized.
    pub fn active_key(anchor_key: &str) -> Option<String> {
        ANCHOR_SPY.with(|map| {
            map.borrow()
                .get(anchor_key)
                .filter(|s| s.initialized)
                .map(|s| s.current_active.clone())
        })
    }

    /// Clears all thread-local two-way scroll-spy caches (for deterministic test isolation).
    pub fn clear_cache() {
        ANCHOR_SPY.with(|map| map.borrow_mut().clear());
    }

    /// Shared smooth glide configuration matching Ant Design's 450ms `scrollTo`.
    pub fn smooth_glide() -> ScrollGlide {
        ScrollGlide::new()
            .spring(ANCHOR_SCROLL_SPRING)
            .pre_jump(false)
    }

    fn effective_target_offset(&self) -> f32 {
        self.target_offset.unwrap_or(self.offset_top)
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let eff_offset = self.effective_target_offset();
        let active_key = Self::sync_links(
            self.key.clone(),
            &self.active_key,
            &self.items,
            eff_offset,
            self.bounds,
        );
        let show_ink = self.affix || self.show_ink_in_fixed;

        if self.direction == AnchorDirection::Horizontal {
            let mut r = row()
                .key(self.key.clone())
                .role("navigation")
                .label("Anchor")
                .w_full()
                .gap(theme.padding)
                .child(
                    el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                        .h(1.0)
                        .fill(theme.color_split)
                        .inert(),
                );

            for item in &self.items {
                let active = item.key == active_key;
                let a11y_label = if item.title.trim().is_empty() {
                    item.key.clone()
                } else {
                    item.title.clone()
                };
                let fg = if active { theme.primary.base } else { theme.color_text };

                let mut label_el = text(item.title.clone()).font(theme.font_base()).color(fg);
                if !active {
                    label_el = label_el.group_color(theme.primary.hover);
                }

                let mut link = el()
                    .key(format!("{}/{}", self.key, item.key))
                    .role("link")
                    .label(a11y_label)
                    .pt(theme.padding_xs)
                    .pb(theme.padding_xs + 2.0)
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .focus_ring(2.0, 1.0, theme.primary.border)
                    .on_press(self.press_handler(&item.key, &item.target_key, eff_offset))
                    .child(label_el);

                if active && show_ink {
                    let ink_anim = if theme.motion {
                        Curve::tween(ANCHOR_INK_DURATION, Easing::EASE_IN_OUT).into()
                    } else {
                        Anim::INSTANT
                    };
                    let mut ink = el()
                        .key(format!("{}/{}/ink", self.key, item.key))
                        .matched(format!("anchor-ink:{}", self.key))
                        .matched_motion(ink_anim)
                        .pin(Some(0.0), None, Some(0.0), Some(0.0))
                        .h(2.0)
                        .fill(theme.primary.base)
                        .inert();
                    if theme.motion {
                        ink = ink.animated_changes();
                    }
                    link = link.child(ink);
                }
                r = r.child(link);
            }
            return if self.affix { r.sticky_top(self.offset_top) } else { r };
        }

        // Seamless vertical 2px rail + smooth matched sliding blue ink bar (`.ant-anchor-ink`).
        let mut list = col()
            .key(self.key.clone())
            .role("navigation")
            .label("Anchor")
            .w_full()
            .gap(0.0);
        if show_ink {
            list = list.child(
                el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(2.0)
                    .fill(theme.color_split)
                    .inert(),
            );
        }
        for item in &self.items {
            list = list.child(self.render_link(item, 0, &active_key, show_ink, eff_offset, theme));
        }
        if self.affix {
            list.sticky_top(self.offset_top)
        } else {
            list
        }
    }

    fn press_handler(&self, link_key: &str, target_key: &str, eff_offset: f32) -> rune::TxHandler {
        let anchor_id = self.key.clone();
        let k = link_key.to_owned();
        let target = target_key.to_owned();
        let on_click = self.on_click.clone();
        let on_change = self.on_change.clone();

        rune::TxHandler::from_erased(move |mut s, tx| {
            let (changed, dest_y) = ANCHOR_SPY.with(|map| {
                let mut map = map.borrow_mut();

                // Resolve content-space Y from this anchor first, falling back to any other spy
                // observing the same target (e.g. a static demo Anchor jumping the main doc page).
                let own_y = map
                    .get(&anchor_id)
                    .and_then(|spy| spy.target_content_y.get(&target).copied());
                let shared_owner = if own_y.is_none() {
                    map.iter()
                        .find(|(id, spy)| *id != &anchor_id && spy.target_content_y.contains_key(&target))
                        .map(|(id, spy)| (id.clone(), spy.target_content_y[&target]))
                } else {
                    None
                };

                let dest_y = own_y
                    .or_else(|| shared_owner.as_ref().map(|(_, y)| *y))
                    .map(|cy| (cy - eff_offset).max(0.0));

                // Also arm click-lock on the owning page spy so its TOC does not flicker mid-glide.
                if let Some((owner_id, _)) = shared_owner {
                    if let Some(owner_spy) = map.get_mut(&owner_id) {
                        if let Some((owner_link, _)) = owner_spy.links.iter().find(|(_, tk)| *tk == target) {
                            let owner_link = owner_link.clone();
                            owner_spy.current_active = owner_link.clone();
                            owner_spy.click_lock = Some(ClickLock {
                                key: owner_link,
                                target_y: dest_y,
                                prev_dist: None,
                                settled: false,
                                settled_scroll_y: None,
                            });
                        }
                    }
                }

                let spy = map.entry(anchor_id.clone()).or_default();
                let changed = spy.current_active != k;
                spy.current_active = k.clone();
                spy.click_lock = Some(ClickLock {
                    key: k.clone(),
                    target_y: dest_y,
                    prev_dist: None,
                    settled: false,
                    settled_scroll_y: None,
                });
                (changed, dest_y)
            });

            if let Some(y) = dest_y {
                tx.scroll_to_glide(&target, 0.0, y, Self::smooth_glide());
            } else {
                tx.scroll_key_to(&target, eff_offset);
            }

            if let Some(h) = &on_click {
                h(s.reborrow(), &k, tx);
            }
            if changed {
                if let Some(h) = &on_change {
                    h(s, &k, tx);
                }
            }
        })
    }

    fn render_link(
        &self,
        item: &AnchorLink,
        depth: usize,
        active_key: &str,
        show_ink: bool,
        eff_offset: f32,
        theme: &AntTheme,
    ) -> El {
        let active = item.key == active_key;
        let a11y_label = if item.title.trim().is_empty() {
            item.key.clone()
        } else {
            item.title.clone()
        };

        let pad_block = if depth == 0 {
            theme.padding_xxs
        } else {
            (theme.padding_xxs * 0.5).max(2.0)
        };
        let indent = 2.0 + theme.padding_sm + (depth as f32) * theme.padding_sm;
        let fg = if active {
            theme.primary.base
        } else if depth == 0 {
            theme.color_text
        } else {
            theme.color_text_secondary
        };

        let mut label_el = text(item.title.clone())
            .truncate()
            .font(theme.font_base())
            .color(fg);
        if !active {
            label_el = label_el.group_color(theme.primary.hover);
        }

        let mut link = row()
            .key(format!("{}/{}", self.key, item.key))
            .role("link")
            .label(a11y_label)
            .w_full()
            .min_w(0.0)
            .pl(indent)
            .py(pad_block)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(2.0, 1.0, theme.primary.border)
            .on_press(self.press_handler(&item.key, &item.target_key, eff_offset))
            .child(label_el);

        if active && show_ink {
            let ink_anim = if theme.motion {
                Curve::tween(ANCHOR_INK_DURATION, Easing::EASE_IN_OUT).into()
            } else {
                Anim::INSTANT
            };
            let mut ink = el()
                .key(format!("{}/{}/ink", self.key, item.key))
                .matched(format!("anchor-ink:{}", self.key))
                .matched_motion(ink_anim)
                .pin(Some(0.0), Some(pad_block), None, Some(pad_block))
                .w(2.0)
                .fill(theme.primary.base)
                .inert();
            if theme.motion {
                ink = ink.animated_changes();
            }
            link = link.child(ink);
        }

        if item.children.is_empty() {
            link
        } else {
            let mut c = col().w_full().gap(0.0).child(link);
            for child in &item.children {
                c = c.child(self.render_link(child, depth + 1, active_key, show_ink, eff_offset, theme));
            }
            c
        }
    }
}
