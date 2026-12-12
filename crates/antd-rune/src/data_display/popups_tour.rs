//! Ant Design `Image`, `Tooltip`, `Popover`, and `Tour` components (`Data Display`).

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Side, Transition, Tx, col, el, row, text};

use crate::general::Button;
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement, rgba};

/// Official Ant Design 8×8 rotated 45° popup arrow aligned to all 12 placements.
///
/// - For translucent borderless fills (light `Tooltip` `rgba(0,0,0,0.85)`), clips the protruding
///   half strictly outside the bubble edge so there is zero double-blending inside the bubble.
/// - For opaque fills (`Popover`, `Tour`, dark `Tooltip`), overlaps the edge by 4px and strokes
///   only the two outer rotated edges via `.border_sides(...)` for seamless border continuity.
fn placed_popup_arrow(side: Side, align: Align, fill: Color, border: Option<Color>) -> El {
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

// ─────────────────────────────────────────────────────────────────────────────
// AntImage + Lightbox Preview
// ─────────────────────────────────────────────────────────────────────────────

/// Previewable `Image` frame (`AntImage`) with hover preview veil and lightbox modal in `OverlayLayer::modals`.
pub struct AntImage {
    key: String,
    title: String,
    width: f32,
    height: f32,
    preview_open: bool,
    zoom: f32,
    rotation: f32,
    accent: Option<Color>,
    on_open: Option<rune::TxHandler>,
    on_close: Option<rune::TxHandler>,
    on_zoom: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
    on_rotate: Option<Rc<dyn Fn(rune::StateAccess<'_>, f32, &mut Tx)>>,
}

impl AntImage {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: 180.0,
            height: 120.0,
            preview_open: false,
            zoom: 1.0,
            rotation: 0.0,
            accent: None,
            on_open: None,
            on_close: None,
            on_zoom: None,
            on_rotate: None,
        }
    }

    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.width = w;
        self.height = h;
        self
    }

    pub fn preview_open(mut self, open: bool, zoom: f32) -> Self {
        self.preview_open = open;
        self.zoom = zoom.clamp(0.5, 3.0);
        self
    }

    pub fn rotation(mut self, degrees: f32) -> Self {
        self.rotation = degrees;
        self
    }

    pub fn accent(mut self, color: Color) -> Self {
        self.accent = Some(color);
        self
    }

    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_open = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn on_zoom<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_zoom = Some(Rc::new(move |s: rune::StateAccess<'_>, z, tx| f(s.downcast::<S>(), z, tx)));
        self
    }

    pub fn on_rotate<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_rotate = Some(Rc::new(move |s: rune::StateAccess<'_>, d, tx| f(s.downcast::<S>(), d, tx)));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let c1 = self.accent.unwrap_or(theme.primary.base);
        let c2 = theme.info.hover;
        let hover_mask = row()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(theme.border_radius_lg)
            .fill(rgba(0, 0, 0, 0.5))
            .center()
            .gap(6.0)
            .group_opacity(0.0, 1.0)
            .child(AntIcon::new(&crate::icons::EYE).size(15.0).color(Color::WHITE).build(theme))
            .child(text("预览").font(theme.font_base()).color(Color::WHITE));

        let mut thumb = col()
            .key(format!("{}/thumb", self.key))
            .role("button")
            .label(format!("Preview {}", self.title))
            .w(self.width)
            .h(self.height)
            .radius(theme.border_radius_lg)
            .clip_rounded(theme.border_radius_lg)
            .linear_gradient(0.8, &[(0.0, c1), (1.0, c2)])
            .center()
            .gap(6.0)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(AntIcon::new(&crate::icons::PICTURE).size(26.0).color(Color::WHITE).build(theme))
            .child(text(self.title.clone()).font(theme.font_sm()).color(Color::WHITE))
            .child(hover_mask);
        if let Some(oh) = self.on_open {
            thumb = thumb.on_press(oh);
        }

        if self.preview_open {
            let close_h = self.on_close.clone();
            let op_btn = |key: String, lbl: &'static str, glyph: &'static rune::Icon, disabled: bool, h: Option<rune::TxHandler>| {
                let mut ic = AntIcon::new(glyph).size(18.0).color(rgba(255, 255, 255, if disabled { 0.25 } else { 0.75 }));
                if !disabled {
                    ic = ic.group_color(Color::WHITE);
                }
                let mut b = el()
                    .key(key)
                    .role("button")
                    .label(lbl)
                    .w(36.0)
                    .h(36.0)
                    .radius(18.0)
                    .center()
                    .focusable(!disabled)
                    .keyboard_focus_only()
                    .child(ic.build(theme));
                if disabled {
                    b.disabled(true).cursor(Cursor::NotAllowed)
                } else {
                    b = b.hover_group_pointer().hover_fill(rgba(255, 255, 255, 0.14)).cursor(Cursor::Pointer);
                    if let Some(cb) = h { b = b.on_press(cb); }
                    b
                }
            };

            let rot_l = self.on_rotate.clone().map(|rh| {
                let d = self.rotation - 90.0;
                rune::TxHandler::from_erased(move |s, tx| rh(s, d, tx))
            });
            let rot_r = self.on_rotate.map(|rh| {
                let d = self.rotation + 90.0;
                rune::TxHandler::from_erased(move |s, tx| rh(s, d, tx))
            });
            let z_out = self.on_zoom.clone().map(|zh| {
                let z = (self.zoom - 0.25).max(0.5);
                rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx))
            });
            let z_in = self.on_zoom.map(|zh| {
                let z = (self.zoom + 0.25).min(3.0);
                rune::TxHandler::from_erased(move |s, tx| zh(s, z, tx))
            });

            let mut close_btn = el()
                .key(format!("{}/close", self.key))
                .role("button")
                .label("Close preview")
                .pin(None, Some(16.0), Some(16.0), None)
                .w(40.0)
                .h(40.0)
                .radius(20.0)
                .fill(rgba(0, 0, 0, 0.28))
                .hover_group_pointer()
                .hover_fill(rgba(0, 0, 0, 0.48))
                .center()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .child(AntIcon::new(&crate::icons::CLOSE).size(16.0).color(rgba(255, 255, 255, 0.85)).group_color(Color::WHITE).build(theme));
            if let Some(ch) = close_h.clone() {
                close_btn = close_btn.on_press(ch);
            }

            let mut canvas = col()
                .w(self.width * 2.2 * self.zoom)
                .h(self.height * 2.2 * self.zoom)
                .radius(theme.border_radius_lg)
                .linear_gradient(0.8, &[(0.0, c1), (1.0, c2)])
                .rotate(self.rotation.to_radians())
                .center()
                .gap(10.0)
                .child(AntIcon::new(&crate::icons::PICTURE).size(48.0).color(Color::WHITE).build(theme))
                .child(text(format!("{} ({:.0}%)", self.title, self.zoom * 100.0)).font(theme.font_lg_strong()).color(Color::WHITE));
            if theme.motion {
                canvas = canvas.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }

            let toolbar = row()
                .px(20.0)
                .py(6.0)
                .gap(8.0)
                .center_y()
                .radius(100.0)
                .fill(rgba(0, 0, 0, 0.45))
                .child(op_btn(format!("{}/rotl", self.key), "Rotate left", &crate::icons::ROTATE_LEFT, rot_l.is_none(), rot_l))
                .child(op_btn(format!("{}/rotr", self.key), "Rotate right", &crate::icons::ROTATE_RIGHT, rot_r.is_none(), rot_r))
                .child(op_btn(format!("{}/zout", self.key), "Zoom out", &crate::icons::ZOOM_OUT, self.zoom <= 0.501, z_out))
                .child(op_btn(format!("{}/zin", self.key), "Zoom in", &crate::icons::ZOOM_IN, self.zoom >= 2.999, z_in));

            let mut modal = col()
                .key(format!("{}/modal", self.key))
                .role("dialog")
                .label("Image Preview")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(rgba(0, 0, 0, 0.65))
                .center()
                .gap(24.0)
                .child(canvas)
                .child(toolbar)
                .child(close_btn);
            if theme.motion {
                modal = modal.transition(Transition::opacity());
            }
            modal = if let Some(ch) = close_h {
                modal.modal_handler(true, ch.clone()).on_escape_handler(ch)
            } else {
                modal.modal_trap()
            };
            layer.push_modal(modal);
        }

        thumb
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tooltip & Popover
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Tooltip` (native `.help()` or explicit dark spotlight popup in `OverlayLayer::popups`).
pub struct Tooltip {
    key: String,
    title: String,
    open: bool,
    placement: Placement,
    trigger: El,
}

impl Tooltip {
    pub fn new(key: impl Into<String>, title: impl Into<String>, trigger: El) -> Self {
        Self { key: key.into(), title: title.into(), open: false, placement: Placement::Top, trigger }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        let trigger = el().key(trigger_key.clone()).w_fit().h_fit().help(self.title.clone()).child(self.trigger);

        if self.open {
            let (side, align) = self.placement.to_side_align();
            let radius = match side {
                Side::Left | Side::Right => theme.border_radius.min(6.0),
                _ => theme.border_radius,
            };
            let arrow = placed_popup_arrow(side, align, theme.color_bg_spotlight, None);
            let mut bubble = el()
                .key(format!("{}/tip", self.key))
                .role("tooltip")
                .min_w(32.0)
                .max_w(250.0)
                .min_h(theme.control_height)
                .h_fit()
                .px(8.0)
                .py(6.0)
                .center_y()
                .radius(radius)
                .fill(theme.color_bg_spotlight)
                .anchored(trigger_key, side, align, 10.0)
                .child(arrow)
                .child(text(self.title).font(theme.font_base()).color(theme.color_text_light_solid).wrap());
            if theme.motion {
                bubble = bubble.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }
            bubble = theme.apply_shadow(bubble, &theme.box_shadow_secondary);
            layer.push_popup(bubble);
        }
        trigger
    }
}

/// Floating `Popover` card mounted into `OverlayLayer::popups`.
pub struct Popover {
    key: String,
    title: Option<String>,
    content: El,
    width: f32,
    open: bool,
    placement: Placement,
    trigger: El,
    on_close: Option<rune::TxHandler>,
}

impl Popover {
    pub fn new(key: impl Into<String>, trigger: El, content: El) -> Self {
        Self {
            key: key.into(),
            title: None,
            content,
            width: 240.0,
            open: false,
            placement: Placement::Top,
            trigger,
            on_close: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(177.0);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        let trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);

        if self.open {
            if let Some(ch) = self.on_close.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }
            let (side, align) = self.placement.to_side_align();
            let a11y_lbl = self.title.clone().unwrap_or_else(|| "Popover".into());
            let sel_tint = theme.primary.base.alpha(0.22);
            let inner_w = (self.width - 24.0).max(120.0);
            let arrow = placed_popup_arrow(
                side,
                align,
                theme.color_bg_elevated,
                theme.dark.then_some(theme.color_border_secondary),
            );
            let mut card = col()
                .key(format!("{}/card", self.key))
                .role("dialog")
                .label(a11y_lbl)
                .selection_group(true)
                .w(self.width)
                .h_fit()
                .padding(12.0)
                .gap(8.0)
                .radius(theme.border_radius_lg)
                .fill(theme.color_bg_elevated)
                .anchored(trigger_key, side, align, 10.0)
                .child(arrow);
            if theme.motion {
                card = card.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = self.on_close {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow_secondary);

            if let Some(t) = self.title {
                let mut hdr = el().w(inner_w).child(
                    text(t).w_full().font(theme.font_strong()).color(theme.color_text).selectable(true).selection_color(sel_tint).wrap(),
                );
                if theme.wireframe {
                    hdr = hdr.pb(8.0).border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
                card = card.child(hdr);
            }
            card = card.child(col().w(inner_w).child(self.content));
            layer.push_popup(card);
        }
        trigger
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tour
// ─────────────────────────────────────────────────────────────────────────────

/// One onboarding step in `Tour`.
#[derive(Clone)]
pub struct TourStep {
    pub title: String,
    pub description: String,
    pub target_key: Option<String>,
}

impl TourStep {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self { title: title.into(), description: description.into(), target_key: None }
    }

    pub fn target(mut self, key: impl Into<String>) -> Self {
        self.target_key = Some(key.into());
        self
    }
}

/// Multi-step onboarding guide (`Tour`) mounted into `OverlayLayer::modals`.
pub struct Tour {
    key: String,
    open: bool,
    current: usize,
    steps: Vec<TourStep>,
    on_step: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
}

impl Tour {
    pub fn new(key: impl Into<String>, open: bool, current: usize, steps: Vec<TourStep>) -> Self {
        Self { key: key.into(), open, current, steps, on_step: None, on_close: None }
    }

    pub fn on_step<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_step = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| f(s.downcast::<S>(), idx, tx)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) {
        if !self.open || self.steps.is_empty() {
            return;
        }
        let total = self.steps.len();
        let idx = self.current.min(total - 1);
        let step = &self.steps[idx];
        let close_trap = self.on_close.clone();
        let sel_tint = theme.primary.base.alpha(0.22);
        let card_w = 320.0;
        let inner_w = card_w - 32.0;

        let mut close_icon = el()
            .key(format!("{}/close", self.key))
            .role("button")
            .label("Close tour")
            .w(22.0)
            .h(22.0)
            .radius(theme.border_radius_sm)
            .center()
            .hover_group_pointer()
            .hover_fill(theme.color_bg_text_hover)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(AntIcon::new(&crate::icons::CLOSE).size(12.0).color(theme.color_text_tertiary).group_color(theme.color_text).build(theme));
        if let Some(ch) = self.on_close.clone() {
            close_icon = close_icon.on_press(ch);
        }

        let mut dots = row().gap(6.0).center_y();
        for i in 0..total {
            dots = dots.child(el().w(6.0).h(6.0).radius(3.0).fill(if i == idx { theme.primary.base } else { theme.color_fill }));
        }
        let indicator = row()
            .gap(8.0)
            .center_y()
            .child(dots)
            .child(text(format!("{} / {}", idx + 1, total)).font(theme.font_sm()).color(theme.color_text_tertiary));

        let mut actions = row().gap(8.0).center_y();
        if idx > 0 {
            let mut prev = Button::new("Previous").key(format!("{}/prev", self.key)).size(ComponentSize::Small);
            if let Some(sh) = self.on_step.clone() {
                prev = prev.on_press_handler(rune::TxHandler::from_erased(move |s, tx| sh(s, idx - 1, tx)));
            }
            actions = actions.child(prev.build(theme));
        }

        let is_last = idx + 1 == total;
        let mut next = Button::new(if is_last { "Finish" } else { "Next" })
            .key(format!("{}/next", self.key))
            .primary()
            .size(ComponentSize::Small);
        if is_last {
            if let Some(ch) = self.on_close {
                next = next.on_press_handler(ch);
            }
        } else if let Some(sh) = self.on_step {
            next = next.on_press_handler(rune::TxHandler::from_erased(move |s, tx| sh(s, idx + 1, tx)));
        }
        actions = actions.child(next.build(theme));

        let mut card = col()
            .key(format!("{}/card", self.key))
            .role("dialog")
            .label(step.title.clone())
            .selection_group(true)
            .w(card_w)
            .h_fit()
            .padding(16.0)
            .gap(8.0)
            .radius(theme.border_radius_lg)
            .fill(theme.color_bg_elevated)
            .child(
                row()
                    .w(inner_w)
                    .justify_between()
                    .items_start()
                    .gap(8.0)
                    .child(text(step.title.clone()).grow(1.0).min_w(0.0).font(theme.font_strong()).color(theme.color_text).selectable(true).selection_color(sel_tint).wrap())
                    .child(close_icon),
            )
            .child(text(step.description.clone()).w(inner_w).font(theme.font_base()).color(theme.color_text).selectable(true).selection_color(sel_tint).wrap())
            .child(row().w(inner_w).justify_between().center_y().pt(8.0).child(indicator).child(actions));
        if theme.dark {
            card = card.border(1.0, theme.color_border_secondary);
        }
        if theme.motion {
            card = card.transition(Transition::scale(0.95).combined(Transition::opacity()));
        }
        card = theme.apply_shadow(card, &theme.box_shadow_secondary);
        card = if let Some(ch) = close_trap {
            card.modal_handler(false, ch.clone()).on_escape_handler(ch)
        } else {
            card.modal_trap()
        };

        let mask = el().key(format!("{}/mask", self.key)).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(theme.color_bg_mask);
        if let Some(target) = &step.target_key {
            let arrow = placed_popup_arrow(Side::Bottom, Align::Start, theme.color_bg_elevated, theme.dark.then_some(theme.color_border_secondary));
            layer.push_modal(mask);
            layer.push_modal(card.child(arrow).anchored_fit(target.clone(), Side::Bottom, Align::Start, 10.0));
        } else {
            layer.push_modal(mask.center().child(card));
        }
    }
}
