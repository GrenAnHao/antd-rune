//! Ant Design `Tooltip` (native `.help()` hover + explicit/colorful dark spotlight popup via
//! `cx.push_popup(...)` and `WidgetStore`-backed uncontrolled click-toggle fallback).

use rune::{Align, Color, Cursor, El, Side, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntTheme;
use crate::types::{Placement, relative_luminance};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TooltipOpenState(bool);

/// Official Ant Design 8×8 rotated 45° popup arrow aligned to all 12 placements.
pub(crate) fn placed_popup_arrow(
    side: Side,
    align: Align,
    fill: Color,
    border: Option<Color>,
) -> El {
    let diag = std::f32::consts::FRAC_PI_4;
    if fill.a < 0.99 && border.is_none() {
        let diamond = |l, t, r, b| el().pin(l, t, r, b).w(8.0).h(8.0).radius(1.5).fill(fill).rotate(diag);
        return match side {
            Side::Top | Side::Bottom => {
                let (top_p, bot_p, d) = if side == Side::Top {
                    (None, Some(-6.0), diamond(Some(3.0), Some(-4.0), None, None))
                } else {
                    (Some(-6.0), None, diamond(Some(3.0), None, None, Some(-4.0)))
                };
                let clip = el().w(14.0).h(6.0).clip_rounded(0.0).child(d);
                let wrap = row().pin(Some(0.0), top_p, Some(0.0), bot_p).h(6.0);
                match align {
                    Align::Start => wrap.pl(10.0).child(clip),
                    Align::End => wrap.justify_end().pr(10.0).child(clip),
                    _ => wrap.justify_center().child(clip),
                }
            }
            Side::Left | Side::Right => {
                let (left_p, right_p, d) = if side == Side::Left {
                    (None, Some(-6.0), diamond(Some(-4.0), Some(3.0), None, None))
                } else {
                    (Some(-6.0), None, diamond(None, Some(3.0), Some(-4.0), None))
                };
                let clip = el().w(6.0).h(14.0).clip_rounded(0.0).child(d);
                let wrap = col().pin(left_p, Some(0.0), right_p, Some(0.0)).w(6.0);
                match align {
                    Align::Start => wrap.pt(8.0).child(clip),
                    Align::End => wrap.justify_end().pb(8.0).child(clip),
                    _ => wrap.justify_center().child(clip),
                }
            }
        };
    }

    let mut diamond = el().w(8.0).h(8.0).radius(1.5).fill(fill).rotate(diag);
    if let Some(bc) = border {
        let sides = match side {
            Side::Top => [0.0, 1.0, 1.0, 0.0],
            Side::Bottom => [1.0, 0.0, 0.0, 1.0],
            Side::Left => [1.0, 1.0, 0.0, 0.0],
            Side::Right => [0.0, 0.0, 1.0, 1.0],
        };
        diamond = diamond.border_sides(sides, bc);
    }

    match side {
        Side::Top | Side::Bottom => {
            let (top_p, bot_p) = if side == Side::Top { (None, Some(-4.0)) } else { (Some(-4.0), None) };
            let wrap = row().pin(Some(0.0), top_p, Some(0.0), bot_p).h(8.0).center_y();
            match align {
                Align::Start => wrap.pl(14.0).child(diamond),
                Align::End => wrap.justify_end().pr(14.0).child(diamond),
                _ => wrap.justify_center().child(diamond),
            }
        }
        Side::Left | Side::Right => {
            let (left_p, right_p) = if side == Side::Left { (None, Some(-4.0)) } else { (Some(-4.0), None) };
            let wrap = col().pin(left_p, Some(0.0), right_p, Some(0.0)).w(8.0).items_center();
            match align {
                Align::Start => wrap.pt(10.0).child(diamond),
                Align::End => wrap.justify_end().pb(10.0).child(diamond),
                _ => wrap.justify_center().child(diamond),
            }
        }
    }
}

/// Ant Design `Tooltip` (native `.help()` hover + explicit/colorful dark spotlight popup via `cx.push_popup(...)`).
pub struct Tooltip {
    key: String,
    title: String,
    open: Option<bool>,
    placement: Placement,
    color: Option<Color>,
    arrow: bool,
    click_toggle: bool,
    mouse_enter_delay: Option<f64>,
    trigger: El,
    on_close: Option<rune::TxHandler>,
}

impl Tooltip {
    pub fn new(key: impl Into<String>, title: impl Into<String>, trigger: El) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            open: None,
            placement: Placement::Top,
            color: None,
            arrow: true,
            click_toggle: false,
            mouse_enter_delay: None,
            trigger,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Custom background color for colorful tooltips (`tooltip/demo/colorful.tsx`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Controls visibility of the 8×8 rotated pointer arrow (`tooltip/demo/arrow.tsx`).
    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    /// Enables uncontrolled click-to-toggle spotlight popup with scrim/Escape close.
    pub fn click_toggle(mut self, enable: bool) -> Self {
        self.click_toggle = enable;
        self
    }

    /// Delay in seconds before showing on hover (`0.1` by default, matching Ant Design).
    pub fn mouse_enter_delay(mut self, secs: f64) -> Self {
        self.mouse_enter_delay = Some(secs.max(0.0));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let trigger_key = format!("{}/trigger", self.key);
        let is_open = if let Some(explicit) = self.open {
            explicit
        } else if self.click_toggle {
            store
                .get::<TooltipOpenState>(scope, &self.key)
                .is_some_and(|st| st.0)
        } else {
            false
        };

        let (side, align) = self.placement.to_side_align();
        let mut trigger = el()
            .key(trigger_key.clone())
            .w_fit()
            .h_fit()
            .help(self.title.clone())
            .help_side(side)
            .help_delay(self.mouse_enter_delay.unwrap_or(0.1))
            .child(self.trigger);

        if self.open.is_none() && self.click_toggle {
            let st = store.clone();
            let sc = scope.to_owned();
            let k = self.key.clone();
            let hit = el()
                .key(format!("{}/hit", self.key))
                .role("button")
                .label(self.title.clone())
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .cursor(Cursor::Pointer)
                .hover_passes_below()
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |_, _| {
                    st.update(&sc, &k, TooltipOpenState::default, |state| {
                        state.0 = !state.0;
                    });
                }));
            trigger = trigger.child(hit);
        }

        if is_open {
            let bg = self.color.unwrap_or(theme.color_bg_spotlight);
            let fg = if let Some(c) = self.color {
                if relative_luminance(c) > 0.62 {
                    theme.color_text
                } else {
                    theme.color_text_light_solid
                }
            } else {
                theme.color_text_light_solid
            };
            let radius = match side {
                Side::Left | Side::Right => theme.border_radius.min(6.0),
                _ => theme.border_radius,
            };

            let close_h = if let Some(ch) = self.on_close {
                Some(ch)
            } else if self.open.is_none() && self.click_toggle {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.set(&sc, &k, TooltipOpenState(false));
                }))
            } else {
                None
            };

            if let Some(ch) = close_h.clone() {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

            let bubble = build_tooltip_bubble(
                &self.key,
                &trigger_key,
                self.title,
                bg,
                fg,
                radius,
                side,
                align,
                self.arrow,
                close_h,
                theme,
            );
            cx.push_popup(bubble);
        }
        trigger
    }
}

#[allow(clippy::too_many_arguments)]
fn build_tooltip_bubble(
    key: &str,
    trigger_key: &str,
    title: String,
    bg: Color,
    fg: Color,
    radius: f32,
    side: Side,
    align: Align,
    arrow: bool,
    close_h: Option<rune::TxHandler>,
    theme: &AntTheme,
) -> El {
    let mut bubble = el()
        .key(format!("{key}/tip"))
        .role("tooltip")
        .min_w(32.0)
        .max_w(250.0)
        .min_h(theme.control_height)
        .h_fit()
        .px(8.0)
        .py(6.0)
        .center_y()
        .radius(radius)
        .fill(bg)
        .anchored_fit(trigger_key.to_owned(), side, align, 10.0)
        .focus_return(trigger_key.to_owned());
    if arrow {
        bubble = bubble.child(placed_popup_arrow(side, align, bg, None));
    }
    bubble = bubble.child(text(title).font(theme.font_base()).color(fg).wrap());
    if let Some(ch) = close_h {
        bubble = bubble.on_escape_handler(ch);
    }
    if theme.motion {
        bubble = bubble.transition(Transition::scale(0.95).combined(Transition::opacity()));
    }
    theme.apply_shadow(bubble, &theme.box_shadow_secondary)
}
