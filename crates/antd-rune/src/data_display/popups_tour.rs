//! Ant Design `Tooltip`, `Popover`, and `Tour` components (`Data Display`), plus `AntImage` re-export.
//!
//! Enforces zero-drift `.w_fit()` triggers, `.anchored_fit(...)`, scrim dismissal, `Escape`, `focus_return`,
//! and uncontrolled fallback state.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Side, Transition, Tx, col, el, row, text};

pub use crate::data_display::image::{AntImage, clear_image_cache};
use crate::general::Button;
use crate::icons::AntIcon;
use crate::overlay::OverlayLayer;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, Placement, relative_luminance};

thread_local! {
    static POPOVER_UI: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    static TOOLTIP_UI: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Popover` / `Tooltip` state caches (for tests).
pub fn clear_popup_cache() {
    POPOVER_UI.with(|m| m.borrow_mut().clear());
    TOOLTIP_UI.with(|m| m.borrow_mut().clear());
}

/// Official Ant Design 8×8 rotated 45° popup arrow aligned to all 12 placements.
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
// Tooltip
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Tooltip` (native `.help()` hover + explicit/colorful dark spotlight popup in `OverlayLayer::popups`).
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

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        let is_open = if let Some(explicit) = self.open {
            explicit
        } else if self.click_toggle {
            TOOLTIP_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or(false))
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
                    TOOLTIP_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let cur = map.get(&k).copied().unwrap_or(false);
                        map.insert(k.clone(), !cur);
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
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    TOOLTIP_UI.with(|m| {
                        m.borrow_mut().insert(k.clone(), false);
                    });
                }))
            } else {
                None
            };

            if let Some(ch) = close_h.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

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
                .fill(bg)
                .anchored_fit(trigger_key.clone(), side, align, 10.0)
                .focus_return(trigger_key);
            if self.arrow {
                bubble = bubble.child(placed_popup_arrow(side, align, bg, None));
            }
            bubble = bubble.child(text(self.title).font(theme.font_base()).color(fg).wrap());
            if let Some(ch) = close_h {
                bubble = bubble.on_escape_handler(ch);
            }
            if theme.motion {
                bubble = bubble.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }
            bubble = theme.apply_shadow(bubble, &theme.box_shadow_secondary);
            layer.push_popup(bubble);
        }
        trigger
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Popover
// ─────────────────────────────────────────────────────────────────────────────

/// Trigger interaction mode for `Popover` (`Click`, `Hover`, `Focus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverTrigger {
    #[default]
    Click,
    Hover,
    Focus,
}

/// Floating `Popover` card mounted into `OverlayLayer::popups` with `.anchored_fit`, scrim, Escape,
/// `focus_return`, optional arrow, and uncontrolled click fallback when `.open(...)` is omitted.
pub struct Popover {
    key: String,
    title: Option<String>,
    content: El,
    width: f32,
    open: Option<bool>,
    placement: Placement,
    arrow: bool,
    trigger_mode: PopoverTrigger,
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
            open: None,
            placement: Placement::Top,
            arrow: true,
            trigger_mode: PopoverTrigger::Click,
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
        self.open = Some(open);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    pub fn trigger_mode(mut self, mode: PopoverTrigger) -> Self {
        self.trigger_mode = mode;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, theme: &AntTheme, layer: &mut OverlayLayer) -> El {
        let trigger_key = format!("{}/trigger", self.key);
        let uncontrolled = self.open.is_none();
        let is_open = self.open.unwrap_or_else(|| {
            POPOVER_UI.with(|m| m.borrow().get(&self.key).copied().unwrap_or(false))
        });

        let mut trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);
        if uncontrolled {
            let k = self.key.clone();
            let hit_lbl = self.title.clone().unwrap_or_else(|| "Toggle popover".into());
            let hit = el()
                .key(format!("{}/hit", self.key))
                .role("button")
                .label(hit_lbl)
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .cursor(Cursor::Pointer)
                .hover_passes_below()
                .focusable(true)
                .keyboard_focus_only()
                .on_press(rune::TxHandler::from_erased(move |_, _| {
                    POPOVER_UI.with(|m| {
                        let mut map = m.borrow_mut();
                        let cur = map.get(&k).copied().unwrap_or(false);
                        map.insert(k.clone(), !cur);
                    });
                }));
            trigger = trigger.child(hit);
        }
        if self.trigger_mode == PopoverTrigger::Hover {
            if let Some(t) = &self.title {
                trigger = trigger.help(t.clone());
            }
        }

