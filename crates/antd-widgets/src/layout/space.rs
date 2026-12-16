//! Ant Design `Space`, `SpaceCompact`, and `SpaceAddon` (`Layout`).

use rune::{El, col, el, row, text};

use super::flex::{FlexAlign, FlexGap};
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Space`] customisable via [`PartModifiers<SpacePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpacePart {
    Root,
    Item,
    Separator,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpaceDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Evenly spaced horizontal/vertical layout with optional wrap, dual-axis gaps, and divider/separator.
pub struct Space {
    key: Option<String>,
    direction: SpaceDirection,
    size_x: FlexGap,
    size_y: Option<FlexGap>,
    align: FlexAlign,
    wrap: bool,
    split: bool,
    separator_text: Option<String>,
    separator_el: Option<El>,
    children: Vec<El>,
    parts: PartModifiers<SpacePart>,
}

impl Space {
    pub fn new() -> Self {
        Self {
            key: None,
            direction: SpaceDirection::Horizontal,
            size_x: FlexGap::Small,
            size_y: None,
            align: FlexAlign::Center,
            wrap: false,
            split: false,
            separator_text: None,
            separator_el: None,
            children: Vec::new(),
            parts: PartModifiers::default(),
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
        self.size_x = size;
        self.size_y = None;
        self
    }

    /// Sets independent horizontal and vertical gaps (matching Ant Design `size={[h, v]}`).
    pub fn size_xy(mut self, horizontal: FlexGap, vertical: FlexGap) -> Self {
        self.size_x = horizontal;
        self.size_y = Some(vertical);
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

    /// Inserts a text separator between consecutive children (matching Ant Design v6 `separator`).
    pub fn separator_text(mut self, sep: impl Into<String>) -> Self {
        self.separator_text = Some(sep.into());
        self
    }

    /// Inserts a custom element separator between consecutive children (`space/demo/separator.tsx`).
    pub fn separator(mut self, sep: El) -> Self {
        self.separator_el = Some(sep);
        self
    }

    /// Customises semantic sub-parts (`Root`, `Item`, `Separator`).
    pub fn parts(mut self, parts: PartModifiers<SpacePart>) -> Self {
        self.parts = parts;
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
        let gx = self.size_x.resolve(theme);
        let gy = self.size_y.map(|g| g.resolve(theme)).unwrap_or(gx);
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
        container = container.gaps(gy, gx);
        container = match self.align {
            FlexAlign::Stretch => container.items_stretch(),
            FlexAlign::Start => container.items_start(),
            FlexAlign::Center => container.items_center(),
            FlexAlign::End => container.items_end(),
            FlexAlign::Baseline => container.items_baseline(),
        };

        if !self.split && self.separator_text.is_none() && self.separator_el.is_none() {
            let items: Vec<El> = self
                .children
                .into_iter()
                .map(|c| self.parts.apply_part(SpacePart::Item, c, theme))
                .collect();
            let root = self.parts.apply_part(SpacePart::Root, container.children(items), theme);
            return self.parts.apply_root(root, theme);
        }

        let len = self.children.len();
        let mut items = Vec::with_capacity(len * 2);
        for (idx, child) in self.children.into_iter().enumerate() {
            items.push(self.parts.apply_part(SpacePart::Item, child, theme));
            if idx + 1 < len {
                let sep = if let Some(ref sep_el) = self.separator_el {
                    sep_el.clone()
                } else if let Some(ref sep_txt) = self.separator_text {
                    text(sep_txt.clone()).font(theme.font_base()).color(theme.color_text_tertiary)
                } else {
                    match self.direction {
                        SpaceDirection::Horizontal => el().w(1.0).h(14.0).fill(theme.color_split),
                        SpaceDirection::Vertical => el().w_full().h(1.0).fill(theme.color_split),
                    }
                };
                items.push(self.parts.apply_part(SpacePart::Separator, sep, theme));
            }
        }
        let root = self.parts.apply_part(SpacePart::Root, container.children(items), theme);
        self.parts.apply_root(root, theme)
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

    pub fn build(self, _cx: &UiCtx) -> El {
        let mut box_el = if self.vertical { col() } else { row().center_y() };
        if self.block {
            box_el = box_el.w_full();
        }
        if let Some(key) = self.key {
            box_el = box_el.key(key);
        }
        box_el.gap(0.0).children(self.children)
    }

    /// Corner radii `[tl, tr, br, bl]` for item `index` of `total` in a horizontal `SpaceCompact`.
    pub fn horizontal_corners(index: usize, total: usize, radius: f32) -> [f32; 4] {
        let first = index == 0;
        let last = index + 1 >= total;
        match (first, last) {
            (true, true) => [radius; 4],
            (true, false) => [radius, 0.0, 0.0, radius],
            (false, true) => [0.0, radius, radius, 0.0],
            (false, false) => [0.0; 4],
        }
    }

    /// Corner radii `[tl, tr, br, bl]` for item `index` of `total` in a vertical `SpaceCompact`.
    pub fn vertical_corners(index: usize, total: usize, radius: f32) -> [f32; 4] {
        let first = index == 0;
        let last = index + 1 >= total;
        match (first, last) {
            (true, true) => [radius; 4],
            (true, false) => [radius, radius, 0.0, 0.0],
            (false, true) => [0.0, 0.0, radius, radius],
            (false, false) => [0.0; 4],
        }
    }

    /// Collapsed border sides `[top, right, bottom, left]` preventing double seams in a horizontal `SpaceCompact`.
    pub fn horizontal_border_sides(index: usize, _total: usize) -> [f32; 4] {
        if index == 0 {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            [1.0, 1.0, 1.0, 0.0]
        }
    }

    /// Collapsed border sides `[top, right, bottom, left]` preventing double seams in a vertical `SpaceCompact`.
    pub fn vertical_border_sides(index: usize, _total: usize) -> [f32; 4] {
        if index == 0 {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            [0.0, 1.0, 1.0, 1.0]
        }
    }
}

impl Default for SpaceCompact {
    fn default() -> Self {
        Self::new()
    }
}

/// Styled prefix/suffix cell inside `SpaceCompact` (matching Ant Design v5.29 `<Space.Addon>`).
pub struct SpaceAddon {
    key: Option<String>,
    label: String,
    icon: Option<&'static rune::Icon>,
    content: Option<El>,
    size: Option<ComponentSize>,
    corners: Option<[f32; 4]>,
    border_sides: [f32; 4],
}

impl SpaceAddon {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            icon: None,
            content: None,
            size: None,
            corners: None,
            border_sides: [1.0, 1.0, 1.0, 1.0],
        }
    }

    pub fn icon(icon: &'static rune::Icon) -> Self {
        Self {
            icon: Some(icon),
            ..Self::new("")
        }
    }

    pub fn child(content: El) -> Self {
        Self {
            content: Some(content),
            ..Self::new("")
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corners = Some(corners);
        self
    }

    pub fn border_sides(mut self, sides: [f32; 4]) -> Self {
        self.border_sides = sides;
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let sz = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(sz);
        let r = match sz {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        };
        let inner = if let Some(custom) = self.content {
            custom
        } else if let Some(ic) = self.icon {
            rune::icon(ic, 14.0).color(theme.color_text)
        } else {
            text(self.label).font(theme.size_font(sz)).color(theme.color_text)
        };
        let mut cell = row()
            .h(h)
            .px(theme.padding_sm)
            .center()
            .fill(theme.color_fill_alter)
            .border_sides(self.border_sides, theme.color_border)
            .border_layout()
            .corners(self.corners.unwrap_or([r; 4]))
            .child(inner);
        if let Some(key) = self.key {
            cell = cell.key(key);
        }
        cell
    }
}
