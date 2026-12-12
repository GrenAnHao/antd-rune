//! Ant Design `Alert`, `Progress`, `ResultView`, `Skeleton`, `Spin`, and `Watermark` (`Feedback`).

use rune::{Color, Cursor, Easing, El, LineCap, LoopSpec, Shape, canvas_with, col, el, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

// ─────────────────────────────────────────────────────────────────────────────
// Alert
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertType {
    Success,
    #[default]
    Info,
    Warning,
    Error,
}

/// Ant Design `Alert` feedback banner (`Success`, `Info`, `Warning`, `Error`).
pub struct Alert {
    key: Option<String>,
    alert_type: AlertType,
    message: String,
    description: Option<String>,
    show_icon: bool,
    banner: bool,
    closable: bool,
    action: Option<El>,
    on_close: Option<rune::TxHandler>,
}

impl Alert {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            key: None,
            alert_type: AlertType::Info,
            message: message.into(),
            description: None,
            show_icon: false,
            banner: false,
            closable: false,
            action: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn alert_type(mut self, ty: AlertType) -> Self { self.alert_type = ty; self }
    pub fn info(mut self) -> Self { self.alert_type = AlertType::Info; self }
    pub fn success(mut self) -> Self { self.alert_type = AlertType::Success; self }
    pub fn warning(mut self) -> Self { self.alert_type = AlertType::Warning; self }
    pub fn error(mut self) -> Self { self.alert_type = AlertType::Error; self }
    pub fn description(mut self, desc: impl Into<String>) -> Self { self.description = Some(desc.into()); self }
    pub fn show_icon(mut self, show: bool) -> Self { self.show_icon = show; self }
    pub fn closable(mut self, closable: bool) -> Self { self.closable = closable; self }
    pub fn action(mut self, action: El) -> Self { self.action = Some(action); self }

    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self.show_icon = true;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.closable = true;
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let has_desc = self.description.is_some();
        let (ramp, glyph) = match (self.alert_type, has_desc) {
            (AlertType::Success, false) => (theme.success, &crate::icons::CHECK_CIRCLE_FILLED),
            (AlertType::Info, false) => (theme.info, &crate::icons::INFO_CIRCLE_FILLED),
            (AlertType::Warning, false) => (theme.warning, &crate::icons::EXCLAMATION_CIRCLE_FILLED),
            (AlertType::Error, false) => (theme.error, &crate::icons::CLOSE_CIRCLE_FILLED),
            (AlertType::Success, true) => (theme.success, &crate::icons::CHECK_CIRCLE),
            (AlertType::Info, true) => (theme.info, &crate::icons::INFO_CIRCLE),
            (AlertType::Warning, true) => (theme.warning, &crate::icons::EXCLAMATION_CIRCLE),
            (AlertType::Error, true) => (theme.error, &crate::icons::CLOSE_CIRCLE),
        };
        let sel_tint = theme.primary.base.alpha(0.22);

        let mut body = col()
            .grow(1.0)
            .min_w(0.0)
            .selection_group(true)
            .gap(8.0)
            .child(
                text(self.message)
                    .font(if has_desc { theme.font_lg() } else { theme.font_base() })
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        if let Some(desc) = self.description {
            body = body.child(
                text(desc)
                    .font(theme.font_base())
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }

        let mut box_row = row()
            .role("alert")
            .w_full()
            .px(if has_desc { 24.0 } else { 12.0 })
            .py(if has_desc { 20.0 } else { 8.0 })
            .gap(if has_desc { 12.0 } else { 8.0 })
            .fill(ramp.bg)
            .radius(if self.banner { 0.0 } else { theme.border_radius_lg });
        box_row = if has_desc { box_row.items_start() } else { box_row.center_y() };
        if let Some(key) = &self.key {
            box_row = box_row.key(key.clone());
        }
        if !self.banner {
            box_row = box_row.border(1.0, ramp.border);
        }
        if self.show_icon {
            let ic = AntIcon::new(glyph)
                .size(if has_desc { 24.0 } else { 16.0 })
                .color(ramp.base)
                .build(theme);
            box_row = box_row.child(ic);
        }
        box_row = box_row.child(body);
        if let Some(act) = self.action {
            box_row = box_row.child(act);
        }
        if self.closable || self.on_close.is_some() {
            let mut close_btn = el()
                .key(format!("{}-close", self.key.as_deref().unwrap_or("alert")))
                .role("button")
                .label("Close alert")
                .w(22.0)
                .h(22.0)
                .center()
                .radius(theme.border_radius_sm)
                .hover_group_pointer()
                .hover_fill(theme.color_bg_text_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(
                    AntIcon::new(&crate::icons::CLOSE)
                        .size(12.0)
                        .color(theme.color_text_tertiary)
                        .group_color(theme.color_text)
                        .build(theme),
                );
            if let Some(ch) = self.on_close {
                close_btn = close_btn.on_press(ch);
            }
            box_row = box_row.child(close_btn);
        }
        box_row
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Progress
// ─────────────────────────────────────────────────────────────────────────────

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

/// Ant Design `Progress` (`Line`, `Circle`, `Dashboard`, and stepped bricks).
pub struct Progress {
    key: Option<String>,
    percent: f32,
    progress_type: ProgressType,
    status: ProgressStatus,
    small: bool,
    stroke_width: Option<f32>,
    size: f32,
    gap_degree: f32,
    steps: Option<usize>,
    show_info: bool,
    stroke_color: Option<Color>,
}

impl Progress {
    pub fn new(percent: f32) -> Self {
        let clamped = percent.clamp(0.0, 100.0);
        Self {
            key: None,
            percent: clamped,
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
            steps: None,
            show_info: true,
            stroke_color: None,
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
    pub fn size(mut self, sz: f32) -> Self { self.size = sz.max(48.0); self }
    pub fn gap_degree(mut self, deg: f32) -> Self { self.gap_degree = deg.clamp(0.0, 295.0); self }
    pub fn steps(mut self, steps: usize) -> Self { self.steps = Some(steps.clamp(2, 24)); self }
    pub fn show_info(mut self, show: bool) -> Self { self.show_info = show; self }
    pub fn stroke_color(mut self, c: Color) -> Self { self.stroke_color = Some(c); self }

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
        let trail_c = theme.color_fill_secondary;

        if self.progress_type == ProgressType::Line {
            let h = self.stroke_width.unwrap_or(if self.small { 6.0 } else { 8.0 });
            let frac = self.percent / 100.0;
            let track = if let Some(n_steps) = self.steps {
                let filled = ((frac * n_steps as f32).round() as usize).min(n_steps);
                let mut bricks = row().grow(1.0).min_w(0.0).gap(2.0);
                for i in 0..n_steps {
                    bricks = bricks.child(
                        el().grow(1.0)
                            .min_w(2.0)
                            .h(h)
                            .radius(1.0)
                            .fill(if i < filled { active_c } else { trail_c }),
                    );
                }
                bricks
            } else {
                let pct_frac = frac.clamp(0.0, 1.0);
                let fill_bar = if effective_status == ProgressStatus::Active && pct_frac > 0.0 && theme.motion {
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
                    el().w_frac(pct_frac)
                        .h(h)
                        .radius(h * 0.5)
                        .fill(active_c)
                        .clip_x()
                        .clip_y()
                        .child(shimmer)
                } else {
                    el().w_frac(pct_frac).h(h).radius(h * 0.5).fill(active_c)
                };
                el().grow(1.0)
                    .min_w(60.0)
                    .h(h)
                    .radius(h * 0.5)
                    .fill(trail_c)
                    .clip_x()
                    .clip_y()
                    .child(fill_bar)
            };

            let mut r = row().role("progressbar").w_full().center_y().gap(8.0).child(track);
            if let Some(key) = self.key {
                r = r.key(key);
            }
            if self.show_info {
                let ic_sz = if self.small { 12.0 } else { 14.0 };
                let info = match effective_status {
                    ProgressStatus::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
                        .size(ic_sz)
                        .color(theme.success.base)
                        .build(theme),
                    ProgressStatus::Exception => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                        .size(ic_sz)
                        .color(theme.error.base)
                        .build(theme),
                    _ => text(format!("{:.0}%", self.percent))
                        .font(if self.small { theme.font_sm() } else { theme.font_base() })
                        .color(theme.color_text),
                };
                r = r.child(info);
            }
            return r;
        }

        // Circle (`360deg` starting at `-90deg` 12 o'clock) or Dashboard (`75deg` bottom-gap arc)
        let sz = self.size;
        let sw = self.stroke_width.unwrap_or((sz * 0.065).clamp(4.0, 8.0));
        let is_dash = self.progress_type == ProgressType::Dashboard;
        let frac = self.percent / 100.0;
        let gap = if is_dash { self.gap_degree } else { 0.0 };
        let start_deg: f32 = if is_dash { 90.0 + gap * 0.5 } else { -90.0 };
        let sweep_deg: f32 = 360.0 - gap;

        let arc_canvas = canvas_with(move |box_sz, _| {
            let cx = box_sz[0] * 0.5;
            let cy = box_sz[1] * 0.5;
            let rad = (cx.min(cy) - sw * 0.5 - 1.0).max(4.0);
            let arc_pts = |end_frac: f32| -> Vec<[f32; 2]> {
                let steps = 56usize;
                let n = ((steps as f32 * end_frac).ceil() as usize).max(2);
                (0..=n)
                    .map(|i| {
                        let a = (start_deg + sweep_deg * end_frac * (i as f32 / n as f32)).to_radians();
                        [cx + rad * a.cos(), cy + rad * a.sin()]
                    })
                    .collect()
            };
            let mut shape = Shape::new().stroke_with(arc_pts(1.0), false, sw, LineCap::Round, trail_c);
            if frac > 0.005 {
                shape = shape.stroke_with(arc_pts(frac), false, sw, LineCap::Round, active_c);
            }
            shape
        })
        .size(sz, sz);

        let center_info = match effective_status {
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
        };

        let mut wrap = el().role("progressbar").w(sz).h(sz).center().child(arc_canvas);
        if self.show_info {
            wrap = wrap.child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(center_info));
        }
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        wrap
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ResultView
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResultStatus {
    #[default]
    Info,
    Success,
    Warning,
    Error,
    Forbidden403,
    NotFound404,
    ServerError500,
    Http403,
    Http404,
    Http500,
}

/// Centered feedback page (`Result`) for `Success`, `Info`, `Warning`, `Error`, `403`, `404`, `500`.
pub struct ResultView {
    key: Option<String>,
    status: ResultStatus,
    title: String,
    sub_title: Option<String>,
    extra: Vec<El>,
    children: Vec<El>,
}

impl ResultView {
    pub fn new(status: ResultStatus, title: impl Into<String>) -> Self {
        Self {
            key: None,
            status,
            title: title.into(),
            sub_title: None,
            extra: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn sub_title(mut self, sub: impl Into<String>) -> Self { self.sub_title = Some(sub.into()); self }
    pub fn extra(mut self, el: El) -> Self { self.extra.push(el); self }
    pub fn child(mut self, el: El) -> Self { self.children.push(el); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let sel_tint = theme.primary.base.alpha(0.22);
        let badge = match self.status {
            ResultStatus::Success => AntIcon::new(&crate::icons::CHECK_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.success.base)
                .build(theme),
            ResultStatus::Info => AntIcon::new(&crate::icons::INFO_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.info.base)
                .build(theme),
            ResultStatus::Warning => AntIcon::new(&crate::icons::WARNING_FILLED)
                .size(72.0)
                .color(theme.warning.base)
                .build(theme),
            ResultStatus::Error => AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(72.0)
                .color(theme.error.base)
                .build(theme),
            ResultStatus::Forbidden403 | ResultStatus::Http403 => el()
                .w(252.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_403, 252.0)),
            ResultStatus::NotFound404 | ResultStatus::Http404 => el()
                .w(252.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_404, 252.0)),
            ResultStatus::ServerError500 | ResultStatus::Http500 => el()
                .w(254.0)
                .h(268.0)
                .center()
                .child(rune::icon(&crate::icons::RESULT_500, 254.0)),
        };

        let mut root = col()
            .w_full()
            .selection_group(true)
            .px(32.0)
            .py(48.0)
            .center()
            .gap(8.0)
            .child(el().pb(16.0).child(badge))
            .child(
                text(self.title)
                    .font(theme.heading(3))
                    .color(theme.color_text)
                    .selectable(true)
                    .selection_color(sel_tint),
            );

        if let Some(sub) = self.sub_title {
            root = root.child(
                text(sub)
                    .font(theme.font_base())
                    .color(theme.color_text_secondary)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            );
        }
        if !self.extra.is_empty() {
            root = root.child(row().pt(16.0).gap(8.0).center().children(self.extra));
        }
        if !self.children.is_empty() {
            root = root.child(
                col()
                    .w_full()
                    .max_w(640.0)
                    .mt(16.0)
                    .px(40.0)
                    .py(24.0)
                    .radius(theme.border_radius_lg)
                    .fill(theme.color_fill_alter)
                    .children(self.children),
            );
        }
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Skeleton & Spin & Watermark
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Skeleton` loading placeholder (`avatar`, `title`, `rows`, `active` shimmer, `loading` toggle).
pub struct Skeleton {
    key: Option<String>,
    loading: bool,
    active: bool,
    avatar: bool,
    rows: usize,
    content: Option<El>,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            key: None,
            loading: true,
            active: true,
            avatar: false,
            rows: 3,
            content: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn loading(mut self, loading: bool) -> Self { self.loading = loading; self }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn avatar(mut self, avatar: bool) -> Self { self.avatar = avatar; self }
    pub fn rows(mut self, rows: usize) -> Self { self.rows = rows.clamp(1, 10); self }
    pub fn child(mut self, content: El) -> Self { self.content = Some(content); self }

    pub fn build(self, theme: &AntTheme) -> El {
        if !self.loading {
            return self.content.unwrap_or_else(el);
        }
        let bar_c = theme.color_fill_secondary;
        let highlight_c = if theme.dark {
            Color::WHITE.alpha(0.11)
        } else {
            Color::BLACK.alpha(0.08)
        };
        let active = self.active && theme.motion;
        let make_block = |base: El| -> El {
            if !active {
                return base.fill(bar_c);
            }
            let sweep = el()
                .w_full()
                .h_full()
                .linear_gradient(
                    std::f32::consts::FRAC_PI_2,
                    &[
                        (0.0, Color::TRANSPARENT),
                        (0.37, highlight_c),
                        (0.63, Color::TRANSPARENT),
                    ],
                )
                .looping(LoopSpec::slide(1.4, [-1.0, 0.0], [1.0, 0.0]).easing(Easing::EASE_IN_OUT));
            base.fill(bar_c).clip_x().clip_y().child(sweep)
        };

        let r_sm = theme.border_radius_sm;
        let mut lines = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(16.0)
            .child(el().w_full().pb(8.0).child(make_block(el().w_frac(0.38).h(16.0).radius(r_sm))));
        for i in 0..self.rows {
            let bar = if self.rows > 1 && i + 1 == self.rows {
                make_block(el().w_frac(0.61).h(16.0).radius(r_sm))
            } else {
                make_block(el().w_full().h(16.0).radius(r_sm))
            };
            lines = lines.child(bar);
        }
        let mut r = row().w_full().items_start().gap(16.0);
        if self.avatar {
            r = r.child(make_block(el().w(40.0).h(40.0).radius(20.0)));
        }
        r = r.child(lines);
        if let Some(key) = self.key {
            r = r.key(key);
        }
        r
    }
}

impl Default for Skeleton {
    fn default() -> Self { Self::new() }
}

/// Ant Design 4-petal dot `Spin` indicator (GPU `antRotate` 1.2s + staggered `antSpinMove` opacity).
pub struct Spin {
    key: Option<String>,
    spinning: bool,
    size: ComponentSize,
    tip: Option<String>,
}

impl Spin {
    pub fn new() -> Self {
        Self { key: None, spinning: true, size: ComponentSize::Middle, tip: None }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn spinning(mut self, spinning: bool) -> Self { self.spinning = spinning; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn tip(mut self, tip: impl Into<String>) -> Self { self.tip = Some(tip.into()); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let (box_sz, dot_sz) = match self.size {
            ComponentSize::Small => (14.0, 6.0),
            ComponentSize::Middle => (20.0, 9.0),
            ComponentSize::Large => (32.0, 14.0),
        };
        let off = box_sz - dot_sz;
        let c = theme.primary.base;
        let animate = self.spinning && theme.motion;
        let make_dot = |x: f32, y: f32, delay: f64| {
            let mut d = el()
                .w(dot_sz)
                .h(dot_sz)
                .radius(dot_sz * 0.5)
                .fill(c)
                .absolute(x, y);
            if animate {
                d = d.looping(LoopSpec::opacity(1.0, delay, 0.3, 1.0));
            }
            d
        };

        let mut dots = el()
            .w(box_sz)
            .h(box_sz)
            .child(make_dot(0.0, 0.0, 0.0))
            .child(make_dot(off, 0.0, 0.4))
            .child(make_dot(off, off, 0.8))
            .child(make_dot(0.0, off, 1.2));
        if animate {
            dots = dots.looping(LoopSpec::rotation(1.2));
        }

        let mut col_el = col().center().gap(8.0).child(dots);
        if let Some(tip) = self.tip {
            col_el = col_el.child(
                el().px(8.0)
                    .py(2.0)
                    .radius(theme.border_radius_sm)
                    .fill(theme.color_bg_container.alpha(0.88))
                    .child(text(tip).font(theme.font_base()).color(theme.primary.base)),
            );
        }
        if let Some(key) = self.key {
            col_el = col_el.key(key);
        }
        col_el
    }

    pub fn wrap_content(self, content: El, theme: &AntTheme) -> El {
        if !self.spinning {
            return content;
        }
        let veil = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.color_bg_container.alpha(0.62))
            .center()
            .child(self.build(theme));
        col().w_full()
            .child(col().w_full().opacity(0.5).inert().child(content))
            .child(veil)
    }
}

impl Default for Spin {
    fn default() -> Self { Self::new() }
}

/// Non-interactive tiled `Watermark` overlay (`-22deg` diagonal anti-leak pattern).
pub struct Watermark {
    key: Option<String>,
    text_label: String,
    gap: f32,
    content: El,
}

impl Watermark {
    pub fn new(text_label: impl Into<String>, content: El) -> Self {
        Self { key: None, text_label: text_label.into(), gap: 96.0, content }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn gap(mut self, gap: f32) -> Self { self.gap = gap.max(48.0); self }

    pub fn build(self, theme: &AntTheme) -> El {
        let fg = theme.color_text.alpha(0.12);
        let tilt = (-22.0_f32).to_radians();
        let mut grid = col()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .gap(self.gap * 0.65)
            .padding(20.0)
            .clip_x()
            .clip_y();

        for r in 0..5 {
            let mut row_el = row().w_full().gap(self.gap);
            if r % 2 == 1 {
                row_el = row_el.pl(self.gap * 0.55);
            }
            for _ in 0..6 {
                row_el = row_el.child(
                    text(self.text_label.clone())
                        .font(rune::TextStyle::new(14.0, 400.0))
                        .color(fg)
                        .rotate(tilt),
                );
            }
            grid = grid.child(row_el);
        }

        let mut wrap = col().w_full().clip_x().clip_y().child(self.content).child(grid);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        wrap
    }
}
