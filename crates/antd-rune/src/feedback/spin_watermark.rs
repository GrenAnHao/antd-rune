//! Ant Design `Spin` (4-petal GPU dot spinner, custom `indicator`, `percent` ring, `content`
//! container veil, `fullscreen` overlay) and `Watermark` (single/multi-line, custom `rotate`,
//! `opacity`, `font_size`, `gap`).

use std::f32::consts::{FRAC_PI_2, TAU};

use rune::{
    Anim, Color, Curve, Easing, El, Icon, LoopSpec, Transition, Tx,
    col, el, icon, row, text,
};

use super::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc};
use crate::context::UiCtx;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

// ─────────────────────────────────────────────────────────────────────────────
// Spin
// ─────────────────────────────────────────────────────────────────────────────

/// Monochrome 4-dot SVG spinner rendered into the glyph atlas and rotated directly in the
/// single icon quad shader (`LoopSpec::rotation(1.2)`) so `Spin` hits Rune's `loop_step` +
/// `arm_loop` partial-damage fast path with zero offscreen FBO layers.
static SPIN_4_DOT: Icon = Icon {
    name: "antd-spin-4-dot",
    view: 100.0,
    body: r#"<circle cx="50" cy="17" r="15" fill-opacity="1"/><circle cx="83" cy="50" r="15" fill-opacity="0.75"/><circle cx="50" cy="83" r="15" fill-opacity="0.50"/><circle cx="17" cy="50" r="15" fill-opacity="0.35"/>"#,
};

/// Ant Design 4-petal dot `Spin` indicator (GPU `antRotate` 1.2s + per-dot opacity hierarchy),
/// custom `indicator`, `percent` ring mode, `.content(...)` container veil, and `.fullscreen(true)` overlay.
pub struct Spin {
    key: Option<String>,
    spinning: bool,
    size: ComponentSize,
    tip: Option<String>,
    indicator: Option<El>,
    percent: Option<f32>,
    fullscreen: bool,
    content: Option<El>,
    on_close: Option<rune::TxHandler>,
}

