//! Ant Design `Affix` sticky container helper (`Other`).

use rune::{El, col};

use crate::theme::AntTheme;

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

    pub fn build(self, theme: &AntTheme) -> El {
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