        if is_open {
            let close_h = if let Some(ch) = self.on_close {
                Some(ch)
            } else if uncontrolled {
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    POPOVER_UI.with(|m| {
                        m.borrow_mut().insert(k.clone(), false);
                    });
                }))
            } else {
                None
            };

            if let Some(ch) = close_h.clone() {
                layer.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }
            let (side, align) = self.placement.to_side_align();
            let a11y_lbl = self.title.clone().unwrap_or_else(|| "Popover".into());
            let sel_tint = theme.primary.base.alpha(0.22);
            let inner_w = (self.width - 24.0).max(120.0);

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
                .anchored_fit(trigger_key.clone(), side, align, 10.0)
                .focus_return(trigger_key);
            if self.arrow {
                let arrow = placed_popup_arrow(
                    side,
                    align,
                    theme.color_bg_elevated,
                    theme.dark.then_some(theme.color_border_secondary),
                );
                card = card.child(arrow);
            }
            if theme.motion {
                card = card.transition(Transition::scale(0.95).combined(Transition::opacity()));
            }
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = close_h {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow_secondary);

            if let Some(t) = self.title {
                let mut hdr = el().w(inner_w).child(
                    text(t)
                        .w_full()
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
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

/// Visual style of `Tour` card (`Default` neutral surface or `Primary` brand surface).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TourType {
    #[default]
    Default,
    Primary,
}

/// One onboarding step in `Tour`.
pub struct TourStep {
    pub title: String,
    pub description: String,
    pub target_key: Option<String>,
    pub placement: Placement,
    pub cover: Option<El>,
    pub mask: Option<bool>,
    pub mask_color: Option<Color>,
    pub step_type: Option<TourType>,
}

impl TourStep {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            target_key: None,
            placement: Placement::BottomLeft,
            cover: None,
            mask: None,
            mask_color: None,
            step_type: None,
        }
    }

    pub fn target(mut self, key: impl Into<String>) -> Self {
        self.target_key = Some(key.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn cover(mut self, cover: El) -> Self {
        self.cover = Some(cover);
        self
    }

    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = Some(mask);
        self
    }

    pub fn mask_color(mut self, color: Color) -> Self {
        self.mask = Some(true);
        self.mask_color = Some(color);
        self
    }

    pub fn step_type(mut self, ty: TourType) -> Self {
        self.step_type = Some(ty);
        self
    }
}

/// Multi-step onboarding guide (`Tour`) supporting per-step placements, cover, modal/non-modal mask,
/// custom mask color, primary type, and focus return.
pub struct Tour {
    key: String,
    open: bool,
    current: usize,
    steps: Vec<TourStep>,
    mask: bool,
    mask_color: Option<Color>,
    tour_type: TourType,
    focus_return_key: Option<String>,
    on_step: Option<Rc<dyn Fn(rune::StateAccess<'_>, usize, &mut Tx)>>,
    on_close: Option<rune::TxHandler>,
}

impl Tour {
    pub fn new(key: impl Into<String>, open: bool, current: usize, steps: Vec<TourStep>) -> Self {
        Self {
            key: key.into(),
            open,
            current,
            steps,
            mask: true,
            mask_color: None,
            tour_type: TourType::Default,
            focus_return_key: None,
            on_step: None,
            on_close: None,
        }
    }

    /// Enables or disables the modal mask (`false` = non-modal tour, `tour/demo/non-modal.tsx`).
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    pub fn mask_color(mut self, color: Color) -> Self {
        self.mask = true;
        self.mask_color = Some(color);
        self
    }

    pub fn tour_type(mut self, ty: TourType) -> Self {
        self.tour_type = ty;
        self
    }

    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return_key = Some(key.into());
        self
    }

