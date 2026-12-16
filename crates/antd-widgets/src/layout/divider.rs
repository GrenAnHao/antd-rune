//! Ant Design `Divider` (`Layout`).

use rune::{Color, El, el, row, text};

use crate::context::UiCtx;
use crate::types::ComponentSize;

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

/// Line stroke style matching Ant Design v5.20 `variant` (`solid` | `dashed` | `dotted`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerVariant {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// Horizontal or vertical Ant Design separator line with optional embedded label,
/// `variant` (`Solid`/`Dashed`/`Dotted`), `size`, and `orientation_margin`.
pub struct Divider {
    key: Option<String>,
    direction: DividerDirection,
    orientation: DividerOrientation,
    variant: DividerVariant,
    plain: bool,
    label: Option<String>,
    margin: Option<f32>,
    size: Option<ComponentSize>,
    orientation_margin: Option<f32>,
    color: Option<Color>,
}

impl Divider {
    pub fn new() -> Self {
        Self {
            key: None,
            direction: DividerDirection::Horizontal,
            orientation: DividerOrientation::Center,
            variant: DividerVariant::Solid,
            plain: false,
            label: None,
            margin: None,
            size: None,
            orientation_margin: None,
            color: None,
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

    /// Ant Design v6 canonical alias for title placement (`Left` / `Center` / `Right`).
    pub fn title_placement(mut self, placement: DividerOrientation) -> Self {
        self.orientation = placement;
        self
    }

    /// Explicit pixel margin between the title and the nearest left/right edge (0 removes that side's line).
    pub fn orientation_margin(mut self, px: f32) -> Self {
        self.orientation_margin = Some(px.max(0.0));
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.variant = if dashed {
            DividerVariant::Dashed
        } else {
            DividerVariant::Solid
        };
        self
    }

    /// Sets stroke variant (`Solid`, `Dashed`, or `Dotted` — Ant Design v5.20+).
    pub fn variant(mut self, variant: DividerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Horizontal vertical-margin size (`Small` = 8px, `Middle` = 16px, `Large` = 24px — Ant Design v5.25+).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Custom line stroke color (defaults to `theme.color_split`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let color = self.color.unwrap_or(theme.color_split);
        let apply_stroke = |el_in: El, is_vertical: bool| -> El {
            let sides = if is_vertical {
                [0.0, 0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0, 0.0]
            };
            match self.variant {
                DividerVariant::Solid => el_in.fill(color),
                DividerVariant::Dashed => el_in.border_sides(sides, color).border_dash(4.0, 3.0),
                DividerVariant::Dotted => el_in.border_sides(sides, color).border_dash(1.5, 2.5),
            }
        };

        if self.direction == DividerDirection::Vertical {
            let mut v = apply_stroke(
                el().role("separator")
                    .w(1.0)
                    .h((theme.font_size * 0.9).round().max(12.0))
                    .mx(self.margin.unwrap_or(theme.margin_xs)),
                true,
            );
            if let Some(key) = self.key {
                v = v.key(key);
            }
            return v;
        }

        let my = self.margin.unwrap_or_else(|| match self.size {
            Some(ComponentSize::Small) => theme.margin_xs,
            Some(ComponentSize::Middle) => theme.margin,
            Some(ComponentSize::Large) => theme.margin_lg,
            None => {
                if self.label.is_some() {
                    theme.margin
                } else {
                    theme.margin_lg
                }
            }
        });

        let make_flex_line = |grow: f32| {
            apply_stroke(el().w(0.0).grow(grow).min_w(12.0).h(1.0), false)
        };
        let make_fixed_line = |px: f32| {
            apply_stroke(el().w(px).h(1.0), false)
        };

        let Some(label) = self.label else {
            let mut line = apply_stroke(el().role("separator").w_full().h(1.0).my(my), false);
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
        let pad_left = if self.orientation == DividerOrientation::Left && self.orientation_margin == Some(0.0) {
            0.0
        } else {
            14.0
        };
        let pad_right = if self.orientation == DividerOrientation::Right && self.orientation_margin == Some(0.0) {
            0.0
        } else {
            14.0
        };
        let title = el()
            .w_fit()
            .pl(pad_left)
            .pr(pad_right)
            .center_y()
            .child(text(label).font(style).color(theme.color_text));

        let mut r = row().role("separator").w_full().my(my).center_y();
        match (self.orientation, self.orientation_margin) {
            (DividerOrientation::Left, Some(m)) => {
                if m > 0.0 {
                    r = r.child(make_fixed_line(m));
                }
                r = r.child(title).child(make_flex_line(1.0));
            }
            (DividerOrientation::Right, Some(m)) => {
                r = r.child(make_flex_line(1.0)).child(title);
                if m > 0.0 {
                    r = r.child(make_fixed_line(m));
                }
            }
            (DividerOrientation::Left, None) => {
                r = r.child(make_flex_line(0.05)).child(title).child(make_flex_line(0.95));
            }
            (DividerOrientation::Center, _) => {
                r = r.child(make_flex_line(0.5)).child(title).child(make_flex_line(0.5));
            }
            (DividerOrientation::Right, None) => {
                r = r.child(make_flex_line(0.95)).child(title).child(make_flex_line(0.05));
            }
        }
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
