//! Ant Design `Spin` (4-petal GPU dot spinner, custom `indicator`, `percent` ring, `delay`
//! debounce via `WidgetStore` + single-shot `AnimExt::completion`, fixed-depth `[ContentLayer,
//! VeilLayer, SectionLayer]` container veil, `fullscreen` overlay, and `SpinPart`).

use std::f32::consts::{FRAC_PI_2, TAU};

use rune::{
    Anim, AnimExt, Color, Curve, Easing, El, Icon, LoopSpec, Transition, Tx,
    col, el, icon, text,
};

use super::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc};
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Semantic sub-parts of [`Spin`] customizable via [`PartModifiers<SpinPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinPart {
    Root,
    Content,
    Veil,
    Section,
    Indicator,
    Tip,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SpinDelayState {
    prev_spinning: bool,
    shown: bool,
    waiting: bool,
    armed: bool,
    seq: u64,
}

/// Monochrome 4-dot SVG spinner rendered into the glyph atlas and rotated directly in the
/// single icon quad shader (`LoopSpec::rotation(1.2)`) so `Spin` hits Rune's `loop_step` +
/// `arm_loop` partial-damage fast path with zero offscreen FBO layers.
static SPIN_4_DOT: Icon = Icon {
    name: "antd-spin-4-dot",
    view: 100.0,
    body: r#"<circle cx="50" cy="17" r="15" fill-opacity="1"/><circle cx="83" cy="50" r="15" fill-opacity="0.75"/><circle cx="50" cy="83" r="15" fill-opacity="0.50"/><circle cx="17" cy="50" r="15" fill-opacity="0.35"/>"#,
};

/// Ant Design 4-petal dot `Spin` indicator (GPU `antRotate` 1.2s + per-dot opacity hierarchy),
/// custom `indicator`, `percent` ring mode, `delay` debounce, `.content(...)` container veil, and
/// `.fullscreen(true)` overlay.
pub struct Spin {
    key: Option<String>,
    spinning: bool,
    delay_ms: u64,
    size: ComponentSize,
    tip: Option<String>,
    indicator: Option<El>,
    percent: Option<f32>,
    fullscreen: bool,
    content: Option<El>,
    on_close: Option<rune::TxHandler>,
    parts: PartModifiers<SpinPart>,
}

impl Spin {
    pub fn new() -> Self {
        Self {
            key: None,
            spinning: true,
            delay_ms: 0,
            size: ComponentSize::Middle,
            tip: None,
            indicator: None,
            percent: None,
            fullscreen: false,
            content: None,
            on_close: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn spinning(mut self, spinning: bool) -> Self { self.spinning = spinning; self }

    /// Debounce delay in milliseconds before showing the spinner (`spin/demo/delayAndDebounce.tsx`).
    pub fn delay(mut self, delay_ms: u64) -> Self { self.delay_ms = delay_ms; self }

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

    pub fn parts(mut self, parts: PartModifiers<SpinPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn map_part(mut self, part: SpinPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    fn resolve_delay(&self, cx: &UiCtx) -> (bool, Option<El>) {
        if self.delay_ms == 0 {
            return (self.spinning, None);
        }
        let store = cx.store();
        let scope = cx.scope();
        let delay_key = format!("{}/delay", self.key.as_deref().unwrap_or("antd-spin"));

        let prev = store.get::<SpinDelayState>(scope, &delay_key);
        let mut next = match prev {
            Some(mut st) => {
                if !self.spinning {
                    st.prev_spinning = false;
                    st.shown = false;
                    st.waiting = false;
                    st.armed = false;
                } else if !st.prev_spinning {
                    st.prev_spinning = true;
                    st.shown = false;
                    st.waiting = true;
                    st.armed = true;
                    st.seq = st.seq.wrapping_add(1).max(1);
                }
                st
            }
            None => SpinDelayState {
                prev_spinning: self.spinning,
                shown: false,
                waiting: self.spinning,
                armed: false,
                seq: 1,
            },
        };
        if next.seq == 0 {
            next.seq = 1;
        }
        store.set(scope, &delay_key, next);

        let secs = (self.delay_ms as f32 / 1000.0).max(0.01);
        let token = next.seq;
        let active_anim = next.waiting && next.armed;
        let mut timer = el()
            .key(format!("{delay_key}/timer"))
            .pin(Some(0.0), Some(0.0), None, None)
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden()
            .animated_changes()
            .transition(Transition::none())
            .opacity(if active_anim { 1.0 } else { 0.0 });

        if next.waiting && !next.armed {
            let st_m = store.clone();
            let sc_m = scope.to_owned();
            let dk_m = delay_key.clone();
            timer = timer.on_mount_any(move |_tx| {
                st_m.update(&sc_m, &dk_m, SpinDelayState::default, |st| {
                    if st.waiting {
                        st.armed = true;
                    }
                });
            });
        }

        if active_anim {
            let st_c = store.clone();
            let sc_c = scope.to_owned();
            let dk_c = delay_key;
            timer = timer
                .opacity_motion(Curve::tween(secs, Easing::LINEAR).completion(token))
                .on_anim_complete_handler(move |_, tok, finished, tx| {
                    let mut changed = false;
                    st_c.update(&sc_c, &dk_c, SpinDelayState::default, |st| {
                        if finished && tok == st.seq && st.waiting && st.prev_spinning {
                            st.waiting = false;
                            st.shown = true;
                            changed = true;
                        }
                    });
                    if changed {
                        tx.animated();
                    }
                });
        } else {
            timer = timer.opacity_motion(Anim::INSTANT);
        }

        (self.spinning && next.shown, Some(timer))
    }

    fn build_indicator(
        size: ComponentSize,
        spinning: bool,
        indicator: Option<El>,
        percent: Option<f32>,
        fg_color: Color,
        trail_color: Color,
        theme: &AntTheme,
        parts: &PartModifiers<SpinPart>,
    ) -> El {
        let out = if let Some(custom) = indicator {
            custom
        } else {
            let box_sz: f32 = match size {
                ComponentSize::Small => 14.0,
                ComponentSize::Middle => 20.0,
                ComponentSize::Large => 32.0,
            };
            if let Some(pct) = percent {
                let sw = (box_sz * 0.14).clamp(2.0, 4.0);
                let frac = (pct / 100.0).clamp(0.0, 1.0);
                build_circular_arc(CircularArcSpec {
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
                })
            } else {
                let cell_sz = (box_sz - 2.0) * 0.5;
                let r = (box_sz - cell_sz) * 0.5 * std::f32::consts::SQRT_2;
                let icon_sz = r / 0.33;
                let mut glyph = icon(&SPIN_4_DOT, icon_sz).shrink_by(0.0).color(fg_color);
                if spinning && theme.motion {
                    glyph = glyph.looping(LoopSpec::rotation(1.2));
                }
                // Mount rotating 4-dot glyph inside a zero-width center anchor so its circular
                // edge protrusion (~1.8pt) renders unclipped with zero Rune overflow warnings.
                el().w(box_sz)
                    .h(box_sz)
                    .center()
                    .child(el().w(0.0).h(0.0).center().child(glyph))
            }
        };
        parts.apply_part(SpinPart::Indicator, out, theme)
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
        parts: &PartModifiers<SpinPart>,
    ) -> El {
        let ind = Self::build_indicator(
            size,
            spinning,
            indicator,
            percent,
            fg_color,
            trail_color,
            theme,
            parts,
        );
        let mut section = col().center().gap(12.0).child(ind);
        if let Some(tip) = tip {
            let tip_el = text(tip)
                .font(theme.font_base().lh(theme.font_size))
                .color(fg_color)
                .text_shadow(0.0, 0.0, 5.0, theme.color_bg_container);
            section = section.child(parts.apply_part(SpinPart::Tip, tip_el, theme));
        }
        section
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let (show_spinner, delay_timer) = self.resolve_delay(cx);

        if self.fullscreen {
            if !show_spinner {
                if delay_timer.is_none() {
                    return el();
                }
                return el()
                    .w(0.0)
                    .h(0.0)
                    .frame_motion(Anim::INSTANT)
                    .transition(Transition::none())
                    .children(delay_timer);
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
                &self.parts,
            );
            let mut center_col = col().center().gap(12.0).child(ind);
            if let Some(tip) = self.tip {
                let tip_el = text(tip)
                    .font(theme.font_base().lh(theme.font_size))
                    .color(theme.color_text_light_solid);
                center_col = center_col.child(self.parts.apply_part(SpinPart::Tip, tip_el, theme));
            }
            let mut backdrop = el()
                .key(key.clone())
                .role("status")
                .label("Loading")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .fill(theme.color_bg_mask)
                .transition(motion)
                .children(delay_timer);
            if theme.motion {
                let curve: Anim = Curve::tween(0.2, Easing::EASE).into();
                backdrop = backdrop.transition_motion(curve.clone(), curve);
            }
            if let Some(ch) = self.on_close {
                backdrop = backdrop
                    .on_escape_handler(ch.clone())
                    .child(rune_headless::scrim_handler(format!("{key}/scrim"), ch));
            }
            cx.push_modal(self.parts.apply_part(SpinPart::Veil, backdrop.child(center_col), theme));
            return el();
        }
        if let Some(content) = self.content {
            return Self::build_wrapped(
                self.key,
                show_spinner,
                self.size,
                self.tip,
                self.indicator,
                self.percent,
                content,
                delay_timer,
                theme,
                &self.parts,
            );
        }
        if !show_spinner {
            let mut hidden = el()
                .w(0.0)
                .h(0.0)
                .frame_motion(Anim::INSTANT)
                .child_exit(Transition::none())
                .transition(Transition::none())
                .children(delay_timer);
            if let Some(key) = self.key {
                hidden = hidden.key(key);
            }
            let root = self.parts.apply_part(SpinPart::Root, hidden, theme);
            return self.parts.apply_root(root, theme);
        }
        let mut section = Self::build_section(
            self.size,
            show_spinner,
            self.tip,
            self.indicator,
            self.percent,
            theme.primary.base,
            theme.color_fill_secondary,
            theme,
            &self.parts,
        )
        .w_fit()
        .frame_motion(Anim::INSTANT)
        .role("status")
        .label("Loading")
        .children(delay_timer);
        if let Some(key) = self.key {
            section = section.key(key);
        }
        let section = self.parts.apply_part(SpinPart::Section, section, theme);
        let root = self.parts.apply_part(SpinPart::Root, section, theme);
        self.parts.apply_root(root, theme)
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
        delay_timer: Option<El>,
        theme: &AntTheme,
        parts: &PartModifiers<SpinPart>,
    ) -> El {
        let opacity_anim: Anim = if theme.motion {
            Curve::tween(0.3, Easing::EASE).into()
        } else {
            Anim::INSTANT
        };

        // Keep fixed 3-layer [ContentLayer, VeilLayer, SectionOverlayLayer] topology across states.
        let mut content_wrap = col().child(content);
        if spinning {
            content_wrap = content_wrap.inert();
        }
        if let Some(ref k) = key {
            content_wrap = content_wrap.key(format!("{k}/container"));
        }
        let content_wrap = parts.apply_part(SpinPart::Content, content_wrap, theme);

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
        let backdrop = parts.apply_part(SpinPart::Veil, backdrop, theme);

        let mut overlay = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .role("status")
            .label("Loading")
            .transition(Transition::none());
        if let Some(ref k) = key {
            overlay = overlay.key(format!("{k}/section"));
        }
        if spinning {
            let section = Self::build_section(
                size,
                true,
                tip,
                indicator,
                percent,
                theme.primary.base,
                theme.color_fill_secondary,
                theme,
                parts,
            );
            overlay = overlay.child(section);
        } else {
            overlay = overlay.inert().a11y_hidden();
        }
        let overlay = parts.apply_part(SpinPart::Section, overlay, theme);

        let mut wrap = col()
            .child(content_wrap)
            .child(backdrop)
            .child(overlay)
            .children(delay_timer);
        if let Some(key) = key {
            wrap = wrap.key(key);
        }
        let root = parts.apply_part(SpinPart::Root, wrap, theme);
        parts.apply_root(root, theme)
    }
}

impl Default for Spin {
    fn default() -> Self {
        Self::new()
    }
}
