//! Ant Design v6 `BorderBeam` decorative luminous container (`Other`).

use rune::{Color, El, LoopSpec, col, el};

use crate::context::UiCtx;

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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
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
            .clip_soft(0.0)
            .child(beam)
            .child(inner);
        if let Some(key) = self.key {
            outer = outer.key(key);
        }
        outer
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el, text};

    use super::*;
    use crate::theme::ConfigProvider;

    #[test]
    fn border_beam_respects_theme_motion_via_ui_ctx() {
        fn view(motion: &bool, _: &mut Cx<bool>) -> El {
            let theme = ConfigProvider::new().motion(*motion).resolve();
            let cx = UiCtx::standalone(&theme);
            el().w(240.0).h(120.0).child(
                BorderBeam::new(text("Luminous panel").key("beam-child"))
                    .key("beam-box")
                    .border_width(2.0)
                    .build(&cx),
            )
        }

        let mut rt_static = Runtime::new(false, view, (240.0, 120.0), Env::new(true, 1.0));
        rt_static.frame(0.0);
        assert!(rt_static.elements().iter().any(|e| e.key.as_deref() == Some("beam-box")));
        assert!(!rt_static.frame(0.05), "motion=false BorderBeam must rest at 0 FPS");
    }
}
