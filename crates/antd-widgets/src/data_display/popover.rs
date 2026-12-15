//! Ant Design `Popover` floating card component emitted via `cx.push_popup(...)` with
//! `.anchored_fit`, viewport/boundary clamping, `PopupTriggerController` hover-bridge delays,
//! nested `hover-with-click` coordination, `MotionPrimitives::popup_transition`, `PopoverPart`,
//! `Slot`, and `WidgetStore` fallback.

use std::rc::Rc;

use rune::{Align, Cursor, El, Tx, col, el, text};

use crate::context::UiCtx;
use crate::data_display::tooltip::placed_popup_arrow;
use crate::primitives::{
    MotionPrimitives, OpenChangeFn, PartModifiers, PopupFrame, PopupTriggerController,
    PopupTriggerMode, PopupTriggerState, Slot,
};
use crate::theme::{AntTheme, AntThemeExt};
use crate::types::Placement;

/// Semantic sub-parts of [`Popover`] customizable via [`PartModifiers<PopoverPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PopoverPart {
    Root,
    Trigger,
    Card,
    Arrow,
    Title,
    Body,
}

/// Trigger interaction mode for [`Popover`] (`Click`, `Hover`, `Focus`, `ContextMenu`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverTrigger {
    #[default]
    Click,
    Hover,
    Focus,
    ContextMenu,
}

impl From<PopoverTrigger> for PopupTriggerMode {
    fn from(value: PopoverTrigger) -> Self {
        match value {
            PopoverTrigger::Click => Self::Click,
            PopoverTrigger::Hover => Self::Hover,
            PopoverTrigger::Focus => Self::Focus,
            PopoverTrigger::ContextMenu => Self::ContextMenu,
        }
    }
}

/// Floating `Popover` card mounted into `UiCtx` popup tier with `.anchored_fit`, scrim, Escape,
/// `focus_return`, optional arrow, hover-bridge delays, and uncontrolled fallback when `.open(...)` is omitted.
pub struct Popover {
    key: String,
    title: Option<Slot>,
    content_el: Option<El>,
    content_slot: Option<Slot>,
    width: f32,
    open: Option<bool>,
    placement: Placement,
    arrow: bool,
    arrow_point_at_center: bool,
    auto_adjust_overflow: bool,
    boundary_key: Option<String>,
    disabled: bool,
    trigger_modes: Vec<PopoverTrigger>,
    mouse_enter_delay: f32,
    mouse_leave_delay: f32,
    trigger: El,
    on_close: Option<rune::TxHandler>,
    on_open_change: Option<OpenChangeFn>,
    parts: PartModifiers<PopoverPart>,
}