impl Spin {
    pub fn new() -> Self {
        Self {
            key: None,
            spinning: true,
            size: ComponentSize::Middle,
            tip: None,
            indicator: None,
            percent: None,
            fullscreen: false,
            content: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn spinning(mut self, spinning: bool) -> Self { self.spinning = spinning; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = size; self }
    pub fn tip(mut self, tip: impl Into<String>) -> Self { self.tip = Some(tip.into()); self }
    pub fn description(mut self, desc: impl Into<String>) -> Self { self.tip = Some(desc.into()); self }
    pub fn indicator(mut self, indicator: El) -> Self { self.indicator = Some(indicator); self }
    pub fn percent(mut self, pct: f32) -> Self { self.percent = Some(pct.clamp(0.0, 100.0)); self }
    pub fn fullscreen(mut self, fullscreen: bool) -> Self { self.fullscreen = fullscreen; self }
    pub fn content(mut self, content: El) -> Self { self.content = Some(content); self }
    pub fn child(mut self, content: El) -> Self { self.content = Some(content); self }
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    fn build_indicator(
        size: ComponentSize,
        spinning: bool,
        indicator: Option<El>,
        percent: Option<f32>,
        fg_color: Color,
        trail_color: Color,
        theme: &AntTheme,
    ) -> El {
        if let Some(custom) = indicator {
            return custom;
        }
        let box_sz: f32 = match size {
            ComponentSize::Small => 14.0,
            ComponentSize::Middle => 20.0,
            ComponentSize::Large => 32.0,
        };
        if let Some(pct) = percent {
            let sw = (box_sz * 0.14).clamp(2.0, 4.0);
            let frac = (pct / 100.0).clamp(0.0, 1.0);
            return build_circular_arc(CircularArcSpec {
                size: box_sz,
                stroke_width: sw,
                start_rad: -FRAC_PI_2,
                sweep_rad: TAU,
                frac,
                success_frac: None,
                cap: ArcCap::Round,
                steps: None,
                trail_color,
                active_color: fg_color,
                success_color: fg_color,
                gradient_stops: None,
            });
        }

        let cell_sz = (box_sz - 2.0) * 0.5;
        let r = (box_sz - cell_sz) * 0.5 * std::f32::consts::SQRT_2;
        let icon_sz = r / 0.33;
        let mut glyph = icon(&SPIN_4_DOT, icon_sz).color(fg_color);
        if spinning && theme.motion {
            glyph = glyph.looping(LoopSpec::rotation(1.2));
        }
        el().w(box_sz).h(box_sz).center().child(glyph)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_section(
        size: ComponentSize,
        spinning: bool,
        tip: Option<String>,
        indicator: Option<El>,
        percent: Option<f32>,
        fg_color: Color,
        trail_color: Color,
        theme: &AntTheme,
    ) -> El {
        let ind = Self::build_indicator(
            size,
            spinning,
            indicator,
            percent,
            fg_color,
            trail_color,
            theme,
        );
        let mut section = col().center().gap(12.0).child(ind);
        if let Some(tip) = tip {
            section = section.child(
                text(tip)
                    .font(theme.font_base().lh(theme.font_size))
                    .color(fg_color)
                    .text_shadow(0.0, 0.0, 5.0, theme.color_bg_container),
            );
        }
        section
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        if self.fullscreen {
            if !self.spinning {
                return el();
            }
            let key = self.key.unwrap_or_else(|| "antd-spin-fullscreen".into());
            let motion = if theme.motion { Transition::opacity() } else { Transition::none() };
            let ind = Self::build_indicator(
                self.size,
                true,
                self.indicator,
                self.percent,
                theme.color_text_light_solid,
                Color::WHITE.alpha(0.28),
                theme,
            );
            let mut center_col = col().center().gap(12.0).child(ind);
            if let Some(tip) = self.tip {
                center_col = center_col.child(
                    text(tip)
                        .font(theme.font_base().lh(theme.font_size))
                        .color(theme.color_text_light_solid),
                );
            }
            let mut backdrop = el()
                .key(key.clone())
                .role("status")
                .label("Loading")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .fill(theme.color_bg_mask)
                .transition(motion);
            if theme.motion {
                let curve: Anim = Curve::tween(0.2, Easing::EASE).into();
                backdrop = backdrop.transition_motion(curve.clone(), curve);
            }
            if let Some(ch) = self.on_close {
                backdrop = backdrop
                    .on_escape_handler(ch.clone())
                    .child(rune_headless::scrim_handler(format!("{key}/scrim"), ch));
            }
            cx.push_modal(backdrop.child(center_col));
            return el();
        }
        if let Some(content) = self.content {
            return Self::build_wrapped(
                self.key,
                self.spinning,
                self.size,
                self.tip,
                self.indicator,
                self.percent,
                content,
                theme,
            );
        }
        if !self.spinning {
            let mut hidden = el()
                .w(0.0)
                .h(0.0)
                .frame_motion(Anim::INSTANT)
                .child_exit(Transition::none())
                .transition(Transition::none());
            if let Some(key) = self.key {
                hidden = hidden.key(key);
            }
            return hidden;
        }
        let mut section = Self::build_section(
            self.size,
            self.spinning,
            self.tip,
            self.indicator,
            self.percent,
            theme.primary.base,
            theme.color_fill_secondary,
            theme,
        )
        .w_fit()
        .frame_motion(Anim::INSTANT)
        .role("status")
        .label("Loading");
        if let Some(key) = self.key {
            section = section.key(key);
        }
        section
    }

    #[allow(clippy::too_many_arguments)]
    fn build_wrapped(
        key: Option<String>,
        spinning: bool,
        size: ComponentSize,
        tip: Option<String>,
        indicator: Option<El>,
        percent: Option<f32>,
        content: El,
        theme: &AntTheme,
    ) -> El {
        let opacity_anim: Anim = if theme.motion {
            Curve::tween(0.3, Easing::EASE).into()
        } else {
            Anim::INSTANT
        };

        // Keep multi-child content at opacity 1.0 (0 offscreen FBO isolation layers) and achieve
        // equivalent dimming via the container-colored veil backdrop.
        let mut content_wrap = col().child(content);
        if spinning {
            content_wrap = content_wrap.inert();
        }
        if let Some(ref k) = key {
            content_wrap = content_wrap.key(format!("{k}/container"));
        }

        let mut backdrop = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.color_bg_container)
            .opacity(if spinning { 0.65 } else { 0.0 })
            .opacity_motion(opacity_anim)
            .a11y_hidden();
        if theme.motion {
            backdrop = backdrop.animated_changes();
        }
        if !spinning {
            backdrop = backdrop.inert();
        }
        if let Some(ref k) = key {
            backdrop = backdrop.key(format!("{k}/veil"));
        }

        let section_overlay = spinning.then(|| {
            let section = Self::build_section(
                size,
                true,
                tip,
                indicator,
                percent,
                theme.primary.base,
                theme.color_fill_secondary,
                theme,
            );
            let mut overlay = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .role("status")
                .label("Loading")
                .transition(Transition::none())
                .child(section);
            if let Some(ref k) = key {
                overlay = overlay.key(format!("{k}/section"));
            }
            overlay
        });

        let mut wrap = col()
            .child(content_wrap)
            .child(backdrop)
            .children(section_overlay);
        if let Some(key) = key {
            wrap = wrap.key(key);
        }
        wrap
    }
}

impl Default for Spin {
    fn default() -> Self { Self::new() }
}

// ─────────────────────────────────────────────────────────────────────────────
// Watermark
// ─────────────────────────────────────────────────────────────────────────────

/// Non-interactive tiled `Watermark` overlay (single/multi-line, custom `rotate`, `opacity`,
/// `font_size`, `color`, `gap`, `offset`, strictly pointer-transparent).
pub struct Watermark {
    key: Option<String>,
    lines: Vec<String>,
    gap_x: f32,
    gap_y: f32,
    offset_x: f32,
    offset_y: f32,
    rotate_deg: f32,
    opacity: f32,
    font_size: f32,
    color: Option<Color>,
    content: El,
}

impl Watermark {
    pub fn new(text_label: impl Into<String>, content: El) -> Self {
        Self {
            key: None,
            lines: vec![text_label.into()],
            gap_x: 96.0,
            gap_y: 62.0,
            offset_x: 20.0,
            offset_y: 20.0,
            rotate_deg: -22.0,
            opacity: 0.15,
            font_size: 14.0,
            color: None,
            content,
        }
    }

    pub fn multi_line<I, S>(lines: I, content: El) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let collected: Vec<String> = lines.into_iter().map(Into::into).collect();
        Self {
            lines: if collected.is_empty() { vec!["Ant Design".into()] } else { collected },
            ..Self::new("", content)
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn lines<I, S>(mut self, lines: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let collected: Vec<String> = lines.into_iter().map(Into::into).collect();
        if !collected.is_empty() {
            self.lines = collected;
        }
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        let g = gap.max(40.0);
        self.gap_x = g;
        self.gap_y = g * 0.65;
        self
    }
    pub fn gap_xy(mut self, gx: f32, gy: f32) -> Self {
        self.gap_x = gx.max(32.0);
        self.gap_y = gy.max(32.0);
        self
    }
    pub fn offset(mut self, ox: f32, oy: f32) -> Self {
        self.offset_x = ox.max(0.0);
        self.offset_y = oy.max(0.0);
        self
    }
    pub fn rotate(mut self, degrees: f32) -> Self { self.rotate_deg = degrees.clamp(-180.0, 180.0); self }
    pub fn opacity(mut self, alpha: f32) -> Self { self.opacity = alpha.clamp(0.02, 1.0); self }
    pub fn font_size(mut self, size: f32) -> Self { self.font_size = size.clamp(10.0, 36.0); self }
    pub fn color(mut self, color: Color) -> Self { self.color = Some(color); self }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let fg = self.color.unwrap_or_else(|| theme.color_text.alpha(self.opacity));
        let tilt = self.rotate_deg.to_radians();
        let font = rune::TextStyle::new(self.font_size, 400.0);
        let mut grid = col()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .gap(self.gap_y)
            .pl(self.offset_x)
            .pt(self.offset_y)
            .clip_soft(0.0);

        for r in 0..6 {
            let mut row_el = row().w_full().gap(self.gap_x);
            if r % 2 == 1 {
                row_el = row_el.pl(self.gap_x * 0.55);
            }
            for _ in 0..6 {
                let stamp = if self.lines.len() == 1 {
                    text(self.lines[0].clone()).font(font).color(fg).rotate(tilt)
                } else {
                    let mut st = col().items_center().gap(2.0).rotate(tilt);
                    for (idx, ln) in self.lines.iter().enumerate() {
                        let ln_font = if idx == 0 {
                            font
                        } else {
                            rune::TextStyle::new((self.font_size - 2.0).max(10.0), 400.0)
                        };
                        st = st.child(text(ln.clone()).font(ln_font).color(fg));
                    }
                    st
                };
                row_el = row_el.child(stamp);
            }
            grid = grid.child(row_el);
        }

        let mut wrap = col().w_full().clip_soft(0.0).child(self.content).child(grid);
        if let Some(key) = self.key {
            wrap = wrap.key(key);
        }
        wrap
    }
}
