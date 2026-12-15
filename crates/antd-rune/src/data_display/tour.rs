//! Ant Design `Tour` onboarding guide supporting per-step placements, cover, modal/non-modal mask,
//! custom mask color, primary type, lazy `cx.locale()` navigation buttons, and focus return.

use std::rc::Rc;

use rune::{Color, Cursor, El, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::data_display::tooltip::placed_popup_arrow;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{ComponentSize, Placement};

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
/// custom mask color, primary type, lazy `cx.locale()` buttons, and focus return.
pub struct Tour {
    key: String,
    open: bool,
    current: usize,
    steps: Vec<TourStep>,
    mask: bool,
    mask_color: Option<Color>,
    tour_type: TourType,
    focus_return_key: Option<String>,
    prev_text: Option<String>,
    next_text: Option<String>,
    finish_text: Option<String>,
    close_aria_label: Option<String>,
    close_icon: Option<IconSource>,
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
            prev_text: None,
            next_text: None,
            finish_text: None,
            close_aria_label: None,
            close_icon: None,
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

    /// Overrides the `"Previous"` step button label (defaults to `cx.locale().tour.previous`).
    pub fn prev_text(mut self, label: impl Into<String>) -> Self {
        self.prev_text = Some(label.into());
        self
    }

    /// Overrides the `"Next"` step button label (defaults to `cx.locale().tour.next`).
    pub fn next_text(mut self, label: impl Into<String>) -> Self {
        self.next_text = Some(label.into());
        self
    }

    /// Overrides the `"Finish"` step button label (defaults to `cx.locale().tour.finish`).
    pub fn finish_text(mut self, label: impl Into<String>) -> Self {
        self.finish_text = Some(label.into());
        self
    }

    /// Overrides the close button accessible label (defaults to `cx.locale().common.close`).
    pub fn close_aria_label(mut self, label: impl Into<String>) -> Self {
        self.close_aria_label = Some(label.into());
        self
    }

    /// Customizes the tour close icon (defaults to `CloseOutlined`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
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

    pub fn build(mut self, cx: &UiCtx) -> El {
        if !self.open || self.steps.is_empty() {
            return el();
        }
        let theme = cx.theme();
        let locale = cx.locale();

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

        let close_lbl = self
            .close_aria_label
            .unwrap_or_else(|| locale.common.close.clone());
        let close_src = self
            .close_icon
            .unwrap_or_else(|| (&crate::icons::CLOSE).into());
        let mut close_icon = el()
            .key(format!("{}/close", self.key))
            .role("button")
            .label(close_lbl)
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
                AntIcon::new(close_src)
                    .size(12.0)
                    .color(muted_fg)
                    .group_color(title_fg)
                    .build(cx),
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
            let prev_lbl = self
                .prev_text
                .unwrap_or_else(|| locale.tour.previous.clone());
            let mut prev = Button::new(prev_lbl)
                .key(format!("{}/prev", self.key))
                .size(ComponentSize::Small);
            if is_primary {
                prev = prev.ghost(true);
            }
            if let Some(sh) = self.on_step.clone() {
                prev = prev.on_press_handler(rune::TxHandler::from_erased(move |s, tx| sh(s, idx - 1, tx)));
            }
            actions = actions.child(prev.build(cx));
        }

        let is_last = idx + 1 == total;
        let next_lbl = if is_last {
            self.finish_text
                .unwrap_or_else(|| locale.tour.finish.clone())
        } else {
            self.next_text
                .unwrap_or_else(|| locale.tour.next.clone())
        };
        let mut next = Button::new(next_lbl)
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
        actions = actions.child(next.build(cx));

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
                cx.push_modal(mask);
                cx.push_modal(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                cx.push_modal(mask.center().child(card));
            }
        } else {
            if let Some(ch) = close_trap {
                card = card.on_escape_handler(ch);
            }
            if let Some(target) = step.target_key {
                let (side, align) = step.placement.to_side_align();
                let arrow_border = (theme.dark && !is_primary).then_some(theme.color_border_secondary);
                let arrow = placed_popup_arrow(side, align, card_bg, arrow_border);
                cx.push_popup(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                cx.push_popup(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().child(card));
            }
        }
        el()
    }
}
