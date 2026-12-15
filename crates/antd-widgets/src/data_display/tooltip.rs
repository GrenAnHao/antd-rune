//! Ant Design `Tooltip` (native `.help()` hover + explicit/colorful/group-shared/multi-trigger
//! dark spotlight popup via `cx.push_popup(...)`, `PopupTriggerController`, `MotionPrimitives`,
//! and `WidgetStore`).

use rune::{Align, Color, Cursor, El, Side, Tx, col, el, row, text};

use crate::context::UiCtx;
use crate::primitives::{
    MotionPrimitives, OpenChangeFn, PartModifiers, PopupFrame, PopupTriggerController,
    PopupTriggerMode, Slot,
};
use crate::theme::{AntTheme, AntThemeExt};
use crate::types::{Placement, relative_luminance};

/// Semantic sub-parts of [`Tooltip`] customizable via [`PartModifiers<TooltipPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TooltipPart {
    Root,
    Trigger,
    Popup,
    Arrow,
    Content,
}

/// Trigger interaction mode for [`Tooltip`] (`Hover`, `Click`, `Focus`, `ContextMenu`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipTrigger {
    #[default]
    Hover,
    Click,
    Focus,
    ContextMenu,
}

impl From<TooltipTrigger> for PopupTriggerMode {
    fn from(value: TooltipTrigger) -> Self {
        match value {
            TooltipTrigger::Hover => Self::Hover,
            TooltipTrigger::Click => Self::Click,
            TooltipTrigger::Focus => Self::Focus,
            TooltipTrigger::ContextMenu => Self::ContextMenu,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TooltipGroupState {
    active_item: Option<String>,
    hovered_items: Vec<String>,
}

/// Convenience factory sharing a smooth-glide group key across sibling [`Tooltip`] triggers
/// (`tooltip/demo/smooth-transition.tsx`).
#[derive(Clone, Debug)]
pub struct TooltipGroup {
    group_key: String,
    mouse_enter_delay: f64,
    mouse_leave_delay: f64,
}

impl TooltipGroup {
    pub fn new(group_key: impl Into<String>) -> Self {
        Self {
            group_key: group_key.into(),
            mouse_enter_delay: 0.1,
            mouse_leave_delay: 0.15,
        }
    }

    pub fn mouse_enter_delay(mut self, secs: f64) -> Self {
        self.mouse_enter_delay = secs.max(0.0);
        self
    }

    pub fn mouse_leave_delay(mut self, secs: f64) -> Self {
        self.mouse_leave_delay = secs.max(0.0);
        self
    }

    /// Creates a member [`Tooltip`] bound to this shared-transition group.
    pub fn tooltip(&self, key: impl Into<String>, title: impl Into<Slot>, trigger: El) -> Tooltip {
        Tooltip::new(key, title, trigger)
            .group(self.group_key.clone())
            .mouse_enter_delay(self.mouse_enter_delay)
            .mouse_leave_delay(self.mouse_leave_delay)
    }
}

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

/// Ant Design `Tooltip` (native `.help()` hover + explicit/colorful/group-shared dark spotlight popup via `cx.push_popup(...)`).
pub struct Tooltip {
    key: String,
    title: Option<Slot>,
    open: Option<bool>,
    placement: Placement,
    color: Option<Color>,
    arrow: bool,
    arrow_point_at_center: bool,
    auto_adjust_overflow: bool,
    click_toggle: bool,
    disabled: bool,
    gpu_popup: bool,
    max_width: f32,
    group: Option<String>,
    boundary_key: Option<String>,
    triggers: Vec<TooltipTrigger>,
    triggers_custom: bool,
    mouse_enter_delay: Option<f64>,
    mouse_leave_delay: Option<f64>,
    trigger: El,
    on_close: Option<rune::TxHandler>,
    on_open_change: Option<OpenChangeFn>,
    parts: PartModifiers<TooltipPart>,
}

impl Tooltip {
    pub fn new(key: impl Into<String>, title: impl Into<Slot>, trigger: El) -> Self {
        Self {
            key: key.into(),
            title: Some(title.into()),
            open: None,
            placement: Placement::Top,
            color: None,
            arrow: true,
            arrow_point_at_center: false,
            auto_adjust_overflow: true,
            click_toggle: false,
            disabled: false,
            gpu_popup: false,
            max_width: 250.0,
            group: None,
            boundary_key: None,
            triggers: vec![TooltipTrigger::Hover],
            triggers_custom: false,
            mouse_enter_delay: None,
            mouse_leave_delay: None,
            trigger,
            on_close: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a `Tooltip` whose title may be `None` (suppresses tooltip when empty, matching `tooltip/demo/disabled.tsx`).
    pub fn optional(key: impl Into<String>, title: Option<Slot>, trigger: El) -> Self {
        let mut tip = Self::new(key, "", trigger);
        tip.title = title;
        tip
    }

    /// Overrides or clears the tooltip title slot (`None` hides the tooltip).
    pub fn title_opt(mut self, title: Option<Slot>) -> Self {
        self.title = title;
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

    /// Points the tooltip arrow toward the center of the trigger element (`tooltip/demo/arrow.tsx`).
    pub fn arrow_point_at_center(mut self, center: bool) -> Self {
        self.arrow_point_at_center = center;
        self
    }

    /// Whether to flip/shift the popup automatically inside viewport or boundary bounds (default `true`).
    pub fn auto_adjust_overflow(mut self, adjust: bool) -> Self {
        self.auto_adjust_overflow = adjust;
        self
    }

    /// Enables uncontrolled click-to-toggle spotlight popup with scrim/Escape close.
    pub fn click_toggle(mut self, enable: bool) -> Self {
        self.click_toggle = enable;
        self
    }

    /// Suppresses tooltip emission when `disabled == true` (trigger remains interactive).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Forces rich GPU popup rendering (`cx.push_popup`) even for plain hover tooltips.
    pub fn gpu_popup(mut self, force: bool) -> Self {
        self.gpu_popup = force;
        self
    }

    /// Sets maximum popup bubble width in logical points (default `250.0`).
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.max(48.0);
        self
    }

    /// Shares a single floating tooltip bubble across peer triggers (`tooltip/demo/smooth-transition.tsx`).
    pub fn group(mut self, group_key: impl Into<String>) -> Self {
        self.group = Some(group_key.into());
        self
    }

    /// Confines popup collision adjustment inside the element keyed `boundary_key` (`El::anchored_in`).
    pub fn boundary_key(mut self, key: impl Into<String>) -> Self {
        self.boundary_key = Some(key.into());
        self
    }

    /// Sets a single trigger interaction mode (`Hover`, `Click`, `Focus`, `ContextMenu`).
    pub fn trigger_mode(mut self, mode: TooltipTrigger) -> Self {
        self.triggers = vec![mode];
        self.triggers_custom = true;
        self
    }

    /// Sets multiple trigger interaction modes.
    pub fn triggers(mut self, modes: impl IntoIterator<Item = TooltipTrigger>) -> Self {
        self.triggers = modes.into_iter().collect();
        if self.triggers.is_empty() {
            self.triggers.push(TooltipTrigger::Hover);
        }
        self.triggers_custom = true;
        self
    }

    /// Delay in seconds before showing on hover (`0.1` by default, matching Ant Design).
    pub fn mouse_enter_delay(mut self, secs: f64) -> Self {
        self.mouse_enter_delay = Some(secs.max(0.0));
        self
    }

    /// Delay in seconds before hiding after pointer leave (`0.1` by default).
    pub fn mouse_leave_delay(mut self, secs: f64) -> Self {
        self.mouse_leave_delay = Some(secs.max(0.0));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    /// Typed callback invoked when interaction opens or closes the tooltip.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// Attaches a [`PartModifiers<TooltipPart>`] collection for customizing root and sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<TooltipPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Appends a modifier targeting a specific [`TooltipPart`].
    pub fn map_part(mut self, part: TooltipPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let trigger_key = format!("{}/trigger", self.key);

        let title_slot = self.title.filter(|slot| match slot {
            Slot::Text(s) => !s.trim().is_empty(),
            Slot::Custom { .. } => true,
        });

        let mut base_trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);
        base_trigger = self.parts.apply_part(TooltipPart::Trigger, base_trigger, theme);

        let Some(title_slot) = title_slot.filter(|_| !self.disabled) else {
            let root = self.parts.apply_part(TooltipPart::Root, base_trigger, theme);
            return self.parts.apply_root(root, theme);
        };

        let is_slot_custom = matches!(title_slot, Slot::Custom { .. });
        let use_gpu = self.gpu_popup
            || self.open.is_some()
            || self.group.is_some()
            || self.color.is_some()
            || !self.arrow
            || self.arrow_point_at_center
            || self.boundary_key.is_some()
            || !self.auto_adjust_overflow
            || self.click_toggle
            || self.triggers_custom
            || self.mouse_leave_delay.is_some()
            || self.on_open_change.is_some()
            || is_slot_custom;

        let (side, align) = self.placement.to_side_align();
        let enter_secs = self.mouse_enter_delay.unwrap_or(0.1) as f32;
        let leave_secs = self.mouse_leave_delay.unwrap_or(0.1) as f32;

        if !use_gpu {
            if let Some(plain) = title_slot.search_text() {
                base_trigger = base_trigger
                    .help(plain.to_owned())
                    .help_side(side)
                    .help_delay(self.mouse_enter_delay.unwrap_or(0.1));
            }
            let root = self.parts.apply_part(TooltipPart::Root, base_trigger, theme);
            return self.parts.apply_root(root, theme);
        }

        if let Some(group_key) = &self.group {
            let group_state = store
                .get::<TooltipGroupState>(scope, group_key)
                .unwrap_or_default();
            let group_has_active = group_state.active_item.is_some();
            let is_active = self.open.unwrap_or_else(|| {
                group_state.active_item.as_deref() == Some(self.key.as_str())
            });

            if self.open.is_none() {
                // Warm handoff: entering a sibling while group is active uses 0ms delay.
                let eff_enter = if group_has_active {
                    std::time::Duration::ZERO
                } else {
                    std::time::Duration::from_secs_f32(enter_secs.max(0.0))
                };
                let eff_leave = std::time::Duration::from_secs_f32(leave_secs.max(0.05));
                let st = store.clone();
                let sc = scope.to_owned();
                let gk = group_key.clone();
                let ik = self.key.clone();
                let oc = self.on_open_change.clone();
                base_trigger = base_trigger
                    .hover_delays(eff_enter, eff_leave)
                    .chain_on_hover_change_handler(rune::BoolHandler::from_erased(
                        move |s, inside, tx| {
                            let mut became = None;
                            st.update(&sc, &gk, TooltipGroupState::default, |gs| {
                                gs.hovered_items.retain(|k| k != &ik);
                                if inside {
                                    gs.hovered_items.push(ik.clone());
                                    if gs.active_item.as_deref() != Some(ik.as_str()) {
                                        gs.active_item = Some(ik.clone());
                                        became = Some(true);
                                    }
                                } else if gs.active_item.as_deref() == Some(ik.as_str()) {
                                    gs.active_item = gs.hovered_items.last().cloned();
                                    if gs.active_item.is_none() {
                                        became = Some(false);
                                    }
                                }
                            });
                            if let Some(next_open) = became {
                                if let Some(cb) = &oc {
                                    cb(s, next_open, tx);
                                }
                            } else {
                                tx.live_only();
                            }
                        },
                    ));
            }

            if is_active {
                let mut bubble = build_tooltip_bubble(
                    group_key,
                    &trigger_key,
                    title_slot,
                    self.placement,
                    self.color,
                    self.arrow,
                    self.arrow_point_at_center,
                    self.auto_adjust_overflow,
                    self.max_width,
                    self.boundary_key.as_deref(),
                    true,
                    None,
                    cx,
                    &self.parts,
                );
                if theme.motion {
                    bubble = bubble
                        .animated_changes()
                        .frame_motion(MotionPrimitives::slide_anim(theme));
                }
                cx.push_popup(bubble);
            }

            let root = self.parts.apply_part(TooltipPart::Root, base_trigger, theme);
            return self.parts.apply_root(root, theme);
        }

        let mut modes: Vec<PopupTriggerMode> = self.triggers.iter().copied().map(Into::into).collect();
        if self.click_toggle && !modes.contains(&PopupTriggerMode::Click) {
            modes.push(PopupTriggerMode::Click);
        }
        let controlled = self.open.is_some();
        let mut ctrl = PopupTriggerController::new(self.key.clone())
            .modes(modes.iter().copied())
            .mouse_enter_delay(enter_secs)
            .mouse_leave_delay(leave_secs)
            .disabled(self.disabled);
        if let Some(oc) = self.on_open_change.clone() {
            ctrl = ctrl.on_open_change_erased(oc);
        }

        let is_open = ctrl.is_open(cx, self.open);
        let trig_state = ctrl.state(cx);
        let has_click = modes.contains(&PopupTriggerMode::Click);

        if has_click && !controlled {
            // Preserve `{key}/hit` key for click-toggle tests while letting hover pass below.
            let st = store.clone();
            let sc = scope.to_owned();
            let k = self.key.clone();
            let oc = self.on_open_change.clone();
            let hit_lbl = title_slot
                .search_text()
                .unwrap_or("Toggle tooltip")
                .to_owned();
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
                    let mut next = false;
                    st.update(
                        &sc,
                        &k,
                        crate::primitives::PopupTriggerState::default,
                        |state| {
                            next = !state.open;
                            state.open = next;
                            state.opened_by_hover = false;
                        },
                    );
                    if let Some(cb) = &oc {
                        cb(s, next, tx);
                    }
                }));
            base_trigger = base_trigger.child(hit);
        }

        let attach_modes: Vec<PopupTriggerMode> = modes
            .iter()
            .copied()
            .filter(|m| *m != PopupTriggerMode::Click || (controlled && self.on_open_change.is_some()))
            .collect();
        if !attach_modes.is_empty() {
            let mut attach_ctrl = PopupTriggerController::new(self.key.clone())
                .modes(attach_modes)
                .mouse_enter_delay(enter_secs)
                .mouse_leave_delay(leave_secs)
                .disabled(self.disabled);
            if let Some(oc) = self.on_open_change.clone() {
                attach_ctrl = attach_ctrl.on_open_change_erased(oc);
            }
            base_trigger = attach_ctrl.attach_trigger(cx, base_trigger, is_open, controlled);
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
            } else if !controlled && (has_click || modes.contains(&PopupTriggerMode::ContextMenu)) {
                Some(ctrl.close_handler(cx, false, None))
            } else {
                None
            };

            if !trig_state.opened_by_hover
                && (has_click || modes.contains(&PopupTriggerMode::ContextMenu))
                && let Some(ch) = close_h.clone()
            {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
            }

            let uses_hover_bridge =
                modes.contains(&PopupTriggerMode::Hover) && (trig_state.opened_by_hover || !has_click);
            let bubble = build_tooltip_bubble(
                &self.key,
                &trigger_key,
                title_slot,
                self.placement,
                self.color,
                self.arrow,
                self.arrow_point_at_center,
                self.auto_adjust_overflow,
                self.max_width,
                self.boundary_key.as_deref(),
                !uses_hover_bridge,
                close_h,
                cx,
                &self.parts,
            );

            if uses_hover_bridge {
                let mut bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    format!("{}/bridge", self.key),
                    trigger_key.clone(),
                    side,
                    align,
                    10.0,
                    controlled,
                    bubble,
                );
                if let Some(bk) = &self.boundary_key {
                    bridged = bridged.anchored_in(bk.clone());
                }
                cx.push_popup(bridged);
            } else {
                cx.push_popup(bubble);
            }
        }

        let root = self.parts.apply_part(TooltipPart::Root, trigger, theme);
        self.parts.apply_root(root, theme)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_tooltip_bubble(
    key: &str,
    trigger_key: &str,
    title: Slot,
    placement: Placement,
    color: Option<Color>,
    arrow: bool,
    arrow_point_at_center: bool,
    auto_adjust_overflow: bool,
    max_width: f32,
    boundary_key: Option<&str>,
    use_anchor: bool,
    close_h: Option<rune::TxHandler>,
    cx: &UiCtx,
    parts: &PartModifiers<TooltipPart>,
) -> El {
    let theme = cx.theme();
    let (side, align) = placement.to_side_align();
    let bg = color.unwrap_or(theme.color_bg_spotlight);
    let fg = if let Some(c) = color {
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

    let mut bubble = el()
        .key(format!("{key}/tip"))
        .role("tooltip")
        .w_fit()
        .min_w(32.0)
        .max_w(max_width)
        .min_h(theme.control_height)
        .h_fit()
        .px(8.0)
        .py(6.0)
        .center_y()
        .radius(radius)
        .fill(bg)
        .focus_return(trigger_key.to_owned());
    if use_anchor {
        bubble = if auto_adjust_overflow {
            bubble.anchored_fit(trigger_key.to_owned(), side, align, 10.0)
        } else {
            bubble.anchored(trigger_key.to_owned(), side, align, 10.0)
        };
        if let Some(bk) = boundary_key {
            bubble = bubble.anchored_in(bk.to_owned());
        }
    }
    if arrow {
        let arrow_align = if arrow_point_at_center { Align::Center } else { align };
        let arrow_el = placed_popup_arrow(side, arrow_align, bg, None);
        bubble = bubble.child(parts.apply_part(TooltipPart::Arrow, arrow_el, theme));
    }
    let content_el = match title {
        Slot::Text(s) => text(s)
            .font(theme.font_base())
            .color(fg)
            .shrink()
            .min_w(0.0)
            .wrap(),
        Slot::Custom { render, .. } => render(cx),
    };
    bubble = bubble.child(parts.apply_part(TooltipPart::Content, content_el, theme));
    if let Some(ch) = close_h {
        bubble = bubble.on_escape_handler(ch);
    }
    bubble = MotionPrimitives::popup_transition(bubble, placement, theme);
    let bubble = theme.apply_shadow(bubble, &theme.box_shadow_secondary);
    parts.apply_part(TooltipPart::Popup, bubble, theme)
}
