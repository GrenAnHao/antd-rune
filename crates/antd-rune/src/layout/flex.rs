//! Ant Design `Flex` layout container (`Layout`).

use rune::{El, col, row};

use crate::context::UiCtx;
use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlexJustify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlexAlign {
    #[default]
    Stretch,
    Start,
    Center,
    End,
    Baseline,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlexGap {
    Small,
    Middle,
    Large,
    Px(f32),
}

impl FlexGap {
    pub fn resolve(self, theme: &AntTheme) -> f32 {
        match self {
            Self::Small => theme.padding_xs,
            Self::Middle => theme.padding,
            Self::Large => theme.padding_lg,
            Self::Px(px) => px.max(0.0),
        }
    }
}

/// Flex layout container matching Ant Design `<Flex vertical wrap justify align gap>`.
pub struct Flex {
    key: Option<String>,
    vertical: bool,
    wrap: bool,
    full_width: bool,
    justify: FlexJustify,
    align: FlexAlign,
    gap: Option<FlexGap>,
    children: Vec<El>,
}

impl Flex {
    pub fn new() -> Self {
        Self {
            key: None,
            vertical: false,
            wrap: false,
            full_width: false,
            justify: FlexJustify::Start,
            align: FlexAlign::Stretch,
            gap: None,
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

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Expands the flex container to fill its parent's full width (`.w_full()`).
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    pub fn justify(mut self, justify: FlexJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn align(mut self, align: FlexAlign) -> Self {
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: FlexGap) -> Self {
        self.gap = Some(gap);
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let mut box_el = if self.vertical { col() } else { row() };
        if self.full_width {
            box_el = box_el.w_full().min_w(0.0);
        }
        if let Some(key) = self.key {
            box_el = box_el.key(key);
        }
        if self.wrap {
            box_el = box_el.flex_wrap();
        }
        if let Some(gap) = self.gap {
            box_el = box_el.gap(gap.resolve(theme));
        }
        box_el = match self.justify {
            FlexJustify::Start => box_el.justify_start(),
            FlexJustify::Center => box_el.justify_center(),
            FlexJustify::End => box_el.justify_end(),
            FlexJustify::SpaceBetween => box_el.justify_between(),
            FlexJustify::SpaceAround => box_el.justify_around(),
            FlexJustify::SpaceEvenly => box_el.justify_evenly(),
        };
        box_el = match self.align {
            FlexAlign::Stretch => box_el.items_stretch(),
            FlexAlign::Start => box_el.items_start(),
            FlexAlign::Center => box_el.items_center(),
            FlexAlign::End => box_el.items_end(),
            FlexAlign::Baseline => box_el.items_baseline(),
        };
        box_el.children(self.children)
    }
}

impl Default for Flex {
    fn default() -> Self {
        Self::new()
    }
}
