//! Ant Design `Progress` (`Line`, `Circle`, `Dashboard`, stepped bricks/arcs, gradient stops,
//! success segments, custom `format`, `strokeLinecap`, `gapPlacement`, `percentPosition`).

use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use rune::{Color, Easing, El, LoopSpec, col, el, row, text};

use super::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc};
use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Progress`] customizable via [`PartModifiers<ProgressPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProgressPart {
    Root,
    Rail,
    Fill,
    SuccessFill,
    Steps,
    Info,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressType {
    #[default]
    Line,
    Circle,
    Dashboard,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressStatus {
    #[default]
    Normal,
    Success,
    Exception,
    Active,
}

/// Official `strokeLinecap` style (`round`, `butt`, `square`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressLineCap {
    #[default]
    Round,
    Butt,
    Square,
}

impl ProgressLineCap {
    fn to_arc_cap(self) -> ArcCap {
        match self {
            Self::Round => ArcCap::Round,
            Self::Butt => ArcCap::Butt,
            Self::Square => ArcCap::Square,
        }
    }
}

/// Official v6 `gapPlacement` for `Dashboard` progress (`bottom`, `top`, `start`, `end`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressGapPlacement {
    #[default]
    Bottom,
    Top,
    Start,
    End,
}

/// Official v5.18 `percentPosition.align` for `Line` progress.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressPercentAlign {
    Start,
    Center,
    #[default]
    End,
}

/// Official v5.18 `percentPosition.type` for `Line` progress (`outer` vs `inner`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressPercentType {
    #[default]
    Outer,
    Inner,
}

/// Ant Design `Progress` (`Line`, `Circle`, `Dashboard`, stepped, gradient, segmented, custom format).
pub struct Progress {
    key: Option<String>,
    percent: f32,
    success_percent: Option<f32>,
    success_color: Option<Color>,
    progress_type: ProgressType,
    status: ProgressStatus,
    small: bool,
    stroke_width: Option<f32>,
    line_width: Option<f32>,
    size: f32,
    gap_degree: f32,
    gap_placement: ProgressGapPlacement,
    linecap: ProgressLineCap,
    steps: Option<usize>,
    step_colors: Option<Vec<Color>>,
    segments: Vec<(f32, Color)>,
    show_info: bool,
    stroke_color: Option<Color>,
    stroke_gradient: Option<Vec<(f32, Color)>>,
    rail_color: Option<Color>,
    percent_align: ProgressPercentAlign,
    percent_type: ProgressPercentType,
    formatter: Option<Rc<dyn Fn(f32, Option<f32>) -> String>>,
    parts: PartModifiers<ProgressPart>,
}

