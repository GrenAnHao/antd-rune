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

use std::rc::Rc;

use rune::{Anim, Curve, Cursor, Easing, El, ScrollGlide, ScrollPos, Spring, Tx, col, el, row, text};
use rune_headless::StrHandler;

use super::anchor_spy::{
    ensure_spy, handle_link_press, on_viewport_scroll, read_active_key, record_target_and_eval,
    register_target_owner, sync_links_in_store,
};
use crate::context::UiCtx;
use crate::primitives::{PartModifiers, Slot};
use crate::theme::AntTheme;

/// Semantic part identifiers for `Anchor` styling overrides via [`PartModifiers<AnchorPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnchorPart {
    Root,
    Rail,
    Ink,
    Link,
    Title,
}

/// Smooth critically-damped glide spring (~450ms visual settle, matching Ant Design `scrollTo`).
const ANCHOR_SCROLL_SPRING: Spring = Spring::new(0.36, 0.0);
/// Ink bar slide transition duration (`motionDurationSlow` = 0.3s `ease-in-out`).
const ANCHOR_INK_DURATION: f32 = 0.3;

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
    pub title: Slot,
    pub target_key: String,
    pub target_offset: Option<f32>,
    pub children: Vec<AnchorLink>,
}

impl AnchorLink {
    pub fn new(key: impl Into<String>, title: impl Into<Slot>, target_key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            target_key: target_key.into(),
            target_offset: None,
            children: Vec::new(),
        }
    }

    /// Overrides the scroll & scroll-spy threshold offset for this individual link (`targetOffset-per-link`).
    pub fn target_offset(mut self, offset: f32) -> Self {
        self.target_offset = Some(offset.max(0.0));
        self
    }

    pub fn children(mut self, children: Vec<AnchorLink>) -> Self {
        self.children = children;
        self
    }
}

