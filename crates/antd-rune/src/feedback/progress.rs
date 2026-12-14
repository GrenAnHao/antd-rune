//! Ant Design `Progress` (`Line`, `Circle`, `Dashboard`, stepped bricks/arcs, gradient stops,
//! success segments, custom `format`, `strokeLinecap`, `gapPlacement`, `percentPosition`).

use std::rc::Rc;

use rune::{Color, Easing, El, LineCap, LoopSpec, Shape, canvas_with, col, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, mix};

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
    fn to_rune(self) -> LineCap {
        match self {
            Self::Round => LineCap::Round,
            Self::Butt => LineCap::Butt,
            Self::Square => LineCap::Square,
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
    size: f32,
    gap_degree: f32,
    gap_placement: ProgressGapPlacement,
    linecap: ProgressLineCap,
    steps: Option<usize>,
    step_colors: Option<Vec<Color>>,
    show_info: bool,
    stroke_color: Option<Color>,
    stroke_gradient: Option<Vec<(f32, Color)>>,
    rail_color: Option<Color>,
    percent_align: ProgressPercentAlign,
    percent_type: ProgressPercentType,
    formatter: Option<Rc<dyn Fn(f32, Option<f32>) -> String>>,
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
            size: 120.0,
            gap_degree: 75.0,
            gap_placement: ProgressGapPlacement::Bottom,
            linecap: ProgressLineCap::Round,
            steps: None,
            step_colors: None,
            show_info: true,
            stroke_color: None,
            stroke_gradient: None,
            rail_color: None,
            percent_align: ProgressPercentAlign::End,
            percent_type: ProgressPercentType::Outer,
            formatter: None,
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
    pub fn size(mut self, sz: f32) -> Self { self.size = sz.max(20.0); self }
    pub fn gap_degree(mut self, deg: f32) -> Self { self.gap_degree = deg.clamp(0.0, 295.0); self }
    pub fn gap_placement(mut self, place: ProgressGapPlacement) -> Self { self.gap_placement = place; self }
    pub fn stroke_linecap(mut self, cap: ProgressLineCap) -> Self { self.linecap = cap; self }
    pub fn steps(mut self, steps: usize) -> Self { self.steps = Some(steps.clamp(2, 24)); self }
    pub fn step_colors(mut self, colors: Vec<Color>) -> Self { self.step_colors = Some(colors); self }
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
    pub fn format(mut self, text_str: impl Into<String>) -> Self {
        let s = text_str.into();
        self.formatter = Some(Rc::new(move |_, _| s.clone()));
        self
    }
    pub fn format_fn(mut self, f: impl Fn(f32, Option<f32>) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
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
            return self.build_line(theme, effective_status, active_c, success_c, trail_c, custom_label);
        }
        self.build_circular(theme, effective_status, active_c, success_c, trail_c, custom_label)
    }

    fn build_line(
        self,
        theme: &AntTheme,
        effective_status: ProgressStatus,
        active_c: Color,
        success_c: Color,
        trail_c: Color,
        custom_label: Option<String>,
    ) -> El {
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
                bricks = bricks.child(el().grow(1.0).min_w(2.0).h(h).radius(1.0).fill(c));
            }
            bricks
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

            let mut rail = el()
                .grow(1.0)
                .min_w(60.0)
                .h(h)
                .radius(r)
                .fill(trail_c)
                .clip_soft(0.0)
                .child(fill_bar);

            if let Some(sp) = self.success_percent {
                let sf = (sp / 100.0).clamp(0.0, 1.0);
                if sf > 0.0 {
                    rail = rail.child(
                        el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                            .w_frac(sf)
                            .h(h)
                            .radius(r)
                            .fill(success_c),
                    );
                }
            }
            rail
        };

        if !self.show_info || is_inner {
            let mut out = row().role("progressbar").w_full().center_y().child(track);
            if let Some(key) = self.key {
                out = out.key(key);
            }
            return out;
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
                    .build(theme),
                ProgressStatus::Exception => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                    .size(ic_sz)
                    .color(theme.error.base)
                    .build(theme),
                _ => text(label_str)
                    .font(if self.small { theme.font_sm() } else { theme.font_base() })
                    .color(theme.color_text),
            }
        };

        let mut out = match self.percent_align {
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
        if let Some(key) = self.key {
            out = out.key(key);
        }
        out
    }

    fn build_circular(
        self,
        theme: &AntTheme,
        effective_status: ProgressStatus,
        active_c: Color,
        success_c: Color,
        trail_c: Color,
        custom_label: Option<String>,
    ) -> El {
        let sz = self.size;
        let sw = self.stroke_width.unwrap_or((sz * 0.065).clamp(3.0, 10.0));
        let is_dash = self.progress_type == ProgressType::Dashboard;
        let frac = (self.percent / 100.0).clamp(0.0, 1.0);
        let succ_frac = self.success_percent.map(|s| (s / 100.0).clamp(0.0, 1.0));
        let gap = if is_dash { self.gap_degree } else { 0.0 };
        let start_deg: f32 = if is_dash {
            let center_gap = match self.gap_placement {
                ProgressGapPlacement::Bottom => 90.0,
                ProgressGapPlacement::Top => -90.0,
                ProgressGapPlacement::Start => 180.0,
                ProgressGapPlacement::End => 0.0,
            };
            center_gap + gap * 0.5
        } else {
            -90.0
        };
        let sweep_deg: f32 = 360.0 - gap;
        let cap = self.linecap.to_rune();
        let grad_stops = self.stroke_gradient;
        let steps_opt = self.steps;

        let arc_canvas = canvas_with(move |box_sz, _| {
            let cx = box_sz[0] * 0.5;
            let cy = box_sz[1] * 0.5;
            let rad = (cx.min(cy) - sw * 0.5 - 1.0).max(4.0);
            let arc_range = |f0: f32, f1: f32, segs: usize| -> Vec<[f32; 2]> {
                let n = segs.max(2);
                (0..=n)
                    .map(|i| {
                        let t = f0 + (f1 - f0) * (i as f32 / n as f32);
                        let a = (start_deg + sweep_deg * t).to_radians();
                        [cx + rad * a.cos(), cy + rad * a.sin()]
                    })
                    .collect()
            };

            let mut shape = Shape::new();
            if let Some(n_steps) = steps_opt {
                let filled = ((frac * n_steps as f32).round() as usize).min(n_steps);
                let gap_frac = (4.0 / sweep_deg).min(0.45 / n_steps as f32);
                let step_span = 1.0 / n_steps as f32;
                for i in 0..n_steps {
                    let f0 = i as f32 * step_span + gap_frac * 0.5;
                    let f1 = ((i + 1) as f32 * step_span - gap_frac * 0.5).max(f0 + 0.005);
                    let c = if i < filled {
                        grad_stops
                            .as_ref()
                            .map(|st| sample_stops(st, (i as f32 + 0.5) / n_steps as f32))
                            .unwrap_or(active_c)
                    } else {
                        trail_c
                    };
                    shape = shape.stroke_with(arc_range(f0, f1, 8), false, sw, LineCap::Butt, c);
                }
                return shape;
            }

            shape = shape.stroke_with(arc_range(0.0, 1.0, 56), false, sw, cap, trail_c);
            if frac > 0.005 {
                if let Some(ref stops) = grad_stops {
                    let sub = ((frac * 36.0).ceil() as usize).max(6);
                    for i in 0..sub {
                        let f0 = frac * (i as f32 / sub as f32);
                        let f1 = frac * ((i + 1) as f32 / sub as f32);
                        let c = sample_stops(stops, (f0 + f1) * 0.5 / frac.max(0.001));
                        let seg_cap = if i == 0 || i + 1 == sub { cap } else { LineCap::Butt };
                        shape = shape.stroke_with(arc_range(f0, f1, 3), false, sw, seg_cap, c);
                    }
                } else {
                    let n = ((56.0 * frac).ceil() as usize).max(2);
                    shape = shape.stroke_with(arc_range(0.0, frac, n), false, sw, cap, active_c);
                }
            }
            if let Some(sf) = succ_frac {
                if sf > 0.005 {
                    let n = ((56.0 * sf).ceil() as usize).max(2);
                    shape = shape.stroke_with(arc_range(0.0, sf, n), false, sw, cap, success_c);
                }
            }
            shape
        })
        .size(sz, sz);

        let center_info = if let Some(lbl) = custom_label {
            text(lbl)
                .font(rune::TextStyle::new((sz * 0.14 + 4.0).clamp(11.0, 24.0), 500.0))
                .color(theme.color_text)
        } else {
            match effective_status {
                ProgressStatus::Success => AntIcon::new(&crate::icons::CHECK)
                    .size(sz * 0.28)
                    .color(theme.success.base)
                    .build(theme),
                ProgressStatus::Exception => AntIcon::new(&crate::icons::CLOSE)
                    .size(sz * 0.28)
                    .color(theme.error.base)
                    .build(theme),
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

fn sample_stops(stops: &[(f32, Color)], t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    if stops.is_empty() {
        return Color::WHITE;
    }
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for win in stops.windows(2) {
        let (p0, c0) = win[0];
        let (p1, c1) = win[1];
        if t <= p1 {
            let local = if (p1 - p0).abs() < 1e-5 { 1.0 } else { (t - p0) / (p1 - p0) };
            return mix(c1, c0, local);
        }
    }
    stops.last().map_or(Color::WHITE, |s| s.1)
}
