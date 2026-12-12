//! Ant Design `Space` and `SpaceCompact` (`Layout`).

use rune::{El, col, el, row};

use super::flex::{FlexAlign, FlexGap};
use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpaceDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Evenly spaced horizontal/vertical layout with optional wrap and divider between items.
pub struct Space {
    key: Option<String>,
    direction: SpaceDirection,
    size: FlexGap,
    align: FlexAlign,
    wrap: bool,
    split: bool,
    children: Vec<El>,
}

impl Space {
    pub fn new() -> Self {
        Self {
            key: None,
            direction: SpaceDirection::Horizontal,
            size: FlexGap::Small,
            align: FlexAlign::Center,
            wrap: false,
            split: false,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn direction(mut self, dir: SpaceDirection) -> Self {
        self.direction = dir;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.direction = SpaceDirection::Vertical;
        self.align = FlexAlign::Stretch;
        self
    }

    pub fn size(mut self, size: FlexGap) -> Self {
        self.size = size;
        self
    }

    pub fn align(mut self, align: FlexAlign) -> Self {
        self.align = align;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let gap = self.size.resolve(theme);
        let mut container = match self.direction {
            SpaceDirection::Horizontal => row(),
            SpaceDirection::Vertical => col(),
        };
        if let Some(key) = self.key {
            container = container.key(key);
        }
        if self.wrap {
            container = container.flex_wrap();
        }
        container = container.gap(gap);
        container = match self.align {
            FlexAlign::Stretch => container.items_stretch(),
            FlexAlign::Start => container.items_start(),
            FlexAlign::Center => container.items_center(),
            FlexAlign::End => container.items_end(),
            FlexAlign::Baseline => container.items_baseline(),
        };

        if !self.split {
            return container.children(self.children);
        }

        let len = self.children.len();
        let mut items = Vec::with_capacity(len * 2);
        for (idx, child) in self.children.into_iter().enumerate() {
            items.push(child);
            if idx + 1 < len {
                let sep = match self.direction {
                    SpaceDirection::Horizontal => el().w(1.0).h(14.0).fill(theme.color_split),
                    SpaceDirection::Vertical => el().w_full().h(1.0).fill(theme.color_split),
                };
                items.push(sep);
            }
        }
        container.children(items)
    }
}

impl Default for Space {
    fn default() -> Self {
        Self::new()
    }
}

/// Compactly groups form inputs or buttons flush together (`Space.Compact`).
pub struct SpaceCompact {
    key: Option<String>,
    vertical: bool,
    block: bool,
    children: Vec<El>,
}

impl SpaceCompact {
    pub fn new() -> Self {
        Self {
            key: None,
            vertical: false,
            block: false,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, _theme: &AntTheme) -> El {
        let mut box_el = if self.vertical { col() } else { row().center_y() };
        if self.block {
            box_el = box_el.w_full();
        }
        if let Some(key) = self.key {
            box_el = box_el.key(key);
        }
        box_el.gap(0.0).children(self.children)
    }
}

impl Default for SpaceCompact {
    fn default() -> Self {
        Self::new()
    }
}