impl Progress {
    pub fn new(percent: f32) -> Self {
        let clamped = percent.clamp(0.0, 100.0);
        Self {
            key: None,
            percent: clamped,
            success_percent: None,
            success_color: None,
            progress_type: ProgressType::Line,
            status: if clamped >= 100.0 {
                ProgressStatus::Success
            } else {
                ProgressStatus::Normal
            },
            small: false,
            stroke_width: None,
            line_width: None,
            size: 120.0,
            gap_degree: 75.0,
            gap_placement: ProgressGapPlacement::Bottom,
            linecap: ProgressLineCap::Round,
            steps: None,
            step_colors: None,
            segments: Vec::new(),
            show_info: true,
            stroke_color: None,
            stroke_gradient: None,
            rail_color: None,
            percent_align: ProgressPercentAlign::End,
            percent_type: ProgressPercentType::Outer,
            formatter: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn progress_type(mut self, ty: ProgressType) -> Self { self.progress_type = ty; self }
    pub fn status(mut self, status: ProgressStatus) -> Self { self.status = status; self }
    pub fn small(mut self, small: bool) -> Self { self.small = small; self }
    pub fn component_size(mut self, size: ComponentSize) -> Self {
        self.small = size == ComponentSize::Small;
        self
    }
    pub fn stroke_width(mut self, w: f32) -> Self { self.stroke_width = Some(w.max(2.0)); self }
    /// Explicit `[width, stroke_height]` dimensions for horizontal line progress (`progress/demo/size.tsx`).
    pub fn line_size(mut self, width: f32, height: f32) -> Self {
        self.line_width = Some(width.max(40.0));
        self.stroke_width = Some(height.max(2.0));
        self
    }
    pub fn size(mut self, sz: f32) -> Self { self.size = sz.max(20.0); self }
    pub fn gap_degree(mut self, deg: f32) -> Self { self.gap_degree = deg.clamp(0.0, 295.0); self }
    pub fn gap_placement(mut self, place: ProgressGapPlacement) -> Self { self.gap_placement = place; self }
    pub fn stroke_linecap(mut self, cap: ProgressLineCap) -> Self { self.linecap = cap; self }
    pub fn steps(mut self, steps: usize) -> Self { self.steps = Some(steps.clamp(2, 24)); self }
    pub fn step_colors(mut self, colors: Vec<Color>) -> Self { self.step_colors = Some(colors); self }
    /// Multi-color segment pairs `(percent_0_to_100, Color)` layered across the progress bar.
    pub fn segments(mut self, segments: Vec<(f32, Color)>) -> Self { self.segments = segments; self }
    pub fn show_info(mut self, show: bool) -> Self { self.show_info = show; self }
    pub fn stroke_color(mut self, c: Color) -> Self { self.stroke_color = Some(c); self }
    pub fn stroke_gradient(mut self, from: Color, to: Color) -> Self {
        self.stroke_gradient = Some(vec![(0.0, from), (1.0, to)]);
        self
    }
    pub fn stroke_gradient_stops(mut self, stops: Vec<(f32, Color)>) -> Self {
        if stops.len() >= 2 {
            self.stroke_gradient = Some(stops);
        }
        self
    }
    pub fn rail_color(mut self, c: Color) -> Self { self.rail_color = Some(c); self }
    pub fn trail_color(mut self, c: Color) -> Self { self.rail_color = Some(c); self }
    pub fn success_percent(mut self, pct: f32) -> Self { self.success_percent = Some(pct.clamp(0.0, 100.0)); self }
    pub fn success_color(mut self, c: Color) -> Self { self.success_color = Some(c); self }
    pub fn percent_position(mut self, align: ProgressPercentAlign, kind: ProgressPercentType) -> Self {
        self.percent_align = align;
        self.percent_type = kind;
        self
    }
    /// Alias for [`Self::percent_position`].
    pub fn info_position(self, align: ProgressPercentAlign, kind: ProgressPercentType) -> Self {
        self.percent_position(align, kind)
    }
    pub fn parts(mut self, parts: PartModifiers<ProgressPart>) -> Self {
        self.parts = parts;
        self
    }
    pub fn map_part(mut self, part: ProgressPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }
    pub fn format(mut self, text_str: impl Into<String>) -> Self {
        let s = text_str.into();
        self.formatter = Some(Rc::new(move |_, _| s.clone()));
        self
    }
    pub fn format_fn(mut self, f: impl Fn(f32, Option<f32>) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let effective_status = if self.status == ProgressStatus::Exception {
            ProgressStatus::Exception
        } else if self.percent >= 100.0 || self.status == ProgressStatus::Success {
            ProgressStatus::Success
        } else {
            self.status
        };
        let active_c = self.stroke_color.unwrap_or(match effective_status {
            ProgressStatus::Success => theme.success.base,
            ProgressStatus::Exception => theme.error.base,
            ProgressStatus::Normal | ProgressStatus::Active => theme.primary.base,
        });
        let success_c = self.success_color.unwrap_or(theme.success.base);
        let trail_c = self.rail_color.unwrap_or(theme.color_fill_secondary);
        let custom_label = self.formatter.as_ref().map(|f| f(self.percent, self.success_percent));

        if self.progress_type == ProgressType::Line {
            return self.build_line(cx, effective_status, active_c, success_c, trail_c, custom_label);
        }
        self.build_circular(cx, effective_status, active_c, success_c, trail_c, custom_label)
    }

    fn build_line(
        self,
        cx: &UiCtx,
        effective_status: ProgressStatus,
        active_c: Color,
        success_c: Color,
        trail_c: Color,
        custom_label: Option<String>,
    ) -> El {
        let theme = cx.theme();
        let is_inner = self.percent_type == ProgressPercentType::Inner && self.show_info;
        let h = self.stroke_width.unwrap_or(if is_inner {
            20.0
        } else if self.small {
            6.0
        } else {
            8.0
        });
        let r = if self.linecap == ProgressLineCap::Round { h * 0.5 } else { 0.0 };
        let frac = (self.percent / 100.0).clamp(0.0, 1.0);
        let label_str = custom_label.clone().unwrap_or_else(|| format!("{:.0}%", self.percent));

        let track = if let Some(n_steps) = self.steps {
            let filled = ((frac * n_steps as f32).round() as usize).min(n_steps);
            let step_r = match self.linecap {
                ProgressLineCap::Round => (h * 0.4).min(3.0),
                ProgressLineCap::Butt | ProgressLineCap::Square => 0.0,
            };
            let mut bricks = row().grow(1.0).min_w(0.0).gap(2.0);
            for i in 0..n_steps {
                let c = if i < filled {
                    self.step_colors
                        .as_ref()
                        .and_then(|v| v.get(i).copied())
                        .unwrap_or(active_c)
                } else {
                    trail_c
                };
                bricks = bricks.child(el().grow(1.0).min_w(2.0).h(h).radius(step_r).fill(c));
            }
            self.parts.apply_part(ProgressPart::Steps, bricks, theme)
        } else {
            let mut fill_bar = el().w_frac(frac).h(h).radius(r).clip_soft(0.0);
            if let Some(ref stops) = self.stroke_gradient {
                fill_bar = fill_bar.linear_gradient(std::f32::consts::FRAC_PI_2, stops);
            } else {
                fill_bar = fill_bar.fill(active_c);
            }
            if effective_status == ProgressStatus::Active && frac > 0.0 && theme.motion {
                let shimmer = el()
                    .w_full()
                    .h_full()
                    .linear_gradient(
                        std::f32::consts::FRAC_PI_2,
                        &[
                            (0.0, Color::WHITE.alpha(0.0)),
                            (0.5, Color::WHITE.alpha(0.45)),
                            (1.0, Color::WHITE.alpha(0.0)),
                        ],
                    )
                    .looping(
                        LoopSpec::slide(2.4, [-1.0, 0.0], [1.0, 0.0])
                            .easing(Easing::cubic(0.23, 1.0, 0.32, 1.0)),
                    );
                fill_bar = fill_bar.child(shimmer);
            }
            if is_inner && frac > 0.08 {
                let mut inner_row = row().pin(Some(6.0), Some(0.0), Some(6.0), Some(0.0)).center_y();
                inner_row = match self.percent_align {
                    ProgressPercentAlign::Start => inner_row.justify_start(),
                    ProgressPercentAlign::Center => inner_row.justify_center(),
                    ProgressPercentAlign::End => inner_row.justify_end(),
                };
                fill_bar = fill_bar.child(
                    inner_row.child(text(label_str.clone()).font(theme.font_sm()).color(theme.color_text_light_solid)),
                );
            }
            let fill_bar = self.parts.apply_part(ProgressPart::Fill, fill_bar, theme);

            let mut rail = el()
                .grow(1.0)
                .min_w(60.0)
                .h(h)
                .radius(r)
                .fill(trail_c)
                .clip_soft(0.0)
                .child(fill_bar);

            if !self.segments.is_empty() {
                for &(seg_pct, seg_color) in self.segments.iter().rev() {
                    let sf = (seg_pct / 100.0).clamp(0.0, 1.0);
                    if sf > 0.0 {
                        rail = rail.child(
                            el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                                .w_frac(sf)
                                .h(h)
                                .radius(r)
                                .fill(seg_color),
                        );
                    }
                }
            }
            if let Some(sp) = self.success_percent {
                let sf = (sp / 100.0).clamp(0.0, 1.0);
                if sf > 0.0 {
                    let succ_bar = self.parts.apply_part(
                        ProgressPart::SuccessFill,
                        el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                            .w_frac(sf)
                            .h(h)
                            .radius(r)
                            .fill(success_c),
                        theme,
                    );
                    rail = rail.child(succ_bar);
                }
            }
            self.parts.apply_part(ProgressPart::Rail, rail, theme)
        };

        let wrap_root = |mut out: El| {
            if let Some(lw) = self.line_width {
                out = out.w(lw);
            }
            if let Some(key) = self.key {
                out = out.key(key);
            }
            let r = self.parts.apply_part(ProgressPart::Root, out, theme);
            self.parts.apply_root(r, theme)
        };

        if !self.show_info || is_inner {
            return wrap_root(row().role("progressbar").w_full().center_y().child(track));
        }

        let ic_sz = if self.small { 12.0 } else { 14.0 };
        let info = if let Some(lbl) = custom_label {
            text(lbl)
                .font(if self.small { theme.font_sm() } else { theme.font_base() })
                .color(theme.color_text)
        } else {
            match effective_status {
                ProgressStatus::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
                    .size(ic_sz)
                    .color(theme.success.base)
                    .build(cx),
                ProgressStatus::Exception => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                    .size(ic_sz)
                    .color(theme.error.base)
                    .build(cx),
                _ => text(label_str)
                    .font(if self.small { theme.font_sm() } else { theme.font_base() })
                    .color(theme.color_text),
            }
        };
        let info = self.parts.apply_part(ProgressPart::Info, info, theme);

        let out = match self.percent_align {
            ProgressPercentAlign::Start => row().role("progressbar").w_full().center_y().gap(8.0).child(info).child(track),
            ProgressPercentAlign::Center => col()
                .role("progressbar")
                .w_full()
                .gap(4.0)
                .items_center()
                .child(track.w_full())
                .child(info),
            ProgressPercentAlign::End => row().role("progressbar").w_full().center_y().gap(8.0).child(track).child(info),
        };
        wrap_root(out)
    }

    fn build_circular(
        self,
        cx: &UiCtx,
        effective_status: ProgressStatus,
        active_c: Color,
        success_c: Color,
        trail_c: Color,
        custom_label: Option<String>,
    ) -> El {
        let theme = cx.theme();
        let sz = self.size;
        let sw = self.stroke_width.unwrap_or((sz * 0.065).clamp(3.0, 10.0));
        let is_dash = self.progress_type == ProgressType::Dashboard;
        let frac = (self.percent / 100.0).clamp(0.0, 1.0);
        let succ_frac = self.success_percent.map(|s| (s / 100.0).clamp(0.0, 1.0));
        let gap = if is_dash { self.gap_degree } else { 0.0 };
        let start_rad: f32 = if is_dash {
            let center_gap = match self.gap_placement {
                ProgressGapPlacement::Bottom => FRAC_PI_2,
                ProgressGapPlacement::Top => -FRAC_PI_2,
                ProgressGapPlacement::Start => std::f32::consts::PI,
                ProgressGapPlacement::End => 0.0,
            };
            center_gap + gap.to_radians() * 0.5
        } else {
            -FRAC_PI_2
        };
        let sweep_rad: f32 = TAU - gap.to_radians();

        let arc_canvas = build_circular_arc(CircularArcSpec {
            size: sz,
            stroke_width: sw,
            start_rad,
            sweep_rad,
            frac,
            success_frac: succ_frac,
            cap: self.linecap.to_arc_cap(),
            steps: self.steps,
            trail_color: trail_c,
            active_color: active_c,
            success_color: success_c,
            gradient_stops: self.stroke_gradient,
        });

        let center_info = if let Some(lbl) = custom_label {
            text(lbl)
                .font(rune::TextStyle::new((sz * 0.14 + 4.0).clamp(11.0, 24.0), 500.0))
                .color(theme.color_text)
        } else {
            match effective_status {
                ProgressStatus::Success => AntIcon::new(&crate::icons::CHECK)
                    .size(sz * 0.28)
                    .color(theme.success.base)
                    .build(cx),
                ProgressStatus::Exception => AntIcon::new(&crate::icons::CLOSE)
                    .size(sz * 0.28)
                    .color(theme.error.base)
                    .build(cx),
                _ => text(format!("{:.0}%", self.percent))
                    .font(rune::TextStyle::new((sz * 0.15 + 6.0).clamp(12.0, 28.0), 600.0))
                    .color(theme.color_text),
            }
        };

        let mut wrap = el().role("progressbar").w(sz).h(sz).center().child(arc_canvas);
        if self.show_info && sz >= 32.0 {
            wrap = wrap.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(center_info));
        }
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        wrap
    }
}
