//! Ant Design v6 `BorderBeam` decorative luminous container (`Other`).

use rune::{Color, El, LoopSpec, col, el};

use crate::theme::AntTheme;

/// Decorative container rendering an animated luminous gradient beam along its border
/// (Ant Design v6 `BorderBeam`, 6s default orbital sweep).
pub struct BorderBeam {
    key: Option<String>,
    color_from: Option<Color>,
    color_to: Option<Color>,
    border_width: f32,
    duration: f64,
    radius: Option<f32>,
    child: El,
}

impl BorderBeam {
    pub fn new(child: El) -> Self {
        Self {
            key: None,
            color_from: None,
            color_to: None,
            border_width: 1.5,
            duration: 6.0,
            radius: None,
            child,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn colors(mut self, from: Color, to: Color) -> Self {
        self.color_from = Some(from);
        self.color_to = Some(to);
        self
    }

    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = width.max(0.5);
        self
    }

    pub fn duration(mut self, secs: f64) -> Self {
        self.duration = secs.max(0.5);
        self
    }

    pub fn radius(mut self, r: f32) -> Self {
        self.radius = Some(r);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let r = self.radius.unwrap_or(theme.border_radius_lg);
        let c1 = self.color_from.unwrap_or(theme.primary.base);
        let c2 = self.color_to.unwrap_or(theme.primary.hover);
        let inner_r = (r - self.border_width).max(0.0);

        let mut beam = el()
            .pin(Some(-600.0), Some(-600.0), Some(-600.0), Some(-600.0))
            .inert()
            .a11y_hidden()
            .conic_gradient(
                [0.5, 0.5],
                0.0,
                &[
                    (0.0, Color::TRANSPARENT),
                    (0.08, c1),
                    (0.20, c2),
                    (0.30, Color::TRANSPARENT),
                    (1.0, Color::TRANSPARENT),
                ],
            );
        beam = if theme.motion {
            beam.looping(LoopSpec::rotation(self.duration))
        } else {
            beam.rotate(0.6)
        };

        let inner = col()
            .w_full()
            .radius(inner_r)
            .fill(theme.color_bg_container)
            .child(self.child);

        let mut outer = col()
            .w_full()
            .padding(self.border_width)
            .radius(r)
            .fill(theme.color_border_secondary)
            .clip_x()
            .clip_y()
            .child(beam)
            .child(inner);
        if let Some(key) = self.key {
            outer = outer.key(key);
        }
        outer
    }
}
