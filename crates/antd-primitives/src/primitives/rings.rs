//! Anti-aliased even-parity borderless circular rings (`ConcentricRing`) and 4x RGSS WGSL
//! circular arc progress primitive (`CircularArc`).

use std::f32::consts::{FRAC_PI_2, TAU};

use rune::{Color, El, el};

use crate::context::UiCtx;
use crate::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc};
use antd_tokens::theme::AntTheme;
use antd_tokens::types::alpha_over;

/// Anti-aliased circular ring built from two borderless even-parity concentric disks (`outer`
/// filled with the ring stroke color, `inner` filled with the enclosing surface token).
///
/// Using concentric borderless disks avoids Rune's thin circular border aliasing (`border_over`).
pub struct ConcentricRing {
    key: Option<String>,
    outer_size: f32,
    inner_size: Option<f32>,
    thickness: f32,
    outer_color: Color,
    inner_color: Color,
    group_outer_color: Option<Color>,
    group_scale: Option<f32>,
    center_dot: Option<(f32, Color)>,
    child: Option<El>,
}

impl ConcentricRing {
    /// Creates an even-parity borderless concentric ring with `outer_size` diameter and
    /// `thickness` ring stroke width (`inner_size = outer_size - 2 * thickness`).
    pub fn new(
        outer_size: f32,
        thickness: f32,
        outer_color: Color,
        inner_color: Color,
    ) -> Self {
        Self {
            key: None,
            outer_size: outer_size.max(2.0),
            inner_size: None,
            thickness: thickness.max(0.5),
            outer_color,
            inner_color,
            group_outer_color: None,
            group_scale: None,
            center_dot: None,
            child: None,
        }
    }

    /// Creates a concentric ring with explicit `outer_size` and `inner_size` disk diameters.
    pub fn with_inner_size(
        outer_size: f32,
        inner_size: f32,
        outer_color: Color,
        inner_color: Color,
    ) -> Self {
        let outer = outer_size.max(2.0);
        let inner = inner_size.clamp(1.0, (outer - 1.0).max(1.0));
        Self {
            key: None,
            outer_size: outer,
            inner_size: Some(inner),
            thickness: ((outer - inner) * 0.5).max(0.5),
            outer_color,
            inner_color,
            group_outer_color: None,
            group_scale: None,
            center_dot: None,
            child: None,
        }
    }

    /// Attaches an element key onto the outer disk (the inner disk derives `"{key}/inner"` when keyed).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the outer ring color.
    pub fn outer_color(mut self, color: Color) -> Self {
        self.outer_color = color;
        self
    }

    /// Sets the inner disk fill color directly.
    pub fn inner_color(mut self, color: Color) -> Self {
        self.inner_color = color;
        self
    }

    /// Alpha-composites a potentially translucent `fg` fill over `enclosing_surface` in straight
    /// sRGB space so outer ring pixels never bleed through the inner disk.
    pub fn inner_over(mut self, fg: Color, enclosing_surface: Color) -> Self {
        self.inner_color = alpha_over(fg, enclosing_surface);
        self
    }

    /// Sets `.group_fill(...)` on the outer ring when inside a `.hover_group*()` container.
    pub fn group_outer_color(mut self, color: Color) -> Self {
        self.group_outer_color = Some(color);
        self
    }

    /// Sets `.group_scale(...)` on the outer ring when inside a `.hover_group*()` container.
    pub fn group_scale(mut self, scale: f32) -> Self {
        self.group_scale = Some(scale);
        self
    }

    /// Places a centered borderless dot inside the inner disk (e.g., disabled checked `Radio`).
    pub fn center_dot(mut self, diameter: f32, color: Color) -> Self {
        self.center_dot = Some((diameter.max(1.0), color));
        self
    }

    /// Places an arbitrary element centered inside the inner disk.
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Returns the resolved outer disk diameter in logical points.
    pub fn outer_diameter(&self) -> f32 {
        self.outer_size
    }

    /// Returns the resolved inner disk diameter in logical points (`outer - 2 * thickness`).
    pub fn inner_diameter(&self) -> f32 {
        self.inner_size
            .unwrap_or_else(|| (self.outer_size - self.thickness * 2.0).max(1.0))
    }

