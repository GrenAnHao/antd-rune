//! Ant Design `Affix` sticky container helper (`Other`).

use std::rc::Rc;

use rune::{El, Tx, col};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::primitives::PartModifiers;

/// Semantic sub-parts of [`Affix`] customisable via [`PartModifiers<AffixPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AffixPart {
    Root,
}

type AffixChangeFn = Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AffixTrackedState(bool);

/// Sticky/pinned container wrapper with optional elevated affixed chrome, scroll threshold, and `on_change`.
pub struct Affix {
    key: Option<String>,
    affixed: Option<bool>,
    scroll_offset: Option<f32>,
    offset_top: Option<f32>,
    offset_bottom: Option<f32>,
    on_change: Option<AffixChangeFn>,
    child: El,
    parts: PartModifiers<AffixPart>,
}

impl Affix {
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            affixed: None,
            scroll_offset: None,
            offset_top: Some(0.0),
            offset_bottom: None,
            on_change: None,
            child,
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn affixed(mut self, affixed: bool) -> Self {
        self.affixed = Some(affixed);
        self
    }

    /// Evaluates sticky pinned state from a parent scroll offset (`y >= offset_top`).
    pub fn scroll_offset(mut self, y: f32) -> Self {
        self.scroll_offset = Some(y);
        self
    }

    pub fn offset_top(mut self, top: f32) -> Self {
        self.offset_top = Some(top);
        self.offset_bottom = None;
        self
    }

    pub fn offset_bottom(mut self, bottom: f32) -> Self {
        self.offset_bottom = Some(bottom);
        self.offset_top = None;
        self
    }

    /// Registers a change handler invoked when programmatic/controlled affix transitions occur (`affix/demo/on-change.tsx`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    /// Customises semantic sub-parts (`Root`).
    pub fn parts(mut self, parts: PartModifiers<AffixPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Computes whether the affix bar is currently pinned given optional scroll offset.
    pub fn is_affixed(&self) -> bool {
        if let Some(a) = self.affixed {
            return a;
        }
        if let (Some(y), Some(top)) = (self.scroll_offset, self.offset_top) {
            return y >= top;
        }
        if let (Some(y), Some(bottom)) = (self.scroll_offset, self.offset_bottom) {
            return y <= bottom;
        }
        false
    }

    /// Emits `on_change` if `next` differs from the previously recorded state in `cx.store()`.
    pub fn dispatch_if_changed(&self, cx: &UiCtx, s: rune::StateAccess<'_>, next: bool, tx: &mut Tx) {
        let store = cx.store();
        let scope = cx.scope();
        let k = self.key.as_deref().unwrap_or("affix");
        let prev = store.get::<AffixTrackedState>(scope, k).map_or(false, |st| st.0);
        if prev != next {
            store.set(scope, k, AffixTrackedState(next));
            if let Some(cb) = &self.on_change {
                cb(s, next, tx);
            }
        }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let pinned = self.is_affixed();
        if let Some(ref k) = self.key {
            cx.store().set(cx.scope(), k, AffixTrackedState(pinned));
        }
        let mut wrap = col().items_start().child(self.child);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        if pinned {
            let edge_sides = if self.offset_bottom.is_some() {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                [0.0, 0.0, 1.0, 0.0]
            };
            let split_c = if theme.dark {
                theme.color_border_secondary
            } else {
                theme.color_split
            };
            wrap = wrap
                .fill(theme.color_bg_elevated)
                .border_sides(edge_sides, split_c);
            wrap = theme.apply_shadow(wrap, &theme.box_shadow_tertiary);
        }
        let root = self.parts.apply_part(AffixPart::Root, wrap, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el, text};

    use super::*;
    use crate::theme::AntTheme;

    #[test]
    fn affix_builds_with_ui_ctx_and_elevates_when_affixed() {
        fn view(affixed: &bool, _: &mut Cx<bool>) -> El {
            let cx = UiCtx::standalone(&AntTheme::light());
            el().size(200.0, 80.0).child(
                Affix::new(text("Pinned header"))
                    .key("affix-box")
                    .offset_top(12.0)
                    .affixed(*affixed)
                    .build(&cx),
            )
        }

        let mut rt = Runtime::new(false, view, (200.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let resting = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("affix-box"))
            .unwrap();
        assert_eq!(resting.fill, rune::Color::TRANSPARENT);

        rt.update(|st, _| *st = true);
        for _ in 0..25 {
            if !rt.frame(0.02) {
                break;
            }
        }
        let pinned = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("affix-box"))
            .unwrap();
        assert_eq!(pinned.fill, AntTheme::light().color_bg_elevated);
    }
}
