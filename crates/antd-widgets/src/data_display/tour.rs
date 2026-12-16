//! Ant Design v6 `Tour` onboarding guide supporting modal cutout spotlight + smooth `slide_anim`
//! glide (`TourGap`), `non-modal` (`mask = false`), per-step placements, cover, primary type,
//! `actionsRender` & `indicatorsRender` slots, lazy `cx.locale()` labels, `PartModifiers<TourPart>`,
//! `focus_return`, and `WidgetStore` uncontrolled fallback.

#[path = "tour_parts.rs"]
mod tour_parts;

pub use tour_parts::{ActionsRenderInfo, TourGap, TourPart};

use std::rc::Rc;

use rune::{Anim, Color, Cursor, El, Transition, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::theme::AntThemeExt;
use crate::data_display::tooltip::placed_popup_arrow;
use crate::general::Button;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers, Slot};
use crate::types::{ComponentSize, Placement};

use tour_parts::{
    ActionsRenderFn, IndicatorsRenderFn, TourUiState, build_cutout_mask_el, push_target_probes,
    resolve_target_rect, store_bound_target_rect,
};

/// Visual style of `Tour` card (`Default` neutral surface or `Primary` brand surface).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TourType {
    #[default]
    Default,
    Primary,
}

/// One onboarding step in `Tour`.
pub struct TourStep {
    pub title: Slot,
    pub description: Slot,
    pub target_key: Option<String>,
    pub placement: Placement,
    pub cover: Option<El>,
    pub mask: Option<bool>,
    pub mask_color: Option<Color>,
    pub step_type: Option<TourType>,
    pub gap: Option<TourGap>,
}