impl Popover {
    pub fn new(key: impl Into<String>, trigger: El, content: El) -> Self {
        Self {
            key: key.into(),
            title: None,
            content_el: Some(content),
            content_slot: None,
            width: 240.0,
            open: None,
            placement: Placement::Top,
            arrow: true,
            arrow_point_at_center: false,
            auto_adjust_overflow: true,
            boundary_key: None,
            disabled: false,
            trigger_modes: vec![PopoverTrigger::Click],
            mouse_enter_delay: 0.10,
            mouse_leave_delay: 0.10,
            trigger,
            on_close: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a `Popover` whose body content is rendered lazily via a [`Slot`].
    pub fn with_slot(key: impl Into<String>, trigger: El, content: impl Into<Slot>) -> Self {
        let mut p = Self::new(key, trigger, el());
        p.content_el = None;
        p.content_slot = Some(content.into());
        p
    }

    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn content_slot(mut self, content: impl Into<Slot>) -> Self {
        self.content_el = None;
        self.content_slot = Some(content.into());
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

    pub fn arrow_point_at_center(mut self, center: bool) -> Self {
        self.arrow_point_at_center = center;
        self
    }

    pub fn auto_adjust_overflow(mut self, adjust: bool) -> Self {
        self.auto_adjust_overflow = adjust;
        self
    }

    /// Confines popup collision clamping inside `boundary_key` (`El::anchored_in`).
    pub fn boundary_key(mut self, key: impl Into<String>) -> Self {
        self.boundary_key = Some(key.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn trigger_mode(mut self, mode: PopoverTrigger) -> Self {
        self.trigger_modes = vec![mode];
        self
    }

    /// Configures multiple trigger interaction modes (e.g. `[Hover, Click]`).
    pub fn trigger_modes(mut self, modes: impl IntoIterator<Item = PopoverTrigger>) -> Self {
        self.trigger_modes = modes.into_iter().collect();
        if self.trigger_modes.is_empty() {
            self.trigger_modes.push(PopoverTrigger::Click);
        }
        self
    }

    pub fn mouse_enter_delay(mut self, secs: f32) -> Self {
        self.mouse_enter_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    pub fn mouse_leave_delay(mut self, secs: f32) -> Self {
        self.mouse_leave_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    /// Typed callback invoked when interaction changes the popover open state.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// Attaches a [`PartModifiers<PopoverPart>`] collection for customizing root and sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<PopoverPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a modifier targeting a specific [`PopoverPart`].
    pub fn map_part(mut self, part: PopoverPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let trigger_key = format!("{}/trigger", self.key);
        let controlled = self.open.is_some();
        let modes: Vec<PopupTriggerMode> = self.trigger_modes.iter().copied().map(Into::into).collect();
        let mut ctrl = PopupTriggerController::new(self.key.clone())
            .modes(modes.iter().copied())
            .mouse_enter_delay(self.mouse_enter_delay)
            .mouse_leave_delay(self.mouse_leave_delay)
            .disabled(self.disabled);
        if let Some(oc) = self.on_open_change.clone() {
            ctrl = ctrl.on_open_change_erased(oc);
        }

        let is_open = ctrl.is_open(cx, self.open);
        let trig_state = ctrl.state(cx);
        let has_click = modes.contains(&PopupTriggerMode::Click);
        let has_hover = modes.contains(&PopupTriggerMode::Hover);
        let has_ctx = modes.contains(&PopupTriggerMode::ContextMenu);

        let mut base_trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);
        base_trigger = self.parts.apply_part(PopoverPart::Trigger, base_trigger, theme);

        let title_label = self
            .title
            .as_ref()
            .and_then(Slot::search_text)
            .map(str::to_owned);

        if !self.disabled {
            // Preserve `{key}/hit` for uncontrolled click tests & explicit on_open_change triggers
            // without stealing clicks from controlled child buttons when on_open_change is omitted.
            if has_click && (!controlled || self.on_open_change.is_some()) {
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                let oc = self.on_open_change.clone();
                let cur_open = is_open;
                let hit_lbl = title_label.clone().unwrap_or_else(|| "Toggle popover".into());
                let hit = el()
                    .key(format!("{}/hit", self.key))
                    .role("button")
                    .label(hit_lbl)
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .cursor(Cursor::Pointer)
                    .hover_passes_below()
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(rune::TxHandler::from_erased(move |s, tx| {
                        let mut next = !cur_open;
                        st.update(&sc, &k, PopupTriggerState::default, |state| {
                            if !controlled {
                                next = !state.open;
                                state.open = next;
                            }
                            state.opened_by_hover = false;
                            if !next {
                                state.popup_hovered = false;
                            }
                        });
                        if let Some(cb) = &oc {
                            cb(s, next, tx);
                        }
                    }));
                base_trigger = base_trigger.child(hit);
            }

            let non_click_modes: Vec<PopupTriggerMode> = modes
                .iter()
                .copied()
                .filter(|m| *m != PopupTriggerMode::Click)
                .collect();
            if !non_click_modes.is_empty() {
                let mut attach_ctrl = PopupTriggerController::new(self.key.clone())
                    .modes(non_click_modes)
                    .mouse_enter_delay(self.mouse_enter_delay)
                    .mouse_leave_delay(self.mouse_leave_delay)
                    .disabled(self.disabled);
                if let Some(oc) = self.on_open_change.clone() {
                    attach_ctrl = attach_ctrl.on_open_change_erased(oc);
                }
                base_trigger = attach_ctrl.attach_trigger(cx, base_trigger, is_open, controlled);
            }
        }

        let trigger = PopupFrame::attach_trigger_width_observer(
            base_trigger,
            cx,
            &trigger_key,
            is_open,
        );

        if is_open {
            let close_h = if let Some(ch) = self.on_close.clone() {
                Some(ch)
            } else if !controlled || self.on_open_change.is_some() {
                Some(ctrl.close_handler(cx, controlled, None))
            } else {
                None
            };

            let needs_scrim = !has_hover || trig_state.opened_by_hover == false && (has_click || has_ctx);
            if needs_scrim
                && (has_click || has_ctx || controlled)
                && let Some(ch) = close_h.clone()
            {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

            let (side, align) = self.placement.to_side_align();
            let a11y_lbl = title_label.unwrap_or_else(|| "Popover".into());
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
                .focus_return(trigger_key.clone());

            if !has_hover {
                card = if self.auto_adjust_overflow {
                    card.anchored_fit(trigger_key.clone(), side, align, 10.0)
                } else {
                    card.anchored(trigger_key.clone(), side, align, 10.0)
                };
                if let Some(bk) = &self.boundary_key {
                    card = card.anchored_in(bk.clone());
                }
            }

            if self.arrow {
                let arrow_align = if self.arrow_point_at_center {
                    Align::Center
                } else {
                    align
                };
                let arrow = placed_popup_arrow(
                    side,
                    arrow_align,
                    theme.color_bg_elevated,
                    theme.dark.then_some(theme.color_border_secondary),
                );
                card = card.child(self.parts.apply_part(PopoverPart::Arrow, arrow, theme));
            }
            card = MotionPrimitives::popup_transition(card, self.placement, theme);
            if theme.dark {
                card = card.border(1.0, theme.color_border_secondary);
            }
            if let Some(ch) = close_h {
                card = card.on_escape_handler(ch);
            }
            card = theme.apply_shadow(card, &theme.box_shadow_secondary);

            if let Some(title_slot) = self.title {
                let title_inner = match title_slot {
                    Slot::Text(t) => text(t)
                        .w_full()
                        .font(theme.font_strong())
                        .color(theme.color_text)
                        .selectable(true)
                        .selection_color(sel_tint)
                        .wrap(),
                    Slot::Custom { render, .. } => render(cx),
                };
                let mut hdr = el().w(inner_w).child(title_inner);
                if theme.wireframe {
                    hdr = hdr.pb(8.0).border_sides([0.0, 0.0, 1.0, 0.0], theme.color_split);
                }
                card = card.child(self.parts.apply_part(PopoverPart::Title, hdr, theme));
            }
            let body_content = if let Some(slot) = self.content_slot {
                slot.render_el(cx)
            } else {
                self.content_el.unwrap_or_else(rune::el)
            };
            let body_wrap = self
                .parts
                .apply_part(PopoverPart::Body, col().w(inner_w).child(body_content), theme);
            card = card.child(body_wrap);
            card = self.parts.apply_part(PopoverPart::Card, card, theme);

            if has_hover {
                let mut bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    format!("{}/bridge", self.key),
                    trigger_key,
                    side,
                    align,
                    10.0,
                    controlled,
                    card,
                );
                if let Some(bk) = &self.boundary_key {
                    bridged = bridged.anchored_in(bk.clone());
                }
                cx.push_popup(bridged);
            } else {
                cx.push_popup(card);
            }
        }

        let root = self.parts.apply_part(PopoverPart::Root, trigger, theme);
        self.parts.apply_root(root, theme)
    }
}