    pub fn on_step<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_step = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| f(s.downcast::<S>(), idx, tx)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, theme: &AntTheme, layer: &mut OverlayLayer) {
        if !self.open || self.steps.is_empty() {
            return;
        }
        let total = self.steps.len();
        let idx = self.current.min(total - 1);
        let step = self.steps.swap_remove(idx);
        let is_primary = step.step_type.unwrap_or(self.tour_type) == TourType::Primary;
        let show_mask = step.mask.unwrap_or(self.mask);
        let mask_bg = step.mask_color.or(self.mask_color).unwrap_or(theme.color_bg_mask);

        let card_bg = if is_primary { theme.primary.base } else { theme.color_bg_elevated };
        let title_fg = if is_primary { theme.color_text_light_solid } else { theme.color_text };
        let desc_fg = if is_primary { theme.color_text_light_solid.alpha(0.92) } else { theme.color_text };
        let muted_fg = if is_primary { theme.color_text_light_solid.alpha(0.72) } else { theme.color_text_tertiary };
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
            .hover_fill(if is_primary { Color::WHITE.alpha(0.18) } else { theme.color_bg_text_hover })
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .child(
                AntIcon::new(&crate::icons::CLOSE)
                    .size(12.0)
                    .color(muted_fg)
                    .group_color(title_fg)
                    .build(theme),
            );
        if let Some(ch) = self.on_close.clone() {
            close_icon = close_icon.on_press(ch);
        }

        let mut dots = row().gap(6.0).center_y();
        for i in 0..total {
            let dot_c = if is_primary {
                if i == idx { Color::WHITE } else { Color::WHITE.alpha(0.35) }
            } else if i == idx {
                theme.primary.base
            } else {
                theme.color_fill
            };
            dots = dots.child(el().w(6.0).h(6.0).radius(3.0).fill(dot_c));
        }
        let indicator = row()
            .gap(8.0)
            .center_y()
            .child(dots)
            .child(text(format!("{} / {}", idx + 1, total)).font(theme.font_sm()).color(muted_fg));

        let mut actions = row().gap(8.0).center_y();
        if idx > 0 {
            let mut prev = Button::new("Previous")
                .key(format!("{}/prev", self.key))
                .size(ComponentSize::Small);
            if is_primary {
                prev = prev.ghost(true);
            }
            if let Some(sh) = self.on_step.clone() {
                prev = prev.on_press_handler(rune::TxHandler::from_erased(move |s, tx| sh(s, idx - 1, tx)));
            }
            actions = actions.child(prev.build(theme));
        }

        let is_last = idx + 1 == total;
        let mut next = Button::new(if is_last { "Finish" } else { "Next" })
            .key(format!("{}/next", self.key))
            .size(ComponentSize::Small);
        if !is_primary {
            next = next.primary();
        }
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
            .fill(card_bg);
        if let Some(cov) = step.cover {
            card = card.child(el().w(inner_w).radius(theme.border_radius).clip_rounded(theme.border_radius).child(cov));
        }
        card = card
            .child(
                row()
                    .w(inner_w)
                    .justify_between()
                    .items_start()
                    .gap(8.0)
                    .child(
                        text(step.title)
                            .grow(1.0)
                            .min_w(0.0)
                            .font(theme.font_strong())
                            .color(title_fg)
                            .selectable(true)
                            .selection_color(sel_tint)
                            .wrap(),
                    )
                    .child(close_icon),
            )
            .child(
                text(step.description)
                    .w(inner_w)
                    .font(theme.font_base())
                    .color(desc_fg)
                    .selectable(true)
                    .selection_color(sel_tint)
                    .wrap(),
            )
            .child(row().w(inner_w).justify_between().center_y().pt(8.0).child(indicator).child(actions));
        if theme.dark && !is_primary {
            card = card.border(1.0, theme.color_border_secondary);
        }
        if theme.motion {
            card = card.transition(Transition::scale(0.95).combined(Transition::opacity()));
        }
        if let Some(fk) = self.focus_return_key {
            card = card.focus_return(fk);
        }
        card = theme.apply_shadow(card, &theme.box_shadow_secondary);

        if show_mask {
            card = if let Some(ch) = close_trap {
                card.modal_handler(false, ch.clone()).on_escape_handler(ch)
            } else {
                card.modal_trap()
            };
            let mask = el()
                .key(format!("{}/mask", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(mask_bg);
            if let Some(target) = step.target_key {
                let (side, align) = step.placement.to_side_align();
                let arrow_border = (theme.dark && !is_primary).then_some(theme.color_border_secondary);
                let arrow = placed_popup_arrow(side, align, card_bg, arrow_border);
                layer.push_modal(mask);
                layer.push_modal(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                layer.push_modal(mask.center().child(card));
            }
        } else {
            if let Some(ch) = close_trap {
                card = card.on_escape_handler(ch);
            }
            if let Some(target) = step.target_key {
                let (side, align) = step.placement.to_side_align();
                let arrow_border = (theme.dark && !is_primary).then_some(theme.color_border_secondary);
                let arrow = placed_popup_arrow(side, align, card_bg, arrow_border);
                layer.push_popup(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                layer.push_popup(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(card));
            }
        }
    }
}