    /// Builds the borderless concentric ring element.
    pub fn build(self) -> El {
        let outer_sz = self.outer_diameter();
        let inner_sz = self.inner_diameter();

        let mut inner = el()
            .w(inner_sz)
            .h(inner_sz)
            .radius(inner_sz * 0.5)
            .fill(self.inner_color)
            .center();
        if let Some(ref k) = self.key {
            inner = inner.key(format!("{k}/inner"));
        }
        if let Some((dot_sz, dot_color)) = self.center_dot {
            let dot_sz = dot_sz.min(inner_sz);
            let mut dot = el()
                .w(dot_sz)
                .h(dot_sz)
                .radius(dot_sz * 0.5)
                .fill(dot_color);
            if let Some(ref k) = self.key {
                dot = dot.key(format!("{k}/dot"));
            }
            inner = inner.child(dot);
        }
        if let Some(child) = self.child {
            inner = inner.child(child);
        }

        let mut outer = el()
            .w(outer_sz)
            .h(outer_sz)
            .radius(outer_sz * 0.5)
            .fill(self.outer_color)
            .center()
            .child(inner);
        if let Some(k) = self.key {
            outer = outer.key(k);
        }
        if let Some(gc) = self.group_outer_color {
            outer = outer.group_fill(gc);
        }
        if let Some(gs) = self.group_scale {
            outer = outer.group_scale(gs);
        }
        outer
    }
}

/// Stroke cap shape for [`CircularArc`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CircularArcCap {
    #[default]
    Round,
    Butt,
    Square,
}

impl CircularArcCap {
    fn to_internal(self) -> ArcCap {
        match self {
            Self::Round => ArcCap::Round,
            Self::Butt => ArcCap::Butt,
            Self::Square => ArcCap::Square,
        }
    }
}

/// Public safe builder wrapping `antd-rune`'s analytic 4x RGSS WGSL `sd_arc` circular arc
/// shader (`clock = false`, zero polyline facet notches, 0-FPS static idle).
pub struct CircularArc {
    key: Option<String>,
    size: f32,
    stroke_width: f32,
    start_rad: f32,
    sweep_rad: f32,
    frac: f32,
    success_frac: Option<f32>,
    cap: CircularArcCap,
    steps: Option<usize>,
    trail_color: Option<Color>,
    active_color: Option<Color>,
    success_color: Option<Color>,
    gradient_stops: Option<Vec<(f32, Color)>>,
}

impl CircularArc {
    /// Creates a new [`CircularArc`] with diameter `size` (logical points) and progress `frac` (`0.0..=1.0`).
    pub fn new(size: f32, frac: f32) -> Self {
        Self {
            key: None,
            size: size.max(8.0),
            stroke_width: 6.0,
            start_rad: -FRAC_PI_2,
            sweep_rad: TAU,
            frac: if frac.is_finite() { frac.clamp(0.0, 1.0) } else { 0.0 },
            success_frac: None,
            cap: CircularArcCap::Round,
            steps: None,
            trail_color: None,
            active_color: None,
            success_color: None,
            gradient_stops: None,
        }
    }

