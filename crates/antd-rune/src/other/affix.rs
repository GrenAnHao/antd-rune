//! Ant Design `Affix` sticky container helper (`Other`).

use rune::{El, col};

use crate::context::UiCtx;

/// Sticky/pinned container wrapper with optional elevated affixed chrome.
pub struct Affix {
    key: Option<String>,
    affixed: bool,
    offset_top: Option<f32>,
    offset_bottom: Option<f32>,
    child: El,
}

impl Affix {
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            affixed: false,
            offset_top: Some(0.0),
            offset_bottom: None,
            child,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn affixed(mut self, affixed: bool) -> Self {
        self.affixed = affixed;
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut wrap = col().child(self.child);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        if self.affixed {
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
        let _ = (self.offset_top, self.offset_bottom);
        wrap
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
