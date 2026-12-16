//! Ant Design v6 `Carousel` (`Scrollx`/`Fade`, `arrows`, `infinite`, 4 dot placements,
//! `dotDuration` live linear progress with pause-on-hover + `0-FPS` idle when paused/static,
//! `PartModifiers<CarouselPart>`, and `WidgetStore` fallback).

use std::rc::Rc;
use std::time::Duration;

use rune::{Anim, Color, Cursor, El, LoopSpec, Transition, Tween, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::types::rgba;

#[derive(Clone, Debug, Default, PartialEq)]
struct CarouselUiState {
    active: usize,
    paused: bool,
    width: Option<f32>,
    last_slide: Option<usize>,
    last_advance_at: Option<f64>,
    run_gen: u64,
}

/// Semantic part identifiers for `Carousel` styling overrides via [`PartModifiers<CarouselPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarouselPart {
    Root,
    Slide,
    PrevArrow,
    NextArrow,
    Dots,
    Dot,
    DotProgress,
}

/// Indicator placement for `Carousel` (`Top`, `Bottom`, `Left`, `Right`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DotPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Slide `Carousel` aligned with Ant Design v6 (`Scrollx` / `Fade`, `arrows`, `infinite`,
/// `dot_position`, `autoplay`, `autoplay_speed`, `dot_duration`, `pause_on_hover`, and `PartModifiers`).
pub struct Carousel {
    key: String,
    active: usize,
    slides: Vec<El>,
    height: f32,
    arrows: bool,
    infinite: bool,
    dots: bool,
    dot_position: DotPosition,
    autoplay: bool,
    autoplay_speed: f32,
    autoplay_badge: bool,
    dot_duration: bool,
    pause_on_hover: bool,
    fade: bool,
    parts: PartModifiers<CarouselPart>,
    on_change: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
}

impl Carousel {
    pub fn new(key: impl Into<String>, active: usize, slides: Vec<El>) -> Self {
        Self {
            key: key.into(),
            active,
            slides,
            height: 160.0,
            arrows: true,
            infinite: true,
            dots: true,
            dot_position: DotPosition::Bottom,
            autoplay: false,
            autoplay_speed: 3000.0,
            autoplay_badge: true,
            dot_duration: false,
            pause_on_hover: true,
            fade: false,
            parts: PartModifiers::default(),
            on_change: None,
        }
    }