    /// Attaches an element key onto the rendered shader box.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets ring stroke width in logical points.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width.max(1.0);
        self
    }

    /// Sets arc start angle in radians (defaults to `-FRAC_PI_2`, 12 o'clock).
    pub fn start_rad(mut self, rad: f32) -> Self {
        if rad.is_finite() {
            self.start_rad = rad;
        }
        self
    }

    /// Sets total arc sweep angle in radians (defaults to `TAU`, full circle).
    pub fn sweep_rad(mut self, rad: f32) -> Self {
        if rad.is_finite() {
            self.sweep_rad = rad.clamp(0.01, TAU);
        }
        self
    }

    /// Configures a dashboard-style bottom gap (`gap_deg` in `0.0..=295.0`).
    pub fn dashboard_gap_deg(mut self, gap_deg: f32) -> Self {
        let gap_rad = gap_deg.clamp(0.0, 295.0).to_radians();
        self.sweep_rad = (TAU - gap_rad).max(0.05);
        self.start_rad = FRAC_PI_2 + gap_rad * 0.5;
        self
    }

    /// Sets an overlaid success segment fraction (`0.0..=1.0`).
    pub fn success_frac(mut self, frac: Option<f32>) -> Self {
        self.success_frac = frac.map(|f| if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 });
        self
    }

    /// Sets the stroke cap style (`Round`, `Butt`, `Square`).
    pub fn cap(mut self, cap: CircularArcCap) -> Self {
        self.cap = cap;
        self
    }

    /// Splits the arc into discrete stepped segments (`>= 2` enables segmented mode).
    pub fn steps(mut self, steps: Option<usize>) -> Self {
        self.steps = steps.filter(|&n| n >= 2);
        self
    }

    /// Sets the unfilled trail track color (defaults to `theme.color_fill_secondary`).
    pub fn trail_color(mut self, color: Color) -> Self {
        self.trail_color = Some(color);
        self
    }

    /// Sets the active progress color (defaults to `theme.primary.base`).
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Sets the success overlay segment color (defaults to `theme.success.base`).
    pub fn success_color(mut self, color: Color) -> Self {
        self.success_color = Some(color);
        self
    }

    /// Sets linear-sRGB gradient stops along the active arc (`2..=6` stops recommended).
    pub fn gradient_stops(mut self, stops: Vec<(f32, Color)>) -> Self {
        if stops.len() >= 2 {
            self.gradient_stops = Some(stops);
        }
        self
    }

    /// Builds the 4x RGSS WGSL circular arc element (`clock = false`) styled from `theme`.
    pub fn build(self, theme: &AntTheme) -> El {
        let mut el = build_circular_arc(CircularArcSpec {
            size: self.size,
            stroke_width: self.stroke_width,
            start_rad: self.start_rad,
            sweep_rad: self.sweep_rad,
            frac: self.frac,
            success_frac: self.success_frac,
            cap: self.cap.to_internal(),
            steps: self.steps,
            trail_color: self.trail_color.unwrap_or(theme.color_fill_secondary),
            active_color: self.active_color.unwrap_or(theme.primary.base),
            success_color: self.success_color.unwrap_or(theme.success.base),
            gradient_stops: self.gradient_stops,
        });
        if let Some(k) = self.key {
            el = el.key(k);
        }
        el
    }

    /// Builds the circular arc using [`UiCtx::theme`].
    pub fn build_ctx(self, cx: &UiCtx) -> El {
        self.build(cx.theme())
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use crate::app_root::{AntApp, configure_cx};
    use antd_tokens::theme::ConfigProvider;
    use antd_tokens::types::hex;

    fn make_test_ring() -> ConcentricRing {
        let theme = AntTheme::light();
        ConcentricRing::new(16.0, 2.0, theme.primary.base, theme.color_bg_elevated)
            .key("ring-handle")
            .inner_over(Color::WHITE.alpha(0.5), theme.color_bg_container)
            .center_dot(6.0, theme.primary.base)
    }

    fn ring_view(_: &(), _: &mut Cx<()>) -> El {
        col().padding(8.0).child(make_test_ring().build())
    }

    #[test]
    fn concentric_ring_uses_borderless_even_parity_disks_and_alpha_over() {
        let ring = make_test_ring();

        assert_eq!(ring.outer_diameter(), 16.0);
        assert_eq!(ring.inner_diameter(), 12.0);
        assert_eq!(
            (ring.outer_diameter() - ring.inner_diameter()).round() as i32 % 2,
            0
        );

        let mut rt = Runtime::new((), ring_view, (100.0, 100.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let outer = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ring-handle"))
            .expect("outer disk");
        let inner = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ring-handle/inner"))
            .expect("inner disk");
        let dot = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ring-handle/dot"))
            .expect("center dot");

        assert_eq!(outer.rect[2], 16.0);
        assert_eq!(inner.rect[2], 12.0);
        assert_eq!(dot.rect[2], 6.0);
        assert!(outer.border_color.is_none(), "ConcentricRing must never use .border()");
        assert!(inner.border_color.is_none(), "ConcentricRing inner disk must never use .border()");
    }

    #[test]
    fn circular_arc_wrapper_renders_with_zero_fps_static_idle() {
        fn view(_: &(), cx: &mut Cx<()>) -> El {
            let theme = ConfigProvider::new().resolve();
            configure_cx(cx, &theme);
            let arc1 = CircularArc::new(48.0, 0.65)
                .key("arc-full")
                .stroke_width(4.0)
                .cap(CircularArcCap::Round)
                .build(&theme);
            let arc2 = CircularArc::new(64.0, 0.75)
                .key("arc-dash")
                .dashboard_gap_deg(75.0)
                .cap(CircularArcCap::Square)
                .steps(Some(6))
                .gradient_stops(vec![(0.0, hex(0x108EE9)), (1.0, hex(0x87D068))])
                .build(&theme);
            let ui_cx = UiCtx::standalone(&theme);
            AntApp::new(col().padding(16.0).gap(12.0).child(arc1).child(arc2)).build(&ui_cx)
        }

        let mut rt = Runtime::new((), view, (240.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let animating = rt.frame(0.016);
        assert!(!animating, "Static CircularArc must remain 0-FPS idle (clock = false)");

        let a1 = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("arc-full"))
            .expect("arc-full mounted");
        let a2 = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("arc-dash"))
            .expect("arc-dash mounted");
        assert_eq!((a1.rect[2], a1.rect[3]), (48.0, 48.0));
        assert_eq!((a2.rect[2], a2.rect[3]), (64.0, 64.0));
    }
}