/// Sticky or static outline indicator (`Anchor`) with smooth glide scroll, sliding ink bar,
/// per-link `targetOffset`, `getCurrentAnchor`, `PartModifiers<AnchorPart>`, and two-way scroll-spy
/// support backed by [`crate::WidgetStore`].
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
    get_current_anchor: Option<Rc<dyn Fn(&str) -> String>>,
    parts: PartModifiers<AnchorPart>,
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
            get_current_anchor: None,
            parts: PartModifiers::default(),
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

    /// Custom active anchor highlight override (`getCurrentAnchor(active_link) -> override_key`).
    pub fn get_current_anchor(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.get_current_anchor = Some(Rc::new(f));
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<AnchorPart>`].
    pub fn parts(mut self, parts: PartModifiers<AnchorPart>) -> Self {
        self.parts = parts;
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
    pub fn bind_viewport(cx: &UiCtx, anchor_key: impl Into<String>, el: El) -> El {
        let anchor_id = anchor_key.into();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let vp_rect = {
            let handle = ensure_spy(&store, &scope, &anchor_id);
            let mut spy = handle.0.borrow_mut();
            spy.has_viewport = true;
            spy.vp_rect.clone()
        };

        el.drawn_rect_into(&vp_rect)
            .chain_scroll_offset(move |pos: ScrollPos| {
                on_viewport_scroll(&store, &scope, &anchor_id, pos);
            })
    }

    /// Binds a content section element to `anchor_key` for **uncontrolled** two-way scroll-spy.
    ///
    /// Automatically updates `Anchor`'s active highlight when scrolling crosses `target_key`,
    /// calling `tx.live_only()` on frames where the active link does not change (0 idle rebuilds).
    pub fn bind_target(
        cx: &UiCtx,
        anchor_key: impl Into<String>,
        target_key: impl Into<String>,
        el: El,
    ) -> El {
        let anchor_id = anchor_key.into();
        let target_id = target_key.into();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        register_target_owner(&store, &scope, &target_id, &anchor_id);

        el.on_layout_any(move |rect, tx| {
            if record_target_and_eval(&store, &scope, &anchor_id, &target_id, rect[1]).is_some() {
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
        cx: &UiCtx,
        anchor_key: impl Into<String>,
        target_key: impl Into<String>,
        el: El,
        on_change: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> El {
        let anchor_id = anchor_key.into();
        let target_id = target_key.into();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        register_target_owner(&store, &scope, &target_id, &anchor_id);

        el.chain_on_layout_tx::<S>(move |st, rect, tx| {
            if let Some(next) = record_target_and_eval(&store, &scope, &anchor_id, &target_id, rect[1])
            {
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
        cx: &UiCtx,
        anchor_key: impl Into<String>,
        active_key: &str,
        items: &[AnchorLink],
        target_offset: f32,
        bounds: f32,
    ) -> String {
        let anchor_id = anchor_key.into();
        sync_links_in_store(
            cx.store(),
            cx.scope(),
            &anchor_id,
            active_key,
            items,
            target_offset,
            bounds,
        )
    }

    /// Returns the currently active link key tracked for `anchor_key` in `cx.store()`, if initialized.
    pub fn active_key(cx: &UiCtx, anchor_key: &str) -> Option<String> {
        read_active_key(cx.store(), cx.scope(), anchor_key)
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let eff_offset = self.effective_target_offset();
        let spy_active = Self::sync_links(
            cx,
            self.key.clone(),
            &self.active_key,
            &self.items,
            eff_offset,
            self.bounds,
        );
        let active_key = if let Some(ref getter) = self.get_current_anchor {
            let over = getter(&spy_active);
            if over.is_empty() {
                spy_active
            } else {
                over
            }
        } else {
            spy_active
        };
        let show_ink = self.affix || self.show_ink_in_fixed;

        if self.direction == AnchorDirection::Horizontal {
            let rail = self.parts.apply_part(
                AnchorPart::Rail,
                el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(1.0)
                    .fill(theme.color_split)
                    .inert(),
                theme,
            );
            let mut r = row()
                .key(self.key.clone())
                .role("navigation")
                .label("Anchor")
                .w_full()
                .gap(theme.padding)
                .child(rail);

            for item in &self.items {
                let active = item.key == active_key;
                let plain_title = item.title.search_text().unwrap_or("").trim().to_owned();
                let a11y_label = if plain_title.is_empty() {
                    item.key.clone()
                } else {
                    plain_title
                };
                let fg = if active {
                    theme.primary.base
                } else {
                    theme.color_text
                };

                let label_el = item.title.render_text_with(cx, |txt, _| {
                    let mut t = text(txt).font(theme.font_base()).color(fg);
                    if !active {
                        t = t.group_color(theme.primary.hover);
                    }
                    t
                });
                let label_el = self.parts.apply_part(AnchorPart::Title, label_el, theme);

                let link_off = item.target_offset.unwrap_or(eff_offset);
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
                    .on_press(self.press_handler(cx, &item.key, &item.target_key, link_off))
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
                    ink = self.parts.apply_part(AnchorPart::Ink, ink, theme);
                    link = link.child(ink);
                }
                link = self.parts.apply_part(AnchorPart::Link, link, theme);
                r = r.child(link);
            }
            let r = self.parts.apply_part(AnchorPart::Root, r, theme);
            let r = self.parts.apply_root(r, theme);
            return if self.affix {
                r.sticky_top(self.offset_top)
            } else {
                r
            };
        }

        // Seamless vertical 2px rail + smooth matched sliding blue ink bar (`.ant-anchor-ink`).
        let mut list = col()
            .key(self.key.clone())
            .role("navigation")
            .label("Anchor")
            .w_full()
            .gap(0.0);
        if show_ink {
            let rail = self.parts.apply_part(
                AnchorPart::Rail,
                el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(2.0)
                    .fill(theme.color_split)
                    .inert(),
                theme,
            );
            list = list.child(rail);
        }
        for item in &self.items {
            list = list.child(self.render_link(cx, item, 0, &active_key, show_ink, eff_offset, theme));
        }
        let list = self.parts.apply_part(AnchorPart::Root, list, theme);
        let list = self.parts.apply_root(list, theme);
        if self.affix {
            list.sticky_top(self.offset_top)
        } else {
            list
        }
    }

    fn press_handler(
        &self,
        cx: &UiCtx,
        link_key: &str,
        target_key: &str,
        eff_offset: f32,
    ) -> rune::TxHandler {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let anchor_id = self.key.clone();
        let k = link_key.to_owned();
        let target = target_key.to_owned();
        let on_click = self.on_click.clone();
        let on_change = self.on_change.clone();

        rune::TxHandler::from_erased(move |mut s, tx| {
            let (changed, dest_y) =
                handle_link_press(&store, &scope, &anchor_id, &k, &target, eff_offset);

            if let Some(y) = dest_y {
                tx.scroll_to_glide(&target, 0.0, y, Self::smooth_glide());
            } else {
                tx.scroll_key_to(&target, eff_offset);
            }

            if let Some(h) = &on_click {
                h(s.reborrow(), &k, tx);
            }
            if changed
                && let Some(h) = &on_change
            {
                h(s, &k, tx);
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn render_link(
        &self,
        cx: &UiCtx,
        item: &AnchorLink,
        depth: usize,
        active_key: &str,
        show_ink: bool,
        eff_offset: f32,
        theme: &AntTheme,
    ) -> El {
        let active = item.key == active_key;
        let plain_title = item.title.search_text().unwrap_or("").trim().to_owned();
        let a11y_label = if plain_title.is_empty() {
            item.key.clone()
        } else {
            plain_title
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

        let label_el = item.title.render_text_with(cx, |txt, _| {
            let mut t = text(txt).truncate().font(theme.font_base()).color(fg);
            if !active {
                t = t.group_color(theme.primary.hover);
            }
            t
        });
        let label_el = self.parts.apply_part(AnchorPart::Title, label_el, theme);

        let link_off = item.target_offset.unwrap_or(eff_offset);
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
            .on_press(self.press_handler(cx, &item.key, &item.target_key, link_off))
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
            ink = self.parts.apply_part(AnchorPart::Ink, ink, theme);
            link = link.child(ink);
        }
        link = self.parts.apply_part(AnchorPart::Link, link, theme);

        if item.children.is_empty() {
            link
        } else {
            let mut c = col().w_full().gap(0.0).child(link);
            for child in &item.children {
                c = c.child(self.render_link(cx, child, depth + 1, active_key, show_ink, eff_offset, theme));
            }
            c
        }
    }
}