    /// Advances an uncontrolled `Carousel` from `AppSpec::poll` when `autoplay` is enabled and not hovered.
    ///
    /// Returns `Some(next_index)` when a transition occurs and schedules `tx.wake_at(...)` for the next interval.
    pub fn tick(
        cx: &UiCtx,
        key: impl AsRef<str>,
        slide_count: usize,
        autoplay_speed_ms: f32,
        now: f64,
        tx: &mut Tx,
    ) -> Option<usize> {
        if slide_count <= 1 {
            return None;
        }
        let store = cx.store();
        let scope = cx.scope();
        let mut st = store
            .get::<CarouselUiState>(scope, key.as_ref())
            .unwrap_or_default();
        if st.paused {
            st.last_advance_at = Some(now);
            store.set(scope, key.as_ref(), st);
            return None;
        }
        let interval = f64::from((autoplay_speed_ms / 1000.0).max(0.2));
        let start = *st.last_advance_at.get_or_insert(now);
        if now - start >= interval {
            st.active = (st.active + 1) % slide_count;
            st.last_advance_at = Some(now);
            st.run_gen = st.run_gen.saturating_add(1);
            let next = st.active;
            store.set(scope, key.as_ref(), st);
            tx.wake_at(now + interval);
            Some(next)
        } else {
            store.set(scope, key.as_ref(), st);
            tx.wake_at(start + interval);
            None
        }
    }

    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }

    pub fn arrows(mut self, arrows: bool) -> Self {
        self.arrows = arrows;
        self
    }

    /// Enables or disables looping past the first/last slide via arrows (`infinite`, default `true`).
    pub fn infinite(mut self, infinite: bool) -> Self {
        self.infinite = infinite;
        self
    }

    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
        self
    }

    pub fn dot_position(mut self, pos: DotPosition) -> Self {
        self.dot_position = pos;
        self
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    /// Autoplay slide interval in milliseconds (default `3000.0`).
    pub fn autoplay_speed(mut self, ms: f32) -> Self {
        self.autoplay_speed = ms.max(100.0);
        self
    }

    /// Controls visibility of the top-right `Auto` / `Paused` status badge when `autoplay` is enabled.
    pub fn autoplay_badge(mut self, show: bool) -> Self {
        self.autoplay_badge = show;
        self
    }

    /// Displays an animated progress fill inside the active dot over `autoplay_speed`.
    pub fn dot_duration(mut self, dot_duration: bool) -> Self {
        self.dot_duration = dot_duration;
        self
    }

    /// Pauses autoplay and `dot_duration` progress when hovered (default `true`).
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<CarouselPart>`].
    pub fn parts(mut self, parts: PartModifiers<CarouselPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let len = self.slides.len().max(1);
        let mut ui = store
            .get::<CarouselUiState>(scope, &self.key)
            .unwrap_or_else(|| CarouselUiState {
                active: self.active,
                ..CarouselUiState::default()
            });
        let controlled = self.on_change.is_some();
        let effective_active = if controlled { self.active } else { ui.active };
        let cur = effective_active % len;
        if (self.autoplay && self.dot_duration || ui.last_slide.is_some())
            && ui.last_slide != Some(cur)
        {
            ui.last_slide = Some(cur);
            ui.run_gen = ui.run_gen.saturating_add(1);
            store.set(scope, &self.key, ui.clone());
        }
        let is_paused = self.pause_on_hover && ui.paused;
        let run_gen = ui.run_gen;
        let known_w = ui.width.filter(|w| *w > 1.0);

        let st_chg = store.clone();
        let sc_chg = scope.to_owned();
        let k_chg = self.key.clone();
        let user_chg = self.on_change.clone();
        let emit_change: Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)> =
            Rc::new(move |s, idx, tx| {
                st_chg.update(&sc_chg, &k_chg, CarouselUiState::default, |st| {
                    st.active = idx;
                    st.last_slide = Some(idx);
                    st.run_gen = st.run_gen.saturating_add(1);
                });
                if let Some(cb) = &user_chg {
                    cb(s, idx, tx);
                }
            });

        let viewport_stage = if self.fade {
            let mut stack = el()
                .key(format!("{}/stage", self.key))
                .w_full()
                .h(self.height);
            let fade_anim = if theme.motion {
                crate::motion::slide_anim(theme)
            } else {
                Anim::INSTANT
            };
            for (i, slide) in self.slides.into_iter().enumerate() {
                let is_cur = i == cur;
                let mut wrapped = el()
                    .key(format!("{}/slide-{i}", self.key))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .w_full()
                    .h(self.height)
                    .opacity(if is_cur { 1.0 } else { 0.0 })
                    .transition(Transition::none())
                    .opacity_motion(fade_anim.clone())
                    .child(slide.w_full().h_full());
                if !is_cur {
                    wrapped = wrapped.inert().a11y_hidden();
                }
                if theme.motion {
                    wrapped = wrapped.animated_changes();
                } else {
                    wrapped = wrapped.instant_changes();
                }
                wrapped = self.parts.apply_part(CarouselPart::Slide, wrapped, theme);
                stack = stack.child(wrapped);
            }
            stack
        } else if let Some(vp_w) = known_w {
            let mut strip = row()
                .key(format!("{}/track", self.key))
                .w(vp_w * (len as f32))
                .h(self.height)
                .offset(-(cur as f32) * vp_w, 0.0);
            if theme.motion {
                strip = strip
                    .offset_motion(crate::motion::slide_anim(theme))
                    .animated_changes();
            } else {
                strip = strip.offset_motion(Anim::INSTANT).instant_changes();
            }
            for (i, slide) in self.slides.into_iter().enumerate() {
                let is_cur = i == cur;
                let mut item = el()
                    .key(format!("{}/slide-{i}", self.key))
                    .w(vp_w)
                    .h(self.height)
                    .shrink_by(0.0)
                    .child(slide.w_full().h_full());
                if !is_cur {
                    item = item.inert().a11y_hidden();
                }
                item = self.parts.apply_part(CarouselPart::Slide, item, theme);
                strip = strip.child(item);
            }
            strip
        } else {
            let active_el = self
                .slides
                .into_iter()
                .nth(cur)
                .unwrap_or_else(el)
                .w_full()
                .h(self.height);
            let wrapped = el()
                .key(format!("{}/slide-{cur}", self.key))
                .w_full()
                .h(self.height)
                .child(active_el);
            self.parts.apply_part(CarouselPart::Slide, wrapped, theme)
        };

        let k_vp = self.key.clone();
        let st_vp = store.clone();
        let sc_vp = scope.to_owned();
        let mut root = el()
            .key(self.key.clone())
            .w_full()
            .h(self.height)
            .clip_soft(0.0)
            .on_layout_any(move |rect, tx| {
                let mut changed = false;
                st_vp.update(&sc_vp, &k_vp, CarouselUiState::default, |st| {
                    let prev = st.width.unwrap_or(0.0);
                    if rect[2] > 1.0 && (rect[2] - prev).abs() > 0.5 {
                        st.width = Some(rect[2]);
                        changed = true;
                    }
                });
                if changed {
                    tx.instant();
                } else {
                    tx.live_only();
                }
            })
            .child(viewport_stage);

        if self.autoplay && self.pause_on_hover {
            let k_hov = self.key.clone();
            let st_hov = store.clone();
            let sc_hov = scope.to_owned();
            root = root.on_hover_change_any(move |inside, tx| {
                let mut changed = false;
                st_hov.update(&sc_hov, &k_hov, CarouselUiState::default, |st| {
                    if st.paused != inside {
                        st.paused = inside;
                        changed = true;
                    }
                });
                if changed {
                    tx.instant();
                } else {
                    tx.live_only();
                }
            });
        }

        if self.arrows {
            let prev_disabled = !self.infinite && cur == 0;
            let next_disabled = !self.infinite && cur + 1 >= len;
            let prev_idx = if cur == 0 { len - 1 } else { cur - 1 };
            let next_idx = (cur + 1) % len;
            let vertical = matches!(self.dot_position, DotPosition::Left | DotPosition::Right);
            let prev_icon: IconSource = if vertical {
                (&crate::icons::UP).into()
            } else {
                (&crate::icons::LEFT).into()
            };
            let next_icon: IconSource = if vertical {
                (&crate::icons::DOWN).into()
            } else {
                (&crate::icons::RIGHT).into()
            };

            let nav_arrow = |sub: &str, glyph: IconSource, target: usize, disabled: bool, part: CarouselPart| {
                let ec = emit_change.clone();
                let mut btn = el()
                    .key(format!("{}/{sub}", self.key))
                    .role("button")
                    .label(sub.to_owned())
                    .w(20.0)
                    .h(20.0)
                    .center()
                    .fill(Color::TRANSPARENT)
                    .opacity(if disabled { 0.0 } else { 1.0 })
                    .child(
                        AntIcon::new(glyph)
                            .size(16.0)
                            .color(Color::WHITE.alpha(0.4))
                            .group_color(Color::WHITE)
                            .build(cx),
                    );
                if disabled {
                    btn = btn.disabled(true).inert();
                } else {
                    btn = btn
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, target, tx)));
                }
                self.parts.apply_part(part, btn, theme)
            };

            let prev_btn = nav_arrow("prev", prev_icon, prev_idx, prev_disabled, CarouselPart::PrevArrow);
            let next_btn = nav_arrow("next", next_icon, next_idx, next_disabled, CarouselPart::NextArrow);
            if vertical {
                root = root
                    .child(
                        row()
                            .w_full()
                            .justify_center()
                            .pin(Some(0.0), Some(theme.margin_xs), Some(0.0), None)
                            .child(prev_btn),
                    )
                    .child(
                        row()
                            .w_full()
                            .justify_center()
                            .pin(Some(0.0), None, Some(0.0), Some(theme.margin_xs))
                            .child(next_btn),
                    );
            } else {
                root = root
                    .child(prev_btn.pin(Some(theme.margin_xs), Some(self.height * 0.5 - 10.0), None, None))
                    .child(next_btn.pin(None, Some(self.height * 0.5 - 10.0), Some(theme.margin_xs), None));
            }
        }

        if self.autoplay && self.autoplay_badge {
            let mut pulse = el()
                .w(6.0)
                .h(6.0)
                .radius(3.0)
                .fill(theme.color_text_light_solid);
            if theme.motion && !is_paused && !self.dot_duration {
                pulse = pulse.looping(LoopSpec::opacity(1.8, 0.0, 0.25, 1.0));
            }
            root = root.child(
                row()
                    .key(format!("{}/autoplay-badge", self.key))
                    .pin(None, Some(10.0), Some(12.0), None)
                    .px(8.0)
                    .h(20.0)
                    .gap(5.0)
                    .center_y()
                    .radius(10.0)
                    .fill(rgba(0, 0, 0, 0.35))
                    .child(pulse)
                    .child(
                        text(if is_paused { "Paused" } else { "Auto" })
                            .font(rune::TextStyle::new(11.0, 500.0))
                            .color(Color::WHITE),
                    ),
            );
        }

        if self.dots {
            let vertical = matches!(self.dot_position, DotPosition::Left | DotPosition::Right);
            let mut dots_box = if vertical {
                col().gap(8.0).items_center()
            } else {
                row().gap(8.0).center_y()
            };
            let dur = Duration::from_secs_f32((self.autoplay_speed / 1000.0).max(0.1));
            for i in 0..len {
                let is_cur = i == cur;
                let ec = emit_change.clone();
                let (dw, dh) = if vertical {
                    (3.0, if is_cur { 24.0 } else { 16.0 })
                } else {
                    (if is_cur { 24.0 } else { 16.0 }, 3.0)
                };
                let show_progress = is_cur && self.dot_duration;
                let track_fill = if show_progress {
                    Color::WHITE.alpha(0.20)
                } else if is_cur {
                    theme.color_text_light_solid
                } else {
                    Color::WHITE.alpha(0.20)
                };
                let mut dot = el()
                    .key(format!("{}/dot-{i}", self.key))
                    .role("button")
                    .label(format!("{}", i + 1))
                    .w(dw)
                    .h(dh)
                    .radius(1.5)
                    .clip_rounded(1.5)
                    .fill(track_fill)
                    .hover_fill(if is_cur && !show_progress {
                        theme.color_text_light_solid
                    } else if show_progress {
                        Color::WHITE.alpha(0.45)
                    } else {
                        Color::WHITE.alpha(0.75)
                    })
                    .frame_motion(if theme.motion {
                        crate::motion::slide_anim(theme)
                    } else {
                        Anim::INSTANT
                    })
                    .hover_motion_within(
                        crate::motion::picker_hover_anim(theme),
                        crate::motion::picker_hover_anim(theme),
                    )
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, i, tx)));
                if theme.motion {
                    dot = dot.animated_changes();
                }
                if show_progress {
                    let mut prog = el()
                        .key(format!("{}/dot-prog-{i}-{run_gen}", self.key))
                        .radius(1.5)
                        .fill(theme.color_text_light_solid)
                        .inert();
                    if self.autoplay && !is_paused && theme.motion {
                        let tw = Tween::linear(0.0_f32, 24.0_f32, dur);
                        prog = if vertical {
                            prog.w(3.0).live_height(&tw)
                        } else {
                            prog.h(3.0).live_width(&tw)
                        };
                    } else if is_paused && self.autoplay {
                        // Paused on hover: freeze progress bar cleanly at rest for 0-FPS idle.
                        prog = if vertical {
                            prog.w(3.0).h(12.0)
                        } else {
                            prog.w(12.0).h(3.0)
                        };
                    } else {
                        prog = if vertical {
                            prog.w(3.0).h(24.0)
                        } else {
                            prog.w(24.0).h(3.0)
                        };
                    }
                    prog = self.parts.apply_part(CarouselPart::DotProgress, prog, theme);
                    dot = dot.child(prog);
                }
                dot = self.parts.apply_part(CarouselPart::Dot, dot, theme);
                dots_box = dots_box.child(dot);
            }

            let dots_box = self.parts.apply_part(CarouselPart::Dots, dots_box, theme);
            let dots_wrap = match self.dot_position {
                DotPosition::Bottom => row()
                    .w_full()
                    .justify_center()
                    .pin(Some(0.0), None, Some(0.0), Some(12.0))
                    .child(dots_box),
                DotPosition::Top => row()
                    .w_full()
                    .justify_center()
                    .pin(Some(0.0), Some(12.0), Some(0.0), None)
                    .child(dots_box),
                DotPosition::Left => col()
                    .h_full()
                    .justify_center()
                    .pin(Some(12.0), Some(0.0), None, Some(0.0))
                    .child(dots_box),
                DotPosition::Right => col()
                    .h_full()
                    .justify_center()
                    .pin(None, Some(0.0), Some(12.0), Some(0.0))
                    .child(dots_box),
            };
            root = root.child(dots_wrap);
        }
        let root = self.parts.apply_part(CarouselPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}
