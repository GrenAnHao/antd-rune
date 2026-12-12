//! Ant Design `Divider` (`Layout`).

use rune::{El, el, row, text};

use crate::theme::AntTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerOrientation {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Horizontal or vertical Ant Design separator line with optional embedded label.
pub struct Divider {
    key: Option<String>,
    direction: DividerDirection,
    orientation: DividerOrientation,
    dashed: bool,
    plain: bool,
    label: Option<String>,
    margin: Option<f32>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            key: None,
            direction: DividerDirection::Horizontal,
            orientation: DividerOrientation::Center,
            dashed: false,
            plain: false,
            label: None,
            margin: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            direction: DividerDirection::Vertical,
            ..Self::new()
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn text(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    pub fn margin(mut self, m: f32) -> Self {
        self.margin = Some(m);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let color = theme.color_split;
        if self.direction == DividerDirection::Vertical {
            let mut v = el().w(1.0).h(14.0).mx(self.margin.unwrap_or(8.0)).fill(color);
            if let Some(key) = self.key {
                v = v.key(key);
            }
            return v;
        }

        let my = self.margin.unwrap_or(theme.margin_md);
        let make_line = |grow: f32| {
            let line = el().w(0.0).grow(grow).min_w(12.0).h(1.0);
            if self.dashed {
                line.border_sides([1.0, 0.0, 0.0, 0.0], color).border_dash(4.0, 3.0)
            } else {
                line.fill(color)
            }
        };

        let Some(label) = self.label else {
            let mut line = if self.dashed {
                el().w_full().h(1.0).my(my).border_sides([1.0, 0.0, 0.0, 0.0], color).border_dash(4.0, 3.0)
            } else {
                el().w_full().h(1.0).my(my).fill(color)
            };
            if let Some(key) = self.key {
                line = line.key(key);
            }
            return line;
        };

        // Official Ant Design `Divider` text tokens (`components/divider/style/index.ts`):
        // - `textPaddingInline: 1em` (`14px`)
        // - `orientationMargin: 0.05` (`5%` / `95%` for Left / Right, `50%` / `50%` for Center)
        let style = if self.plain {
            theme.font_base()
        } else {
            rune::TextStyle::new(theme.font_size_lg, 500.0).lh(theme.line_height_lg)
        };
        let title = el()
            .w_fit()
            .px(14.0)
            .center_y()
            .child(text(label).font(style).color(theme.color_text));
        let (left_line, right_line) = match self.orientation {
            DividerOrientation::Left => (make_line(0.05), make_line(0.95)),
            DividerOrientation::Center => (make_line(0.5), make_line(0.5)),
            DividerOrientation::Right => (make_line(0.95), make_line(0.05)),
        };
        let mut r = row()
            .w_full()
            .my(my)
            .center_y()
            .child(left_line)
            .child(title)
            .child(right_line);
        if let Some(key) = self.key {
            r = r.key(key);
        }
        r
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}
