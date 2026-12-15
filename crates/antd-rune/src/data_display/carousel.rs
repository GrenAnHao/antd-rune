//! Ant Design `Carousel` (arrows, 4 dot positions, fade, autoplay badge, `WidgetStore` fallback).

use std::rc::Rc;

use rune::{Color, Cursor, El, LoopSpec, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::rgba;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CarouselIndexState(usize);

/// Indicator placement for `Carousel` (`Top`, `Bottom`, `Left`, `Right`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DotPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Slide `Carousel` with configurable arrows, 4 dot positions, fade transition, autoplay indicator,
/// and `WidgetStore`-backed uncontrolled fallback.
pub struct Carousel {
    key: String,
    active: usize,
    slides: Vec<El>,
    height: f32,
    arrows: bool,
    dots: bool,
    dot_position: DotPosition,
    autoplay: bool,
    fade: bool,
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
            dots: true,
            dot_position: DotPosition::Bottom,
            autoplay: false,
            fade: false,
            on_change: None,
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

    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx);
        }));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let len = self.slides.len().max(1);
        let effective_active = if self.on_change.is_some() {
            self.active
        } else {
            store
                .get::<CarouselIndexState>(scope, &self.key)
                .map_or(self.active, |st| st.0)
        };
        let cur = effective_active % len;
        let active_el = self.slides.drain(..).nth(cur).unwrap_or_else(el).w_full().h_full();
        let active_el = if self.fade && theme.motion {
            el().key(format!("{}/slide-{cur}", self.key))
                .w_full()
                .h_full()
                .animated_changes()
                .transition(Transition::opacity())
                .child(active_el.instant_changes())
        } else {
            active_el
        };

        let prev_idx = (cur + len - 1) % len;
        let next_idx = (cur + 1) % len;

        let st_chg = store.clone();
        let sc_chg = scope.to_owned();
        let k_chg = self.key.clone();
        let user_chg = self.on_change.clone();
        let emit_change: Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)> = Rc::new(move |s, idx, tx| {
            if let Some(cb) = &user_chg {
                cb(s, idx, tx);
            } else {
                st_chg.set(&sc_chg, &k_chg, CarouselIndexState(idx));
            }
        });

        let mut root = el()
            .key(self.key.clone())
            .w_full()
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_soft(0.0)
            .child(active_el);

        if self.arrows {
            let nav_arrow = |sub: &str, glyph: IconSource, target: usize| {
                let ec = emit_change.clone();
                el()
                    .key(format!("{}/{sub}", self.key))
                    .role("button")
                    .label(sub.to_owned())
                    .w(28.0)
                    .h(28.0)
                    .radius(14.0)
                    .center()
                    .fill(rgba(0, 0, 0, 0.25))
                    .hover_fill(rgba(0, 0, 0, 0.50))
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, target, tx)))
                    .child(
                        AntIcon::new(glyph)
                            .size(13.0)
                            .color(Color::WHITE.alpha(0.78))
                            .group_color(Color::WHITE)
                            .build(cx),
                    )
            };
            root = root
                .child(
                    nav_arrow("prev", (&crate::icons::LEFT).into(), prev_idx)
                        .pin(Some(10.0), Some(self.height * 0.5 - 14.0), None, None),
                )
                .child(
                    nav_arrow("next", (&crate::icons::RIGHT).into(), next_idx)
                        .pin(None, Some(self.height * 0.5 - 14.0), Some(10.0), None),
                );
        }

        if self.autoplay {
            let mut pulse = el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_light_solid);
            if theme.motion {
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
                    .child(text("Auto").font(rune::TextStyle::new(11.0, 500.0)).color(Color::WHITE)),
            );
        }

        if self.dots {
            let vertical = matches!(self.dot_position, DotPosition::Left | DotPosition::Right);
            let mut dots_box = if vertical { col().gap(8.0).items_center() } else { row().gap(8.0).center_y() };
            for i in 0..len {
                let is_cur = i == cur;
                let ec = emit_change.clone();
                let (dw, dh) = if vertical {
                    (3.0, if is_cur { 24.0 } else { 16.0 })
                } else {
                    (if is_cur { 24.0 } else { 16.0 }, 3.0)
                };
                let mut dot = el()
                    .key(format!("{}/dot-{i}", self.key))
                    .role("button")
                    .label(format!("Slide {}", i + 1))
                    .w(dw)
                    .h(dh)
                    .radius(1.5)
                    .fill(if is_cur {
                        theme.color_text_light_solid
                    } else {
                        Color::WHITE.alpha(0.35)
                    })
                    .hover_fill(if is_cur {
                        theme.color_text_light_solid
                    } else {
                        Color::WHITE.alpha(0.75)
                    })
                    .motion(rune::tok::motion::SNAPPY)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| ec(s, i, tx)));
                if theme.motion {
                    dot = dot.animated_changes();
                }
                dots_box = dots_box.child(dot);
            }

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
        root
    }
}