impl TourStep {
    pub fn new(title: impl Into<Slot>, description: impl Into<Slot>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            target_key: None,
            placement: Placement::BottomLeft,
            cover: None,
            mask: None,
            mask_color: None,
            step_type: None,
            gap: None,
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

    /// Overrides the spotlight gap padding and corner radius for this step (`gap` prop).
    pub fn gap(mut self, gap: TourGap) -> Self {
        self.gap = Some(gap);
        self
    }
}

/// Multi-step onboarding guide (`Tour`) aligned 1:1 with Ant Design v6.
pub struct Tour {
    key: String,
    open: bool,
    current: usize,
    steps: Vec<TourStep>,
    mask: bool,
    mask_color: Option<Color>,
    tour_type: TourType,
    gap: TourGap,
    focus_return_key: Option<String>,
    prev_text: Option<String>,
    next_text: Option<String>,
    finish_text: Option<String>,
    close_aria_label: Option<String>,
    close_icon: Option<IconSource>,
    actions_render: Option<ActionsRenderFn>,
    indicators_render: Option<IndicatorsRenderFn>,
    parts: PartModifiers<TourPart>,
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
            gap: TourGap::default(),
            focus_return_key: None,
            prev_text: None,
            next_text: None,
            finish_text: None,
            close_aria_label: None,
            close_icon: None,
            actions_render: None,
            indicators_render: None,
            parts: PartModifiers::default(),
            on_step: None,
            on_close: None,
        }
    }

    /// Explicitly binds a target element's laid-out rectangle for spotlight highlighting & glide.
    pub fn bind_target(cx: &UiCtx, target_key: impl Into<String>, el: El) -> El {
        let tk = target_key.into();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        el.on_layout_any(move |rect, tx| store_bound_target_rect(&store, &scope, &tk, rect, tx))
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

    /// Configures spotlight padding (`offset_x`/`offset_y`) and corner `radius` (`tour/demo/gap.tsx`).
    pub fn gap(mut self, gap: TourGap) -> Self {
        self.gap = gap;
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

    /// Customizes action buttons (`actionsRender(origin_node, info, cx)`).
    pub fn actions_render(
        mut self,
        f: impl Fn(El, &ActionsRenderInfo, &UiCtx) -> El + 'static,
    ) -> Self {
        self.actions_render = Some(Rc::new(f));
        self
    }

    /// Customizes step indicators (`indicatorsRender(current, total, cx)`).
    pub fn indicators_render(
        mut self,
        f: impl Fn(usize, usize, &UiCtx) -> El + 'static,
    ) -> Self {
        self.indicators_render = Some(Rc::new(f));
        self
    }

    /// Attaches semantic part style/attribute overrides via [`PartModifiers<TourPart>`].
    pub fn parts(mut self, parts: PartModifiers<TourPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_step<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_step = Some(Rc::new(move |s: rune::StateAccess<'_>, idx, tx| {
            f(s.downcast::<S>(), idx, tx)
        }));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let store = cx.store();
        let scope = cx.scope();

        let step_controlled = self.on_step.is_some();
        let open_controlled = self.on_close.is_some();
        let mut ui = store.get::<TourUiState>(scope, &self.key).unwrap_or_default();

        let effective_open = if open_controlled {
            self.open
        } else {
            ui.open.unwrap_or(self.open)
        };
        if !effective_open || self.steps.is_empty() {
            ui.was_open = false;
            ui.had_spotlight = false;
            ui.live_hole.set([0.0; 4]);
            if open_controlled {
                ui.open = Some(self.open);
                ui.current = Some(self.current);
            }
            store.set(scope, &self.key, ui);
            let empty = self.parts.apply_part(TourPart::Root, el().key(self.key), cx.theme());
            return self.parts.apply_root(empty, cx.theme());
        }

        let effective_current = if step_controlled {
            self.current
        } else {
            ui.current.unwrap_or(self.current)
        };

        let mut unique_targets: Vec<String> = Vec::new();
        for s in &self.steps {
            if let Some(ref tk) = s.target_key
                && !unique_targets.iter().any(|x| x == tk)
            {
                unique_targets.push(tk.clone());
            }
        }
        if !unique_targets.is_empty() {
            push_target_probes(cx, &self.key, &unique_targets);
        }

        let theme = cx.theme();
        let locale = cx.locale();
        let total = self.steps.len();
        let idx = effective_current.min(total - 1);
        let step = self.steps.swap_remove(idx);
        let is_primary = step.step_type.unwrap_or(self.tour_type) == TourType::Primary;
        let show_mask = step.mask.unwrap_or(self.mask);
        let mask_bg = step.mask_color.or(self.mask_color).unwrap_or(theme.color_bg_mask);
        let eff_gap = step.gap.unwrap_or(self.gap);

        let target_rect = step
            .target_key
            .as_deref()
            .and_then(|tk| resolve_target_rect(store, scope, &ui, tk));
        let spotlight_rect = target_rect.map(|[tx, ty, tw, th]| {
            [
                (tx - eff_gap.offset_x).max(0.0),
                (ty - eff_gap.offset_y).max(0.0),
                tw + eff_gap.offset_x * 2.0,
                th + eff_gap.offset_y * 2.0,
            ]
        });

        let can_glide = ui.was_open && ui.had_spotlight;
        ui.was_open = true;
        if spotlight_rect.is_some() {
            ui.had_spotlight = true;
        }
        let live_hole = ui.live_hole.clone();
        if let Some(sr) = spotlight_rect
            && !can_glide
        {
            live_hole.set(sr);
        } else if spotlight_rect.is_none() {
            live_hole.set([0.0; 4]);
        }
        store.set(scope, &self.key, ui);

        let card_bg = if is_primary {
            theme.primary.base
        } else {
            theme.color_bg_elevated
        };
        let title_fg = if is_primary {
            theme.color_text_light_solid
        } else {
            theme.color_text
        };
        let desc_fg = if is_primary {
            theme.color_text_light_solid.alpha(0.92)
        } else {
            theme.color_text
        };
        let muted_fg = if is_primary {
            theme.color_text_light_solid.alpha(0.72)
        } else {
            theme.color_text_tertiary
        };
        let sel_tint = theme.primary.base.alpha(0.22);
        let card_w = 320.0;
        let inner_w = card_w - 32.0;

        let make_close_handler = || -> rune::TxHandler {
            if let Some(ref ch) = self.on_close {
                ch.clone()
            } else {
                let st_c = store.clone();
                let sc_c = scope.to_owned();
                let tk_c = self.key.clone();
                rune::TxHandler::from_erased(move |_, _| {
                    st_c.update(&sc_c, &tk_c, TourUiState::default, |st| {
                        st.open = Some(false);
                        st.was_open = false;
                        st.had_spotlight = false;
                    });
                })
            }
        };
        let close_trap_handler = make_close_handler();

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
            .hover_fill(if is_primary {
                Color::WHITE.alpha(0.18)
            } else {
                theme.color_bg_text_hover
            })
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(make_close_handler())
            .child(
                AntIcon::new(close_src)
                    .size(12.0)
                    .color(muted_fg)
                    .group_color(title_fg)
                    .build(cx),
            );
        close_icon = self
            .parts
            .apply_part(TourPart::CloseButton, close_icon, theme);

        let indicator_raw = if let Some(ref ind_fn) = self.indicators_render {
            ind_fn(idx, total, cx)
        } else {
            let mut dots = row().gap(6.0).center_y();
            for i in 0..total {
                let dot_c = if is_primary {
                    if i == idx {
                        Color::WHITE
                    } else {
                        Color::WHITE.alpha(0.35)
                    }
                } else if i == idx {
                    theme.primary.base
                } else {
                    theme.color_fill
                };
                dots = dots.child(el().w(6.0).h(6.0).radius(3.0).fill(dot_c));
            }
            dots
        };
        let indicator = self
            .parts
            .apply_part(TourPart::Indicators, indicator_raw, theme);

        let mut actions_row = row().gap(8.0).center_y();
        let make_step_handler = |target_step: usize| -> rune::TxHandler {
            if let Some(ref sh) = self.on_step {
                let sh_c = sh.clone();
                rune::TxHandler::from_erased(move |s, tx| sh_c(s, target_step, tx))
            } else {
                let st_s = store.clone();
                let sc_s = scope.to_owned();
                let tk_s = self.key.clone();
                rune::TxHandler::from_erased(move |_, _| {
                    st_s.update(&sc_s, &tk_s, TourUiState::default, |st| {
                        st.current = Some(target_step);
                    });
                })
            }
        };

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
            prev = prev.on_press_handler(make_step_handler(idx - 1));
            actions_row = actions_row.child(prev.build(cx));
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
            next = next.on_press_handler(make_close_handler());
        } else {
            next = next.on_press_handler(make_step_handler(idx + 1));
        }
        actions_row = actions_row.child(next.build(cx));

        let actions = if let Some(ref act_fn) = self.actions_render {
            act_fn(
                actions_row,
                &ActionsRenderInfo {
                    current: idx,
                    total,
                },
                cx,
            )
        } else {
            actions_row
        };
        let actions = self.parts.apply_part(TourPart::Actions, actions, theme);

        let a11y_title = step
            .title
            .search_text()
            .unwrap_or("Tour step")
            .to_owned();
        let title_el = step.title.render_text_with(cx, |txt, _| {
            text(txt)
                .grow(1.0)
                .min_w(0.0)
                .font(theme.font_strong())
                .color(title_fg)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap()
        });
        let title_el = self.parts.apply_part(TourPart::Title, title_el, theme);

        let header = self.parts.apply_part(
            TourPart::Header,
            row()
                .key(format!("{}/header", self.key))
                .w(inner_w)
                .pr(if step.cover.is_none() { 26.0 } else { 0.0 })
                .items_start()
                .child(title_el),
            theme,
        );

        let desc_el = step.description.render_text_with(cx, |txt, _| {
            text(txt)
                .w(inner_w)
                .font(theme.font_base())
                .color(desc_fg)
                .selectable(true)
                .selection_color(sel_tint)
                .wrap()
        });
        let desc_el = self
            .parts
            .apply_part(TourPart::Description, desc_el.key(format!("{}/desc", self.key)), theme);

        let footer = self.parts.apply_part(
            TourPart::Footer,
            row()
                .key(format!("{}/footer", self.key))
                .w(inner_w)
                .justify_between()
                .center_y()
                .pt(8.0)
                .child(indicator)
                .child(actions),
            theme,
        );

        let mut card = col()
            .key(format!("{}/card", self.key))
            .role("dialog")
            .label(a11y_title)
            .selection_group(true)
            .w(card_w)
            .h_fit()
            .padding(16.0)
            .gap(8.0)
            .radius(theme.border_radius_lg)
            .fill(card_bg);
        if let Some(cov) = step.cover {
            let cov_box = self.parts.apply_part(
                TourPart::Cover,
                el().key(format!("{}/cover", self.key))
                    .w(inner_w)
                    .pt(26.0)
                    .child(
                        el().w_full()
                            .radius(theme.border_radius)
                            .clip_rounded(theme.border_radius)
                            .child(cov),
                    ),
                theme,
            );
            card = card.child(cov_box);
        }
        card = card
            .child(header)
            .child(desc_el)
            .child(footer)
            .child(close_icon.pin(None, Some(14.0), Some(14.0), None));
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
        card = self.parts.apply_part(TourPart::Card, card, theme);

        if show_mask {
            card = card
                .modal_handler(false, close_trap_handler.clone())
                .on_escape_handler(close_trap_handler);

            let mut mask = el()
                .key(format!("{}/mask", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            if let Some([sx, sy, sw, sh]) = spotlight_rect {
                let mut spot = el()
                    .key(format!("{}/spotlight", self.key))
                    .absolute(sx, sy)
                    .w(sw)
                    .h(sh)
                    .radius(eff_gap.radius)
                    .fill(Color::TRANSPARENT)
                    .transition(Transition::none())
                    .drawn_rect_into(&live_hole)
                    .inert();
                if theme.motion && can_glide {
                    spot = spot
                        .frame_motion(crate::motion::slide_anim(theme))
                        .animated_changes();
                } else {
                    spot = spot.frame_motion(Anim::INSTANT).instant_changes();
                }
                spot = self.parts.apply_part(TourPart::Spotlight, spot, theme);
                mask = mask
                    .child(build_cutout_mask_el(&live_hole, mask_bg, eff_gap.radius))
                    .child(spot);
            } else {
                mask = mask.fill(mask_bg);
            }
            mask = self.parts.apply_part(TourPart::Mask, mask, theme);

            if let Some(target) = step.target_key {
                let (side, align) = step.placement.to_side_align();
                let arrow_border =
                    (theme.dark && !is_primary).then_some(theme.color_border_secondary);
                let arrow = placed_popup_arrow(side, align, card_bg, arrow_border);
                cx.push_modal(mask);
                cx.push_modal(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                cx.push_modal(mask.center().child(card));
            }
        } else {
            card = card.on_escape_handler(close_trap_handler);
            if let Some(target) = step.target_key {
                let (side, align) = step.placement.to_side_align();
                let arrow_border =
                    (theme.dark && !is_primary).then_some(theme.color_border_secondary);
                let arrow = placed_popup_arrow(side, align, card_bg, arrow_border);
                cx.push_popup(card.child(arrow).anchored_fit(target, side, align, 10.0));
            } else {
                cx.push_popup(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .child(card),
                );
            }
        }
        let root = self.parts.apply_part(TourPart::Root, el().key(self.key), theme);
        self.parts.apply_root(root, theme)
    }
}
